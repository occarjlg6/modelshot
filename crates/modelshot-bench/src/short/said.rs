//! Sentences that have nothing but a value, as "So the total is 43" does.
use super::{
    find::solved,
    kind::{Kind, MARKS, alone, kind, supposes, words},
    same::DENY,
    words::{AMENDS, AROUND, BAD, CONCLUDES, GIVES, GOOD, LANGUAGES, List, NO, VAGUE, YES},
};
use std::ops::Range;

/// The sentences of a part of a text. The point of 3.5 ends none.
pub(super) fn sentences(text: &str, part: Range<usize>) -> Vec<Range<usize>> {
    let mut found = Vec::new();
    let mut from = part.start;
    let inside = &text[part.clone()];
    for (at, c) in inside.char_indices() {
        let next = &inside[at + c.len_utf8()..];
        let ends = ".!?;".contains(c) && !next.starts_with(|c: char| !c.is_whitespace());
        if ends || next.is_empty() {
            let end = part.start + at + c.len_utf8();
            if text[from..end].contains(char::is_alphanumeric) {
                found.push(from..end);
            }
            from = end;
        }
    }
    found
}

/// The parts of a sentence between its signs. The signs of 1,234 and 10:40
/// part nothing.
pub(super) fn clauses(text: &str) -> impl Iterator<Item = &str> {
    let within = |after: &str| after.starts_with(|c: char| !c.is_whitespace());
    let mut from = 0;
    let ends = text.char_indices().filter(move |&(at, c)| {
        c == '—' || ",;:".contains(c) && !within(&text[at + 1..]) || text[at..].starts_with(" - ")
    });
    let ends = ends.map(|(at, c)| (at, at + c.len_utf8()));
    ends.chain([(text.len(), text.len())])
        .map(move |(at, next)| {
            let part = &text[from..at.max(from)];
            from = next;
            part
        })
}

/// What follows a word of a list at the start of a text.
pub(super) fn follows<'a>(text: &'a str, list: &List) -> Option<&'a str> {
    list.iter().find_map(|word| {
        let start = text.get(..word.len())?;
        let rest = &text[word.len()..];
        let ends = !rest.starts_with(char::is_alphanumeric);
        (ends && start.to_lowercase() == word).then_some(rest)
    })
}

/// Whether a "no" is the Portuguese "in the", as in "No total, 42." English has
/// "There is no final answer."
fn within(words: &[(Range<usize>, String)], at: usize) -> bool {
    let Some((place, next)) = words.get(at + 1).filter(|_| words[at].1 == "no") else {
        return false;
    };
    let ends = words
        .get(at + 2)
        .is_none_or(|(after, _)| after.start > place.end + 1);
    ["total", "entanto"].contains(&&**next) || ends && ["final", "fim"].contains(&&**next)
}

/// Whether a word denies what stands after it. In "isn't" it is a t.
pub(super) fn negates(words: &[(Range<usize>, String)], at: usize) -> bool {
    let word = &&*words[at].1;
    DENY.contains(word) && !within(words, at)
        || at > 0 && *word == "t" && words[at - 1].1.ends_with('n')
}

/// A sentence that has nothing but a value, as in "So the total is actually 43"
/// and "42 is wrong".
pub(super) struct Said<'a> {
    pub value: &'a str,
    /// It has a verb, as in "it is 43".
    pub stated: bool,
    /// It names what has the value, as in "the total is 43".
    pub named: bool,
    pub amends: bool,
    pub concludes: bool,
    /// "That gives 43" and "In total, 43".
    pub given: bool,
    pub denied: bool,
    /// The value is called wrong.
    pub wrong: bool,
}

/// Marks that can stand between two words that say nothing of their own.
fn clean(gap: &str) -> bool {
    gap.chars()
        .all(|c| MARKS.contains(&c) || ",:;.!’—-".contains(c))
}

/// Whether a word names what has the value, as in "the total is 43".
pub(super) fn noun(words: &[(Range<usize>, String)], at: usize) -> bool {
    let word = words.get(at).map_or("", |(_, word)| word);
    LANGUAGES
        .iter()
        .any(|l| l.nouns.has(word) || l.others.has(word))
}

/// Whether a word is one of these. "C is right" names an option, while "it's",
/// "c'est" and "a resposta" do not.
pub(super) fn known(
    text: &str,
    words: &[(Range<usize>, String)],
    at: usize,
    lists: &[&List],
) -> bool {
    let (place, word) = &words[at];
    let quote = ['\'', '’'];
    let before = at.checked_sub(1).map_or("", |at| &*words[at].1);
    // "É a Carla." and "Il y en a 42."
    let small = [("é", "a"), ("é", "o"), ("il", "y"), ("en", "a")];
    let letter = word.len() == 1
        && word != "i"
        && !small.contains(&(before, &**word))
        && !text[place.end..].starts_with(quote)
        && !text[..place.start].ends_with(quote)
        && !noun(words, at + 1);
    let listed = || lists.iter().any(|list| list.has(word));
    !letter && (negates(words, at) || within(words, at) || listed())
}

pub(super) fn said(text: &str) -> Option<Said<'_>> {
    let words = words(text);
    let lists = [&AROUND, &AMENDS, &CONCLUDES, &BAD, &GOOD];
    let known = |at: usize| known(text, &words, at, &lists);
    let gap = |at: usize| {
        let from = at.checked_sub(1).map_or(0, |at| words[at].0.end);
        let to = words.get(at).map_or(text.len(), |(place, _)| place.start);
        &text[from..to]
    };
    let first = (0..words.len()).take_while(|&at| known(at) && clean(gap(at)));
    let first = first.count();
    let last = (first..words.len())
        .rev()
        .take_while(|&at| known(at) && clean(gap(at + 1)));
    let last = words.len() - last.count();
    let from = first.checked_sub(1).map_or(0, |at| words[at].0.end);
    let to = words.get(last).map_or(text.len(), |(place, _)| place.start);
    let value = text[from..to].trim_matches(|c| MARKS.contains(&c) || ",:;.!?—".contains(c));
    let verb = |at: usize| {
        let word = &*words[at].1;
        LANGUAGES.iter().any(|l| l.verbs.has(word)) || ["was", "has", "have"].contains(&word)
    };
    // "She is 43" and "43 if you count both days" say more than a value.
    let more = |at: usize| verb(at) || negates(&words, at) || supposes(&words[at].1);
    if value.is_empty() || value.contains(':') && kind(value) != Kind::Number {
        return None;
    }
    if !alone(value) || (first..last).any(more) {
        return None;
    }
    let around = || (0..first).chain(last..words.len());
    let any = |list: &List| around().any(|at| list.has(&words[at].1));
    let denied = around().any(|at| negates(&words, at));
    Some(Said {
        value,
        stated: around().any(|at| verb(at) || words[at].1 == "s"),
        named: around().any(|at| noun(&words, at)),
        amends: any(&AMENDS),
        concludes: any(&CONCLUDES),
        // "DA C B" has only letters.
        given: around().any(|at| {
            let (place, word) = &words[at];
            GIVES.has(word) && text[place.clone()].contains(char::is_lowercase)
        }),
        denied,
        wrong: if denied { any(&GOOD) } else { any(&BAD) },
    })
}

/// The answer in the first line of a reply that says it in a sentence, as in
/// "It is 42." and "B is correct. Dolphins breathe air." In "The total is 40."
/// it can be a step on the way.
pub(super) fn opening(line: &str, only: bool) -> Option<&str> {
    let mut all = sentences(line, 0..line.len()).into_iter();
    let first = &line[all.next()?];
    let said = said(first).filter(|_| !first.ends_with('?'))?;
    let only = only && all.next().is_none();
    let kind = kind(said.value);
    let comes = only && kind.plain() && (said.concludes || said.given);
    let step = said.named || said.given;
    let says = said.amends || comes || said.stated && kind != Kind::Word && (only || !step);
    (says && !said.denied && !said.wrong && !vague(said.value)).then_some(said.value)
}

/// Whether a sentence answers a question with yes or no in the end, as in "So
/// that is not true". It has no other word.
pub(super) fn verdict(text: &str) -> Option<bool> {
    let words = words(text);
    let has = |at: usize, list: &List| list.has(&words[at].1);
    let lists = [&AROUND, &AMENDS, &CONCLUDES, &BAD, &GOOD, &NO, &YES];
    let all = (0..words.len()).all(|at| known(text, &words, at, &lists));
    let count = |lists: &[&List]| {
        let any = |at: usize| lists.iter().any(|list| has(at, list));
        (0..words.len()).filter(|&at| any(at)).count()
    };
    let not = (0..words.len()).filter(|&at| negates(&words, at) && !has(at, &NO));
    let no = count(&[&NO, &BAD]) + not.count();
    let says = no + count(&[&YES, &GOOD]) > 0 && count(&[&AMENDS, &CONCLUDES]) > 0;
    let digits = text.contains(|c: char| c.is_ascii_digit());
    (all && says && !digits).then_some(no % 2 == 0)
}

/// The value at the end of a line that comes to a result, as 85 in "It arrives
/// at 11:05, so it is 85 minutes."
pub(super) fn concluding(line: &str) -> Option<&str> {
    let last = sentences(line, 0..line.len()).pop()?;
    if line.ends_with('?') {
        return None;
    }
    let clause = |sign: &str| line[last.clone()].rsplit(sign).next();
    let all = [Some(&line[last.clone()]), clause(", "), clause(": ")];
    // "Subtracting 7 from both sides, x = 5." and "x + 7 = 12, so x = 5."
    let step = clause(", ").filter(|text| text.len() < last.len());
    let step = step.and_then(|text| match follows(text, &CONCLUDES) {
        Some(rest) => solved(rest.trim_start()),
        None if line[last.clone()].matches('=').count() > 1 => None,
        None => solved(text),
    });
    step.or_else(|| {
        all.into_iter().flatten().find_map(|text| {
            let said = said(text)?;
            let kind = kind(said.value);
            let whole = text.len() == last.len() && kind != Kind::Word;
            let comes = kind.plain() && (said.concludes || said.given);
            let result = comes || said.stated && (said.amends || said.concludes || whole);
            let none = said.denied || said.wrong || vague(said.value);
            (result && !none).then_some(said.value)
        })
    })
}

/// Whether a value is only a remark, as in "it is clear" and "it is a city".
pub(super) fn vague(value: &str) -> bool {
    let articles = ["a", "an", "un", "una", "une", "ein", "eine", "um", "uma"];
    let first = words(value).into_iter().next();
    first.is_some_and(|(_, word)| VAGUE.has(&word) || articles.contains(&&*word))
}
