//! Writing a benchmark: a sheet that a person changes with a text editor of
//! their own, the rows of a spreadsheet, and the way into the library. What
//! is missing or refused is decided by the draft that the application uses.
use super::{keep, line, place, short, show, size, used};
use crate::common::{Result, plain, preflight_output};
use clap::Args;
use modelshot_core::{
    bench::{Pack, json_object},
    study::read_bounded,
};
use modelshot_engine::{
    Error,
    display::{counted, path as shown},
    draft::{Draft, Gap, Grading, Problem, QUESTIONS, label},
    ensure_private,
    library::{self, taken},
    rows::Rows,
    sheet::{self, Opened, Rule},
    storage::Home,
};
use std::io::{self, IsTerminal, Read, Write};
use std::path::{Path, PathBuf};

/// More than a model may answer.
const ANSWER: u64 = 1024 * 1024;

fn rule(typed: &str) -> std::result::Result<Rule, String> {
    let found = Rule::ALL.into_iter().find(|r| r.key() == typed);
    found.ok_or_else(|| "choose short, exact, json or written".into())
}

#[derive(Args)]
pub struct New {
    /// What the benchmark is called. Without it, the name of the file of --from
    #[arg(long, value_name = "TEXT")]
    name: Option<String>,
    /// Take the questions from a CSV or TSV file, or from standard input with -
    #[arg(long, value_name = "ROWS")]
    from: Option<PathBuf>,
    /// Start from three finished questions
    #[arg(long, conflicts_with_all = ["from", "rule"])]
    example: bool,
    /// How replies are checked: short, exact, json or written
    ///
    /// short looks for the answer at the end of the reply. exact wants the whole reply letter by
    /// letter. json wants an object with the same fields and values. written is for a person, who
    /// scores each reply afterwards. In a sheet every question has a rule of its own.
    #[arg(long, value_parser = rule, default_value = "short")]
    rule: Rule,
    /// Give each question several versions, so that a snapshot also asks one that changes
    #[arg(long)]
    rotating: bool,
    /// Do not add the line that asks the model to end with "The answer is: X"
    #[arg(long)]
    no_finish: bool,
    /// Write a sheet to this new file instead of saving to your library
    #[arg(long, value_name = "SHEET")]
    out: Option<PathBuf>,
    /// Show what would be made and what is missing, and write nothing
    #[arg(long)]
    dry_run: bool,
    /// Take the next free version when your library already has this one
    #[arg(long)]
    next_version: bool,
}

impl New {
    /// The rows of a file as they are taken without any option.
    fn of(rows: &Path) -> Self {
        Self {
            name: None,
            from: Some(rows.into()),
            example: false,
            rule: Rule::Short,
            rotating: false,
            no_finish: false,
            out: None,
            dry_run: true,
            next_version: false,
        }
    }

    pub fn run(self, out: &mut impl Write, home: &Home) -> Result<()> {
        let path = self.out.as_deref().map(new_sheet).transpose()?;
        if path.is_none() && self.from.is_none() && !self.example && !self.dry_run {
            return Err("there is nothing to save yet. Add --out quiz.json to write your questions in that file, --from FILE to take them from a spreadsheet, or --example to start from three finished ones".into());
        }
        let pasted = self
            .from
            .as_ref()
            .is_some_and(|from| from.as_os_str() == "-");
        if path.is_none() && pasted && self.name.is_none() && !self.dry_run {
            return Err(
                "standard input has no file name to take. Name the benchmark with --name".into(),
            );
        }
        let draft = self.draft(out)?;
        if self.dry_run {
            let draft = beside(home, draft, self.next_version)?;
            let gaps = preview(out, home, &draft)?;
            writeln!(out, "Nothing was written, because of --dry-run.")?;
            return if path.is_some() { Ok(()) } else { left(&gaps) };
        }
        match path {
            Some(path) => write(out, home, &draft, None, &path),
            None => store(out, home, draft, self.next_version),
        }
    }

    fn draft(&self, out: &mut impl Write) -> Result<Draft> {
        if self.no_finish && self.rule != Rule::Short {
            return Err("--no-finish is only for the rule short".into());
        }
        let mut draft = if self.example {
            Draft::example()
        } else {
            Draft::new(self.rule.grading())
        };
        if let Some(from) = &self.from {
            fill(out, &mut draft, from, !self.no_finish)?;
            if from.as_os_str() != "-" {
                let name = from.file_stem().unwrap_or_default();
                draft.content.name = name.to_string_lossy().into_owned();
            }
        }
        if let Some(name) = &self.name {
            draft.content.name.clone_from(name);
        }
        if self.no_finish {
            for question in &mut draft.content.questions {
                question.finish = false;
            }
        }
        if self.rotating {
            draft.vary(true);
        }
        Ok(draft)
    }
}

/// Where a sheet goes, checked before anything is made.
fn new_sheet(path: &Path) -> Result<PathBuf> {
    let path = if path.extension().is_none() {
        path.with_extension("json")
    } else {
        path.to_owned()
    };
    if library::KINDS.contains(&library::kind(&path).as_str()) {
        return Err(Error::SheetName(path).into());
    }
    preflight_output(Some(&path))?;
    Ok(path)
}

/// Add the rows of a spreadsheet, and say which ones are left out and why.
fn fill(out: &mut impl Write, draft: &mut Draft, from: &Path, finish: bool) -> Result<()> {
    let rows = rows(from)?;
    let texts: Vec<_> = rows
        .found
        .iter()
        .map(|r| (&r.question, &r.answer, &r.why))
        .collect();
    ensure_private(&(texts, &rows.first))?;
    let written = draft.content.questions.iter().filter(|q| !q.untouched());
    let room = QUESTIONS.saturating_sub(written.count());
    let found = rows.found.len();
    writeln!(out, "{} found", counted(found, "question"))?;
    if rows.wide > 0 {
        writeln!(
            out,
            "{} with more than three columns left out. Keep only the question, the answer and the reason.",
            counted(rows.wide, "line")
        )?;
    }
    if rows.incomplete > 0 && found > 0 {
        writeln!(
            out,
            "{} without a question or an answer {}: “{}”",
            counted(rows.incomplete, "line"),
            if rows.incomplete == 1 {
                "is left out"
            } else {
                "are left out. The first one"
            },
            short(&rows.first, 60)
        )?;
    }
    if found == 0 {
        return Err("there is no question in these rows. Every line needs a question and its answer, in two columns, and maybe the reason in a third".into());
    }
    if room == 0 {
        return Err("a benchmark holds up to 50 questions, and this one has them already".into());
    }
    if found > room {
        writeln!(
            out,
            "A benchmark holds up to 50 questions. {}",
            if room == 1 {
                "Only the first one is added.".into()
            } else {
                format!("The first {room} are added.")
            }
        )?;
    }
    draft.filled(rows.found, finish);
    Ok(())
}

fn rows(from: &Path) -> Result<Rows> {
    if from.as_os_str() == "-" {
        let input = io::stdin();
        if input.is_terminal() {
            writeln!(
                io::stderr(),
                "Paste the two columns here, press Enter, and end with Ctrl+D (Ctrl+Z and Enter on Windows)."
            )?;
        }
        return Ok(library::pasted(input.lock())?);
    }
    if matches!(library::kind(from).as_str(), "json" | "modelshot-pack") {
        return Err(format!(
            "{} does not hold rows of a spreadsheet. Run modelshot benchmark check on it to see what it is",
            shown(from)
        )
        .into());
    }
    match library::questions(from) {
        Ok((_, rows)) => Ok(rows),
        Err(e @ (Error::Spreadsheet | Error::ManyRows)) => Err(e.into()),
        Err(e) => Err(format!("cannot read {}. {e}", shown(from)).into()),
    }
}

/// Keep clear of what the library has. Only a draft that may take another
/// version does.
fn beside(home: &Home, mut draft: Draft, next_version: bool) -> Result<Draft> {
    draft.existing |= next_version;
    Ok(draft.beside(taken(&home.benchmarks()?)))
}

fn drafted(draft: &Draft) -> String {
    let content = &draft.content;
    let name = match label(&content.name) {
        name if name.is_empty() => "(no name yet)".into(),
        name => name,
    };
    size(
        &name,
        &label(&content.version),
        content.questions.iter().filter(|q| q.selected).count(),
        !content.rotating,
    )
}

/// Say what a draft would become, with its first questions.
fn preview(out: &mut impl Write, home: &Home, draft: &Draft) -> Result<Vec<Gap>> {
    const FIRST: usize = 5;
    writeln!(out, "{}", drafted(draft))?;
    let questions = &draft.content.questions;
    let written = questions.iter().take(FIRST).filter(|q| !q.untouched());
    for (i, q) in written.enumerate() {
        let one = draft.used(q).first();
        let ask = one.map_or("", |v| &v.prompt);
        let answer = match q.grading {
            Grading::Written => q.criteria.first().map_or("", |c| c),
            _ => one.map_or("", |v| &v.reference),
        };
        writeln!(
            out,
            "{:>4} · {} · {}",
            i + 1,
            short(ask, 70),
            short(answer, 40)
        )?;
    }
    if questions.len() > FIRST {
        writeln!(out, "And {} more.", questions.len() - FIRST)?;
    }
    notes(out, draft, false)?;
    let gaps = draft.gaps();
    missing(out, home, draft, &gaps)?;
    Ok(gaps)
}

fn notes(out: &mut impl Write, draft: &Draft, finished: bool) -> Result<()> {
    for remark in sheet::remarks(draft, finished) {
        writeln!(out, "Note · {}", plain(&remark))?;
    }
    Ok(())
}

/// One line for everything that keeps a draft from being saved.
fn missing(out: &mut impl Write, home: &Home, draft: &Draft, gaps: &[Gap]) -> Result<()> {
    for gap in gaps {
        write!(out, "{}", plain(&sheet::told(gap)))?;
        if gap.problem == Problem::TakenVersion {
            write!(
                out,
                " The next free one is {}, and modelshot benchmark save --next-version takes it.",
                next_free(home, draft)?
            )?;
        }
        writeln!(out)?;
    }
    Ok(())
}

/// The version that a copy with this name would get.
fn next_free(home: &Home, draft: &Draft) -> Result<String> {
    let mut copy = Draft::new(Grading::Final);
    copy.content.name.clone_from(&draft.content.name);
    copy.content.version.clone_from(&draft.content.version);
    Ok(beside(home, copy, true)?.content.version)
}

/// Fails while something is missing, after every gap was printed.
fn left(gaps: &[Gap]) -> Result<()> {
    match gaps.len() {
        0 => Ok(()),
        n => Err(format!("{} left before it can be saved", counted(n, "thing")).into()),
    }
}

/// Write a sheet and say what comes next.
fn write(
    out: &mut impl Write,
    home: &Home,
    draft: &Draft,
    seed: Option<u64>,
    path: &Path,
) -> Result<()> {
    // Read before anything is written, because a library can be unreadable.
    let next = next_free(home, draft)?;
    sheet::write(draft, seed, path)?;
    let file = shown(path);
    writeln!(out, "Wrote {file} · {}", drafted(draft))?;
    let gaps = draft.gaps().len();
    if gaps > 0 {
        writeln!(
            out,
            "{} left before it can be saved.",
            counted(gaps, "thing")
        )?;
    }
    writeln!(
        out,
        "Change it with any text editor. See what is missing with modelshot benchmark check {file}, and save it with modelshot benchmark save {file}"
    )?;
    if next != label(&draft.content.version) {
        writeln!(
            out,
            "Your library already has this name and version. The next free version is {next}."
        )?;
    }
    Ok(())
}

/// Whether the library has exactly this benchmark, which is no reason to
/// refuse it for its name.
fn known(out: &mut impl Write, home: &Home, draft: &Draft) -> Result<bool> {
    let Ok(pack) = draft.pack() else {
        return Ok(false);
    };
    let saved = home.benchmarks()?;
    let known = library::same(&saved, &pack).is_some();
    if known {
        writeln!(out, "Already in your library · {}", line(&pack))?;
        used(out, &saved, &pack)?;
    }
    Ok(known)
}

/// Finish a draft and keep it in the library, or say what is missing.
fn store(out: &mut impl Write, home: &Home, draft: Draft, next_version: bool) -> Result<()> {
    if known(out, home, &draft)? {
        return Ok(());
    }
    let draft = beside(home, draft, next_version)?;
    match draft.pack() {
        Ok(pack) => {
            notes(out, &draft, false)?;
            keep(out, home, &pack)
        }
        Err(gaps) => {
            missing(out, home, &draft, &gaps)?;
            left(&gaps)
        }
    }
}

#[derive(Args)]
pub struct Edit {
    /// NAME or NAME@VERSION of your library, example or a file
    #[arg(value_name = "BENCHMARK")]
    benchmark: PathBuf,
    /// Write a sheet to this new file instead of saving to your library
    #[arg(long, value_name = "SHEET")]
    out: Option<PathBuf>,
    /// Keep only these questions, by number or ID, such as 1-10,15
    #[arg(long, value_name = "QUESTIONS")]
    only: Option<String>,
    /// Add the rows of a CSV or TSV file, or of standard input with -, as further questions. They are
    /// checked like the last one
    #[arg(long, value_name = "ROWS")]
    from: Option<PathBuf>,
    /// Do not add the line that asks the model to end with "The answer is: X" to those rows
    #[arg(long, requires = "from")]
    no_finish: bool,
    /// Give the new version another name
    #[arg(long, value_name = "TEXT")]
    name: Option<String>,
    /// Give each question several versions, so that a snapshot also asks one that changes
    #[arg(long)]
    rotating: bool,
    /// Keep only the first version of each question, so that every snapshot asks the same
    #[arg(long, conflicts_with = "rotating")]
    fixed: bool,
}

impl Edit {
    pub fn run(self, out: &mut impl Write, home: &Home) -> Result<()> {
        let path = self.out.as_deref().map(new_sheet).transpose()?;
        if path.is_none()
            && self.only.is_none()
            && self.from.is_none()
            && self.name.is_none()
            && !self.rotating
            && !self.fixed
        {
            return Err("this would change nothing. Add --out quiz.json to change the benchmark in a text editor, or --only 1-10 to keep some of its questions".into());
        }
        let pack = home.benchmark(&self.benchmark).map_err(|e| {
            if show::size_of(&self.benchmark).is_some() {
                "the questions of a built-in size are generated, so there is nothing to change. Start your own with modelshot benchmark new".into()
            } else {
                Box::<dyn std::error::Error>::from(e)
            }
        })?;
        let seed = pack.manifest.as_ref().and_then(|m| m.seed);
        let mut draft = self.change(out, pack)?;
        draft = beside(home, draft, true)?;
        match path {
            Some(path) => write(out, home, &draft, seed, &path),
            None => store(out, home, draft, true),
        }
    }

    fn change(&self, out: &mut impl Write, pack: Pack) -> Result<Draft> {
        let mut draft = Draft::edit(pack);
        if let Some(name) = &self.name {
            draft.content.name.clone_from(name);
        }
        let questions = &mut draft.content.questions;
        if let Some(only) = &self.only {
            let ids: Vec<&str> = questions.iter().map(|q| q.id.as_str()).collect();
            let chosen = places(&ids, only)?;
            let count = questions.len();
            for (i, question) in questions.iter_mut().enumerate() {
                question.selected = chosen.contains(&i);
            }
            questions.retain(|q| q.selected);
            if questions.len() < count {
                writeln!(
                    out,
                    "The new version leaves out {}. The earlier version keeps every one.",
                    counted(count - questions.len(), "question")
                )?;
            }
        }
        if self.fixed && draft.content.rotating {
            let all = draft.content.questions.iter();
            let others = all.map(|q| q.versions.len().saturating_sub(1)).sum();
            draft.vary(false);
            writeln!(
                out,
                "Each question keeps its first version. {} left out.",
                counted(others, "other version")
            )?;
        }
        if let Some(from) = &self.from {
            fill(out, &mut draft, from, !self.no_finish)?;
        }
        if self.rotating || draft.content.rotating {
            draft.vary(true);
        }
        Ok(draft)
    }
}

/// The questions in a list such as `1-10,15` or `question-3`.
fn places(ids: &[&str], typed: &str) -> Result<Vec<usize>> {
    let mut found = Vec::new();
    for part in typed.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        let ends = part.split_once('-').and_then(|(first, last)| {
            let number = |text: &str| text.trim().parse::<usize>().ok();
            Some((number(first)?, number(last)?))
        });
        match ends {
            // An ID can look like two numbers.
            Some((first, last)) if !ids.contains(&part) => {
                if first == 0 || first > last || last > ids.len() {
                    return Err(format!(
                        "{part:?} is no part of this benchmark, which has {}",
                        counted(ids.len(), "question")
                    )
                    .into());
                }
                found.extend(first - 1..last);
            }
            _ => found.push(place(ids, part)?),
        }
    }
    if found.is_empty() {
        return Err("name the questions to keep, such as 1-10,15".into());
    }
    Ok(found)
}

#[derive(Args)]
pub struct Check {
    /// A sheet, a .modelshot-pack file, a CSV or TSV file, or a NAME of your library
    #[arg(value_name = "FILE")]
    file: PathBuf,
}

impl Check {
    pub fn run(self, out: &mut impl Write, home: &Home) -> Result<()> {
        let Some(path) = home.benchmark_file(&self.file)? else {
            return usable(out, library::example()?);
        };
        let file = shown(&self.file);
        match sheet::open(&path) {
            Ok(Opened::Benchmark(pack)) => usable(out, pack),
            Ok(Opened::Sheet(draft)) => {
                if known(out, home, &draft)? {
                    return Ok(());
                }
                let draft = beside(home, *draft, false)?;
                let gaps = draft.gaps();
                notes(out, &draft, false)?;
                missing(out, home, &draft, &gaps)?;
                left(&gaps)?;
                // The file has the last word, for example about its size.
                if let Err(gaps) = draft.pack() {
                    missing(out, home, &draft, &gaps)?;
                    return left(&gaps);
                }
                writeln!(out, "Nothing is missing · {}", drafted(&draft))?;
                writeln!(out, "Save it with modelshot benchmark save {file}")?;
                Ok(())
            }
            Ok(Opened::Rows(_)) => {
                let draft = beside(home, New::of(&path).draft(out)?, false)?;
                left(&preview(out, home, &draft)?)?;
                writeln!(
                    out,
                    "Make a benchmark of it with modelshot benchmark new --from {file}"
                )?;
                Ok(())
            }
            Err(error) => {
                for flaw in sheet::flaws(&path) {
                    writeln!(out, "{}", plain(&flaw))?;
                }
                Err(error.into())
            }
        }
    }
}

fn usable(out: &mut impl Write, pack: Pack) -> Result<()> {
    writeln!(out, "This benchmark can be used · {}", line(&pack))?;
    if let Some(manifest) = &pack.manifest {
        writeln!(out, "SHA-256 {} (verified)", manifest.sha256)?;
    } else {
        writeln!(
            out,
            "Note · This file has no checksum of its own. Check the author and the terms of reuse."
        )?;
    }
    let draft = sheet::finished(pack);
    // Older files may hold what is refused today.
    for gap in draft.gaps() {
        writeln!(out, "Note · {}", plain(&sheet::told(&gap)))?;
    }
    notes(out, &draft, true)
}

#[derive(Args)]
pub struct Save {
    /// The sheet that benchmark new or benchmark edit wrote
    #[arg(value_name = "SHEET")]
    sheet: PathBuf,
    /// Take the next free version when your library already has this one
    #[arg(long)]
    next_version: bool,
}

impl Save {
    pub fn run(self, out: &mut impl Write, home: &Home) -> Result<()> {
        match sheet::open(&self.sheet)? {
            Opened::Sheet(draft) => store(out, home, *draft, self.next_version),
            Opened::Rows(_) => Err(Error::Rows(self.sheet).into()),
            Opened::Benchmark(_) => {
                let file = shown(&self.sheet);
                Err(format!("{file} is a finished benchmark. Add it to your library with modelshot benchmark add {file}").into())
            }
        }
    }
}

#[derive(Args)]
pub struct Try {
    /// A sheet, a .modelshot-pack file, a NAME of your library, or example
    #[arg(value_name = "BENCHMARK")]
    benchmark: PathBuf,
    /// The question, by its number or its ID
    #[arg(long, value_name = "NUMBER")]
    question: String,
    /// The reply to try
    #[arg(
        long,
        value_name = "TEXT",
        allow_hyphen_values = true,
        required_unless_present = "answer_file",
        conflicts_with = "answer_file"
    )]
    answer: Option<String>,
    /// Read the reply from a file, or from standard input with -. One line break at its end is dropped
    #[arg(long, value_name = "FILE")]
    answer_file: Option<PathBuf>,
    /// Which version of a question that has several, counted from 1
    #[arg(long, value_name = "NUMBER", default_value_t = 1)]
    version_of_question: usize,
}

impl Try {
    pub fn run(self, out: &mut impl Write, home: &Home) -> Result<()> {
        let (draft, finished) = match home.benchmark_file(&self.benchmark)? {
            None => (sheet::finished(library::example()?), true),
            Some(path) => match sheet::open(&path)? {
                Opened::Benchmark(pack) => (sheet::finished(pack), true),
                Opened::Sheet(draft) => (*draft, false),
                Opened::Rows(_) => return Err(Error::Rows(path).into()),
            },
        };
        let questions = &draft.content.questions;
        let ids: Vec<&str> = questions.iter().map(|q| q.id.as_str()).collect();
        let at = place(&ids, &self.question)?;
        let versions = draft.used(&questions[at]);
        let version = versions[show::version(self.version_of_question, versions.len())?].clone();
        let mut question = questions[at].clone();
        writeln!(
            out,
            "Question {} · {} · {}",
            at + 1,
            short(&version.prompt, 80),
            Rule::from(question.grading).name()
        )?;
        if question.grading == Grading::Written {
            return Err("a person judges the replies to this question, so there is nothing to try. Its criteria are in modelshot benchmark show".into());
        }
        let reference = version.reference.clone();
        if finished && question.example(&version).reference != reference {
            return Err(format!("no reply can match the answer of this question as it is written, {reference:?}. A new version made with modelshot benchmark edit repairs it").into());
        }
        question.versions = vec![version];
        question.trial = self.reply()?;
        if question.trial.trim().is_empty() {
            return Err("the reply is empty".into());
        }
        match question.try_out() {
            None => Err("the answer of this question is not finished. See what is missing with modelshot benchmark check".into()),
            Some(Ok(())) => {
                writeln!(out, "Right. It gets full credit.")?;
                Ok(())
            }
            Some(Err(lost)) => {
                // One point for the shape of an object and one for each field.
                let most = match question.grading {
                    Grading::Fields => 1 + json_object(&reference).map_or(0, |o| o.len()),
                    _ => 1,
                };
                let why: Vec<String> = lost.iter().map(ToString::to_string).collect();
                let why = plain(&why.join(" "));
                match most.saturating_sub(lost.len()) {
                    0 => writeln!(out, "No credit. {why}")?,
                    some => writeln!(out, "Part of the credit, {some} of {most} points. {why}")?,
                }
                Err("this reply does not get full credit".into())
            }
        }
    }

    fn reply(&self) -> Result<String> {
        let Some(path) = &self.answer_file else {
            return Ok(self.answer.clone().unwrap_or_default());
        };
        let bytes = if path.as_os_str() == "-" {
            let mut bytes = Vec::new();
            let input = io::stdin().lock();
            input.take(ANSWER + 1).read_to_end(&mut bytes)?;
            if bytes.len() as u64 > ANSWER {
                return Err("the reply is larger than 1 MiB".into());
            }
            bytes
        } else {
            read_bounded(path, ANSWER).map_err(|e| format!("cannot read {}. {e}", shown(path)))?
        };
        let mut text = String::from_utf8(bytes).map_err(|_| "the reply is not UTF-8 text")?;
        if text.ends_with('\n') {
            text.pop();
            if text.ends_with('\r') {
                text.pop();
            }
        }
        Ok(text)
    }
}
