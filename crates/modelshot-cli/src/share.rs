//! Reports that others can read without Modelshot.
use crate::{
    common::{DEFAULT_THRESHOLD, Result, load, preflight_output, with_ending},
    options::method,
    render,
};
use clap::Args;
use modelshot_core::study::{self, Method, now_ms};
use modelshot_engine::{
    display::{counted, path as shown},
    library::kind,
    lookup,
    report::{self, Held},
    storage::{Document, Entry, Home, report_name, unwritable, utc},
    told,
};
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Args)]
pub struct Export {
    /// Snapshot: a file, the start of an ID, latest or baseline
    #[arg(value_name = "SNAPSHOT")]
    file: PathBuf,
    /// Earlier run to compare against
    #[arg(long, value_name = "SNAPSHOT")]
    baseline: Option<PathBuf>,
    /// html to read, or json for programs. Without it the ending of --out decides, and html is the
    /// default
    #[arg(long,value_parser=["html","json"])]
    format: Option<String>,
    /// Leave out questions, answers, names and settings, and keep the totals
    #[arg(long)]
    redact: bool,
    /// Add the scores of your earlier snapshots of the same model and questions
    #[arg(long,conflicts_with_all=["redact","method"])]
    with_history: bool,
    /// Count only one kind of grade: deterministic (by a rule), ai (by a judge) or human (by a person)
    #[arg(long,value_parser=method)]
    method: Option<Method>,
    /// New report file, or a folder for one with a name by the time. A name without the ending
    /// .html or .json gets it (default: beside a snapshot named by its file, otherwise in the
    /// exports folder)
    #[arg(long, value_name = "FILE")]
    out: Option<PathBuf>,
}

/// One line on a snapshot that goes into a report.
fn chosen(role: &str, document: &Document) -> Result<String> {
    let entry = Entry::from_document(document, PathBuf::new())?;
    Ok(format!(
        "{role} · {} / {:?} · {} · ID {}",
        entry.provider,
        entry.model,
        utc(entry.time_ms),
        entry.id.get(..8).unwrap_or(&entry.id)
    ))
}

impl Export {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        let current = load(&self.file)?;
        let previous = self.baseline.as_deref().map(load).transpose()?;
        if let (Some(Document::Study(a)), Document::Study(b)) = (&previous, &current) {
            render::compared(a, b, self.method, DEFAULT_THRESHOLD)?;
        }
        // A wrong ending is refused before anything is read or written.
        let endings = self.endings();
        let destination = self.destination(endings)?;
        preflight_output(Some(&destination))?;
        let history = if self.with_history {
            Home::discover()?.history(true)?.entries
        } else {
            Vec::new()
        };
        let bytes = report::render(
            &current,
            previous.as_ref(),
            &history,
            report::Options {
                redact: self.redact,
                method: self.method,
                json: endings == JSON,
            },
        )?;
        match &previous {
            Some(earlier) => {
                writeln!(out, "{}", chosen("Before", earlier)?)?;
                writeln!(out, "{}", chosen("After", &current)?)?;
            }
            None => writeln!(out, "{}", chosen("Snapshot", &current)?)?,
        }
        let (contents, kind) = if self.redact {
            (
                "The report holds scores and counts only. Questions, answers, names and settings are left out.".into(),
                "redacted aggregate",
            )
        } else {
            (
                self.evidence(&current, previous.as_ref()),
                "full evidence (private)",
            )
        };
        writeln!(out, "{contents}")?;
        if self.method.is_some() && Held::of(&current, self.method).held == 0 {
            writeln!(out, "{}", told::no_grade(self.method))?;
        }
        study::write_new(&destination, &bytes).map_err(|e| unwritable(&destination, e))?;
        writeln!(out, "Saved {kind} report {}", shown(&destination))?;
        if self.with_history && report::comparable(&current, &history)?.len() < 2 {
            writeln!(out, "{}", report::NO_HISTORY)?;
        }
        Ok(())
    }
}

const HTML: &[&str] = &["html", "htm"];
const JSON: &[&str] = &["json"];

impl Export {
    /// The endings of the kind of report that was asked for, the usual one
    /// first. The name of the file says it when `--format` does not.
    fn endings(&self) -> &'static [&'static str] {
        let json = match (&self.format, &self.out) {
            (Some(format), _) => format == "json",
            (None, Some(path)) => !path.is_dir() && kind(path) == JSON[0],
            (None, None) => false,
        };
        if json { JSON } else { HTML }
    }

    /// Beside a snapshot that was named by its file. One of the history has a
    /// name that nobody chose, so its reports go where the application puts
    /// them, under the time of the export.
    fn destination(&self, endings: &[&str]) -> Result<PathBuf> {
        let named = lookup::snapshot(&self.file)? == Path::new(&self.file);
        let folder = match &self.out {
            Some(folder) if folder.is_dir() => folder.clone(),
            Some(path) => return with_ending(path, endings),
            None if named => return Ok(self.file.with_extension(endings[0])),
            None => Home::discover()?.exports()?,
        };
        let name = report_name(&folder, now_ms()?)?;
        Ok(folder.join(name).with_extension(endings[0]))
    }

    /// Which questions and answers a full report holds. One kind of grade
    /// leaves out the answers without it.
    fn evidence(&self, current: &Document, previous: Option<&Document>) -> String {
        const WHOLE: &str = "The report holds every question and answer, the settings and the reviews. Keep it private, or use --redact to leave them out.";
        let Some(method) = self.method else {
            return WHOLE.into();
        };
        let after = Held::of(current, Some(method));
        let before = previous.map(|earlier| Held::of(earlier, Some(method)));
        let whole = [before, Some(after)]
            .into_iter()
            .flatten()
            .all(|h| h.held == h.all);
        // Every answer can be there without a score.
        let answers = |held: Held| {
            let some = if whole { held.graded } else { held.held };
            format!("{some} of {}", counted(held.all, "answer"))
        };
        let answers = match before {
            Some(before) => format!("{} before and {} after", answers(before), answers(after)),
            None => answers(after),
        };
        if whole {
            let one = before.is_none() && (after.graded == 1 || after.all == 1);
            let have = if one { "has" } else { "have" };
            return format!("{WHOLE} {answers} {have} {}.", told::grade_by(method));
        }
        format!(
            "The report holds every question, the settings, the reviews and {answers}, those with {}. Keep it private, or use --redact to leave them out.",
            told::grade_by(method)
        )
    }
}
