//! Asking a model, or taking in answers that somebody collected by hand.
use crate::{
    common::{DEFAULT_THRESHOLD, Result, plain, preflight_output, save, saved_as, study},
    options::{CaptureOptions, Inherited, Suite, Target, model_id, subject},
    render, stop,
};
use clap::Args;
use modelshot_core::{
    analysis,
    bench::{Plan, Track},
    study::{self, Model, Provider, Record, Status, Subject, now_ms},
};
use modelshot_engine::{
    Capture, Error, Permissions, SessionKey, asking, billing_note, checkpoint,
    display::{counted, path as shown, typed},
    estimate, lookup, manual, names, schedule,
    storage::{Entry, Home, utc},
    view::{Moves, View},
};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

const REPLAY_AND_FRESH: &str = "\
Replay questions stay the same in every recheck, so their answers can be compared one by one. \
Fresh questions are new each time, which shows whether a model only knows the old ones. \
A fixed benchmark has Replay questions only.";

#[derive(Args)]
#[command(after_long_help = format!("{REPLAY_AND_FRESH}

Your defaults decide what you leave out, see modelshot config. Ctrl+C ends the run after the current answer and saves what there is.

Examples:
  modelshot snapshot --provider ollama --model MODEL
  modelshot snapshot --saved-model NAME --pack example --allow-remote
  modelshot snapshot --preset standard --dry-run --show-questions"))]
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
        let choice = self.target.resolve(&prefs)?;
        let seeded = self.suite.seed.is_some();
        let job = Capture {
            model: choice.model,
            plan: self.suite.plan(&prefs)?,
            parent_id: None,
            answers: None,
        };
        preflight_output(self.options.out.as_deref())?;
        ask(out, job, &choice.notes, &self.target, &self.options, seeded)?;
        Ok(())
    }
}

#[derive(Args)]
#[command(after_long_help = format!("{REPLAY_AND_FRESH}

The model of the snapshot is asked with the settings it had, unless you choose others. Another provider gets the same limits, but not the system prompt. The baseline you pinned stays pinned.

Examples:
  modelshot recheck latest
  modelshot recheck baseline --saved-model NAME --allow-remote
  modelshot recheck latest --unset max-requests --dry-run"))]
pub struct Recheck {
    /// The snapshot to repeat: a file, the start of an ID, latest or baseline
    #[arg(value_name = "SNAPSHOT")]
    baseline: PathBuf,
    /// The number that decides the Fresh questions, generated if omitted
    #[arg(long, value_name = "NUMBER")]
    fresh_seed: Option<u64>,
    #[command(flatten)]
    inherited: Inherited,
    #[command(flatten)]
    target: Target,
    #[command(flatten)]
    options: CaptureOptions,
}

impl Recheck {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        let old = study(&self.baseline)?;
        let prefs = Home::discover()?.settings()?;
        let choice = self.target.repeat(&prefs, &old, &self.inherited)?;
        preflight_output(self.options.out.as_deref())?;
        let plan = recheck_plan(out, &old, self.fresh_seed)?;
        repeats(out, &old, &choice.model)?;
        let job = Capture {
            model: choice.model,
            plan,
            parent_id: Some(old.id().into()),
            answers: None,
        };
        let seeded = self.fresh_seed.is_some();
        if let Some(new) = ask(out, job, &choice.notes, &self.target, &self.options, seeded)? {
            let earlier = lasting_name(&Home::discover()?, &self.baseline, &old)?;
            let later = saved_as(&new, self.options.out.as_deref());
            compare(out, (&old, &earlier), (&new, &later))?;
        }
        Ok(())
    }
}

#[derive(Args)]
#[command(after_long_help = format!("{REPLAY_AND_FRESH}

Every run repeats the one before it and is compared with it. The program has to stay open, and Ctrl+C ends the schedule after saving. It ends with exit code 0 when every planned run is complete, 130 when you stop it and 1 when something else ended it.

Examples:
  modelshot watch latest --every 1d --runs 7 --dry-run
  modelshot watch baseline --every 6h --runs 4 --start-now --allow-remote"))]
pub struct Watch {
    /// The snapshot to repeat: a file, the start of an ID, latest or baseline
    #[arg(value_name = "SNAPSHOT")]
    baseline: PathBuf,
    /// How long to wait between runs, such as 30m, 6h or 1d
    #[arg(long, value_name = "TIME")]
    every: String,
    /// End after this many runs. Required for a cloud service
    #[arg(long, value_name = "NUMBER")]
    runs: Option<u32>,
    /// Start with a run now, instead of after the first interval
    #[arg(long)]
    start_now: bool,
    /// Run the Rust programs of the answers in a closed Docker container
    #[arg(long)]
    execute_code: bool,
    /// Show the runs, requests and dates of the whole schedule and end
    #[arg(long)]
    dry_run: bool,
    /// List the system prompt and the questions that every run repeats. Needs --dry-run
    #[arg(long, requires = "dry_run")]
    show_questions: bool,
    #[command(flatten)]
    inherited: Inherited,
    #[command(flatten)]
    target: Target,
}

impl Watch {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        let home = Home::discover()?;
        let mut last = study(&self.baseline)?;
        let mut name = lasting_name(&home, &self.baseline, &last)?;
        let choice = self
            .target
            .repeat(&home.settings()?, &last, &self.inherited)?;
        let mut model = choice.model;
        if asking::mixed(&last, &model) {
            return Err(unmatched(&model).into());
        }
        let every = schedule::interval(&self.every)?;
        let now = Instant::now();
        let mut timer = schedule::Schedule::new(now, every, self.runs, &model, self.start_now)?;
        partial_baseline(out, &last)?;
        repeats(out, &last, &model)?;
        // Every run has the same size, whatever Fresh questions it draws.
        let plan = &last.run().plan;
        let fresh = if fixed(plan) {
            ""
        } else {
            " · new Fresh questions in every run"
        };
        preview(out, &model, plan, &choice.notes, fresh, self.execute_code)?;
        self.totals(out, &model, plan, every)?;
        if self.dry_run {
            if self.show_questions {
                system_prompt(out, &model)?;
                repeated_questions(out, plan)?;
            }
            return nothing_sent(out, &home, &self.target, &model);
        }
        let key = self.target.key(out, &model)?;
        // A folder that cannot be written should not show after hours.
        home.init()?;
        let options = CaptureOptions {
            out: None,
            execute_code: self.execute_code,
            dry_run: false,
            show_questions: false,
        };
        let mut complete = 0;
        stop::listen();
        while let Some(wait) = timer.wait(Instant::now()) {
            let left = timer.remaining().map(|usd| format!(" · USD {usd} left"));
            writeln!(
                out,
                "Next run due {} · completed {}{}",
                utc(now_ms()? + wait.as_millis() as u64),
                self.of_all(complete),
                left.unwrap_or_default()
            )?;
            out.flush()?;
            // Short steps, because the computer may sleep in between.
            loop {
                timer.follow(Instant::now(), SystemTime::now());
                if stop::before_request() {
                    return Err(self.stopped(complete, &name, None).into());
                }
                if timer.start(Instant::now()) {
                    break;
                }
                let left = timer.wait(Instant::now()).unwrap_or_default();
                stop::sleep(left.min(Duration::from_secs(1)));
            }
            let plan = last.run().plan.recheck(now_ms()?)?;
            writeln!(
                out,
                "\nRun {}{}",
                self.of_all(timer.count()),
                seed(&plan, true).map_or(String::new(), |(_, n)| format!(" · fresh seed {n}"))
            )?;
            model.stop_at_usd = timer.remaining();
            let job = Capture {
                model: model.clone(),
                plan,
                parent_id: Some(last.id().into()),
                answers: None,
            };
            let saved = send(out, job, &options, self.target.allow_remote, key.as_ref())?;
            if saved.cut() {
                return Err(self.stopped(complete, &name, Some(&saved)).into());
            }
            if let Some(why) = saved.failure() {
                return Err(self.ended(complete, &why).into());
            }
            moved(out, &last, &saved.record, complete == 0)?;
            writeln!(
                out,
                "See both with modelshot compare {name} {}",
                short(&saved.record)
            )?;
            let summary = analysis::summarize(&saved.record, None);
            timer.finish(Instant::now(), &summary.operations);
            last = saved.record;
            name = short(&last).into();
            complete += 1;
            if stop::asked() && timer.stop_reason().is_none() {
                return Err(self.stopped(complete, &name, None).into());
            }
        }
        match timer.stop_reason() {
            Some(why) if why != schedule::COMPLETE => Err(self.ended(complete, why).into()),
            why => {
                writeln!(
                    out,
                    "{} {} complete and saved.",
                    why.unwrap_or("Schedule ended."),
                    counted(complete as usize, "run")
                )?;
                Ok(())
            }
        }
    }

    /// `2 of 7`, or only `2` for a schedule without an end.
    fn of_all(&self, n: u32) -> String {
        match self.runs {
            Some(all) => format!("{n} of {all}"),
            None => n.to_string(),
        }
    }

    /// How often it runs, from when to when, and what all runs may use.
    fn totals(
        &self,
        out: &mut impl Write,
        model: &Model,
        plan: &Plan,
        every: Duration,
    ) -> Result<()> {
        let now = now_ms()?;
        let at = |wait: Duration| utc(now / 1000 * 1000 + wait.as_millis() as u64);
        let (first, last) = schedule::starts(every, self.runs, self.start_now);
        let name = self.every.trim();
        match (self.runs, last) {
            (Some(1), _) => writeln!(out, "1 run · {}", at(first))?,
            (Some(n), Some(last)) => writeln!(
                out,
                "{n} runs, one every {name} · first {} · last {}",
                at(first),
                at(last)
            )?,
            _ => writeln!(
                out,
                "One run every {name} until you stop it · first {}",
                at(first)
            )?,
        }
        if let Some(n) = self.runs
            && model.provider != Provider::Mock
        {
            let one = estimate(model, plan)?;
            let all = |amount: u64| amount.saturating_mul(n.into());
            let stop = model
                .stop_at_usd
                .map(|usd| format!(" · stops after USD {usd} reported by all runs together"));
            writeln!(
                out,
                "All runs · at most {} requests · {} output tokens{}",
                all(one.max_requests),
                all(one.max_output_tokens),
                stop.unwrap_or_default()
            )?;
        }
        writeln!(
            out,
            "Foreground snapshots every {name}. Stop with Ctrl+C. Missed intervals are skipped."
        )?;
        Ok(())
    }

    fn ended(&self, complete: u32, why: &str) -> String {
        format!(
            "the schedule ended after {} runs. {why}",
            self.of_all(complete)
        )
    }

    /// The answers are saved. Say so, and how the rest can follow.
    /// `from` is the last complete run. A partial one would leave gaps in every
    /// run after it.
    fn stopped(&self, complete: u32, from: &str, cut: Option<&Saved>) -> stop::Stopped {
        let done = match cut {
            Some(saved) => format!(
                " The run in progress is saved as a partial snapshot in {}.",
                shown(&saved.path)
            ),
            None => String::new(),
        };
        let runs = match self.runs {
            Some(all) => format!(" --runs {}", all - complete),
            None => String::new(),
        };
        stop::Stopped(format!(
            "stopped with {} runs complete.{done} To go on, run modelshot watch {from} --every {}{runs} with the other options you gave.",
            self.of_all(complete),
            self.every.trim()
        ))
    }
}

#[derive(Args)]
pub struct Prepare {
    #[command(flatten)]
    suite: Suite,
    /// Ask the questions of this snapshot again: a file, the start of an ID, latest or baseline
    #[arg(long,value_name="SNAPSHOT",conflicts_with_all=["preset","repeats","difficulty","code","no_code","writing","no_writing","repository","no_repository","pack"])]
    baseline: Option<PathBuf>,
    /// New file for the questions
    #[arg(long, value_name = "FILE")]
    out: PathBuf,
}

impl Prepare {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        preflight_output(Some(&self.out))?;
        let (plan, parent) = if let Some(path) = self.baseline {
            let r = study(&path)?;
            (recheck_plan(out, &r, self.suite.seed)?, Some(r.id().into()))
        } else {
            (self.suite.plan(&Home::discover()?.settings()?)?, None)
        };
        let what = heading(&plan, parent.is_some());
        manual::prepare(&self.out, plan, parent)?;
        writeln!(
            out,
            "{what}\nFill answer fields in {}. Share only each prompt with the model.\nKeep {} private and beside the sheet.\nThen run modelshot import {} --model NAME",
            shown(&self.out),
            shown(&manual::companion(&self.out)),
            typed(&self.out)
        )?;
        Ok(())
    }
}

#[derive(Args)]
pub struct Import {
    /// The sheet that prepare wrote, with your answers
    sheet: PathBuf,
    /// The name of the model that answered
    #[arg(long, required_unless_present = "saved_model")]
    model: Option<String>,
    /// The same, by the name of a model you saved
    #[arg(long, value_name = "NAME", conflicts_with = "model")]
    saved_model: Option<String>,
    /// Where the answers come from: consumer (a chat application), local (a model on your computer), agent (a program that works in several steps), api (a direct connection) or unknown
    #[arg(long,value_parser=subject,default_value="unknown")]
    subject: Subject,
    /// Run the Rust programs of the answers in a closed Docker container
    #[arg(long)]
    execute_code: bool,
    /// Save to a new file instead of your snapshots
    #[arg(long, value_name = "FILE")]
    out: Option<PathBuf>,
}

impl Import {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        let home = Home::discover()?;
        let name = match (&self.saved_model, &self.model) {
            (Some(name), _) => {
                let name = model_id("--saved-model", name)?;
                home.saved()?.find_model(name)?.id.clone()
            }
            (None, typed) => model_id("--model", typed.as_deref().unwrap_or_default())?.to_owned(),
        };
        let mut model = Model::new(Provider::Manual, name);
        model.subject = self.subject;
        model.validate()?;
        preflight_output(self.out.as_deref())?;
        let job = manual::import(&self.sheet, model)?;
        let seed = seed_text(&job.plan, job.parent_id.is_some());
        preview(out, &job.model, &job.plan, &[], &seed, self.execute_code)?;
        let answers = job.answers.iter().flatten();
        writeln!(
            out,
            "The sheet has {} of {} answers.",
            answers.flatten().count(),
            job.plan.requests()
        )?;
        let parent = job.parent_id.clone();
        let options = CaptureOptions {
            out: self.out,
            dry_run: false,
            show_questions: false,
            execute_code: self.execute_code,
        };
        let saved = send(out, job, &options, false, None)?;
        saved.settle("Import the sheet again to grade every answer.")?;
        let Some(parent) = parent else {
            return Ok(());
        };
        match repeated(&home, &parent)? {
            Some(old) => {
                let later = saved_as(&saved.record, options.out.as_deref());
                compare(out, (&old, short(&old)), (&saved.record, &later))
            }
            None => {
                writeln!(
                    out,
                    "\nThis repeats the snapshot {}, which is not in your history. Compare them with modelshot compare FILE {}",
                    &parent[..12],
                    typed(&saved.path)
                )?;
                Ok(())
            }
        }
    }
}

/// The snapshot of the history that a sheet repeats.
fn repeated(home: &Home, id: &str) -> Result<Option<Record>> {
    let history = home.history(false)?;
    let found = history.entries.iter().find(|entry| entry.id == id);
    Ok(found.map(|entry| Record::load(&entry.path)).transpose()?)
}

#[derive(Args)]
pub struct Recover {
    /// The .pending file of the run that was interrupted. Leave it out to list them
    file: Option<PathBuf>,
    /// Leave the .pending file in the history folder instead of moving it away
    #[arg(long, requires = "file")]
    keep: bool,
    /// Save to a new file instead of your snapshots
    #[arg(long, requires = "file", value_name = "FILE")]
    out: Option<PathBuf>,
}

impl Recover {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        let home = Home::discover()?;
        let Some(file) = self.file else {
            return interrupted(out, &home);
        };
        preflight_output(self.out.as_deref())?;
        let failed = |e: Error| -> Box<dyn std::error::Error> {
            format!("cannot recover {}. {e}", shown(&file)).into()
        };
        let own = own_checkpoint(&home, &file).filter(|_| self.out.is_none() && !self.keep);
        let Some(own) = own else {
            let record = checkpoint::recover(&file).map_err(failed)?;
            save(out, &record, self.out.as_deref())?;
            writeln!(
                out,
                "Recovered offline. The original checkpoint is unchanged. An interrupted request may have incurred a charge."
            )?;
            return Ok(());
        };
        let (saved, archived) = home.recover_and_archive(&own).map_err(failed)?;
        writeln!(out, "Saved {}", shown(&saved))?;
        let record = Record::load(&saved)?;
        render::summary(out, &record, &saved_as(&record, None))?;
        writeln!(
            out,
            "Recovered offline. The original checkpoint is now {}. An interrupted request may have incurred a charge.",
            shown(&archived)
        )?;
        Ok(())
    }
}

/// The same file under the name that the history folder has for it.
fn own_checkpoint(home: &Home, file: &Path) -> Option<PathBuf> {
    let folder = home.snapshots();
    let parent = file.parent().filter(|p| !p.as_os_str().is_empty());
    let parent = parent.unwrap_or(Path::new(".")).canonicalize().ok()?;
    (parent == folder.canonicalize().ok()? && file.extension()? == "pending")
        .then(|| Some(folder.join(file.file_name()?)))?
}

/// The runs that ended without a snapshot, each with the command that saves
/// its answers.
fn interrupted(out: &mut impl Write, home: &Home) -> Result<()> {
    let files = home.history(false)?.pending;
    if files.is_empty() {
        writeln!(out, "No interrupted runs in {}.", shown(&home.snapshots()))?;
        return Ok(());
    }
    writeln!(
        out,
        "{} without a snapshot. Saving the answers sends nothing.",
        counted(files.len(), "interrupted run")
    )?;
    for file in files {
        match checkpoint::recover(&file) {
            Ok(record) => {
                let run = record.run();
                writeln!(
                    out,
                    "\n{} / {:?} · {} · {}",
                    run.model.provider.name(),
                    run.model.requested,
                    utc(run.created_ms),
                    answered(&record)
                )?;
            }
            Err(e) => writeln!(out, "\nCannot be read. {e}")?,
        }
        writeln!(out, "  modelshot recover {}", typed(&file))?;
    }
    Ok(())
}

fn answered(record: &Record) -> String {
    let all = &record.run().observations;
    let done = all.iter().filter(|o| o.response.status == Status::Complete);
    format!("{} of {} answers", done.count(), all.len())
}

/// Show a plan and carry it out, unless it was only to be shown.
fn ask(
    out: &mut impl Write,
    job: Capture,
    notes: &[String],
    target: &Target,
    options: &CaptureOptions,
    seeded: bool,
) -> Result<Option<Record>> {
    let repeat = job.parent_id.is_some();
    let text = seed_text(&job.plan, repeat);
    preview(
        out,
        &job.model,
        &job.plan,
        notes,
        &text,
        options.execute_code,
    )?;
    let again = seed(&job.plan, repeat).filter(|_| !seeded);
    if options.dry_run {
        if options.show_questions {
            system_prompt(out, &job.model)?;
            for task in &job.plan.tasks {
                question(out, &task.id, &task.skill, &task.prompt)?;
            }
            writeln!(out)?;
        }
        nothing_sent(out, &Home::discover()?, target, &job.model)?;
        if let Some((option, n)) = again {
            writeln!(out, "Add {option} {n} to ask exactly these questions.")?;
        }
        return Ok(None);
    }
    let key = target.key(out, &job.model)?;
    let saved = send(out, job, options, target.allow_remote, key.as_ref())?;
    saved.settle(&match again {
        Some((option, n)) => {
            format!("To ask every question, run the same command with {option} {n}.")
        }
        None => "To ask every question, run the same command again.".into(),
    })?;
    Ok(Some(saved.record))
}

/// The option and the number that lead to the same questions again. A fixed
/// benchmark needs none.
fn seed(plan: &Plan, repeat: bool) -> Option<(&'static str, u64)> {
    match (fixed(plan), repeat) {
        (true, _) => None,
        (false, true) => Some(("--fresh-seed", plan.fresh_seed)),
        (false, false) => Some(("--seed", plan.replay_seed)),
    }
}

fn seed_text(plan: &Plan, repeat: bool) -> String {
    match seed(plan, repeat) {
        Some((_, n)) if repeat => format!(" · fresh seed {n}"),
        Some((_, n)) => format!(" · seed {n}"),
        None => String::new(),
    }
}

fn fixed(plan: &Plan) -> bool {
    plan.settings.pack.as_ref().is_some_and(|p| p.fixed())
}

fn heading(plan: &Plan, repeat: bool) -> String {
    format!("{}{}", asking::benchmark(plan), seed_text(plan, repeat))
}

/// What a run is about to do, in about ten lines.
fn preview(
    out: &mut impl Write,
    model: &Model,
    plan: &Plan,
    notes: &[String],
    seed: &str,
    execute: bool,
) -> Result<()> {
    let sends = model.provider.remote() || model.provider.local();
    let bounds = sends.then(|| estimate(model, plan)).transpose()?;
    writeln!(out, "{}{seed}", asking::benchmark(plan))?;
    writeln!(out, "{}", modelshot_engine::display::design(plan))?;
    if let Some(bounds) = bounds {
        writeln!(out, "{}", bounds.coverage(plan))?;
        writeln!(
            out,
            "Provider {} · requested {:?} · up to {} inference requests (including retries)",
            model.provider.name(),
            model.requested,
            bounds.max_requests
        )?;
        writeln!(out, "{}", asking::destination(model))?;
        writeln!(out, "Settings · {}", asking::settings(model))?;
        for note in notes {
            writeln!(out, "{note}")?;
        }
        if let Some(text) = &model.system_prompt {
            writeln!(
                out,
                "System prompt · {} before every question",
                counted(text.len(), "byte")
            )?;
        }
        writeln!(
            out,
            "Input ≈ {} tokens at 4 UTF-8 bytes/token before wrappers (full plan). Output limit {} tokens across requests.",
            bounds.estimated_input_tokens, bounds.max_output_tokens
        )?;
        writeln!(out, "{}", billing_note(model.provider))?;
        if let Some(v) = model.stop_at_usd {
            writeln!(
                out,
                "Stop after USD {v} reported. The final request may exceed this threshold. Missing charges halt further inference. Nothing is retried."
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
        writeln!(out, "{}", asking::destination(model))?;
    }
    match (asking::programs(plan), execute) {
        (0, true) => writeln!(
            out,
            "--execute-code changes nothing, because no question asks for a Rust program."
        )?,
        (0, false) | (_, true) => {}
        (n, false) => writeln!(
            out,
            "No grade for {}, because --execute-code is missing. A saved answer cannot run later.",
            counted(n, "Rust program")
        )?,
    }
    Ok(())
}

/// The end of a dry run: what a real one still needs.
fn nothing_sent(out: &mut impl Write, home: &Home, target: &Target, model: &Model) -> Result<()> {
    match target.key_outlook(home, model.provider) {
        Some(Ok(from)) => writeln!(out, "Key · {from}")?,
        Some(Err(missing)) => writeln!(out, "Key · none yet. {missing}")?,
        None => {}
    }
    let missing = if model.provider.remote() && !target.allow_remote {
        " A real run needs --allow-remote too."
    } else {
        ""
    };
    writeln!(out, "Dry run · nothing was sent or saved.{missing}")?;
    Ok(())
}

fn system_prompt(out: &mut impl Write, model: &Model) -> Result<()> {
    match &model.system_prompt {
        Some(text) => sent(out, "System prompt · before every question", text),
        None => Ok(()),
    }
}

fn question(out: &mut impl Write, id: &str, skill: &str, prompt: &str) -> Result<()> {
    sent(out, &format!("{id} · {}", names::readable(skill)), prompt)
}

/// A text as it will be sent, set in under what it is.
fn sent(out: &mut impl Write, what: &str, text: &str) -> Result<()> {
    writeln!(out, "\n{what}")?;
    for line in plain(text).lines() {
        writeln!(out, "{}", format!("  {line}").trim_end())?;
    }
    Ok(())
}

/// What a schedule asks: the questions that stay, and where the others come
/// from.
fn repeated_questions(out: &mut impl Write, plan: &Plan) -> Result<()> {
    for task in plan.tasks.iter().filter(|t| t.track == Track::Replay) {
        question(out, &task.id, &task.skill, &task.prompt)?;
    }
    match &plan.settings.pack {
        Some(pack) if pack.fixed() => {}
        Some(pack) => {
            writeln!(
                out,
                "\nEvery run also asks other Fresh versions of these questions, out of the following."
            )?;
            for (i, family) in pack.families.iter().enumerate() {
                for (n, version) in family.variants.iter().enumerate() {
                    let id = format!("question {} version {}", i + 1, n + 1);
                    question(out, &id, &family.skill, &version.prompt)?;
                }
            }
        }
        None => writeln!(
            out,
            "\nFresh questions are generated when a run starts, so they are not listed here."
        )?,
    }
    writeln!(out)?;
    Ok(())
}

/// Which snapshot is repeated, and whether its model is asked again.
fn repeats(out: &mut impl Write, old: &Record, model: &Model) -> Result<()> {
    let entry = Entry::from_record(old, PathBuf::new())?;
    let mut line = format!(
        "Repeats {}{} / {:?} · {}",
        if entry.simulated { "SIMULATED " } else { "" },
        entry.provider,
        entry.model,
        utc(entry.time_ms)
    );
    for (name, score, coverage) in [
        ("replay", entry.replay, entry.replay_coverage),
        ("fresh", entry.fresh, entry.fresh_coverage),
    ] {
        if coverage.total > 0 {
            line += &format!(" · {name} {} ({})", percent(score), coverage.label());
        }
    }
    writeln!(out, "{line}\n{}", asking::likeness(old, model))?;
    Ok(())
}

fn percent(share: Option<f64>) -> String {
    share.map_or_else(|| "without a grade".into(), |s| format!("{:.1}%", s * 100.))
}

/// Why no run of a schedule could be compared with its baseline.
fn unmatched(model: &Model) -> String {
    if model.provider == Provider::Mock {
        return "the baseline has real answers, which a simulation cannot repeat. Choose a real model with --provider and --model".into();
    }
    format!(
        "the baseline is a simulation, so a real model cannot be compared with it. Take a snapshot of this model first with modelshot snapshot --provider {} --model {}, then watch that one",
        model.provider.name(),
        typed(&model.requested)
    )
}

/// A run as it was saved, complete or not.
struct Saved {
    record: Record,
    path: PathBuf,
}

impl Saved {
    /// Whether somebody stopped it before every question was asked.
    fn cut(&self) -> bool {
        let cancelled = |o: &study::Observation| o.response.status == Status::Cancelled;
        stop::asked() && self.record.run().observations.iter().any(cancelled)
    }

    /// Why there is not one answer, with the place of the evidence.
    fn failure(&self) -> Option<String> {
        let why = modelshot_engine::failure(&self.record)?;
        Some(format!("{why} Evidence saved at {}", shown(&self.path)))
    }

    /// An error unless the run went to its end and brought answers.
    fn settle(&self, again: &str) -> Result<()> {
        if self.cut() {
            return Err(stop::Stopped(format!(
                "stopped with {}. The partial snapshot is in {}. {again}",
                answered(&self.record),
                shown(&self.path)
            ))
            .into());
        }
        self.failure().map_or(Ok(()), |why| Err(why.into()))
    }
}

/// Make the run and save it, also when it is stopped halfway.
fn send(
    out: &mut impl Write,
    job: Capture,
    options: &CaptureOptions,
    allow_remote: bool,
    key: Option<&SessionKey>,
) -> Result<Saved> {
    let permissions = Permissions {
        execute_code: options.execute_code,
        allow_remote,
    };
    let sends = job.model.provider.remote() || job.model.provider.local();
    stop::listen();
    if sends {
        // Never contact a provider when nobody can read what it involves.
        out.flush()?;
        let _ = writeln!(
            io::stderr(),
            "  0/{} Waiting for the first answer. Ctrl+C stops and saves.",
            job.plan.requests()
        );
    }
    let start = Instant::now();
    let (record, path) = job
        .save_with_key(
            &Home::discover()?,
            options.out.as_deref(),
            permissions,
            |i, n, s| {
                // After a stop nothing else is asked, which one message says.
                if sends && s != Status::Cancelled {
                    let time = clock(start.elapsed());
                    let _ = writeln!(io::stderr(), "  {i}/{n} {} · {time}", s.label());
                }
            },
            || {
                if sends {
                    stop::before_request()
                } else {
                    stop::asked()
                }
            },
            key,
        )
        .map_err(unsaved)?;
    writeln!(out, "Saved {}", shown(&path))?;
    if sends {
        writeln!(out, "Took {}", clock(start.elapsed()))?;
    }
    render::summary(out, &record, &saved_as(&record, options.out.as_deref()))?;
    if options.execute_code {
        render::not_executed(out, &record)?;
    }
    Ok(Saved { record, path })
}

/// Where the answers are when there is no snapshot, and how to get them.
fn unsaved(e: Error) -> Box<dyn std::error::Error> {
    match e {
        Error::Unsaved(file, why) => format!(
            "{}. The run was not saved as a snapshot, but the answers that arrived are kept. Solve the problem, then run modelshot recover {}",
            why.to_string().trim_end_matches('.'),
            typed(&file)
        )
        .into(),
        e => e.into(),
    }
}

/// Time passed, as a clock shows it.
fn clock(time: Duration) -> String {
    let s = time.as_secs();
    match s / 3600 {
        0 => format!("{}:{:02}", s / 60, s % 60),
        h => format!("{h}:{:02}:{:02}", s / 60 % 60, s % 60),
    }
}

/// What changed since the snapshot that this one repeats. Each comes with its
/// name for the next command.
fn compare(out: &mut impl Write, old: (&Record, &str), new: (&Record, &str)) -> Result<()> {
    if old.0.run().simulated == new.0.run().simulated {
        let command = format!("modelshot compare {} {}", old.1, new.1);
        writeln!(out)?;
        render::comparison(out, old.0, new.0, command)?;
    } else {
        writeln!(
            out,
            "Skipped paired analysis across simulated and real runs."
        )?;
    }
    Ok(())
}

/// What changed since the run before, in one line. The compare command shows
/// the rest.
fn moved(out: &mut impl Write, old: &Record, new: &Record, first: bool) -> Result<()> {
    let cmp = analysis::compare(old, new, None, DEFAULT_THRESHOLD)?;
    let moves = Moves::count(&cmp, &View::new(Some(old), new));
    write!(
        out,
        "Compared with the {}",
        if first { "baseline" } else { "run before" }
    )?;
    if moves.matched == 0 {
        writeln!(out, " · no question has a grade in both")?;
        return Ok(());
    }
    for group in cmp.groups.iter().filter(|g| g.category.is_none()) {
        if group.usable == 0 {
            continue;
        }
        write!(
            out,
            " · {} {} → {}",
            group.track.label(),
            percent(group.before),
            percent(group.after)
        )?;
        if group.usable < group.tasks {
            write!(out, " on {} of {}", group.usable, group.tasks)?;
        }
    }
    write!(
        out,
        " · {} got worse, {} better",
        counted(moves.lower, "question"),
        moves.higher
    )?;
    if moves.lost > 0 {
        write!(out, " · {} lost the grade", counted(moves.lost, "answer"))?;
    }
    writeln!(out)?;
    Ok(())
}

/// Enough of an ID to name a snapshot of the history, as the list shows it.
fn short(record: &Record) -> &str {
    &record.id()[..8]
}

/// What names this snapshot also after other runs. `latest` will not.
fn lasting_name(home: &Home, name: &Path, record: &Record) -> Result<String> {
    let path = lookup::snapshot(name)?;
    Ok(if path.parent() == Some(home.snapshots().as_path()) {
        short(record).into()
    } else {
        typed(&path)
    })
}

fn partial_baseline(out: &mut impl Write, baseline: &Record) -> Result<()> {
    let coverage = analysis::summarize(baseline, None).coverage();
    if coverage.partial() {
        writeln!(
            out,
            "Warning · PARTIAL baseline ({}/{} graded) · missing observations may bias comparisons.",
            coverage.graded, coverage.total
        )?;
    }
    Ok(())
}

fn recheck_plan(out: &mut impl Write, baseline: &Record, seed: Option<u64>) -> Result<Plan> {
    partial_baseline(out, baseline)?;
    let plan = baseline.run().plan.recheck(seed.unwrap_or(now_ms()?))?;
    // An automatic number was nobody's wish, so another one needs no word.
    if let Some(requested) = seed
        && !fixed(&plan)
        && requested != plan.fresh_seed
    {
        writeln!(
            out,
            "Requested fresh seed {requested} repeated previous prompts. Using fresh seed {}.",
            plan.fresh_seed
        )?;
    }
    Ok(plan)
}
