//! What an answer is, as far as its form tells.
use super::{
    clean::{BOX, MATH},
    same::{JOINS, chosen, option, repeats, short, unmarked, verdict},
    when::{dated, when},
    words::{HAVE, LANGUAGES, NO},
};
use crate::number::Number;
use std::ops::Range;

/// Marks that Markdown, LaTeX and quotations put around words.
pub(super) const MARKS: [char; 9] = [' ', '*', '_', '`', '"', '\'', BOX[0], BOX[1], MATH];

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Kind {
    Number,
    Letter,
    /// Yes or no.
    Verdict,
    Name,
    /// It begins with a small letter, as "clear from the text" does.
    Word,
}

impl Kind {
    /// Whether it is an answer even in a line without any other word.
    pub(super) fn plain(self) -> bool {
        matches!(self, Self::Number | Self::Letter | Self::Verdict)
    }
}

/// Whether a letter and what stands after it are one word, as in "C'est" and
/// "X-rays".
pub(super) fn joined(after: &str) -> bool {
    let rest = after.strip_prefix(['\'', '-']);
    rest.is_some_and(|rest| rest.starts_with(char::is_alphanumeric))
}

/// Whether the letter before a text is a word, as in "A dolphin", "I think" and
/// "É o golfinho". "E is right" names an option.
pub(super) fn worded(letter: char, after: &str) -> bool {
    let Some(next) = after.strip_prefix(' ') else {
        return joined(after);
    };
    let first = &*first(next);
    let small = next.starts_with(char::is_lowercase);
    match letter {
        'I' | 'À' | 'È' | 'É' | 'Ó' => true,
        'A' => !HAVE.has(first),
        'E' | 'O' | 'U' | 'Y' => small && (!HAVE.has(first) || JOINS.contains(&first)),
        _ => false,
    }
}

pub(super) fn kind(answer: &str) -> Kind {
    let answer = bare(answer);
    let mut letters = chosen(answer).trim_start_matches(['(', '[', '*']).chars();
    let first = letters.next().unwrap_or(' ');
    let after = letters.as_str();
    let next = letters.next().unwrap_or('.');
    match first {
        _ if first.is_numeric() => Kind::Number,
        _ if first.is_uppercase() && worded(first, after) => Kind::Name,
        _ if verdict(answer).is_some() => Kind::Verdict,
        // "a number" is no option, and "a)" is.
        _ if first.is_uppercase() && !next.is_alphanumeric() => Kind::Letter,
        _ if first.is_lowercase() && [')', '.', ',', ':', '*'].contains(&next) => Kind::Letter,
        _ if first.is_lowercase() => Kind::Word,
        _ => Kind::Name,
    }
}

/// A text from its first letter or digit on.
pub(super) fn bare(text: &str) -> &str {
    text.trim_start_matches(|c: char| !c.is_alphanumeric())
}

/// The same with the minus of a number, as in "**-3**". "- 3" has the sign of a
/// list.
pub(super) fn signed(text: &str) -> &str {
    let rest = bare(text);
    let at = text.len() - rest.len();
    let minus = text[..at].ends_with('-') && rest.starts_with(|c: char| c.is_ascii_digit());
    &text[at - usize::from(minus)..]
}

/// Names that are also words, as "dan" is in Spanish and "mia" in Italian.
const NAMES: [&str; 8] = [
    "Chiara", "Claire", "Clara", "Dan", "Les", "Mia", "Nur", "Vera",
];

/// The words of a text, in small letters and with their places. A name keeps
/// its capital, so it is in no list of words.
pub(super) fn words(text: &str) -> Vec<(Range<usize>, String)> {
    let mut found = Vec::new();
    let mut start = None;
    for (at, c) in text.char_indices().chain([(text.len(), '.')]) {
        match (c.is_alphabetic(), start) {
            (true, None) => start = Some(at),
            (false, Some(from)) => {
                let word = &text[from..at];
                // "Les deux" begins with a word.
                let inside = !found.is_empty() || c != ' ';
                // "17:00 EST" has a time zone.
                let zone = ["EST", "IST"].contains(&word)
                    && text[..from]
                        .trim_end()
                        .ends_with(|c: char| c.is_ascii_digit() || c == 'M');
                // "Tom's son" has no Spanish verb.
                let child = word == "son" && text[..from].ends_with("'s ");
                found.push((
                    from..at,
                    match inside && NAMES.contains(&word) || zone {
                        _ if child => "Son".to_owned(),
                        true => word.to_owned(),
                        false => word.to_lowercase(),
                    },
                ));
                start = None;
            }
            _ => {}
        }
    }
    found
}

/// The first word of a text, which can be long.
pub(super) fn first(text: &str) -> String {
    let start = text.find(char::is_alphabetic).unwrap_or(text.len());
    let size = text[start..].find(|c: char| !c.is_alphabetic());
    // The sign after a name tells that it is one.
    let end = size.map_or(text.len(), |size| text.ceil_char_boundary(start + size + 1));
    let word = words(&text[..end]).pop();
    word.map(|(_, word)| word).unwrap_or_default()
}

/// Whether a word begins a condition, as "if" does.
pub(super) fn supposes(word: &str) -> bool {
    LANGUAGES.iter().any(|language| language.ifs.has(word))
}

/// Whether a line as a whole is stressed, as models do with a final answer.
pub(super) fn stressed(line: &str) -> bool {
    ["**", "\u{e002}", "`"].iter().any(|mark| {
        let inside = line.strip_prefix(mark).and_then(|l| l.strip_suffix(mark));
        inside.is_some_and(|inside| !inside.is_empty() && !inside.contains(mark))
    })
}

/// Whether a text can be an answer and nothing else. A sentence cannot, and
/// neither can a numbered step.
pub(super) fn alone(text: &str) -> bool {
    let core = text.trim_matches(|c| MARKS.contains(&c));
    let open = [":", "!", "?", ",", ".."];
    let brief = |part: &str| part.trim().split(' ').count() <= 3;
    let whole = match option(core, true) {
        // "15. April" is no step.
        Some((label, name)) => {
            !label.starts_with(|c: char| c.is_ascii_digit()) || dated(label, name)
        }
        None => core.split(',').all(brief) || stressed(text),
    };
    whole && !open.iter().any(|sign| core.ends_with(sign))
}

/// The number that a text begins with. 6 × 7 has none, because it can explain
/// the answer 42, and neither has 10:40.
pub(super) fn figure(text: &str) -> Option<Number> {
    let text = unmarked(text);
    let text = text.trim_start_matches(|c: char| !c.is_alphanumeric() && c != '-');
    let digit = |c: char| c.is_ascii_digit();
    let end = text.find(|c: char| !digit(c) && !"-.,".contains(c));
    let (number, rest) = text.split_at(end.unwrap_or(text.len()));
    let sum = ['+', '-', '*', '/', '×', '·', '÷', '=', '^'];
    let sum = rest.trim_start().starts_with(sum);
    let time = rest.strip_prefix(':').is_some_and(|r| r.starts_with(digit));
    Number::read(number.trim_end_matches(['.', ','])).filter(|_| !sum && !time)
}

/// The form of a time, a date or a fraction, such as 0:0 for 10:40.
pub(super) fn shape(text: &str) -> Option<String> {
    let digit = |c: char| c.is_ascii_digit();
    let text = text.trim_matches(|c: char| !c.is_alphanumeric());
    if !text.starts_with(digit) || !text.chars().all(|c| digit(c) || ":-/".contains(c)) {
        return None;
    }
    let mut shape: Vec<char> = text
        .chars()
        .map(|c| if digit(c) { '0' } else { c })
        .collect();
    shape.dedup();
    (shape.len() > 1).then(|| shape.into_iter().collect())
}

/// Whether a later answer is another one than the first.
pub(super) fn contradicts(new: &str, given: &str) -> bool {
    differs(new, given) && !repeats(new, given)
}

/// Whether a text has nothing but numbers, as in "60, 2".
pub(super) fn numbers(text: &str) -> bool {
    let core = text.trim_matches(|c| MARKS.contains(&c) || "[](){}.$".contains(c));
    let mut parts = core.split(", ");
    core.contains(", ") && parts.all(|part| Number::read(part).is_some())
}

/// Whether two texts that are not the same can give two answers.
pub(super) fn differs(new: &str, given: &str) -> bool {
    let kind = kind(new);
    kind == self::kind(given)
        && match kind {
            Kind::Number if numbers(new) && numbers(given) => true,
            // "9:15 PM" and "9:25 PM"
            Kind::Number => match when(new).zip(when(given)) {
                Some((new, given)) => new.differs(&given),
                None => match (figure(new), figure(given)) {
                    (Some(new), given) => Some(new) != given,
                    _ => shape(new).is_some_and(|new| Some(new) == shape(given)),
                },
            },
            // "True" says the same as "Yes".
            Kind::Verdict => affirms(new) != affirms(given),
            _ => alone(short(new)),
        }
}

/// Whether the answer to a question is yes.
pub(super) fn affirms(text: &str) -> bool {
    verdict(bare(text)).is_some_and(|word| !NO.has(&word.to_lowercase()))
}
