//! The snapshots of this computer: the list, the pinned baseline and trends.
use crate::{
    common::{self, Result, load},
    options::{no_key, some},
    reading::answers::line,
    render::percent,
};
use clap::Args;
use modelshot_core::{
    analysis::{self, Coverage},
    study::now_ms,
};
use modelshot_engine::{
    display::{counted, path as shown, typed_path},
    lookup::{self, Lost},
    names,
    storage::{Document, Entry, History, Home, ago, since, utc},
};
use serde_json::{Value, json};
use std::io::{self, Write};
use std::path::PathBuf;

/// The earliest time that `--since` lets through.
fn earliest(text: &str) -> std::result::Result<u64, String> {
    let now = now_ms().map_err(|e| e.to_string())?;
    since(text, now)
        .ok_or_else(|| "use an age such as 7d or 12h, or a date such as 2026-12-01".into())
}

#[derive(Args)]
pub struct List {
    /// Read every snapshot again instead of trusting the index
    #[arg(long)]
    rebuild: bool,
    /// Show one model only, by its exact name
    #[arg(long)]
    model: Option<String>,
    /// Show only snapshots whose model, provider, benchmark, kind and date hold all these words
    #[arg(long, value_name = "WORDS", num_args = 1..)]
    search: Vec<String>,
    /// Show only what was saved since then: an age such as 7d or 12h, or a UTC date such as 2026-12-01
    #[arg(long, value_name = "TIME", value_parser = earliest)]
    since: Option<u64>,
    /// Show only the newest ones, this many
    #[arg(long, value_name = "NUMBER", value_parser = some)]
    last: Option<usize>,
    /// Write one JSON array for programs, with the full ID and the path of each snapshot
    #[arg(long)]
    json: bool,
}

impl List {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        no_key("--model", self.model.as_deref().unwrap_or_default())?;
        no_key("--search", &self.search.join(" "))?;
        let home = Home::discover()?;
        let history = home.history(self.rebuild)?;
        let pinned = home.pinned_id();
        let words = self.search.join(" ");
        let mut found: Vec<&Entry> = history
            .entries
            .iter()
            .filter(|e| self.model.as_ref().is_none_or(|name| *name == e.model))
            .filter(|e| self.since.is_none_or(|time| e.time_ms >= time))
            .filter(|e| e.matches(&words))
            .collect();
        if let Some(most) = self.last {
            let older = found.len().saturating_sub(most);
            found.drain(..older);
        }
        if self.json {
            // Nothing but the array goes where a program reads it.
            let mut aside = io::stderr();
            unfinished(&mut aside, &history, self.rebuild)?;
            damaged(&mut aside, &history, pinned.as_deref())?;
            let all = found.iter().map(|e| object(e, pinned.as_deref())).collect();
            return print(out, &Value::Array(all));
        }
        unfinished(out, &history, self.rebuild)?;
        if !found.is_empty() {
            list(out, &found, pinned.as_deref())?;
        }
        if history.entries.is_empty() {
            writeln!(
                out,
                "No snapshots in the personal history directory. Take one with modelshot snapshot."
            )?;
        } else if found.is_empty() {
            writeln!(out, "{}", self.nothing(&history))?;
        }
        trends(out, &found)?;
        damaged(out, &history, pinned.as_deref())?;
        let all = counted(history.entries.len(), "snapshot");
        let folder = shown(&home.snapshots());
        if found.len() == history.entries.len() {
            writeln!(out, "{all} in {folder}")?;
        } else {
            writeln!(out, "Showing {} of {all} in {folder}", found.len())?;
        }
        Ok(())
    }

    /// Why the list is empty, and which options hide the rest.
    fn nothing(&self, history: &History) -> String {
        if let Some(name) = &self.model
            && !history.entries.iter().any(|e| e.model == *name)
        {
            return format!(
                "No snapshots of model {name:?}. Leave out --model to list every name."
            );
        }
        let used = [
            (self.model.is_some(), "--model"),
            (!self.search.is_empty(), "--search"),
            (self.since.is_some(), "--since"),
        ];
        let used: Vec<_> = used.iter().filter(|o| o.0).map(|o| o.1).collect();
        format!(
            "No snapshot matches. Leave out {} to see more.",
            used.join(" or ")
        )
    }
}

/// What the reader has to know before the list.
fn unfinished(out: &mut impl Write, history: &History, rebuilt: bool) -> Result<()> {
    match (history.cache_available, rebuilt) {
        (true, false) => {}
        (true, true) => writeln!(out, "Read every snapshot again and rebuilt the index.")?,
        (false, false) => writeln!(
            out,
            "Index unavailable. Read snapshots directly. Use history --rebuild to recover."
        )?,
        (false, true) => writeln!(
            out,
            "Read every snapshot again. The index could not be written, so this happens every time."
        )?,
    }
    if let Some(kept) = &history.damaged {
        writeln!(out, "The damaged index was kept as {}", shown(kept))?;
    }
    for file in &history.pending {
        writeln!(
            out,
            "In progress or interrupted · {} · after stopping, use modelshot recover {}",
            shown(file),
            typed_path(file)
        )?;
    }
    Ok(())
}

/// What is missing from the list, after it.
fn damaged(out: &mut impl Write, history: &History, pinned: Option<&str>) -> Result<()> {
    for path in &history.duplicates {
        writeln!(out, "Duplicate snapshot counted once · {}", shown(path))?;
    }
    for path in &history.invalid {
        writeln!(out, "Invalid or unreadable snapshot: {}", shown(path))?;
    }
    if !history.invalid.is_empty() {
        writeln!(
            out,
            "To see what is wrong with a file, run modelshot verify FILE."
        )?;
    }
    if pinned.is_some_and(|id| !history.entries.iter().any(|e| e.id == id)) {
        writeln!(out, "Note: {}.", Lost::BaselineGone)?;
    }
    Ok(())
}

/// Which model it was, such as `SIMULATED mock / "perfect"`.
fn model(entry: &Entry) -> String {
    let mark = if entry.simulated { "SIMULATED " } else { "" };
    format!("{mark}{} / {:?}", entry.provider, entry.model)
}

fn kind(entry: &Entry) -> String {
    let mark = if entry.gaps() { " · PARTIAL" } else { "" };
    format!("{}{mark}", names::kind(&entry.kind))
}

fn scores(entry: &Entry) -> String {
    format!(
        "replay {} ({}) · fresh {} ({})",
        percent(entry.replay),
        entry.replay_coverage.label(),
        percent(entry.fresh),
        entry.fresh_coverage.label()
    )
}

/// One line for each snapshot, with the start of its ID first, since that names
/// it in every other command. Its path is in the JSON and in inspect.
fn list(out: &mut impl Write, found: &[&Entry], pinned: Option<&str>) -> Result<()> {
    // A longer name moves only the rest of its own line.
    const WIDEST: usize = 40;
    let head = ["ID", "Time (UTC)", "Replay", "Fresh", "Model", "Benchmark"].map(String::from);
    let mut rows = vec![(head, "Kind".to_owned())];
    for entry in found {
        let score = |score, coverage: Coverage| {
            let part = format!(" ({}/{})", coverage.graded, coverage.total);
            let part = if coverage.partial() { &part } else { "" };
            format!("{:>6}{part}", percent(score))
        };
        let cells = [
            entry.short().to_owned(),
            utc(entry.time_ms)[..16].replace('T', " "),
            score(entry.replay, entry.replay_coverage),
            score(entry.fresh, entry.fresh_coverage),
            format!("{} / {:?}", entry.provider, entry.model),
            entry.benchmark.as_deref().map_or("—".into(), line),
        ];
        let mut last = kind(entry);
        if entry.simulated {
            last += " · SIMULATED";
        }
        if pinned == Some(&entry.id) {
            last += " · PINNED BASELINE";
        }
        rows.push((cells, last));
    }
    let widths: [usize; 6] = std::array::from_fn(|i| {
        let widest = rows.iter().map(|(cells, _)| cells[i].chars().count()).max();
        widest.unwrap_or(0).min(WIDEST)
    });
    for (cells, last) in &rows {
        for (cell, width) in cells.iter().zip(widths) {
            write!(out, "{cell:width$}  ")?;
        }
        writeln!(out, "{last}")?;
    }
    Ok(())
}

/// One snapshot for a program. The names stay as they are.
fn object(entry: &Entry, pinned: Option<&str>) -> Value {
    json!({
        "id": entry.id,
        "path": entry.path.to_string_lossy(),
        "time": utc(entry.time_ms),
        "time_ms": entry.time_ms,
        "provider": entry.provider,
        "model": entry.model,
        "benchmark": entry.benchmark,
        "kind": entry.kind,
        "simulated": entry.simulated,
        "partial": entry.gaps(),
        "recovered": entry.kind == "Recovery",
        "pinned": pinned == Some(&entry.id),
        "replay": entry.replay,
        "replay_coverage": entry.replay_coverage,
        "fresh": entry.fresh,
        "fresh_coverage": entry.fresh_coverage,
        "series": entry.series,
    })
}

fn print(out: &mut impl Write, value: &Value) -> Result<()> {
    writeln!(out, "{}", common::json(value)?)?;
    Ok(())
}

/// One line for every series in the list that is long enough.
fn trends(out: &mut impl Write, found: &[&Entry]) -> Result<()> {
    let mut series = std::collections::BTreeMap::new();
    for entry in found {
        if let (Some(key), Some(score)) = (&entry.series, entry.replay) {
            let (scores, last) = series
                .entry((&entry.model, key))
                .or_insert((Vec::<f64>::new(), *entry));
            scores.push(score);
            *last = entry;
        }
    }
    for ((name, _), (scores, last)) in series {
        if let Some(t) = analysis::trend(&scores) {
            let benchmark = last.benchmark.as_ref();
            writeln!(
                out,
                "Trend {name:?} ({} comparable runs up to {}){} · {}",
                scores.len(),
                last.short(),
                benchmark.map_or(String::new(), |name| format!(" · benchmark {name:?}")),
                movement(&t)
            )?;
        }
    }
    Ok(())
}

fn movement(t: &analysis::Trend) -> String {
    format!(
        "change per run {:+.2} pp · largest step {:+.1} pp · largest fall from an earlier high {:.1} pp (descriptive only)",
        100. * t.slope_per_run,
        100. * t.largest_step,
        100. * t.max_drawdown
    )
}

#[derive(Args)]
pub struct Delete {
    /// The exact name of the model, as modelshot history lists it
    model: String,
    /// Delete only what came from this provider, such as openrouter
    #[arg(long)]
    provider: Option<String>,
    /// Delete only the snapshots with this benchmark, by its exact name
    #[arg(long, value_name = "NAME")]
    benchmark: Option<String>,
    /// Delete them now. This cannot be undone
    #[arg(long)]
    yes: bool,
}

impl Delete {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        let home = Home::discover()?;
        let history = home.history(false)?;
        let given = |wanted: &Option<String>, name: Option<&str>| {
            wanted.as_deref().is_none_or(|wanted| Some(wanted) == name)
        };
        let of_model = |e: &&Entry| e.model == self.model;
        let found: Vec<&Entry> = history
            .entries
            .iter()
            .filter(of_model)
            .filter(|e| given(&self.provider, Some(&e.provider)))
            .filter(|e| given(&self.benchmark, e.benchmark.as_deref()))
            .collect();
        if found.is_empty() {
            let why = match history.entries.iter().any(|e| of_model(&e)) {
                true => "with that provider and benchmark",
                false => "in your history",
            };
            return Err(format!(
                "no snapshot of model {:?} {why}. modelshot history lists the names",
                self.model
            )
            .into());
        }
        let pinned = home.pinned_id();
        list(out, &found, pinned.as_deref())?;
        let count = counted(found.len(), "snapshot");
        if !self.yes {
            return Err(format!(
                "this deletes {count} for good. Nothing is deleted yet. Repeat the command with --yes to go on"
            )
            .into());
        }
        let ids = found.iter().map(|e| e.id.clone()).collect();
        let unpinned = home.delete(&ids)?;
        writeln!(out, "Deleted {count} of model {:?}.", self.model)?;
        if unpinned {
            writeln!(
                out,
                "The pinned baseline was one of them. Now none is pinned."
            )?;
        }
        Ok(())
    }
}

#[derive(Args)]
pub struct Baseline {
    /// Pin this one: a file of your history, the start of an ID or latest
    #[arg(value_name = "SNAPSHOT")]
    snapshot: Option<PathBuf>,
    /// Pin nothing
    #[arg(long, conflicts_with = "snapshot")]
    clear: bool,
}

impl Baseline {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        let home = Home::discover()?;
        let before = home.pinned_id();
        if self.clear {
            home.pin(None)?;
            let there = |id: &String| {
                let history = home.history(false);
                history.is_ok_and(|all| all.entries.iter().any(|e| e.id == *id))
            };
            let done = match &before {
                Some(id) if there(id) => {
                    "The baseline is no longer pinned. Its snapshot is still there."
                }
                Some(_) => "The baseline is no longer pinned.",
                None => "No baseline was pinned.",
            };
            writeln!(out, "{done}")?;
            return Ok(());
        }
        let Some(name) = &self.snapshot else {
            let Some(id) = before else {
                writeln!(
                    out,
                    "No baseline is pinned. Choose one with modelshot baseline SNAPSHOT. modelshot history lists them."
                )?;
                return Ok(());
            };
            let history = home.history(false)?;
            let entry = history.entries.iter().find(|e| e.id == id);
            let entry = entry.ok_or(Lost::BaselineGone)?;
            // The list trusts its index. Whoever relies on this one reads the file.
            load(&entry.path)?;
            writeln!(out, "Pinned baseline")?;
            return describe(out, entry);
        };
        let path = lookup::snapshot(name)?;
        let id = match load(&path)? {
            Document::Demo(r) => r.id().to_owned(),
            Document::Study(r) => r.id().to_owned(),
        };
        // Read after the name, which can be a snapshot that was just saved.
        let history = home.history(false)?;
        let of = |id: &str| history.entries.iter().find(|e| e.id == id);
        let entry = of(&id).ok_or_else(|| {
            format!(
                "{} is not in your history, so it cannot be pinned. Copy it into {} first, or give its path to compare and recheck",
                shown(&path),
                shown(&home.snapshots())
            )
        })?;
        home.pin(Some(&id))?;
        writeln!(out, "Pinned as the baseline")?;
        describe(out, entry)?;
        if let Some(old) = before.as_deref().filter(|old| *old != id).and_then(of) {
            let old = old.short();
            writeln!(
                out,
                "It replaces {old}. To go back, run modelshot baseline {old}"
            )?;
        }
        Ok(())
    }
}

/// The command that asks the questions of a snapshot again. Somebody has to
/// type the answers that no program can fetch.
fn repeat(entry: &Entry, name: &str) -> String {
    if entry.provider == "manual" {
        format!("modelshot prepare --baseline {name} --out FILE")
    } else {
        format!("modelshot recheck {name}")
    }
}

/// The baseline, and what it is good for.
fn describe(out: &mut impl Write, entry: &Entry) -> Result<()> {
    let mut first = vec![model(entry), kind(entry)];
    if let Some(name) = &entry.benchmark {
        first.push(format!("benchmark {name:?}"));
    }
    let mut time = vec![utc(entry.time_ms)];
    time.extend(ago(entry.time_ms, now_ms()?));
    writeln!(out, "  {}", first.join(" · "))?;
    writeln!(out, "  {}", time.join(" · "))?;
    writeln!(out, "  {}", scores(entry))?;
    writeln!(out, "  ID {}", entry.id)?;
    writeln!(out, "  {}", shown(&entry.path))?;
    if entry.gaps() {
        writeln!(
            out,
            "Warning · PARTIAL baseline. Answers without a grade may bias comparisons."
        )?;
    }
    if entry.kind == "Demo" {
        writeln!(
            out,
            "It uses the first snapshot format. It compares only with files of the same format, and recheck cannot repeat it."
        )?;
        return Ok(());
    }
    writeln!(
        out,
        "To ask its questions again, run {}\nTo see what changed since, run modelshot compare baseline latest",
        repeat(entry, "baseline")
    )?;
    Ok(())
}

#[derive(Args)]
pub struct Trend {
    /// Follow the runs like this one, up to it: a file, the start of an ID, latest or baseline.
    /// The newest complete run if omitted
    #[arg(value_name = "SNAPSHOT")]
    snapshot: Option<PathBuf>,
    /// Write the runs and the numbers as JSON for programs
    #[arg(long)]
    json: bool,
}

const COMPARABLE: &str = "Runs are comparable when the same model gets the same Replay questions with the same settings, and every answer has a grade.";

/// The two scores of a run.
type Track = (&'static str, fn(&Entry) -> Option<f64>);
const TRACKS: [Track; 2] = [("replay", |e| e.replay), ("fresh", |e| e.fresh)];

impl Trend {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        let home = Home::discover()?;
        let named = match &self.snapshot {
            Some(name) => {
                let path = lookup::snapshot(name)?;
                Some(Entry::from_document(&load(&path)?, path)?)
            }
            None => None,
        };
        // Read after the name, which can be a snapshot that was just saved.
        let history = home.history(false)?;
        let last = match named {
            Some(entry) => entry,
            None => history
                .newest_run()
                .or(history.entries.last())
                .ok_or(Lost::Empty)?
                .clone(),
        };
        let mut runs: Vec<&Entry> = last.trend(&history.entries).collect();
        // A file from elsewhere is the last point of its own line.
        if last.series.is_some() && !runs.iter().any(|e| e.id == last.id) {
            runs.push(&last);
        }
        let numbers = TRACKS.map(|(_, score)| {
            let scores: Vec<f64> = runs.iter().filter_map(|e| score(e)).collect();
            analysis::trend(&scores)
        });
        let series = history.entries.iter().filter(|e| e.series == last.series);
        let later: Vec<_> = series.filter(|e| e.time_ms > last.time_ms).collect();
        if self.json {
            if runs.len() < 2 {
                too_few(&mut io::stderr(), &last, &history, &later)?;
            }
            let pinned = home.pinned_id();
            let runs: Vec<_> = runs.iter().map(|e| object(e, pinned.as_deref())).collect();
            let [replay, fresh] = numbers;
            let all = json!({"runs": runs, "replay": replay, "fresh": fresh});
            return print(out, &all);
        }
        let mut head = vec![format!("Trend · {}", model(&last))];
        if let Some(name) = &last.benchmark {
            head.push(format!("benchmark {name:?}"));
        }
        if runs.len() > 1 {
            head.push(format!("{} comparable runs, oldest first", runs.len()));
        }
        writeln!(out, "{}", head.join(" · "))?;
        if runs.len() < 2 {
            return too_few(out, &last, &history, &later);
        }
        table(out, &runs)?;
        for ((name, score), numbers) in TRACKS.iter().zip(&numbers) {
            if let (Some(first), Some(last)) = (score(runs[0]), score(&last)) {
                write!(out, "{name:6} · first to last {}", change(last - first))?;
                match numbers {
                    Some(t) => writeln!(out, " · {}", movement(t))?,
                    None => writeln!(out, " · a change per run needs three runs")?,
                }
            }
        }
        if last.fresh.is_some() {
            writeln!(
                out,
                "Fresh questions can differ from run to run, so part of a change of that score can come from the questions."
            )?;
        }
        match later.len() {
            0 => {}
            1 => writeln!(out, "1 later run is left out.")?,
            n => writeln!(out, "{n} later runs are left out.")?,
        }
        Ok(())
    }
}

/// Why there is nothing to follow, and what would change that.
fn too_few(out: &mut impl Write, last: &Entry, history: &History, later: &[&Entry]) -> Result<()> {
    // The start of an ID finds only what is in the history.
    let name = if history.entries.iter().any(|e| e.id == last.id) {
        last.short().to_owned()
    } else {
        typed_path(&last.path)
    };
    if let Some(why) = last.alone() {
        writeln!(
            out,
            "There is no trend for the snapshot {name}. {why}\n{COMPARABLE}"
        )?;
    } else if let Some(newest) = later.last() {
        writeln!(
            out,
            "There is no trend up to {name}, because it is the first run of its kind. For the later ones, run modelshot trend {}",
            newest.short()
        )?;
    } else {
        writeln!(
            out,
            "There is no trend yet, because {name} is the only run of its kind.\n{COMPARABLE}\nTo make another one, run {}",
            repeat(last, &name)
        )?;
    }
    Ok(())
}

/// A change in percentage points.
fn change(points: f64) -> String {
    if points.abs() < 1e-9 {
        "no change".into()
    } else {
        format!("{:+.1} pp", 100. * points)
    }
}

/// Ten cells. Only a full score fills them all, and only zero leaves none.
fn bar(score: f64) -> String {
    let filled = match score {
        s if s <= 0. => 0,
        s if s >= 1. => 10,
        s => ((s * 10.).round() as usize).clamp(1, 9),
    };
    "█".repeat(filled) + &"░".repeat(10 - filled)
}

/// One line for each run. All of them are complete, so how many answers have
/// a grade stands above the table once.
fn table(out: &mut impl Write, runs: &[&Entry]) -> Result<()> {
    let graded = runs.first().map(|e| {
        let both = [("replay", e.replay_coverage), ("fresh", e.fresh_coverage)];
        let asked = both.iter().filter(|(_, c)| c.total > 0);
        let asked = asked.map(|(name, c)| format!("{name} {}/{} graded", c.graded, c.total));
        asked.collect::<Vec<_>>().join(" · ")
    });
    writeln!(out, "In every run: {}", graded.unwrap_or_default())?;
    let mut before: Option<&Entry> = None;
    for run in runs {
        // Whole seconds, so that the columns stand below each other.
        let time = utc(run.time_ms / 1000 * 1000);
        let mut line = format!("  {time} · ID {}", run.short());
        for (name, score) in &TRACKS {
            if let Some(now) = score(run) {
                let old = before.and_then(score);
                let moved = old.map_or(String::new(), |old| change(now - old));
                let now = format!("{:>6} {}", percent(Some(now)), bar(now));
                line += &format!(" · {name} {now} {moved:>9}");
            }
        }
        let mut both = run.replay_coverage;
        both.include(run.fresh_coverage);
        for part in both.missed() {
            line += &format!(" · {part}");
        }
        writeln!(out, "{}", line.trim_end())?;
        before = Some(run);
    }
    Ok(())
}
