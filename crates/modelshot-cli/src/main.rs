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
    /// Create your data folder and show where it is
    Init,
    /// Show or change the defaults that a new snapshot starts from
    Config(setup::Config),
    /// Show where Modelshot keeps its files on this computer
    Paths(setup::Paths),
    /// Make a simulated pair of snapshots and compare them. Nothing is sent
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
    /// Ask a model the questions of a benchmark and save its answers
    Snapshot(capture::Snapshot),
    /// Ask the questions of a snapshot again and compare the answers
    Recheck(capture::Recheck),
    /// Repeat a snapshot at a set interval, such as every 6h, while this stays open
    Watch(capture::Watch),
    /// Write the questions into a sheet, to ask a model by hand
    Prepare(capture::Prepare),
    /// Read the answers you put into a sheet and save them as a snapshot
    Import(capture::Import),
    /// Save the answers of a run that was interrupted. Nothing is sent
    Recover(capture::Recover),
    /// List your snapshots, and how the scores of each model moved
    History(history::List),
    /// Show or choose the snapshot that later runs are compared with
    Baseline(history::Baseline),
    /// Show how the score of one model moved from run to run
    Trend(history::Trend),
    /// Show the settings, scores, questions and graded answers of a snapshot
    Inspect(reading::Inspect),
    /// Show what changed between two snapshots
    Compare(reading::Compare),
    /// Look for words in the questions and answers of a snapshot
    Find(reading::Find),
    /// Check that a snapshot is intact and its automatic grades are right
    Verify(grading::Verify),
    /// Run the automatic rules again on the saved answers. Nothing is sent
    Regrade(grading::Regrade),
    /// List the answers that wait for a person, read one and grade it. The original never changes
    Review(grading::ReviewAnswer),
    /// Send one written answer to a model that you choose as its judge
    Judge(grading::Judge),
    /// Write a report to read in a browser, or as JSON for programs
    Export(share::Export),
    /// See whether the harder questions really were harder for a model
    Calibrate(planning::Calibrate),
    /// Estimate how often a comparison would notice a change of a given size
    Power(planning::Power),
    /// Say whether this computer can run Rust programs in a closed container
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
    stop::prepare();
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
