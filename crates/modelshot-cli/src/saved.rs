//! Models and groups of settings under a name, the same ones the app keeps.
use crate::common::Result;
use clap::Subcommand;
use std::io::Write;

#[derive(Subcommand)]
pub enum Saved {
    /// List what you keep
    List,
}

impl Saved {
    pub fn run(self, _out: &mut impl Write) -> Result<()> {
        Err("not there yet".into())
    }
}
