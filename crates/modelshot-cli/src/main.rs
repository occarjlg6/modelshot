mod benchmark;
mod capture;
mod common;
mod grading;
mod history;
mod key;
mod legacy;
mod marketplace;
mod models;
mod options;
#[cfg(test)]
mod parity;
mod planning;
mod reader;
mod reading;
mod reference;
mod render;
mod saved;
mod setup;
mod share;
mod stop;
mod wrap;

use clap::{CommandFactory, Parser, Subcommand};
use common::Result;
use std::io::{self, Write};
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    version,
    about = "Local, reproducible model evaluations and inspectable comparisons",
    after_help = "Begin with modelshot init, which shows where everything is kept, and modelshot demo, which works offline.\nEach command explains itself with --help, and modelshot manual SOMETHING looks it up in the manual.\n\nMODELSHOT_HOME names another data folder. MODELSHOT_MARKETPLACE names another marketplace."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

/// Each command says what it takes and what it does in the file of its group.
#[derive(Subcommand)]
enum Command {
    /// Create a personal data directory, preferences and rebuildable history index
    Init,
    /// Read or set non-secret defaults
    Config(setup::Config),
    /// Show where Modelshot keeps its files on this computer
    Paths(setup::Paths),
    /// Save a simulated pair and compare them entirely offline
    Demo(setup::Demo),
    /// Save, check and delete the API keys of the hosted providers
    Key {
        #[command(subcommand)]
        command: key::Key,
    },
    /// List the models that a provider offers
    Models(models::Models),
    /// Keep models and groups of settings under a name
    Saved {
        #[command(subcommand)]
        command: saved::Saved,
    },
    /// Write, check and keep your own benchmarks
    Benchmark {
        #[command(subcommand)]
        command: benchmark::Benchmark,
    },
    /// Capture replay and fresh results. Defaults to a safe mock profile
    Snapshot(capture::Snapshot),
    /// Repeat a baseline's replay tasks and generate matched fresh tasks
    Recheck(capture::Recheck),
    /// Schedule foreground rechecks every 30m, 6h, 7d, etc. Ctrl+C stops
    Watch(capture::Watch),
    /// Write an editable prompt sheet plus a private companion for manual import
    Prepare(capture::Prepare),
    /// Import answers from a prepared sheet, leaving unanswered slots missing
    Import(capture::Import),
    /// Recover completed answers from an interrupted .pending file, entirely offline
    Recover(capture::Recover),
    /// List personal history and descriptive trends
    History(history::List),
    /// Show or choose the snapshot that later runs are compared with
    Baseline(history::Baseline),
    /// Show how the score of one model moved from run to run
    Trend(history::Trend),
    /// Verify a snapshot and display the complete grading evidence
    Inspect(reading::Inspect),
    /// Compare replay pairs and matched fresh groups
    Compare(reading::Compare),
    /// Look for words in the questions and answers of a snapshot
    Find(reading::Find),
    /// Check schema, content hash, prompts, cases and deterministic scores
    Verify(grading::Verify),
    /// Recompute scores locally, writing a derived v2 snapshot if a grade changed
    Regrade(grading::Regrade),
    /// List the answers that wait for a person, read one and grade it. The original never changes
    Review(grading::ReviewAnswer),
    /// Send ONE written answer and its reference to an explicitly chosen judge
    Judge(grading::Judge),
    /// Write a self-contained HTML or JSON report (full evidence by default)
    Export(share::Export),
    /// Check design difficulty against scores on distinct fresh prompts
    Calibrate(planning::Calibrate),
    /// Estimate exact McNemar power from design assumptions
    Power(planning::Power),
    /// Check local container readiness for isolated Rust evaluation
    Sandbox,
    /// Find, download and share benchmarks made by other people
    Marketplace {
        #[command(subcommand)]
        command: marketplace::Marketplace,
    },
    /// Read the manual, or save it as a PDF
    Manual(setup::Manual),
    /// Write the reference of every command as Markdown
    #[command(hide = true)]
    Reference,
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
            stop::exit_code(err.as_ref())
        }
    }
}

fn run(command: Command, out: &mut impl Write) -> Result<()> {
    match command {
        Command::Init => setup::init(out),
        Command::Config(args) => args.run(out),
        Command::Paths(args) => args.run(out),
        Command::Demo(args) => args.run(out),
        Command::Key { command } => command.run(out),
        Command::Models(args) => args.run(out),
        Command::Saved { command } => command.run(out),
        Command::Benchmark { command } => command.run(out),
        Command::Snapshot(args) => args.run(out),
        Command::Recheck(args) => args.run(out),
        Command::Watch(args) => args.run(out),
        Command::Prepare(args) => args.run(out),
        Command::Import(args) => args.run(out),
        Command::Recover(args) => args.run(out),
        Command::History(args) => args.run(out),
        Command::Baseline(args) => args.run(out),
        Command::Trend(args) => args.run(out),
        Command::Inspect(args) => args.run(out),
        Command::Compare(args) => args.run(out),
        Command::Find(args) => args.run(out),
        Command::Verify(args) => args.run(out),
        Command::Regrade(args) => args.run(out),
        Command::Review(args) => args.run(out),
        Command::Judge(args) => args.run(out),
        Command::Export(args) => args.run(out),
        Command::Calibrate(args) => args.run(out),
        Command::Power(args) => args.run(out),
        Command::Sandbox => setup::sandbox(out),
        Command::Marketplace { command } => marketplace::run(command, out),
        Command::Manual(args) => args.run(out),
        Command::Reference => {
            write!(out, "{}", reference::markdown(Cli::command()))?;
            Ok(())
        }
    }
}
