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

/// Find the final answer of a reply. The reference plays no part in it.
pub fn read(reply: &str) -> Reading {
    let text = clean(reply);
    // What a reasoning model thinks before it answers.
    let answer = ["</think>", "</thinking>"]
        .iter()
        .fold(&*text, |text, end| {
            text.rsplit_once(end).map_or(text, |(_, answer)| answer)
        });
    let thinks = ["<think>", "<thinking>"];
    if thinks
        .iter()
        .any(|start| answer.trim_start().starts_with(start))
    {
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
            Reading::Several(format!("{} … {}", sentence(&one), other.trim()))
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
}

/// Whether a reply gives the answer of the reference.
pub fn matches(reply: &str, reference: &str) -> bool {
    read(reply).matches(reference)
}

/// Why a reference cannot be used, or `None` when it can.
pub fn flaw(reference: &str) -> Option<&'static str> {
    let text = clean(reference);
    if text.trim().contains('\n') {
        return Some("a short answer has one line");
    }
    if text.chars().count() > 500 {
        return Some("a short answer has at most 500 characters");
    }
    if Number::ambiguous(text.trim_matches(|c: char| !c.is_ascii_digit())) {
        return Some("a comma before three digits can mean thousands or decimals");
    }
    let reply = format!("I read the text twice.\n\nThe answer is: {}", text.trim());
    let found = matches(reference, reference) && matches(&reply, reference);
    (!found).then_some("no reply could match this short answer")
}
