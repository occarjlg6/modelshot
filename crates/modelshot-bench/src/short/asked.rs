//! Sentences that repeat the question. "The capital of France is Paris." says
//! nothing but Paris after "What is the capital of France?".
use super::{
    kind::{alone, contradicts, worded},
    measure::{STOPS, like},
    said::{clauses, sentences},
    same::{DENY, JOINS, Known, short, unmarked, verdict},
    trim::{ARTICLES, PLACES, PORTUGUESE},
    units::{EACH, sign},
    words::{
        BE, CONCLUDES, FILLERS, HAVE, KINDS, LANGUAGES, MEASURES, NO, QUESTIONS, VERBS, YES, ranks,
    },
};
use std::ops::Range;

/// Words for "or". The Portuguese "o" is an article.
const OR: [&str; 6] = ["or", "o", "u", "ou", "oder", "oppure"];

/// Verbs that say something if the question has one of them, too, as in "Now
/// she has 8." after "How many apples does she have?"
const HAS: [&str; 27] = [
    "has",
    "have",
    "had",
    "owns",
    "possesses",
    "tiene",
    "tienen",
    "tenía",
    "tenían",
    "posee",
    "ont",
    "avait",
    "possède",
    "hat",
    "haben",
    "hatte",
    "hatten",
    "besitzt",
    "tem",
    "têm",
    "tinha",
    "possui",
    "ha",
    "hanno",
    "aveva",
    "avevano",
    "possiede",
];

/// Parts of German verbs that stand at the end of a sentence.
const APART: [&str; 9] = ["an", "ab", "auf", "aus", "ein", "zu", "los", "statt", "vor"];

/// What stands for the verb of a question, as in "Ana did".
const DID: [&str; 4] = ["did", "does", "do", "will"];

/// English nouns that say nothing in another language, and words that only an
/// English question has.
const NOUNS: [&str; 6] = ["hat", "die", "war", "son", "den", "nun"];
const ENGLISH: [&str; 9] = [
    "the", "who", "what", "which", "where", "when", "how", "whose", "why",
];

/// Parts of words that a question about the forms of a word has. In "The plural
/// of box is boxes" the answer is one of them.
const GRAMMAR: [&str; 20] = [
    "verb", "tense", "particip", "partizip", "infinit", "onjug", "oniug", "prét", "pretér", "prät",
    "past", "pasado", "plur", "singul", "compara", "kompara", "superla", "noun", "djecti", "djeti",
];

/// Words that join two nouns, as in "the capital of France".
const OF: [&str; 17] = [
    "of", "de", "del", "d", "du", "des", "von", "vom", "do", "da", "dos", "das", "di", "della",
    "dell", "dei", "delle",
];

/// Words before who did something, as in "It was painted by Leonardo". Those
/// after the first two do so only beside one of `PASSIVE`.
const BY: [&str; 11] = [
    "by", "par", "por", "pelo", "pela", "von", "vom", "da", "dal", "dalla", "durch",
];
const PASSIVE: [&str; 13] = [
    "fue", "fueron", "sido", "wurde", "wurden", "worden", "foi", "foram", "stato", "stata", "fu",
    "venne", "furono",
];

/// How many words a sentence can have that is read here, and how many of a
/// question count.
const SENTENCE: usize = 60;
const QUESTION: usize = 2000;

/// How many of the last sentences of a reply can give another answer.
const LATE: usize = 40;

/// A word or a number of a text.
struct Piece<'a> {
    at: Range<usize>,
    text: &'a str,
    small: String,
    number: bool,
    /// Whether it can be the letter of an option, as in "The answer is A". "A
    /// baker" begins with an article.
    letter: bool,
}

impl Piece<'_> {
    fn capital(&self) -> bool {
        self.text.starts_with(char::is_uppercase)
    }

    fn is(&self, words: &[&str]) -> bool {
        words.contains(&&*self.small)
    }

    fn place(&self) -> bool {
        let is = |group: &&str| group.split(' ').any(|word| word == self.small);
        PLACES.iter().any(is)
    }

    /// Whether it says nothing of its own in a sentence that repeats the
    /// question.
    fn fills(&self) -> bool {
        let word = &*self.small;
        FILLERS.has(word) || CONCLUDES.has(word) || self.is(&OF) || self.place()
    }

    /// Whether it says something in a question, as capital and France do in "What
    /// is the capital of France?".
    fn says(&self) -> bool {
        !self.fills() && !QUESTIONS.has(&self.small) && !self.is(&STOPS)
    }
}

/// The words and the numbers of a text. "11:05" and "2,250.50" are one number
/// each.
fn pieces(text: &str) -> Vec<Piece<'_>> {
    let digit = |c: char| c.is_ascii_digit();
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(at) = text[from..].find(char::is_alphanumeric) {
        let start = from + at;
        let rest = &text[start..];
        let number = rest.starts_with(digit);
        let mut signs = rest.char_indices().skip(1);
        let end = signs.find(|&(at, c)| match number {
            true => !digit(c) && !(".,:/-".contains(c) && rest[at + 1..].starts_with(digit)),
            false => !c.is_alphabetic(),
        });
        from = start + end.map_or(rest.len(), |(at, _)| at);
        let word = &text[start..from];
        let mut letters = word.chars();
        let single = letters.next().filter(|_| letters.next().is_none());
        let capital = single.filter(char::is_ascii_uppercase);
        let article = |c| found.is_empty() && worded(c, &text[from..]);
        found.push(Piece {
            at: start..from,
            text: word,
            small: word.to_lowercase(),
            number,
            letter: capital.is_some_and(|c| !article(c)),
        });
    }
    found
}

/// Whether a sentence denies something. The Portuguese "no" is "in the".
fn denies(pieces: &[Piece], portuguese: bool) -> bool {
    let short =
        |at: usize| at > 0 && pieces[at].small == "t" && pieces[at - 1].small.ends_with('n');
    let no = |at: usize| pieces[at].is(&DENY) && !(portuguese && pieces[at].small == "no");
    (0..pieces.len()).any(|at| no(at) || short(at))
}

/// The words of a sentence before the answers that it names, as in "Is it even or
/// odd?" and "Which one breathes air: the tuna or the dolphin?"
fn unlisted<'a, 'b>(text: &str, words: &'b [Piece<'a>], portuguese: bool) -> &'b [Piece<'a>] {
    let asks = words.iter().position(|word| QUESTIONS.has(&word.small));
    let asks = asks.map_or(0, |at| words[at].at.end);
    let or = words
        .iter()
        .rposition(|word| word.is(&OR) && !(portuguese && word.small == "o"));
    let end = or.map_or(text.len(), |at| words[at].at.start);
    let before = text.get(asks..end).unwrap_or_default();
    let list = before
        .rfind(": ")
        .or_else(|| before.find(", ").filter(|_| or.is_some()));
    let list = list
        .map(|at| asks + at)
        .or_else(|| Some(words.get(or?.checked_sub(1)?)?.at.start));
    let list = list.unwrap_or(text.len());
    &words[..words.partition_point(|word| word.at.end <= list)]
}

/// Whether a word of a sentence is one of several names, as in "Which of Ana and
/// Ben came second?". In German every noun has a capital letter.
fn listed(text: &str, words: &[Piece], at: usize) -> bool {
    let name = |at: usize| {
        let word = words.get(at);
        word.is_some_and(|word| word.capital() && word.says())
    };
    let joined = |one: usize| {
        let Some([first, next]) = words.get(one..one + 2) else {
            return false;
        };
        let comma = text[first.at.end..next.at.start].starts_with(',');
        comma && name(one + 1) || next.is(&JOINS) && name(one + 2)
    };
    let before = |back: usize| {
        at.checked_sub(back)
            .is_some_and(|one| name(one) && joined(one))
    };
    name(at) && (joined(at) || before(1) || before(2))
}

/// A word of the sentence that asks.
struct Word {
    text: String,
    /// All its forms, if it is a verb such as take and took.
    forms: &'static str,
    number: bool,
    name: bool,
    /// Whether it is one of several names.
    listed: bool,
    says: bool,
    /// Whether the question asks for it, as day in "On which day does it open?".
    /// An answer such as Monday takes its place.
    asked: bool,
}

impl Word {
    /// Whether a word is another form of this one, as took for take.
    fn forms(&self, word: &str) -> bool {
        self.forms.split(' ').any(|form| form == word)
    }

    /// Whether a word of an answer is this one, maybe in another form.
    fn is(&self, word: &str) -> bool {
        like(&self.text, word) || self.forms(word)
    }
}

/// Which words of the question an answer can repeat.
#[derive(Clone, Copy, PartialEq)]
enum Words {
    /// All but the names and the numbers of its other sentences.
    All,
    /// Those of the sentence that asks.
    Own,
    /// The same without the names of a list, as in "Which of Ana and Ben came
    /// second?".
    Common,
}

/// What is left of a sentence without the words of the question.
struct Left<'a> {
    text: &'a str,
    /// Whether these words say something.
    says: bool,
    /// Whether a verb of the question joins them to it, as in "Carla is the
    /// thief". "C contradicts the text" has another verb.
    joined: bool,
}

/// What a question says, so that its answer can repeat it.
#[derive(Default)]
pub(super) struct Asked {
    /// The sentence that asks, without the answers that it names.
    own: Vec<Word>,
    /// The words of the other sentences, without names and numbers.
    rest: Vec<String>,
    /// The same with the names.
    others: Vec<String>,
    numbers: Vec<String>,
    /// Whether there is a question at all.
    asks: bool,
    /// Whether it has options with letters.
    options: bool,
    denies: bool,
    /// Whether it says "yes or no".
    verdict: bool,
    /// Whether it asks for a form of a word, so that only the word itself is the
    /// one of the question.
    grammar: bool,
    english: bool,
    portuguese: bool,
}

impl Asked {
    /// From the clean text of a question without its options, if it has some.
    pub(super) fn new(question: &str, options: bool) -> Self {
        let mut all = Vec::new();
        let mut start = 0;
        for line in question.split('\n') {
            all.extend(sentences(question, start..start + line.len()));
            start += line.len() + 1;
        }
        let asks = |at: &&Range<usize>| {
            let words = pieces(&question[(*at).clone()]);
            words.len() <= SENTENCE && words.iter().any(Piece::says)
        };
        // "End your reply with the answer" asks for a form.
        let form = |at: &&Range<usize>| {
            let words = pieces(&question[(*at).clone()]);
            let noun = |word: &Piece| LANGUAGES.iter().any(|l| l.nouns.has(&word.small));
            words.iter().any(noun)
        };
        let marked = |at: &&Range<usize>| question[(*at).clone()].ends_with('?');
        let sentence = all.iter().rev().filter(marked).find(asks);
        let sentence = sentence.or_else(|| all.iter().rev().filter(|at| !form(at)).find(asks));
        let words = pieces(question);
        let Some(sentence) = sentence else {
            return Self {
                asks: !words.is_empty(),
                options,
                ..Self::default()
            };
        };
        let text = &question[sentence.clone()];
        let whole = pieces(text);
        let portuguese = whole.iter().any(|word| word.is(&PORTUGUESE));
        let english = whole.iter().any(|word| word.is(&ENGLISH));
        let grammar = |word: &Piece| GRAMMAR.iter().any(|part| word.small.contains(part));
        let grammar = whole.iter().any(grammar);
        let mut asked = false;
        let own = unlisted(text, &whole, portuguese);
        let own = own.iter().enumerate().map(|(at, word)| {
            let says = word.says() || english && word.is(&NOUNS);
            let has = |forms: &&str| !grammar && forms.split(' ').any(|form| form == word.small);
            let own = Word {
                text: word.small.clone(),
                forms: VERBS.iter().find(has).unwrap_or_default(),
                number: word.number,
                name: word.capital() && says,
                listed: listed(text, own, at),
                says,
                asked: asked && says,
            };
            // "Which of the boxes"
            let small = word.is(&ARTICLES) || word.is(&OF);
            asked = QUESTIONS.has(&word.small) || asked && small;
            own
        });
        let own = own.collect();
        let other = |word: &Piece| !sentence.contains(&word.at.start) && !word.number;
        let common = |at: usize| {
            // "der Bäcker" and "6 Bleche"
            let before = at.checked_sub(1).map(|at| &words[at]);
            let noun = before.is_some_and(|before| before.number || before.is(&ARTICLES));
            other(&words[at]) && (noun || !words[at].capital())
        };
        let size = words.len().min(QUESTION);
        let texts = |fits: &dyn Fn(usize) -> bool| {
            let found = (0..size).filter(|&at| fits(at));
            let mut found: Vec<String> = found.map(|at| words[at].small.clone()).collect();
            found.sort_unstable();
            found.dedup();
            found
        };
        let (rest, others) = (texts(&common), texts(&|at| other(&words[at])));
        let numbers = words.iter().filter(|word| word.number);
        Self {
            own,
            rest,
            others,
            numbers: numbers.map(|word| word.small.clone()).collect(),
            asks: true,
            options,
            denies: denies(&whole, portuguese),
            verdict: [&YES, &NO]
                .iter()
                .all(|list| words.iter().any(|word| list.has(&word.small))),
            grammar,
            english,
            portuguese,
        }
    }

    /// The words of a sentence, unless it says something else than the question
    /// asks, as "The tuna is no mammal" does.
    fn read<'a>(&self, text: &'a str) -> Option<Vec<Piece<'a>>> {
        let pieces = pieces(text);
        let fits = denies(&pieces, self.portuguese) == self.denies;
        let asks = text.trim_end().ends_with('?');
        (self.asks && pieces.len() <= SENTENCE && fits && !asks).then_some(pieces)
    }

    /// Whether it asks who has something. The French "a" is also an article.
    fn has(&self) -> bool {
        let has = |word: &Word| HAS.contains(&&*word.text);
        let french = |two: &[Word]| two[0].text == "qui" && two[1].text == "a";
        self.own.iter().any(has) || self.own.windows(2).any(french)
    }

    /// Whether the sentence that asks has this word, also as "takes" for "take".
    /// A name has one form.
    fn owns(&self, piece: &Piece, first: bool, fits: impl Fn(&Word) -> bool) -> bool {
        let name = self.grammar || piece.number || piece.capital() && !first;
        self.own.iter().filter(|word| fits(word)).any(|word| {
            let same = word.text == piece.small || word.forms(&piece.small);
            same || !name && !word.number && like(&word.text, &piece.small)
        })
    }

    fn knows(&self, pieces: &[Piece], at: usize, words: Words) -> bool {
        let piece = &pieces[at];
        if piece.letter {
            return false;
        }
        let passive = || pieces.iter().any(|piece| piece.is(&PASSIVE));
        let by = BY.iter().position(|word| *word == piece.small);
        // "Ana wears a hat."
        let noun = self.english && piece.is(&NOUNS);
        let fills = || !noun && piece.fills() || by.is_some_and(|by| by < 2 || passive());
        let rest = || {
            let name = piece.number || piece.capital() && at > 0;
            // Behind the verb of "The light is green" stands the answer, also if
            // another sentence of the question has this word.
            let behind = pieces[..at].iter().any(|piece| BE.has(&piece.small));
            let known = || self.rest.iter().any(|word| like(word, &piece.small));
            words == Words::All && !name && !behind && known()
        };
        !piece.number && (fills() || piece.is(&HAS) && self.has())
            || self.owns(piece, at == 0, |word| {
                words != Words::Common || !word.listed
            })
            || rest()
            || self.done(pieces, at)
    }

    /// Whether a word is a form of the verb of the question that this has not,
    /// as in "It was written by Cervantes" after "Who wrote it?".
    fn done(&self, pieces: &[Piece], at: usize) -> bool {
        let near = at.checked_sub(1).and_then(|at| pieces.get(at..at + 3));
        let Some([be, verb, by]) = near else {
            return false;
        };
        let kin = |word: &Word| {
            let same = verb.small.chars().zip(word.text.chars());
            let same = same.take_while(|(one, other)| one == other).count() > 1;
            let start: String = word.text.chars().take(4).collect();
            // "malte" and "gemalt"
            let within = start.chars().count() == 4 && verb.small.contains(&start);
            word.says && !word.name && !word.number && (same || within)
        };
        (BE.has(&be.small) || be.is(&PASSIVE)) && by.is(&BY) && self.own.iter().any(kin)
    }

    /// What is left of a sentence without the words of the question at its start
    /// and its end.
    fn left<'a>(&self, text: &'a str, pieces: &[Piece], words: Words) -> Option<Left<'a>> {
        let knows = |at: usize| self.knows(pieces, at, words);
        let says = |at: usize| {
            self.owns(&pieces[at], at == 0, |word| word.says) || pieces[at].is(&HAS) && self.has()
        };
        let be = |at: usize| BE.has(&pieces[at].small) || HAVE.has(&pieces[at].small);
        let first = (0..pieces.len()).take_while(|&at| knows(at)).count();
        // The word after a number is its unit, unless the question has both.
        let unit = |at: usize| {
            let number = at > 0 && pieces[at - 1].number && !knows(at - 1);
            number && (!pieces[at].fills() || sign(&pieces[at].small).is_some())
        };
        let ends = |at: usize| {
            // In "The third letter is a" the last word is no article. "Ana broke
            // it" and "Ana did" end with nothing else.
            let last = at + 1 == pieces.len() && pieces[at].fills();
            let verb = |at: usize| says(at) || pieces[at].is(&DID);
            let own = || self.owns(&pieces[at], false, |_| true);
            let small = || verb(at) || own() || at > 0 && verb(at - 1);
            knows(at) && !unit(at) && (!last || small())
        };
        let last = (first..pieces.len()).rev().take_while(|&at| ends(at));
        let last = pieces.len() - last.count();
        // "went to" is not "went", and "60 turns per minute" are not 60 turns.
        let verb = |at: usize| be(at) || says(at) || pieces[at].is(&DID);
        // "Der Zug kommt um 21:40 Uhr an."
        let apart = || {
            let part = pieces.last().filter(|piece| piece.is(&APART));
            part.is_some() && part.map(|p| &p.small) == self.own.last().map(|word| &word.text)
        };
        let some = (last..pieces.len()).any(verb) || last < pieces.len() && apart();
        let rate = match pieces.get(last..last + 2) {
            Some([each, unit]) => each.is(&EACH) && sign(&unit.small).is_some(),
            _ => false,
        };
        let number = || (first..last).rev().take(2).any(|at| pieces[at].number);
        let last = match some && !(rate && number()) {
            true => last,
            false => pieces.len(),
        };
        if first >= last {
            return None;
        }
        // "The text contradicts C" has a verb of its own, too.
        let one = &pieces[first];
        let value = last - first == 1 || one.number || one.capital();
        let before = first == 0 || value || (0..first).any(be);
        let joined = before && (last == pieces.len() || be(last) || says(last));
        // "in the" belongs to "in the garden".
        let small = |at: &usize| pieces[*at].place() || pieces[*at].is(&ARTICLES);
        let small = (0..first).rev().take_while(small).count();
        let first = first - if one.number { 0 } else { small };
        let says = (0..first).chain(last..pieces.len()).any(says);
        // With the signs of -4 and $42.
        let sign = |c: char| !c.is_alphanumeric() && !c.is_whitespace();
        let start = text[..pieces[first].at.start].trim_end_matches(sign).len();
        let end = pieces.get(last).map_or(text.len(), |next| next.at.start);
        Some(Left {
            text: text[start..end].trim().trim_end_matches(['(', ':', ' ']),
            says,
            joined,
        })
    }

    /// Whether a sentence has all that the question says, except the kind of the
    /// answer, as in "What is the color of the car?". Words of its other sentences
    /// can say the contrary, as youngest does.
    fn whole(&self, pieces: &[Piece]) -> bool {
        let has = |word: &Word| {
            pieces.iter().any(|piece| match word.name || word.number {
                true => piece.small == word.text,
                false => word.is(&piece.small),
            })
        };
        let kind = |word: &Word| word.asked || KINDS.has(&word.text);
        let mut says = self.own.iter().filter(|word| word.says && !kind(word));
        says.clone().next().is_some() && says.all(has)
    }

    /// The same for each choice of these words that a sentence allows.
    fn parts<'a>(&self, text: &'a str, pieces: &[Piece]) -> impl Iterator<Item = Left<'a>> {
        // "Ana is 5 years older than Ben." repeats another sentence of it.
        let all = self.whole(pieces).then_some(Words::All);
        let all = all.and_then(|words| self.left(text, pieces, words));
        let all = all.filter(|left| !self.tells(left.text));
        let own = [Words::Own, Words::Common].into_iter();
        all.into_iter()
            .chain(own.filter_map(|words| self.left(text, pieces, words)))
    }

    /// The name before the verb in a sentence that says more than the question
    /// asks, as in "Jupiter is the largest planet in the solar system."
    fn subject<'a>(&self, text: &'a str, pieces: &[Piece]) -> Option<&'a str> {
        let first = pieces
            .iter()
            .take_while(|piece| CONCLUDES.has(&piece.small));
        let first = first.count();
        let be = |piece: &Piece| BE.has(&piece.small);
        let verb = pieces.iter().position(be)?;
        let after = &pieces[verb + 1..];
        let next = after.iter().find(|piece| !piece.fills())?;
        let says = self.owns(next, false, |word| word.says);
        let one = !after.iter().any(be) && clauses(text).count() == 1;
        let names = pieces
            .get(first..verb)
            .filter(|names| (1..5).contains(&names.len()))?;
        // In "Ben was beaten by Ana" the question can have the name of Ben.
        let known = |name: &Piece| name.fills() || self.owns(name, false, |word| !word.listed);
        let other = !names.iter().all(known);
        (one && says && other).then(|| &text[names[0].at.start..pieces[verb - 1].at.end])
    }

    /// Whether the words before a value can stand for what the question asks.
    /// After "How much does the pen cost?" those of "The pencil costs 7 €" speak
    /// of another thing of the question.
    fn about(&self, pieces: &[Piece]) -> bool {
        pieces.iter().all(|piece| {
            let named = |word: &String| like(word, &piece.small);
            piece.fills()
                || self.owns(piece, false, |_| true)
                || !ranks(&piece.small) && !self.others.iter().any(named)
        })
    }

    /// The same for a text.
    pub(super) fn allows(&self, before: &str) -> bool {
        self.about(&pieces(before))
    }

    /// The amount of a sentence that calls it by a noun of its own, as in "The
    /// distance is 3 km." after "How far is it?".
    fn amount<'a>(&self, text: &'a str, pieces: &[Piece]) -> Option<&'a str> {
        let mut numbers = (0..pieces.len()).filter(|&at| pieces[at].number);
        let (Some(at), None) = (numbers.next(), numbers.next()) else {
            return None;
        };
        let gives = |at: &usize| {
            let word = &pieces[*at].small;
            BE.has(word) || MEASURES.has(word)
        };
        let verb = (1..at).rfind(gives)?;
        let small = (verb + 1..at).all(|at| pieces[at].fills());
        let start = pieces[at].at.start;
        if !small || self.own.is_empty() || self.tells(&text[pieces[at].at.clone()]) {
            return None;
        }
        let sign = |c: char| !c.is_alphanumeric() && !c.is_whitespace();
        let start = text[..start].trim_end_matches(sign).len();
        let value = text[start..].split(", ").next()?;
        self.about(&pieces[..verb]).then_some(value)
    }

    /// What an answer can say beside the words of the question, as Paris in "The
    /// capital of France is Paris."
    pub(super) fn values<'a>(&self, answer: &'a str) -> Vec<&'a str> {
        let text = short(answer);
        let Some(pieces) = self.read(text) else {
            return Vec::new();
        };
        // "The total is 42. With the discount it is 37." begins with a step.
        let only = sentences(answer, 0..answer.len()).len() < 2;
        let parts = self.parts(text, &pieces).filter(|left| left.says || only);
        let parts = parts.map(|left| left.text);
        let others = [self.subject(text, &pieces), self.amount(text, &pieces)];
        let mut found: Vec<&str> = parts.chain(others.into_iter().flatten()).collect();
        // "Ana is the oldest, Carla is the youngest."
        let mut clauses = clauses(text).filter_map(|clause| self.complete(clause));
        found.extend(clauses.next().filter(|_| clauses.next().is_none()));
        found.retain(|part| !part.is_empty() && *part != text);
        found.dedup();
        found
    }

    /// The value of a sentence that repeats the question and says nothing else,
    /// or a sentence with a yes or no that it asks for.
    pub(super) fn given<'a>(&self, sentence: &'a str) -> Option<&'a str> {
        if self.verdict && verdict(unmarked(sentence).trim()).is_some() {
            return Some(sentence);
        }
        let text = short(sentence);
        let read = self.read(text)?;
        let verb = |piece: &Piece| BE.has(&piece.small) || CONCLUDES.has(&piece.small);
        let whole = |text: &str| alone(text) && !pieces(text).iter().any(verb);
        let mut parts = self.parts(text, &read);
        let part = parts.find(|left| left.says && left.joined && whole(left.text));
        part.map(|left| left.text)
    }

    /// The same for a sentence that has all that the question says.
    pub(super) fn complete<'a>(&self, sentence: &'a str) -> Option<&'a str> {
        let whole = self.whole(&self.read(sentence)?);
        self.given(sentence).filter(|_| whole)
    }

    /// Whether a sentence comes to another number of the same things than an
    /// answer, as in "So the snail needs 8 days." after "10 days".
    fn recounts(&self, sentence: &str, given: &str) -> bool {
        let Some(all) = self.read(sentence) else {
            return false;
        };
        let mut numbers = (0..all.len()).filter(|&at| all[at].number);
        let (Some(at), None) = (numbers.next(), numbers.next()) else {
            return false;
        };
        let answer = pieces(given);
        let same = |unit: &Piece| {
            let own = self.owns(unit, false, |word| word.says);
            own || answer.get(1).is_some_and(|other| other.small == unit.small)
        };
        let known = |i: usize| i == at || self.knows(&all, i, Words::All);
        all.get(at + 1).is_some_and(same)
            && (0..all.len()).all(known)
            && contradicts(&sentence[all[at].at.start..], given)
    }

    /// Whether a value can be what the question tells or a name for what it asks,
    /// as in "Ana has 5 apples." and "The number is x."
    pub(super) fn tells(&self, value: &str) -> bool {
        let pieces = pieces(value);
        let letter = matches!(&pieces[..], [one] if one.text.len() == 1 && !one.number);
        let mut numbers = pieces.iter().filter(|piece| piece.number);
        letter || numbers.any(|piece| self.numbers.contains(&piece.small))
    }

    /// The end of a text, if it gives the answer in this way, as in "It arrives
    /// at 11:05, so the trip takes 85 minutes."
    pub(super) fn concluded<'a>(&self, text: &'a str) -> Option<&'a str> {
        let last = sentences(text, 0..text.len()).pop()?;
        let sentence = text[last].trim();
        let clause = sentence.rsplit_once(", ").map(|(_, clause)| clause);
        let mut all = [Some(sentence), clause].into_iter().flatten();
        all.find(|part| self.given(part).is_some())
    }

    /// Whether the last sentence of a text gives an amount, as in "The distance is
    /// 3 km."
    pub(super) fn measured<'a>(&self, text: &'a str) -> Option<&'a str> {
        let last = &text[sentences(text, 0..text.len()).pop()?];
        self.amount(last, &self.read(last)?)?;
        Some(last)
    }

    /// The last sentence after an answer that comes to another one, as in "10
    /// days. … So the snail needs 8 days." With options, a letter tells it.
    pub(super) fn overtaken(
        &self,
        text: &str,
        lines: &[Range<usize>],
        answer: &Range<usize>,
    ) -> Option<Range<usize>> {
        if self.own.is_empty() || self.options {
            return None;
        }
        let first = short(&text[answer.clone()]);
        let given = self.given(first).unwrap_or(first);
        let known = Known::new(given);
        let from = answer.start + first.len();
        let after = lines.iter().filter(|line| line.end > from);
        let all = after.flat_map(|line| sentences(text, line.start.max(from)..line.end));
        let all: Vec<_> = all.collect();
        // What the reply says again at its end counts.
        let again = all
            .iter()
            .rposition(|at| known.stands_in(&text[at.clone()]));
        let all = &all[again.map_or(0, |at| at + 1)..];
        let concludes = |sentence: &str| {
            let mut words = sentence.split(|c: char| !c.is_alphanumeric()).take(4);
            words.any(|word| CONCLUDES.has(&word.to_lowercase()))
        };
        let other = |&at: &usize| {
            let sentence = &text[all[at].clone()];
            let concludes = concludes(sentence);
            // "Then it takes 65 minutes more." is a step.
            let ends = || at + 1 == all.len() && self.whole(&pieces(sentence));
            let value = || self.given(self.concluded(sentence)?);
            let value = (concludes || ends()).then(value).flatten();
            let value = value.filter(|value| verdict(value).is_none());
            value.is_some_and(|value| contradicts(value, given))
                || concludes && self.recounts(sentence, given)
        };
        let at = (0..all.len()).rev().take(LATE).find(other)?;
        Some(all[at].clone())
    }
}
