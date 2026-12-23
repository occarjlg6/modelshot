//! What a reply says after its answer. It can confirm the answer, give another
//! one or take it back.
use super::{
    find::parting,
    kind::{Kind, MARKS, affirms, alone, bare, differs, figure, kind, signed, supposes, words},
    said::{clauses, follows, known, negates, noun, said, sentences, vague, verdict},
    same::{DENY, Known, short},
    words::{
        ABOUT, BAD, CHECKS, CONCLUDES, DOUBTS, GERMAN, GOOD, HAVE, LABELS, LANGUAGES, List, MAYBE,
        NO, NONE, OPENERS, OTHERS, REGRETS, SHOULD, STEPS, SURE, TITLES, TURNS, UNSURE, YES,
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
    /// "Yes, that is right."
    Settles,
    /// Another value, which can also be a step on the way, as in "So it is 41".
    Another,
    /// "That is wrong" and "It should be 41".
    Retracts,
}

/// How the start of a sentence goes back on the answer before it.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Turn {
    Never,
    /// "No, ..." and "Maybe ...", which can also explain the answer.
    Maybe,
    /// "Actually, ...", which needs another answer in its own sentence.
    Here,
    /// "Wait, ...", after which another answer can also stand later.
    Doubt,
    /// "I was wrong."
    Regret,
}

/// What stands around a sentence.
struct Place {
    /// It is the first one after the answer.
    near: bool,
    /// It is the last one.
    last: bool,
    /// How the sentence before it begins, if that says no more, as "Wait, no."
    turned: Turn,
    /// It follows a question.
    asked: bool,
    /// How a sentence before it began to correct the answer.
    doubt: Turn,
}

/// Whether a sentence only calls the answer before it wrong, as in "But that is
/// incorrect" and "No, that is wrong, it is 43". Only after a `turn` does "None
/// of these fits" speak of the answer.
fn refutes(text: &str, turn: bool) -> bool {
    let none = if turn { &NONE } else { &UNSURE };
    for clause in clauses(text) {
        let words = words(clause);
        let lists = [&ABOUT, &BAD, &GOOD, &UNSURE, none];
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
            has(&BAD) || has(&UNSURE) || has(none)
        } {
            return true;
        }
    }
    false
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

/// Whether a sentence only calls the answer before it right, as in "Yes, that
/// is correct."
pub(super) fn settles(text: &str) -> bool {
    let words = words(text);
    let has = |list: &List| words.iter().any(|(_, word)| list.has(word));
    let lists = [&ABOUT, &GOOD, &YES, &SURE];
    let known = (0..words.len()).all(|at| known(text, &words, at, &lists));
    let denied = (0..words.len()).any(|at| negates(&words, at));
    known && !denied && lists[1..].iter().any(|list| has(list))
}

/// The names in a text, as Ben in "it was Ben", or the letters of its options,
/// as C in "option C fits better". A `whole` text begins a sentence.
fn named(text: &str, letters: bool, whole: bool) -> Vec<&str> {
    let all = words(text);
    let is = |at: usize, list: &List| all.get(at).is_some_and(|(_, word)| list.has(word));
    // Every noun has a capital letter there.
    let german = !letters && (0..all.len()).any(|at| is(at, &GERMAN));
    let counts = |at: &usize| {
        let (place, word) = &all[*at];
        let name = &text[place.clone()];
        let from = at.checked_sub(1).map_or(0, |at| all[at].0.end);
        let gap = &text[from..place.start];
        // Every first word has one, too.
        let begins = *at == 0 && whole || gap.contains([':', '.']);
        let named = match begins {
            true => at + 1 == all.len() || is(at + 1, &HAVE),
            false => !german || *at == 0 || is(at - 1, &HAVE),
        };
        let one = name.chars().nth(1).is_none();
        let capital = name.starts_with(char::is_uppercase) && word != "i";
        capital && one == letters && named && !TITLES.has(word)
    };
    let found = (0..all.len()).filter(counts);
    found.map(|at| &text[all[at].0.clone()]).collect()
}

/// What a sentence says of something, as "invalid" in "The argument is
/// invalid."
fn predicate(text: &str) -> Option<&str> {
    let words = words(text);
    let verb = |word: &str| word == "was" || LANGUAGES.iter().any(|l| l.verbs.has(word));
    let (place, _) = words.iter().rfind(|(_, word)| verb(word))?;
    let end = text[place.end..].trim_matches(|c| MARKS.contains(&c) || ",:;.!?—".contains(c));
    (!end.is_empty()).then_some(end)
}

/// An answer, with what a later sentence is compared with.
struct Given<'a> {
    text: &'a str,
    kind: Kind,
    known: Known,
    /// It is only the place of an answer that is not known here.
    blank: bool,
}

impl Given<'_> {
    /// Whether the answer is the letter of an option. "A" is one, and "a" can be
    /// an article.
    fn option(&self) -> bool {
        self.kind == Kind::Letter && bare(self.text).starts_with(char::is_uppercase)
    }

    /// Whether a value is the answer again, as in "B, which breathes air".
    fn again(&self, value: &str) -> bool {
        let article = || bare(value).starts_with("a ");
        self.known.repeats(value) && !(self.option() && article())
    }

    /// Whether another value can take the place of the answer.
    fn other(&self, value: &str) -> bool {
        differs(value, self.text) && !self.known.has(value) && !self.again(value)
    }

    /// Whether a value is the end of the same calculation. 6 weeks after 42
    /// days is the same time.
    fn comparable(&self, value: &str) -> bool {
        let unit = |text: &str| words(text).into_iter().map(|(_, word)| word).next();
        self.kind != Kind::Number
            || figure(value).is_some() == figure(self.text).is_some()
                && unit(value).is_none_or(|new| unit(self.text).is_none_or(|old| new == old))
    }

    /// Whether a part of a sentence has the answer and denies nothing.
    fn mentions(&self, part: &str) -> bool {
        let letters = || named(part, true, true);
        let stands = match self.option() {
            true => letters().iter().any(|name| self.known.repeats(name)),
            false => self.known.stands_in(part),
        };
        let denies = |text: &str| {
            let words = words(text);
            (0..words.len()).any(|at| negates(&words, at))
        };
        stands && (!denies(part) || denies(self.text))
    }

    /// What a sentence with nothing but a value says about the answer.
    fn weigh(&self, text: &str, turn: bool, place: &Place) -> Option<Event> {
        let said = said(text)?;
        let says = said.stated || said.amends || said.concludes || said.wrong || said.denied;
        if !(turn || place.doubt >= Turn::Here || says) {
            return None;
        }
        let corrects = (turn || said.amends) && !said.wrong && !said.denied;
        // "Ana, Ben. Actually, Ana, Ben, Eva."
        let items = |text: &str| text.split(',').count();
        if corrects && items(said.value) > items(self.text) && !self.known.is(said.value) {
            return Some(Event::Retracts);
        }
        let (repeats, number) = (self.again(said.value), self.kind == Kind::Number);
        // "So B is false" can answer "Which one is false?".
        let judges = turn || number;
        if repeats || !self.option() && self.known.stands_in(said.value) {
            return match (said.wrong, said.denied) {
                (true, _) => judges.then_some(Event::Retracts),
                // "It is not 43 but 42."
                (false, true) => repeats.then_some(Event::Retracts),
                // "Wait, Goran left early."
                (false, false) if turn && !number && !said.stated && !self.known.is(said.value) => {
                    Some(Event::Mentions)
                }
                (false, false) => Some(Event::Confirms),
            };
        }
        if said.wrong || said.denied {
            return None;
        }
        let (new, vague) = (kind(said.value), vague(said.value));
        // "42 minutes. Actually, it is one hour." In "That seems low, but it is
        // right" the value is none.
        let ends = text.trim_end_matches(|c: char| !c.is_alphanumeric());
        let brief = said.value.split(' ').count() <= 3 && ends.ends_with(said.value) && !vague;
        let any = said.stated && brief && !matches!(self.kind, Kind::Letter | Kind::Verdict);
        let other = self.other(said.value);
        if turn && (other || any) || other && said.amends && new != Kind::Word {
            return Some(Event::Retracts);
        }
        // "That makes 43" after "Sorry, I forgot the driver."
        let comes = match place.doubt {
            Turn::Never | Turn::Maybe => false,
            Turn::Here => says || said.given,
            _ => says || said.given || place.last || new == Kind::Number,
        };
        let comes = comes && !vague || said.concludes && new != Kind::Word;
        (other && comes && self.comparable(said.value)).then_some(Event::Another)
    }

    /// Whether a sentence has another value in place of the answer, as in "Ben
    /// has the key" and "42 - 2 = 40". A `whole` one begins with no other word.
    fn rivals(&self, text: &str, whole: bool) -> bool {
        if self.kind == Kind::Number {
            let results = text.split('=').skip(1).map(str::trim);
            let results: Vec<_> = results.filter(|value| figure(value).is_some()).collect();
            if let Some(last) = results.last() {
                let again = results.iter().any(|value| self.known.repeats(value));
                // "Let me check: 42 / 7 = 6."
                let checks = words(text).iter().any(|(_, word)| CHECKS.has(word));
                return self.other(last) && !again && !checks;
            }
        }
        let first = |part: &str| {
            let words = words(part);
            words.iter().take(3).any(|(_, word)| CONCLUDES.has(word))
        };
        // "Ana left early, so Ben has the key."
        let end = clauses(text).filter(|part| first(part)).last();
        let text = end.unwrap_or(text);
        if clauses(text).any(|part| self.mentions(part)) {
            return false;
        }
        match self.kind {
            Kind::Number => text.split([' ', '—']).any(|word| {
                let word = word.trim_matches(|c: char| !c.is_alphanumeric());
                figure(word).is_some() || self.other(word)
            }),
            Kind::Letter | Kind::Name => {
                let names = named(text, self.kind == Kind::Letter, whole);
                names.iter().any(|name| self.other(name))
            }
            Kind::Word => predicate(text).is_some_and(|end| self.unlike(end)),
            Kind::Verdict => false,
        }
    }

    /// Whether the end of a sentence says something else than the answer, as
    /// "invalid" and "not valid" do for "valid".
    fn unlike(&self, end: &str) -> bool {
        let size = |text: &str| text.split(' ').count();
        let (no, rest) = end.split_once(' ').unwrap_or_default();
        let denied = DENY.contains(&&*no.to_lowercase()) && self.known.repeats(rest);
        let same = self.known.has(end) || self.known.repeats(end);
        let alike = kind(end) == Kind::Word && size(end) == size(self.text);
        denied || alike && !vague(end) && !same
    }

    /// The words with which a sentence goes back on the answer, and what
    /// follows them.
    fn turn<'a>(&self, text: &'a str, before: Turn) -> (Turn, &'a str) {
        let lists = [
            (&REGRETS, Turn::Regret),
            (&DOUBTS, Turn::Doubt),
            (&TURNS, Turn::Here),
            (&MAYBE, Turn::Maybe),
        ];
        let (mut turn, mut rest) = (before, text);
        loop {
            let start = signed(rest);
            let start = follows(start, &OPENERS).map_or(start, signed);
            let found = lists.iter().find_map(|(list, new)| {
                let after = follows(start, list)?;
                let word = start[..start.len() - after.len()].to_lowercase();
                let next = after.trim_start();
                let ends = next.is_empty()
                    || next.starts_with(['—', '-', '('])
                    || after.starts_with([',', '.', ';', ':', '!']);
                (ends || !LABELS.has(&word)).then_some((after, *new, NO.has(&word)))
            });
            let Some((after, new, no)) = found else {
                return (turn, rest);
            };
            // "Yes. Wait, no: Ana sits there."
            let both = no && turn > Turn::Never && affirms(self.text);
            turn = match both && self.kind == Kind::Verdict {
                true => Turn::Regret,
                false if new > turn => new,
                false => turn,
            };
            rest = after;
        }
    }

    /// What a sentence after an answer says about it. Returns how it goes back
    /// on the answer, and whether it says no more.
    fn events(&self, sentence: &str, place: &Place, mut note: impl FnMut(Event)) -> (Turn, bool) {
        let text = signed(sentence);
        let verdicts = self.kind == Kind::Verdict;
        let doubt = place.doubt >= Turn::Doubt && !place.asked;
        if verdicts && (place.near || doubt) && kind(text) == Kind::Verdict {
            let other = self.other(text);
            if other || !place.near {
                note(match (other, place.near) {
                    (true, true) => Event::Retracts,
                    (true, false) => Event::Another,
                    (false, _) => Event::Settles,
                });
                return (Turn::Never, false);
            }
        }
        // "False. This is wrong." judges what was asked.
        let judged = verdicts || words(self.text).iter().any(|(_, word)| BAD.has(word));
        let rather = follows(text, &TURNS).is_some();
        if let Some(rest) = follows(text, &OTHERS).filter(|_| place.near && !rather) {
            let rest = rest.trim_start();
            let few = rest.split_whitespace().count() <= 3;
            if kind(rest) == self.kind && few && !self.known.stands_in(rest) {
                note(Event::Retracts);
            }
            return (Turn::Never, false);
        }
        let judge = |text: &str| {
            let yes = verdict(text).filter(|_| verdicts)?;
            Some(match yes == affirms(self.text) {
                true => Event::Confirms,
                false => Event::Another,
            })
        };
        // "Yes. … So no."
        if let Some(event) = judge(text) {
            note(event);
            return (Turn::Never, false);
        }
        let (turn, rest) = self.turn(text, place.turned);
        let turns = turn > Turn::Never;
        if conditional(rest) || sentence.trim_end().ends_with('?') {
            return (turn, false);
        }
        // "No. Actually, yes: the second condition holds."
        if turns && verdicts && self.other(bare(rest)) {
            note(Event::Retracts);
            return (turn, false);
        }
        if let Some(event) = self.weigh(rest, turns, place) {
            note(event);
            let confirms = event == Event::Confirms;
            return (if confirms { Turn::Never } else { turn }, false);
        }
        if turn == Turn::Regret || (place.near || turns) && !judged && refutes(rest, turns) {
            note(Event::Retracts);
        } else if settles(rest) {
            note(Event::Settles);
            return (Turn::Never, false);
        }
        // "Total: 43"
        if let Some((name, value)) = rest.split_once(": ")
            && let [(_, word)] = &words(name)[..]
            && LANGUAGES.iter().any(|l| l.others.has(word))
        {
            if self.again(value) {
                note(Event::Confirms);
                return (Turn::Never, false);
            }
            if self.other(value) && alone(value) && self.comparable(value) {
                note(Event::Another);
                return (turn, false);
            }
        }
        let parts: Vec<_> = clauses(rest).flat_map(amended).collect();
        let only =
            |part: &str| said(part).is_some_and(|said| said.value.len() == part.trim().len());
        let step = follows(text, &STEPS).is_some();
        let (mut found, mut settled) = (false, false);
        for (at, part) in parts.iter().enumerate() {
            // "3, 4, 35" is a list and has no answer of its own.
            let list = only(part) && (at + 1 < parts.len() || at > 0 && only(parts[at - 1]));
            let event = self.weigh(part, turns, place).filter(|_| !list);
            // "Wait, the second condition fails, so no."
            let goes_back = turn.max(place.doubt) >= Turn::Here;
            let event = event.or_else(|| judge(part).filter(|_| goes_back));
            let event = event.filter(|event| !step || *event != Event::Another);
            found |= event.is_some();
            settled |= event.is_none() && settles(part);
            match event {
                Some(event) => note(event),
                None if self.mentions(part) => note(Event::Mentions),
                None if settled => note(Event::Settles),
                None => {}
            }
        }
        let number = self.kind == Kind::Number && turns;
        let later = place.doubt >= Turn::Doubt && place.last && turn != Turn::Maybe;
        let back = (number || turn >= Turn::Here || later) && !found && !self.blank;
        if back && self.rivals(rest, rest.len() == text.len()) {
            note(Event::Another);
        }
        // "Wait, let me check: 6 × 7 = 42."
        let result = rest.rsplit_once('=').map(|(_, value)| value.trim());
        settled |= result.is_some_and(|value| self.known.repeats(value));
        let turn = if settled { Turn::Never } else { turn };
        (turn, turns && bare(rest).is_empty())
    }
}

/// The place after an answer that takes it back or gives another one, as in
/// "The answer is 42. Actually, 41." What stands later counts more. The text of
/// a `blank` answer is not known.
pub(super) fn retraction(
    text: &str,
    lines: &[Range<usize>],
    answer: &Range<usize>,
    blank: bool,
) -> Option<Range<usize>> {
    let given = &text[answer.clone()];
    let given = &given[..short(given).len()];
    let from = answer.start + given.len();
    let given = Given {
        text: given,
        kind: kind(given),
        known: Known::new(given),
        blank,
    };
    let first = lines.partition_point(|line| line.end < from);
    let end = text.floor_char_boundary(from + LONG);
    let lines = lines[first..].iter().take_while(|line| line.end <= end);
    let all = lines.flat_map(|line| sentences(text, line.start.max(from)..line.end));
    let all: Vec<_> = all.collect();
    let last = all.iter().rposition(|at| !parting(&text[at.clone()]));
    let mut place = Place {
        near: true,
        last: false,
        turned: Turn::Never,
        asked: false,
        doubt: Turn::Never,
    };
    let mut found: Option<(Range<usize>, Event)> = None;
    let mut open = None;
    for (i, at) in all.into_iter().enumerate() {
        place.last = Some(i) == last;
        let sentence = &text[at.clone()];
        let mut settled = false;
        let (turn, bare) = given.events(sentence, &place, |event| match event {
            Event::Settles => settled = true,
            Event::Confirms => (settled, found) = (true, None),
            Event::Mentions => {
                settled = true;
                found.take_if(|(_, event)| *event == Event::Another);
            }
            Event::Another if found.is_some() => {}
            Event::Another | Event::Retracts => found = Some((at.clone(), event)),
        });
        place = Place {
            near: place.near && bare,
            last: false,
            turned: if bare { turn } else { Turn::Never },
            asked: sentence.trim_end().ends_with('?'),
            doubt: match settled {
                _ if blank => Turn::Never,
                true => turn,
                false => turn.max(place.doubt),
            },
        };
        open = bare.then_some(at);
    }
    // "42. Wait, no."
    let open = open.filter(|_| given.kind != Kind::Verdict);
    found.map(|(place, _)| place).or(open)
}
