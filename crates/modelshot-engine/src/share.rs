//! What a picture of a result may say. Both clients draw the same one.
//!
//! A shared picture leaves the computer, so this is an allowlist: only what is
//! written here goes into it. It never holds a question, an answer, a system
//! prompt, an address, a folder, a seed or an amount of money. The picture is
//! in English in every language of the application, like the reports, because
//! it is read by others.
use crate::{
    display::counted,
    draft::EDITED,
    names,
    told::{self, Finding},
    view::{Certainty, Moves, Row, Sign, View, moved},
};
use modelshot_card::{self as card, Card, Change, Column, Range, Way};
use modelshot_core::{
    analysis::{Aggregate, Coverage, Delta, compare, summarize},
    bench::{Plan, Track},
    listing::{shareable, unseen},
    study::{Method, Model, Provider, Record, Run},
};
use std::{cmp::Ordering, collections::BTreeSet};

/// Why there is no picture. Each says what to do instead.
#[derive(Clone, Copy, PartialEq, Eq, Debug, thiserror::Error)]
pub enum Refusal {
    #[error("no answer of this snapshot has a score yet, so an image would show nothing")]
    NoScore,
    #[error("both snapshots are the same one. Choose an earlier one to compare with")]
    Same,
    #[error("no question was graded the same way in both snapshots. Share one of them on its own")]
    NoPairs,
    #[error("these snapshots cannot be compared: {0}")]
    Incompatible(&'static str),
}

/// Whether the benchmark has a name that somebody chose for it. The built-in
/// ones are the same for everybody.
pub fn named(plan: &Plan) -> bool {
    plan.settings.pack.is_some()
}

/// Whether the terms of the benchmark let others share it, so that its name
/// is no secret. A copy that somebody changed keeps the terms of the original
/// and is private all the same, until its owner says otherwise.
pub fn published(plan: &Plan) -> bool {
    plan.settings.pack.as_ref().is_none_or(|pack| {
        let how = pack.manifest.as_ref().map_or("", |m| &m.selection);
        shareable(pack) && !how.starts_with(EDITED)
    })
}

/// One snapshot, or the change from an earlier one. `name` puts the name of a
/// benchmark into the picture that somebody wrote.
pub fn picture(before: Option<&Record>, latest: &Record, name: bool) -> Result<Card, Refusal> {
    match before {
        None => single(latest, name),
        Some(before) => pair(before, latest, name),
    }
}

fn single(record: &Record, name: bool) -> Result<Card, Refusal> {
    let run = record.run();
    let summary = summarize(record, None);
    let coverage = summary.coverage();
    if coverage.graded == 0 {
        return Err(Refusal::NoScore);
    }
    let view = View::new(None, record);
    let rows: Vec<&Row> = view.rows.iter().collect();
    let full = rows.iter().filter(|row| row.sign == Sign::Full).count();
    let own = named(&run.plan);
    let asked = |track| {
        let group = summary.track(track);
        group.filter(|group| group.responses > 0)
    };
    let groups = [Track::Replay, Track::Fresh].map(|track| (track, asked(track)));
    let alone = groups.iter().filter(|(_, group)| group.is_some()).count() == 1;
    let mut columns = Vec::new();
    for (track, group) in groups {
        let Some(group) = group else {
            continue;
        };
        let (score, detail) = known(group, &rows);
        columns.push(Column {
            name: match track {
                _ if alone => "Average score",
                Track::Replay => "Fixed questions",
                Track::Fresh => "New questions",
            }
            .into(),
            score,
            detail,
        });
    }
    let missing = coverage.total - coverage.graded;
    Ok(Card {
        names: vec![model(&run.model)],
        simulated: run.simulated,
        title: title(full, coverage),
        detail: match missing {
            0 => String::new(),
            1 => "1 answer has no grade.".into(),
            n => format!("{n} answers have no grade."),
        },
        columns,
        change: None,
        rows: squares(&rows, own, false),
        legend: legend(&rows, false),
        facts: [Some(benchmark(&[record], &rows, name)), setup(record)]
            .into_iter()
            .flatten()
            .collect(),
        date: day(run.created_ms),
        version: version(run),
    })
}

fn title(full: usize, coverage: Coverage) -> String {
    match (full, coverage.total) {
        (1, 1) => "The only answer earned full credit".into(),
        (0, 1) => "The only answer fell below full credit".into(),
        (0, n) => format!("None of {n} answers earned full credit"),
        (full, n) if full == n => format!("All {n} answers earned full credit"),
        (full, n) => format!("{full} of {n} answers earned full credit"),
    }
}

/// The score of one set of questions. What has no grade could have been right
/// or wrong, and a picture is read at a glance, so an incomplete score is not
/// shown as one number but as the two that it lies between.
fn known(group: &Aggregate, rows: &[&Row]) -> (String, String) {
    let coverage = group.coverage();
    let (graded, total) = (coverage.graded, coverage.total);
    let (missing, mean) = (total - graded, group.mean.map(percent));
    let Some(mean) = mean else {
        return (
            "No score".into(),
            format!("None of {total} answers has a grade"),
        );
    };
    if missing == 0 {
        return (mean, format!("{} graded", counted(total, "answer")));
    }
    // Every question has the same number of attempts and counts once, so all
    // answers weigh the same.
    let mine = rows.iter().filter(|row| row.track == group.track);
    let sum: f64 = mine.filter_map(|row| row.after).sum();
    let (low, high) = (sum / total as f64, (sum + missing as f64) / total as f64);
    let low = percent(low);
    (
        format!("{}–{}", low.trim_end_matches('%'), percent(high)),
        format!(
            "The {graded} graded answers average {mean}. The other {missing} could be right or wrong."
        ),
    )
}

fn pair(before: &Record, latest: &Record, name: bool) -> Result<Card, Refusal> {
    if before.id() == latest.id() {
        return Err(Refusal::Same);
    }
    let comparison = compare(before, latest, None, 0.05).map_err(|e| Refusal::Incompatible(e.0))?;
    let view = View::new(Some(before), latest);
    let moves = Moves::count(&comparison, &view);
    let overall = |track| {
        let whole = |d: &&Delta| d.category.is_none() && d.track == track;
        comparison.groups.iter().find(whole)
    };
    let replay = overall(Track::Replay).filter(|_| moves.matched > 0);
    let replay = replay.ok_or(Refusal::NoPairs)?;
    let (Some(old), Some(new), Some(effect)) = (replay.before, replay.after, replay.effect) else {
        return Err(Refusal::NoPairs);
    };
    let run = latest.run();
    let certainty = Certainty::of(replay, run.plan.repeats);
    let way = match moved(old, new) {
        Ordering::Less => Way::Lower,
        Ordering::Greater => Way::Higher,
        Ordering::Equal => Way::Same,
    };
    let Finding { title, detail } = verdict(way, &moves, certainty, run.plan.repeats);
    let rows: Vec<&Row> = view
        .rows
        .iter()
        .filter(|r| r.track == Track::Replay)
        .collect();
    let own = named(&run.plan);
    let names = [model(&before.run().model), model(&run.model)];
    let mut facts: Vec<String> = overall(Track::Fresh).and_then(fresh).into_iter().collect();
    facts.push(benchmark(&[before, latest], &rows, name));
    match (setup(before), setup(latest)) {
        (a, b) if a == b => facts.extend(a),
        (a, b) => {
            let said = |role, told: Option<String>| told.map(|told| format!("{role}: {told}"));
            facts.extend([said("Before", a), said("After", b)].into_iter().flatten());
        }
    }
    let days = [day(before.run().created_ms), day(run.created_ms)];
    Ok(Card {
        names: once(names),
        simulated: run.simulated,
        title,
        detail,
        columns: vec![Column {
            name: "Average score".into(),
            score: match way {
                Way::Same => percent(new),
                _ => format!("{} → {}", percent(old), percent(new)),
            },
            detail: match (moves.matched, replay.tasks) {
                (n, all) if n == all => format!("{} in both runs", counted(n, "question")),
                (n, all) => format!("{n} of {all} questions graded alike in both runs"),
            },
        }],
        change: Some(Change {
            text: match way {
                Way::Same => "No change".into(),
                _ => points(effect.abs()),
            },
            way,
            clear: matches!(certainty, Certainty::Tested { clear: true, .. })
                && agrees(way, certainty),
            range: replay.interval.map(|interval| {
                let (low, high) = (signed(interval.low), signed(interval.high));
                let range = Range {
                    change: effect * 100.,
                    low: interval.low * 100.,
                    high: interval.high * 100.,
                };
                (range, format!("95% interval: {low} to {high} points"))
            }),
        }),
        rows: squares(&rows, own, true),
        legend: legend(&rows, true),
        facts,
        date: once(days).join(" → "),
        version: once([version(before.run()), version(run)]).join(" → "),
    })
}

/// Two values that say the same are said once.
fn once([before, after]: [String; 2]) -> Vec<String> {
    if before == after {
        vec![after]
    } else {
        vec![before, after]
    }
}

/// Whether the answers that crossed full credit went the way of the score.
/// With partial credit the two can part, and then no direction is clear.
fn agrees(way: Way, certainty: Certainty) -> bool {
    match certainty {
        Certainty::Tested { lost, gained, .. } => match way {
            Way::Lower => lost > gained,
            Way::Higher => gained > lost,
            Way::Same => false,
        },
        _ => false,
    }
}

/// The sentence that people remember, so it carries what the test found and
/// not only which number is larger.
fn verdict(way: Way, moves: &Moves, certainty: Certainty, repeats: u8) -> Finding {
    let questions = match moves.matched {
        1 => "the same question".to_owned(),
        n => format!("the same {n} questions"),
    };
    let went = match way {
        Way::Lower => "lower",
        _ => "higher",
    };
    let title = match certainty {
        _ if moves.lower + moves.higher == 0 => format!("Same score on {questions}"),
        Certainty::Tested { clear: true, .. } if agrees(way, certainty) => {
            format!("Scored {went} on {questions}")
        }
        Certainty::SeveralAttempts | Certainty::NoPairs => {
            format!("Change on {questions}, not tested")
        }
        _ => format!("No clear difference on {questions}"),
    };
    let counts = |n: usize, one: &str| match n {
        0 => format!("none {one}"),
        n => format!("{n} {one}"),
    };
    let detail = match certainty {
        _ if moves.lower + moves.higher == 0 => "No question gained or lost credit.".into(),
        Certainty::Tested { .. } => told::certainty(certainty).detail,
        Certainty::SeveralAttempts => format!(
            "{} and {}. The exact test needs one attempt per question, and here are {repeats}.",
            counts(moves.lower, "scored lower"),
            counts(moves.higher, "higher")
        ),
        _ => format!(
            "{} and {}, but none crossed full credit, which is what the exact test counts.",
            counts(moves.lower, "scored lower"),
            counts(moves.higher, "higher")
        ),
    };
    Finding {
        title,
        detail: names::capital(&detail),
    }
}

/// New questions differ from run to run, so nothing about them is tested.
fn fresh(delta: &Delta) -> Option<String> {
    let questions = match delta.tasks {
        0 => return None,
        1 => "1 new question".to_owned(),
        n => format!("{n} new questions"),
    };
    Some(match (delta.before, delta.after) {
        (Some(old), Some(new)) => format!(
            "Also asked: {questions} in each run, {} → {}, not tested",
            percent(old),
            percent(new)
        ),
        _ => format!("Also asked: {questions} in each run, without enough grades"),
    })
}

/// The kinds of a built-in benchmark are the same for everybody. Those of
/// another one could say what it is about, so its answers stand together.
fn squares(rows: &[&Row], own: bool, pair: bool) -> Vec<card::Row> {
    let mut kinds: Vec<&str> = Vec::new();
    for row in rows {
        if !own && !kinds.contains(&row.category.as_str()) {
            kinds.push(&row.category);
        }
    }
    let tracks = |of: &dyn Fn(&Row) -> bool| -> Vec<Vec<card::Sign>> {
        [Track::Replay, Track::Fresh]
            .into_iter()
            .filter(|track| rows.iter().any(|row| row.track == *track))
            .map(|track| {
                let mine = rows.iter().filter(|row| row.track == track && of(row));
                let mut signs: Vec<_> = mine.map(|row| mark(row, pair)).collect();
                signs.sort();
                signs
            })
            .collect()
    };
    if own {
        return vec![card::Row {
            name: String::new(),
            cells: tracks(&|_| true),
        }];
    }
    let row = |kind: &&str| card::Row {
        name: names::readable(kind),
        cells: tracks(&|row| row.category == **kind),
    };
    kinds.iter().map(row).collect()
}

/// The sign of one answer in the picture. What the comparison leaves out is
/// drawn as open, because no change was measured there.
fn mark(row: &Row, pair: bool) -> card::Sign {
    match row.sign {
        _ if pair && row.regraded => card::Sign::Open,
        Sign::Lower => card::Sign::Lower,
        Sign::Higher => card::Sign::Higher,
        Sign::Full | Sign::Same => card::Sign::Full,
        Sign::Below => card::Sign::Below,
        Sign::Format => card::Sign::Format,
        Sign::Ungraded | Sign::Lost | Sign::Gained => card::Sign::Open,
    }
}

fn legend(rows: &[&Row], pair: bool) -> Vec<(card::Sign, String)> {
    use card::Sign::*;
    let words = |sign| match (sign, pair) {
        (Lower, _) => "scored lower",
        (Higher, _) => "scored higher",
        (Full, false) => "full credit",
        (Full, true) => "unchanged, full credit",
        (Below, false) => "below full credit",
        (Below, true) => "unchanged, below full credit",
        (Format, false) => "right content, wrong format",
        (Format, true) => "unchanged, wrong format",
        (Open, false) => "without a grade",
        (Open, true) => "left out, not graded alike",
    };
    [Lower, Higher, Full, Format, Below, Open]
        .into_iter()
        .filter_map(|sign| {
            let n = rows.iter().filter(|row| mark(row, pair) == sign).count();
            (n > 0).then(|| (sign, format!("{n} {}", words(sign))))
        })
        .collect()
}

/// What was asked, how often and who graded it.
fn benchmark(records: &[&Record], rows: &[&Row], name: bool) -> String {
    let latest = records[records.len() - 1];
    let plan = &latest.run().plan;
    let mut parts = vec![match &plan.settings.pack {
        Some(_) if name => Some(clean(&names::benchmark(plan)))
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| "A benchmark of its own".into()),
        Some(_) => "A private benchmark".into(),
        None => format!(
            "Modelshot {} benchmark",
            names::preset(plan.settings.preset)
        ),
    }];
    if let Some(level) = plan.settings.difficulty {
        parts.push(format!("level {level}"));
    }
    if records.len() == 1 {
        parts.push(counted(plan.tasks.len(), "question"));
    }
    parts.push(match plan.repeats {
        1 => "1 attempt each".into(),
        n => format!("{n} attempts each"),
    });
    let methods: BTreeSet<&str> = records
        .iter()
        .flat_map(|record| record.run().rows())
        .filter_map(|(task, answer)| answer.effective(task, None))
        .filter(|grade| grade.fraction().is_some())
        .map(|grade| match grade.method {
            Method::Deterministic => "automatically",
            Method::Ai => "by an AI judge",
            Method::Human => "by a person",
        })
        .collect();
    let methods: Vec<&str> = methods.into_iter().collect();
    parts.push(format!("graded {}", methods.join(" and ")));
    let whole = |score: f64| score <= 0. || score >= 1.;
    let scores = |row: &&Row| [row.before, row.after].into_iter().flatten().all(whole);
    if !rows.iter().all(scores) {
        parts.push("partial credit counts".into());
    }
    parts.join(" · ")
}

/// Who served the model and with which settings. A server address, the system
/// prompt and every limit on spending stay out.
fn setup(record: &Record) -> Option<String> {
    let run = record.run();
    let model = &run.model;
    if run.simulated || model.provider == Provider::Mock {
        return None;
    }
    if model.provider == Provider::Manual {
        return Some("Answers typed in by hand".into());
    }
    // The same weights score differently from host to host, so the company
    // that OpenRouter sent the questions to belongs to the result.
    let hosts: BTreeSet<String> = run
        .observations
        .iter()
        .filter_map(|answer| answer.response.serving_provider.as_deref())
        .map(clean)
        .filter(|host| !host.is_empty())
        .collect();
    let provider = names::provider(model.provider);
    let mut parts = vec![match hosts.len() {
        0 => provider.to_owned(),
        1..=2 => format!("{provider} ({})", Vec::from_iter(hosts).join(", ")),
        n => format!("{provider} ({n} hosts)"),
    }];
    parts.push(match model.temperature {
        Some(t) => format!("temperature {t}"),
        None => "default temperature".into(),
    });
    if let Some(p) = model.top_p {
        parts.push(format!("top-p {p}"));
    }
    if let Some(effort) = &model.reasoning_effort {
        parts.push(format!("reasoning {}", clean(effort)));
    }
    if let Some(n) = model.max_output_tokens {
        parts.push(format!("up to {} tokens", names::grouped(n.into())));
    }
    if model.system_prompt.is_some() {
        parts.push("own system prompt".into());
    }
    if model.tools_enabled == Some(true) {
        parts.push("tools on".into());
    }
    Some(parts.join(" · "))
}

/// What a model is called in public. Some servers name it by the file it was
/// loaded from, and the folders of a computer are nobody's business.
fn model(model: &Model) -> String {
    if model.provider == Provider::Mock {
        let script = names::simulation(&model.requested);
        return format!("Simulation: {}", clean(script).to_lowercase());
    }
    let name = clean(&model.requested);
    let letter = |drive: &str| drive.len() == 1 && drive.chars().all(|c| c.is_ascii_alphabetic());
    let folder = name.starts_with(['/', '~', '.'])
        || name.contains('\\')
        || name.contains("://")
        || name
            .split_once(":/")
            .is_some_and(|(drive, _)| letter(drive))
        || (name.contains('/') && name.to_lowercase().ends_with(".gguf"));
    let name = match name
        .trim_end_matches(['/', '\\'])
        .rsplit(['/', '\\'])
        .next()
    {
        Some(file) if folder => file.to_owned(),
        _ => name,
    };
    if name.is_empty() {
        return "Unnamed model".into();
    }
    name
}

/// One line without characters that nobody sees or that turn text around.
/// Letters that the picture cannot draw become a sign that something is
/// missing, because an empty box says less.
fn clean(text: &str) -> String {
    let mut seen = String::new();
    for c in text.chars() {
        match c {
            c if c.is_whitespace() => seen.push(' '),
            c if unseen(c) => {}
            c if card::known(c) => seen.push(c),
            c if c.is_alphanumeric() && !seen.ends_with('…') => seen.push('…'),
            _ => {}
        }
    }
    let words: Vec<&str> = seen.split(' ').filter(|w| !w.is_empty()).collect();
    if !seen.contains(char::is_alphanumeric) {
        return String::new();
    }
    words.join(" ")
}

/// A share with one decimal at most. Only a full score reads as 100%.
fn percent(share: f64) -> String {
    let value = share * 100.;
    let value = if value >= 100. - 1e-9 || value <= 1e-9 {
        value.round()
    } else {
        value.clamp(0.1, 99.9)
    };
    format!("{}%", decimal(value))
}

fn decimal(value: f64) -> String {
    let text = format!("{value:.1}");
    text.strip_suffix(".0").unwrap_or(&text).to_owned()
}

fn points(change: f64) -> String {
    match decimal((change * 100.).max(0.1)).as_str() {
        "1" => "1 point".into(),
        n => format!("{n} points"),
    }
}

fn signed(change: f64) -> String {
    match decimal(change.abs() * 100.).as_str() {
        "0" => "0".into(),
        n if change < 0. => format!("−{n}"),
        n => format!("+{n}"),
    }
}

/// The version that asked and graded. Another one may have other questions
/// behind the same name.
fn version(run: &Run) -> String {
    clean(&run.app_version)
}

/// The day in UTC, as in `22 Dec 2026`.
fn day(ms: u64) -> String {
    time::OffsetDateTime::from_unix_timestamp_nanos(i128::from(ms) * 1_000_000).map_or_else(
        |_| String::new(),
        |time| {
            let month = time.month().to_string();
            format!("{} {} {}", time.day(), &month[..3], time.year())
        },
    )
}

/// The same result as text, to put beside the picture. It serves those who
/// cannot see it, and it reads well with and without Markdown.
pub fn text(card: &Card) -> String {
    let mut text = card.names.join(" → ");
    if card.simulated {
        text.push_str(" (SIMULATED, no real model)");
    }
    text.push('\n');
    text.push_str(&card.title);
    text.push('.');
    if !card.detail.is_empty() {
        text.push(' ');
        text.push_str(&card.detail);
    }
    text.push_str("\n\n");
    let mut line = |said: &str| {
        text.push_str("- ");
        text.push_str(said);
        text.push('\n');
    };
    for column in &card.columns {
        let mut said = format!("{}: {}", column.name, column.score);
        if let Some(change) = &card.change {
            said += match change.way {
                Way::Lower => ", down ",
                Way::Higher => ", up ",
                Way::Same => ", ",
            };
            said += &change.text.to_lowercase();
            if let Some((_, range)) = &change.range {
                said += &format!(" ({range})");
            }
        }
        line(&format!("{said}. {}", column.detail));
    }
    let signs: Vec<&str> = card.legend.iter().map(|(_, said)| said.as_str()).collect();
    line(&format!("Answers: {}", signs.join(", ")));
    for fact in &card.facts {
        line(fact);
    }
    line(&format!(
        "{} · Measured with Modelshot {}, https://modelshot.dev",
        card.date, card.version
    ));
    text
}

#[cfg(test)]
mod tests;
