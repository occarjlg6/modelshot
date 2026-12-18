use crate::{Rubric, Task, builtin::task, stream::Stream};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Program {
    Pairs { modulus: u32 },
    Runs { max_step: i32, increasing: bool },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Case {
    pub input: Vec<i32>,
    pub expected: i64,
    pub property: String,
}

impl Program {
    fn description(&self) -> String {
        match self {
            Self::Pairs { modulus } => format!(
                "Count all pairs of distinct indices i < j where (xs[i] + xs[j]) is divisible by {modulus}. Repeated values at different indices count separately."
            ),
            Self::Runs {
                max_step,
                increasing,
            } => format!(
                "Find the length in elements of the longest contiguous {} run where every absolute step is in 1..={max_step}. An empty line has length 0 and a single value has length 1.",
                if *increasing {
                    "strictly increasing"
                } else {
                    "strictly decreasing"
                }
            ),
        }
    }

    /// The reference implementation is saved as text. The oracle below uses a
    /// separate, deliberately simple quadratic algorithm for small test vectors.
    fn reference(&self) -> String {
        let body = match self {
            Self::Pairs { modulus } => format!(
                r#"let mut hist = [0i64; {modulus}];
    let mut total = 0;
    for &x in xs {{
        total += hist[(-x).rem_euclid({modulus}) as usize];
        hist[x.rem_euclid({modulus}) as usize] += 1;
    }}
    total"#
            ),
            Self::Runs {
                max_step,
                increasing,
            } => format!(
                r#"let mut best = i64::from(!xs.is_empty());
    let mut current = best;
    for pair in xs.windows(2) {{
        let delta = {};
        current = if (1..={max_step}).contains(&delta) {{ current + 1 }} else {{ 1 }};
        best = best.max(current);
    }}
    best"#,
                if *increasing {
                    "pair[1] - pair[0]"
                } else {
                    "pair[0] - pair[1]"
                }
            ),
        };
        format!(
            r#"use std::io::BufRead;
fn solve(xs: &[i32]) -> i64 {{
    {body}
}}
fn main() -> Result<(), Box<dyn std::error::Error>> {{
    for line in std::io::stdin().lock().lines() {{
        let xs = line?.split_whitespace().map(str::parse).collect::<Result<Vec<i32>, _>>()?;
        println!("{{}}", solve(&xs));
    }}
    Ok(())
}}"#
        )
    }

    fn oracle(&self, xs: &[i32]) -> i64 {
        match self {
            Self::Pairs { modulus } => {
                let mut count = 0;
                for (i, &x) in xs.iter().enumerate() {
                    for &y in &xs[..i] {
                        if (x + y).rem_euclid((*modulus).max(1) as i32) == 0 {
                            count += 1;
                        }
                    }
                }
                count
            }
            Self::Runs {
                max_step,
                increasing,
            } => (0..xs.len())
                .map(|i| {
                    1 + xs[i..]
                        .windows(2)
                        .take_while(|p| {
                            let step = p[1] - p[0];
                            step != 0 && (step > 0) == *increasing && step.abs() <= *max_step
                        })
                        .count() as i64
                })
                .max()
                .unwrap_or(0),
        }
    }
}

pub(crate) fn generate(level: u8, rng: &mut Stream) -> Task {
    let problem = if rng.below(2) == 0 {
        Program::Pairs {
            modulus: 2 + rng.below(24 * level as usize) as u32,
        }
    } else {
        Program::Runs {
            max_step: 2 + rng.below(16 * level as usize) as i32,
            increasing: rng.below(2) == 0,
        }
    };
    let prompt = format!(
        "Write a standalone Rust 2024 program using only the standard library. Read standard input until EOF. Each line is a separate list of 0 to 256 space-separated signed integers in -1000..=1000. {} Print one decimal integer per line, in input order. No prompts or labels. Return only Rust source, without markdown.",
        problem.description()
    );
    task(
        "programming",
        "rust-stdin",
        prompt,
        problem.reference(),
        problem.description(),
        Rubric::Rust { problem },
    )
}

/// Materialize cases only after the response. Caller persists seed and inputs.
/// The same replay slot always uses the same seed across runs and attempts.
pub fn cases(problem: &Program, seed: u64) -> Vec<Case> {
    let mut rng = Stream::new(seed, "rust-tests");
    let mut cases = Vec::new();
    let mut add = |input: Vec<i32>, property: &str| {
        let expected = problem.oracle(&input);
        cases.push(Case {
            input,
            expected,
            property: property.into(),
        });
    };
    for edge in [
        vec![],
        vec![0],
        vec![-1000, 1000],
        vec![0, 0, 0],
        vec![3, 4, 5, 4, 0, -1],
        vec![-1, -1, 2, -2],
    ] {
        add(edge, "boundary");
    }
    for i in 0..12 {
        let len = if i == 11 { 256 } else { 2 + rng.below(20) };
        let mut xs: Vec<i32> = (0..len).map(|_| rng.below(61) as i32 - 30).collect();
        add(xs.clone(), "seeded input");
        match problem {
            Program::Pairs { .. } => {
                rng.shuffle(&mut xs);
                add(xs, "permuting elements preserves the pair count");
            }
            Program::Runs { .. } => {
                for x in &mut xs {
                    *x += 7;
                }
                add(xs, "translation preserves differences and run length");
            }
        }
    }
    cases
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seeded_cases_satisfy_metamorphic_relations() {
        for p in [
            Program::Pairs { modulus: 3 },
            Program::Runs {
                max_step: 5,
                increasing: true,
            },
            Program::Runs {
                max_step: 2,
                increasing: false,
            },
        ] {
            let suite = cases(&p, 17);
            assert_eq!(suite, cases(&p, 17));
            for pair in suite[6..].as_chunks::<2>().0 {
                assert_eq!(pair[0].expected, pair[1].expected);
            }
        }
    }
}
