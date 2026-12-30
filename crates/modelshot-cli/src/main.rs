mod account;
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

use clap::error::{ContextKind, ErrorKind};
use clap::{CommandFactory, FromArgMatches, Parser, Subcommand};
use common::Result;
use modelshot_engine::keys;
use std::error::Error;
use std::ffi::OsString;
use std::io::{self, Write};
use std::process::ExitCode;
use std::sync::LazyLock;

static LONG_VERSION: LazyLock<String> = LazyLock::new(|| {
    let terms = concat!(
        "\nCopyright 2026 Jose Lopez Garcia",
        "\nOpen source. You can use, change and share it under the GNU Affero General Public License, version 3",
        "\nNo warranty, to the extent permitted by law",
        "\nLicense: ",
        env!("CARGO_PKG_REPOSITORY"),
        "/blob/main/LICENSE",
        "\nSource code: ",
        env!("CARGO_PKG_REPOSITORY")
    );
    format!("{}{terms}", modelshot_core::VERSION)
});

#[derive(Parser)]
#[command(
    version = modelshot_core::VERSION,
    long_version = LONG_VERSION.as_str(),
    about = "Ask language models questions, grade and save their answers, and see later what changed",
    after_help = "\
Begin with modelshot init, which shows where everything is kept, and modelshot demo, which works offline.
Each command explains itself with --help, and modelshot manual SOMETHING looks it up in the manual.

Environment variables:
  MODELSHOT_HOME and MODELSHOT_MARKETPLACE name another data folder and another marketplace.
  ANTHROPIC_API_KEY, OPENAI_API_KEY, GEMINI_API_KEY and OPENROUTER_API_KEY hold your keys.

Exit codes:
  0 when all went well, 1 after an error or a check that failed, 2 after a mistake in the command
  and 130 when you stopped a run with Ctrl+C."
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
    /// Delete the snapshots of a model for good
    Delete(history::Delete),
    /// Run the automatic rules again on the saved answers. Nothing is sent
    Regrade(grading::Regrade),
    /// List the answers that wait for a person, read one and grade it. The original never changes
    Review(grading::ReviewAnswer),
    /// Send one written answer to a model that you choose as its judge
    Judge(grading::Judge),
    /// Write a report to read in a browser, or as JSON for programs
    Export(share::Export),
    /// Make an image of a result for a post, or copy it to paste
    Share(share::Share),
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
    /// Keep a copied picture until something else is copied
    #[command(hide = true)]
    HoldPicture(share::Hold),
}

/// Standard output whose reader may leave early, as `head` does. The text that
/// nobody reads is dropped, so the command still saves its result and returns
/// the exit code it would return without a pipe. Only `flush` reports that the
/// reader left. Commands call it right before they contact a provider or wait
/// for the next run, because nobody would see what they are about to do. Any
/// other failure, such as a full disk, says that it is about the output.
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
            result => result.map_err(unwritten),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        if self.closed {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        self.inner.flush().map_err(unwritten)
    }
}

fn unwritten(why: io::Error) -> io::Error {
    match why.kind() {
        io::ErrorKind::BrokenPipe | io::ErrorKind::Interrupted => why,
        kind => io::Error::new(kind, format!("the output could not be written. {why}")),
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

/// The command of these arguments. The help shows all of them in groups.
fn read(args: &[OsString]) -> std::result::Result<Cli, clap::Error> {
    // A change of -0,15 or -.1 is a number too, but clap would take it for
    // options, except behind an equals sign.
    let mut joined: Vec<OsString> = Vec::with_capacity(args.len());
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let mut arg = arg.clone();
        if arg == "--" {
            joined.push(arg);
            break;
        }
        if (arg == "--effect" || arg == "--threshold")
            && let Some(number) = args.as_slice().first().and_then(|next| next.to_str())
            && number.starts_with('-')
            && number[1..].starts_with(|c: char| c.is_ascii_digit() || c == '.' || c == ',')
        {
            arg.push("=");
            arg.push(number);
            args.next();
        }
        joined.push(arg);
    }
    joined.extend(args.cloned());
    let mut matches = reference::grouped(Cli::command()).try_get_matches_from(joined)?;
    Cli::from_arg_matches_mut(&mut matches)
        .map_err(|err| err.format(&mut reference::grouped(Cli::command())))
}

/// Whether somebody typed a key, alone, behind an option or in a longer text.
fn key_typed(args: &[OsString]) -> bool {
    args.iter().skip(1).any(|arg| {
        let arg = arg.to_string_lossy();
        let value = arg.split_once('=').map_or("", |(_, value)| value);
        keys::is_key(&arg) || keys::is_key(value) || keys::holds_key(&arg)
    })
}

const KEY_TYPED: &str = "this looks like an API key, so it is not repeated here. Never type a key on the command line. This one is now in the history of your shell, so replace it with a new one at its provider. Then run modelshot key save PROVIDER, which asks for the key and does not show it";

/// Why a command about keys was not understood, unless the words of clap do.
/// They repeat what was typed, which can be a key that looks like no other.
fn without_the_word(err: &clap::Error) -> Option<String> {
    use ContextKind::{InvalidArg, SuggestedArg, SuggestedSubcommand, ValidValue};
    if matches!(
        err.kind(),
        ErrorKind::MissingRequiredArgument
            | ErrorKind::MissingSubcommand
            | ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
            | ErrorKind::ArgumentConflict
    ) {
        return None;
    }
    let similar = err.get(SuggestedSubcommand).or(err.get(SuggestedArg));
    let place = err.get(InvalidArg).map(ToString::to_string);
    let hint = match (place, err.source(), err.get(ValidValue), similar) {
        (Some(place), Some(why), ..) => format!("For {place} {why}. "),
        (Some(place), _, Some(words), _) => format!("For {place} choose one of {words}. "),
        (.., Some(known)) => format!("Did you mean {known}? "),
        _ => String::new(),
    };
    Some(format!(
        "this command has a word that does not belong there. It is not repeated here, because it can be a key. {hint}Never type a key on the command line. If you did, it is now in the history of your shell, so replace it with a new one at its provider. modelshot key save PROVIDER asks for the key and does not show it"
    ))
}

/// Say why the arguments make no command, or print the help they ask for.
fn misunderstood(err: &clap::Error, args: &[OsString]) -> ExitCode {
    let told = match args.get(1) {
        _ if !err.use_stderr() => None,
        _ if key_typed(args) => Some(KEY_TYPED.to_owned()),
        Some(command) if command == "key" => without_the_word(err),
        _ => None,
    };
    let _ = match told {
        Some(told) => writeln!(io::stderr(), "modelshot: {told}"),
        None => err.print(),
    };
    if err.use_stderr() {
        ExitCode::from(2)
    } else {
        ExitCode::SUCCESS
    }
}

fn start() -> ExitCode {
    let args: Vec<_> = std::env::args_os().collect();
    let command = match read(&args) {
        Ok(cli) => cli.command,
        Err(err) => return misunderstood(&err, &args),
    };
    let mut out = Output {
        inner: io::stdout().lock(),
        closed: false,
    };
    match run(command, &mut out) {
        Ok(()) => ExitCode::SUCCESS,
        Err(mut err) => {
            if err
                .downcast_ref::<io::Error>()
                .is_some_and(|e| e.kind() == io::ErrorKind::BrokenPipe)
            {
                let why = "the reader of this output closed it. Stopped before the next request.";
                err = stop::Stopped(why.into()).into();
            }
            let mut told = match err.downcast_ref() {
                Some(modelshot_engine::Error::Spreadsheet) => benchmark::SPREADSHEET.into(),
                _ => stop::told(err.as_ref()),
            };
            if key_typed(&args) && keys::holds_key(&told) {
                told = KEY_TYPED.into();
            }
            let _ = writeln!(io::stderr(), "modelshot: {told}");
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
        Command::Delete(args) => args.run(out),
        Command::Trend(args) => args.run(out),
        Command::Inspect(args) => args.run(out),
        Command::Compare(args) => args.run(out),
        Command::Find(args) => args.run(out),
        Command::Verify(args) => args.run(out),
        Command::Regrade(args) => args.run(out),
        Command::Review(args) => args.run(out),
        Command::Judge(args) => args.run(out),
        Command::Export(args) => args.run(out),
        Command::Share(args) => args.run(out),
        Command::Calibrate(args) => args.run(out),
        Command::Power(args) => args.run(out),
        Command::Sandbox => setup::sandbox(out),
        Command::Marketplace { command } => marketplace::run(command, out),
        Command::Manual(args) => args.run(out),
        Command::HoldPicture(args) => args.run(out),
        Command::Reference => {
            write!(out, "{}", reference::markdown(Cli::command()))?;
            Ok(())
        }
    }
}
