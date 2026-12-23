//! What a reply says after its answer. It can confirm the answer, give another
//! one or take it back.
use super::{
    find::solved,
    kind::{Kind, MARKS, affirms, alone, bare, differs, figure, kind, supposes, words},
    same::{DENY, Known, short},
    words::{
        ABOUT, AMENDS, AROUND, BAD, CONCLUDES, GOOD, LANGUAGES, List, NO, OPENERS, OTHERS, REGRETS,
        SHOULD, STEPS, TURNS, VAGUE, YES,
    },
};
use std::ops::Range;

/// How much of a reply is read after its answer.
const LONG: usize = 1 << 15;

/// What a sentence says about the answer before it.
#[derive(Clone, Copy, PartialEq)]
enum Event {
    /// "So it is 42".
    Confirms,
    /// The answer stands somewhere in it, as in "6 × 7 = 42".
    Mentions,
    /// Another value, which can also be a step on the way, as in "So it is 41".
    Another,
    /// "That is wrong" and "It should be 41".
    Retracts,
}

/// Whether a word denies what stands after it. In "isn't" it is a t.
pub(super) fn negates(words: &[(Range<usize>, String)], at: usize) -> bool {
    let word = &&*words[at].1;
    DENY.contains(word) || at > 0 && *word == "t" && words[at - 1].1.ends_with('n')
}

/// What follows a word of a list at the start of a text.
fn follows<'a>(text: &'a str, list: &List) -> Option<&'a str> {
    list.iter().find_map(|word| {
        let start = text.get(..word.len())?;
        let rest = &text[word.len()..];
        let ends = !rest.starts_with(char::is_alphanumeric);
        (ends && start.to_lowercase() == word).then_some(rest)
    })
}

/// A sentence that has nothing but a value, as in "So the total is actually 43"
/// and "42 is wrong".
struct Said<'a> {
    value: &'a str,
    /// It has a verb, as in "it is 43".
    stated: bool,
    /// It names what has the value, as in "the total is 43".
    named: bool,
    amends: bool,
    concludes: bool,
    denied: bool,
    /// The value is called wrong.
    wrong: bool,
}

/// Marks that can stand between two words that say nothing of their own.
fn clean(gap: &str) -> bool {
    gap.chars()
        .all(|c| MARKS.contains(&c) || ",:;.!’—-".contains(c))
}

/// Whether a word names what has the value, as in "the total is 43".
fn noun(words: &[(Range<usize>, String)], at: usize) -> bool {
    let word = words.get(at).map_or("", |(_, word)| word);
    LANGUAGES
        .iter()
        .any(|l| l.nouns.has(word) || l.others.has(word))
}

/// Whether a word is one of these. "C is right" names an option, while "it's",
/// "c'est" and "a resposta" do not.
fn known(text: &str, words: &[(Range<usize>, String)], at: usize, lists: &[&List]) -> bool {
    let (place, word) = &words[at];
    let quote = ['\'', '’'];
    // "É a Carla."
    let article = at > 0 && words[at - 1].1 == "é" && ["a", "o"].contains(&&**word);
    let letter = word.len() == 1
        && word != "i"
        && !article
        && !text[place.end..].starts_with(quote)
        && !text[..place.start].ends_with(quote)
        && !noun(words, at + 1);
    !letter && (negates(words, at) || lists.iter().any(|list| list.has(word)))
}

fn said(text: &str) -> Option<Said<'_>> {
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
    let word = kind(said.value) == Kind::Word;
    let says = said.amends || said.stated && !word && (only || !said.named);
    (says && !said.denied && !said.wrong && !vague(said.value)).then_some(said.value)
}

/// Whether a sentence answers a question with yes or no in the end, as in "So
/// that is not true". It has no other word.
fn verdict(text: &str) -> Option<bool> {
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
            let whole = text.len() == last.len() && kind(said.value) != Kind::Word;
            let result = said.stated && (said.amends || said.concludes || whole);
            let none = said.denied || said.wrong || vague(said.value);
            (result && !none).then_some(said.value)
        })
    })
}

/// Whether a value is only a remark, as in "it is clear" and "it is a city".
fn vague(value: &str) -> bool {
    let articles = ["a", "an", "un", "una", "une", "ein", "eine", "um", "uma"];
    let first = words(value).into_iter().next();
    first.is_some_and(|(_, word)| VAGUE.has(&word) || articles.contains(&&*word))
}

/// Whether a sentence only calls the answer before it wrong, as in "But that is
/// incorrect" and "No, that is wrong, it is 43".
fn refutes(text: &str) -> bool {
    for clause in clauses(text) {
        let words = words(clause);
        let lists = [&ABOUT, &BAD, &GOOD];
        let known = (0..words.len()).all(|at| known(clause, &words, at, &lists));
        if !known || clause.contains(|c: char| c.is_ascii_digit()) {
            return false;
        }
        let has = |list: &List| words.iter().any(|(_, word)| list.has(word));
        let denied = (0..words.len()).any(|at| negates(&words, at));
        // "That is not the answer."
        let answer = words
            .len()
            .checked_sub(1)
            .is_some_and(|at| noun(&words, at));
        if if denied {
            has(&GOOD) || answer
        } else {
            has(&BAD)
        } {
            return true;
        }
    }
    false
}

/// The parts of a sentence between its signs. The signs of 1,234 and 10:40
/// part nothing.
fn clauses(text: &str) -> impl Iterator<Item = &str> {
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

/// A part of a sentence, cut where it begins to correct an answer, as in "on
/// reflection it should be 43".
fn amended(part: &str) -> impl Iterator<Item = &str> {
    let small = part.to_lowercase();
    let at = SHOULD.iter().filter_map(|words| small.find(words)).min();
    let (one, other) = part.split_at_checked(at.unwrap_or(0)).unwrap_or(("", part));
    [one, other].into_iter().filter(|part| !part.is_empty())
}

/// Whether a sentence supposes something, as in "If you count both days, it is
/// 43".
fn conditional(text: &str) -> bool {
    text.split([',', '(', '—', ':']).any(|clause| {
        words(clause)
            .first()
            .is_some_and(|(_, word)| supposes(word))
    })
}

/// An answer, with what a later sentence is compared with.
struct Given<'a> {
    text: &'a str,
    kind: Kind,
    known: Known,
}

impl Given<'_> {
    /// Whether another value can take the place of the answer.
    fn other(&self, value: &str) -> bool {
        differs(value, self.text) && !self.known.has(value) && !self.known.repeats(value)
    }

    /// Whether a value is the end of the same calculation. 6 weeks after 42
    /// days is the same time.
    fn comparable(&self, value: &str) -> bool {
        let unit = |text: &str| words(text).into_iter().map(|(_, word)| word).next();
        self.kind != Kind::Number
            || figure(value).is_some() == figure(self.text).is_some()
                && unit(value).is_none_or(|new| unit(self.text).is_none_or(|old| new == old))
    }

    /// What a sentence with nothing but a value says about the answer.
    fn weigh(&self, text: &str, turn: bool) -> Option<Event> {
        let said = said(text)?;
        if !(turn || said.stated || said.amends || said.concludes || said.wrong || said.denied) {
            return None;
        }
        let corrects = (turn || said.amends) && !said.wrong && !said.denied;
        // "Ana, Ben. Actually, Ana, Ben, Eva."
        let items = |text: &str| text.split(',').count();
        if corrects && items(said.value) > items(self.text) && !self.known.is(said.value) {
            return Some(Event::Retracts);
        }
        let same = self.known.repeats(said.value) || self.known.stands_in(said.value);
        // "So B is false" can answer "Which one is false?".
        let judges = turn || self.kind == Kind::Number;
        if same {
            return match (said.wrong, said.denied) {
                (true, _) => judges.then_some(Event::Retracts),
                (false, true) => Some(Event::Retracts),
                (false, false) => Some(Event::Confirms),
            };
        }
        if said.wrong || said.denied {
            return None;
        }
        // "42 minutes. Actually, it is one hour."
        let brief = said.value.split(' ').count() <= 3 && !vague(said.value);
        let any = said.stated && brief && !matches!(self.kind, Kind::Letter | Kind::Verdict);
        let other = self.other(said.value);
        if turn && (other || any) || other && said.amends && kind(said.value) != Kind::Word {
            return Some(Event::Retracts);
        }
        (other && said.concludes && kind(said.value) != Kind::Word && self.comparable(said.value))
            .then_some(Event::Another)
    }

    /// Whether a text has another number or another option.
    fn rivals(&self, text: &str) -> bool {
        self.kind == Kind::Number
            && !self.known.stands_in(text)
            && text.split([' ', '—']).any(|word| {
                let word = word.trim_matches(|c: char| !c.is_alphanumeric());
                figure(word).is_some()
            })
    }

    /// What a sentence after an answer says about it. `near` is the first one,
    /// and one that follows "Wait, no." is `turned`. Returns whether this one
    /// has nothing but such words.
    fn events(
        &self,
        sentence: &str,
        near: bool,
        turned: bool,
        mut note: impl FnMut(Event),
    ) -> bool {
        let text = bare(sentence);
        if near && self.kind == Kind::Verdict && self.other(text) {
            note(Event::Retracts);
            return false;
        }
        // "False. This is wrong." judges what was asked.
        let judged =
            self.kind == Kind::Verdict || words(self.text).iter().any(|(_, word)| BAD.has(word));
        if let Some(rest) = follows(text, &OTHERS).filter(|_| near) {
            let rest = rest.trim_start();
            let few = rest.split_whitespace().count() <= 3;
            if kind(rest) == self.kind && few && !self.known.stands_in(rest) {
                note(Event::Retracts);
            }
            return false;
        }
        // "Yes. … So no."
        if self.kind == Kind::Verdict
            && let Some(yes) = verdict(text)
        {
            note(match yes == affirms(self.text) {
                true => Event::Confirms,
                false => Event::Another,
            });
            return false;
        }
        let (mut rest, mut turn, mut regret) = (text, turned, false);
        loop {
            let start = bare(rest);
            let start = follows(start, &OPENERS).map_or(start, bare);
            let regrets = follows(start, &REGRETS);
            // "No other option fits" takes nothing back.
            let mut no = false;
            let turns = follows(start, &TURNS).filter(|after| {
                no = NO.has(&start[..start.len() - after.len()].to_lowercase());
                !no || after.starts_with([',', '.', '—', ';', ':'])
            });
            let Some(after) = regrets.or(turns) else {
                break;
            };
            // "Yes. Wait, no: Ana sits there."
            let both = no && turn && self.kind == Kind::Verdict && affirms(self.text);
            regret |= regrets.is_some() || both;
            turn = true;
            rest = after;
        }
        if conditional(rest) || sentence.trim_end().ends_with('?') {
            return false;
        }
        if let Some(event) = self.weigh(rest, turn) {
            note(event);
            return false;
        }
        if regret || (near || turn) && !judged && refutes(rest) {
            note(Event::Retracts);
        }
        // "Total: 43"
        if let Some((name, value)) = rest.split_once(": ")
            && let [(_, word)] = &words(name)[..]
            && LANGUAGES.iter().any(|l| l.others.has(word))
        {
            if self.known.repeats(value) {
                note(Event::Confirms);
                return false;
            }
            if self.other(value) && alone(value) && self.comparable(value) {
                note(Event::Another);
                return false;
            }
        }
        let parts: Vec<_> = clauses(rest).flat_map(amended).collect();
        let only =
            |part: &str| said(part).is_some_and(|said| said.value.len() == part.trim().len());
        let step = follows(text, &STEPS).is_some();
        let mut found = false;
        for (at, part) in parts.iter().enumerate() {
            // "3, 4, 35" is a list and has no answer of its own.
            let list = only(part) && (at + 1 < parts.len() || at > 0 && only(parts[at - 1]));
            let event = self.weigh(part, turn).filter(|_| !list);
            let event = event.filter(|event| !step || *event != Event::Another);
            found |= event.is_some();
            match event {
                Some(event) => note(event),
                None if self.known.stands_in(part) => note(Event::Mentions),
                None => {}
            }
        }
        if turn && !found && self.rivals(rest) {
            note(Event::Another);
        }
        turn && bare(rest).is_empty()
    }
}

/// The sentences of a part of a text. The point of 3.5 ends none.
fn sentences(text: &str, part: Range<usize>) -> Vec<Range<usize>> {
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

/// The place after an answer that takes it back or gives another one, as in
/// "The answer is 42. Actually, 41." What stands later counts more.
pub(super) fn retraction(
    text: &str,
    lines: &[Range<usize>],
    answer: &Range<usize>,
) -> Option<Range<usize>> {
    let given = &text[answer.clone()];
    let given = &given[..short(given).len()];
    let from = answer.start + given.len();
    let given = Given {
        text: given,
        kind: kind(given),
        known: Known::new(given),
    };
    let mut found: Option<(Range<usize>, Event)> = None;
    let (mut near, mut turned, mut open) = (true, false, None);
    let first = lines.partition_point(|line| line.end < from);
    let end = text.floor_char_boundary(from + LONG);
    for line in lines[first..].iter().take_while(|line| line.end <= end) {
        for place in sentences(text, line.start.max(from)..line.end) {
            turned = given.events(&text[place.clone()], near, turned, |event| match event {
                Event::Confirms => found = None,
                Event::Mentions => {
                    if found
                        .as_ref()
                        .is_some_and(|(_, event)| *event == Event::Another)
                    {
                        found = None;
                    }
                }
                Event::Another if found.is_some() => {}
                Event::Another | Event::Retracts => found = Some((place.clone(), event)),
            });
            near = near && turned;
            open = turned.then_some(place);
        }
    }
    // "42. Wait, no."
    let open = open.filter(|_| given.kind != Kind::Verdict);
    found.map(|(place, _)| place).or(open)
}
