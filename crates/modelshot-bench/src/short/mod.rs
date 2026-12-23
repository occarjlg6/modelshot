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
mod clean;
mod find;
mod same;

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
    },
    /// Answers that contradict each other, as in "The answer is 42. Actually,
    /// 41." and in a list of options.
    Several(String),
    None,
}

/// What stands around the thoughts of a reasoning model. A server that does not
/// know the model leaves them in the reply.
const THOUGHTS: [(&str, &str); 9] = [
    ("<think>", "</think>"),
    ("<thinking>", "</thinking>"),
    ("<thought>", "</thought>"),
    ("<reasoning>", "</reasoning>"),
    ("<seed:think>", "</seed:think>"),
    ("[THINK]", "[/THINK]"),
    ("◁think▷", "◁/think▷"),
    ("<|begin_of_thought|>", "<|end_of_thought|>"),
    ("<|START_THINKING|>", "<|END_THINKING|>"),
];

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
    match find::find(answer) {
        None => Reading::None,
        Some(Found::One {
            answer: at,
            announced,
        }) => Reading::Answer {
            text: unmarked(&answer[at]),
            announced,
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
            Self::Answer { text, announced } => {
                Forms::answer(text, *announced).is(&Forms::reference(&clean(reference)))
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
            Self::Answer { text, announced } => {
                *announced || words(text) <= words(reference).max(3)
            }
            Self::Several(_) | Self::None => false,
        }
    }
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
    if Number::ambiguous(text.trim_matches(|c: char| !c.is_ascii_digit())) {
        return Some(Flaw::Comma);
    }
    let reply = format!("I read the text twice.\n\nThe answer is: {}", text.trim());
    let found = matches(reference, reference) && matches(&reply, reference);
    (!found).then_some(Flaw::Unread)
}
