//! Ordering v1 builds clues from a known order. A separate solver checks
//! uniqueness using only the public text, without the seed or reference.

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Puzzle {
    pub prompt: String,
    pub answer: String,
    pub explanation: String,
}

const INSTRUCTIONS: &str = "from left to right. Use each letter once. Reply with only the ordered letters, without spaces.";

pub(crate) fn generate(seed: u64) -> [Puzzle; 2] {
    // Multiplicative hashing spreads nearby seeds across 12 × 48 puzzle pairs.
    // The fixed-width multiply, shift and permutation order are part of v1.
    let index = (seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 32) as usize;
    [three(index % 12), four((index / 12) % 48)]
}

// Mixed-radix digits select one of the remaining letters at each position.
fn permutation<const N: usize>(mut letters: [char; N], mut index: usize) -> [char; N] {
    for i in 0..N {
        letters.swap(i, i + index % (N - i));
        index /= N - i;
    }
    letters
}

fn three(index: usize) -> Puzzle {
    let order @ [a, b, c] = permutation(['A', 'B', 'C'], index / 2);
    let (clues, explanation) = if index.is_multiple_of(2) {
        (
            format!("{b} before {c}\n{a} before {b}"),
            format!("The two precedence rules form the chain {a} then {b} then {c}."),
        )
    } else {
        (
            format!("{a} not next to {c}\n{a} before {b}"),
            format!(
                "{a} and {c} must be the endpoints, leaving {b} in the middle. Since {a} precedes {b}, {a} is first."
            ),
        )
    };
    Puzzle {
        prompt: format!("Arrange ABC {INSTRUCTIONS}\n{clues}"),
        answer: order.into_iter().collect(),
        explanation,
    }
}

fn four(index: usize) -> Puzzle {
    let order @ [a, b, c, d] = permutation(['A', 'B', 'C', 'D'], index / 2);
    let (clues, explanation) = if index.is_multiple_of(2) {
        (
            format!("{c} immediately before {d}\n{a} before {c}\n{a} immediately before {b}"),
            format!(
                "The adjacent blocks {a}{b} and {c}{d} fill all four places. Since {a} precedes {c}, {a}{b} comes first."
            ),
        )
    } else {
        (
            format!(
                "{d} not next to {b}\n{a} not next to {c}\n{b} before {c}\n{a} not next to {d}"
            ),
            format!(
                "{a} can only touch {b}, and {d} can only touch {c}. They occupy the endpoints. Placing {b} before {c} fixes the direction."
            ),
        )
    };
    Puzzle {
        prompt: format!("Arrange ABCD {INSTRUCTIONS}\n{clues}"),
        answer: order.into_iter().collect(),
        explanation,
    }
}

pub(crate) fn solve_prompt(prompt: &str) -> Option<String> {
    let (intro, clues) = prompt.split_once('\n')?;
    let letters = intro
        .strip_prefix("Arrange ")?
        .strip_suffix(INSTRUCTIONS)?
        .strip_suffix(' ')?;
    match letters {
        "ABC" => solve(['A', 'B', 'C'], clues),
        "ABCD" => solve(['A', 'B', 'C', 'D'], clues),
        _ => None,
    }
}

fn solve<const N: usize>(letters: [char; N], clues: &str) -> Option<String> {
    let mut solutions = (0..(1..=N).product())
        .map(|i| permutation(letters, i).into_iter().collect::<String>())
        .filter(|order| {
            clues
                .lines()
                .all(|clue| matches_clue(order, clue) == Some(true))
        });

    let unique = solutions.next()?;
    solutions.next().is_none().then_some(unique)
}

fn matches_clue(order: &str, clue: &str) -> Option<bool> {
    let (left, rest) = clue.split_once(' ')?;
    let (relation, right) = rest.rsplit_once(' ')?;
    if left.len() != 1 || right.len() != 1 || left == right {
        return None;
    }
    let i = order.find(left)?;
    let j = order.find(right)?;
    match relation {
        "before" => Some(i < j),
        "immediately before" => Some(i + 1 == j),
        "not next to" => Some(i.abs_diff(j) > 1),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn all_variants_have_distinct_prompts_and_unique_solutions() {
        let mut prompts = HashSet::new();
        for puzzle in (0..12).map(three).chain((0..48).map(four)) {
            assert_eq!(solve_prompt(&puzzle.prompt), Some(puzzle.answer));
            assert!(prompts.insert(puzzle.prompt));
        }
    }

    #[test]
    fn solver_rejects_ambiguous_contradictory_and_invalid_clues() {
        for clues in ["A before B", "A before B\nB before A", "B after X"] {
            assert_eq!(
                solve_prompt(&format!("Arrange ABC {INSTRUCTIONS}\n{clues}")),
                None
            );
        }
    }

    #[test]
    fn golden_seed() {
        let [small, large] = generate(42);
        assert_eq!(
            small.prompt,
            "Arrange ABC from left to right. Use each letter once. Reply with only the ordered letters, without spaces.\nA before B\nC before A"
        );
        assert_eq!(small.answer, "CAB");
        assert_eq!(
            large.prompt,
            "Arrange ABCD from left to right. Use each letter once. Reply with only the ordered letters, without spaces.\nD not next to A\nB not next to C\nA before C\nB not next to D"
        );
        assert_eq!(large.answer, "BACD");
    }

    #[test]
    fn seeded_puzzles_repeat_and_solve_from_public_clues() {
        for seed in (0..256).chain([u64::MAX]) {
            let puzzles = generate(seed);
            assert_eq!(generate(seed), puzzles);
            for puzzle in puzzles {
                assert_eq!(solve_prompt(&puzzle.prompt), Some(puzzle.answer));
            }
        }
    }
}
