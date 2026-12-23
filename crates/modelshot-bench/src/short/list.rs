//! Answers of several lines, such as a list of names.
use super::{
    find::announces,
    kind::{Kind, bare, figure, kind, shape, stressed},
    same::option,
    words::{LANGUAGES, PARTINGS, TITLES},
};
use std::borrow::Cow;

/// No answer has a longer list.
const LONG: usize = 200;

/// What stands before an item of a list, or around it.
#[derive(Clone, Copy, PartialEq)]
enum Mark {
    Sign,
    Number(usize),
    Stress,
    None,
}

impl Mark {
    /// Whether the item after this one can have the other mark.
    fn goes_on(self, next: Self) -> bool {
        match (self, next) {
            (Self::Number(one), Self::Number(other)) => other == one + 1,
            _ => self == next,
        }
    }
}

/// The mark and the text of a line, if it can be an item of a short list. "6 ×
/// 7", "Ana: 42", "Step 1" and a sentence are none.
fn item(line: &str) -> Option<(Mark, &str)> {
    let line = line.trim();
    let sign = ["- ", "* ", "+ ", "• "];
    let signed = sign.iter().find_map(|sign| line.strip_prefix(sign));
    let digits = line.trim_start_matches(|c: char| c.is_ascii_digit());
    let number = line[..line.len() - digits.len()].parse().ok();
    let after = [". ", ") "]
        .iter()
        .find_map(|sign| digits.strip_prefix(sign));
    let (mark, text) = match (signed, number.zip(after)) {
        (Some(text), _) => (Mark::Sign, text),
        (_, Some((number, text))) => (Mark::Number(number), text),
        _ if stressed(line) => (Mark::Stress, line.trim_matches(['*', '`'])),
        _ => (Mark::None, line),
    };
    let text = text.trim().trim_end_matches([',', ';', '.']);
    let words = text.split(' ').count();
    let first = text
        .split(|c: char| !c.is_alphabetic() && c != ' ')
        .next()?;
    let title = |word: &str| {
        TITLES.has(word)
            || LANGUAGES
                .iter()
                .any(|l| l.others.has(word) || l.nouns.has(word))
    };
    let small = first.trim().to_lowercase();
    let verb = |word: &str| LANGUAGES.iter().any(|l| l.verbs.has(word));
    // 08:30, 2028-02-29 and 1/2.
    let form = shape(text).is_some();
    let none = text.is_empty()
        || text.contains([':', '=', '|', '?', '!', '<', '>']) && !form
        || text.starts_with(['(', '#', '`'])
        || option(text, true).is_some()
        || small.split(' ').any(|word| title(word) || verb(word))
        || PARTINGS.after(&small).is_some()
        || kind(text) == Kind::Number && (figure(text).is_none() && !form || words > 2)
        || announces(text);
    (!none && words <= 3).then_some((mark, text))
}

/// The items that begin with the first of these lines and go on in the next
/// ones, and how many lines they have.
fn items<'a>(lines: &[&'a str]) -> Option<(Mark, Vec<&'a str>, usize)> {
    let (mut mark, first) = item(lines[0])?;
    let mut found = vec![first];
    let mut end = 1;
    for (at, line) in lines.iter().enumerate().take(2 * LONG).skip(1) {
        if found.len() == LONG {
            break;
        }
        if line.trim().is_empty() && mark != Mark::None && at <= end + 1 {
            continue;
        }
        let Some((next, text)) = item(line) else {
            break;
        };
        let last = found[found.len() - 1];
        let size = |text: &str| text.split(' ').count();
        let same = kind(text) == kind(last) && size(text).abs_diff(size(last)) < 2;
        // "42" and "42 minutes" are one answer.
        let again = figure(text).is_some_and(|text| Some(text) == figure(last));
        if !same || !mark.goes_on(next) || again && text != last {
            break;
        }
        mark = next;
        found.push(text);
        end = at + 1;
    }
    Some((mark, found, end))
}

/// A text with the items of every short list in one line, as in "Ana, Berta,
/// Carla".
pub(super) fn joined(text: &str) -> Cow<'_, str> {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut out = Vec::new();
    let mut at = 0;
    while at < lines.len() {
        let Some((mark, found, size)) = items(&lines[at..]) else {
            out.push(Cow::Borrowed(lines[at]));
            at += 1;
            continue;
        };
        // The same line again is no list.
        if found.iter().all(|text| *text == found[0]) {
            out.extend(lines[at..at + size].iter().copied().map(Cow::Borrowed));
            at += size;
            continue;
        }
        let list = found.join(", ");
        out.push(Cow::Owned(match mark {
            Mark::Sign | Mark::Number(_) => format!("- {list}"),
            Mark::Stress => format!("**{list}**"),
            Mark::None => list,
        }));
        at += size;
    }
    match out.len() == lines.len() {
        true => Cow::Borrowed(text),
        false => Cow::Owned(out.join("\n")),
    }
}

/// Whether the line after an answer gives one more, as "Berta" below "The answer
/// is: Ana" does.
pub(super) fn single(given: &str, next: &str) -> bool {
    let size = |line: &str| {
        let (mark, text) = item(line)?;
        let one = [Mark::None, Mark::Stress].contains(&mark) && !text.contains(',');
        one.then(|| text.split(' ').count())
    };
    size(given).is_some_and(|given| size(next) == Some(given))
}

/// The label of an option at the start of a line, such as the B of "B) Dolphin".
pub(super) fn lettered(line: &str) -> Option<&str> {
    option(bare(line), true).map(|(label, _)| label)
}
