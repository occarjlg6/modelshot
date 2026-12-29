//! Derived explanations only. The original rubric and points remain authoritative.
//!
//! A question asks for an answer in one form. The grade needs both, and this
//! module tells them apart: whether the content is right, and whether the form
//! is the one that was asked for. It finds the answer of a reply without the
//! reference and compares the two afterwards. What it cannot tell stays open.
use super::{ExecutionStatus, Grade, Method, Observation, Status, fenced_body};
use crate::bench::{
    Rubric, Task, json_object,
    number::Number,
    short::{Reading, read, retracted, unexplained},
};
use serde::Serialize;
use serde_json::{Map, Value};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Diagnostic {
    pub content: Option<bool>,
    pub format: Option<bool>,
    /// What was read as the answer of a reply that holds more than that.
    pub answer: Option<String>,
    pub reason: &'static str,
}

impl Diagnostic {
    /// Whether only the form cost the points.
    pub fn format_only(&self) -> bool {
        (self.content, self.format) == (Some(true), Some(false))
    }

    /// Whether the form of the answer is known and the reply still has no clear
    /// one: it gives several that differ, takes one back or gives none.
    pub fn unclear(&self) -> bool {
        self.content.is_none() && self.format.is_some()
    }

    pub fn label(&self) -> String {
        let word = |v| match v {
            Some(true) => "match",
            Some(false) => "mismatch",
            None => "unverified",
        };
        let content = match self.unclear() {
            true => "unclear",
            false => word(self.content),
        };
        let mut text = format!("Content {content} · Format {}", word(self.format));
        if let Some(answer) = &self.answer {
            text += &format!(" · Read as {answer:?}");
        }
        format!("{text} · {}", self.reason)
    }
}

/// The form that a question asks for.
#[derive(Debug, PartialEq)]
enum Asked {
    Integer,
    SixDigits,
    /// A vector of integers as Rust prints it.
    Vector,
    /// These letters in the right order, with nothing between them.
    Letters(Vec<u8>),
    /// Only the author of the question knows.
    Text,
}

/// An answer by its value, whatever its form.
#[derive(Debug, PartialEq)]
enum Given {
    Number(Number),
    Vector(Vec<i64>),
    Letters(String),
}

/// What a line of a reply gives.
struct Found {
    given: Given,
    text: String,
    how: How,
}

/// How a line gives an answer. The surest way comes first.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum How {
    Stated,
    /// With other signs, as in "NM O EJ" for NMOEJ and "40, 54" for [40, 54].
    Loose,
    /// It can be on the way to the answer, as in "9 × 14 = 126" and "Vault: 48"
    /// when the answer has six digits.
    Step,
}

impl Asked {
    fn of(task: &Task) -> Self {
        let asked = match task.skill.as_str() {
            "integer-reasoning" | "inventory-flow" => Self::Integer,
            "two-hop-retrieval" => Self::SixDigits,
            "rust-iterators" => Self::Vector,
            // The question lists the letters. The reference is one order of them.
            "precedence" => Self::Letters(sorted(&task.reference)),
            _ => Self::Text,
        };
        // Another benchmark can give its skill the same name.
        match asked.followed(&task.reference) {
            Some(true) => asked,
            _ => Self::Text,
        }
    }

    /// Whether a whole reply has the form that was asked for.
    fn followed(&self, reply: &str) -> Option<bool> {
        let digits = |text: &str| text.bytes().all(|b| b.is_ascii_digit());
        Some(match self {
            Self::Integer => {
                let value = reply.strip_prefix('-').unwrap_or(reply);
                reply == "0" || digits(value) && !value.is_empty() && !value.starts_with('0')
            }
            Self::SixDigits => reply.len() == 6 && digits(reply),
            Self::Vector => vector(reply).is_some_and(|v| reply == format!("{v:?}")),
            Self::Letters(listed) => {
                let capital = reply.bytes().all(|b| b.is_ascii_uppercase());
                capital && !reply.is_empty() && sorted(reply) == *listed
            }
            Self::Text => return None,
        })
    }

    /// The value of a text that is one answer and nothing else.
    fn value(&self, text: &str) -> Option<Given> {
        let text = bare(text);
        match self {
            Self::Integer | Self::SixDigits => {
                // "- 42" can be an item of a list.
                if text.starts_with("- ") {
                    return None;
                }
                // "243.776" and "243_776" group the digits of an access number.
                let halves = text.split_once(['.', '_']);
                let halves = halves.filter(|(a, b)| (a.len(), b.len()) == (3, 3));
                let number = match halves {
                    Some((a, b)) if *self == Self::SixDigits => Number::read(&format!("{a}{b}")),
                    // The questions count units and pairs.
                    _ => ["", " units", " unit", " lost units", " units lost"]
                        .into_iter()
                        .chain([
                            " units were lost",
                            " units of lost demand",
                            " pairs",
                            " pair",
                        ])
                        .find_map(|unit| Number::read(text.strip_suffix(unit)?)),
                };
                number.map(Given::Number)
            }
            Self::Vector => vector(text).map(Given::Vector),
            Self::Letters(listed) => letters(text, listed).map(Given::Letters),
            Self::Text => None,
        }
    }

    /// The value of a text with other signs than the question asked for, when it
    /// can still be read in one way only: every listed letter once, as in "NM O
    /// EJ", or the numbers of a vector, as in "40, 54".
    fn loose(&self, text: &str) -> Option<Given> {
        let text = text.replace(" and ", " ");
        match self {
            Self::Letters(listed) => {
                let text = text.replace("->", " ").replace("=>", " ");
                let sign = |c: char| c.is_whitespace() || ",;.|/·-–—→⇒<*_`'\"()[]{}".contains(c);
                let word = text.replace(sign, "").to_uppercase();
                (sorted(&word) == *listed).then_some(Given::Letters(word))
            }
            Self::Vector => {
                let text = text.trim_end_matches(';').trim_start_matches('&');
                let text = text.strip_prefix("Vec").unwrap_or(text).trim();
                let inner = match text.strip_prefix(['[', '(', '{']) {
                    Some(rest) => rest.strip_suffix([']', ')', '}'])?,
                    None => text,
                };
                let parts = inner.split(|c: char| c.is_whitespace() || ",;".contains(c));
                let numbers = parts.filter(|part| !part.is_empty()).map(str::parse);
                let numbers: Vec<i64> = numbers.collect::<Result<_, _>>().ok()?;
                // One number alone can also be a sum or a count.
                let vector = numbers.len() > 1 || text.starts_with('[');
                vector.then_some(Given::Vector(numbers))
            }
            Self::Integer | Self::SixDigits | Self::Text => None,
        }
    }

    /// What a line gives as a whole or at its end, as in "The median is 42."
    /// Only the last line of a reply has a conclusion in every form.
    fn found(&self, line: &str, last: bool) -> Option<Found> {
        let Reading::Answer { text, .. } = read(line) else {
            return None;
        };
        // "A common wrong answer is 43."
        let at = line.rfind(&*text);
        if at.is_some_and(|at| dismissed(&line[..at])) {
            return None;
        }
        // The reader knows words that are letters here, as in "It is DA C B."
        let letters = matches!(self, Self::Letters(_));
        let line = letters.then(|| line.replace(['*', '`'], ""));
        [Some(text), line]
            .into_iter()
            .flatten()
            .filter_map(|text| self.said(&spaced(&text), last))
            .min_by_key(|found| found.how)
    }

    /// The surest answer of a text. Of equal ones the whole text comes first,
    /// and then the shortest end.
    fn said(&self, text: &str, last: bool) -> Option<Found> {
        let ends = concluded(text, last).into_iter();
        let ends = ends.filter_map(|(end, step)| self.one(end, step, last));
        // "42 is the median."
        let named = text.split_once(" is the ");
        let named = named.filter(|(_, name)| last && plain(name));
        let named = named.and_then(|(value, _)| self.one(value, false, true));
        let whole = self.one(text, false, true);
        whole
            .into_iter()
            .chain(ends)
            .chain(named)
            .min_by_key(|found| found.how)
    }

    fn one(&self, text: &str, step: bool, loose: bool) -> Option<Found> {
        let value = self.value(text);
        let (whole, step) = match (self, &value) {
            // No step on the way has six digits.
            (Self::SixDigits, _) => {
                let digits = text.bytes().filter(u8::is_ascii_digit);
                (digits.count() == 6, false)
            }
            (Self::Letters(listed), Some(Given::Letters(word))) => (sorted(word) == *listed, step),
            _ => (true, step),
        };
        let (given, how) = match value {
            Some(given) if whole && !step => (given, How::Stated),
            Some(given) if whole => (given, How::Step),
            // What looks like a reason can be letters too, as in "DAC, ME".
            value => match loose
                .then(|| self.loose(text).or_else(|| self.loose(bare(text))))
                .flatten()
            {
                Some(given) => (given, How::Loose),
                None => (value?, How::Step),
            },
        };
        let text = text.to_owned();
        Some(Found { given, text, how })
    }

    /// Whether a text names more than one answer, as "42 or 43" does.
    fn several(&self, text: &str) -> bool {
        [" or ", " and ", "/", ";"].iter().any(|join| {
            let parts: Vec<_> = text.split(join).map(|part| self.value(part)).collect();
            parts.len() > 1 && parts.iter().all(Option::is_some)
        })
    }
}

/// An answer without the signs around it and the reason or note after it.
fn bare(text: &str) -> &str {
    let text = unexplained(text).trim_end_matches(['.', ',', ' ']);
    // "42 (the median)" and "42 (6 × 7)", but not "42 (or 43)" and "42 (not
    // certain)".
    let text = match text.split_once(" (") {
        Some((value, note)) if note.ends_with(')') && (plain(note) || worked(note)) => value,
        _ => text,
    };
    text.trim_matches(['"', '\'', '(', ')'])
}

/// "x=42" with the spaces that other equations have.
fn spaced(text: &str) -> String {
    let mut spaced = String::new();
    let mut rest = text;
    while let Some((left, right)) = rest.split_once('=') {
        let ends = left.ends_with(|c: char| c.is_alphanumeric() || c == ')');
        let goes_on = right.starts_with(|c: char| c.is_alphanumeric() || c == '-');
        spaced.push_str(left);
        spaced.push_str(if ends && goes_on { " = " } else { "=" });
        rest = right;
    }
    spaced + rest
}

fn sorted(text: &str) -> Vec<u8> {
    let mut letters = text.as_bytes().to_vec();
    letters.sort_unstable();
    letters
}

fn vector(text: &str) -> Option<Vec<i64>> {
    serde_json::from_str(text.strip_prefix("vec!").unwrap_or(text)).ok()
}

/// A word of capital letters, or single letters with one sign between them.
/// The listed letters can also be small ones.
fn letters(text: &str, listed: &[u8]) -> Option<String> {
    let apart = ["→", "->", "<", ",", "-", " "]
        .into_iter()
        .find(|sign| text.contains(sign));
    let word = match apart {
        None => text.to_owned(),
        Some(sign) => {
            let parts: Vec<_> = text.split(sign).map(str::trim).collect();
            parts
                .iter()
                .all(|part| part.len() == 1)
                .then(|| parts.concat())?
        }
    };
    let capital = word.to_ascii_uppercase();
    let known = word == capital || sorted(&capital) == listed;
    (word.len() > 1 && known && capital.bytes().all(|b| b.is_ascii_uppercase())).then_some(capital)
}

/// Words that leave an answer open.
const DOUBTS: [&str; 7] = ["no", "cannot", "can't", "if", "unless", "would", "or"];

/// Whether a text has one of these words, in any case.
fn says(text: &str, words: &[&str]) -> bool {
    text.split(|c: char| !c.is_alphabetic() && c != '\'')
        .any(|word| words.contains(&&*word.to_lowercase()))
}

/// Whether a remark leaves an answer as it is.
fn plain(note: &str) -> bool {
    let another = |c: char| c.is_ascii_digit() || c == '[';
    !note.contains(another) && !denied(note) && !says(note, &DOUBTS)
}

/// Whether a remark is a calculation, as in "8 (since 126 / 9 = 14)".
fn worked(note: &str) -> bool {
    let left = note.rsplit_once('=').map_or(note, |(left, _)| left);
    calculated(left) == Some(true) && !denied(note) && !says(note, &DOUBTS)
}

/// Whether the words before an answer say that it is none, or only a guess.
fn denied(before: &str) -> bool {
    const WORDS: [&str; 16] = [
        "guess",
        "whether",
        "maybe",
        "perhaps",
        "possibly",
        "might",
        "could",
        "doubt",
        "not",
        "never",
        "isn't",
        "wrong",
        "incorrect",
        "invalid",
        "instead",
        "input",
    ];
    says(before, &WORDS)
}

/// Whether the words after an answer take it back or name another one.
fn taken_back(after: &str) -> bool {
    let next = after.split_whitespace().next();
    if next.is_some_and(|word| ["or", "unless"].contains(&word)) {
        return true;
    }
    const WORDS: [&str; 9] = [
        "wait",
        "actually",
        "correction",
        "sorry",
        "oops",
        "mistake",
        "instead",
        "unsure",
        "uncertain",
    ];
    let open = ["not sure", "not certain"]
        .iter()
        .any(|words| after.contains(words));
    // "The answer is: I do not know."
    let none = match read(after) {
        Reading::Answer {
            text, announced, ..
        } => announced && denied(unexplained(&text)),
        _ => false,
    };
    open || none || says(after, &WORDS) || retracted(after)
}

/// Whether the text after an object has another answer, as in "**Final answer:**
/// 99" and "but the units should be 40".
fn corrected(object: &Map<String, Value>, after: &str) -> bool {
    let values = || {
        object
            .values()
            .filter_map(|value| Number::read(&value.to_string()))
    };
    if let Reading::Answer {
        text,
        announced: true,
        ..
    } = read(after)
        && Number::read(&text).is_some_and(|new| values().all(|known| known != new))
    {
        return true;
    }
    const LINKS: [&str; 8] = ["is", "are", "be", "should", "must", "would", "=", ""];
    // From the last word to the first, with the next one that says something.
    let mut next = None;
    after.split_whitespace().rev().any(|word| {
        let word = word.trim_matches(|c: char| c != '=' && c != '-' && !c.is_alphanumeric());
        let known = object.get(&*word.to_lowercase()).and_then(Value::as_i64);
        let new = next.and_then(|word: &str| word.parse::<i64>().ok());
        if !LINKS.contains(&word) {
            next = Some(word);
        }
        known.zip(new).is_some_and(|(known, new)| known != new)
    })
}

/// Whether the text before an answer says that it is none, or only supposes it.
/// A finished sentence is about something else, and so is a reason before a
/// comma, as in "The member is not known, so:".
fn dismissed(before: &str) -> bool {
    const ENDS: [char; 5] = [',', ';', '.', '!', '?'];
    let said = before.trim_end_matches(|c: char| !c.is_alphanumeric());
    let signs = &before[said.len()..];
    let sentence = said.rsplit(['\n', '.', '!', '?']).next();
    let sentence = sentence.unwrap_or_default();
    // "250 is not included" in the line above is a step on the way. "The answer
    // is not" goes on.
    let last = sentence.split_whitespace().next_back().unwrap_or_default();
    let open = ["is", "are", "be", "was", "not"].contains(&last);
    let goes_on = signs.contains(':') || !signs.contains('\n') || open;
    let first = sentence.split_whitespace().next().unwrap_or_default();
    let supposed = ["if", "unless"].contains(&&*first.to_lowercase());
    let clause = sentence.rsplit([',', ';']).next().unwrap_or_default();
    goes_on && !signs.contains(ENDS) && (supposed || denied(clause))
}

/// Whether the left side of an equation is a calculation, as in "9 × 14 = 126",
/// or a name, as in "x = 5". "9x = 18" and "-11 = -12" give nothing.
fn calculated(left: &str) -> Option<bool> {
    let left = left.rsplit([',', ';', ':', '=']).next()?.trim();
    let one = |word: &str| word.chars().count() == 1 && word.contains(char::is_alphabetic);
    let word = |word: &str| !one(word) && word.chars().all(char::is_alphabetic);
    let mut words = left.split_whitespace().rev();
    // "gives x = 5" and "3 x = 15"
    let last = words.next()?;
    if one(last) && words.next().is_none_or(word) {
        return Some(false);
    }
    let signs: Vec<char> = format!("  {left}  ").chars().collect();
    let letter = |c: char| c.is_alphabetic();
    // The x of "9x + 4" and not the a of "a total".
    let unknown = signs.windows(4).any(|near| {
        let single = letter(near[1]) && !letter(near[0]) && !letter(near[2]);
        single && !(near[2] == ' ' && letter(near[3]))
    });
    let sum = left.contains(|c| "+*/×·÷^√(".contains(c))
        || signs.windows(3).any(|near| {
            let digit = |c: char| c.is_ascii_digit();
            near[1] == '-'
                && (digit(near[0]) || near[0] == ' ')
                && (digit(near[2]) || near[2] == ' ')
        });
    (!unknown && Number::read(left).is_none()).then_some(sum)
}

/// What the last sentence of a line can say that something is, as in "The
/// median is 42.", and whether that is only a step on the way. The shortest
/// text comes first.
fn concluded(line: &str, last: bool) -> Vec<(&str, bool)> {
    let line = line.trim();
    let (_, sentence) = line.rsplit_once(". ").unwrap_or(("", line));
    // "x = 16, because 9 × 14 + 15 = 141"
    let said = unexplained(sentence);
    let (_, reason) = sentence.split_once(said).unwrap_or_default();
    let found = match says(reason, &["so", "therefore", "thus", "hence"]) {
        true => Vec::new(),
        false => linked(said, last),
    };
    match found.is_empty() {
        true => linked(sentence, last),
        false => found,
    }
}

/// What stands after the words of a sentence that give a value. Nothing is read
/// from a sentence with a doubt.
fn linked(sentence: &str, last: bool) -> Vec<(&str, bool)> {
    const LINKS: [&str; 12] = [
        " is ", "'s ", " are ", " be ", " gives ", " prints ", " equals ", " number ", ": ", " = ",
        " → ", " -> ",
    ];
    // "Opening stock: 34" and "Step 1: 42"
    const EARLIER: [&str; 8] = [
        "initial", "original", "opening", "starting", "before", "given", "first", "step",
    ];
    // "Median: 42" names what was asked for. "Kept: [40, 54]" does not.
    const NAMES: [&str; 16] = [
        "answer", "result", "output", "solution", "value", "final", "x", "median", "total",
        "count", "pairs", "lost", "demand", "order", "ordering", "number",
    ];
    let links = LINKS
        .iter()
        .filter_map(|link| Some((sentence.rfind(link)?, *link)));
    let mut links: Vec<_> = links.collect();
    links.sort_unstable_by(|one, other| other.cmp(one));
    let found = links.into_iter().filter_map(|(at, link)| {
        let (before, after) = (&sentence[..at], &sentence[at + link.len()..]);
        let step = match link {
            " = " => calculated(before)?,
            // Above other lines, "take(2) gives [40, 54]" is no conclusion.
            " gives " | ": " => !last && !says(before, &NAMES),
            _ => false,
        };
        let clear = !denied(before) && !says(before, &DOUBTS);
        clear.then_some((after, step || says(before, &EARLIER)))
    });
    found.collect()
}

/// The JSON objects of a text with their places, each one whole. An object
/// inside another one is a part of it.
fn objects(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut from = 0;
    std::iter::from_fn(move || {
        loop {
            let at = from + text[from..].find('{')?;
            // A map and not any value, because its depth has a limit.
            let mut found =
                serde_json::Deserializer::from_str(&text[at..]).into_iter::<Map<String, Value>>();
            if let Some(Ok(_)) = found.next() {
                from = at + found.byte_offset();
                return Some((at, &text[at..from]));
            }
            from = at + 1;
        }
    })
}

/// The text after the notes that some models write before they answer.
fn spoken(raw: &str) -> &str {
    raw.rsplit_once("</think>").map_or(raw, |(_, text)| text)
}

/// A finding with what was read, without a final period and cut to a length that
/// fits in a line.
fn finding(
    content: Option<bool>,
    format: Option<bool>,
    answer: Option<&str>,
    reason: &'static str,
) -> Diagnostic {
    const LONG: usize = 160;
    let answer = answer.map(|text| {
        // The reader leaves the sign of a list before its items.
        let text = text.trim().trim_start_matches("- ");
        let text = text.strip_suffix('.').unwrap_or(text);
        let short: String = text.chars().take(LONG).collect();
        let cut = short.len() < text.len();
        short + if cut { "…" } else { "" }
    });
    Diagnostic {
        content,
        format,
        answer,
        reason,
    }
}

const COMPARED: &str = "Compared the final answer without the text and the marks around it.";
const SEVERAL: &str = "The response gives several answers that differ.";
const NONE: &str = "No final answer was found.";
const NO_OBJECT: &str = "No JSON object with the requested keys was found.";

/// A second look at an answer that has to equal the reference.
fn exact(raw: &str, task: &Task) -> Diagnostic {
    let reference = &task.reference;
    if raw == reference {
        return finding(Some(true), Some(true), None, "Exact answer.");
    }
    let wrappers = ["json", "text", "plaintext", "rust", "rs", "txt"];
    let body = fenced_body(raw, &wrappers).unwrap_or(raw);
    if body.trim() == reference {
        let reason = "Only outer whitespace or a code fence differs.";
        return finding(Some(true), Some(false), None, reason);
    }
    let asked = Asked::of(task);
    let format = asked.followed(raw);
    if format == Some(true) {
        let reason = "The response has the requested format and another value.";
        return finding(Some(false), format, None, reason);
    }
    // Nothing but the answer, with a part of it on each line.
    let whole = spoken(body).trim();
    let parts = whole.lines().all(|line| asked.loose(line).is_none());
    if let Some(given) = asked.loose(whole).filter(|_| parts) {
        let text = whole.split_whitespace().collect::<Vec<_>>().join(" ");
        let right = Some(given) == asked.value(reference);
        return finding(Some(right), format, Some(&text), COMPARED);
    }
    let reading = read(raw);
    let (text, announced) = match &reading {
        Reading::Answer {
            text, announced, ..
        } => (text.as_str(), *announced),
        Reading::Several(answers) => return finding(None, format, Some(answers), SEVERAL),
        Reading::None => return finding(None, format, None, NONE),
    };
    let all = spoken(raw).trim();
    let (before, last) = all.split_at(all.rfind('\n').map_or(0, |at| at + 1));
    // "The answer is not", and the value after it or in the line below.
    let dismissed = dismissed(before) || all.rfind(text).is_some_and(|at| dismissed(&all[..at]));
    if dismissed || text.ends_with('?') {
        return finding(None, format, None, NONE);
    }
    if asked == Asked::Text {
        // An exact reference can be a version, a code or literal output.
        // The reader can leave the final period of an answer sentence and the
        // quotes around the answer.
        let bare = text.strip_suffix('.').unwrap_or(text);
        let inside = bare.strip_prefix('"').and_then(|t| t.strip_suffix('"'));
        if text == reference || bare == reference || inside == Some(reference.as_str()) {
            return finding(Some(true), Some(false), Some(text), COMPARED);
        }
        let reason = "Exact comparison failed. Content and format cannot be isolated reliably.";
        return finding(None, None, None, reason);
    }
    if asked.several(text) {
        return finding(None, format, Some(text), SEVERAL);
    }
    // Without words such as "the answer is", the answer can stand at the start
    // and at the end. The two have to agree.
    let first = all.split('\n').next().unwrap_or_default();
    let first = first.split_inclusive(". ").next().unwrap_or_default();
    let above = before.len();
    let end = |line: &str| announced || last.contains(line);
    let at = if end(text) { all.rfind(text) } else { Some(0) };
    let mut places = vec![(text, at.unwrap_or(above))];
    let clear = asked.one(text, false, false);
    let clear = clear.is_some_and(|found| found.how == How::Stated);
    if !announced && !clear {
        places.insert(0, (first, 0));
    }
    if !announced || !clear {
        places.push((last, above));
    }
    let mut found: Vec<_> = places
        .into_iter()
        .filter_map(|(line, at)| {
            let end = end(line);
            // A step above other lines leads to an answer and is none.
            let found = asked.found(line, end)?;
            (end || found.how != How::Step).then_some((found, at))
        })
        .collect();
    let surest = found.iter().map(|(found, _)| found.how).min();
    found.retain(|(found, _)| Some(found.how) == surest);
    let Some((answer, at)) = found.last() else {
        return finding(None, format, None, NONE);
    };
    let differs = |found: &Found| found.given != answer.given && found.how != How::Step;
    if let Some((other, _)) = found.iter().find(|(found, _)| differs(found)) {
        let both = format!("{} … {}", other.text, answer.text);
        return finding(None, format, Some(&both), SEVERAL);
    }
    let value = bare(&answer.text);
    let after = all[*at..].split_once(value).map_or("", |(_, after)| after);
    if (!announced || answer.how == How::Loose) && taken_back(after) {
        return finding(None, format, Some(&answer.text), SEVERAL);
    }
    let right = Some(&answer.given) == asked.value(reference).as_ref();
    finding(Some(right), format, Some(&answer.text), COMPARED)
}

/// A second look at an answer that has to be a JSON object.
fn object(raw: &str, reference: &str) -> Option<Diagnostic> {
    let expected = json_object(reference)?;
    let right = |found: &Map<String, Value>| expected.iter().all(|(k, v)| found.get(k) == Some(v));
    let reason = "Compared required field values separately from the top-level keys and wrapper.";
    if let Some(whole) = json_object(raw) {
        let shape = whole.keys().eq(expected.keys());
        return Some(finding(Some(right(&whole)), Some(shape), None, reason));
    }
    let text = spoken(raw);
    let mut found: Vec<_> = objects(text)
        .filter_map(|(at, object)| Some((at, object, json_object(object)?)))
        .collect();
    // The question names the keys. An object without them is a step on the way.
    let whole = |object: &Map<String, Value>| expected.keys().all(|key| object.contains_key(key));
    if found.len() > 1 {
        found.retain(|(_, _, object)| whole(object));
    }
    let Some((at, answer, last)) = found.last() else {
        return Some(finding(None, Some(false), None, NO_OBJECT));
    };
    let same = |object: &Map<String, Value>| expected.keys().all(|k| object.get(k) == last.get(k));
    let after = &text[at + answer.len()..];
    let one = found.iter().all(|(_, _, object)| same(object));
    if !one || taken_back(after) || corrected(last, after) {
        return Some(finding(None, Some(false), None, SEVERAL));
    }
    if dismissed(&text[..*at]) {
        return Some(finding(None, Some(false), None, NO_OBJECT));
    }
    // Nothing but the wrapper was left out.
    let wrapped = fenced_body(raw, &["json"]).is_some() || text.trim() == *answer;
    let shown = (!wrapped).then(|| Value::Object(last.clone()).to_string());
    let content = Some(right(last));
    Some(finding(content, Some(false), shown.as_deref(), reason))
}

impl Observation {
    /// What a second look finds at a complete answer that a rule graded.
    pub fn diagnostic(&self, task: &Task, method: Option<Method>) -> Option<Diagnostic> {
        if self.response.status != Status::Complete
            || !matches!(task.rubric, Rubric::Exact | Rubric::JsonFields)
            || self.effective(task, method)?.method != Method::Deterministic
        {
            return None;
        }
        let raw = self.response.raw.as_deref()?;
        match task.rubric {
            Rubric::JsonFields => object(raw, &task.reference),
            _ => Some(exact(raw, task)),
        }
    }

    /// Why this answer has no score under `grade`. The grader records one
    /// sentence for every program that was not run. The recorded execution
    /// tells a permission that was not given from a sandbox that is missing. For
    /// a question that was not sent it names only two of the possible reasons.
    pub fn unscored<'a>(&self, grade: &'a Grade) -> Option<&'a str> {
        let recorded = grade.unscored.as_deref()?;
        Some(match self.execution.as_ref().map(|e| e.status) {
            Some(ExecutionStatus::Disabled) => {
                "Running code was not allowed for this run, so this program was saved and not run."
            }
            Some(ExecutionStatus::Unavailable) => {
                "The sandbox was not available or failed, so this program has no score. The diagnostics say why."
            }
            _ if self.response.status == Status::NotSent => Status::NotSent.label(),
            _ => recorded,
        })
    }

    /// The second look at an answer that lost points.
    pub fn missed(&self, task: &Task, method: Option<Method>) -> Option<Diagnostic> {
        (self.original.passed() == Some(false))
            .then(|| self.diagnostic(task, method))
            .flatten()
    }

    pub fn format_only(&self, task: &Task, method: Option<Method>) -> bool {
        self.missed(task, method).is_some_and(|d| d.format_only())
    }
}
