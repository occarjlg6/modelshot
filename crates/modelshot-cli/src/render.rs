use crate::Result;
use modelshot_core::{
    analysis::{self, Coverage, Summary},
    bench::{Rubric, Track},
    study::{ExecutionStatus, Grade, Method, Record, Status},
};
use modelshot_engine::{
    billing_note,
    display::{amount, metadata, number, settings, statuses, value},
    storage::{History, utc},
};
use std::io::Write;

fn percent(p: Option<f64>) -> String {
    p.map(|x| format!("{:.1}%", x * 100.))
        .unwrap_or_else(|| "—".into())
}

fn points(g: Option<&Grade>) -> String {
    if let Some((a, b)) = g.and_then(Grade::points) {
        format!("{a}/{b}")
    } else {
        "unscored".into()
    }
}

/// Any kind of whole number, "1 question" or "2 questions".
pub fn counted(n: impl std::fmt::Display, thing: &str) -> String {
    let n = n.to_string();
    format!("{n} {thing}{}", if n == "1" { "" } else { "s" })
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
            "{} · median {} · p95 {}",
            amount(op),
            milliseconds(op.median_ms),
            milliseconds(op.p95_ms)
        )?;
    }
    for (name, meter) in [
        ("input", &op.input),
        ("output", &op.output),
        ("reasoning", &op.reasoning),
    ] {
        if meter.known != 0 {
            writeln!(
                out,
                "  {name} tokens {} · coverage {}/{}",
                meter.total, meter.known, op.responses
            )?;
        }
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
    Ok(())
}

pub fn summary(
    out: &mut impl Write,
    r: &Record,
    method: Option<Method>,
    detail: bool,
) -> Result<()> {
    let run = r.run();
    let m = &run.model;
    writeln!(
        out,
        "\n{}{} / {:?} · {:?} · {}",
        if run.simulated { "SIMULATED · " } else { "" },
        m.provider.name(),
        m.requested,
        run.kind,
        utc(run.created_ms)
    )?;
    writeln!(
        out,
        "Seed {} · fresh seed {} · {} attempt(s) per task",
        run.plan.replay_seed, run.plan.fresh_seed, run.plan.repeats
    )?;
    writeln!(out, "{}", billing_note(m.provider))?;
    if detail {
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
        for row in settings(m) {
            writeln!(out, "  {row}")?;
        }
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

pub fn inspect(
    out: &mut impl Write,
    r: &Record,
    method: Option<Method>,
    task_id: Option<&str>,
    failures: bool,
) -> Result<()> {
    summary(out, r, method, true)?;
    let mut matched = false;
    let mut listed = false;
    for (t, o) in r.run().rows() {
        if task_id.is_some_and(|id| t.id != id) {
            continue;
        }
        matched = true;
        let Some(g) = o.effective(t, method) else {
            continue;
        };
        if failures && g.passed() == Some(true) {
            continue;
        }
        listed = true;
        writeln!(
            out,
            "\n{} #{} · {}/{} · level {} · {} · {}",
            t.id,
            o.attempt,
            t.category,
            t.skill,
            t.difficulty,
            g.method.label(),
            points(Some(&g))
        )?;
        writeln!(
            out,
            "  Prompt: {:?}\n  Expected: {:?}\n  Actual: {}\n  Reference: {:?}",
            t.prompt,
            t.reference,
            value(o.response.raw.as_deref()),
            t.rationale
        )?;
        for row in metadata(&o.response) {
            writeln!(out, "  {row}")?;
        }
        if let Some(d) = o.diagnostic(t, method) {
            writeln!(out, "  {}", d.label())?;
        }
        if o.format_only(t, method) {
            writeln!(
                out,
                "  Format-only miss · strict answer format was required."
            )?;
        }
        if let Some(reason) = o.unscored(&g) {
            // The status line above already names a request that never completed.
            if o.response.status == Status::Complete {
                writeln!(out, "  Unscored: {reason}")?;
            } else {
                writeln!(out, "  Unscored: no complete answer")?;
            }
        }
        for c in &g.criteria {
            writeln!(
                out,
                "  {}/{} {:?} · expected {:?}, got {:?} · {:?}",
                c.awarded, c.maximum, c.name, c.expected, c.actual, c.explanation
            )?;
        }
        if let Some(exec) = &o.execution {
            writeln!(
                out,
                "  Sandbox {:?} · {:?} · elapsed {} ms · seed {}",
                exec.backend,
                exec.status,
                number(exec.elapsed_ms),
                exec.seed
            )?;
            writeln!(
                out,
                "  Diagnostics {:?}\n  Stdout {:?}",
                exec.diagnostics, exec.stdout
            )?;
            if let Some(example) = exec.smallest_failure() {
                writeln!(
                    out,
                    "  Smallest observed failure · {} case {} · input {:?} · expected {}, got {:?}",
                    if example.diagnostic {
                        "diagnostic"
                    } else {
                        "scored"
                    },
                    example.case_number,
                    example.input,
                    example.expected,
                    example.actual
                )?;
            }
            if let Some(d) = &exec.reductions {
                writeln!(
                    out,
                    "  Unscored reduction probes · {:?} · {} cases · {} ms · diagnostics {:?}",
                    d.status,
                    d.cases.len(),
                    d.elapsed_ms,
                    d.diagnostics
                )?;
            }
            for (i, c) in exec.cases.iter().enumerate() {
                writeln!(out, "    Case {}: {:?} -> {}", i + 1, c.input, c.expected)?;
            }
        }
        for failed in &o.failed_judgments {
            writeln!(
                out,
                "  Unusable judge response (grade unchanged) {}",
                serde_json::to_string(failed)?
            )?;
        }
        if !o.reviews.is_empty() {
            writeln!(
                out,
                "  Original grade {}",
                serde_json::to_string(&o.original)?
            )?;
            for review in &o.reviews {
                writeln!(out, "  Review history {}", serde_json::to_string(review)?)?;
            }
        }
    }
    if !matched {
        return Err("no matching task ID".into());
    }
    if failures && !listed {
        writeln!(out, "\nEvery answer shown here earned full credit.")?;
    }
    Ok(())
}

pub fn comparison(
    out: &mut impl Write,
    a: &Record,
    b: &Record,
    method: Option<Method>,
    threshold: f64,
    failures: bool,
) -> Result<analysis::Comparison> {
    let cmp = analysis::compare(a, b, method, threshold)?;
    writeln!(
        out,
        "{}Comparison · {} / {:?} → {} / {:?}",
        if a.run().simulated {
            "SIMULATED · "
        } else {
            ""
        },
        a.run().model.provider.name(),
        a.run().model.requested,
        b.run().model.provider.name(),
        b.run().model.requested
    )?;
    for (name, (before, after)) in &cmp.fresh_mix {
        writeln!(out, "  Fresh operation · {name} · {before} → {after}")?;
    }
    for change in &cmp.configuration_changes {
        writeln!(out, "  Configuration · {change}")?;
    }
    for warning in &cmp.warnings {
        writeln!(out, "  Note: {warning}")?;
    }
    for (label, r) in [("Baseline", a), ("Latest", b)] {
        writeln!(out, "\n{label} · {}", billing_note(r.run().model.provider))?;
        metrics(out, &analysis::summarize(r, method), r.run().simulated)?;
    }
    writeln!(
        out,
        "\nMean task scores · practical threshold {:.1} pp",
        threshold * 100.
    )?;
    let whole = [a, b].map(|r| analysis::summarize(r, method));
    for d in &cmp.groups {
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
                let own = |g: &&analysis::Aggregate| {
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
        if let Some(p) = d.exact_p {
            write!(out, " · McNemar p={p:.6}")?;
            if let Some(adjusted) = d.adjusted_p {
                write!(out, " · Holm p={adjusted:.6}")?;
            }
            write!(
                out,
                " · {}",
                if d.adjusted_p.unwrap_or(p) <= 0.05 {
                    "full-credit difference at 5%"
                } else {
                    "inconclusive"
                }
            )?;
        }
        writeln!(out)?;
    }
    if let (Some(x), Some(y)) = (cmp.old_gap, cmp.new_gap) {
        writeln!(
            out,
            "Replay minus fresh: {:+.1} → {:+.1} pp",
            100. * x,
            100. * y
        )?;
    }
    replay_evidence(out, a, b, &cmp, method, failures)?;
    Ok(cmp)
}

/// The first run should lead with the actual answers. The saved studies
/// still support the complete statistical breakdown in the compare command.
pub fn demo(out: &mut impl Write, a: &Record, b: &Record) -> Result<()> {
    let cmp = analysis::compare(a, b, None, 0.05)?;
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
    replay_evidence(out, a, b, &cmp, None, true)
}

fn replay_evidence(
    out: &mut impl Write,
    a: &Record,
    b: &Record,
    cmp: &analysis::Comparison,
    method: Option<Method>,
    failures: bool,
) -> Result<()> {
    let drops = cmp
        .paired
        .iter()
        .filter(|p| matches!((p.before,p.after), (Some(x),Some(y)) if y+1e-12 < x))
        .count();
    let losses = cmp
        .paired
        .iter()
        .map(|p| p.lost_attempts.len())
        .sum::<usize>();
    writeln!(
        out,
        "\nExact replay pairs · {} · {} · fresh tasks are summarized by matched group only",
        counted(drops, "regressed task"),
        counted(losses, "newly ungraded attempt")
    )?;
    for ((task, x), (_, y)) in a.run().rows().zip(b.run().rows()) {
        if task.track != Track::Replay {
            continue;
        }
        let (old, new) = (x.effective(task, method), y.effective(task, method));
        let lost = old.as_deref().and_then(Grade::points).is_some()
            && new.as_deref().and_then(Grade::points).is_none();
        if failures && !lost && new.as_deref().and_then(Grade::passed) != Some(false) {
            continue;
        }
        let direction = match (&old, &new) {
            _ if lost => "Newly ungraded",
            (Some(l), Some(r)) if l.method == r.method => match (l.fraction(), r.fraction()) {
                (Some(i), Some(j)) if i > j => "Regressed",
                (Some(i), Some(j)) if i < j => "Improved",
                (Some(_), Some(_)) => "Unchanged",
                _ => "Unscored",
            },
            _ => "Unpaired",
        };
        writeln!(
            out,
            "\n{direction}  {} #{}  {} → {}",
            task.id,
            x.attempt,
            points(old.as_deref()),
            points(new.as_deref())
        )?;
        writeln!(
            out,
            "  Expected: {:?}\n  Previous: {}\n  Actual:   {}",
            task.reference,
            value(x.response.raw.as_deref()),
            value(y.response.raw.as_deref())
        )?;
        if y.response.status != Status::Complete {
            writeln!(out, "  Status: {}", y.response.status.label())?;
        }
        if y.format_only(task, method) {
            writeln!(
                out,
                "  Format-only miss · the strict score includes response format."
            )?;
        }
        for (label, o, g) in [("Previous", x, &old), ("Latest", y, &new)] {
            if let Some(g) = g {
                if let Some(why) = o.unscored(g) {
                    writeln!(out, "  {label} · {why}")?;
                }
                for c in g.criteria.iter().filter(|c| c.awarded < c.maximum) {
                    writeln!(
                        out,
                        "  {label} lost {} · {:?}: {:?} · expected {:?}, got {:?}",
                        c.maximum - c.awarded,
                        c.name,
                        c.explanation,
                        c.expected,
                        c.actual
                    )?;
                }
            }
        }
        writeln!(out, "  Reference: {:?}", task.rationale)?;
    }
    writeln!(
        out,
        "\nObserved changes cannot establish permanent degradation, contamination or a change in model weights."
    )?;
    Ok(())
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

/// Text broken at spaces, so that a terminal does not cut words. A list goes
/// on below its first word, and code stays as it is typed.
pub fn wrapped(text: &str, width: usize) -> String {
    let mut lines = Vec::new();
    for line in text.lines() {
        if line.starts_with("    ") {
            lines.push(line.to_owned());
            continue;
        }
        let words = line.trim_start();
        let mark = match words.split_once(' ') {
            Some(("-", _)) => 2,
            Some((first, _)) if first.strip_suffix('.').is_some_and(numbers) => first.len() + 1,
            _ => 0,
        };
        let start = " ".repeat(line.len() - words.len());
        let next = format!("{start}{}", " ".repeat(mark));
        let mut row = start;
        let mut empty = true;
        for word in words.split(' ') {
            if !empty && row.chars().count() + 1 + word.chars().count() > width {
                lines.push(std::mem::replace(&mut row, next.clone()));
                empty = true;
            }
            if !empty {
                row.push(' ');
            }
            row.push_str(word);
            empty = false;
        }
        lines.push(row);
    }
    lines.join("\n")
}

fn numbers(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::wrapped;

    #[test]
    fn a_terminal_gets_whole_words_and_lists_that_line_up() {
        let text = "Seed\n\nThe same number gives the same questions again.\n\n- Empty: the date and the time decide.\n12. Then choose Review snapshot.\n    modelshot capture --seed 7 --provider ollama --model llama";
        assert_eq!(
            wrapped(text, 24),
            "Seed\n\nThe same number gives\nthe same questions\nagain.\n\n- Empty: the date and\n  the time decide.\n12. Then choose Review\n    snapshot.\n    modelshot capture --seed 7 --provider ollama --model llama"
        );
        assert_eq!(wrapped(text, 500), text);
    }
}
