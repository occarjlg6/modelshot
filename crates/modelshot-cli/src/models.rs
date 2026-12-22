//! The models a provider offers, asked only with the permission of a run.
use crate::common::Result;
use clap::Args;
use std::io::Write;

#[derive(Args)]
pub struct Models {}

impl Models {
    pub fn run(self, _out: &mut impl Write) -> Result<()> {
        Err("not there yet".into())
    }
}
