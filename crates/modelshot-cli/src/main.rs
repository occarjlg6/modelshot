mod account;
mod legacy;
mod marketplace;
mod options;
mod render;

use clap::{Parser, Subcommand};
use modelshot_core::{
    analysis,
    bench::{Plan, Preset},
    study::{
        self, Method, Model, Provider, Record, Review, Subject, Verdict, now_ms, read_bounded,
    },
};
use modelshot_engine::{
    Capture, Permissions, billing_note, estimate, manual, report, sandbox, schedule,
    storage::{Document, Home, utc},
};
use options::{
    CaptureOptions, Suite, Target, fraction, method, mock_profile, preset, provider, subject,
};
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant, SystemTime};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Five percentage points, as the methodology explains.
const DEFAULT_THRESHOLD: f64 = 0.05;

#[derive(Parser)]
#[command(
    version,
    about = "Local, reproducible model evaluations and inspectable comparisons"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Create a personal data directory, preferences and rebuildable history index
    Init,
    /// Read or set non-secret defaults
    Config {
        /// Preserve the previous file and restore safe offline defaults
        #[arg(long, exclusive = true)]
        reset: bool,
        #[arg(long,value_parser=provider)]
        provider: Option<Provider>,
        #[arg(long)]
        model: Option<String>,
        #[arg(long,value_parser=preset)]
        preset: Option<Preset>,
        #[arg(long)]
        repeats: Option<u8>,
        #[arg(long)]
        max_output_tokens: Option<u32>,
    },
    /// Save a simulated pair and compare them entirely offline
    Demo {
        /// Generate the original three-task v1 fixture for compatibility checks
        #[arg(long)]
        legacy: bool,
        #[arg(long, default_value_t = 42)]
        seed: u64,
        /// New directory for this pair (defaults to a timestamped folder in modelshot-runs)
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Capture replay and fresh results. Defaults to a safe mock profile
    Snapshot {
        #[command(flatten)]
        suite: Suite,
        #[command(flatten)]
        target: Target,
        #[command(flatten)]
        options: CaptureOptions,
    },
    /// Repeat a baseline's replay tasks and generate matched fresh tasks
    Recheck {
        baseline: PathBuf,
        #[arg(long)]
        fresh_seed: Option<u64>,
        #[command(flatten)]
        target: Target,
        #[command(flatten)]
        options: CaptureOptions,
    },
    /// Schedule foreground rechecks every 30m, 6h, 7d, etc. Ctrl+C stops
    Watch {
        baseline: PathBuf,
        #[arg(long)]
        every: String,
        /// Maximum additional snapshots. Required for remote providers
        #[arg(long)]
        runs: Option<u32>,
        /// Start with a run now, instead of after the first interval
        #[arg(long)]
        start_now: bool,
        #[arg(long)]
        execute_code: bool,
        #[command(flatten)]
        target: Target,
    },
    /// Write an editable prompt sheet plus a private companion for manual import
    Prepare {
        #[command(flatten)]
        suite: Suite,
        #[arg(long,conflicts_with_all=["preset","repeats","difficulty","code","writing","repository","pack"])]
        baseline: Option<PathBuf>,
        #[arg(long)]
        out: PathBuf,
    },
    /// Import answers from a prepared sheet, leaving unanswered slots missing
    Import {
        sheet: PathBuf,
        #[arg(long)]
        model: String,
        #[arg(long,value_parser=subject,default_value="unknown")]
        subject: Subject,
        #[arg(long)]
        execute_code: bool,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// List personal history and descriptive trends
    History {
        #[arg(long)]
        rebuild: bool,
        #[arg(long)]
        model: Option<String>,
        /// Change of the Replay score that a trend reports as abrupt (0–1)
        #[arg(long,value_parser=fraction,allow_negative_numbers=true,default_value_t=DEFAULT_THRESHOLD)]
        threshold: f64,
    },
    /// Recover completed answers from an interrupted .pending file, entirely offline
    Recover {
        file: PathBuf,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Verify a snapshot and display the complete grading evidence
    Inspect {
        file: PathBuf,
        #[arg(long)]
        task: Option<String>,
        #[arg(long,value_parser=method)]
        method: Option<Method>,
        #[arg(long)]
        failures: bool,
    },
    /// Check schema, content hash, prompts, cases and deterministic scores
    Verify { file: PathBuf },
    /// Recompute scores locally, writing a derived v2 snapshot
    Regrade {
        file: PathBuf,
        /// Regrading is always offline
        #[arg(long)]
        offline: bool,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Append a human verdict from a JSON file without changing the original
    Review {
        file: PathBuf,
        #[arg(long)]
        task: String,
        #[arg(long, default_value_t = 1)]
        attempt: u8,
        #[arg(long)]
        reviewer: String,
        #[arg(long)]
        verdict: PathBuf,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Send ONE written answer and its reference to an explicitly chosen judge
    Judge {
        file: PathBuf,
        #[arg(long)]
        task: String,
        #[arg(long, default_value_t = 1)]
        attempt: u8,
        #[command(flatten)]
        target: Target,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Write a self-contained HTML or JSON report (full evidence by default)
    Export {
        file: PathBuf,
        /// Earlier run to compare against
        #[arg(long)]
        baseline: Option<PathBuf>,
        #[arg(long,default_value="html",value_parser=["html","json"])]
        format: String,
        /// Remove prompts, answers, reviewer records, configuration and identifiers
        #[arg(long)]
        redact: bool,
        /// Include history for this model and suite, up to this run
        #[arg(long,conflicts_with_all=["redact","method"])]
        with_history: bool,
        #[arg(long,value_parser=method)]
        method: Option<Method>,
        /// New report path (default: same basename with the report extension)
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Compare replay pairs and matched fresh groups
    Compare {
        baseline: PathBuf,
        latest: PathBuf,
        /// Exit nonzero for a lower mean score on any matched replay challenge
        #[arg(long)]
        fail_on_regression: bool,
        /// Show failed and newly ungraded replay attempts
        #[arg(long)]
        failures: bool,
        #[arg(long,value_parser=method)]
        method: Option<Method>,
        /// Minimum absolute effect considered practically relevant (0–1)
        #[arg(long,value_parser=fraction,allow_negative_numbers=true,default_value_t=DEFAULT_THRESHOLD)]
        threshold: f64,
    },
    /// Check design difficulty against scores on distinct fresh prompts
    Calibrate {
        /// One or more verified studies of the same candidate, in priority order
        #[arg(required = true)]
        files: Vec<PathBuf>,
        #[arg(long,value_parser=method,default_value="deterministic")]
        method: Method,
        /// Include per-task scores and source IDs as JSON on stdout
        #[arg(long)]
        json: bool,
    },
    /// Estimate exact McNemar power from design assumptions
    Power {
        #[arg(long)]
        pairs: usize,
        #[arg(long)]
        discordance: f64,
        #[arg(long, allow_negative_numbers = true)]
        effect: f64,
    },
    /// Check local container readiness for isolated Rust evaluation
    Sandbox,
    /// Find, download and share benchmarks made by other people
    Marketplace {
        #[command(subcommand)]
        command: marketplace::Marketplace,
    },
    /// Read the manual, or save it as a PDF
    Manual {
        /// Name of a section, or words to look for (default: the contents)
        #[arg(conflicts_with = "out")]
        topic: Vec<String>,
        /// New PDF file with the whole manual
        #[arg(long)]
        out: Option<PathBuf>,
    },
}

/// Standard output whose reader may leave early, as `head` does. The text that
/// nobody reads is dropped, so the command still saves its result and returns
/// the exit code it would return without a pipe. Only `flush` reports that the
/// reader left. Commands call it right before they contact a provider or wait
/// for the next run, because nobody would see what they are about to do.
struct Output<W> {
    inner: W,
    closed: bool,
}

impl<W: Write> Write for Output<W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.closed {
            return Ok(bytes.len());
        }
        match self.inner.write(bytes) {
            Err(e) if e.kind() == io::ErrorKind::BrokenPipe => {
                self.closed = true;
                Ok(bytes.len())
            }
            result => result,
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        if self.closed {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        self.inner.flush()
    }
}

/// Reading the commands and options takes more than the 1 MiB that Windows gives
/// to the first thread when the program is built without optimizations. macOS
/// and Linux give 8 MiB, so the work runs in a thread that has them everywhere.
fn main() -> ExitCode {
    let work = std::thread::Builder::new()
        .name("modelshot".into())
        .stack_size(8 << 20)
        .spawn(start);
    match work.map(std::thread::JoinHandle::join) {
        Ok(Ok(code)) => code,
        // The panic has already printed what happened.
        Ok(Err(_)) => ExitCode::from(101),
        Err(err) => {
            let _ = writeln!(io::stderr(), "modelshot: could not start. {err}");
            ExitCode::FAILURE
        }
    }
}

fn start() -> ExitCode {
    let mut out = Output {
        inner: io::stdout().lock(),
        closed: false,
    };
    match run(Cli::parse().command, &mut out) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            if err
                .downcast_ref::<io::Error>()
                .is_some_and(|e| e.kind() == io::ErrorKind::BrokenPipe)
            {
                let _ = writeln!(
                    io::stderr(),
                    "modelshot: the reader of this output closed it. Stopped before the next request."
                );
                return ExitCode::FAILURE;
            }
            let _ = writeln!(io::stderr(), "modelshot: {err}");
            ExitCode::FAILURE
        }
    }
}

fn load(path: &Path) -> Result<Document> {
    Document::load(path).map_err(|e| format!("cannot read {path:?}. {e}").into())
}

fn study(path: &Path) -> Result<Record> {
    match load(path)? {
        Document::Study(r) => Ok(*r),
        Document::Demo(_) => Err("this is a legacy v1 demo. Use inspect or compare for these files. Run modelshot demo to create a recheckable pair.".into()),
    }
}

fn preflight_output(path: Option<&Path>) -> Result<()> {
    if let Some(p) = path {
        modelshot_engine::require_new(p)?;
        if let Some(parent) = p.parent().filter(|v| !v.as_os_str().is_empty())
            && !parent.is_dir()
        {
            return Err(format!("output directory {parent:?} does not exist").into());
        }
    }
    Ok(())
}

fn save(out: &mut impl Write, record: &Record, custom: Option<&Path>) -> Result<()> {
    let path = Home::discover()?.save(record, custom)?;
    writeln!(out, "Saved {path:?}")?;
    render::summary(out, record, None, false)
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
    allow_remote: bool,
    opts: &CaptureOptions,
) -> Result<Option<Record>> {
    plan_preview(out, &job.model, &job.plan)?;
    if opts.dry_run {
        return Ok(None);
    }
    preflight_output(opts.out.as_deref())?;
    let permissions = Permissions {
        execute_code: opts.execute_code,
        allow_remote,
    };
    let display = job.model.provider.remote() || job.model.provider.local();
    if display {
        // Never contact a provider when nobody can read what it involves.
        out.flush()?;
    }
    let (result, path) = job.save(
        &Home::discover()?,
        opts.out.as_deref(),
        permissions,
        |i, n, s| {
            if display {
                let _ = writeln!(io::stderr(), "  {i}/{n} {}", s.label());
            }
        },
        || false,
    )?;
    writeln!(out, "Saved {path:?}")?;
    render::summary(out, &result, None, false)?;
    if opts.execute_code {
        render::not_executed(out, &result)?;
    }
    if let Some(why) = modelshot_engine::failure(&result) {
        return Err(format!("{why} Evidence saved at {path:?}").into());
    }
    Ok(Some(result))
}

fn demo(out: &mut impl Write, seed: u64, directory: Option<PathBuf>) -> Result<()> {
    let (a, b) = modelshot_engine::example(seed)?;
    let dir = directory.unwrap_or_else(|| {
        Path::new("modelshot-runs").join(format!("{}-{}", a.run().created_ms, std::process::id()))
    });
    modelshot_engine::storage::new_private_directory(&dir)?;
    let first = dir.join("baseline.modelshot");
    let last = dir.join("latest.modelshot");
    a.save(&first)?;
    b.save(&last)?;
    let (a, b) = (study(&first)?, study(&last)?);
    writeln!(
        out,
        "SIMULATED offline demo · no API charges\nSaved {first:?}\nSaved {last:?}"
    )?;
    writeln!(
        out,
        "Reproduced all {} baseline challenges independently with seed {seed}.",
        a.run().plan.tasks.len()
    )?;
    render::demo(out, &a, &b)?;
    writeln!(
        out,
        "\nInspect all evidence with modelshot inspect {last:?}\nRepeat the baseline with modelshot recheck {first:?}\nSee statistics with modelshot compare {first:?} {last:?}"
    )?;
    Ok(())
}

/// The manual in a terminal: its contents, one section or what matches.
fn read_manual(out: &mut impl Write, topic: &str) -> Result<()> {
    let text = modelshot_guide::manual();
    if topic.is_empty() {
        writeln!(out, "{}", text.title)?;
        for chapter in &text.chapters {
            writeln!(out, "\n{}", chapter.title)?;
            for section in &chapter.sections {
                writeln!(out, "  {}", section.title)?;
            }
        }
        writeln!(out, "\nRead one with modelshot manual NAME")?;
        return Ok(());
    }
    // A person reads lines as wide as a page, a program whole paragraphs.
    let width = io::stdout().is_terminal().then_some(78);
    let mut show = |text: String| match width {
        Some(width) => writeln!(out, "{}", render::wrapped(&text, width)),
        None => writeln!(out, "{text}"),
    };
    let named = text.find(&modelshot_guide::address(topic));
    let hits = text.search(topic);
    // One match needs no choice.
    let only = hits.first().filter(|_| hits.len() == 1).map(|h| h.place);
    if let Some(place) = named.or(only) {
        let chapter = &text.chapters[place.chapter];
        let section = text.section(place);
        show(section.map_or_else(|| chapter.printed(), |s| s.printed()))?;
        return Ok(());
    }
    if hits.is_empty() {
        return Err(format!("nothing in the manual matches {topic:?}").into());
    }
    for hit in &hits {
        if let Some(section) = text.section(hit.place) {
            show(format!("{}\n  {}", section.title, hit.excerpt))?;
        }
    }
    Ok(())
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

fn run(command: Command, out: &mut impl Write) -> Result<()> {
    match command {
        Command::Demo {
            seed,
            out: dir,
            legacy,
        } => {
            if legacy {
                legacy::demo_pair(out, seed, dir)?;
            } else {
                demo(out, seed, dir)?;
            }
        }
        Command::Init => {
            let home = Home::discover()?;
            home.init()?;
            home.settings()?;
            writeln!(
                out,
                "Personal data: {:?}\nPreferences: {:?}\nSnapshots: {:?}\nHistory index: {:?}",
                home.0,
                home.preferences_path(),
                home.snapshots(),
                home.index_path()
            )?;
        }
        Command::Config {
            reset,
            provider,
            model,
            preset,
            repeats,
            max_output_tokens,
        } => {
            let home = Home::discover()?;
            if reset && let Some(path) = home.reset_settings()? {
                writeln!(out, "Kept previous preferences at {path:?}")?;
            }
            let mut prefs = home.settings()?;
            // Accept the same spelling as snapshot and recheck.
            let profile = model.as_deref().and_then(mock_profile).map(str::to_owned);
            let (provider, model) = match (provider, profile) {
                (None | Some(Provider::Mock), Some(name)) => (Some(Provider::Mock), Some(name)),
                _ => (provider, model),
            };
            if provider.is_some()
                || model.is_some()
                || preset.is_some()
                || repeats.is_some()
                || max_output_tokens.is_some()
            {
                if provider.is_some_and(|p| p != prefs.provider) && model.is_none() {
                    return Err("supply --model when changing the default provider".into());
                }
                if provider.is_some_and(|p| p != prefs.provider) {
                    prefs.desktop_endpoint = None;
                }
                prefs.provider = provider.unwrap_or(prefs.provider);
                prefs.model = model.unwrap_or(prefs.model);
                prefs.preset = preset.unwrap_or(prefs.preset);
                prefs.repeats = repeats.unwrap_or(prefs.repeats);
                prefs.max_output_tokens = max_output_tokens.unwrap_or(prefs.max_output_tokens);
                home.save_settings(&prefs)?;
            }
            writeln!(
                out,
                "{:?}\n{}",
                home.preferences_path(),
                serde_json::to_string_pretty(&prefs)?
            )?;
        }
        Command::Snapshot {
            suite,
            target,
            options,
        } => {
            let prefs = Home::discover()?.settings()?;
            let job = Capture {
                model: target.resolve(&prefs, None)?,
                plan: suite.plan(&prefs)?,
                parent_id: None,
                answers: None,
            };
            capture(out, job, target.allow_remote, &options)?;
        }
        Command::Recheck {
            baseline,
            fresh_seed,
            target,
            options,
        } => {
            let old = study(&baseline)?;
            let model = target.resolve(&Home::discover()?.settings()?, Some(&old))?;
            let plan = recheck_plan(out, &old, fresh_seed)?;
            let job = Capture {
                model,
                plan,
                parent_id: Some(old.id().into()),
                answers: None,
            };
            if let Some(new) = capture(out, job, target.allow_remote, &options)? {
                if old.run().simulated == new.run().simulated {
                    render::comparison(out, &old, &new, None, DEFAULT_THRESHOLD, true)?;
                } else {
                    writeln!(
                        out,
                        "Skipped paired analysis across simulated and real runs."
                    )?;
                }
            }
        }
        Command::Watch {
            baseline,
            every,
            runs,
            start_now,
            execute_code,
            target,
        } => {
            let mut last = study(&baseline)?;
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
                schedule::interval(&every)?,
                runs,
                &model,
                start_now,
            )?;
            writeln!(
                out,
                "Foreground snapshots every {every}. Stop with Ctrl+C. Missed intervals are skipped.\n{}",
                billing_note(model.provider)
            )?;
            let opts = CaptureOptions {
                out: None,
                execute_code,
                dry_run: false,
            };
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
                    std::thread::sleep(left.min(Duration::from_secs(1)));
                }
                let plan = last.run().plan.recheck(now_ms()?)?;
                model.stop_at_usd = timer.remaining();
                let job = Capture {
                    model: model.clone(),
                    plan,
                    parent_id: Some(last.id().into()),
                    answers: None,
                };
                last = capture(out, job, target.allow_remote, &opts)?
                    .ok_or("schedule did not capture a run")?;
                timer.finish(Instant::now(), &analysis::summarize(&last, None).operations);
            }
            writeln!(out, "{}", timer.stop_reason().unwrap_or("Schedule ended."))?;
        }
        Command::Prepare {
            suite,
            baseline,
            out: file,
        } => {
            let (plan, parent) = if let Some(path) = baseline {
                let r = study(&path)?;
                (recheck_plan(out, &r, suite.seed)?, Some(r.id().into()))
            } else {
                (suite.plan(&Home::discover()?.settings()?)?, None)
            };
            preflight_output(Some(&file))?;
            manual::prepare(&file, plan, parent)?;
            writeln!(
                out,
                "Fill answer fields in {file:?}. Share only each prompt with the model.\nKeep {:?} private and beside the sheet.",
                manual::companion(&file)
            )?;
        }
        Command::Import {
            sheet,
            model,
            subject,
            execute_code,
            out: file,
        } => {
            let mut m = Model::new(Provider::Manual, model);
            m.subject = subject;
            capture(
                out,
                manual::import(&sheet, m)?,
                false,
                &CaptureOptions {
                    out: file,
                    dry_run: false,
                    execute_code,
                },
            )?;
        }
        Command::History {
            rebuild,
            model,
            threshold,
        } => {
            let history = Home::discover()?.history(rebuild)?;
            render::history(out, &history, model.as_deref(), threshold)?;
        }
        Command::Recover { file, out: path } => {
            preflight_output(path.as_deref())?;
            let record = modelshot_engine::checkpoint::recover(&file)
                .map_err(|e| format!("cannot recover {file:?}. {e}"))?;
            save(out, &record, path.as_deref())?;
            writeln!(
                out,
                "Recovered offline. The original checkpoint is unchanged. An interrupted request may have incurred a charge."
            )?;
        }
        Command::Inspect {
            file,
            task,
            method,
            failures,
        } => match load(&file)? {
            Document::Demo(r) => {
                if task.is_some() || method.is_some() || failures {
                    return Err("v1 demo inspection displays the entire file".into());
                }
                legacy::inspect(out, &r)?;
            }
            Document::Study(r) => render::inspect(out, &r, method, task.as_deref(), failures)?,
        },
        Command::Verify { file } => {
            let id = match load(&file)? {
                Document::Demo(r) => r.id().to_owned(),
                Document::Study(r) => r.id().to_owned(),
            };
            writeln!(
                out,
                "Verified SHA-256 {id} and grading evidence. Integrity does not authenticate provenance."
            )?;
        }
        Command::Regrade {
            file, out: path, ..
        } => match load(&file)? {
            Document::Demo(r) => {
                if path.is_some() {
                    return Err(
                        "v1 scores are recomputed on load. A derived output requires v2.".into(),
                    );
                }
                legacy::inspect(out, &r)?;
            }
            Document::Study(r) => save(out, &r.regrade()?, path.as_deref())?,
        },
        Command::Review {
            file,
            task,
            attempt,
            reviewer,
            verdict,
            out: path,
        } => {
            let marks: Verdict = serde_json::from_slice(&read_bounded(&verdict, 65536)?)
                .map_err(|_| "invalid verdict JSON")?;
            let revised = study(&file)?.review(
                &task,
                attempt,
                Review {
                    reviewer,
                    verdict: marks,
                    recorded_ms: now_ms()?,
                    judge: None,
                },
            )?;
            save(out, &revised, path.as_deref())?;
        }
        Command::Judge {
            file,
            task,
            attempt,
            target,
            out: path,
        } => {
            preflight_output(path.as_deref())?;
            if target.provider.is_none() || target.model.is_none() {
                return Err("select an explicit --provider and --model for judging".into());
            }
            if target.provider == Some(Provider::Mock) {
                return Err("mock profiles simulate candidate answers only. For judge choose a local or hosted model, or use review for offline grading.".into());
            }
            let model = target.resolve(&Home::discover()?.settings()?, None)?;
            if model.provider.remote() && !target.allow_remote {
                return Err(modelshot_engine::Error::Consent.into());
            }
            let item = study(&file)?;
            let (t, o) = item.run().find(&task, attempt)?;
            if !matches!(t.rubric, modelshot_core::bench::Rubric::Written { .. })
                || o.response.status != study::Status::Complete
            {
                return Err("judge needs a completed written response".into());
            }
            let prompt = study::judge_prompt(t, o.response.raw.as_deref().unwrap_or_default());
            writeln!(
                out,
                "Judge request includes question, rubric, reference and answer for {} / {:?} · {} bytes · up to {} requests\n{}",
                model.provider.name(),
                model.requested,
                prompt.len(),
                (1 + u32::from(model.retries)).min(model.max_requests.unwrap_or(u32::MAX)),
                billing_note(model.provider)
            )?;
            out.flush()?;
            let revised =
                modelshot_engine::judge(&item, &task, attempt, model, target.allow_remote)?;
            save(out, &revised, path.as_deref())?;
            if revised.run().kind == study::Kind::FailedJudgment {
                return Err(
                    "judge returned no usable verdict. Evidence saved and previous grade retained"
                        .into(),
                );
            }
        }
        Command::Export {
            file,
            baseline,
            format,
            redact,
            with_history,
            method,
            out: path,
        } => {
            let current = load(&file)?;
            let previous = baseline.as_deref().map(load).transpose()?;
            let history = if with_history {
                Home::discover()?.history(true)?.entries
            } else {
                Vec::new()
            };
            let bytes = report::render(
                &current,
                previous.as_ref(),
                &history,
                report::Options {
                    redact,
                    method,
                    json: format == "json",
                },
            )?;
            let destination = path.unwrap_or_else(|| file.with_extension(format));
            preflight_output(Some(&destination))?;
            study::write_new(&destination, &bytes)?;
            writeln!(
                out,
                "Saved {} report {destination:?}",
                if redact {
                    "redacted aggregate"
                } else {
                    "full evidence (private)"
                }
            )?;
            if with_history && report::comparable(&current, &history)?.len() < 2 {
                writeln!(out, "{}", report::NO_HISTORY)?;
            }
        }
        Command::Compare {
            baseline,
            latest,
            method,
            threshold,
            failures,
            fail_on_regression,
        } => {
            match (load(&baseline)?, load(&latest)?) {
                (Document::Demo(a), Document::Demo(b)) => {
                    if method.is_some() || threshold != DEFAULT_THRESHOLD {
                        return Err("v1 demo files have one fixed grading method and no practical threshold. Leave out --method and --threshold.".into());
                    }
                    legacy::comparison(out, &a, &b, failures)?;
                    if fail_on_regression
                        && modelshot_core::compare(&a, &b)?
                            .iter()
                            .any(|p| p.change == modelshot_core::Change::Regressed)
                    {
                        return Err("observed a lower replay score".into());
                    }
                }
                (Document::Study(a), Document::Study(b)) => {
                    let cmp = render::comparison(out, &a, &b, method, threshold, failures)?;
                    if fail_on_regression {
                        if cmp.paired.iter().all(|p| p.matched_attempts == 0) {
                            return Err(
                                "no comparable replay answers. Regression check is inconclusive."
                                    .into(),
                            );
                        }
                        if cmp.paired.iter().any(
                            |p| matches!((p.before,p.after), (Some(x),Some(y)) if y + 1e-12 < x),
                        ) {
                            return Err("observed a lower replay task score. This check does not establish statistical significance.".into());
                        }
                    }
                }
                _ => return Err("cannot compare different snapshot schemas".into()),
            }
        }
        Command::Calibrate {
            files,
            method,
            json,
        } => {
            let (first, others) = files.split_first().ok_or("provide one or more snapshots")?;
            let mut calibration = analysis::Calibration::new(&study(first)?, method)?;
            for path in others {
                calibration.add(&study(path)?)?;
            }
            let profile = calibration.finish();
            if json {
                serde_json::to_writer_pretty(&mut *out, &profile)?;
                writeln!(out)?;
            } else {
                render::calibration(out, &profile)?;
            }
        }
        Command::Power {
            pairs,
            discordance,
            effect,
        } => {
            let p = analysis::power(pairs, discordance, effect)
                .ok_or("use 1–256 pairs, 0 < discordance ≤ 1 and |effect| ≤ discordance")?;
            writeln!(
                out,
                "Power {:.2}% for {pairs} independent binary pairs · two-sided exact McNemar α=0.05, no multiplicity correction",
                p * 100.
            )?;
        }
        Command::Marketplace { command } => marketplace::run(command, out)?,
        Command::Sandbox => {
            writeln!(out, "Required image: {}", sandbox::IMAGE)?;
            if !sandbox::Sandbox::detect(true).available() {
                return Err("sandbox unavailable: need local Linux Docker with cgroup v2 memory, swap, CPU and PID controls and pinned image".into());
            }
            writeln!(
                out,
                "Docker prerequisites available. Limits will be checked inside each container before compilation."
            )?;
        }
        Command::Manual { topic, out: file } => match file {
            Some(path) => {
                preflight_output(Some(&path))?;
                let pdf =
                    modelshot_guide::pdf(modelshot_guide::manual(), env!("CARGO_PKG_VERSION"));
                study::write_new(&path, &pdf).map_err(|e| match e {
                    study::Error::Io(e) => {
                        format!("could not save the manual to {path:?}. {e}").into()
                    }
                    e => Box::<dyn std::error::Error>::from(e),
                })?;
                writeln!(out, "Saved {path:?}")?;
            }
            None => read_manual(out, topic.join(" ").trim())?,
        },
    }
    Ok(())
}
