use crate::Result;
use modelshot_core::{
    analysis::{self, Operations, Summary},
    bench::Track,
    study::{Grade, Method, Record, Status},
};
use modelshot_engine::{
    billing_note,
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

fn value(s: Option<&str>) -> String {
    s.map_or_else(|| "unknown".into(), |v| format!("{v:?}"))
}

fn amount(op: &Operations) -> String {
    match op.known_usd {
        None => "Exact spending unavailable".into(),
        Some(d) if op.unreported != 0 || op.linked_billing => format!(
            "USD {d} reported only ({} unreported attempts or linked upstream charges, total unavailable)",
            op.unreported
        ),
        Some(d) => format!(
            "USD {d} reported by OpenRouter for {} responses",
            op.charges
        ),
    }
}

fn metrics(out: &mut impl Write, summary: &Summary) -> Result<()> {
    let op = &summary.operations;
    writeln!(
        out,
        "Responses {} · retries {} · {:?}",
        op.responses, op.retries, op.status
    )?;
    writeln!(
        out,
        "{} · median {} ms · p95 {} ms",
        amount(op),
        op.median_ms.map_or("unknown".into(), |v| v.to_string()),
        op.p95_ms.map_or("unknown".into(), |v| v.to_string())
    )?;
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
            "  AI judge history · {} · {} responses · {} unusable verdicts · {}",
            j.provider.name(),
            j.operations.responses,
            j.failed_verdicts,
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
        writeln!(out, "Settings {m:?}")?;
    }
    let summary = analysis::summarize(r, method);
    for group in &summary.groups {
        if group.skill.is_some() || !detail && group.category.is_some() {
            continue;
        }
        writeln!(
            out,
            "  {:6} {:16} mean {:>6} · full credit {:>6} · {}/{} graded responses",
            group.track.label(),
            group.category.as_deref().unwrap_or("all categories"),
            percent(group.mean),
            percent(group.pass_rate),
            group.scored_responses,
            group.responses
        )?;
    }
    metrics(out, &summary)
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
    for (t, o) in r.run().rows() {
        if task_id.is_some_and(|id| t.id != id) {
            continue;
        }
        matched = true;
        let Some(g) = o.effective(t, method) else {
            continue;
        };
        if failures && g.passed() != Some(false) {
            continue;
        }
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
        writeln!(
            out,
            "  {:?} · returned {} · version {} · request ID {}",
            o.response.status,
            value(o.response.returned_model.as_deref()),
            value(o.response.model_version.as_deref()),
            value(o.response.request_id.as_deref())
        )?;
        writeln!(
            out,
            "  Fingerprint {} · local digest {} · host {} · finish {}",
            value(o.response.system_fingerprint.as_deref()),
            value(o.response.local_digest.as_deref()),
            value(o.response.serving_provider.as_deref()),
            value(o.response.finish_reason.as_deref())
        )?;
        writeln!(
            out,
            "  Latency {:?} ms · usage {:?} · prior failures {:?}",
            o.response.latency_ms, o.response.usage, o.response.prior_failures
        )?;
        if let Some(reason) = &g.unscored {
            writeln!(out, "  Unscored: {reason}")?;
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
                "  Sandbox {:?} · {:?} · elapsed {:?} ms · seed {}",
                exec.backend, exec.status, exec.elapsed_ms, exec.seed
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
                "  Unusable judge response (grade unchanged) {failed:?}"
            )?;
        }
        if !o.reviews.is_empty() {
            writeln!(out, "  Original grade: {:#?}", o.original)?;
            for review in &o.reviews {
                writeln!(out, "  Review history: {review:?}")?;
            }
        }
    }
    if !matched {
        return Err("no matching task ID".into());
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
) -> Result<()> {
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
    for change in &cmp.configuration_changes {
        writeln!(out, "  Changed {change}")?;
    }
    for warning in &cmp.warnings {
        writeln!(out, "  Note: {warning}")?;
    }
    for (label, r) in [("Baseline", a), ("Latest", b)] {
        writeln!(out, "\n{label} · {}", billing_note(r.run().model.provider))?;
        metrics(out, &analysis::summarize(r, method))?;
    }
    writeln!(
        out,
        "\nMean task scores · practical threshold {:.1} pp",
        threshold * 100.
    )?;
    for d in &cmp.groups {
        write!(
            out,
            "  {:6} {:16} {:>6} → {:>6} · {}/{} slots",
            d.track.label(),
            d.category.as_deref().unwrap_or("all categories"),
            percent(d.before),
            percent(d.after),
            d.usable,
            d.tasks
        )?;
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
                " · 95% bootstrap [{:+.1}, {:+.1}] pp",
                ci.low * 100.,
                ci.high * 100.
            )?;
        } else {
            write!(out, " · interval unavailable")?;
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
    writeln!(
        out,
        "\nExact replay pairs · fresh tasks are summarized by matched group only"
    )?;
    for ((task, x), (_, y)) in a.run().rows().zip(b.run().rows()) {
        if task.track != Track::Replay {
            continue;
        }
        let (old, new) = (x.effective(task, method), y.effective(task, method));
        if failures && new.as_deref().and_then(Grade::passed) != Some(false) {
            continue;
        }
        let direction = match (&old, &new) {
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
            writeln!(out, "  Status: {:?}", y.response.status)?;
        }
        for (label, g) in [("Previous", &old), ("Latest", &new)] {
            if let Some(g) = g {
                if let Some(why) = &g.unscored {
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
    for level in &profile.levels {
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
            "{} {}{} / {:?} · {} · replay {} · fresh {} · {:?}",
            utc(row.time_ms),
            if row.simulated { "SIMULATED " } else { "" },
            row.provider,
            row.model,
            row.kind,
            percent(row.replay),
            percent(row.fresh),
            row.path
        )?;
        if let (Some(key), Some(score)) = (&row.series, row.replay) {
            let scores = series.entry((&row.model, key)).or_insert_with(Vec::new);
            scores.push(score);
        }
    }
    if history.entries.is_empty() {
        writeln!(out, "No snapshots in the personal history directory.")?;
    }
    for ((name, _), scores) in series {
        if let Some(t) = analysis::trend(&scores, threshold) {
            writeln!(
                out,
                "Trend {name:?} ({} comparable runs) · slope {:+.2} pp/run · largest step {:+.1} pp · {} (descriptive only)",
                scores.len(),
                100. * t.slope_per_run,
                100. * t.largest_step,
                if t.abrupt {
                    "abrupt change"
                } else if t.gradual {
                    "gradual change"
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
