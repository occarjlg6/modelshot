//! Writing a benchmark: a sheet that a person changes with a text editor of
//! their own, the rows of a spreadsheet, and the way into the library. What
//! is missing or refused is decided by the draft that the application uses.
use super::{called, keep, line, place, short, show, size, used};
use crate::common::{Result, folder, not_text, plain, preflight_kind};
use crate::options::no_key;
use clap::Args;
use modelshot_core::{
    bench::{Pack, Rubric},
    study::{self, read_bounded},
};
use modelshot_engine::{
    Error,
    display::{counted, path as shown, typed_option, typed_path},
    draft::{
        Content, Draft, Gap, Grading, Part, Place, Problem, QUESTIONS, Question, bbeh_matches,
        label,
    },
    ensure_private, keys,
    library::{self, taken},
    load_pack,
    rows::Rows,
    sheet::{self, Opened, Rule},
    storage::Home,
};
use std::io::{self, IsTerminal, Read, Write};
use std::path::{Path, PathBuf};

/// More than a model may answer.
const ANSWER: u64 = 1024 * 1024;

const RENEWED: &str = "The new version grades its short answers by the present rule. The earlier version keeps BBEH v1.";

const NOTHING: &str = "this would change nothing. Add --out quiz.json to change the benchmark in a text editor, or --only 1-10 to keep some of its questions";

/// What makes the draft, because each has its own way to another version.
#[derive(Clone, Copy, PartialEq, Eq)]
enum By<'a> {
    Sheet(&'a Path),
    Command,
}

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
    /// short reads the final answer of the reply. exact wants the whole reply letter by letter. json
    /// wants an object with the same fields and values. written is for a person, who scores each
    /// reply afterwards. In a sheet every question has a rule of its own.
    #[arg(long, value_parser = rule, default_value = "short")]
    rule: Rule,
    /// Give each question several versions, so that a snapshot also asks one that changes. It needs
    /// --out, because you write the other versions in the sheet
    #[arg(long)]
    rotating: bool,
    /// Do not add the line that asks the model to end with "The answer is: X"
    #[arg(long)]
    no_finish: bool,
    /// Write a sheet to this new .json file instead of saving to your library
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
        no_key("--name", self.name.as_deref().unwrap_or_default())?;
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
        if path.is_none() {
            varied(&draft)?;
            if known(out, home, &draft, self.next_version)? {
                if self.dry_run {
                    writeln!(out, "Nothing was written, because of --dry-run.")?;
                }
                return Ok(());
            }
        }
        if self.dry_run {
            let draft = beside(home, draft, self.next_version)?;
            let gaps = preview(out, home, &draft)?;
            writeln!(out, "Nothing was written, because of --dry-run.")?;
            return if path.is_some() { Ok(()) } else { left(&gaps) };
        }
        match path {
            Some(path) if self.next_version => {
                write(out, home, &beside(home, draft, true)?, None, &path)
            }
            Some(path) => write(out, home, &draft, None, &path),
            None => {
                if self.from.is_some() {
                    asked(out, &draft, 0)?;
                }
                store(out, home, draft, self.next_version, By::Command).map(drop)
            }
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
    let path = if path.extension().is_none() && !folder(path) {
        path.with_extension("json")
    } else {
        path.to_owned()
    };
    preflight_kind(Some(&path), "json")?;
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
    let texts = (texts, &rows.first, &rows.numbers, &rows.other);
    ensure_private(&texts)?;
    keys::none_saved_in(&texts)?;
    let written = draft.content.questions.iter().filter(|q| !q.untouched());
    let room = QUESTIONS.saturating_sub(written.count());
    let found = rows.found.len();
    writeln!(out, "{} found", counted(found, "question"))?;
    if let Some(heading) = &rows.numbers {
        let named = match &*short(heading, 40) {
            "" => String::new(),
            name => format!(", “{name}”,"),
        };
        writeln!(
            out,
            "The first column{named} is left out. If the questions need it, write it into them."
        )?;
    }
    if let Some(heading) = &rows.other {
        writeln!(
            out,
            "The column “{}” is read as the reason and not sent to the model. If the questions need it, write it into them.",
            short(heading, 40)
        )?;
    }
    if rows.wide > 0 {
        writeln!(
            out,
            "{} with too many columns left out. Keep only the question, the answer and the reason.",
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
    if found == 0 && rows.wide > 0 {
        return Err(
            "no question is left. Keep only three columns: the question, the answer and the reason"
                .into(),
        );
    }
    if found == 0 {
        return Err("there is no question in these rows. Every line needs a question and its answer, in the first two columns, and maybe the reason in a third".into());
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
        let rows = library::pasted(input.lock());
        return rows.map_err(|e| format!("cannot read standard input. {e}").into());
    }
    if matches!(library::kind(from).as_str(), "json" | "modelshot-pack") {
        return Err(format!(
            "{} does not hold rows of a spreadsheet. Run modelshot benchmark check on it to see what it is",
            shown(from)
        )
        .into());
    }
    present(from)?;
    let why = match library::questions(from) {
        Ok((_, rows)) => return Ok(rows),
        Err(e @ Error::Spreadsheet) => return Err(e.into()),
        Err(Error::Input(_, detail)) => detail,
        Err(e) => e.to_string(),
    };
    Err(format!("cannot read {}. {why}", shown(from)).into())
}

fn present(file: &Path) -> Result<()> {
    match file.try_exists() {
        Ok(false) => Err(format!("there is no file {}", shown(file)).into()),
        _ => Ok(()),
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

/// Rows and finished questions bring one version each, and only a sheet has a
/// place for the others.
fn varied(draft: &Draft) -> Result<()> {
    let empty = |q: &Question| draft.used(q).iter().any(|v| v.prompt.is_empty());
    if draft.content.rotating && draft.content.questions.iter().any(empty) {
        return Err("each question needs at least 3 versions. Add --out quiz.json, write the others in that file and save it with modelshot benchmark save".into());
    }
    Ok(())
}

/// Say what a draft would become, with its first questions.
fn preview(out: &mut impl Write, home: &Home, draft: &Draft) -> Result<Vec<Gap>> {
    writeln!(out, "{}", drafted(draft))?;
    asked(out, draft, 0)?;
    notes(out, draft)?;
    let gaps = draft.gaps();
    missing(out, home, draft, &gaps, By::Command)?;
    Ok(gaps)
}

/// Say when a sheet gives short answers another rule than the newest version in
/// the library has. A sheet of an earlier program does, and names no rule.
fn renewed(out: &mut impl Write, home: &Home, draft: &Draft) -> Result<()> {
    let present = |q: &Question| q.grading == Grading::Final;
    let first = |pack: Pack| pack.families.iter().any(|f| f.rubric == Rubric::BbehV1);
    let saved = home.benchmarks()?;
    let newest = library::named(&saved, &label(&draft.content.name));
    let mut newest = newest.iter().filter_map(|s| load_pack(&s.path).ok());
    if draft.content.questions.iter().any(present) && newest.any(first) {
        writeln!(out, "{RENEWED}")?;
    }
    Ok(())
}

/// The first questions with their answers, without the `before` that were
/// there already, so that a person sees how the rows were understood.
fn asked(out: &mut impl Write, draft: &Draft, before: usize) -> Result<()> {
    const FIRST: usize = 5;
    let questions = draft.content.questions.iter().enumerate().skip(before);
    let written = questions.take(FIRST).filter(|(_, q)| !q.untouched());
    for (i, q) in written {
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
    let more = draft.content.questions.len().saturating_sub(before + FIRST);
    if more > 0 {
        writeln!(out, "And {more} more.")?;
    }
    Ok(())
}

fn notes(out: &mut impl Write, draft: &Draft) -> Result<()> {
    for remark in sheet::remarks(draft) {
        writeln!(out, "Note · {}", plain(&remark))?;
    }
    Ok(())
}

/// One line for everything that keeps a draft from being saved.
fn missing(out: &mut impl Write, home: &Home, draft: &Draft, gaps: &[Gap], by: By) -> Result<()> {
    for gap in gaps {
        let told = plain(&sheet::told(gap));
        if gap.problem != Problem::TakenVersion {
            writeln!(out, "{told}")?;
            continue;
        }
        let next = next_free(home, draft)?;
        match by {
            By::Sheet(file) => write!(
                out,
                "{told} The next free one is {next}, and modelshot benchmark save {} --next-version takes it.",
                typed_path(file)
            )?,
            By::Command => write!(
                out,
                "Version: Your library already has this version. Add --next-version to modelshot benchmark new to take {next}, or give another --name."
            )?,
        }
        // Other capitals are no other name.
        let (name, version) = (label(&draft.content.name), label(&draft.content.version));
        let saved = home.benchmarks()?;
        match library::rival(&saved, &name, &version, "") {
            Some(other) if other.name != name => {
                writeln!(out, " In your library it is called {}.", other.name)?;
            }
            _ => writeln!(out)?,
        }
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

fn incomplete(gaps: usize) -> Box<dyn std::error::Error> {
    format!("{} to fix before saving", counted(gaps, "problem")).into()
}

/// Fails while something is missing, after every gap was printed.
fn left(gaps: &[Gap]) -> Result<()> {
    match gaps.len() {
        0 => Ok(()),
        n => Err(incomplete(n)),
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
    writeln!(out, "Wrote {} · {}", shown(path), drafted(draft))?;
    let file = typed_path(path);
    let gaps = draft.gaps().len();
    if gaps > 0 {
        writeln!(out, "{} to fix before saving.", counted(gaps, "problem"))?;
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
/// refuse it for its name. Whoever wants the next version gets none when the
/// newest one only differs in its number.
fn known(out: &mut impl Write, home: &Home, draft: &Draft, next_version: bool) -> Result<bool> {
    let Ok(mut pack) = draft.pack() else {
        return Ok(false);
    };
    let saved = home.benchmarks()?;
    let newest = library::named(&saved, &pack.name).into_iter();
    let newest = newest.filter(|_| next_version);
    for newest in newest.filter_map(|s| load_pack(&s.path).ok()) {
        let mut same = pack.clone();
        same.version.clone_from(&newest.version);
        if same.seal().is_ok() && same == newest {
            pack = same;
        }
    }
    let known = library::same(&saved, &pack).is_some();
    if known {
        writeln!(out, "Already in your library · {}", line(&pack))?;
        used(out, &saved, &pack)?;
    }
    Ok(known)
}

/// Finish a draft and keep it in the library, or say what is missing.
fn store(
    out: &mut impl Write,
    home: &Home,
    draft: Draft,
    next_version: bool,
    by: By,
) -> Result<Option<Pack>> {
    // Two commands at the same time never take the same free version, and never
    // save the same next one twice.
    let _held = home.lock()?;
    if next_version && known(out, home, &draft, true)? {
        return Ok(None);
    }
    let draft = beside(home, draft, next_version)?;
    match draft.pack() {
        Ok(pack) => {
            notes(out, &draft)?;
            keep(out, home, &pack)?;
            Ok(Some(pack))
        }
        Err(gaps) => {
            missing(out, home, &draft, &gaps, by)?;
            Err(incomplete(gaps.len()))
        }
    }
}

#[derive(Args)]
pub struct Edit {
    /// NAME or NAME@VERSION of your library, example or a file
    #[arg(value_name = "BENCHMARK")]
    benchmark: PathBuf,
    /// Write a sheet to this new .json file instead of saving to your library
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
    /// Give each question several versions, so that a snapshot also asks one that changes. A
    /// benchmark with one version of each needs --out, because you write the others in the sheet
    #[arg(long)]
    rotating: bool,
    /// Keep only the first version of each question, so that every snapshot asks the same
    #[arg(long, conflicts_with = "rotating")]
    fixed: bool,
}

impl Edit {
    pub fn run(self, out: &mut impl Write, home: &Home) -> Result<()> {
        no_key("--name", self.name.as_deref().unwrap_or_default())?;
        let path = self.out.as_deref().map(new_sheet).transpose()?;
        let pack = home.benchmark(&self.benchmark).map_err(|e| {
            if show::size_of(&self.benchmark).is_some() {
                "the questions of a built-in size are generated, so there is nothing to change. Start your own with modelshot benchmark new".into()
            } else {
                Box::<dyn std::error::Error>::from(e)
            }
        })?;
        let seed = pack.manifest.as_ref().and_then(|m| m.seed);
        let bbeh = pack.families.iter().any(|f| f.rubric == Rubric::BbehV1);
        if path.is_none()
            && !bbeh
            && self.only.is_none()
            && self.from.is_none()
            && self.name.is_none()
            && !self.rotating
            && !self.fixed
        {
            return Err(NOTHING.into());
        }
        let before = Draft::edit(pack.clone()).content;
        let draft = self.change(out, pack)?;
        let Some(path) = path else {
            varied(&draft)?;
            // Another version starts a series of its own, so it needs a reason.
            if !bbeh && alike(&before, &draft.content) {
                return Err(NOTHING.into());
            }
            let flawed = !draft.gaps().is_empty();
            let saved = store(out, home, draft, true, By::Command).map_err(|e| match flawed {
                true => format!("{e}. Add --out quiz.json to correct it in a text editor").into(),
                false => e,
            })?;
            if saved.is_some() && bbeh {
                writeln!(out, "{RENEWED}")?;
            }
            return Ok(());
        };
        if bbeh {
            writeln!(out, "{RENEWED}")?;
        }
        let draft = beside(home, draft, true)?;
        write(out, home, &draft, seed, &path)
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
            let before = draft.content.questions.len();
            fill(out, &mut draft, from, !self.no_finish)?;
            if self.out.is_none() {
                asked(out, &draft, before)?;
            }
        }
        if self.rotating || draft.content.rotating {
            draft.vary(true);
        }
        Ok(draft)
    }
}

/// Whether two drafts become the same benchmark, but for its version.
fn alike(one: &Content, other: &Content) -> bool {
    label(&one.name) == label(&other.name)
        && one.rotating == other.rotating
        && one.questions == other.questions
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
        let file = typed_path(&self.file);
        match sheet::open(&path) {
            Ok(Opened::Benchmark(pack)) => usable(out, pack),
            Ok(Opened::Sheet(draft)) => {
                if known(out, home, &draft, false)? {
                    return Ok(());
                }
                let draft = beside(home, *draft, false)?;
                let gaps = draft.gaps();
                notes(out, &draft)?;
                renewed(out, home, &draft)?;
                missing(out, home, &draft, &gaps, By::Sheet(&self.file))?;
                left(&gaps)?;
                // The file has the last word, for example about its size.
                if let Err(gaps) = draft.pack() {
                    missing(out, home, &draft, &gaps, By::Sheet(&self.file))?;
                    return left(&gaps);
                }
                writeln!(out, "Nothing is missing · {}", drafted(&draft))?;
                writeln!(out, "Save it with modelshot benchmark save {file}")?;
                Ok(())
            }
            Ok(Opened::Rows(_)) => {
                let draft = New::of(&path).draft(out)?;
                if known(out, home, &draft, false)? {
                    return Ok(());
                }
                let draft = beside(home, draft, false)?;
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
            "Note · This file has no checksum of its own. Check the author and the license."
        )?;
    }
    let draft = sheet::finished(pack);
    // Older files may hold what is refused today.
    for gap in draft.gaps() {
        writeln!(out, "Note · {}", plain(&sheet::told(&gap)))?;
    }
    notes(out, &draft)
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
            Opened::Sheet(draft) => {
                if known(out, home, &draft, self.next_version)? {
                    return Ok(());
                }
                renewed(out, home, &draft)?;
                let placed = draft.placed;
                let pack = store(out, home, *draft, self.next_version, By::Sheet(&self.sheet))?;
                if placed
                    && let Some(pack) = pack
                    && let Some(name) = called(&home.benchmarks()?, &pack)
                {
                    writeln!(
                        out,
                        "Start the next version with modelshot benchmark edit {name} --out SHEET, which keeps the ID of every question"
                    )?;
                }
                Ok(())
            }
            Opened::Rows(_) => Err(Error::Rows(self.sheet).into()),
            Opened::Benchmark(_) => {
                let (file, name) = (shown(&self.sheet), typed_path(&self.sheet));
                Err(format!("{file} is a finished benchmark. Add it to your library with modelshot benchmark add {name}").into())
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
    /// The reply to try. Needed unless you give --answer-file
    #[arg(
        long,
        value_name = "TEXT",
        allow_hyphen_values = true,
        required_unless_present = "answer_file",
        conflicts_with = "answer_file"
    )]
    answer: Option<String>,
    /// Read the reply from a file, or from standard input with -. Needed unless you give --answer.
    /// One line break at its end is dropped
    #[arg(long, value_name = "FILE")]
    answer_file: Option<PathBuf>,
    /// Which version of a question that has several, counted from 1
    #[arg(long, value_name = "NUMBER", default_value_t = 1)]
    version_of_question: usize,
}

impl Try {
    pub fn run(self, out: &mut impl Write, home: &Home) -> Result<()> {
        let file = home.benchmark_file(&self.benchmark)?;
        let (draft, finished) = match &file {
            None => (sheet::finished(library::example()?), true),
            Some(path) => match sheet::open(path)? {
                Opened::Benchmark(pack) => (sheet::finished(pack), true),
                Opened::Sheet(draft) => (*draft, false),
                Opened::Rows(_) => return Err(Error::Rows(path.clone()).into()),
            },
        };
        // A command takes a name that starts with a hyphen for an option.
        let option = |_: &PathBuf| self.benchmark.to_string_lossy().starts_with('-');
        let name = typed_path(file.filter(option).as_ref().unwrap_or(&self.benchmark));
        let questions = &draft.content.questions;
        let ids: Vec<&str> = questions.iter().map(|q| q.id.as_str()).collect();
        let at = place(&ids, &self.question)?;
        let versions = draft.used(&questions[at]);
        let nth = show::version(self.version_of_question, versions.len())?;
        let version = versions[nth].clone();
        // Another question can have this number as its ID.
        let number = (at + 1).to_string();
        let asked = if place(&ids, &number)? == at {
            &number
        } else {
            ids[at]
        };
        let asked = typed_option("--question", asked);
        let mut question = questions[at].clone();
        writeln!(
            out,
            "Question {} · {} · {}",
            at + 1,
            short(&version.prompt, 80),
            show::rule_name(&question.rubric())
        )?;
        if question.grading == Grading::Written {
            let place = if finished {
                format!("modelshot benchmark show {name} {asked}")
            } else {
                "the field criteria of the sheet".into()
            };
            return Err(format!("a person judges the replies to this question, so there is nothing to try. Its criteria are in {place}").into());
        }
        let answer = Place::Question(question.key, nth, Part::Answer);
        let unmatched = |g: &Gap| g.place == answer && matches!(g.problem, Problem::Unmatched(_));
        if let Some(gap) = draft.gaps().iter().find(|g| unmatched(g)) {
            writeln!(out, "{}", plain(&sheet::told(gap)))?;
            return Err("the answer of this question cannot be used as it is written".into());
        }
        question.versions = vec![version];
        question.trial = self.reply()?;
        if question.trial.trim().is_empty() {
            return Err("the reply is empty".into());
        }
        match question.try_out() {
            None => Err(format!("the answer of this question is not finished. See what is missing with modelshot benchmark check {name}").into()),
            Some(Ok(())) => {
                writeln!(out, "Correct. Full credit.")?;
                Ok(())
            }
            Some(Err(short)) => {
                writeln!(out, "{}", plain(&short.to_string()))?;
                // Right answers can lose the credit of this rule.
                if question.rubric() == Rubric::BbehV1
                    && let Some((_, accepts)) = sheet::rule(&Rubric::BbehV1)
                {
                    writeln!(out, "{accepts}")?;
                    if !bbeh_matches(&question.versions[0].reference) {
                        let next = "A new version of the benchmark uses the present rule";
                        writeln!(out, "Under BBEH v1 no reply can match this answer. {next}.")?;
                    }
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
            present(path)?;
            read_bounded(path, ANSWER).map_err(|e| {
                let why = match e {
                    study::Error::Io(e) => e.to_string(),
                    study::Error::TooLarge => "It is larger than 1 MiB".into(),
                    e => e.to_string(),
                };
                format!("cannot read {}. {why}", shown(path))
            })?
        };
        let name = match path.as_os_str() == "-" {
            true => "the reply".to_owned(),
            false => shown(path),
        };
        let mut text = library::exact(bytes).ok_or_else(|| not_text(&name))?;
        if text.ends_with('\n') {
            text.pop();
            if text.ends_with('\r') {
                text.pop();
            }
        }
        Ok(text)
    }
}
