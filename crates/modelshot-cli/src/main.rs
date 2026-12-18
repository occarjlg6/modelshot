use clap::{Parser, Subcommand};
use modelshot_core::{Change, Evaluation, Snapshot, compare, demo};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Parser)]
#[command(
    version,
    about = "Inspect reproducible, simulated AI benchmark results offline"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Save a mock baseline and a deliberately worse run, then compare them
    Demo {
        #[arg(long, default_value_t = 42)]
        seed: u64,
        /// New directory for this pair (default: modelshot-runs/<timestamp>)
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Verify a snapshot and show its prompts, responses and grades
    Inspect { file: PathBuf },
    /// Compare identical benchmarks in chronological argument order
    Compare {
        baseline: PathBuf,
        latest: PathBuf,
        /// Only detail challenges that failed in the second snapshot
        #[arg(long)]
        failures: bool,
    },
}

fn main() -> ExitCode {
    match run(Cli::parse().command, &mut io::stdout().lock()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("modelshot: {err}");
            ExitCode::FAILURE
        }
    }
}

fn load(path: &Path) -> Result<Snapshot> {
    Snapshot::load(path).map_err(|e| format!("cannot read {path:?}: {e}").into())
}

fn run(command: Command, out: &mut impl Write) -> Result<()> {
    match command {
        Command::Demo {
            seed,
            out: directory,
        } => {
            let (a, b) = demo(seed)?;
            let dir = directory.unwrap_or_else(|| {
                Path::new("modelshot-runs").join(a.run().created_unix_ns.to_string())
            });
            if let Some(parent) = dir.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::create_dir(&dir)
                .map_err(|e| format!("need a new output directory {dir:?}: {e}"))?;
            let baseline = dir.join("baseline.modelshot");
            let latest = dir.join("latest.modelshot");
            a.save(&baseline)?;
            b.save(&latest)?;
            writeln!(
                out,
                "SIMULATED demo • mock provider • offline • no API charges"
            )?;
            writeln!(out, "Saved {baseline:?}\nSaved {latest:?}")?;
            let (a, b) = (load(&baseline)?, load(&latest)?);
            writeln!(
                out,
                "Reproduced all 3 challenges independently with seed {seed}."
            )?;
            comparison(out, &a, &b, false)
        }
        Command::Inspect { file } => {
            let snapshot = load(&file)?;
            let run = snapshot.run();
            writeln!(out, "SIMULATED • mock/{:?} • seed {}", run.model, run.seed)?;
            writeln!(
                out,
                "SHA-256 {} (verified)\nParent: {}",
                snapshot.id(),
                run.parent_id.as_deref().unwrap_or("none")
            )?;
            writeln!(
                out,
                "Schema {} • Modelshot {:?} • Unix time (ns) {}",
                run.schema_version, run.app_version, run.created_unix_ns
            )?;
            writeln!(
                out,
                "Generator {} • grader {} (scores checked offline)",
                run.generator, run.grader
            )?;
            for e in &run.evaluations {
                writeln!(
                    out,
                    "\n{}  {}/{}\n{}",
                    e.challenge.id, e.score.awarded, e.score.maximum, e.challenge.prompt
                )?;
                evidence(out, e)?;
            }
            Ok(())
        }
        Command::Compare {
            baseline,
            latest,
            failures,
        } => comparison(out, &load(&baseline)?, &load(&latest)?, failures),
    }
}

fn evidence(out: &mut impl Write, e: &Evaluation) -> io::Result<()> {
    writeln!(out, "  Expected: {:?}", e.challenge.expected)?;
    // Debug quoting preserves whitespace boundaries and escapes control characters.
    writeln!(out, "  Actual:   {:?}", e.raw_response)?;
    writeln!(out, "  {}", e.score.explanation)?;
    if e.score.awarded == 0 {
        let common = e
            .challenge
            .expected
            .chars()
            .zip(e.raw_response.chars())
            .take_while(|(a, b)| a == b)
            .count();
        writeln!(out, "  First difference at character {}.", common + 1)?;
    }
    writeln!(out, "  Reference: {}", e.challenge.rationale)
}

fn comparison(out: &mut impl Write, a: &Snapshot, b: &Snapshot, failures: bool) -> Result<()> {
    let pairs = compare(a, b)?;
    writeln!(
        out,
        "\nSIMULATED comparison • mock/{:?} -> mock/{:?} • seed {}",
        a.run().model,
        b.run().model,
        a.run().seed
    )?;
    writeln!(
        out,
        "{} paired challenges: {} regressed, {} improved, {} unchanged.",
        pairs.len(),
        pairs
            .iter()
            .filter(|p| p.change == Change::Regressed)
            .count(),
        pairs
            .iter()
            .filter(|p| p.change == Change::Improved)
            .count(),
        pairs
            .iter()
            .filter(|p| p.change == Change::Unchanged)
            .count()
    )?;
    if a.run().app_version != b.run().app_version {
        writeln!(
            out,
            "Modelshot versions differ: {:?} -> {:?}",
            a.run().app_version,
            b.run().app_version
        )?;
    }
    if b.run().parent_id.as_deref() != Some(a.id()) {
        writeln!(
            out,
            "The first snapshot is not the recorded parent of the second."
        )?;
    }
    for p in pairs {
        let (old, new) = (p.before, p.after);
        if failures && new.score.awarded == new.score.maximum {
            continue;
        }
        writeln!(
            out,
            "\n{:?}  {}  {}/{} -> {}/{}",
            p.change,
            new.challenge.id,
            old.score.awarded,
            old.score.maximum,
            new.score.awarded,
            new.score.maximum
        )?;
        writeln!(out, "  Previous: {:?}", old.raw_response)?;
        if old.score.awarded < old.score.maximum {
            writeln!(out, "  Previous grade: {}", old.score.explanation)?;
        }
        evidence(out, new)?;
    }
    writeln!(
        out,
        "\nScripted observations only. No statistical inference or real model performance claim."
    )?;
    Ok(())
}
