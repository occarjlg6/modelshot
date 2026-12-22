//! Reports that others can read without Modelshot.
use crate::{
    common::{DEFAULT_THRESHOLD, Result, load, preflight_output},
    options::method,
    render,
};
use clap::Args;
use modelshot_core::study::{self, Method, now_ms};
use modelshot_engine::{
    display::path as shown,
    lookup, report,
    storage::{Document, Entry, Home, report_name, utc},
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
    /// html to read, or json for programs
    #[arg(long,default_value="html",value_parser=["html","json"])]
    format: String,
    /// Leave out questions, answers, names and settings, and keep the totals
    #[arg(long)]
    redact: bool,
    /// Add the scores of your earlier snapshots of the same model and questions
    #[arg(long,conflicts_with_all=["redact","method"])]
    with_history: bool,
    /// Count only one kind of grade: deterministic (by a rule), ai (by a judge) or human (by a person)
    #[arg(long,value_parser=method)]
    method: Option<Method>,
    /// New report file, or a folder for one with a name by the time. A name without an ending gets
    /// .html or .json (default: beside a snapshot named by its file, otherwise in the exports folder)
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
                json: self.format == "json",
            },
        )?;
        let destination = self.destination()?;
        preflight_output(Some(&destination))?;
        match &previous {
            Some(earlier) => {
                writeln!(out, "{}", chosen("Before", earlier)?)?;
                writeln!(out, "{}", chosen("After", &current)?)?;
            }
            None => writeln!(out, "{}", chosen("Snapshot", &current)?)?,
        }
        let (contents, kind) = if self.redact {
            (
                "The report holds scores and counts only. Questions, answers, names and settings are left out.",
                "redacted aggregate",
            )
        } else {
            (
                "The report holds every question and answer, the settings and the reviews. Keep it private, or use --redact to leave them out.",
                "full evidence (private)",
            )
        };
        writeln!(out, "{contents}")?;
        study::write_new(&destination, &bytes)?;
        writeln!(out, "Saved {kind} report {}", shown(&destination))?;
        if self.with_history && report::comparable(&current, &history)?.len() < 2 {
            writeln!(out, "{}", report::NO_HISTORY)?;
        }
        Ok(())
    }
}

impl Export {
    /// Beside a snapshot that was named by its file. One of the history has a
    /// name that nobody chose, so its reports go where the application puts
    /// them, under the time of the export.
    fn destination(&self) -> Result<PathBuf> {
        let ending = self.format.as_str();
        let named = lookup::snapshot(&self.file)? == Path::new(&self.file);
        let folder = match &self.out {
            Some(folder) if folder.is_dir() => folder.clone(),
            Some(path) if path.extension().is_none() => return Ok(path.with_extension(ending)),
            Some(path) => return Ok(path.clone()),
            None if named => return Ok(self.file.with_extension(ending)),
            None => Home::discover()?.exports()?,
        };
        let name = report_name(&folder, now_ms()?)?;
        Ok(folder.join(name).with_extension(ending))
    }
}
