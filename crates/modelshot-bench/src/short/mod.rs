//! Short answers, first version (`short_v1`).
//!
//! A model gives the same answer as `42`, `**Answer:** 42`, `$\boxed{42}$` or
//! at the end of a page. This rule finds the final answer of a reply and
//! compares it with the reference, without what surrounds the two. A unit or
//! another word is a part of the answer and makes it a different one.
//!
//! A snapshot is graded again whenever it is opened. What this version reads
//! and accepts can therefore never change. A correction needs a second version
//! beside it.
mod after;
mod clean;
mod find;
mod kind;
mod list;
mod said;
mod same;
mod words;

use crate::number::Number;
use clean::clean;
use find::Found;
use same::{Forms, sentence, unmarked};

/// What a reply gives as its final answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reading {
    Answer {
        /// Without the words that announce it and the marks for bold, and with
        /// plain signs for LaTeX.
        text: String,
        /// Whether the reply says that this is the answer. Otherwise it is the
        /// line where an answer that stands alone has to be.
        announced: bool,
        /// What a box holds when a unit stands beside it, as in \boxed{42} km.
        /// It is an answer, too.
        boxed: Option<String>,
    },
    /// Answers that contradict each other, as in "The answer is 42. Actually,
    /// 41." and in a list of options.
    Several(String),
    None,
}

/// What stands around the thoughts of a reasoning model. A server that does not
/// know the model leaves them in the reply.
const THOUGHTS: [(&str, &str); 12] = [
    ("<think>", "</think>"),
    ("<thinking>", "</thinking>"),
    ("<thought>", "</thought>"),
    ("<reasoning>", "</reasoning>"),
    ("<seed:think>", "</seed:think>"),
    ("[THINK]", "[/THINK]"),
    ("◁think▷", "◁/think▷"),
    ("<|begin_of_thought|>", "<|end_of_thought|>"),
    ("<|START_THINKING|>", "<|END_THINKING|>"),
    ("<|channel>thought", "<channel|>"),
    ("<|channel|>analysis", "<|channel|>final<|message|>"),
    // The same without its signs.
    ("<|channel|>analysis", "assistantfinal"),
];

/// Signs that end a turn and have no bar, as <|im_end|> has.
const ENDS: [&str; 5] = ["</s>", "<eos>", "<end_of_turn>", "<seed:eos>", "[/INST]"];

/// The length of the control sign that a text begins with, such as <|im_end|>
/// and <turn|>.
fn sign(text: &str) -> Option<usize> {
    if let Some(end) = ENDS.iter().find(|end| text.starts_with(**end)) {
        return Some(end.len());
    }
    let inside = text.strip_prefix('<')?;
    let (size, _) = inside.char_indices().take(40).find(|(_, c)| *c == '>')?;
    let name = inside[..size].trim_matches('|');
    let known = |c: char| c.is_alphanumeric() || "_-▁".contains(c);
    (name.len() < size && !name.is_empty() && name.chars().all(known)).then_some(size + 2)
}

/// A reply without a header such as "<|im_start|>assistant", if it has one and
/// something below it.
fn headless(text: &str) -> Option<&str> {
    let text = text.trim_start();
    let named = &text[sign(text)?..];
    let roles = ["assistant", "model"].iter();
    let after = roles.filter_map(|role| named.strip_prefix(role)).next()?;
    let rest = &after[sign(after).unwrap_or(0)..];
    let ended = after.starts_with('\n') || rest.len() < after.len();
    (ended && !rest.trim().is_empty()).then_some(rest)
}

/// What the model says in its turn. A server that does not know the model
/// leaves signs of the turn in the reply, as in "42<|im_end|>", and sometimes
/// also what the model invents after them.
fn turn(text: &str) -> &str {
    let text = headless(text).unwrap_or(text);
    // "<s>old</s>" is HTML.
    let struck = text.find("<s>").unwrap_or(text.len());
    let signs = text.match_indices(['<', '[']).map(|(at, _)| at);
    let mut ends = signs.filter(|&at| {
        let after = &text[at..];
        sign(after).is_some() && !(at > struck && after.starts_with("</s>"))
    });
    let end = ends.find(|&at| !text[..at].trim().is_empty());
    end.filter(|&at| find::said(&text[..at]))
        .map_or(text, |at| &text[..at])
}

/// Find the final answer of a reply. The reference plays no part in it.
pub fn read(reply: &str) -> Reading {
    let text = clean(reply);
    let answer = THOUGHTS.iter().fold(&*text, |text, (_, end)| {
        text.rsplit_once(end).map_or(text, |(_, answer)| answer)
    });
    // It never came to an answer.
    let begins = answer.trim_start();
    if THOUGHTS.iter().any(|(start, _)| begins.starts_with(start)) {
        return Reading::None;
    }
    let answer = &*list::joined(turn(answer));
    match find::find(answer) {
        None => Reading::None,
        Some(Found::One {
            answer: at,
            inside,
            announced,
        }) => Reading::Answer {
            text: unmarked(&answer[at]),
            announced,
            boxed: inside.map(|at| unmarked(&answer[at])),
        },
        Some(Found::Two([one, other])) => {
            let [one, other] = [one, other].map(|at| unmarked(&answer[at]));
            let other = other.trim_start_matches([' ', '—']).trim_end();
            Reading::Several(format!("{} … {other}", sentence(&one)))
        }
    }
}

impl Reading {
    /// Whether this is the answer of the reference.
    pub fn matches(&self, reference: &str) -> bool {
        match self {
            Self::Answer {
                text,
                announced,
                boxed,
            } => {
                let reference = Forms::reference(&clean(reference));
                let is = |text: &String| Forms::answer(text, *announced).is(&reference);
                is(text) || boxed.as_ref().is_some_and(is)
            }
            Self::Several(_) | Self::None => false,
        }
    }

    /// Whether the text is meant as an answer: the reply says so, or it is
    /// about as short as the reference. Otherwise it is a line of a reply that
    /// never comes to one.
    pub fn brief(&self, reference: &str) -> bool {
        let words = |text: &str| text.split_whitespace().count();
        match self {
            Self::Answer {
                text, announced, ..
            } => *announced || words(text) <= words(reference).max(3),
            Self::Several(_) | Self::None => false,
        }
    }
}

/// The first sentence of an answer, without the reason after it and the signs
/// before it, as 8 in "= 8, because 126 / 9 = 14".
pub fn unexplained(answer: &str) -> &str {
    same::raised(same::short(answer)).trim_start_matches("= ")
}

/// Whether the words after an answer of any form take it back, as in "This is
/// wrong." and "Edit: it is 43."
pub fn retracted(after: &str) -> bool {
    const ANSWER: &str = "Answer";
    let text = ANSWER.to_owned() + &clean(after);
    let mut start = 0;
    let lines = text.split('\n').map(|line| {
        let from = start;
        start += line.len() + 1;
        from..from + line.len()
    });
    let lines: Vec<_> = lines.collect();
    after::retraction(&text, &lines, &(0..ANSWER.len()), true).is_some()
}

/// Whether a reply gives the answer of the reference.
pub fn matches(reply: &str, reference: &str) -> bool {
    read(reply).matches(reference)
}

/// Why a reference cannot be used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flaw {
    Lines,
    Long,
    /// 1,234 can mean two numbers.
    Comma,
    /// Not even the same text would match it.
    Unread,
}

impl Flaw {
    pub fn text(self) -> &'static str {
        match self {
            Self::Lines => "a short answer has one line",
            Self::Long => "a short answer has up to 500 characters",
            Self::Comma => "a comma before three digits can mean thousands or decimals",
            Self::Unread => "no reply could match this short answer",
        }
    }
}

/// Whether the author of a reference can have meant thousands, as in 1.234. Its
/// point stands before the decimals.
pub fn decimal(reference: &str) -> bool {
    let number = reference.trim_matches(|c: char| !c.is_ascii_digit());
    number.contains('.') && Number::thousands(number).is_some()
}

/// What is wrong with a reference, or `None` when it can be used. Only a new
/// benchmark asks, so this can become stricter without a second version.
pub fn flaw(reference: &str) -> Option<Flaw> {
    let text = clean(reference);
    if text.trim().contains('\n') {
        return Some(Flaw::Lines);
    }
    if text.chars().count() > 500 {
        return Some(Flaw::Long);
    }
    let number = |c: char| c.is_ascii_digit() || c == ',' || c == '.';
    let mut numbers = text
        .split(|c| !number(c))
        .map(|run| run.trim_matches([',', '.']));
    if numbers.any(Number::ambiguous) {
        return Some(Flaw::Comma);
    }
    let reply = format!("I read the text twice.\n\nThe answer is: {}", text.trim());
    let found = matches(reference, reference) && matches(&reply, reference);
    (!found).then_some(Flaw::Unread)
}
