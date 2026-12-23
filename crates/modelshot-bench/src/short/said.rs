//! Sentences that have nothing but a value, as "So the total is 43" does.
use super::{
    clean::JOINT,
    find::solved,
    kind::{Kind, MARKS, alone, kind, supposes, worded, words},
    same::{DENY, fold, items},
    units::symbol,
    when::dated,
    words::{
        ABOUT, AMENDS, AROUND, BAD, CLAIMS, CONCLUDES, DOUBTS, FILLERS, FITS, GIVES, GOOD, INSTEAD,
        LANGUAGES, List, MUST, NO, OPENERS, RUNS, SURE, TRUTHS, TURNS, VAGUE, YES,
    },
};
use std::ops::Range;

/// Words with a point before a name, as in "Dr. Watson" and "St. Petersburg".
const TITLED: [&str; 16] = [
    "dr", "dra", "mr", "mrs", "ms", "prof", "st", "ste", "sr", "sra", "srta", "mme", "mlle", "hr",
    "sig", "dott",
];

/// Whether a point belongs to a name, as in "Dr. Watson" and "George H. W. Bush".
pub(super) fn titled(before: &str, after: &str) -> bool {
    let after = after.trim_start();
    let initial = |text: &str| {
        let mut letters = text.chars();
        letters.next().is_some_and(|c| c.is_ascii_uppercase()) && letters.next() == Some('.')
    };
    let (rest, word) = before.rsplit_once(' ').unwrap_or(("", before));
    let single = word.len() == 1 && word.starts_with(|c: char| c.is_ascii_uppercase());
    let last = rest.rsplit(' ').next().is_some_and(initial);
    after.starts_with(char::is_uppercase) && TITLED.contains(&&*word.to_lowercase())
        || single && (initial(after) || last && after.starts_with(char::is_uppercase))
}

/// A text about somebody whose name can have an initial, with a sign behind the point of
/// "John F. Kennedy", so that it ends no sentence. "Box C. Tom put it there" looks the same.
pub(super) fn named(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut from = 0;
    for (at, _) in text.match_indices(". ") {
        if initialed(&text[from..at], &text[at + 2..]) {
            out.push_str(&text[from..=at]);
            out.push(JOINT);
            from = at + 1;
        }
    }
    out + &text[from..]
}

/// Whether a point can belong to such a name.
fn initialed(before: &str, after: &str) -> bool {
    let Some((rest, letter)) = before.rsplit_once(' ') else {
        return false;
    };
    // "Elizabeth I" and "Malcolm X"
    let letter = letter.len() == 1 && letter.starts_with(|c: char| c.is_ascii_uppercase());
    let letter = letter && !before.ends_with(['I', 'V', 'X']);
    let name = rest.rsplit(' ').next().unwrap_or_default();
    let name = name.starts_with(char::is_uppercase) && name.chars().all(char::is_alphabetic);
    let next = after.trim_start();
    let next = next
        .split(|c: char| !c.is_alphabetic())
        .next()
        .unwrap_or_default();
    let small = next.to_lowercase();
    let goes_on = next.starts_with(char::is_uppercase) && next.len() > 1;
    letter && name && goes_on && !FILLERS.has(&small) && !CONCLUDES.has(&small)
}

/// The sentences of a part of a text. The point of 3.5 ends none.
pub(super) fn sentences(text: &str, part: Range<usize>) -> Vec<Range<usize>> {
    let mut found = Vec::new();
    let mut from = part.start;
    let inside = &text[part.clone()];
    for (at, c) in inside.char_indices() {
        let next = &inside[at + c.len_utf8()..];
        // "It says: "No." What does it mean?"
        let quoted = next.trim_start_matches(['"', '”', '“', '»', '\'']);
        let begins = |c: char| c.is_uppercase() || "¿¡".contains(c);
        let closed = quoted.len() < next.len()
            && quoted.starts_with(char::is_whitespace)
            && quoted.trim_start().starts_with(begins);
        let named = |next: &str| {
            let before = &inside[..at];
            dated(before, next) || titled(before, next)
        };
        let ends = ".!?;".contains(c)
            && (closed || !next.starts_with(|c: char| !c.is_whitespace()))
            && !(c == '.' && named(next));
        if ends || next.is_empty() {
            let signs = if ends && closed {
                next.len() - quoted.len()
            } else {
                0
            };
            let end = part.start + at + c.len_utf8() + signs;
            if text[from..end].contains(char::is_alphanumeric) {
                found.push(from..end);
            }
            from = end;
        }
    }
    found
}

/// The parts of a sentence between its signs. The signs of 1,234, 10:40 and
/// 48 - 16 part nothing.
pub(super) fn clauses(text: &str) -> impl Iterator<Item = &str> {
    let within = |after: &str| after.starts_with(|c: char| !c.is_whitespace());
    let digit = |c: char| c.is_ascii_digit();
    let dash = move |at: usize| {
        let next = text[at..].strip_prefix(" - ");
        next.is_some_and(|next| !(next.starts_with(digit) && text[..at].ends_with(digit)))
    };
    let mut from = 0;
    let ends = text.char_indices().filter(move |&(at, c)| {
        c == '—' || ",;:".contains(c) && !within(&text[at + 1..]) || dash(at)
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

/// The items of a list, ready to compare and without the words that only open
/// its sentence, as in "Actually, Ana, Ben and Carla."
pub(super) fn listing(text: &str) -> Vec<String> {
    let lists = [&OPENERS, &YES, &SURE, &TURNS, &DOUBTS];
    let all = items(text).into_iter().map(|item| fold(&item));
    // "E" is a letter, and also an Italian "and".
    let opens = |item: &String| item.len() > 1 && lists.iter().any(|list| list.has(item));
    all.skip_while(opens).collect()
}

/// The list that a sentence ends with, as in "Carla is next, so Ana, Carla,
/// Ben."
pub(super) fn ending(text: &str) -> Option<&str> {
    let ends = [": ", "; ", "—"].iter();
    let from = ends.filter_map(|sign| Some(text.rfind(sign)? + sign.len()));
    let text = &text[from.max().unwrap_or(0)..];
    let parts: Vec<&str> = clauses(text).collect();
    let bare = |part: &str| part.trim().trim_end_matches(['.', '!']).len();
    let only = |part: &&&str| said(part).is_some_and(|said| said.value.len() == bare(part));
    let first = parts.len() - parts.iter().rev().take_while(only).count();
    // "so Ana" begins the list.
    let lead = first.checked_sub(1).filter(|&at| {
        let part = parts[at].trim_end();
        said(part).is_some_and(|said| part.ends_with(said.value))
    });
    let first = lead.unwrap_or(first);
    let start = parts.get(first)?.as_ptr() as usize - text.as_ptr() as usize;
    (parts.len() - first > 1).then(|| text[start..].trim_start())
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
    /// It names something else than an answer, such as a total.
    pub other: bool,
    pub amends: bool,
    /// It amends only with a word such as "must", as in "the total must be
    /// 180", which can also explain an answer.
    pub must: bool,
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
    // "A função" and "O programa"
    let runs = || words.get(at + 1).is_some_and(|(_, next)| RUNS.has(next));
    let letter = word.len() == 1
        && word != "i"
        && !small.contains(&(before, &**word))
        && !text[place.end..].starts_with(quote)
        && !text[..place.start].ends_with(quote)
        && !noun(words, at + 1)
        && !runs();
    let listed = || lists.iter().any(|list| list.has(word));
    !letter && (negates(words, at) || within(words, at) || listed())
}

pub(super) fn said(text: &str) -> Option<Said<'_>> {
    let words = words(text);
    let lists = [
        &AROUND, &AMENDS, &MUST, &INSTEAD, &CONCLUDES, &BAD, &GOOD, &RUNS,
    ];
    // The Go of "36 Go" is a unit.
    let unit = |at: usize| {
        let (before, word) = text.split_at(words[at].0.start);
        let number = before.trim_end().ends_with(|c: char| c.is_ascii_digit());
        number && symbol(&word[..words[at].0.len()])
    };
    let known = |at: usize| !unit(at) && known(text, &words, at, &lists);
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
    let stated = around().any(|at| verb(at) || words[at].1 == "s");
    // "Use a list instead."
    let amends = any(&AMENDS) || stated && any(&INSTEAD);
    let answer = |at: usize| LANGUAGES.iter().any(|l| l.nouns.has(&words[at].1));
    let named = around().any(|at| noun(&words, at));
    // "34, 55 and so on" comes to nothing.
    let on = |at: usize| words.get(at + 1).is_some_and(|(_, word)| word == "on");
    Some(Said {
        value,
        stated,
        named,
        other: named && !around().any(answer),
        amends: amends || any(&MUST),
        must: !amends && any(&MUST),
        concludes: around().any(|at| CONCLUDES.has(&words[at].1) && !on(at)),
        // "DA C B" has only letters.
        given: around().any(|at| {
            let (place, word) = &words[at];
            let gives = GIVES.has(word) || RUNS.has(word);
            gives && text[place.clone()].contains(char::is_lowercase)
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

/// Whether a word is the letter of an option. In "A dolphin" it is an article.
fn labels(text: &str, place: &Range<usize>) -> bool {
    let mut signs = text[place.clone()].chars();
    let first = signs.next().filter(|_| signs.next().is_none());
    first.is_some_and(|c| c.is_ascii_uppercase() && !worded(c, &text[place.end..]))
}

/// What a sentence says of an option. Only the question tells what this means:
/// "C is true" chooses C if the question asks for what is true.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Says {
    /// "It is C".
    Chosen,
    /// "C is correct", or "C is not the best one".
    Right(bool),
    /// "C is true", or "C is false".
    True(bool),
    /// "C) Trout" has the form of an option. "C) Wrong, it has gills" does not
    /// look like one.
    Spelled(bool),
}

/// The only letter that a sentence without any other word names, as C in "It is
/// C", and what it says of this option.
pub(super) fn judged(text: &str) -> Option<(&str, Says)> {
    let words = words(text);
    let mut letters = (0..words.len()).filter(|&at| labels(text, &words[at].0));
    let one = letters.next().filter(|_| letters.next().is_none())?;
    let others = || (0..words.len()).filter(|&at| at != one);
    let any = |list: &List| others().any(|at| list.has(&words[at].1));
    let lists = [
        &AROUND, &ABOUT, &AMENDS, &MUST, &INSTEAD, &CONCLUDES, &GOOD, &BAD, &FITS,
    ];
    let denied = others().any(|at| negates(&words, at));
    let known = |at: usize| {
        let listed = lists.iter().any(|list| list.has(&words[at].1));
        listed || negates(&words, at) || within(&words, at)
    };
    // "C: wrong"
    let brief = one == 0 && words.len() == 2;
    let digits = text.contains(|c: char| c.is_ascii_digit());
    let verb = |at: usize| LANGUAGES.iter().any(|l| l.verbs.has(&words[at].1));
    let states = any(&FITS) || brief || others().any(|at| verb(at) || words[at].1 == "s");
    let truth = any(&TRUTHS);
    let judge = |holds| {
        if truth {
            Says::True(holds)
        } else {
            Says::Right(holds)
        }
    };
    let says = match (any(&GOOD) || any(&FITS), any(&BAD)) {
        (true, false) => judge(!denied),
        (false, true) => judge(denied),
        (false, false) if !denied && !brief => Says::Chosen,
        _ => return None,
    };
    // "Incorrect, it is C"
    let judges = |at: usize| [&GOOD, &BAD].iter().any(|list| list.has(&words[at].1));
    let apart = |at: usize| clauses(&text[words[at].0.end..words[one].0.start]).count() > 1;
    let before = (0..one).any(|at| judges(at) && apart(at));
    let clear = states && !digits && !before && others().all(known);
    clear.then_some((&text[words[one].0.clone()], says))
}

/// The only word with which a sentence judges something, as in "It is false" and
/// "The claim is right", and whether it says that this holds.
pub(super) fn truth(text: &str) -> Option<(&str, bool)> {
    let words = words(text);
    let has = |at: usize, list: &List| list.has(&words[at].1);
    let judges = |at: &usize| [&GOOD, &BAD, &YES, &NO].iter().any(|list| has(*at, list));
    let mut found = (0..words.len()).filter(judges);
    let one = found.next().filter(|_| found.next().is_none())?;
    let other = |at: usize| labels(text, &words[at].0) || negates(&words, at);
    let around = |at: usize| has(at, &AROUND) || has(at, &CLAIMS);
    let known = |at: usize| at == one || !other(at) && around(at);
    let word = &text[words[one].0.clone()];
    let holds = has(one, &GOOD) || has(one, &YES);
    (0..words.len()).all(known).then_some((word, holds))
}

/// Whether a sentence judges what was asked, as "The claim is false" does.
pub(super) fn claims(text: &str) -> bool {
    words(text).iter().any(|(_, word)| CLAIMS.has(word))
}

/// Whether a sentence answers a question with yes or no in the end, as in "So
/// that is not true". It has no other word. After a doubt, "It is false." is
/// enough.
pub(super) fn verdict(text: &str, after: bool) -> Option<bool> {
    let words = words(text);
    let has = |at: usize, list: &List| list.has(&words[at].1);
    let lists = [
        &AROUND, &AMENDS, &MUST, &INSTEAD, &CONCLUDES, &CLAIMS, &BAD, &GOOD, &NO, &YES,
    ];
    let all = (0..words.len()).all(|at| known(text, &words, at, &lists));
    let count = |lists: &[&List]| {
        let any = |at: usize| lists.iter().any(|list| has(at, list));
        (0..words.len()).filter(|&at| any(at)).count()
    };
    let not = (0..words.len()).filter(|&at| negates(&words, at) && !has(at, &NO));
    let no = count(&[&NO, &BAD]) + not.count();
    let truth = || words.len() > 1 && count(&[&YES, &NO]) > 0;
    let comes = count(&[&AMENDS, &MUST, &INSTEAD, &CONCLUDES, &CLAIMS]) > 0 || after && truth();
    let says = no + count(&[&YES, &GOOD]) > 0 && comes;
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
