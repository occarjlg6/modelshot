//! Reading a snapshot, comparing two and looking for words in one.
use crate::{
    common::{DEFAULT_THRESHOLD, Result, load},
    legacy,
    options::{fraction, method},
    render,
};
use clap::Args;
use modelshot_core::study::Method;
use modelshot_engine::storage::Document;
use std::io::Write;
use std::path::PathBuf;

#[derive(Args)]
pub struct Inspect {
    /// Snapshot: a file, the start of an ID, latest or baseline
    #[arg(value_name = "SNAPSHOT")]
    file: PathBuf,
    /// Show one question only, by its ID
    #[arg(long)]
    task: Option<String>,
    /// Count only one kind of grade: deterministic, ai or human
    #[arg(long,value_parser=method)]
    method: Option<Method>,
    /// Leave out the answers with full credit
    #[arg(long)]
    failures: bool,
}

impl Inspect {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        match load(&self.file)? {
            Document::Demo(r) => {
                if self.task.is_some() || self.method.is_some() || self.failures {
                    return Err("v1 demo inspection displays the entire file".into());
                }
                legacy::inspect(out, &r)
            }
            Document::Study(r) => {
                render::inspect(out, &r, self.method, self.task.as_deref(), self.failures)
            }
        }
    }
}

#[derive(Args)]
pub struct Compare {
    /// The earlier snapshot: a file, the start of an ID, latest or baseline
    #[arg(value_name = "BASELINE")]
    baseline: PathBuf,
    /// The later snapshot, named the same way
    #[arg(value_name = "LATEST")]
    latest: PathBuf,
    /// Exit nonzero for a lower mean score on any matched replay challenge
    #[arg(long)]
    fail_on_regression: bool,
    /// Show failed and newly ungraded replay attempts
    #[arg(long)]
    failures: bool,
    /// Count only one kind of grade: deterministic, ai or human
    #[arg(long,value_parser=method)]
    method: Option<Method>,
    /// Minimum absolute effect considered practically relevant (0–1)
    #[arg(long,value_parser=fraction,allow_negative_numbers=true,default_value_t=DEFAULT_THRESHOLD)]
    threshold: f64,
}

impl Compare {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        match (load(&self.baseline)?, load(&self.latest)?) {
            (Document::Demo(a), Document::Demo(b)) => {
                if self.method.is_some() || self.threshold != DEFAULT_THRESHOLD {
                    return Err("v1 demo files have one fixed grading method and no practical threshold. Leave out --method and --threshold.".into());
                }
                legacy::comparison(out, &a, &b, self.failures)?;
                if self.fail_on_regression
                    && modelshot_core::compare(&a, &b)?
                        .iter()
                        .any(|p| p.change == modelshot_core::Change::Regressed)
                {
                    return Err("observed a lower replay score".into());
                }
            }
            (Document::Study(a), Document::Study(b)) => {
                let cmp =
                    render::comparison(out, &a, &b, self.method, self.threshold, self.failures)?;
                if self.fail_on_regression {
                    if cmp.paired.iter().all(|p| p.matched_attempts == 0) {
                        return Err(
                            "no comparable replay answers. Regression check is inconclusive."
                                .into(),
                        );
                    }
                    if cmp
                        .paired
                        .iter()
                        .any(|p| matches!((p.before,p.after), (Some(x),Some(y)) if y + 1e-12 < x))
                    {
                        return Err("observed a lower replay task score. This check does not establish statistical significance.".into());
                    }
                }
            }
            _ => return Err("cannot compare different snapshot schemas".into()),
        }
        Ok(())
    }
}

#[derive(Args)]
pub struct Find {
    /// Snapshot: a file, the start of an ID, latest or baseline
    #[arg(value_name = "SNAPSHOT")]
    file: PathBuf,
    /// The words to look for
    #[arg(required = true)]
    words: Vec<String>,
}

impl Find {
    pub fn run(self, _out: &mut impl Write) -> Result<()> {
        Err("not there yet".into())
    }
}
