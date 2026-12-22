//! Your own benchmarks: written, checked and kept with the ones of the app.
use crate::common::Result;
use clap::Subcommand;
use std::io::Write;

#[derive(Subcommand)]
pub enum Benchmark {
    /// List the benchmarks in your library
    List,
}

impl Benchmark {
    pub fn run(self, _out: &mut impl Write) -> Result<()> {
        Err("not there yet".into())
    }
}
