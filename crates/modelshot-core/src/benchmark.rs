use crate::{Challenge, Error, Mock, reasoning};

pub(crate) const VERSION: &str = "demo-v1";
const RUST_ID: &str = "rust/checked-add";
const EASY: &str = "reasoning/order-3";
const HARD: &str = "reasoning/order-4";

pub(crate) fn generate(seed: u64) -> [Challenge; 3] {
    let ordering = |id: &str, puzzle: reasoning::Puzzle| Challenge {
        id: id.into(),
        prompt: puzzle.prompt,
        expected: puzzle.answer,
        rationale: puzzle.explanation,
    };
    let [small, large] = reasoning::generate(seed);
    [
        ordering(EASY, small),
        ordering(HARD, large),
        Challenge {
            id: RUST_ID.into(),
            prompt: format!(
                "{}\nWhat does increment(&[1, 255, 0]) return? Reply only with the vector in Rust debug format, with one space after each comma.",
                include_str!("rust_fixture.rs").replace("\r\n", "\n")
            ),
            expected: "[2, 1]".into(),
            rationale: "checked_add(1) on 255u8 returns None. filter_map skips that entry and keeps 2 and 1.".into(),
        },
    ]
}

impl Mock {
    // Only the public ID and prompt cross this boundary, never the seed or key.
    pub(crate) fn answer(self, id: &str, prompt: &str) -> Result<String, Error> {
        match id {
            EASY | HARD => {
                let answer = reasoning::solve_prompt(prompt).ok_or(Error::InvalidPuzzle)?;
                if self == Self::Regressed && id == HARD {
                    Ok(answer.chars().rev().collect())
                } else {
                    Ok(answer)
                }
            }
            // Scripted responses to the trusted code-reading fixture. No compiler.
            RUST_ID => Ok(match self {
                Self::Baseline => "[2, 1]",
                Self::Regressed => "[2, 0, 1]",
            }
            .into()),
            _ => Err(Error::InvalidPuzzle),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    include!("rust_fixture.rs");

    #[test]
    fn reference_matches_trusted_rust_fixture() {
        let [_, _, rust] = generate(42);
        assert_eq!(rust.expected, format!("{:?}", increment(&[1, 255, 0])));
    }
}
