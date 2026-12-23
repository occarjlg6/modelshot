//! Your own benchmarks: written, checked and kept with the ones of the app.
pub mod show;
mod write;

use crate::common::{Result, folder, plain, preflight_output, with_ending};
use clap::Subcommand;
use modelshot_core::bench::Pack;
use modelshot_engine::{
    display::{counted, path as shown, typed, typed_path},
    keys,
    library::{self, Saved},
    names,
    storage::{Home, save_pack, utc},
};
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Subcommand)]
pub enum Benchmark {
    /// List the benchmarks of your library, the built-in sizes and the public example
    List(show::List),
    /// Describe a benchmark and read its questions, without running or adding it
    Show(show::Show),
    /// Check a benchmark, a sheet or a file of rows, and list everything that is missing
    Check(write::Check),
    /// Start a benchmark, empty or from the rows of a spreadsheet
    ///
    /// With --out it writes a sheet, a .json file that any text editor opens. Fill it in, then run
    /// benchmark check and benchmark save on that file. Without --out it saves the questions to
    /// your library at once, which needs --from or --example.
    ///
    /// Rows have two columns, the question and its correct answer, and maybe a third that says
    /// why. With --rule written, the second column is a criterion for the answer.
    ///
    /// A benchmark holds up to 50 questions. A question can have 96 KiB, an answer 8 KiB, an
    /// explanation 4 KiB, and the whole benchmark 4 MiB.
    New(write::New),
    /// Make a new version of a benchmark, whole or in part. The earlier one stays
    ///
    /// With --out it writes a sheet, a .json file to change with any text editor. Without --out it
    /// saves the new version to your library at once.
    Edit(write::Edit),
    /// Try a reply on a question and see whether it would count as right, and why not
    Try(write::Try),
    /// Check a sheet and save it to your library as a finished benchmark
    Save(write::Save),
    /// Add a finished benchmark that somebody sent you to your library
    Add {
        /// The .modelshot-pack file, or example
        #[arg(value_name = "FILE")]
        file: PathBuf,
        /// Add it although another benchmark has the same name and version
        #[arg(long)]
        keep_both: bool,
    },
    /// Write a copy of a benchmark to share. It holds every question and answer
    Export {
        /// NAME or NAME@VERSION of your library, example or a file
        #[arg(value_name = "BENCHMARK")]
        benchmark: PathBuf,
        /// The new file. The ending .modelshot-pack is added when it is missing. In a folder, the
        /// file gets the name and the version of the benchmark
        #[arg(long, value_name = "FILE")]
        out: PathBuf,
    },
}

/// What to do with the file of a spreadsheet program. The words of the engine
/// are for a window with a button.
pub const SPREADSHEET: &str = "the file of a spreadsheet program cannot be read as it is. Save the spreadsheet as CSV and run modelshot benchmark new --from FILE.csv, or copy its two columns and paste them with --from - and --name NAME";

impl Benchmark {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        let home = Home::discover()?;
        match self {
            Self::List(args) => args.run(out, &home),
            Self::Show(args) => args.run(out, &home),
            Self::Check(args) => args.run(out, &home),
            Self::New(args) => args.run(out, &home),
            Self::Edit(args) => args.run(out, &home),
            Self::Try(args) => args.run(out, &home),
            Self::Save(args) => args.run(out, &home),
            Self::Add { file, keep_both } => add(out, &home, &file, keep_both),
            Self::Export {
                benchmark,
                out: path,
            } => export(out, &home, &benchmark, path),
        }
    }
}

/// A benchmark in one line, the way every command of the group names it.
fn line(pack: &Pack) -> String {
    size(&pack.name, &pack.version, pack.families.len(), pack.fixed())
}

fn size(name: &str, version: &str, questions: usize, fixed: bool) -> String {
    format!(
        "{name} {} · {} · {}",
        names::version(version),
        counted(questions, "question"),
        if fixed { "fixed" } else { "rotating" }
    )
}

/// Put a finished benchmark in the library and say how to use it.
fn keep(out: &mut impl Write, home: &Home, pack: &Pack) -> Result<()> {
    keys::none_saved_in(pack)?;
    let path = home.add_pack(pack)?;
    writeln!(out, "Saved to your library · {}", line(pack))?;
    writeln!(out, "{}", shown(&path))?;
    used(out, &home.benchmarks()?, pack)
}

/// Refuse the name and the version of another benchmark of the library.
/// `own` is the name, the version and the fingerprint of the new one.
pub fn unique(saved: &[Saved], own: [&str; 3], instead: &str) -> Result<()> {
    let [name, version, fingerprint] = own;
    match library::rival(saved, name, version, fingerprint) {
        None => Ok(()),
        Some(other) => Err(format!(
            "your library has another benchmark called {} {}. {instead}, or add it as it is with --keep-both",
            other.name,
            names::version(&other.version)
        )
        .into()),
    }
}

/// Say when a name that led to another benchmark leads to this new one or to
/// none, and how to call each of them from now on.
pub fn replaced(out: &mut impl Write, before: &[Saved], now: &[Saved], pack: &Pack) -> Result<()> {
    let versioned = format!("{}@{}", pack.name, pack.version);
    for name in [&pack.name, &versioned] {
        let (old, new) = (library::named(before, name), library::named(now, name));
        if new.len() > 1 && new[0].version == pack.version {
            writeln!(
                out,
                "{} different benchmarks of your library are called {} {} now. Only the file says which one you mean:",
                new.len(),
                pack.name,
                names::version(&pack.version)
            )?;
            for one in new {
                writeln!(out, "  {}", typed(&one.path))?;
            }
            return Ok(());
        }
        if let ([old], [new]) = (&old[..], &new[..])
            && old.fingerprint != new.fingerprint
        {
            let [earlier, this] = [old, new].map(|s| library::typed(now, s));
            // These names mean something else in some commands or in all.
            if name == library::PUBLIC || library::SIZES.contains(&name.as_str()) {
                writeln!(
                    out,
                    "Type {this} for this benchmark and {earlier} for the earlier one"
                )?;
            } else {
                writeln!(
                    out,
                    "{name} means this benchmark from now on. The earlier one is {earlier}"
                )?;
            }
            return Ok(());
        }
    }
    Ok(())
}

/// What to type for a benchmark that is in the library.
fn called(saved: &[Saved], pack: &Pack) -> Option<String> {
    library::same(saved, pack).map(|kept| library::typed(saved, kept))
}

/// The command that asks a model these questions.
fn used(out: &mut impl Write, saved: &[Saved], pack: &Pack) -> Result<()> {
    if let Some(name) = called(saved, pack) {
        writeln!(out, "Read it with modelshot benchmark show {name}")?;
        writeln!(out, "Ask a model with modelshot snapshot --pack {name}")?;
    }
    Ok(())
}

fn add(out: &mut impl Write, home: &Home, file: &Path, keep_both: bool) -> Result<()> {
    let pack = home.benchmark(file)?;
    let _held = home.lock()?;
    let saved = home.benchmarks()?;
    if library::same(&saved, &pack).is_some() {
        writeln!(out, "Already in your library · {}", line(&pack))?;
        return used(out, &saved, &pack);
    }
    if !keep_both {
        let instead = format!(
            "Make a new version of this one with modelshot benchmark edit {} --out SHEET",
            typed_path(file)
        );
        let own = [&pack.name, &pack.version, &pack.fingerprint()?];
        unique(&saved, own.map(String::as_str), &instead)?;
    }
    keep(out, home, &pack)?;
    replaced(out, &saved, &home.benchmarks()?, &pack)
}

fn export(out: &mut impl Write, home: &Home, benchmark: &Path, mut path: PathBuf) -> Result<()> {
    if folder(&path) {
        let pack = home.benchmark(benchmark)?;
        path.push(format!("{}-{}.{}", pack.name, pack.version, library::PACK));
    } else {
        path = with_ending(&path, &[library::PACK])?;
    }
    preflight_output(Some(&path))?;
    let pack = home.benchmark(benchmark)?;
    keys::none_saved_in(&pack)?;
    save_pack(&path, &pack)?;
    writeln!(out, "Saved {} · {}", shown(&path), line(&pack))?;
    writeln!(
        out,
        "The file includes every question, answer, explanation and criterion. Check for private text and reuse restrictions before you share it."
    )?;
    Ok(())
}

/// The date of a file, without its time.
fn day(ms: u64) -> String {
    utc(ms).chars().take(10).collect()
}

/// The start of a text that somebody wrote, for one line of a list.
fn short(text: &str, most: usize) -> String {
    let line = plain(names::first_line(text));
    match line.char_indices().nth(most) {
        Some((end, _)) => format!("{}…", line[..end].trim_end()),
        None => line,
    }
}

/// Which question somebody means, by its ID or its number. An ID that looks
/// like a number goes first, as in a snapshot.
fn place(ids: &[&str], typed: &str) -> Result<usize> {
    let number = || typed.parse::<usize>().ok()?.checked_sub(1);
    let found = ids.iter().position(|id| *id == typed).or_else(number);
    found.filter(|at| *at < ids.len()).ok_or_else(|| {
        format!(
            "there is no question {typed:?}. Use a number from 1 to {}, or an ID",
            ids.len()
        )
        .into()
    })
}
