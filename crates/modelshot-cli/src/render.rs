use crate::{
    common::{Result, plain},
    reading::answers::{Reading, line},
};
use modelshot_core::{
    analysis::{self, Aggregate, Comparison, Coverage, Delta, Summary},
    bench::{Rubric, Track},
    study::{ExecutionStatus, Grade, Kind, Method, Record, Status},
};
use modelshot_engine::{
    billing_note,
    display::{amount, counted, design, settings, statuses, value},
    names::{benchmark, readable},
    storage::{History, utc},
    told::{self, Finding},
    view::{Certainty, Filter, tally},
};
use std::io::Write;

pub fn percent(p: Option<f64>) -> String {
    p.map(|x| format!("{:.1}%", x * 100.))
        .unwrap_or_else(|| "—".into())
}

pub fn points(g: Option<&Grade>) -> String {
    if let Some((a, b)) = g.and_then(Grade::points) {
        format!("{a}/{b}")
    } else {
        "unscored".into()
    }
}

fn milliseconds(ms: Option<u64>) -> String {
    ms.map_or_else(|| "unknown".into(), |ms| format!("{ms} ms"))
}

/// The graded and planned counts, without the marker that a title can carry.
fn graded(coverage: Coverage) -> String {
    format!("{}/{}", coverage.graded, coverage.total)
}

/// Asked to run code and unable to. The run itself is complete and saved.
pub fn not_executed(out: &mut impl Write, r: &Record) -> Result<()> {
    let skipped = r
        .run()
        .rows()
        .filter(|(task, o)| {
            matches!(task.rubric, Rubric::Rust { .. })
                && o.response.status == Status::Complete
                && o.execution
                    .as_ref()
                    .is_none_or(|e| e.status == ExecutionStatus::Unavailable)
        })
        .count();
    if skipped > 0 {
        writeln!(
            out,
            "{} not compiled or graded, because no safe sandbox is available. Run modelshot sandbox for the requirements.",
            counted(skipped, "Rust answer")
        )?;
    }
    Ok(())
}

fn metrics(out: &mut impl Write, summary: &Summary, simulated: bool) -> Result<()> {
    let op = &summary.operations;
    writeln!(
        out,
        "{} · responses {} · retries {} · {}",
        summary.coverage().label(),
        op.responses,
        op.retries,
        statuses(op)
    )?;
    if !simulated {
        writeln!(
            out,
            "{} · median {} · p95 {}{}",
            amount(op),
            milliseconds(op.median_ms),
            milliseconds(op.p95_ms),
            waited(op.latency_ms.total)
        )?;
    }
    let meters = [
        ("input", &op.input),
        ("output", &op.output),
        ("reasoning", &op.reasoning),
    ];
    for (name, meter) in meters.iter().filter(|(_, meter)| meter.known != 0) {
        writeln!(
            out,
            "  {name} tokens {} · coverage {}/{}",
            meter.total, meter.known, op.responses
        )?;
    }
    if let Some(rate) = op.output_tokens_per_second {
        writeln!(out, "  Output throughput {rate:.2} tokens/s (end-to-end)")?;
    }
    for j in &summary.judging {
        writeln!(
            out,
            "  AI judge history · {} · {} · {} · {}",
            j.provider.name(),
            counted(j.operations.responses, "response"),
            counted(j.failed_verdicts, "unusable verdict"),
            amount(&j.operations)
        )?;
        writeln!(out, "    {}", billing_note(j.provider))?;
    }
    for identity in &op.identities {
        writeln!(
            out,
            "  Returned {} · version {} · fingerprint {} · host {} · local digest {}",
            value(identity.returned.as_deref()),
            value(identity.version.as_deref()),
            value(identity.fingerprint.as_deref()),
            value(identity.host.as_deref()),
            value(identity.local_digest.as_deref())
        )?;
    }
    let mut silent: Vec<_> = meters
        .iter()
        .filter(|(_, meter)| meter.known == 0)
        .map(|(name, _)| format!("{name} tokens"))
        .collect();
    if op.identities.is_empty() {
        silent.insert(0, "the identity of the model".into());
    }
    if !simulated && !silent.is_empty() {
        writeln!(out, "  Not reported · {}", silent.join(", "))?;
    }
    Ok(())
}

/// The time spent on the answers, one after the other.
fn waited(ms: u128) -> String {
    let seconds = ms / 1000;
    match seconds {
        _ if ms == 0 => String::new(),
        0..60 => format!(" · waited {:.1} s in all", ms as f64 / 1000.),
        _ => format!(" · waited {} min {} s in all", seconds / 60, seconds % 60),
    }
}

/// What a snapshot is and what it shows, for the commands that save one.
pub fn summary(
    out: &mut impl Write,
    r: &Record,
    method: Option<Method>,
    detail: bool,
) -> Result<()> {
    opening(out, r, &Reading::new(None, r, method, None))?;
    details(out, r, method, detail)
}

/// Which snapshot this is and what it shows.
pub fn opening(out: &mut impl Write, r: &Record, reading: &Reading) -> Result<()> {
    let run = r.run();
    writeln!(
        out,
        "\n{}{} / {:?} · {:?} · {}",
        if run.simulated { "SIMULATED · " } else { "" },
        run.model.provider.name(),
        run.model.requested,
        run.kind,
        utc(run.created_ms)
    )?;
    let view = &reading.view;
    if view.rows.is_empty() {
        writeln!(out, "{}", reading.no_grade())?;
        return Ok(());
    }
    let coverage = analysis::summarize(r, reading.method).coverage();
    finding(out, &told::snapshot(view, coverage))?;
    tallies(out, reading)?;
    Ok(())
}

/// The command that shows what matters most in these results.
pub fn next(out: &mut impl Write, reading: &Reading) -> Result<()> {
    let view = &reading.view;
    let Some(command) = reading.command.as_ref().filter(|_| !view.rows.is_empty()) else {
        return Ok(());
    };
    let [changed, below, waiting, ungraded] = [
        Filter::Changed,
        Filter::Below,
        Filter::Waiting,
        Filter::Ungraded,
    ]
    .map(|filter| view.count(filter));
    if view.pair() {
        let next = match changed {
            0 => format!("Compare the words of the answers with {command} --diff"),
            1 => format!("Read the answer that changed with {command} --only changed --text"),
            n => format!("Read the {n} answers that changed with {command} --only changed --text"),
        };
        writeln!(out, "{next}")?;
        return Ok(());
    }
    if below > 0 {
        writeln!(
            out,
            "Read what lost points with {command} --only below --text"
        )?;
    }
    if waiting > 0 {
        writeln!(
            out,
            "Read what waits for a person with {command} --only waiting --text"
        )?;
    }
    if below + waiting == 0 {
        let only = if ungraded > 0 { " --only ungraded" } else { "" };
        writeln!(
            out,
            "See every answer on one line with {command}{only} --list"
        )?;
    }
    Ok(())
}

fn finding(out: &mut impl Write, told: &Finding) -> Result<()> {
    writeln!(out, "{}. {}", told.title, told.detail)?;
    Ok(())
}

fn tallies(out: &mut impl Write, reading: &Reading) -> Result<()> {
    let counts = tally(&reading.view.listed(Filter::All, ""));
    let counts: Vec<_> = counts.into_iter().map(told::tallied).collect();
    if !counts.is_empty() {
        writeln!(out, "Answers · {}", counts.join(" · "))?;
    }
    Ok(())
}

/// The benchmark, the settings and the scores of a snapshot.
pub fn details(
    out: &mut impl Write,
    r: &Record,
    method: Option<Method>,
    detail: bool,
) -> Result<()> {
    let run = r.run();
    writeln!(
        out,
        "\nBenchmark {} · {}",
        line(&benchmark(&run.plan)),
        design(&run.plan)
    )?;
    writeln!(
        out,
        "Seed {} · fresh seed {} · {} attempt(s) per task",
        run.plan.replay_seed, run.plan.fresh_seed, run.plan.repeats
    )?;
    writeln!(out, "{}", billing_note(run.model.provider))?;
    if detail {
        origin(out, r)?;
    }
    let summary = analysis::summarize(r, method);
    for group in &summary.groups {
        if group.skill.is_some() || !detail && group.category.is_some() {
            continue;
        }
        writeln!(
            out,
            "  {:6} {:16} mean {:>6} · full credit {:>6} · {}",
            group.track.label(),
            group.category.as_deref().unwrap_or("all categories"),
            percent(group.mean),
            percent(group.pass_rate),
            group.coverage().label()
        )?;
    }
    metrics(out, &summary, run.simulated)
}

/// Where the answers and the questions come from.
fn origin(out: &mut impl Write, r: &Record) -> Result<()> {
    let run = r.run();
    if run.simulated {
        writeln!(
            out,
            "The answers are scripted. They say nothing about a real model."
        )?;
    }
    if run.kind == Kind::Recovery {
        writeln!(
            out,
            "Put together from an interrupted run. Trends leave it out."
        )?;
    }
    writeln!(
        out,
        "SHA-256 {} (verified) · parent {}",
        r.id(),
        run.parent_id.as_deref().unwrap_or("none")
    )?;
    writeln!(
        out,
        "Schema {} · Modelshot {:?} · generator {} · grader {}",
        run.schema_version, run.app_version, run.plan.generator, run.grader
    )?;
    let pack = run.plan.settings.pack.as_ref();
    if let Some(m) = pack.and_then(|pack| pack.manifest.as_ref()) {
        writeln!(
            out,
            "  Benchmark by {:?} · license {:?}\n  Source {:?}\n  Selection {:?}\n  Benchmark SHA-256 {}",
            m.author, m.license, m.source, m.selection, m.sha256
        )?;
    }
    for row in settings(&run.model) {
        writeln!(out, "  {row}")?;
    }
    Ok(())
}

/// Compare two snapshots, or say which of the things they must share differs
/// and what would work.
pub fn compared(
    a: &Record,
    b: &Record,
    method: Option<Method>,
    threshold: f64,
) -> Result<Comparison> {
    analysis::compare(a, b, method, threshold).map_err(|error| {
        let mut text = format!("{error}");
        for part in told::requirements(a, b) {
            let (before, after) = (plain(&part.before), plain(&part.after));
            text += &match (part.same, before == after) {
                (true, _) => format!("\n  {} · the same · {before}", part.name),
                (false, false) => format!("\n  {} · differs · {before} → {after}", part.name),
                (false, true) => format!(
                    "\n  {} · differs · {before} in both, with other questions or notes",
                    part.name
                ),
            };
        }
        text += if a.run().simulated == b.run().simulated {
            "\nRepeat one of the two with modelshot recheck, and compare it with the snapshot that this makes."
        } else {
            "\nCompare two simulations or two real runs."
        };
        text.into()
    })
}

/// Which two snapshots are compared, and on which questions.
pub fn identities(out: &mut impl Write, a: &Record, b: &Record) -> Result<()> {
    let (old, new) = (a.run(), b.run());
    writeln!(
        out,
        "{}Comparison · {} / {:?} → {} / {:?}",
        if old.simulated { "SIMULATED · " } else { "" },
        old.model.provider.name(),
        old.model.requested,
        new.model.provider.name(),
        new.model.requested
    )?;
    for (label, r) in [("From", a), ("To  ", b)] {
        let run = r.run();
        writeln!(
            out,
            "  {label} {} · ID {} · {:?}",
            utc(run.created_ms),
            &r.id()[..8],
            run.kind
        )?;
    }
    writeln!(
        out,
        "  Benchmark {} · {}",
        line(&benchmark(&new.plan)),
        design(&new.plan)
    )?;
    Ok(())
}

/// What a comparison shows and how sure that is.
pub fn verdict(out: &mut impl Write, reading: &Reading, cmp: &Comparison) -> Result<()> {
    if reading.view.rows.is_empty() {
        writeln!(out, "{}", reading.no_grade())?;
        return Ok(());
    }
    let moves = reading.moves(cmp);
    finding(out, &told::comparison(&moves))?;
    let whole = |d: &&Delta| d.category.is_none() && d.track == Track::Replay;
    if let Some(replay) = cmp.groups.iter().find(whole) {
        let told = told::certainty(Certainty::of(replay, reading.view.repeats));
        writeln!(out, "How sure is this? {}. {}", told.title, told.detail)?;
    }
    tallies(out, reading)
}

/// The whole comparison, for the commands that made one of the two snapshots.
pub fn comparison(
    out: &mut impl Write,
    a: &Record,
    b: &Record,
    method: Option<Method>,
    threshold: f64,
    failures: bool,
) -> Result<Comparison> {
    let cmp = compared(a, b, method, threshold)?;
    let reading = Reading::new(Some(a), b, method, None);
    identities(out, a, b)?;
    verdict(out, &reading, &cmp)?;
    groups(out, a, b, &cmp, method)?;
    let rows = if failures {
        reading.failures()
    } else {
        reading.view.listed(Filter::All, "")
    };
    reading.changes(out, &cmp, &rows)?;
    Ok(cmp)
}

/// What to keep in mind before concluding anything.
pub fn notes(out: &mut impl Write, cmp: &Comparison) -> Result<()> {
    let gaps = |d: &Delta| d.before_coverage.partial() || d.after_coverage.partial();
    if cmp.groups.iter().any(gaps) {
        writeln!(
            out,
            "  Note: Some answers are missing or have no grade. Scores and changes use only what both runs have graded, so the gaps may bias them."
        )?;
    }
    for warning in &cmp.warnings {
        writeln!(out, "  Note: {warning}")?;
    }
    Ok(())
}

/// What differs between the two runs, and the change of every group.
pub fn groups(
    out: &mut impl Write,
    a: &Record,
    b: &Record,
    cmp: &Comparison,
    method: Option<Method>,
) -> Result<()> {
    writeln!(out)?;
    for (name, (before, after)) in &cmp.fresh_mix {
        writeln!(out, "  Fresh operation · {name} · {before} → {after}")?;
    }
    for change in &cmp.configuration_changes {
        writeln!(out, "  Configuration · {change}")?;
    }
    notes(out, cmp)?;
    let whole = [a, b].map(|r| analysis::summarize(r, method));
    for ((label, r), summary) in [("Baseline", a), ("Latest", b)].into_iter().zip(&whole) {
        writeln!(out, "\n{label} · {}", billing_note(r.run().model.provider))?;
        metrics(out, summary, r.run().simulated)?;
    }
    writeln!(
        out,
        "\nMean task scores · practical threshold {:.1} pp",
        cmp.threshold * 100.
    )?;
    for d in &cmp.groups {
        group(out, d, &whole, b.run().plan.repeats)?;
    }
    if let (Some(x), Some(y)) = (cmp.old_gap, cmp.new_gap) {
        writeln!(
            out,
            "Replay minus fresh: {:+.1} → {:+.1} pp",
            100. * x,
            100. * y
        )?;
    }
    Ok(())
}

fn group(out: &mut impl Write, d: &Delta, whole: &[Summary; 2], repeats: u8) -> Result<()> {
    write!(
        out,
        "  {:6} {:16} ",
        d.track.label(),
        d.category.as_deref().unwrap_or("all categories"),
    )?;
    if d.usable == d.tasks && !d.before_coverage.partial() && !d.after_coverage.partial() {
        write!(
            out,
            "{:>6} ({}) → {:>6} ({}) · {}/{} slots",
            percent(d.before),
            d.before_coverage.label(),
            percent(d.after),
            d.after_coverage.label(),
            d.usable,
            d.tasks
        )?;
    } else {
        // Both means rest on the matched slots only. Never print one of
        // them beside the count of all the graded answers of its run.
        write!(
            out,
            "{:>6} → {:>6} on {}/{} matched slots · PARTIAL {} graded before, {} after",
            percent(d.before),
            percent(d.after),
            d.usable,
            d.tasks,
            graded(d.before_coverage),
            graded(d.after_coverage)
        )?;
        let [before, after] = whole.each_ref().map(|summary| {
            let own = |g: &&Aggregate| {
                g.track == d.track && g.category == d.category && g.skill.is_none()
            };
            percent(summary.groups.iter().find(own).and_then(|g| g.mean))
        });
        if before != percent(d.before) || after != percent(d.after) {
            write!(out, " · every graded answer {before} → {after}")?;
        }
    }
    if let Some(matched) = d.matched_attempts {
        write!(
            out,
            " · {matched}/{} matched attempts",
            d.before_coverage.total
        )?;
    }
    if let Some(effect) = d.effect {
        write!(
            out,
            " · {:+.1} pp{}",
            effect * 100.,
            if d.material == Some(true) {
                " (meets practical threshold)"
            } else {
                ""
            }
        )?;
    }
    if let Some(ci) = d.interval {
        write!(
            out,
            " · exploratory 95% bootstrap [{:+.1}, {:+.1}] pp",
            ci.low * 100.,
            ci.high * 100.
        )?;
    } else {
        write!(
            out,
            " · interval unavailable ({})",
            d.interval_reason.unwrap_or("insufficient information")
        )?;
    }
    if d.track == Track::Replay {
        write!(out, " · {}", exact(d, repeats))?;
    }
    writeln!(out)?;
    Ok(())
}

/// The exact test of a group, or why there is none.
fn exact(d: &Delta, repeats: u8) -> String {
    match Certainty::of(d, repeats) {
        Certainty::SeveralAttempts => {
            "no exact test, because it needs a single attempt per question".into()
        }
        Certainty::NoPairs => {
            "no exact test, because no question was graded the same way in both runs".into()
        }
        Certainty::NoMoves => "no answer moved between full credit and less".into(),
        Certainty::Tested {
            lost,
            gained,
            p,
            clear,
        } => {
            let holm = d.adjusted_p.map(|p| format!(" · Holm p={p:.6}"));
            let result = if clear {
                "full-credit difference at 5%"
            } else {
                "inconclusive"
            };
            format!(
                "{lost} lost full credit, {gained} gained it · McNemar p={p:.6}{} · {result}",
                holm.unwrap_or_default()
            )
        }
    }
}

/// The score of a category in one snapshot, never without its coverage.
pub fn group_scores(r: &Record, method: Option<Method>) -> impl Fn(Track, &str) -> Option<String> {
    let summary = analysis::summarize(r, method);
    move |track, category| {
        let own = |g: &&Aggregate| {
            g.track == track && g.category.as_deref() == Some(category) && g.skill.is_none()
        };
        let group = summary.groups.iter().find(own)?;
        Some(format!(
            "{} · {}",
            percent(group.mean),
            group.coverage().label()
        ))
    }
}

/// The scores of a category in both snapshots, on what can be compared.
pub fn matched_scores(cmp: &Comparison) -> impl Fn(Track, &str) -> Option<String> {
    |track, category| {
        let own = |d: &&Delta| d.track == track && d.category.as_deref() == Some(category);
        let d = cmp.groups.iter().find(own)?;
        if d.usable == 0 {
            return Some("nothing to compare".into());
        }
        Some(format!(
            "{} → {} on {} of {}",
            percent(d.before),
            percent(d.after),
            d.usable,
            counted(d.tasks, "question")
        ))
    }
}

/// The scores by skill, of one snapshot or of two side by side.
pub fn skills(
    out: &mut impl Write,
    earlier: Option<&Record>,
    r: &Record,
    method: Option<Method>,
) -> Result<()> {
    let by_skill = |r: &Record| {
        let mut groups = analysis::summarize(r, method).groups;
        groups.retain(|g| g.skill.is_some());
        groups
    };
    let (groups, before) = (by_skill(r), earlier.map(by_skill));
    let name = |g: &Aggregate| {
        let part = |name: &Option<String>| line(&readable(name.as_deref().unwrap_or_default()));
        format!("{} / {}", part(&g.category), part(&g.skill))
    };
    let widest = groups.iter().map(|g| name(g).chars().count()).max();
    let width = widest.unwrap_or(0).max(5);
    let repeated = r.run().plan.repeats > 1;
    let varies = |g: &Aggregate| format!("{:>6}", percent(g.repeat_variation));
    writeln!(
        out,
        "\n  {:width$}  Track   {}  Graded{}",
        "Skill",
        if before.is_some() {
            "Before    After"
        } else {
            " Score"
        },
        if repeated {
            "  Range within a question"
        } else {
            ""
        }
    )?;
    for g in &groups {
        let same = |old: &&Aggregate| {
            old.track == g.track && old.category == g.category && old.skill == g.skill
        };
        let old = before.as_ref().and_then(|all| all.iter().find(same));
        let both = |of: &dyn Fn(&Aggregate) -> String| match old {
            Some(old) => format!("{} → {}", of(old), of(g)),
            None => of(g),
        };
        let range = if repeated {
            format!("  {}", both(&varies))
        } else {
            String::new()
        };
        writeln!(
            out,
            "  {:width$}  {:6}  {}  {}{range}",
            name(g),
            readable(g.track.label()),
            both(&|g| format!("{:>6}", percent(g.mean))),
            both(&|g| graded(g.coverage())),
        )?;
        if let Some(limit) = g.saturation {
            writeln!(out, "    {limit} · such a skill may not show a change")?;
        }
    }
    writeln!(
        out,
        "\nEach score uses every graded answer of its snapshot."
    )?;
    if repeated {
        writeln!(
            out,
            "The range is the highest minus the lowest score of the attempts at a question, averaged over the questions."
        )?;
    }
    Ok(())
}

/// The first run should lead with the actual answers. The saved studies
/// still support the complete statistical breakdown in the compare command.
pub fn demo(out: &mut impl Write, a: &Record, b: &Record) -> Result<()> {
    let cmp = analysis::compare(a, b, None, 0.05)?;
    let reading = Reading::new(Some(a), b, None, None);
    writeln!(out)?;
    verdict(out, &reading, &cmp)?;
    writeln!(out, "\nSimulated mean scores · baseline to latest")?;
    for group in cmp.groups.iter().filter(|g| g.category.is_none()) {
        writeln!(
            out,
            "  {:6} {} ({}) → {} ({})",
            group.track.label(),
            percent(group.before),
            group.before_coverage.label(),
            percent(group.after),
            group.after_coverage.label()
        )?;
    }
    reading.changes(out, &cmp, &reading.failures())
}

pub fn calibration(out: &mut impl Write, profile: &analysis::Profile) -> Result<()> {
    writeln!(
        out,
        "{}Fresh difficulty profile · {:?} · {} · {} duplicate prompts excluded",
        if profile.simulated {
            "SIMULATED · "
        } else {
            ""
        },
        profile.model,
        profile.method.label(),
        profile.duplicates
    )?;
    if profile.levels.is_empty() {
        writeln!(
            out,
            "  No Fresh questions in these snapshots, so there is nothing to profile. Fixed collections are Replay only."
        )?;
    }
    for level in &profile.levels {
        if let Some(msg) = level.saturation {
            writeln!(out, "  {msg} · exploratory signal")?;
        }
        let graded: usize = level.items.iter().map(|i| i.graded).sum();
        let attempts: usize = level.items.iter().map(|i| i.attempts).sum();
        let interval = level.interval.map_or_else(
            || "unavailable".into(),
            |x| format!("{} to {}", percent(Some(x.low)), percent(Some(x.high))),
        );
        writeln!(
            out,
            "  {}/{} · level {} · mean {} · full credit {} · {}/{} tasks · {graded}/{attempts} graded responses · 95% interval {interval}",
            level.category,
            level.skill,
            level.difficulty,
            percent(level.mean),
            percent(level.pass_rate),
            level.graded_tasks,
            level.items.len()
        )?;
    }
    writeln!(out, "{}", profile.limitations)?;
    Ok(())
}

pub fn history(
    out: &mut impl Write,
    history: &History,
    model: Option<&str>,
    threshold: f64,
) -> Result<()> {
    if !history.cache_available {
        writeln!(
            out,
            "Index unavailable. Read snapshots directly. Use history --rebuild to recover."
        )?;
    }
    for file in &history.pending {
        writeln!(
            out,
            "In progress or interrupted · {file:?} · after stopping, use modelshot recover {file:?}"
        )?;
    }
    let mut series = std::collections::BTreeMap::new();
    for row in &history.entries {
        if model.is_some_and(|s| s != row.model) {
            continue;
        }
        writeln!(
            out,
            "{} {}{} / {:?} · {} · replay {} ({}) · fresh {} ({}) · {:?}",
            utc(row.time_ms),
            if row.simulated { "SIMULATED " } else { "" },
            row.provider,
            row.model,
            if row.partial() {
                format!("{} · PARTIAL", row.kind)
            } else {
                row.kind.clone()
            },
            percent(row.replay),
            row.replay_coverage.label(),
            percent(row.fresh),
            row.fresh_coverage.label(),
            row.path
        )?;
        if let (Some(key), Some(score)) = (&row.series, row.replay) {
            let scores = series.entry((&row.model, key)).or_insert_with(Vec::new);
            scores.push(score);
        }
    }
    if history.entries.is_empty() {
        writeln!(out, "No snapshots in the personal history directory.")?;
    } else if let Some(name) = model
        && !history.entries.iter().any(|row| row.model == name)
    {
        writeln!(
            out,
            "No snapshots of model {name:?}. Leave out --model to list every name."
        )?;
    }
    for ((name, _), scores) in series {
        if let Some(t) = analysis::trend(&scores, threshold) {
            writeln!(
                out,
                "Trend {name:?} ({} comparable runs) · slope {:+.2} pp/run · largest step {:+.1} pp · max drawdown {:.1} pp · {} (descriptive only)",
                scores.len(),
                100. * t.slope_per_run,
                100. * t.largest_step,
                100. * t.max_drawdown,
                if t.abrupt {
                    "abrupt change"
                } else if t.gradual {
                    "gradual change"
                } else if t.drawdown {
                    "peak-to-trough drop"
                } else {
                    "below threshold"
                }
            )?;
        }
    }
    for path in &history.duplicates {
        writeln!(out, "Duplicate snapshot counted once · {path:?}")?;
    }
    for path in &history.invalid {
        writeln!(out, "Invalid or unreadable snapshot: {path:?}")?;
    }
    Ok(())
}
