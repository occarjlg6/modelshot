//! Asking a model, or taking in answers that somebody collected by hand.
use crate::{
    common::{DEFAULT_THRESHOLD, Result, preflight_output, save, study},
    options::{CaptureOptions, Suite, Target, subject},
    render, stop,
};
use clap::Args;
use modelshot_core::{
    analysis,
    bench::Plan,
    study::{self, Model, Provider, Record, Subject, now_ms},
};
use modelshot_engine::{
    Capture, Permissions, billing_note,
    display::path as shown,
    estimate, manual, schedule,
    storage::{Home, utc},
};
use std::io::{self, Write};
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime};

#[derive(Args)]
pub struct Snapshot {
    #[command(flatten)]
    suite: Suite,
    #[command(flatten)]
    target: Target,
    #[command(flatten)]
    options: CaptureOptions,
}

impl Snapshot {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        let prefs = Home::discover()?.settings()?;
        let job = Capture {
            model: self.target.resolve(&prefs, None)?,
            plan: self.suite.plan(&prefs)?,
            parent_id: None,
            answers: None,
        };
        capture(out, job, Some(&self.target), &self.options)?;
        Ok(())
    }
}

#[derive(Args)]
pub struct Recheck {
    /// The snapshot to repeat: a file, the start of an ID, latest or baseline
    #[arg(value_name = "SNAPSHOT")]
    baseline: PathBuf,
    /// The number that decides the Fresh questions, generated if omitted
    #[arg(long)]
    fresh_seed: Option<u64>,
    #[command(flatten)]
    target: Target,
    #[command(flatten)]
    options: CaptureOptions,
}

impl Recheck {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        let old = study(&self.baseline)?;
        let target = self.target;
        let model = target.resolve(&Home::discover()?.settings()?, Some(&old))?;
        let plan = recheck_plan(out, &old, self.fresh_seed)?;
        let job = Capture {
            model,
            plan,
            parent_id: Some(old.id().into()),
            answers: None,
        };
        if let Some(new) = capture(out, job, Some(&target), &self.options)? {
            if old.run().simulated == new.run().simulated {
                render::comparison(out, &old, &new, None, DEFAULT_THRESHOLD, true)?;
            } else {
                writeln!(
                    out,
                    "Skipped paired analysis across simulated and real runs."
                )?;
            }
        }
        Ok(())
    }
}

#[derive(Args)]
pub struct Watch {
    /// The snapshot to repeat: a file, the start of an ID, latest or baseline
    #[arg(value_name = "SNAPSHOT")]
    baseline: PathBuf,
    /// How long to wait between runs, such as 30m, 6h or 1d
    #[arg(long)]
    every: String,
    /// Maximum additional snapshots. Required for remote providers
    #[arg(long)]
    runs: Option<u32>,
    /// Start with a run now, instead of after the first interval
    #[arg(long)]
    start_now: bool,
    /// Compile and run Rust submissions only with verified Docker limits
    #[arg(long)]
    execute_code: bool,
    #[command(flatten)]
    target: Target,
}

impl Watch {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        let target = self.target;
        let mut last = study(&self.baseline)?;
        let mut model = target.resolve(&Home::discover()?.settings()?, Some(&last))?;
        if model.provider.remote() && !target.allow_remote {
            return Err(modelshot_engine::Error::Consent.into());
        }
        if analysis::summarize(&last, None).coverage().partial()
            || last.run().kind == study::Kind::Recovery
        {
            writeln!(
                out,
                "Warning · PARTIAL baseline. Some replay attempts cannot be paired."
            )?;
        }
        let mut timer = schedule::Schedule::new(
            Instant::now(),
            schedule::interval(&self.every)?,
            self.runs,
            &model,
            self.start_now,
        )?;
        writeln!(
            out,
            "Foreground snapshots every {}. Stop with Ctrl+C. Missed intervals are skipped.\n{}",
            self.every,
            billing_note(model.provider)
        )?;
        let opts = CaptureOptions {
            out: None,
            execute_code: self.execute_code,
            dry_run: false,
        };
        stop::listen();
        while let Some(wait) = timer.wait(Instant::now()) {
            writeln!(
                out,
                "Next run due {} · completed {}",
                utc(now_ms()? + wait.as_millis() as u64),
                timer.count()
            )?;
            out.flush()?;
            // Short steps, because the computer may sleep in between.
            loop {
                timer.follow(Instant::now(), SystemTime::now());
                if timer.start(Instant::now()) {
                    break;
                }
                let left = timer.wait(Instant::now()).unwrap_or_default();
                if stop::sleep(left.min(Duration::from_secs(1))) {
                    writeln!(out, "Stopped.")?;
                    return Ok(());
                }
            }
            let plan = last.run().plan.recheck(now_ms()?)?;
            model.stop_at_usd = timer.remaining();
            let job = Capture {
                model: model.clone(),
                plan,
                parent_id: Some(last.id().into()),
                answers: None,
            };
            last =
                capture(out, job, Some(&target), &opts)?.ok_or("schedule did not capture a run")?;
            timer.finish(Instant::now(), &analysis::summarize(&last, None).operations);
        }
        writeln!(out, "{}", timer.stop_reason().unwrap_or("Schedule ended."))?;
        Ok(())
    }
}

#[derive(Args)]
pub struct Prepare {
    #[command(flatten)]
    suite: Suite,
    /// Ask the questions of this snapshot again: a file, the start of an ID, latest or baseline
    #[arg(long,value_name="SNAPSHOT",conflicts_with_all=["preset","repeats","difficulty","code","writing","repository","pack"])]
    baseline: Option<PathBuf>,
    /// New file for the questions
    #[arg(long)]
    out: PathBuf,
}

impl Prepare {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        let (plan, parent) = if let Some(path) = self.baseline {
            let r = study(&path)?;
            (recheck_plan(out, &r, self.suite.seed)?, Some(r.id().into()))
        } else {
            (self.suite.plan(&Home::discover()?.settings()?)?, None)
        };
        preflight_output(Some(&self.out))?;
        manual::prepare(&self.out, plan, parent)?;
        writeln!(
            out,
            "Fill answer fields in {}. Share only each prompt with the model.\nKeep {} private and beside the sheet.",
            shown(&self.out),
            shown(&manual::companion(&self.out))
        )?;
        Ok(())
    }
}

#[derive(Args)]
pub struct Import {
    /// The sheet that prepare wrote, with your answers
    sheet: PathBuf,
    /// The name of the model that answered
    #[arg(long)]
    model: String,
    /// Where the answers come from: consumer, local, agent, api or unknown
    #[arg(long,value_parser=subject,default_value="unknown")]
    subject: Subject,
    /// Compile and run Rust submissions only with verified Docker limits
    #[arg(long)]
    execute_code: bool,
    /// Save to a new file instead of the personal history directory
    #[arg(long)]
    out: Option<PathBuf>,
}

impl Import {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        let mut m = Model::new(Provider::Manual, self.model);
        m.subject = self.subject;
        capture(
            out,
            manual::import(&self.sheet, m)?,
            None,
            &CaptureOptions {
                out: self.out,
                dry_run: false,
                execute_code: self.execute_code,
            },
        )?;
        Ok(())
    }
}

#[derive(Args)]
pub struct Recover {
    /// The .pending file of the run that was interrupted
    file: PathBuf,
    /// Save to a new file instead of the personal history directory
    #[arg(long)]
    out: Option<PathBuf>,
}

impl Recover {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        preflight_output(self.out.as_deref())?;
        let record = modelshot_engine::checkpoint::recover(&self.file)
            .map_err(|e| format!("cannot recover {}. {e}", shown(&self.file)))?;
        save(out, &record, self.out.as_deref())?;
        writeln!(
            out,
            "Recovered offline. The original checkpoint is unchanged. An interrupted request may have incurred a charge."
        )?;
        Ok(())
    }
}

fn plan_preview(out: &mut impl Write, model: &Model, plan: &Plan) -> Result<()> {
    writeln!(out, "{}", modelshot_engine::display::design(plan))?;
    if model.provider.remote() || model.provider.local() {
        let preview = estimate(model, plan)?;
        writeln!(out, "{}", preview.coverage(plan))?;
        writeln!(
            out,
            "Provider {} · requested {:?} · up to {} inference requests (including retries)",
            model.provider.name(),
            model.requested,
            preview.max_requests
        )?;
        writeln!(
            out,
            "Input ≈ {} tokens at 4 UTF-8 bytes/token before wrappers (full plan). Output limit {} tokens across requests.",
            preview.estimated_input_tokens, preview.max_output_tokens
        )?;
        writeln!(out, "{}", billing_note(model.provider))?;
        if let Some(v) = model.stop_at_usd {
            writeln!(
                out,
                "Stop after USD {v} reported. The final request may exceed this threshold. Missing charges halt further inference."
            )?;
        }
    } else {
        writeln!(
            out,
            "{} · {} responses · {}",
            model.provider.name(),
            plan.requests(),
            billing_note(model.provider)
        )?;
    }
    Ok(())
}

fn capture(
    out: &mut impl Write,
    job: Capture,
    target: Option<&Target>,
    opts: &CaptureOptions,
) -> Result<Option<Record>> {
    plan_preview(out, &job.model, &job.plan)?;
    if opts.dry_run {
        return Ok(None);
    }
    preflight_output(opts.out.as_deref())?;
    let permissions = Permissions {
        execute_code: opts.execute_code,
        allow_remote: target.is_some_and(|t| t.allow_remote),
    };
    let key = match target {
        Some(target) => target.key(out, &job.model)?,
        None => None,
    };
    let display = job.model.provider.remote() || job.model.provider.local();
    if display {
        stop::listen();
        // Never contact a provider when nobody can read what it involves.
        out.flush()?;
    }
    let (result, path) = job.save_with_key(
        &Home::discover()?,
        opts.out.as_deref(),
        permissions,
        |i, n, s| {
            if display {
                let _ = writeln!(io::stderr(), "  {i}/{n} {}", s.label());
            }
        },
        stop::asked,
        key.as_ref(),
    )?;
    writeln!(out, "Saved {}", shown(&path))?;
    render::summary(out, &result, None, false)?;
    if opts.execute_code {
        render::not_executed(out, &result)?;
    }
    if let Some(why) = modelshot_engine::failure(&result) {
        return Err(format!("{why} Evidence saved at {}", shown(&path)).into());
    }
    Ok(Some(result))
}

fn recheck_plan(out: &mut impl Write, baseline: &Record, seed: Option<u64>) -> Result<Plan> {
    let summary = analysis::summarize(baseline, None);
    if summary.coverage().partial() || baseline.run().kind == study::Kind::Recovery {
        writeln!(
            out,
            "Warning · PARTIAL baseline ({}/{} graded) · missing observations may bias comparisons.",
            summary.coverage().graded,
            summary.coverage().total
        )?;
    }
    let requested = seed.unwrap_or(now_ms()?);
    let plan = baseline.run().plan.recheck(requested)?;
    if !plan.settings.pack.as_ref().is_some_and(|p| p.fixed()) && requested != plan.fresh_seed {
        writeln!(
            out,
            "Requested fresh seed {requested} repeated previous prompts. Using fresh seed {}.",
            plan.fresh_seed
        )?;
    }
    Ok(plan)
}
