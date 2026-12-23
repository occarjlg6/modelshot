//! Short answers, first version (`short_v1`).
//!
//! A model gives the same answer as `42`, `**Answer:** 42`, `$\boxed{42}$` or
//! at the end of a page. This rule finds the final answer of a reply and
//! compares it with the reference, without what surrounds the two. A unit of
//! the reference or another word is a part of the answer and makes it a
//! different one, unless the question says it already, as in "How many minutes
//! does it take?". A reference without a unit leaves it to the reply. In a
//! question with options, one counts by its label and by its text.
//!
//! A snapshot is graded again whenever it is opened. What this version reads
//! and accepts can therefore never change. A correction needs a second version
//! beside it.
mod after;
mod amount;
mod asked;
mod clean;
mod find;
mod kind;
mod list;
mod measure;
mod options;
mod said;
mod same;
mod states;
mod tongue;
mod trim;
mod units;
mod value;
mod when;
mod words;

use crate::number::Number;
use clean::clean;
use find::Found;
use options::{Choice, Question};
use same::{Forms, Texts, fold, sentence, unmarked};
use std::ops::Range;
use value::Solutions;

/// What a reply gives as its final answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reading {
    Answer {
        /// Without the words that announce it and the marks for bold, and with
        /// plain signs for LaTeX.
        text: String,
        /// Whether the reply says that this is the answer, also as "The trip
        /// takes 85 minutes". Otherwise it is the line where an answer that
        /// stands alone has to be.
        announced: bool,
        /// Another form in which the reply gives it: what a box holds when a
        /// unit stands beside it, as in \boxed{42} km, or the "42" of an
        /// earlier line when the last one is a sentence such as "There are 42
        /// chairs."
        also: Option<String>,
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
    read_for("", reply)
}

/// The same for the reply to a question. If this has options, a reply can choose
/// one by its letter and then name the text of another one, as in "C. Wait, it
/// is the shark."
pub fn read_for(question: &str, reply: &str) -> Reading {
    let text = clean(reply);
    let answer = THOUGHTS.iter().fold(&*text, |text, (_, end)| {
        text.rsplit_once(end).map_or(text, |(_, answer)| answer)
    });
    // It never came to an answer.
    let begins = answer.trim_start();
    if THOUGHTS.iter().any(|(start, _)| begins.starts_with(start)) {
        return Reading::None;
    }
    let question = Question::new(question);
    let answer = list::joined(turn(answer));
    let answer = &*question.asked().named(&answer);
    let begins = |at: &Range<usize>| at.start == 0 || answer[..at.start].ends_with('\n');
    let text = |at: Range<usize>| {
        let quoted = begins(&at);
        let mut text = &answer[at];
        // A line that begins with this sign is a quotation.
        let signs = ["> ", ">>> "].iter();
        while let Some(inside) = signs.clone().find_map(|sign| text.strip_prefix(sign))
            && quoted
        {
            text = inside.trim_start();
        }
        unmarked(text)
    };
    let several = |one: &str, other: &str| {
        let other = unmarked(other);
        let other = other.trim_start_matches([' ', '—']).trim_end();
        Reading::Several(format!("{} … {other}", sentence(one)))
    };
    match find::find(answer, &question) {
        None => Reading::None,
        Some(Found::One {
            answer: at,
            also,
            notes,
            announced,
        }) => {
            // The line "- 5" can be an item of a list, and "> 5" a comparison.
            let line = &answer[at.clone()];
            let item = begins(&at) && line.starts_with("- ");
            let item = item.then(|| at.start + 2..at.end);
            let whole = line.starts_with("> ") && !announced;
            let whole = whole.then(|| unmarked(line));
            let also = also.or(item).map(text).or(whole);
            let given = text(at);
            match question.rival(&given, announced, &notes) {
                Some(other) => several(&given, other),
                None => Reading::Answer {
                    announced: announced || {
                        let asked = question.asked();
                        asked.given(&asked.named(&given)).is_some()
                    },
                    text: given,
                    also,
                },
            }
        }
        Some(Found::Two([one, other])) => several(&text(one), &answer[other]),
    }
}

/// Whether an answer is the one of the reference, for somebody who knows the
/// question. Both are clean texts.
fn same(answer: &str, announced: bool, reference: &str, question: &Question) -> bool {
    let is = |answer: &str| equal(answer, announced, reference, question);
    let asked = question.asked();
    is(answer) || asked.values(&asked.named(answer)).into_iter().any(is)
}

/// The same for a text that repeats no part of the question.
fn equal(answer: &str, announced: bool, reference: &str, question: &Question) -> bool {
    if answer.trim() == reference.trim() {
        return true;
    }
    let measure = question.measure();
    let (given, wanted) = (
        Texts::answer(answer, announced, measure),
        Texts::reference(reference),
    );
    // "Le livre" is not "la livre" for a question that has both.
    let equal = |text: &String| fold(text) == fold(reference);
    let other = |text: &String| question.chooses(text, reference);
    let options = question.options();
    if options.is_empty() && !given.all.iter().any(equal) && given.all.iter().any(other) {
        return false;
    }
    for options in options {
        if let Some(right) = options.reference(&wanted, measure) {
            match options.answer(&given, announced, measure) {
                Choice::One(given) => return given == right,
                Choice::Two => return false,
                Choice::None => break,
            }
        }
    }
    let given = Forms::reply(&given, measure);
    given.is(&Forms::reference(reference, Some(measure)), &measure.moment) || {
        let both = Solutions::new(answer).zip(Solutions::new(reference));
        !measure.exact && both.is_some_and(|(one, other)| one.are(&other, |x| measure.solves(x)))
    }
}

impl Reading {
    /// Whether this is the answer of the reference. The question tells which
    /// unit a number can leave out, as in "How many minutes does it take?", and
    /// which options there are to choose by their label or their text.
    pub fn answers(&self, reference: &str, question: &str) -> bool {
        match self {
            Self::Answer {
                text,
                announced,
                also,
            } => {
                let (reference, question) = (clean(reference), Question::new(question));
                let is = |text: &String| same(text, *announced, &reference, &question);
                is(text) || also.as_ref().is_some_and(is)
            }
            Self::Several(_) | Self::None => false,
        }
    }

    /// The same for a reference that needs no question.
    pub fn matches(&self, reference: &str) -> bool {
        self.answers(reference, "")
    }

    /// Whether an answer that is not the one of the reference would be if the
    /// question named its unit, as in "85 minutes" for 85 and in 85 for "85
    /// minutes".
    pub fn unnamed(&self, reference: &str) -> bool {
        let Self::Answer {
            text, announced, ..
        } = self
        else {
            return false;
        };
        let answer = Forms::answer(text, *announced);
        let expected = Forms::reference(&clean(reference), None);
        let units = answer.units().chain(expected.units());
        // "£|lb" is a pound.
        let mut names = units.filter_map(|unit| unit.split('|').next());
        names.any(|name| self.answers(reference, &format!("How many {name}?")))
    }

    /// Whether the text is meant as an answer: the reply says so, or it is an
    /// amount or about as short as the reference. Otherwise it is a line of a
    /// reply that never comes to one.
    pub fn brief(&self, reference: &str) -> bool {
        let words = |text: &str| text.split_whitespace().count();
        match self {
            Self::Answer {
                text, announced, ..
            } => *announced || words(text) <= words(reference).max(3) || amount::measured(text),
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
    let after = after::after(&text, &lines, &(0..ANSWER.len()), true);
    after.rival.is_some()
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
