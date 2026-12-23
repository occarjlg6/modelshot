//! Planning a study: how hard the questions are and how many are needed.
use crate::{
    common::{Result, escaped, study},
    options::{count, decimal, method},
    render,
};
use clap::Args;
use modelshot_core::{analysis, study::Method};
use modelshot_engine::display::counted;
use std::io::Write;
use std::path::PathBuf;

#[derive(Args)]
pub struct Calibrate {
    /// One or more snapshots of the same model: files, starts of an ID, latest or baseline. Of a
    /// question that appears twice, the first counts
    #[arg(value_name = "SNAPSHOT", required = true)]
    files: Vec<PathBuf>,
    /// Which grades count: deterministic (by a rule), ai (by a judge) or human (by a person)
    #[arg(long,value_parser=method,default_value="deterministic")]
    method: Method,
    /// Print the score of every question as JSON, without its text
    #[arg(long)]
    json: bool,
}

impl Calibrate {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        let (first, others) = self
            .files
            .split_first()
            .ok_or("provide one or more snapshots")?;
        let mut calibration = analysis::Calibration::new(&study(first)?, self.method)?;
        for path in others {
            calibration.add(&study(path)?)?;
        }
        let profile = calibration.finish();
        if self.json {
            let text = serde_json::to_string_pretty(&profile)?;
            writeln!(out, "{}", escaped(&text))?;
        } else {
            render::calibration(out, &profile)?;
        }
        Ok(())
    }
}

#[derive(Args)]
pub struct Power {
    /// How many pairs of answers the comparison will have, 1 to 256
    #[arg(long, value_parser = count::<usize>, value_name = "NUMBER")]
    pairs: usize,
    /// The share of pairs you expect to differ, above 0 and up to 1
    #[arg(long, value_parser = decimal::<f64>, value_name = "NUMBER")]
    discordance: f64,
    /// The change of the full-credit share you want to notice, such as -0.1
    #[arg(long, value_parser = decimal::<f64>, allow_negative_numbers = true, value_name = "NUMBER")]
    effect: f64,
}

impl Power {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        let p = analysis::power(self.pairs, self.discordance, self.effect)
            .ok_or("use 1–256 pairs, 0 < discordance ≤ 1 and |effect| ≤ discordance")?;
        writeln!(
            out,
            "Power {:.2}% for {} · two-sided exact McNemar α=0.05, no multiplicity correction",
            p * 100.,
            counted(self.pairs, "independent binary pair")
        )?;
        Ok(())
    }
}
