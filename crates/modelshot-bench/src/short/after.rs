//! What a reply says after its answer. It can confirm the answer, give another
//! one or take it back.
use super::{
    find::parting,
    kind::{
        Kind, MARKS, affirms, alone, bare, differs, figure, joined, kind, signed, supposes, words,
    },
    said::{
        Says, claims, clauses, ending, follows, judged, known, listing, negates, noun, said,
        sentences, truth, vague, verdict,
    },
    same::{CHANGES, DENY, Known, items, option, short, value},
    words::{
        ABOUT, AMENDS, BAD, CHECKS, CONCLUDES, DOUBTS, GERMAN, GOOD, HAVE, INSTEAD, LABELS,
        LANGUAGES, List, MAYBE, NO, NONE, OPENERS, OTHERS, REGRETS, SHOULD, STEPS, SURE, TITLES,
        TURNS, UNSURE, YES,
    },
};
use std::ops::Range;

/// How much of a reply is read after its answer.
const LONG: usize = 1 << 15;

/// What a sentence says about the answer before it.
#[derive(Clone, Copy, PartialEq)]
enum Event<'a> {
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
    /// What it says of an option after the letter of one, see `Note`.
    Notes(&'a str, Says),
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
struct Place<'a> {
    /// It is the first one after the answer.
    near: bool,
    /// It is the last one.
    last: bool,
    /// How the sentence before it begins, if that says no more, as "Wait, no."
    turned: Turn,
    /// The sentence before it, if that is a question.
    asked: Option<&'a str>,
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
        let refuted = match denied {
            true => has(&GOOD) || answer,
            false => has(&BAD) || has(&UNSURE) || has(none),
        };
        if refuted {
            return true;
        }
    }
    false
}

/// A part of a sentence, cut where it begins to correct an answer, as in "on
/// reflection it should be 43". Only `after` a doubt can the words before that
/// name something, as in "the sum must be 180".
fn amended(part: &str, after: bool) -> impl Iterator<Item = &str> {
    let small = part.to_lowercase();
    let at = SHOULD.iter().filter_map(|words| small.find(words)).min();
    let at = at.filter(|&at| after || !small[..at].contains(char::is_alphabetic));
    let (one, other) = part.split_at_checked(at.unwrap_or(0)).unwrap_or(("", part));
    [one, other].into_iter().filter(|part| !part.is_empty())
}

/// Whether a German sentence owns a mistake, as "Ich habe eine Zeile übersehen."
/// does. The verb that tells it stands at its end.
fn slips(text: &str) -> bool {
    const VERBS: [&str; 9] = [
        "übersehen",
        "vergessen",
        "ausgelassen",
        "übersprungen",
        "verwechselt",
        "verrechnet",
        "verzählt",
        "verlesen",
        "vertan",
    ];
    let words = words(text);
    let [(_, who), (_, has), .., (_, verb)] = &words[..] else {
        return false;
    };
    let owns = who == "ich" && ["habe", "hatte"].contains(&&**has);
    let denied = (0..words.len()).any(|at| negates(&words, at));
    owns && VERBS.contains(&&**verb) && !denied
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
        let part = one && joined(&text[place.end..]);
        let capital = name.starts_with(char::is_uppercase) && word != "i" && !part;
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

/// Words that put one value in the place of another, as in "Sunday in place of
/// Saturday".
const SWAPS: [&str; 7] = [
    "place", "lugar", "vez", "lieu", "statt", "anziché", "invece",
];

/// Whether a sentence gives an answer again and no other one, as "Ana came
/// second" and "There are 42 chairs" do.
pub(super) fn restates(sentence: &str, answer: &str) -> bool {
    let given = Given::new(answer, false);
    let words = words(sentence);
    let lists = [
        &AMENDS, &CONCLUDES, &TURNS, &DOUBTS, &UNSURE, &BAD, &OTHERS, &INSTEAD,
    ];
    let turned = |at: usize| {
        let word = &*words[at].1;
        // "It would be 42 without the driver."
        let changes = given.kind == Kind::Number && CHANGES.contains(&word);
        let turns = SWAPS.contains(&word) || lists.iter().any(|list| list.has(word));
        changes || turns || supposes(word) || negates(&words, at)
    };
    let same = match given.kind {
        Kind::Letter => false,
        Kind::Number => {
            let at = sentence.find(|c: char| c.is_ascii_digit());
            figure(&sentence[at.unwrap_or(0)..]) == figure(answer)
        }
        // "Ana came second" and "The winner is Ana", but not "Ben beat Ana".
        Kind::Name => {
            let ends = predicate(sentence).is_some_and(|end| given.known.is(end));
            let names = named(sentence, false, true);
            let other = names.iter().any(|name| given.other(name));
            (ends || given.known.repeats(sentence)) && !other
        }
        Kind::Word | Kind::Verdict => true,
    };
    let size = |text: &str| text.split(' ').count();
    let more = size(sentence) > size(answer) + 1 && clauses(sentence).count() == 1;
    same && more && !(0..words.len()).any(turned) && given.known.alone_in(sentence)
}

/// An answer, with what a later sentence is compared with.
struct Given<'a> {
    text: &'a str,
    kind: Kind,
    known: Known,
    /// Whether it is a list, as in "Ana, Ben".
    several: bool,
    items: Vec<String>,
    /// It is only the place of an answer that is not known here.
    blank: bool,
}

impl<'a> Given<'a> {
    fn new(text: &'a str, blank: bool) -> Self {
        Self {
            text,
            kind: kind(text),
            known: Known::new(text),
            several: items(text).len() > 1,
            items: listing(text),
            blank,
        }
    }

    /// Whether a list has the whole answer and more, as "Ana, Ben and Eva" has
    /// "Ana, Ben".
    fn grows(&self, value: &str) -> bool {
        let list = listing(value);
        // "Ana, who left early" is no list.
        let alike = || items(value).iter().all(|item| kind(item) == self.kind);
        list.len() > self.items.len()
            && self.items.iter().all(|item| list.contains(item))
            && (self.several || alike())
    }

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
        // "Ana first, Ben second" tells the order of "Ana, Ben".
        let item = self.several && items(value).len() == 1;
        differs(value, self.text)
            && !self.known.has(value)
            && !self.again(value)
            && !(item && Known::holds_any(value, &self.items))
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

    /// Whether a part of a sentence with the answer comes to it again, as "3 ×
    /// 3 × 9 = 81" and "so 9.8 is the larger one" do.
    fn comes(&self, part: &str) -> bool {
        let result = part.rsplit_once('=').map(|(_, value)| value.trim());
        if result.is_some_and(|value| self.known.repeats(value)) {
            return true;
        }
        let concludes = words(part).iter().any(|(_, word)| CONCLUDES.has(word));
        let values = || part.split([' ', '—']).filter(|word| figure(word).is_some());
        let only = match self.kind {
            Kind::Number => values().all(|word| self.again(word)),
            Kind::Letter | Kind::Name => {
                let names = named(part, self.kind == Kind::Letter, false);
                names.iter().all(|name| !self.other(name))
            }
            Kind::Word | Kind::Verdict => true,
        };
        concludes && only
    }

    /// What a sentence with nothing but a value says about the answer.
    fn weigh<'t>(&self, text: &'t str, turn: bool, place: &Place) -> Option<Event<'t>> {
        let said = said(text)?;
        let says = said.stated || said.amends || said.concludes || said.wrong || said.denied;
        if !(turn || place.doubt >= Turn::Here || says) {
            return None;
        }
        // "The sum must be 180" after "The answer is: 90".
        let explains = said.must && !turn && place.doubt < Turn::Here;
        if explains && said.other {
            return None;
        }
        // "Ana, Ben. Actually, Ana, Ben, Eva."
        let corrects = turn || said.amends;
        let comes = place.doubt >= Turn::Here || self.several && said.concludes;
        if (corrects || comes) && !said.wrong && !said.denied && self.grows(said.value) {
            return Some(match corrects {
                true => Event::Retracts,
                false => Event::Another,
            });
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
            return Some(match explains {
                true => Event::Another,
                false => Event::Retracts,
            });
        }
        // "That makes 43" after "Sorry, I forgot the driver."
        let gives = says || said.given || self.several && items(said.value).len() > 1;
        let comes = match place.doubt {
            Turn::Never | Turn::Maybe => false,
            Turn::Here => gives,
            _ => gives || place.last || new == Kind::Number,
        };
        let comes = comes && !vague || said.concludes && new != Kind::Word;
        (other && comes && self.comparable(said.value)).then_some(Event::Another)
    }

    /// What a sentence names beside the letter of an option, as in "C. It is the
    /// shark."
    fn names<'t>(&self, text: &'t str, turn: bool, place: &Place) -> Option<Event<'t>> {
        let said = said(text).filter(|_| self.option())?;
        // "The total is 43" can explain the answer.
        let near = place.near && said.stated && (!said.other || said.amends);
        let says = near || turn || place.doubt >= Turn::Here || said.concludes;
        let clear = !said.wrong && !said.denied && !vague(said.value);
        let names = says && clear && kind(said.value) != Kind::Letter;
        names.then_some(Event::Notes(said.value, Says::Chosen))
    }

    /// What a sentence says of the letter of an option, as in "C is correct" and
    /// "B is false, because it has gills".
    fn judges<'t>(&self, text: &'t str, turn: bool, place: &Place) -> Option<Event<'t>> {
        let (letter, says) = judged(short(text)).filter(|_| self.option())?;
        let counts = match (self.other(letter), says) {
            (true, Says::Chosen) => place.near || turn || place.doubt >= Turn::Here,
            (true, _) => true,
            (false, says) => matches!(says, Says::Right(false) | Says::True(false)),
        };
        counts.then_some(Event::Notes(letter, says))
    }

    /// What a sentence or a part of one says about the answer, if it has no
    /// other word.
    fn says<'t>(&self, text: &'t str, turn: bool, place: &Place) -> Option<Event<'t>> {
        let judged = self.judges(text, turn, place);
        // After "Actually", the question is not needed.
        let first = judged.filter(|_| !turn);
        first.or_else(|| self.weigh(text, turn, place)).or(judged)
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
                let item = self.several && self.known.has(word);
                !item && (figure(word).is_some() || self.other(word))
            }),
            Kind::Letter | Kind::Name => {
                let names = named(text, self.kind == Kind::Letter, whole);
                names.iter().any(|name| self.other(name))
            }
            Kind::Word => predicate(text).is_some_and(|end| self.unlike(end)),
            Kind::Verdict => false,
        }
    }

    /// Whether a sentence speaks of a value that the question before it names,
    /// as in "Is 9 a prime? No, 9 = 3 × 3." The question is not about the answer.
    fn answers(&self, asked: &str, text: &str) -> bool {
        let values = |text: &str| -> Vec<String> {
            let words = text.split([' ', '—']);
            let words = words.map(|word| word.trim_matches(|c: char| !c.is_alphanumeric()));
            let digits = |word: &&str| word.starts_with(|c: char| c.is_ascii_digit());
            words.filter(digits).map(str::to_owned).collect()
        };
        let named = values(asked);
        !self.known.stands_in(asked) && values(text).iter().any(|value| named.contains(value))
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
    fn turn<'t>(&self, text: &'t str, before: Turn) -> (Turn, &'t str) {
        let lists = [
            (&REGRETS, Turn::Regret),
            (&DOUBTS, Turn::Doubt),
            (&TURNS, Turn::Here),
            (&MAYBE, Turn::Maybe),
        ];
        let (mut turn, mut rest) = (before, text);
        loop {
            let mut start = signed(rest);
            while let Some(after) = follows(start, &OPENERS) {
                start = signed(after);
            }
            let found = lists.iter().find_map(|(list, new)| {
                let after = follows(start, list)?;
                let word = start[..start.len() - after.len()].to_lowercase();
                let next = after.trim_start();
                let ends = next.is_empty()
                    || next.starts_with(['—', '-', '('])
                    || after.starts_with([',', '.', ';', ':', '!']);
                (ends || !LABELS.has(&word)).then_some((after, *new, NO.has(&word)))
            });
            let slip = || {
                let first = clauses(start).next().filter(|first| slips(first))?;
                Some((&start[first.len()..], Turn::Doubt, false))
            };
            let Some((after, new, no)) = found.or_else(slip) else {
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
    fn events<'t>(
        &self,
        sentence: &'t str,
        place: &Place,
        mut note: impl FnMut(Event<'t>),
    ) -> (Turn, bool) {
        let text = signed(sentence);
        let verdicts = self.kind == Kind::Verdict;
        let doubt = place.doubt >= Turn::Doubt && place.asked.is_none();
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
            // "O Pedro saiu cedo." has the Portuguese article.
            let article = text[..text.len() - rest.len()].trim_end().len() == 1;
            let most = match article && self.kind != Kind::Number {
                true => 1,
                false => 3,
            };
            let few = rest.split_whitespace().count() <= most;
            let other = kind(rest) == self.kind && few && !self.known.stands_in(rest);
            if other {
                note(Event::Retracts);
            }
            if other || !article {
                return (Turn::Never, false);
            }
        }
        let judge = |text: &str, after: bool| {
            let yes = verdict(text, after).filter(|_| verdicts)?;
            Some(match yes == affirms(self.text) {
                true => Event::Confirms,
                false => Event::Another,
            })
        };
        // "Yes. … So no."
        if let Some(event) = judge(text, false) {
            note(event);
            return (Turn::Never, false);
        }
        // "B. No, it has gills" can name the option "B) No".
        let start = clauses(short(text)).next();
        let start = start.filter(|_| place.near && self.option());
        let told = start.and_then(truth);
        if let Some((word, _)) = told {
            note(Event::Notes(word, Says::Chosen));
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
        if let Some(event) = self.says(rest, turns, place) {
            note(event);
            let confirms = event == Event::Confirms;
            return (if confirms { Turn::Never } else { turn }, false);
        }
        // "B. It is false" can name the option "B) False".
        let truth = truth(rest).filter(|_| self.option() && turn < Turn::Regret);
        if let Some((word, holds)) = truth.filter(|(_, holds)| turns || place.near && !holds) {
            note(Event::Notes(word, Says::Right(holds)));
            if holds {
                note(Event::Settles);
            }
            return (if holds { Turn::Never } else { turn }, false);
        }
        if turn == Turn::Regret || (place.near || turns) && !judged && refutes(rest, turns) {
            note(match told.filter(|_| turn < Turn::Regret) {
                Some((word, _)) => Event::Notes(word, Says::Right(false)),
                None => Event::Retracts,
            });
        } else if settles(rest) {
            note(Event::Settles);
            return (Turn::Never, false);
        } else if let Some(event) = self.names(rest, turns, place) {
            note(event);
            return (turn, false);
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
        // "So A, C and D are wrong."
        let others = said(rest).filter(|said| said.wrong || said.denied);
        if let Some(said) = others.filter(|said| said.value.contains(", ")) {
            if self.mentions(said.value) {
                note(Event::Retracts);
            }
            return (turn, false);
        }
        if self.several {
            let checks = words(rest).iter().any(|(_, word)| CHECKS.has(word));
            // "Let me check the numbers: 3, 5, 8, 9."
            let says = |list: &&str| !checks || said(list).is_some_and(|said| said.stated);
            let list = ending(rest).filter(says);
            // "The primes are 3, 5."
            let event = match self.known.listed_in(signed(rest)) {
                true => Some(Event::Mentions),
                false => list.and_then(|list| self.weigh(list, turns, place)),
            };
            event.into_iter().for_each(&mut note);
            if event.is_some() || checks {
                return (turn, false);
            }
        }
        let after = turns || place.doubt >= Turn::Here;
        let parts = clauses(rest).flat_map(|part| amended(part, after));
        let parts: Vec<_> = parts.collect();
        let only =
            |part: &str| said(part).is_some_and(|said| said.value.len() == part.trim().len());
        let step = follows(text, &STEPS).is_some();
        // "It is warm" in "B. It is warm, so it is the dolphin" is no answer.
        // "It is C" in "B. Incorrect, it is C" is one.
        let within = Place {
            near: told.is_some(),
            ..*place
        };
        let (mut found, mut settled) = (false, false);
        for (at, part) in parts.iter().enumerate() {
            // "3, 4, 35" is a list and has no answer of its own.
            let list = only(part) && (at + 1 < parts.len() || at > 0 && only(parts[at - 1]));
            let event = self.says(part, turns, &within).filter(|_| !list);
            // "Wait, the second condition fails, so no."
            let goes_back = turn.max(place.doubt) >= Turn::Here;
            let event =
                event.or_else(|| judge(part, goes_back).filter(|_| goes_back || claims(part)));
            let event = event.filter(|event| !step || *event != Event::Another);
            found |= event.is_some();
            settled |= event.is_none() && settles(part);
            match event {
                Some(event) => note(event),
                None if self.mentions(part) => note(match self.comes(part) {
                    true => Event::Confirms,
                    false => Event::Mentions,
                }),
                None if settled => note(Event::Settles),
                None => self
                    .names(part, turns, &within)
                    .into_iter()
                    .for_each(&mut note),
            }
        }
        let number = self.kind == Kind::Number && turns;
        let later = place.doubt >= Turn::Doubt && place.last && turn != Turn::Maybe;
        let back = (number || turn >= Turn::Here || later) && !found && !self.blank;
        // "Could it be 43? No, 43 is a prime."
        let asked = place.asked.is_some_and(|asked| self.answers(asked, rest));
        if back && !asked && self.rivals(rest, rest.len() == text.len()) {
            note(Event::Another);
        }
        // "Wait, let me check: 6 × 7 = 42."
        let result = rest.rsplit_once('=').map(|(_, value)| value.trim());
        settled |= result.is_some_and(|value| self.known.repeats(value));
        let turn = if settled { Turn::Never } else { turn };
        (turn, turns && bare(rest).is_empty())
    }
}

/// What a sentence after the letter of an option says of an option, as in "C.
/// Wait, it is the shark" and "C. A is false." Only the question tells what this
/// means for the answer.
pub(super) struct Note<'a> {
    pub sentence: &'a str,
    /// The letter or the text of the option, or the "false" of "It is false."
    pub name: &'a str,
    pub says: Says,
}

/// How many of these count. The last ones do.
const NOTES: usize = 16;

/// What a reply says after its answer.
pub(super) struct After<'a> {
    /// The place that takes the answer back or gives another one, as in "The
    /// answer is 42. Actually, 41." What stands later counts more.
    pub rival: Option<Range<usize>>,
    pub notes: Vec<Note<'a>>,
}

/// Read what stands after an answer. The text of a `blank` answer is not known.
pub(super) fn after<'a>(
    text: &'a str,
    lines: &[Range<usize>],
    answer: &Range<usize>,
    blank: bool,
) -> After<'a> {
    let whole = &text[answer.clone()];
    let given = &whole[..short(whole).len()];
    // "B. No" and "B. Incorrect" name an option.
    let judges = |name: &str| {
        let word = &words(name)[..];
        let lists = [&YES, &NO, &GOOD, &BAD, &MAYBE];
        matches!(word, [(_, word)] if lists.iter().any(|list| list.has(word)))
    };
    let named = option(whole, false).is_some_and(|(_, name)| judges(name));
    let from = answer.start + if named { whole } else { given }.len();
    // "50 × 2.5 = 125. …" gives 125.
    let result = value(given).filter(|value| figure(value).is_some());
    let given = Given::new(result.unwrap_or(given), blank);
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
        asked: None,
        doubt: Turn::Never,
    };
    let mut found: Option<(Range<usize>, Event)> = None;
    let (mut notes, mut open) = (Vec::<Note>::new(), None);
    for (i, at) in all.into_iter().enumerate() {
        place.last = Some(i) == last;
        let sentence = &text[at.clone()];
        let mut settled = false;
        let (turn, bare) = given.events(sentence, &place, |event| match event {
            Event::Settles => settled = true,
            Event::Confirms => {
                (settled, found) = (true, None);
                notes.clear();
            }
            Event::Mentions => {
                settled = true;
                found.take_if(|(_, event)| *event == Event::Another);
                // "C is true, but B says why."
                notes.retain(|note| note.says != Says::Chosen && note.sentence != sentence);
            }
            Event::Notes(name, says) => notes.push(Note {
                sentence,
                name,
                says,
            }),
            Event::Another if found.is_some() => {}
            Event::Another | Event::Retracts => found = Some((at.clone(), event)),
        });
        place = Place {
            near: place.near && bare,
            last: false,
            turned: if bare { turn } else { Turn::Never },
            asked: sentence.trim_end().ends_with('?').then_some(sentence),
            doubt: match settled {
                _ if blank => Turn::Never,
                true => turn,
                false => turn.max(place.doubt),
            },
        };
        open = bare.then_some(at);
    }
    // "42. Wait, no."
    let mut open = open.filter(|_| given.kind != Kind::Verdict);
    // "B. No." can name the option "B) No".
    if given.option()
        && let Some(sentence) = open.clone().map(|at| &text[at])
        && let Some((name, _)) = truth(signed(sentence))
    {
        open = None;
        notes.push(Note {
            sentence,
            name,
            says: Says::Right(false),
        });
    }
    let rival = found.map(|(place, _)| place).or(open);
    notes.drain(..notes.len().saturating_sub(NOTES));
    After { rival, notes }
}
