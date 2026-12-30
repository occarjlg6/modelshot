//! Offline verification, grading and inference for versioned Modelshot studies.
//! The original demo format remains accessible through the root module.

pub mod analysis;
mod benchmark;
pub mod listing;
mod reasoning;
mod snapshot;
pub mod study;
pub use modelshot_bench as bench;

use serde::{Deserialize, Serialize};
pub use snapshot::{Run, Snapshot};

/// The version that the programs show. A package of an alpha is built with its
/// tag, such as 0.3.0-alpha.2, because the number in Cargo.toml stays the same
/// from one alpha to the next. Snapshots record that number.
pub const VERSION: &str = match option_env!("MODELSHOT_RELEASE") {
    Some(release) if !release.is_empty() => release,
    _ => env!("CARGO_PKG_VERSION"),
};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("snapshot I/O failed: {0}")]
    Io(#[from] std::io::Error),
    // Do not echo arbitrary JSON tokens to the terminal.
    #[error("invalid snapshot JSON or unexpected fields")]
    Json(#[from] serde_json::Error),
    #[error("system clock predates the Unix epoch")]
    Clock(#[from] std::time::SystemTimeError),
    #[error("unsupported snapshot schema or evaluation version")]
    Unsupported,
    #[error("snapshot exceeds the 1 MiB limit")]
    TooLarge,
    #[error("snapshot SHA-256 mismatch")]
    Integrity,
    #[error("inconsistent snapshot metadata, challenges or scoring evidence")]
    Inconsistent,
    #[error("the mock could not uniquely solve the generated puzzle")]
    InvalidPuzzle,
    #[error("cannot pair different benchmarks: check seed, challenges and grader")]
    Incompatible,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Mock {
    Baseline,
    Regressed,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Challenge {
    /// Category and task name, e.g. rust/checked-add.
    pub id: String,
    pub prompt: String,
    pub expected: String,
    pub rationale: String,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evaluation {
    pub challenge: Challenge,
    pub raw_response: String,
    pub score: Score,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Score {
    pub awarded: u8,
    pub maximum: u8,
    pub explanation: String,
}

const GRADER: &str = "deterministic/exact-v1";

fn grade(expected: &str, actual: &str) -> Score {
    let matched = expected == actual;
    Score {
        awarded: u8::from(matched),
        maximum: 1,
        explanation: if matched {
            "Exact match."
        } else {
            "Deducted 1 point: the raw answer differs from the required text (including whitespace)."
        }.into(),
    }
}

/// Generate each suite independently so the demo exercises reproducibility.
pub fn demo(seed: u64) -> Result<(Snapshot, Snapshot), Error> {
    let baseline = Snapshot::simulate(seed, Mock::Baseline, None)?;
    let latest = Snapshot::simulate(seed, Mock::Regressed, Some(baseline.id().into()))?;
    compare(&baseline, &latest)?;
    Ok((baseline, latest))
}

#[derive(Debug, PartialEq, Eq)]
pub enum Change {
    Improved,
    Regressed,
    Unchanged,
}

#[derive(Debug)]
pub struct Pair<'a> {
    pub before: &'a Evaluation,
    pub after: &'a Evaluation,
    pub change: Change,
}

/// Pair only identical, ordered challenges. A change describes one observation.
pub fn compare<'a>(before: &'a Snapshot, after: &'a Snapshot) -> Result<Vec<Pair<'a>>, Error> {
    let (a, b) = (before.run(), after.run());
    if a.seed != b.seed || a.generator != b.generator || a.grader != b.grader {
        return Err(Error::Incompatible);
    }
    a.evaluations
        .iter()
        .zip(&b.evaluations)
        .map(|(before, after)| {
            if before.challenge != after.challenge {
                return Err(Error::Incompatible);
            }
            let change = match after.score.awarded.cmp(&before.score.awarded) {
                std::cmp::Ordering::Less => Change::Regressed,
                std::cmp::Ordering::Equal => Change::Unchanged,
                std::cmp::Ordering::Greater => Change::Improved,
            };
            Ok(Pair {
                before,
                after,
                change,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_means_no_trimming_or_case_folding() {
        assert_eq!(grade("ABC", "ABC").awarded, 1);
        for answer in ["abc", "ABC\n", " ABC", ""] {
            assert_eq!(grade("ABC", answer).awarded, 0);
        }
    }

    #[test]
    fn paired_evidence_and_direction() {
        let (a, b) = demo(42).unwrap();
        let pairs = compare(&a, &b).unwrap();
        assert_eq!(pairs[0].change, Change::Unchanged);
        for p in &pairs[1..] {
            assert_eq!(p.change, Change::Regressed);
            assert_eq!(p.before.raw_response, p.after.challenge.expected);
            assert_ne!(p.before.raw_response, p.after.raw_response);
        }
        assert_eq!(compare(&b, &a).unwrap()[1].change, Change::Improved);
        assert!(
            compare(&a, &a)
                .unwrap()
                .iter()
                .all(|p| p.change == Change::Unchanged)
        );
        assert!(matches!(
            compare(&a, &demo(43).unwrap().1),
            Err(Error::Incompatible)
        ));
    }
}
