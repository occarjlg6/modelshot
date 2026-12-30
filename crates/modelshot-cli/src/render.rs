use crate::{
    common::{DEFAULT_THRESHOLD, Result, plain},
    reading::answers::{Reading, SAME, line},
};
use modelshot_core::{
    analysis::{self, Aggregate, Comparison, Coverage, Delta, Summary},
    bench::{Rubric, Track},
    study::{ExecutionStatus, Grade, Kind, Method, Record, Run, Status},
};
use modelshot_engine::{
    billing_note,
    display::{amount, compressed, counted, design, path as shown, settings, statuses, value},
    names::{self, benchmark, readable},
    storage::utc,
    told::{self, Finding},
    view::{Certainty, Filter, Row, tally},
};
use std::{io::Write, path::Path};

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

/// How many answers were right in another form and how many gave no clear
/// answer, in both runs. Nothing is said of a count that is zero in both.
fn missed(before: Coverage, after: Coverage) -> String {
    [
        ("format-only misses", before.format_only, after.format_only),
        ("unclear", before.unclear, after.unclear),
    ]
    .into_iter()
    .filter(|(_, before, after)| before + after > 0)
    .map(|(name, before, after)| format!(" · {name} {before} → {after}"))
    .collect()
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

fn metrics(out: &mut impl Write, summary: &Summary, run: &Run) -> Result<()> {
    let op = &summary.operations;
    // Questions that nobody asked have no response to count.
    let unasked = [
        Status::Missing,
        Status::BudgetSkipped,
        Status::Cancelled,
        Status::NotSent,
    ];
    let unasked: usize = unasked.iter().filter_map(|s| op.status.get(s)).sum();
    writeln!(
        out,
        "{} · responses {} · retries {} · {}",
        summary.coverage().label(),
        op.responses - unasked,
        op.retries,
        statuses(op)
    )?;
    if !run.simulated {
        writeln!(
            out,
            "{} · median {} · p95 {}{}",
            amount(op, run.model.provider),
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
        // A request without an answer brought no verdict that could be unusable.
        let op = &j.operations;
        let complete = op.status.get(&Status::Complete).copied();
        let silent = op.responses - complete.unwrap_or(0);
        let mut facts = vec![counted(op.responses + op.retries, "request")];
        if silent + op.retries > 0 {
            facts.push(format!("{} without a complete answer", silent + op.retries));
        }
        if j.failed_verdicts > silent {
            facts.push(counted(j.failed_verdicts - silent, "unusable verdict"));
        }
        facts.push(amount(op, j.provider));
        let provider = j.provider.name();
        writeln!(
            out,
            "  AI judge history · {provider} · {}",
            facts.join(" · ")
        )?;
        writeln!(out, "    {}", billing_note(j.provider))?;
    }
    for identity in &op.identities {
        writeln!(
            out,
            "  Returned {} · version {} · fingerprint {} · host {} · local digest {}{}",
            value(identity.returned.as_deref()),
            value(identity.version.as_deref()),
            value(identity.fingerprint.as_deref()),
            value(identity.host.as_deref()),
            value(identity.local_digest.as_deref()),
            compressed(identity.quantization.as_deref())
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
    if !run.simulated && !silent.is_empty() {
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

/// What a snapshot is and what it shows, for the commands that save one. The
/// name leads the next command to it.
pub fn summary(out: &mut impl Write, r: &Record, name: &str) -> Result<()> {
    let command = format!("modelshot inspect {name}");
    let reading = Reading::new(None, r, None, Some(command));
    opening(out, r, &reading)?;
    details(out, r, None, None)?;
    next(out, &reading, name, false)
}

/// What kind of run it was, in the words for people.
fn kind(r: &Record) -> String {
    names::kind(&format!("{:?}", r.run().kind)).into()
}

/// Which snapshot this is and what it shows.
pub fn opening(out: &mut impl Write, r: &Record, reading: &Reading) -> Result<()> {
    let run = r.run();
    writeln!(
        out,
        "\n{}{} / {:?} · {} · {}",
        if run.simulated { "SIMULATED · " } else { "" },
        run.model.provider.name(),
        run.model.requested,
        kind(r),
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
    if let Some(easy) = told::easy(r, reading.method) {
        writeln!(out, "{easy}")?;
    }
    Ok(())
}

/// The command that shows what changed between two snapshots.
pub fn next_of_pair(out: &mut impl Write, reading: &Reading) -> Result<()> {
    let view = &reading.view;
    let Some(command) = &reading.command else {
        return Ok(());
    };
    if view.count(Filter::All) == 0 || reading.same() {
        return Ok(());
    }
    let next = match view.count(Filter::Changed) {
        0 => format!("Compare the words of the answers with {command} --diff"),
        1 => format!("Read the answer that changed with {command} --only changed --text"),
        n => format!("Read the {n} answers that changed with {command} --only changed --text"),
    };
    writeln!(out, "{next}")?;
    Ok(())
}

/// The commands that show what matters most in a snapshot, by its `name`. One
/// that is `listed` below needs no command for the list.
pub fn next(out: &mut impl Write, reading: &Reading, name: &str, listed: bool) -> Result<()> {
    let view = &reading.view;
    let Some(command) = &reading.command else {
        return Ok(());
    };
    if view.rows.is_empty() {
        return Ok(());
    }
    let [below, waiting, ungraded] =
        [Filter::Below, Filter::Waiting, Filter::Ungraded].map(|filter| view.count(filter));
    if below > 0 {
        writeln!(
            out,
            "Read what lost points with {command} --only below --text"
        )?;
    }
    if waiting > 0 {
        writeln!(
            out,
            "Grade what waits for a person with modelshot review {name}"
        )?;
    }
    // Those that wait have no grade either, and their line stands above.
    if ungraded > waiting {
        let them = match ungraded {
            1 => "the answer".to_owned(),
            n => format!("the {n} answers"),
        };
        writeln!(
            out,
            "See {them} without a grade with {command} --only ungraded --list"
        )?;
    }
    if below + waiting + ungraded == 0 && !listed {
        writeln!(out, "See every answer on one line with {command} --list")?;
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

/// The benchmark, the settings and the scores of a snapshot. Whoever inspects
/// its file also sees where everything comes from and every category.
pub fn details(
    out: &mut impl Write,
    r: &Record,
    method: Option<Method>,
    file: Option<&Path>,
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
        "Seed {} · fresh seed {} · {} per question",
        run.plan.replay_seed,
        run.plan.fresh_seed,
        counted(run.plan.repeats.into(), "attempt")
    )?;
    writeln!(out, "{}", billing_note(run.model.provider))?;
    if let Some(file) = file {
        writeln!(out, "File {}", shown(file))?;
        origin(out, r)?;
    }
    let summary = analysis::summarize(r, method);
    for group in &summary.groups {
        if group.skill.is_some() || file.is_none() && group.category.is_some() {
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
    metrics(out, &summary, run)
}

/// Where the answers and the questions come from.
fn origin(out: &mut impl Write, r: &Record) -> Result<()> {
    let run = r.run();
    if run.simulated {
        writeln!(
            out,
            "The answers are scripted. They do not measure a real model."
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
                    "\n  {} · differs · {before} in both, with other questions, notes or grading methods",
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
        "{}Comparing two snapshots · {} / {:?} → {} / {:?}",
        if old.simulated { "SIMULATED · " } else { "" },
        old.model.provider.name(),
        old.model.requested,
        new.model.provider.name(),
        new.model.requested
    )?;
    for (label, r) in [("Baseline     ", a), ("This snapshot", b)] {
        let run = r.run();
        writeln!(
            out,
            "  {label} {} · ID {} · {}",
            utc(run.created_ms),
            &r.id()[..8],
            kind(r)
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
    if reading.same() {
        writeln!(out, "{SAME}")?;
        return tallies(out, reading);
    }
    let moves = reading.moves(cmp);
    finding(out, &told::comparison(&moves))?;
    let whole = |d: &&Delta| d.category.is_none() && d.track == Track::Replay;
    if let Some(replay) = cmp.groups.iter().find(whole) {
        let told = told::certainty(Certainty::of(cmp, replay));
        writeln!(out, "Exact test: {}. {}", told.title, told.detail)?;
    }
    tallies(out, reading)
}

/// What changed, for the commands that made one of the two snapshots. The
/// command compares the same two, to name the next one.
pub fn comparison(out: &mut impl Write, a: &Record, b: &Record, command: String) -> Result<()> {
    let cmp = compared(a, b, None, DEFAULT_THRESHOLD)?;
    let reading = Reading::new(Some(a), b, None, Some(command));
    identities(out, a, b)?;
    verdict(out, &reading, &cmp)?;
    next_of_pair(out, &reading)?;
    brief(out, a, b, &cmp, None)?;
    changed(out, &reading, &reading.view.listed(Filter::Changed, ""))?;
    more(out, &reading)
}

/// The answers that changed, or that there are none.
pub fn changed(out: &mut impl Write, reading: &Reading, rows: &[&Row]) -> Result<()> {
    let same = reading.same() || reading.view.count(Filter::All) == 0;
    if !same && !rows.iter().any(|row| row.changed) {
        writeln!(out, "\n{UNCHANGED}")?;
    }
    reading.changes(out, rows)
}

pub const UNCHANGED: &str = "No answer changed its score or the way it is graded.";

/// Where everything is that a short comparison leaves out.
pub fn more(out: &mut impl Write, reading: &Reading) -> Result<()> {
    if let Some(command) = &reading.command {
        writeln!(
            out,
            "\nSee every score, both runs in full and the answers that did not change with {command} --details"
        )?;
    }
    Ok(())
}

/// The notes and the scores of both tracks. The rest of the numbers waits for
/// whoever asks for the details.
pub fn brief(
    out: &mut impl Write,
    a: &Record,
    b: &Record,
    cmp: &Comparison,
    method: Option<Method>,
) -> Result<()> {
    writeln!(out)?;
    notes(out, cmp)?;
    let differ = match cmp.other_changes {
        0 => None,
        1 => Some("1 setting or fact of the two runs differs. --details shows it.".into()),
        n => Some(format!(
            "{n} settings or facts of the two runs differ. --details lists them."
        )),
    };
    if let Some(differ) = differ {
        writeln!(out, "  Note: {differ}")?;
    }
    let whole = [a, b].map(|r| analysis::summarize(r, method));
    for d in cmp.groups.iter().filter(|d| d.category.is_none()) {
        track(out, d, &whole, cmp.threshold)?;
    }
    Ok(())
}

/// Both scores of a track on one line, never without their coverage.
fn track(out: &mut impl Write, d: &Delta, whole: &[Summary; 2], threshold: f64) -> Result<()> {
    write!(out, "  {:6} ", readable(d.track.label()))?;
    if d.complete() {
        write!(out, "{}", both(d))?;
    } else if d.usable == 0 {
        write!(out, "nothing to compare{}", partial(d, whole))?;
    } else {
        write!(
            out,
            "{:>6} → {:>6} {}{}",
            percent(d.before),
            percent(d.after),
            basis(d),
            partial(d, whole)
        )?;
    }
    if let Some(effect) = d.effect {
        write!(out, " · {:+.1} pp", effect * 100.)?;
        if d.material == Some(true) && threshold != DEFAULT_THRESHOLD {
            write!(
                out,
                ", which reaches your threshold of {:.1} pp",
                threshold * 100.
            )?;
        }
    }
    writeln!(out)?;
    Ok(())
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
    let reasoned = cmp.reasoning.as_ref().and_then(told::reasoning);
    let other = cmp.other_model.as_ref().map(told::other_model);
    for clue in other.into_iter().chain(reasoned) {
        writeln!(out, "  Note: {clue}")?;
    }
    // The first lines have already told apart the content and the format.
    let told = |warning: &&String| !warning.contains("with a format violation");
    for warning in cmp.warnings.iter().filter(told) {
        writeln!(out, "  Note: {warning}")?;
    }
    writeln!(out, "  Note: {CAUTION}")?;
    Ok(())
}

const CAUTION: &str = "Observed changes cannot establish permanent degradation, contamination or a change in model weights.";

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
    for ((label, r), summary) in [("Earlier snapshot", a), ("Later snapshot", b)]
        .into_iter()
        .zip(&whole)
    {
        writeln!(out, "\n{label} · {}", billing_note(r.run().model.provider))?;
        metrics(out, summary, r.run())?;
    }
    writeln!(
        out,
        "\nMean task scores · practical threshold {:.1} pp",
        cmp.threshold * 100.
    )?;
    let shared = [Track::Replay, Track::Fresh].map(|track| (track, one_reason(cmp, track)));
    for d in &cmp.groups {
        let shared = shared.contains(&(d.track, d.interval_reason));
        group(out, cmp, d, &whole, shared)?;
    }
    for (track, reason) in shared {
        if let Some(reason) = reason {
            writeln!(
                out,
                "{} rows without an interval · {reason}",
                readable(track.label())
            )?;
        }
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

/// The reason that all groups of a track without an interval share. It stands
/// below the table once.
fn one_reason(cmp: &Comparison, track: Track) -> Option<&'static str> {
    let own = |d: &&Delta| d.track == track && d.interval.is_none();
    let reasons: Vec<_> = cmp.groups.iter().filter(own).collect();
    let first = reasons.first()?.interval_reason;
    let same = reasons.len() > 1 && reasons.iter().all(|d| d.interval_reason == first);
    first.filter(|_| same)
}

/// What both means of an incomplete group rest on. With several attempts a
/// question can count although most of its answers have no counterpart. Fresh
/// asks other questions of the same skills, so there those are what match.
pub fn basis(d: &Delta) -> String {
    let alike = if ungraded(d) { "" } else { " the same way" };
    match d.matched_attempts {
        None => "on the skills graded the same way in both runs".into(),
        Some(matched) => {
            let (matched, planned) = match d.several_attempts() {
                true => (matched, counted(d.before_coverage.total, "attempt")),
                false => (d.usable, counted(d.tasks, "question")),
            };
            let graded = if alike.is_empty() { "" } else { " graded" };
            format!("on {matched} of {planned}{graded}{alike}")
        }
    }
}

/// Whether a grade is missing in one of the runs.
fn ungraded(d: &Delta) -> bool {
    d.before_coverage.partial() || d.after_coverage.partial()
}

/// Both means of a complete group.
fn both(d: &Delta) -> String {
    format!(
        "{:>6} ({}) → {:>6} ({})",
        percent(d.before),
        d.before_coverage.label(),
        percent(d.after),
        d.after_coverage.label()
    )
}

/// What an incomplete group leaves out, and what its two scores do not say. Both means rest on the matched slots
/// only. Never print one of them beside the count of all the graded answers of
/// its run.
fn partial(d: &Delta, whole: &[Summary; 2]) -> String {
    let mut text = String::new();
    if ungraded(d) {
        text = format!(
            " · PARTIAL {} graded before, {} after",
            graded(d.before_coverage),
            graded(d.after_coverage)
        );
    }
    let [before, after] = whole.each_ref().map(|summary| {
        let own =
            |g: &&Aggregate| g.track == d.track && g.category == d.category && g.skill.is_none();
        percent(summary.groups.iter().find(own).and_then(|g| g.mean))
    });
    if before != percent(d.before) || after != percent(d.after) {
        text += &format!(" · every graded answer {before} → {after}");
    }
    text + &missed(d.before_coverage, d.after_coverage)
}

fn group(
    out: &mut impl Write,
    cmp: &Comparison,
    d: &Delta,
    whole: &[Summary; 2],
    shared: bool,
) -> Result<()> {
    write!(
        out,
        "  {:6} {:16} ",
        d.track.label(),
        d.category.as_deref().unwrap_or("all categories"),
    )?;
    if d.complete() {
        write!(out, "{} · {}", both(d), counted(d.tasks, "question"))?;
    } else {
        // The attempts have a count of their own below.
        let basis = match d.track {
            Track::Replay => format!("on {}/{} matched questions", d.usable, d.tasks),
            Track::Fresh => basis(d),
        };
        write!(
            out,
            "{:>6} → {:>6} {basis}{}",
            percent(d.before),
            percent(d.after),
            partial(d, whole)
        )?;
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
    } else if !shared {
        write!(
            out,
            " · interval unavailable ({})",
            d.interval_reason.unwrap_or("insufficient information")
        )?;
    }
    if d.track == Track::Replay {
        write!(out, " · {}", exact(cmp, d))?;
    }
    writeln!(out)?;
    Ok(())
}

/// The exact test of a group, or why there is none.
fn exact(cmp: &Comparison, d: &Delta) -> String {
    match Certainty::of(cmp, d) {
        Certainty::SameAnswers => {
            "no exact test, because both snapshots hold the same answers".into()
        }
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
            format,
            p,
            clear,
        } => {
            let form = match format {
                0 => String::new(),
                n => format!(" ({n} only for the format)"),
            };
            let holm = d.adjusted_p.map(|p| format!(" · Holm p={p:.6}"));
            let result = if clear {
                "change detected at 5%"
            } else {
                "no clear change"
            };
            format!(
                "{lost} lost full credit{form}, {gained} gained it · McNemar p={p:.6}{} · {result}",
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
        let missed = missed(d.before_coverage, d.after_coverage);
        if d.usable == 0 {
            return Some(format!("nothing to compare{missed}"));
        }
        Some(format!(
            "{} → {} {}{missed}",
            percent(d.before),
            percent(d.after),
            basis(d)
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
        let missed = match old {
            Some(old) => missed(old.coverage(), g.coverage()),
            None => {
                let parts = g.coverage().missed().into_iter();
                parts.map(|part| format!(" · {part}")).collect()
            }
        };
        writeln!(
            out,
            "  {:width$}  {:6}  {}  {}{range}{missed}",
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
    reading.pairs(out, &cmp)?;
    reading.changes(out, &reading.failures())?;
    writeln!(out, "\n{CAUTION}")?;
    Ok(())
}

pub fn calibration(out: &mut impl Write, profile: &analysis::Profile) -> Result<()> {
    writeln!(
        out,
        "{}Fresh difficulty profile · {:?} · {} · {} excluded",
        if profile.simulated {
            "SIMULATED · "
        } else {
            ""
        },
        profile.model,
        profile.method.label(),
        counted(profile.duplicates, "duplicate prompt")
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
