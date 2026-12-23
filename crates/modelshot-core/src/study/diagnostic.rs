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
    short::{Reading, read},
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
        let text = text.trim();
        let text = text.strip_suffix('.').unwrap_or(text).trim_end();
        // "42 (the median)", but not "42 (or 43)" and "42 (not certain)".
        let text = match text.split_once(" (") {
            Some((value, note)) if note.ends_with(')') && plain(note) => value,
            _ => text,
        };
        match self {
            Self::Integer | Self::SixDigits => {
                // The inventory questions count units.
                let units = [" units", " unit"]
                    .iter()
                    .find_map(|u| text.strip_suffix(u));
                Number::read(units.unwrap_or(text)).map(Given::Number)
            }
            Self::Vector => vector(text).map(Given::Vector),
            Self::Letters(listed) => letters(text, listed).map(Given::Letters),
            Self::Text => None,
        }
    }

    /// Whether a text names more than one answer, as "42 or 43" does.
    fn several(&self, text: &str) -> bool {
        [" or ", " and ", "/", ";"].iter().any(|join| {
            let parts: Vec<_> = text.split(join).map(|part| self.value(part)).collect();
            parts.len() > 1 && parts.iter().all(Option::is_some)
        })
    }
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
    let apart = ["→", "->", ",", "-", " "]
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

/// Whether the words before an answer say that it is none, or only a guess.
fn denied(before: &str) -> bool {
    const WORDS: [&str; 10] = [
        "maybe",
        "perhaps",
        "possibly",
        "not",
        "never",
        "isn't",
        "wrong",
        "incorrect",
        "invalid",
        "instead",
    ];
    says(before, &WORDS)
}

/// Whether the words after an answer take it back or name another one.
fn taken_back(after: &str) -> bool {
    let next = after.split_whitespace().next();
    if next.is_some_and(|word| ["or", "unless"].contains(&word)) {
        return true;
    }
    const WORDS: [&str; 7] = [
        "wait",
        "actually",
        "correction",
        "sorry",
        "oops",
        "mistake",
        "instead",
    ];
    says(after, &WORDS)
}

/// Whether the text before an answer says that it is none. A finished sentence
/// is about something else, and so is a reason before a comma, as in "The
/// member is not known, so:".
fn dismissed(before: &str) -> bool {
    const ENDS: [char; 5] = [',', ';', '.', '!', '?'];
    let said = before.trim_end_matches(|c: char| !c.is_alphanumeric());
    let signs = &before[said.len()..];
    let mut clauses = said.rsplit(|c| c == '\n' || ENDS.contains(&c));
    let clause = clauses.next().unwrap_or_default();
    // "250 is not included" in the line above is a step on the way. "The answer
    // is not" goes on.
    let goes_on = signs.contains(':') || !signs.contains('\n');
    let part = match goes_on {
        true => clause,
        false => clause.split_whitespace().next_back().unwrap_or_default(),
    };
    !signs.contains(ENDS) && denied(part)
}

/// The end of the last sentence of a line, if it says what something is, as in
/// "The median is **42**." Nothing is read from a sentence with a doubt.
fn concluded(line: &str) -> Option<&str> {
    let line = line.trim();
    let (_, sentence) = line.rsplit_once(". ").unwrap_or(("", line));
    let ends = [" is ", " are ", ": ", " = "].iter();
    let at = ends
        .filter_map(|end| sentence.rfind(end).map(|at| at + end.len()))
        .max()?;
    let (before, after) = sentence.split_at(at);
    (!denied(before) && !says(before, &DOUBTS)).then_some(after)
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
        let text = text.trim();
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
    let reading = read(raw);
    let text = match &reading {
        Reading::Answer { text, .. } => text,
        Reading::Several(answers) => return finding(None, format, Some(answers), SEVERAL),
        Reading::None => return finding(None, format, None, NONE),
    };
    let all = spoken(raw).trim_end();
    let (above, last) = all.split_at(all.rfind('\n').map_or(0, |at| at + 1));
    // "The answer is not", and the value after it or in the line below.
    if dismissed(above) || all.rfind(text).is_some_and(|at| dismissed(&all[..at])) {
        return finding(None, format, None, NONE);
    }
    if reading.matches(reference) {
        return finding(Some(true), Some(false), Some(text), COMPARED);
    }
    if asked == Asked::Text {
        let reason = "Exact comparison failed. Content and format cannot be isolated reliably.";
        return finding(None, None, None, reason);
    }
    if asked.several(text) {
        return finding(None, format, Some(text), SEVERAL);
    }
    let expected = asked.value(reference);
    // "The median is 42." has the answer at its end.
    let end = |line: &str| match read(concluded(line)?) {
        Reading::Answer { text, .. } => Some((asked.value(&text)?, text)),
        _ => None,
    };
    let found = asked
        .value(text)
        .map(|value| (value, text.clone()))
        .or_else(|| end(text))
        .or_else(|| end(last));
    match found {
        Some((value, text)) => {
            finding(Some(Some(value) == expected), format, Some(&text), COMPARED)
        }
        None => finding(None, format, None, NONE),
    }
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
    if !found.iter().all(|(_, _, object)| same(object)) || taken_back(&text[at + answer.len()..]) {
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
