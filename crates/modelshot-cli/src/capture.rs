//! Asking a model, or taking in answers that somebody collected by hand.
use crate::{
    common::{DEFAULT_THRESHOLD, Result, plain, preflight_kind, save, saved_as, study},
    options::{CaptureOptions, Inherited, Suite, Target, count, model_id, subject},
    render, stop,
};
use clap::Args;
use modelshot_core::{
    analysis::{self, Delta},
    bench::{Plan, Track},
    study::{self, Model, Provider, Record, Status, Subject, Usd, now_ms},
};
use modelshot_engine::{
    Capture, Control, Error, Estimate, Permissions, SessionKey, asking, billing_note, checkpoint,
    display::{counted, path as shown, typed_option, typed_path},
    estimate, example, gave_up, keys, lookup, manual, names, pending_name, schedule,
    storage::{Entry, Home, utc},
    told,
    view::{Certainty, Moves, View},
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
        preflight_kind(self.options.out.as_deref(), "modelshot")?;
        let home = Home::discover()?;
        let prefs = home.settings()?;
        let choice = self.target.resolve(&prefs)?;
        let seeded = self.suite.seed.is_some();
        let job = Capture {
            model: choice.model,
            plan: self.suite.plan(&prefs)?,
            parent_id: None,
            answers: None,
        };
        let (target, options) = (&self.target, &self.options);
        match ask(out, job, &choice.notes, target, options, seeded, None)? {
            Some(saved) => beside_baseline(out, &home, &saved),
            None => Ok(()),
        }
    }
}

/// How to compare a new snapshot with the pinned baseline, when both asked the
/// same questions.
fn beside_baseline(out: &mut impl Write, home: &Home, new: &Saved) -> Result<()> {
    // The snapshot is saved, so a baseline that cannot be read is no failure.
    let pinned = home
        .pinned_id()
        .and_then(|_| home.snapshot("baseline").ok());
    let Some(old) = pinned.and_then(|path| Record::load(&path).ok()) else {
        return Ok(());
    };
    if analysis::compare(&old, &new.record, None, DEFAULT_THRESHOLD).is_ok() {
        writeln!(
            out,
            "To compare it with your pinned baseline, run modelshot compare baseline {}",
            lasting_name(home, &new.path, &new.record)?
        )?;
    }
    Ok(())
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
    #[arg(long, value_parser = count::<u64>, value_name = "NUMBER")]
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
        preflight_kind(self.options.out.as_deref(), "modelshot")?;
        let old = study(&self.baseline)?;
        let home = Home::discover()?;
        let prefs = home.settings()?;
        let choice = self.target.repeat(&prefs, &old, &self.inherited)?;
        let plan = recheck_plan(out, &home, &old, self.fresh_seed)?;
        repeats(out, &home, &old, &choice.model)?;
        let job = Capture {
            model: choice.model,
            plan,
            parent_id: Some(old.id().into()),
            answers: None,
        };
        let seeded = self.fresh_seed.is_some();
        // Before the run, because `latest` is another snapshot after it.
        let earlier = lasting_name(&home, &self.baseline, &old)?;
        let (target, options) = (&self.target, &self.options);
        let repeats = Some(&*earlier);
        if let Some(new) = ask(out, job, &choice.notes, target, options, seeded, repeats)? {
            let later = saved_as(&new.record, self.options.out.as_deref());
            compare(out, (&old, &earlier), (&new.record, &later))?;
        }
        Ok(())
    }
}

#[derive(Args)]
#[command(after_long_help = format!("{REPLAY_AND_FRESH}

Every run repeats the named snapshot and is compared with it, not with the run before. The program has to stay open, and Ctrl+C ends the schedule after saving. It ends with exit code 0 when every planned run is complete, 130 when you stop it and 1 when something else ended it.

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
    #[arg(long, value_parser = count::<u32>, value_name = "NUMBER")]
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
        let base = study(&self.baseline)?;
        let from = lasting_name(&home, &self.baseline, &base)?;
        let choice = self
            .target
            .repeat(&home.settings()?, &base, &self.inherited)?;
        let model = choice.model;
        if asking::mixed(&base, &model) {
            return Err(unmatched(&model).into());
        }
        match self.runs {
            Some(0) => return Err("--runs must be at least 1".into()),
            None if model.provider.remote() => {
                return Err("a schedule with a hosted provider needs a number of runs, because each one can cost money. Add it, such as --runs 7".into());
            }
            _ => {}
        }
        let every = schedule::interval(&self.every)?;
        let now = Instant::now();
        let timer = schedule::Schedule::new(now, every, self.runs, &model, self.start_now)?;
        partial(out, &home, &base)?;
        repeats(out, &home, &base, &model)?;
        if let Some(easy) = told::easy(&base, None) {
            writeln!(out, "{easy}")?;
        }
        // Every run has the same size, whatever Fresh questions it draws.
        let plan = &base.run().plan;
        let fresh = if fixed(plan) {
            ""
        } else {
            " · new Fresh questions in every run"
        };
        let several = self.runs != Some(1);
        let execute = self.execute_code;
        preview(out, &model, plan, &choice.notes, fresh, execute, several)?;
        self.totals(out, &model, plan, every)?;
        if self.dry_run {
            if self.show_questions {
                system_prompt(out, &model)?;
                repeated_questions(out, plan)?;
            }
            return nothing_sent(out, &home, &self.target, &model);
        }
        let key = self.target.key(out, &model)?;
        // A full disk should not show after hours. For a moment a run needs
        // room for its answers twice.
        home.writable(None, 2 * base.encode()?.len())?;
        let mut reached = Reached {
            complete: 0,
            from,
            left: model.stop_at_usd,
            unknown: false,
        };
        self.go(out, timer, model, &base, key.as_ref(), &mut reached)
            .map_err(|e| self.ended(&reached, e))
    }

    /// Every run until one of them, or somebody, ends the schedule.
    fn go(
        &self,
        out: &mut impl Write,
        mut timer: schedule::Schedule,
        mut model: Model,
        base: &Record,
        key: Option<&SessionKey>,
        reached: &mut Reached,
    ) -> Result<()> {
        let home = Home::discover()?;
        let options = CaptureOptions {
            out: None,
            execute_code: self.execute_code,
            dry_run: false,
            show_questions: false,
        };
        stop::listen();
        while let Some(wait) = timer.wait(Instant::now()) {
            let left = timer.remaining().map(|usd| format!(" · USD {usd} left"));
            writeln!(
                out,
                "Next run due {} · completed {}{}",
                date(now_ms()?, wait).unwrap_or_default(),
                self.of_all(reached.complete),
                left.unwrap_or_default()
            )?;
            out.flush()?;
            // Short steps, because the computer may sleep in between.
            loop {
                timer.follow(Instant::now(), SystemTime::now());
                if stop::before_request() {
                    return Err(self.stopped(reached, None).into());
                }
                if timer.start(Instant::now()) {
                    break;
                }
                let left = timer.wait(Instant::now()).unwrap_or_default();
                stop::sleep(left.min(Duration::from_secs(1)));
            }
            let plan = base.run().plan.recheck(now_ms()?)?;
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
                parent_id: Some(base.id().into()),
                answers: None,
            };
            let saved = send(out, job, &options, self.target.allow_remote, key);
            // Nobody knows what a run cost that was sent and not saved.
            let saved = saved.inspect_err(|e| {
                reached.unknown = reached.left.is_some() && unsent(&**e).is_none();
            })?;
            reached.paid(&saved.record);
            let (cut, failure) = (saved.cut(), saved.failure());
            let gave_up = gave_up(&saved.record);
            if !cut && failure.is_none() {
                reached.complete += 1;
            }
            saved.show(out, &options)?;
            if cut {
                return Err(self.stopped(reached, Some(&saved)).into());
            }
            if let Some(why) = failure {
                return Err(why.into());
            }
            moved(out, base, &saved.record, called(&home, base))?;
            writeln!(
                out,
                "See both with modelshot compare {} {}",
                reached.from,
                short(&saved.record)
            )?;
            let summary = analysis::summarize(&saved.record, None);
            timer.finish(Instant::now(), &summary.operations);
            match timer.stop_reason() {
                None if stop::asked() => return Err(self.stopped(reached, None).into()),
                None | Some(schedule::COMPLETE) => {}
                // What the run itself says about it is more exact.
                Some(why) => return Err(gave_up.unwrap_or_else(|| why.into()).into()),
            }
        }
        writeln!(
            out,
            "{} {} complete and saved.",
            timer.stop_reason().unwrap_or("Schedule ended."),
            counted(reached.complete as usize, "run")
        )?;
        Ok(())
    }

    /// `2 of 7`, or only `2` for a schedule without an end.
    fn of_all(&self, n: u32) -> String {
        match self.runs {
            Some(all) => format!("{n} of {all}"),
            None => n.to_string(),
        }
    }

    /// `2 of 7 runs`, or only `2 runs` for a schedule without an end.
    fn runs(&self, n: u32) -> String {
        match self.runs {
            Some(all) => format!("{n} of {}", counted(all as usize, "run")),
            None => counted(n as usize, "run"),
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
        let now = now_ms()? / 1000 * 1000;
        let (first, last) = schedule::starts(every, self.runs, self.start_now);
        let first = date(now, first).unwrap_or_default();
        let last = last.and_then(|wait| date(now, wait));
        let last = last.map_or_else(String::new, |last| format!(" · last {last}"));
        let name = self.every.trim();
        match self.runs {
            Some(1) => writeln!(out, "1 run · {first}")?,
            Some(n) => writeln!(out, "{n} runs, one every {name} · first {first}{last}")?,
            None => writeln!(
                out,
                "One run every {name} until you stop it · first {first}"
            )?,
        }
        if let Some(n) = self.runs
            && model.provider != Provider::Mock
        {
            let one = estimate(model, plan)?;
            let requests = one.max_requests.saturating_mul(n.into());
            let stop = model
                .stop_at_usd
                .map(|usd| format!(" · stops after USD {usd} reported by all runs together"));
            writeln!(
                out,
                "All runs · at most {} · about {}{}",
                counted(requests as usize, "request"),
                tokens(&one, n),
                stop.unwrap_or_default()
            )?;
            if n > 1 {
                prices(out, model.provider, " of all runs")?;
            }
        }
        writeln!(
            out,
            "The program stays open and takes a snapshot every {name}. {} Missed runs are skipped.",
            stop::ending()
        )?;
        Ok(())
    }

    /// Something went wrong. Say what, how many runs there are and how the rest
    /// can follow. Somebody who stopped it, or who left, knows that it ended.
    fn ended(
        &self,
        reached: &Reached,
        why: Box<dyn std::error::Error>,
    ) -> Box<dyn std::error::Error> {
        let left = |e: &io::Error| e.kind() == io::ErrorKind::BrokenPipe;
        if why.is::<stop::Stopped>() || why.downcast_ref().is_some_and(left) {
            return why;
        }
        let why = match unsent(&*why) {
            Some(why) => format!("{why}. Nothing was sent for the next run"),
            None => stop::told(&*why),
        };
        format!(
            "the schedule ended after {}. {}{}",
            self.runs(reached.complete),
            names::sentence(&why),
            self.go_on(reached)
        )
        .into()
    }

    /// The answers are saved. Say so, and how the rest can follow.
    fn stopped(&self, reached: &Reached, cut: Option<&Saved>) -> stop::Stopped {
        let mut text = format!("stopped with {} complete.", self.runs(reached.complete));
        if let Some(saved) = cut {
            text += &format!(
                " The run in progress is saved as a partial snapshot in {}.",
                shown(&saved.path)
            );
        }
        stop::Stopped(text + &self.go_on(reached))
    }

    /// The command that makes the runs that are missing, if any are.
    fn go_on(&self, reached: &Reached) -> String {
        if self.runs == Some(reached.complete) {
            return String::new();
        }
        if reached.left == Some(Usd::ZERO) {
            return " Nothing is left of the spending stop, so there is no command to go on."
                .into();
        }
        let mut text = format!(
            " To go on, run modelshot watch {} --every {}",
            reached.from,
            self.every.trim()
        );
        if let Some(all) = self.runs {
            text += &format!(" --runs {}", all - reached.complete);
        }
        if let Some(usd) = reached.left {
            text += &format!(" --stop-at {usd}");
        }
        text += " with the other options you gave.";
        if let Some(usd) = reached.left {
            text +=
                &format!(" USD {usd} is what is left, so it takes the place of the first amount.");
        }
        if reached.unknown {
            text +=
                " Not every charge was reported, so less can be left. Look at your account first.";
        }
        text
    }
}

/// How far a schedule came, for the command that goes on with it.
struct Reached {
    complete: u32,
    /// What names the snapshot that every run repeats.
    from: String,
    /// What is left of the spending stop.
    left: Option<Usd>,
    /// Whether it can be less, because a charge was not reported.
    unknown: bool,
}

impl Reached {
    fn paid(&mut self, record: &Record) {
        let spent = analysis::summarize(record, None).operations;
        let known = spent.known_usd.unwrap_or_default();
        self.left = self.left.map(|usd| usd.remaining_after(known));
        self.unknown = self.left.is_some() && (spent.unreported > 0 || spent.linked_billing);
    }
}

/// Why a run ended before its first request, if it did.
fn unsent<'a>(error: &'a (dyn std::error::Error + 'static)) -> Option<&'a Error> {
    match error.downcast_ref() {
        Some(Error::Unsent(why)) => Some(why),
        _ => None,
    }
}

/// The date after a wait, or none for one that is too far away to be written.
fn date(now: u64, wait: Duration) -> Option<String> {
    /// The end of the year 9999.
    const LAST: u64 = 253_402_300_799_999;
    let at = u64::try_from(wait.as_millis()).ok()?.checked_add(now)?;
    (at <= LAST).then(|| utc(at))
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
        preflight_kind(Some(&self.out), "json")?;
        let seeded = self.suite.seed.is_some();
        let (plan, parent) = if let Some(path) = self.baseline {
            let r = study(&path)?;
            let home = Home::discover()?;
            let plan = recheck_plan(out, &home, &r, self.suite.seed)?;
            (plan, Some(r.id().into()))
        } else {
            (self.suite.plan(&Home::discover()?.settings()?)?, None)
        };
        let what = heading(&plan, parent.is_some());
        idle_seed(out, &plan, "--seed", seeded)?;
        keys::none_saved_in(&plan)?;
        manual::prepare(&self.out, plan, parent)?;
        writeln!(
            out,
            "{what}\nFill answer fields in {}. Share only each prompt with the model.\nKeep {} private and beside the sheet.\nThen run modelshot import {} --model NAME",
            shown(&self.out),
            shown(&manual::companion(&self.out)),
            typed_path(&self.out)
        )?;
        Ok(())
    }
}

#[derive(Args)]
pub struct Import {
    /// The sheet that prepare wrote, with your answers
    sheet: PathBuf,
    /// The name of the model that answered. Needed unless you give --saved-model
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
        preflight_kind(self.out.as_deref(), "modelshot")?;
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
        let job = manual::import(&self.sheet, model)?;
        let seed = seed_text(&job.plan, job.parent_id.is_some());
        let execute = self.execute_code;
        preview(out, &job.model, &job.plan, &[], &seed, execute, false)?;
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
        saved.show(out, &options)?;
        saved.settle(
            out,
            match options.out {
                Some(_) => {
                    "To grade every answer, import the sheet again with another name for --out."
                }
                None => "To grade every answer, import the sheet again.",
            },
        )?;
        let Some(parent) = parent else {
            return beside_baseline(out, &home, &saved);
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
                    typed_path(&saved.path)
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
    /// The .pending file of the run that was interrupted: its path, its name among your snapshots, or the name you gave to --out. Leave it out to list them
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
        let file = with_answers(&home, file);
        let same = |other: &Path| other.canonicalize().ok() == file.canonicalize().ok();
        if let Err(e) = preflight_kind(self.out.as_deref(), "modelshot") {
            // The run that is recovered does not stand in its own way.
            match e.downcast_ref() {
                Some(Error::Pending(other)) if same(other) => {}
                _ => return Err(e),
            }
        }
        let failed = |e: Error| -> Box<dyn std::error::Error> {
            let why = match e {
                // The answers are saved, so this did not fail.
                Error::Cleanup(_) => return e.into(),
                Error::Io(e) if e.kind() == io::ErrorKind::NotFound => {
                    "there is no file with this name. See your interrupted runs with modelshot recover".into()
                }
                e => e.to_string(),
            };
            format!("cannot recover {}. {}", shown(&file), names::capital(&why)).into()
        };
        let own = own_checkpoint(&home, &file).filter(|_| self.out.is_none() && !self.keep);
        let Some(own) = own else {
            let record = checkpoint::recover(&file).map_err(failed)?;
            save(out, &record, self.out.as_deref())?;
            let kept = if own_checkpoint(&home, &file).is_none() && is_pending(&file) {
                let mut kept = format!("{} is unchanged, and you can delete it now.", shown(&file));
                // Beside a file that was named with --out. A name that a
                // snapshot has is taken with or without this file.
                let name = file.with_extension("");
                if !inside(&file, &home.0) && name.symlink_metadata().is_err() {
                    kept += &format!(" Until then no run can use the name {}.", shown(&name));
                }
                kept
            } else {
                "The original checkpoint is unchanged.".into()
            };
            writeln!(
                out,
                "Recovered offline. {kept} An interrupted request may have incurred a charge."
            )?;
            return Ok(());
        };
        let (saved, archived) = home.recover_and_archive(&own).map_err(failed)?;
        stop::saved(&saved);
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

fn is_pending(file: &Path) -> bool {
    file.extension().is_some_and(|ending| ending == "pending")
}

/// The file with the answers of a run. The name that its snapshot was to get
/// leads there too, and so does a name in the history folder alone.
fn with_answers(home: &Home, typed: PathBuf) -> PathBuf {
    let beside = pending_name(&typed);
    if beside.is_file() {
        return beside;
    }
    let own = home.snapshots().join(&typed);
    if typed.components().count() == 1 && !typed.exists() && own.is_file() {
        own
    } else {
        typed
    }
}

fn inside(file: &Path, folder: &Path) -> bool {
    let (file, folder) = (file.canonicalize(), folder.canonicalize());
    matches!((file, folder), (Ok(file), Ok(folder)) if file.starts_with(&folder))
}

/// The same file under the name that the history folder has for it.
fn own_checkpoint(home: &Home, file: &Path) -> Option<PathBuf> {
    let folder = home.snapshots();
    let parent = file.parent().filter(|p| !p.as_os_str().is_empty());
    let parent = parent.unwrap_or(Path::new(".")).canonicalize().ok()?;
    (parent == folder.canonicalize().ok()? && is_pending(file))
        .then(|| Some(folder.join(file.file_name()?)))?
}

/// The runs that ended without a snapshot, each with the command that saves
/// its answers.
fn interrupted(out: &mut impl Write, home: &Home) -> Result<()> {
    let files = home.history(false)?.pending;
    if files.is_empty() {
        writeln!(
            out,
            "No interrupted runs in {}. A run with --out keeps its answers beside that file. To save those, run modelshot recover with the name you gave to --out.",
            shown(&home.snapshots())
        )?;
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
                writeln!(out, "  modelshot recover {}", typed_path(&file))?;
            }
            Err(e) => writeln!(
                out,
                "\n{}\n  {}",
                shown(&file),
                names::sentence(&e.to_string())
            )?,
        }
    }
    Ok(())
}

fn answered(record: &Record) -> String {
    let all = &record.run().observations;
    let done = all.iter().filter(|o| o.response.status == Status::Complete);
    format!("{} of {} answers", done.count(), all.len())
}

/// Show a plan and carry it out, unless it was only to be shown. `repeats` is
/// what names the snapshot that is asked again, also after this run.
fn ask(
    out: &mut impl Write,
    job: Capture,
    notes: &[String],
    target: &Target,
    options: &CaptureOptions,
    seeded: bool,
    repeats: Option<&str>,
) -> Result<Option<Saved>> {
    let repeat = repeats.is_some();
    let text = seed_text(&job.plan, repeat);
    preview(
        out,
        &job.model,
        &job.plan,
        notes,
        &text,
        options.execute_code,
        false,
    )?;
    let option = if repeat { "--fresh-seed" } else { "--seed" };
    idle_seed(out, &job.plan, option, seeded)?;
    let number = seed(&job.plan, repeat);
    if options.dry_run {
        if options.show_questions {
            system_prompt(out, &job.model)?;
            for task in &job.plan.tasks {
                question(out, &task.id, &task.skill, &task.prompt)?;
            }
            writeln!(out)?;
        }
        nothing_sent(out, &Home::discover()?, target, &job.model)?;
        if let Some((option, n)) = number.filter(|_| !seeded) {
            writeln!(out, "Add {option} {n} to ask exactly these questions.")?;
        }
        return Ok(None);
    }
    let key = target.key(out, &job.model)?;
    let saved = send(out, job, options, target.allow_remote, key.as_ref())?;
    saved.show(out, options)?;
    let another = match options.out {
        Some(_) => " and another name for --out",
        None => "",
    };
    let how = match (repeats, number) {
        // The same command can mean another snapshot now, such as `latest`.
        (Some(snapshot), number) => {
            let number = number.map_or_else(String::new, |(option, n)| format!(" {option} {n}"));
            format!("modelshot recheck {snapshot}{number} with the other options you gave{another}")
        }
        (None, Some((option, n))) if !seeded => {
            format!("the same command with {option} {n}{another}")
        }
        _ if options.out.is_some() => "the same command again with another name for --out".into(),
        _ => "the same command again".into(),
    };
    saved.settle(out, &format!("To ask every question, run {how}."))?;
    Ok(Some(saved))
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

/// Tell somebody who typed a seed when it chooses nothing.
fn idle_seed(out: &mut impl Write, plan: &Plan, option: &str, typed: bool) -> Result<()> {
    if typed && fixed(plan) {
        writeln!(
            out,
            "A fixed benchmark always asks the same questions, so {option} changes nothing."
        )?;
    }
    Ok(())
}

fn heading(plan: &Plan, repeat: bool) -> String {
    format!("{}{}", asking::benchmark(plan), seed_text(plan, repeat))
}

/// The tokens that this many runs can use, to be multiplied with prices.
fn tokens(one: &Estimate, runs: u32) -> String {
    let all = |n: u64, kind| {
        let n = n.saturating_mul(runs.into());
        format!(
            "{} {kind} token{}",
            names::grouped(n),
            if n == 1 { "" } else { "s" }
        )
    };
    format!(
        "{} (an estimate) and at most {}",
        all(one.estimated_input_tokens, "input"),
        all(one.max_output_tokens, "output")
    )
}

/// How to get from tokens to money. No provider lists its prices for programs.
fn prices(out: &mut impl Write, provider: Provider, of: &str) -> Result<()> {
    if provider.remote() {
        writeln!(
            out,
            "{} bills input and output tokens. For a rough cost, multiply both numbers{of} by the prices on its page and add them.",
            names::provider(provider)
        )?;
    }
    Ok(())
}

/// Why the model of the offline example is refused anywhere else.
pub const ONLY_EXAMPLE: &str = "mock:example answers only the benchmark of the offline example. Use mock:perfect, mock:regressed or mock:flaky";

/// What a run is about to do, in about ten lines. Of several runs in a
/// schedule it is only one, and the numbers of all follow.
fn preview(
    out: &mut impl Write,
    model: &Model,
    plan: &Plan,
    notes: &[String],
    seed: &str,
    execute: bool,
    several: bool,
) -> Result<()> {
    // Outside the example the script would answer every question correctly.
    if model.provider == Provider::Mock
        && model.requested == example::MODEL
        && !example::asks(&plan.settings)
    {
        return Err(ONLY_EXAMPLE.into());
    }
    let sends = model.provider.remote() || model.provider.local();
    let bounds = sends.then(|| estimate(model, plan)).transpose()?;
    writeln!(out, "{}{seed}", asking::benchmark(plan))?;
    writeln!(out, "{}", modelshot_engine::display::design(plan))?;
    if let Some(bounds) = bounds {
        writeln!(out, "{}", bounds.coverage(plan))?;
        writeln!(
            out,
            "Provider {} · requested {:?} · up to {} (including retries)",
            model.provider.name(),
            model.requested,
            counted(bounds.max_requests as usize, "inference request")
        )?;
        terms(out, model, notes)?;
        writeln!(
            out,
            "{} {}.",
            if several {
                "Each run · about"
            } else {
                "About"
            },
            tokens(&bounds, 1)
        )?;
        if !several {
            prices(out, model.provider, "")?;
        }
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
            "{} · {} · {}",
            model.provider.name(),
            counted(plan.requests(), "response"),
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

/// Where a request goes and with which settings, before anything is sent.
pub fn terms(out: &mut impl Write, model: &Model, notes: &[String]) -> Result<()> {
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
    Ok(())
}

/// The end of a dry run: what a real one still needs.
pub fn nothing_sent(
    out: &mut impl Write,
    home: &Home,
    target: &Target,
    model: &Model,
) -> Result<()> {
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

/// What a sentence calls a snapshot that is asked again. Only the pinned one
/// is the baseline, because that is what somebody gets by that name.
fn called(home: &Home, old: &Record) -> &'static str {
    if home.pinned_id().as_deref() == Some(old.id()) {
        "the baseline"
    } else {
        "the snapshot it repeats"
    }
}

/// Which snapshot is repeated, and whether its model is asked again.
fn repeats(out: &mut impl Write, home: &Home, old: &Record, model: &Model) -> Result<()> {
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
    let likeness = asking::likeness(old, model, called(home, old));
    writeln!(out, "{line}\n{likeness}")?;
    Ok(())
}

fn percent(share: Option<f64>) -> String {
    share.map_or_else(|| "without a grade".into(), |s| format!("{:.1}%", s * 100.))
}

/// Why no run of a schedule could be compared with the snapshot it repeats.
fn unmatched(model: &Model) -> String {
    if model.provider == Provider::Mock {
        return "this snapshot has real answers, which a simulation cannot repeat. Choose a real model with --provider and --model".into();
    }
    format!(
        "this snapshot is a simulation, so a real model cannot be compared with it. Take a snapshot of this model first with modelshot snapshot --provider {} {}, then watch that one",
        model.provider.name(),
        typed_option("--model", &model.requested)
    )
}

/// A run as it was saved, complete or not.
struct Saved {
    record: Record,
    path: PathBuf,
    /// How long the requests took, if there were any.
    took: Option<Duration>,
}

impl Saved {
    fn show(&self, out: &mut impl Write, options: &CaptureOptions) -> Result<()> {
        writeln!(out, "Saved {}", shown(&self.path))?;
        if let Some(time) = self.took {
            writeln!(out, "Took {}", clock(time))?;
        }
        let name = saved_as(&self.record, options.out.as_deref());
        render::summary(out, &self.record, &name)?;
        if options.execute_code {
            render::not_executed(out, &self.record)?;
        }
        Ok(())
    }

    /// Whether somebody stopped it before every question was asked.
    fn cut(&self) -> bool {
        // A stop while the provider limits requests leaves the last one refused.
        let unasked = [Status::Cancelled, Status::RateLimited];
        let unasked = |o: &study::Observation| unasked.contains(&o.response.status);
        stop::asked() && self.record.run().observations.iter().any(unasked)
    }

    /// Why there is not one answer, with the place of the evidence.
    fn failure(&self) -> Option<String> {
        let why = modelshot_engine::failure(&self.record)?;
        Some(format!("{why} Evidence saved at {}", shown(&self.path)))
    }

    /// An error unless the run went to its end and brought answers. One that
    /// gave up in between is told why and how to go on.
    fn settle(&self, out: &mut impl Write, again: &str) -> Result<()> {
        if self.cut() {
            return Err(stop::Stopped(format!(
                "stopped with {}. The partial snapshot is in {}. {again}",
                answered(&self.record),
                shown(&self.path)
            ))
            .into());
        }
        if let Some(why) = self.failure() {
            return Err(why.into());
        }
        if let Some(why) = gave_up(&self.record) {
            writeln!(out, "{why} {again}")?;
        }
        Ok(())
    }
}

/// What a run says before its first request, and when it stops.
struct Asking {
    sends: bool,
    requests: usize,
    ending: &'static str,
}

impl Control for Asking {
    fn stopped(&self) -> bool {
        if self.sends {
            stop::before_request()
        } else {
            stop::asked()
        }
    }

    fn started(&self, checkpoint: &Path) {
        stop::remember(checkpoint);
        let after = if self.ending == stop::AT_ONCE {
            " modelshot recover then saves the answers."
        } else {
            ""
        };
        let _ = writeln!(
            io::stderr(),
            "  0/{} Waiting for the first answer. {}{after}",
            self.requests,
            self.ending
        );
    }

    fn waits(&self, time: Duration) {
        stop::pause(time);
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
    keys::none_saved_in(&(&job.model, &job.plan, &job.answers))?;
    let permissions = Permissions {
        execute_code: options.execute_code,
        allow_remote,
    };
    let sends = job.model.provider.remote() || job.model.provider.local();
    let control = Asking {
        sends,
        requests: job.plan.requests(),
        ending: stop::listen(),
    };
    if sends {
        // Never contact a provider when nobody can read what it involves.
        out.flush()?;
    }
    let start = Instant::now();
    let (record, path) = job
        .save_with_key(
            &Home::discover()?,
            options.out.as_deref(),
            permissions,
            |i, n, s| {
                // One that was cut off can be read and graded all the same.
                if matches!(
                    s,
                    Status::Complete
                        | Status::Truncated
                        | Status::Refused
                        | Status::UnknownFinish
                        | Status::InvalidResponse
                ) {
                    stop::answered();
                }
                // After a stop nothing else is asked, which one message says.
                if sends && s != Status::Cancelled {
                    let time = clock(start.elapsed());
                    let _ = writeln!(io::stderr(), "  {i}/{n} {} · {time}", s.label());
                }
            },
            control,
            key,
        )
        .map_err(unsaved)?;
    stop::saved(&path);
    let took = sends.then(|| start.elapsed());
    Ok(Saved { record, path, took })
}

/// Where the answers are when there is no snapshot, and how to get them.
fn unsaved(e: Error) -> Box<dyn std::error::Error> {
    match e {
        Error::Unsaved(file, why) => format!(
            "{}. The run was not saved as a snapshot, but the answers {} are kept. Solve the problem, then run modelshot recover {} to save them",
            why.to_string().trim_end_matches('.'),
            match *why {
                Error::LastLost(_) => "before the last one",
                _ => "that arrived",
            },
            typed_path(&file)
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

/// What changed since the snapshot that a schedule repeats, and what the exact
/// test says of it. The compare command shows the rest.
fn moved(out: &mut impl Write, old: &Record, new: &Record, with: &str) -> Result<()> {
    let cmp = analysis::compare(old, new, None, DEFAULT_THRESHOLD)?;
    let moves = Moves::count(&cmp, &View::new(Some(old), new));
    write!(out, "Compared with {with}")?;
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
        if !group.complete() {
            write!(out, " {}", render::basis(group))?;
        }
    }
    write!(
        out,
        " · {} scored lower{}, {} higher",
        counted(moves.lower, "question"),
        match moves.format {
            0 => String::new(),
            n => format!(" ({n} only for the format)"),
        },
        moves.higher
    )?;
    if moves.waiting > 0 {
        let wait = if moves.waiting == 1 { "waits" } else { "wait" };
        let answers = counted(moves.waiting, "answer");
        write!(out, " · {answers} {wait} for your judgment")?;
    }
    if moves.lost > 0 {
        write!(out, " · {} lost the grade", counted(moves.lost, "answer"))?;
    }
    writeln!(out)?;
    let whole = |d: &&Delta| d.category.is_none() && d.track == Track::Replay;
    if let Some(replay) = cmp.groups.iter().find(whole) {
        let told = told::certainty(Certainty::of(&cmp, replay));
        writeln!(out, "Exact test: {}. {}", told.title, told.detail)?;
    }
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
        typed_path(&path)
    })
}

fn partial(out: &mut impl Write, home: &Home, old: &Record) -> Result<()> {
    let coverage = analysis::summarize(old, None).coverage();
    if coverage.partial() {
        let pinned = home.pinned_id().as_deref() == Some(old.id());
        writeln!(
            out,
            "Warning · PARTIAL {} ({}/{} graded) · missing observations may bias comparisons.",
            if pinned { "baseline" } else { "snapshot" },
            coverage.graded,
            coverage.total
        )?;
    }
    Ok(())
}

fn recheck_plan(
    out: &mut impl Write,
    home: &Home,
    old: &Record,
    seed: Option<u64>,
) -> Result<Plan> {
    partial(out, home, old)?;
    let plan = old.run().plan.recheck(seed.unwrap_or(now_ms()?))?;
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

#[cfg(test)]
mod tests {
    use super::*;
    use clap::FromArgMatches;

    fn watch(more: &[&str]) -> Watch {
        let command = Watch::augment_args(clap::Command::new("watch"));
        let given = ["watch", "latest", "--every", "1h"].iter().chain(more);
        Watch::from_arg_matches(&command.get_matches_from(given)).unwrap()
    }

    #[test]
    fn a_stopped_schedule_goes_on_with_what_is_left_of_its_spending_stop() {
        let left = |usd: &str| Some(usd.parse().unwrap());
        let told = |more, complete, left| {
            let (from, unknown) = ("ab12".into(), false);
            let reached = Reached {
                complete,
                from,
                left,
                unknown,
            };
            watch(more).stopped(&reached, None).0
        };
        assert_eq!(
            told(&["--runs", "5", "--stop-at", "0.30"], 1, left("0.18")),
            "stopped with 1 of 5 runs complete. To go on, run modelshot watch ab12 --every 1h --runs 4 --stop-at 0.18 with the other options you gave. USD 0.18 is what is left, so it takes the place of the first amount."
        );
        assert_eq!(
            told(&[], 1, None),
            "stopped with 1 run complete. To go on, run modelshot watch ab12 --every 1h with the other options you gave."
        );
        let none = told(&["--runs", "5"], 2, left("0"));
        assert!(none.ends_with("so there is no command to go on."), "{none}");
    }
}
