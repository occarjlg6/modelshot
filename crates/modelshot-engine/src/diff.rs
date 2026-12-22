//! Differences between two recorded answers.
//!
//! This is a reading aid for the side by side view. It never feeds scoring,
//! and the full text of both answers is always one step away.
use std::collections::HashSet;
use std::ops::Range;

/// Largest table an exact comparison may allocate, in cells.
const EXACT_LIMIT: usize = 1_000_000;
/// Below this share of common text two lines are different lines, and
/// marking single words in them would only add noise.
const RELATED: f32 = 0.35;

/// How one line compares with the other answer.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct Line {
    pub changed: bool,
    /// The parts that differ from the line's counterpart, as byte ranges.
    /// Empty when the whole line is new or unrelated.
    pub words: Vec<Range<usize>>,
    /// Where the line and its counterpart begin to be the same up to their
    /// end, as a byte position. A cut line needs it when `words` is empty.
    pub until: usize,
}

#[derive(Default)]
pub struct Diff {
    pub before: Vec<Line>,
    pub after: Vec<Line>,
}

impl Diff {
    /// Whether any line differs. Two answers can also differ only in how
    /// their lines end, which has nothing to tint.
    pub fn visible(&self) -> bool {
        self.before.iter().chain(&self.after).any(|l| l.changed)
    }

    /// Both answers as one text: the lines they share once, and at each
    /// difference first what was there and then what is there now.
    pub fn steps<'a>(&'a self, before: &'a str, after: &'a str) -> Vec<Step<'a>> {
        let (a, b): (Vec<_>, Vec<_>) = (before.lines().collect(), after.lines().collect());
        let gone = |i: usize| Step::Gone(a[i], &self.before[i].words);
        let new = |j: usize| Step::New(b[j], &self.after[j].words);
        let mut steps = Vec::new();
        let (mut i, mut j) = (0, 0);
        while i < a.len() || j < b.len() {
            let start = (i, j);
            while self.before.get(i).is_some_and(|line| line.changed) {
                steps.push(gone(i));
                i += 1;
            }
            while self.after.get(j).is_some_and(|line| line.changed) {
                steps.push(new(j));
                j += 1;
            }
            if start != (i, j) {
                continue;
            }
            if i < a.len() && a.get(i) == b.get(j) {
                steps.push(Step::Same(a[i]));
            } else {
                // Very long answers are compared without the order of their
                // lines, so a line can stand at another place.
                steps.extend((i < a.len()).then(|| gone(i)));
                steps.extend((j < b.len()).then(|| new(j)));
            }
            i += 1;
            j += 1;
        }
        steps
    }
}

/// A line of two answers that are read as one text. The ranges are the parts
/// that differ from the line it replaces or that replaces it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Step<'a> {
    Same(&'a str),
    Gone(&'a str, &'a [Range<usize>]),
    New(&'a str, &'a [Range<usize>]),
}

pub fn compare(before: &str, after: &str) -> Diff {
    let a: Vec<&str> = before.lines().collect();
    let b: Vec<&str> = after.lines().collect();
    let lines = |flags: Vec<bool>, text: &[&str]| {
        flags
            .into_iter()
            .zip(text)
            .map(|(changed, line)| Line {
                changed,
                words: Vec::new(),
                until: if changed { line.len() } else { 0 },
            })
            .collect::<Vec<_>>()
    };
    let Some((left, right)) = unmatched(&a, &b) else {
        // Very long answers fall back to membership, which ignores order.
        let in_a: HashSet<&str> = a.iter().copied().collect();
        let in_b: HashSet<&str> = b.iter().copied().collect();
        return Diff {
            before: lines(a.iter().map(|line| !in_b.contains(line)).collect(), &a),
            after: lines(b.iter().map(|line| !in_a.contains(line)).collect(), &b),
        };
    };
    let mut diff = Diff {
        before: lines(left, &a),
        after: lines(right, &b),
    };
    // Lines between two matches replace one another in order, so the first
    // changed line on one side is read against the first on the other.
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        match (diff.before[i].changed, diff.after[j].changed) {
            (true, true) => {
                (diff.before[i].words, diff.after[j].words) = words(a[i], b[j]);
                let same = tail(a[i], b[j]);
                diff.before[i].until = a[i].len() - same;
                diff.after[j].until = b[j].len() - same;
                i += 1;
                j += 1;
            }
            (true, false) => i += 1,
            (false, true) => j += 1,
            (false, false) => {
                i += 1;
                j += 1;
            }
        }
    }
    diff
}

/// How many bytes at the end of two lines are the same.
fn tail(a: &str, b: &str) -> usize {
    let pairs = a.chars().rev().zip(b.chars().rev());
    let same = pairs.take_while(|(a, b)| a == b);
    same.map(|(c, _)| c.len_utf8()).sum()
}

/// For each item of both lists, whether it is missing from their longest
/// common subsequence. `None` when the table would be too large.
fn unmatched(a: &[&str], b: &[&str]) -> Option<(Vec<bool>, Vec<bool>)> {
    if a.len().saturating_mul(b.len()) > EXACT_LIMIT {
        return None;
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
    Some((left, right))
}

/// Split a line into words, runs of spaces and single symbols.
fn tokens(line: &str) -> Vec<&str> {
    let kind = |c: char| {
        if c.is_alphanumeric() || c == '_' {
            0
        } else if c.is_whitespace() {
            1
        } else {
            2
        }
    };
    let mut found = Vec::new();
    let mut start = 0;
    let mut previous = None;
    for (at, c) in line.char_indices() {
        let now = kind(c);
        if previous.is_some_and(|last| last != now || now == 2) {
            found.push(&line[start..at]);
            start = at;
        }
        previous = Some(now);
    }
    if start < line.len() {
        found.push(&line[start..]);
    }
    found
}

/// The parts of two related lines that differ.
fn words(before: &str, after: &str) -> (Vec<Range<usize>>, Vec<Range<usize>>) {
    let (a, b) = (tokens(before), tokens(after));
    let Some((left, right)) = unmatched(&a, &b) else {
        return Default::default();
    };
    let common: usize = a
        .iter()
        .zip(&left)
        .filter(|(token, changed)| !**changed && !token.trim().is_empty())
        .map(|(token, _)| token.len())
        .sum();
    let longest = before.trim().len().max(after.trim().len()).max(1);
    if (common as f32) < RELATED * longest as f32 {
        return Default::default();
    }
    (ranges(&a, &left), ranges(&b, &right))
}

/// Join neighboring changes, including the spaces between them, so a changed
/// phrase reads as one highlight.
fn ranges(tokens: &[&str], changed: &[bool]) -> Vec<Range<usize>> {
    let mut found: Vec<Range<usize>> = Vec::new();
    let mut at = 0;
    let mut gap_is_space = true;
    for (token, changed) in tokens.iter().zip(changed) {
        let end = at + token.len();
        if *changed {
            match found.last_mut() {
                Some(last) if gap_is_space => last.end = end,
                _ => found.push(at..end),
            }
            gap_is_space = true;
        } else if !token.trim().is_empty() {
            gap_is_space = false;
        }
        at = end;
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flags(lines: &[Line]) -> Vec<bool> {
        lines.iter().map(|line| line.changed).collect()
    }

    #[test]
    fn marks_only_lines_without_a_counterpart() {
        let d = compare("fn main() {\n    one();\n}", "fn main() {\n    two();\n}");
        assert_eq!(flags(&d.before), [false, true, false]);
        assert_eq!(flags(&d.after), [false, true, false]);
        let d = compare("same\ntext", "same\ntext");
        assert!(d.before.iter().chain(&d.after).all(|line| !line.changed));
        let d = compare("", "added");
        assert!(d.before.is_empty());
        assert_eq!(flags(&d.after), [true]);
        let d = compare("x\ny\nz", "y");
        assert_eq!(flags(&d.before), [true, false, true]);
        assert_eq!(flags(&d.after), [false]);
    }

    /// The steps as `diff` writes them.
    fn written(before: &str, after: &str) -> Vec<String> {
        compare(before, after)
            .steps(before, after)
            .into_iter()
            .map(|step| match step {
                Step::Same(line) => format!(" {line}"),
                Step::Gone(line, _) => format!("-{line}"),
                Step::New(line, _) => format!("+{line}"),
            })
            .collect()
    }

    #[test]
    fn two_answers_read_as_one_text() {
        assert_eq!(
            written("one\ntwo\nthree\nfour", "one\n2\nthree\nfour\nfive"),
            [" one", "-two", "+2", " three", " four", "+five"]
        );
        assert_eq!(written("", "new"), ["+new"]);
        assert_eq!(written("old\nstays", "stays"), ["-old", " stays"]);
        // Too long for an exact comparison: a line that moved is told, and
        // no line of either answer is lost.
        let long: Vec<_> = (0..1100).map(|i| i.to_string()).collect();
        let mut other = long.clone();
        other.swap(3, 7);
        other.push("extra".into());
        let steps = written(&long.join("\n"), &other.join("\n"));
        let side = |sign| -> Vec<_> {
            let of = |s: &String| {
                s.strip_prefix(sign)
                    .or(s.strip_prefix(' '))
                    .map(str::to_owned)
            };
            steps.iter().filter_map(of).collect()
        };
        assert_eq!(side('-'), long);
        assert_eq!(side('+'), other);
    }

    #[test]
    fn long_answers_use_the_membership_fallback() {
        let before = (0..1100)
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        let after = format!("{before}\nextra");
        let d = compare(&before, &after);
        assert!(d.before.iter().all(|line| !line.changed));
        assert_eq!(d.after.iter().filter(|line| line.changed).count(), 1);
        assert!(d.after[1100].changed);
    }

    #[test]
    fn related_lines_mark_words_and_unrelated_lines_stay_whole() {
        let (before, after) = ("let total = items.len();", "let total = items.len() + 1;");
        let d = compare(before, after);
        assert!(d.before[0].words.is_empty());
        let marked: Vec<_> = d.after[0].words.iter().map(|r| &after[r.clone()]).collect();
        assert_eq!(marked, [" + 1"]);
        let (before, after) = ("answer: 14 minutes", "answer: 41 minutes");
        let d = compare(before, after);
        assert_eq!(d.before[0].words, vec![8..10]);
        assert_eq!(d.after[0].words, vec![8..10]);
        let d = compare("the quick brown fox", "[]");
        assert!(d.before[0].changed && d.before[0].words.is_empty());
        // Extra words of the other answer are where this one has none.
        let d = compare("one three", "one two three");
        assert!(d.before[0].words.is_empty());
        assert_eq!((d.before[0].until, d.after[0].until), (3, 7));
        // Ranges always fall on character boundaries.
        let (before, after) = ("café está listo", "café está lista ✓");
        let d = compare(before, after);
        for (text, line) in [(before, &d.before[0]), (after, &d.after[0])] {
            assert!(line.words.iter().all(|r| text.get(r.clone()).is_some()));
        }
    }
}
