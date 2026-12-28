//! Messages of the crates that speak only English, translated when they are
//! shown. An error of the engine, a warning of a comparison or a note in a
//! saved snapshot is the same text everywhere: on the command line, in the
//! file and in the tests. Here it is recognized by its English words.
//!
//! `texts/messages.txt` lists those with parts that change, such as
//! `could not read "{path}". {detail}`. The rest are found as they are.
//! `texts/en.json` has what the window says in English in place of a few.
use crate::{Language, Piece, capital, closed, current, fill, pieces, texts};
use std::{borrow::Cow, collections::HashSet, fmt::Display, sync::LazyLock};

const LIST: &str = include_str!("../texts/messages.txt");

/// Every message of the list, one to a line. A line with a number sign says
/// where the next ones come from.
pub(crate) fn listed() -> impl Iterator<Item = &'static str> {
    LIST.lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
}

/// A message that came in English, in the language of the moment. One that
/// nobody translated stays as it is.
pub fn say(message: &str) -> Cow<'_, str> {
    static TEMPLATES: LazyLock<Vec<Template>> =
        LazyLock::new(|| listed().filter_map(Template::read).collect());
    static LISTED: LazyLock<HashSet<&str>> = LazyLock::new(|| listed().collect());
    let english = current() == Language::English;
    let texts = match current() {
        Language::English => texts::reworded(),
        language => texts::of(language),
    };
    let Some(texts) = texts else {
        return message.into();
    };
    // Most are known word for word, and this runs in every frame.
    if let Some(text) = texts.plain(message) {
        return text.into();
    }
    // A message that keeps its words in English can still hold one that does not.
    let known = |text: &str| {
        let same = || LISTED.get(text).copied().filter(|_| english);
        texts.plain(text).or_else(same)
    };
    let find = |message: &str| translated(message, &TEMPLATES, &known, 0);
    find(message)
        .or_else(|| unmade(message, &find))
        .map_or(Cow::Borrowed(message), Cow::Owned)
}

/// An error that its crate made into a sentence, with a capital letter and a
/// period that the list does not have.
pub(crate) fn unmade(message: &str, find: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    let message = message.strip_suffix('.')?;
    find(&uncapital(message))
        .or_else(|| find(message))
        .map(|text| closed(&text))
}

/// The same with a small first letter.
fn uncapital(message: &str) -> String {
    let mut letters = message.chars();
    let small = letters.next().map(char::to_lowercase);
    small.into_iter().flatten().chain(letters).collect()
}

/// The same for a name that the program gives and a person can give as well,
/// such as a skill or a tag. Only a whole text counts. A skill that somebody
/// called "Question answering" is no "Question {number}".
pub fn name(english: &str) -> Cow<'_, str> {
    match texts::of(current()).and_then(|texts| texts.plain(english)) {
        Some(text) if current() != Language::English => text.into(),
        _ => english.into(),
    }
}

/// A message with parts that change.
pub(crate) struct Template {
    english: &'static str,
    pieces: Vec<Piece<'static>>,
    /// How many characters are fixed. The most exact message wins.
    fixed: usize,
}

impl Template {
    pub(crate) fn read(english: &'static str) -> Option<Self> {
        let pieces: Vec<_> = pieces(english).collect();
        let mut fixed = 0;
        for piece in &pieces {
            if let Piece::Words(words) = piece {
                fixed += words.len();
            }
        }
        (fixed < english.len()).then_some(Self {
            english,
            pieces,
            fixed,
        })
    }

    /// The parts of a message that this could have made.
    fn parts<'m>(&self, message: &'m str) -> Option<Vec<(&'static str, &'m str)>> {
        fn matched<'m>(
            pieces: &[Piece<'static>],
            message: &'m str,
            found: &mut Vec<(&'static str, &'m str)>,
        ) -> bool {
            match pieces {
                [] => message.is_empty(),
                [Piece::Words(words), rest @ ..] => message
                    .strip_prefix(words)
                    .is_some_and(|message| matched(rest, message, found)),
                [Piece::Name(name)] => {
                    found.push((name, message));
                    true
                }
                [Piece::Name(name), rest @ ..] => {
                    let Some(Piece::Words(next)) = rest.first() else {
                        return false;
                    };
                    message.match_indices(next).any(|(at, _)| {
                        let before = found.len();
                        found.push((name, &message[..at]));
                        matched(rest, &message[at..], found) || {
                            found.truncate(before);
                            false
                        }
                    })
                }
            }
        }
        let mut found = Vec::new();
        matched(&self.pieces, message, &mut found).then_some(found)
    }
}

/// How deep a message may stand inside another: an error that gives the
/// reason of an error.
const DEPTH: usize = 3;

pub(crate) fn translated(
    message: &str,
    templates: &[Template],
    known: &dyn Fn(&str) -> Option<&'static str>,
    depth: usize,
) -> Option<String> {
    if let Some(text) = known(message) {
        return Some(text.into());
    }
    let (template, parts) = templates
        .iter()
        .filter_map(|template| Some((template, template.parts(message)?)))
        .max_by_key(|(template, _)| template.fixed)?;
    let text = known(template.english)?;
    let parts: Vec<(&str, Cow<str>)> = parts
        .into_iter()
        .map(|(name, part)| {
            let inner = match name {
                // Only a part that is itself a message. A path or the name of
                // a model may look like one and still is not.
                name if name.ends_with("detail") && depth < DEPTH => {
                    translated(part, templates, known, depth + 1)
                        // After a period it got a capital letter.
                        .or_else(|| {
                            let small = uncapital(part);
                            translated(&small, templates, known, depth + 1)
                                .map(|text| capital(&text))
                        })
                }
                // Several names from the list.
                "list" => part
                    .split(", ")
                    .map(known)
                    .collect::<Option<Vec<_>>>()
                    .map(|names| names.join(", ")),
                _ => None,
            };
            (name, inner.map_or(Cow::Borrowed(part), Cow::Owned))
        })
        .collect();
    let values: Vec<(&str, &dyn Display)> = parts
        .iter()
        .map(|(name, part)| (*name, part as &dyn Display))
        .collect();
    Some(fill(text, &values))
}
