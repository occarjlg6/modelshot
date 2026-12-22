//! Reports that others can read without Modelshot.
use crate::{
    common::{Result, load, preflight_output},
    options::method,
};
use clap::Args;
use modelshot_core::study::{self, Method};
use modelshot_engine::{display::path as shown, report, storage::Home};
use std::io::Write;
use std::path::PathBuf;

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
    /// Remove prompts, answers, reviewer records, configuration and identifiers
    #[arg(long)]
    redact: bool,
    /// Include history for this model and suite, up to this run
    #[arg(long,conflicts_with_all=["redact","method"])]
    with_history: bool,
    /// Count only one kind of grade: deterministic, ai or human
    #[arg(long,value_parser=method)]
    method: Option<Method>,
    /// New report path (default: same basename with the report extension)
    #[arg(long)]
    out: Option<PathBuf>,
}

impl Export {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        let current = load(&self.file)?;
        let previous = self.baseline.as_deref().map(load).transpose()?;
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
        let destination = self
            .out
            .unwrap_or_else(|| self.file.with_extension(self.format));
        preflight_output(Some(&destination))?;
        study::write_new(&destination, &bytes)?;
        writeln!(
            out,
            "Saved {} report {}",
            if self.redact {
                "redacted aggregate"
            } else {
                "full evidence (private)"
            },
            shown(&destination)
        )?;
        if self.with_history && report::comparable(&current, &history)?.len() < 2 {
            writeln!(out, "{}", report::NO_HISTORY)?;
        }
        Ok(())
    }
}
