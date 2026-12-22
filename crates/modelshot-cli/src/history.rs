//! The snapshots of this computer: the list, the pinned baseline and trends.
use crate::{
    common::{DEFAULT_THRESHOLD, Result},
    options::fraction,
    render,
};
use clap::Args;
use modelshot_engine::storage::Home;
use std::io::Write;
use std::path::PathBuf;

#[derive(Args)]
pub struct List {
    /// Read every snapshot again instead of trusting the index
    #[arg(long)]
    rebuild: bool,
    /// Show one model only, by its exact name
    #[arg(long)]
    model: Option<String>,
    /// Change of the Replay score that a trend reports as abrupt (0–1)
    #[arg(long,value_parser=fraction,allow_negative_numbers=true,default_value_t=DEFAULT_THRESHOLD)]
    threshold: f64,
}

impl List {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        let history = Home::discover()?.history(self.rebuild)?;
        render::history(out, &history, self.model.as_deref(), self.threshold)
    }
}

#[derive(Args)]
pub struct Baseline {
    /// Pin this one: a file of your history, the start of an ID or latest
    #[arg(value_name = "SNAPSHOT")]
    snapshot: Option<PathBuf>,
    /// Pin nothing
    #[arg(long, conflicts_with = "snapshot")]
    clear: bool,
}

impl Baseline {
    pub fn run(self, _out: &mut impl Write) -> Result<()> {
        Err("not there yet".into())
    }
}

#[derive(Args)]
pub struct Trend {
    /// Follow the runs like this one: a file, the start of an ID, latest or baseline
    #[arg(value_name = "SNAPSHOT", default_value = "latest")]
    snapshot: PathBuf,
}

impl Trend {
    pub fn run(self, _out: &mut impl Write) -> Result<()> {
        Err("not there yet".into())
    }
}
