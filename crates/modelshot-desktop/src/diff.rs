//! Line differences between two recorded answers.
//!
//! This is a reading aid for the side by side view. It never feeds scoring,
//! and both answers are always shown in full next to the highlight.
use std::collections::HashSet;

/// Largest table the exact comparison may allocate, in cells.
const EXACT_LIMIT: usize = 1_000_000;

/// For each line of `before` and of `after`, whether it has no counterpart
/// in the longest common subsequence of lines.
pub fn changed_lines(before: &str, after: &str) -> (Vec<bool>, Vec<bool>) {
    let a: Vec<&str> = before.lines().collect();
    let b: Vec<&str> = after.lines().collect();
    if a.len().saturating_mul(b.len()) > EXACT_LIMIT {
        // Very long answers fall back to membership, which ignores order.
        let in_a: HashSet<&str> = a.iter().copied().collect();
        let in_b: HashSet<&str> = b.iter().copied().collect();
        return (
            a.iter().map(|line| !in_b.contains(line)).collect(),
            b.iter().map(|line| !in_a.contains(line)).collect(),
        );
    }
    let width = b.len() + 1;
    let mut table = vec![0_u32; (a.len() + 1) * width];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            table[i * width + j] = if a[i] == b[j] {
                table[(i + 1) * width + j + 1] + 1
            } else {
                table[(i + 1) * width + j].max(table[i * width + j + 1])
            };
        }
    }
    let (mut left, mut right) = (vec![true; a.len()], vec![true; b.len()]);
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        if a[i] == b[j] {
            left[i] = false;
            right[j] = false;
            i += 1;
            j += 1;
        } else if table[(i + 1) * width + j] >= table[i * width + j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }
    (left, right)
}

#[cfg(test)]
mod tests {
    use super::changed_lines;

    #[test]
    fn marks_only_lines_without_a_counterpart() {
        let (a, b) = changed_lines("fn main() {\n    one();\n}", "fn main() {\n    two();\n}");
        assert_eq!(a, [false, true, false]);
        assert_eq!(b, [false, true, false]);
        let (a, b) = changed_lines("same\ntext", "same\ntext");
        assert!(a.iter().chain(&b).all(|changed| !changed));
        let (a, b) = changed_lines("", "added");
        assert!(a.is_empty());
        assert_eq!(b, [true]);
        let (a, b) = changed_lines("x\ny\nz", "y");
        assert_eq!(a, [true, false, true]);
        assert_eq!(b, [false]);
    }

    #[test]
    fn long_answers_use_the_membership_fallback() {
        let before = (0..1100)
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        let after = format!("{before}\nextra");
        let (a, b) = changed_lines(&before, &after);
        assert!(a.iter().all(|changed| !changed));
        assert_eq!(b.iter().filter(|changed| **changed).count(), 1);
        assert!(b[1100]);
    }
}
