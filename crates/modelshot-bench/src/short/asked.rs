//! Sentences that repeat the question. "The capital of France is Paris." says
//! nothing but Paris after "What is the capital of France?".
use super::{
    kind::{alone, contradicts, worded},
    measure::{STOPS, like},
    said::{clauses, named, sentences},
    same::{DENY, JOINS, Known, short, unmarked, unsigned, verdict},
    states::{BY, DID, HAS, PASSIVE, THAN, Way, opens},
    tongue::Tongue,
    trim::{ARTICLES, PLACES},
    units::{EACH, behind, plain, sign},
    when::{asking, lasting, named as weekday, timed, when},
    words::{
        BE, CONCLUDES, FILLERS, HAVE, KINDS, LANGUAGES, MEASURES, NO, QUESTIONS, SUMS, VERBS, YES,
    },
};
use std::{borrow::Cow, ops::Range};

/// Question words that never stand before the noun for the answer.
const ALONE: [&str; 22] = [
    "who", "whom", "when", "where", "quién", "quiénes", "cuándo", "dónde", "qui", "quand", "où",
    "wer", "wen", "wem", "wann", "wo", "quem", "quando", "onde", "aonde", "chi", "dove",
];

/// Words for "or". The Portuguese "o" is an article.
const OR: [&str; 6] = ["or", "o", "u", "ou", "oder", "oppure"];

/// Parts of German verbs that stand at the end of a sentence.
const APART: [&str; 9] = ["an", "ab", "auf", "aus", "ein", "zu", "los", "statt", "vor"];

/// English nouns that say nothing in another language.
const NOUNS: [&str; 6] = ["hat", "die", "war", "son", "den", "nun"];

/// Parts of words that a question about the forms of a word has. In "The plural
/// of box is boxes" the answer is one of them.
const GRAMMAR: [&str; 20] = [
    "verb", "tense", "particip", "partizip", "infinit", "onjug", "oniug", "prét", "pretér", "prät",
    "past", "pasado", "plur", "singul", "compara", "kompara", "superla", "noun", "djecti", "djeti",
];

/// Words that join two nouns, as in "the capital of France".
pub(super) const OF: [&str; 17] = [
    "of", "de", "del", "d", "du", "des", "von", "vom", "do", "da", "dos", "das", "di", "della",
    "dell", "dei", "delle",
];

/// How many words a sentence can have that is read here, and how many of a
/// question count.
const SENTENCE: usize = 60;
const QUESTION: usize = 2000;

/// How many of the last sentences of a reply can give another answer.
const LATE: usize = 40;

/// What limits the words of a sentence at the start of one of its parts, as in "After
/// Saturn, Jupiter is the largest planet." The first ones do not before an amount, as
/// in "After the discount, the price is $45."
const LIMITS: [&str; 39] = [
    "after",
    "después",
    "tras",
    "après",
    "nach",
    "depois",
    "dopo",
    "before",
    "antes",
    "avant",
    "vor",
    "prima",
    "except",
    "besides",
    "apart",
    "without",
    "unlike",
    "behind",
    "excluding",
    "salvo",
    "excepto",
    "aparte",
    "sin",
    "detrás",
    "sauf",
    "hormis",
    "sans",
    "derrière",
    "außer",
    "ohne",
    "hinter",
    "exceto",
    "sem",
    "atrás",
    "tranne",
    "eccetto",
    "senza",
    "dietro",
    "si",
];

/// What limits them anywhere.
const IFS: [&str; 5] = ["if", "unless", "wenn", "falls", "except"];

/// Words before an adjective that compares, as in "el más alto".
pub(super) const MORE: [&str; 9] = [
    "más", "menos", "plus", "moins", "più", "meno", "mais", "mas", "am",
];

/// Words that say nothing beside the only thing of its kind, as in "The only mammal is the
/// dolphin."
const ONLY: [&str; 22] = [
    "only",
    "just",
    "único",
    "única",
    "únicos",
    "únicas",
    "solo",
    "sólo",
    "seul",
    "seule",
    "seulement",
    "einzige",
    "einziger",
    "einziges",
    "nur",
    "só",
    "apenas",
    "somente",
    "unico",
    "unica",
    "soltanto",
    "solamente",
];

/// Words for the options of a question. They say nothing after a word such as "of".
const OPTIONS: [&str; 17] = [
    "options",
    "choices",
    "alternatives",
    "list",
    "opciones",
    "alternativas",
    "lista",
    "choix",
    "propositions",
    "liste",
    "optionen",
    "möglichkeiten",
    "auswahl",
    "opções",
    "opzioni",
    "alternative",
    "answers",
];

/// Words before them, as in "among these options".
const THESE: [&str; 19] = [
    "these",
    "those",
    "this",
    "all",
    "following",
    "estas",
    "esta",
    "todas",
    "ces",
    "cette",
    "toutes",
    "diesen",
    "dieser",
    "destas",
    "desta",
    "queste",
    "questa",
    "tutte",
    "folgenden",
];

/// The same after a noun, as in "the options given".
const GIVEN: [&str; 17] = [
    "listed",
    "given",
    "shown",
    "provided",
    "available",
    "above",
    "dadas",
    "disponibles",
    "listadas",
    "proposées",
    "données",
    "genannten",
    "angegebenen",
    "aufgeführten",
    "disponíveis",
    "elencate",
    "disponibili",
];

/// Words that change the number or the time before them, as in "midi et demie".
const HALVES: [&str; 12] = [
    "half", "quarter", "media", "cuarto", "demie", "demi", "quart", "halb", "viertel", "mezza",
    "mezzo", "meia",
];

/// Words around a value that say nothing after "Translate this", as in "The Spanish word for
/// it is ...".
const WORDS: [&str; 24] = [
    "word",
    "words",
    "translation",
    "translated",
    "for",
    "phrase",
    "term",
    "palabra",
    "traducción",
    "para",
    "mot",
    "traduction",
    "pour",
    "wort",
    "übersetzung",
    "für",
    "übersetzt",
    "palavra",
    "tradução",
    "parola",
    "traduzione",
    "per",
    "says",
    "called",
];

/// Parts of the words that ask for a translation.
const TRANSLATES: [&str; 7] = [
    "translat",
    "traduc",
    "traduz",
    "tradui",
    "tradur",
    "ubersetz",
    "how do you say",
];

/// Verbs that say of a date which day it is, as in "It fell on a Friday."
const FALLS: [&str; 13] = [
    "fell", "falls", "cayó", "cae", "fiel", "fällt", "tombe", "tombait", "tombé", "cade", "cadeva",
    "caiu", "cai",
];

/// Words for what the question names, as in "Her age is 17." and "Il suo peso è 5 kg."
const THEIRS: [&str; 14] = [
    "his", "her", "its", "their", "su", "sa", "son", "leur", "sein", "ihr", "seu", "sua", "suo",
    "ihre",
];

/// The end of a number in a date, as in "July 20th".
const ORDINALS: [&str; 5] = ["st", "nd", "rd", "th", "er"];

/// A word or a number of a text.
pub(super) struct Piece<'a> {
    pub(super) at: Range<usize>,
    text: &'a str,
    pub(super) small: String,
    pub(super) number: bool,
    /// Whether it can be the letter of an option, as in "The answer is A". "A
    /// baker" begins with an article.
    letter: bool,
    /// Whether it is an English noun that is a verb or an article in another
    /// language, such as hat and war.
    pub(super) noun: bool,
    /// Whether it only names the options of the question.
    spare: bool,
}

impl Piece<'_> {
    pub(super) fn capital(&self) -> bool {
        self.text.starts_with(char::is_uppercase)
    }

    pub(super) fn is(&self, words: &[&str]) -> bool {
        words.contains(&&*self.small)
    }

    /// Whether it can end a name, as XV in "Louis XV", A in "truck A" and 11 in "Apollo 11".
    fn ends(&self) -> bool {
        let roman = self.small.chars().all(|c| "ivxlc".contains(c));
        self.number || self.capital() && (roman || self.text.len() == 1)
    }

    pub(super) fn place(&self) -> bool {
        let is = |group: &&str| group.split(' ').any(|word| word == self.small);
        PLACES.iter().any(is)
    }

    /// Whether it says nothing of its own in a sentence that repeats the
    /// question.
    pub(super) fn fills(&self) -> bool {
        let word = &*self.small;
        let known = FILLERS.has(word) || CONCLUDES.has(word) || self.is(&OF) || self.place();
        known || self.spare
    }

    /// Whether it says something in a question, as capital and France do in "What
    /// is the capital of France?".
    pub(super) fn says(&self) -> bool {
        !self.fills() && !QUESTIONS.has(&self.small) && !self.is(&STOPS)
    }

    /// Whether it is the name of a month.
    pub(super) fn month(&self) -> bool {
        weekday(self.text).is_some_and(|name| name < 12)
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
        let zone = ["EST", "IST"].contains(&word)
            && text[..start]
                .trim_end()
                .ends_with(|c: char| c.is_ascii_digit() || c == 'M');
        let mut letters = word.chars();
        let single = letters.next().filter(|_| letters.next().is_none());
        let capital = single.filter(char::is_ascii_uppercase);
        let article = |c| found.is_empty() && worded(c, &text[from..]);
        found.push(Piece {
            at: start..from,
            text: word,
            // "17:00 EST" has a time zone.
            small: if zone {
                word.to_owned()
            } else {
                word.to_lowercase()
            },
            number,
            letter: capital.is_some_and(|c| !article(c)),
            noun: false,
            spare: false,
        });
    }
    // "July 20th" and "the 20th of July"
    for at in (1..found.len()).rev() {
        let (number, word) = (&found[at - 1], &found[at]);
        let ends = number.number && number.at.end == word.at.start && word.is(&ORDINALS);
        let near = at.saturating_sub(4)..found.len().min(at + 3);
        if ends && found[near].iter().any(Piece::month) {
            found.remove(at);
        }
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

/// Whether the answers that a sentence names at its end are two, as in "Who is taller,
/// Ana or Ben?"
fn paired(words: &[Piece], text: &str, portuguese: bool) -> bool {
    let or = |word: &&Piece| word.is(&OR) && !(portuguese && word.small == "o");
    let ends = words.first().zip(words.last());
    let comma = ends.is_none_or(|(first, last)| text[first.at.start..last.at.end].contains(','));
    !comma && words.iter().filter(or).count() == 1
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
pub(super) struct Word {
    pub(super) text: String,
    /// All its forms, if it is a verb such as take and took.
    pub(super) forms: &'static str,
    pub(super) number: bool,
    pub(super) name: bool,
    /// Whether it is one of several names.
    listed: bool,
    /// Whether it can end a name, as XV in "Louis XV" and A in "truck A".
    ends: bool,
    pub(super) says: bool,
    /// Whether it stands before a part of the sentence, as after does.
    pub(super) opens: bool,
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
    pub(super) fn is(&self, word: &str) -> bool {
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
    /// The same with the nouns and the verbs of any amount, as in "The distance
    /// is 3 km." after "How far is it?".
    Sums,
}

/// What is left of a sentence without the words of the question.
struct Left<'a> {
    text: &'a str,
    /// Whether these words say something.
    says: bool,
    /// Whether it begins the sentence.
    first: bool,
}

/// What a question says, so that its answer can repeat it.
#[derive(Default)]
pub(super) struct Asked {
    /// The sentence that asks, without the answers that it names.
    pub(super) own: Vec<Word>,
    /// How it asks.
    pub(super) way: Way,
    /// The words of the other sentences, without names and numbers.
    rest: Vec<String>,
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
    pub(super) tongue: Option<Tongue>,
    /// Whether it names two things to choose from, as in "Who is taller, Ana or Ben?"
    pair: bool,
    /// Whether it asks for a translation.
    pub(super) translates: bool,
    /// Whether it asks for a time of day or for a date, how long something takes and how
    /// old somebody is.
    pub(super) time: bool,
    pub(super) lasts: bool,
    pub(super) old: bool,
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
        let mut whole = pieces(text);
        let tongue = Tongue::of(&question.to_lowercase());
        let portuguese = tongue == Some(Tongue::Portuguese);
        let english = tongue == Some(Tongue::English);
        for word in &mut whole {
            word.noun = english && word.is(&NOUNS);
        }
        let grammar = |word: &Piece| GRAMMAR.iter().any(|part| word.small.contains(part));
        let grammar = whole.iter().any(grammar);
        let mut asked = false;
        let small = text.to_lowercase();
        let small = plain(&small);
        let translates = TRANSLATES.iter().any(|part| small.contains(part));
        // "Translate: butterfly"
        let named = match translates {
            true => &whole[..],
            false => unlisted(text, &whole, portuguese),
        };
        let own = named.iter().enumerate().map(|(at, word)| {
            let says = word.says() || english && word.is(&NOUNS);
            let has = |forms: &&str| !grammar && forms.split(' ').any(|form| form == word.small);
            let own = Word {
                text: word.small.clone(),
                forms: VERBS.iter().find(has).unwrap_or_default(),
                number: word.number,
                name: word.capital() && says,
                listed: listed(text, named, at),
                ends: word.ends(),
                says,
                opens: opens(word),
                asked: asked && says,
            };
            // "Which of the boxes"
            let small = word.is(&ARTICLES) || word.is(&OF);
            asked = QUESTIONS.has(&word.small) && !word.is(&ALONE) || asked && small;
            own
        });
        let own: Vec<Word> = own.collect();
        let other = |word: &Piece| !sentence.contains(&word.at.start) && !word.number;
        let common = |at: usize| {
            // "der Bäcker" and "6 Bleche"
            let before = at.checked_sub(1).map(|at| &words[at]);
            let noun = before.is_some_and(|before| before.number || before.is(&ARTICLES));
            other(&words[at]) && (noun || !words[at].capital())
        };
        let rest = (0..words.len().min(QUESTION)).filter(|&at| common(at));
        let mut rest: Vec<String> = rest.map(|at| words[at].small.clone()).collect();
        rest.sort_unstable();
        rest.dedup();
        let numbers = words.iter().filter(|word| word.number);
        let asked = asking(&small);
        Self {
            way: Way::new(text, named, &own, tongue),
            own,
            rest,
            numbers: numbers.map(|word| word.small.clone()).collect(),
            asks: true,
            options,
            denies: denies(&whole, portuguese),
            verdict: [&YES, &NO]
                .iter()
                .all(|list| words.iter().any(|word| list.has(&word.small))),
            grammar,
            tongue,
            pair: paired(&whole[named.len()..], text, portuguese),
            translates,
            time: timed(asked),
            lasts: lasting(asked),
            old: asked.contains("how old"),
        }
    }

    /// A reply, ready to be read if the question asks who somebody is.
    pub(super) fn named<'a>(&self, reply: &'a str) -> Cow<'a, str> {
        match self.way.who {
            true => named(reply).into(),
            false => reply.into(),
        }
    }

    /// Whether it is in this language.
    pub(super) fn speaks(&self, tongue: Tongue) -> bool {
        self.tongue == Some(tongue)
    }

    /// The words of a sentence, unless it says something else than the question
    /// asks, as "The tuna is no mammal" does.
    fn read<'a>(&self, text: &'a str) -> Option<Vec<Piece<'a>>> {
        let mut pieces = pieces(text);
        for piece in &mut pieces {
            piece.noun = self.speaks(Tongue::English) && piece.is(&NOUNS);
        }
        // "and Eva has the cat."
        let own = |piece: &Piece| self.own.iter().any(|word| word.text == piece.small);
        if pieces.len() > 2 && pieces[0].is(&JOINS) && !own(&pieces[0]) {
            pieces.remove(0);
        }
        let day = pieces
            .iter()
            .rposition(|piece| weekday(piece.text).is_some());
        let falls = |piece: &Piece| piece.is(&FALLS) && !own(piece);
        let falls = pieces
            .iter()
            .position(falls)
            .filter(|&at| day.is_some_and(|day| at < day));
        if let Some(at) = falls {
            pieces[at].small = "is".to_owned();
            // "cadeva di venerdì"
            if pieces[at + 1].is(&OF) {
                pieces.remove(at + 1);
            }
        }
        for at in 0..pieces.len() {
            // "among the options given" and "Of these options"
            let small =
                |piece: &&Piece| !piece.is(&ARTICLES) && !piece.is(&GIVEN) && !piece.is(&THESE);
            let of = |piece: &Piece| piece.is(&OF) || opens(piece);
            let before = pieces[..at].iter().rposition(|piece| small(&piece));
            let before = before.filter(|&at| of(&pieces[at]));
            let noun = at > 0 && !pieces[at - 1].is(&ARTICLES) && !BE.has(&pieces[at - 1].small);
            let piece = &pieces[at];
            let named = self.options && piece.is(&OPTIONS) && before.is_some();
            // "La ciudad que está más al norte es Oslo."
            let own = |piece: &Piece| self.own.iter().any(|word| word.text == piece.small);
            let that = piece.is(&["que", "qui", "che"]) && at > 0 && own(&pieces[at - 1]);
            let spare = named || self.options && piece.is(&GIVEN) && noun;
            let spare = spare || that || piece.is(&ONLY) || self.translates && piece.is(&WORDS);
            // "30 out of 40"
            let next = pieces.get(at + 1);
            let spare =
                spare || piece.small == "out" && next.is_some_and(|next| next.small == "of");
            if named && let Some(before) = before {
                pieces[before].spare = true;
            }
            pieces[at].spare |= spare && !own(&pieces[at]);
        }
        let fits = denies(&pieces, self.speaks(Tongue::Portuguese)) == self.denies;
        let asks = text.trim_end().ends_with('?');
        (self.asks && pieces.len() <= SENTENCE && fits && !asks).then_some(pieces)
    }

    /// Whether it asks who has something. The French "a" is also an article.
    pub(super) fn has(&self) -> bool {
        let has = |word: &Word| HAS.contains(&&*word.text);
        let french = |two: &[Word]| two[0].text == "qui" && two[1].text == "a";
        self.own.iter().any(has) || self.own.windows(2).any(french)
    }

    /// Whether a piece is this word of the sentence that asks, also as "takes" for
    /// "take". A name has one form. `first` tells whether it begins a sentence.
    pub(super) fn repeats(&self, word: &Word, piece: &Piece, first: bool) -> bool {
        let name = self.grammar || piece.number || piece.capital() && !first;
        let same = word.text == piece.small || word.forms(&piece.small);
        same || !name && !word.number && like(&word.text, &piece.small)
    }

    /// Whether the sentence that asks has it.
    fn owns(&self, piece: &Piece, first: bool, fits: impl Fn(&Word) -> bool) -> bool {
        let mut words = self.own.iter().filter(|word| fits(word));
        words.any(|word| self.repeats(word, piece, first))
    }

    fn knows(&self, pieces: &[Piece], at: usize, words: Words) -> bool {
        let piece = &pieces[at];
        if piece.letter || self.renamed(pieces, at) {
            return false;
        }
        let passive = || pieces.iter().any(|piece| piece.is(&PASSIVE));
        let by = BY.iter().position(|word| *word == piece.small);
        // "Ana wears a hat."
        let fills = || !piece.noun && piece.fills() || by.is_some_and(|by| by < 2 || passive());
        let rest = || {
            // "Il ouvre à midi et demie."
            if piece.is(&HALVES) {
                return false;
            }
            // In German "der Zug" is no name.
            let noun = self.speaks(Tongue::German) && at > 0 && pieces[at - 1].is(&ARTICLES);
            let name = piece.number || piece.capital() && at > 0 && !noun;
            // Behind the verb of "The light is green" stands the answer, also if
            // another sentence of the question has this word.
            let behind = pieces[..at].iter().any(|piece| BE.has(&piece.small));
            let known = || self.rest.iter().any(|word| like(word, &piece.small));
            words == Words::All && !name && !behind && known()
        };
        let sum = || {
            let theirs = at < 2 && piece.is(&THEIRS);
            theirs || SUMS.has(&piece.small) || MEASURES.has(&piece.small)
        };
        !piece.number && (fills() || piece.is(&HAS) && self.has() || words == Words::Sums && sum())
            || self.owns(piece, at == 0, |word| {
                words != Words::Common || !word.listed
            })
            || rest()
            || self.done(pieces, at).is_some()
            || piece.is(&PASSIVE) && self.done(pieces, at + 1).is_some()
    }

    /// Whether a word begins another name than in the question, as in "Louis XVI" after "Who
    /// came after Louis XV?"
    fn renamed(&self, pieces: &[Piece], at: usize) -> bool {
        let Some([one, next]) = pieces.get(at..at + 2) else {
            return false;
        };
        let same = |two: &&[Word]| two[0].text == one.small && two[1].ends;
        let mut own = self.own.windows(2).filter(same).peekable();
        // "March 15, 2026" is "15 March 2026".
        let name = one.says() && weekday(one.text).is_none();
        let ends = name && next.ends() && next.at.start == one.at.end + 1;
        ends && own.peek().is_some() && own.all(|two| two[1].text != next.small)
    }

    /// The verb of the question, if a word is a form of it that this has not, as in "It was
    /// written by Cervantes" after "Who wrote it?".
    pub(super) fn done(&self, pieces: &[Piece], at: usize) -> Option<usize> {
        let near = at.checked_sub(1).and_then(|at| pieces.get(at..at + 3));
        let [be, verb, by] = near? else {
            return None;
        };
        let kin = |word: &Word| {
            let same = verb.small.chars().zip(word.text.chars());
            let same = same.take_while(|(one, other)| one == other).count() > 1;
            let start: String = word.text.chars().take(4).collect();
            // "malte" and "gemalt"
            let within = start.chars().count() == 4 && verb.small.contains(&start);
            word.says && !word.name && !word.number && (same || within)
        };
        let done = (BE.has(&be.small) || be.is(&PASSIVE)) && by.is(&BY);
        self.own.iter().position(kin).filter(|_| done)
    }

    /// What is left of a sentence without the words of the question at its start
    /// and its end.
    fn left<'a>(&self, text: &'a str, pieces: &[Piece], words: Words) -> Option<Left<'a>> {
        let knows = |at: usize| self.knows(pieces, at, words);
        let says = |at: usize| {
            self.owns(&pieces[at], at == 0, |word| word.says) || pieces[at].is(&HAS) && self.has()
        };
        let be = |at: usize| {
            let piece = &pieces[at];
            !piece.noun && (BE.has(&piece.small) || HAVE.has(&piece.small))
        };
        let first = (0..pieces.len()).take_while(|&at| knows(at)).count();
        // The word after a number is its unit, unless the question has both. The s of "1 h 30 s"
        // always is.
        let unit = |at: usize| {
            let single = pieces[at].small.len() == 1;
            let number = at > 0 && pieces[at - 1].number && (single || !knows(at - 1));
            // "Die Brücke wurde 1945 eröffnet."
            let last = self
                .own
                .last()
                .is_some_and(|word| word.text == pieces[at].small);
            let verb = last && at + 1 == pieces.len() && self.speaks(Tongue::German);
            // "12 in" is a length, and "5 in più" is 5.
            let ends = at + 1 == pieces.len() && behind(&pieces[at].small).is_some();
            let sign = ends || sign(&pieces[at].small).is_some();
            number && !verb && (!pieces[at].fills() || sign)
        };
        let ends = |at: usize| {
            // In "The third letter is a" the last word is no article. "Ana broke
            // it" and "Ana did" end with nothing else.
            let last = at + 1 == pieces.len() && pieces[at].fills() && !pieces[at].spare;
            let verb = |at: usize| says(at) || pieces[at].is(&DID);
            let own = || self.owns(&pieces[at], false, |_| true);
            let small = || verb(at) || own() || at > 0 && verb(at - 1);
            knows(at) && !unit(at) && (!last || small())
        };
        let last = (first..pieces.len()).rev().take_while(|&at| ends(at));
        let last = pieces.len() - last.count();
        // "went to" is not "went", and "60 turns per minute" are not 60 turns.
        let verb = |at: usize| be(at) || says(at) || pieces[at].is(&DID);
        // "Der Zug kommt um 21:40 Uhr an." and "The office is in Paris now."
        let apart = || {
            let part = pieces
                .last()
                .filter(|piece| !piece.number && !piece.is(&ARTICLES) || piece.is(&APART));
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
        // "3 r's"
        let plural = pieces
            .get(last)
            .is_some_and(|piece| piece.small == "s" && text[..piece.at.start].ends_with('\''));
        let last = last + usize::from(plural && last > 1 && pieces[last - 2].number);
        // "It is April 15, 2024" has the year of the question.
        let year = (last..pieces.len().min(last + 2)).find(|&at| pieces[at].number);
        let date = |at: &usize| when(&text[pieces[first].at.start..pieces[*at].at.end]).is_some();
        let last = year.filter(date).map_or(last, |at| at + 1);
        // "The text contradicts C" has a verb of its own, too.
        let one = &pieces[first];
        if first + pieces.len() > last && !self.states(text, pieces, first..last) {
            return None;
        }
        // "in the" belongs to "in the garden", and "from" to "from Rome".
        let small = |at: &usize| {
            let piece = &pieces[*at];
            let of = piece.is(&OF);
            piece.is(&ARTICLES) || (opens(piece) && !of) || self.way.opens && (of || piece.is(&BY))
        };
        let small = (0..first).rev().take_while(small).count();
        let first = first - if one.number { 0 } else { small };
        let says = (0..first).chain(last..pieces.len()).any(says) || words == Words::Sums;
        // With the signs of -4 and $42.
        let sign = |c: char| !c.is_alphanumeric() && !c.is_whitespace();
        let start = text[..pieces[first].at.start].trim_end_matches(sign);
        let start = unsigned(start).len();
        let end = pieces.get(last).map_or(text.len(), |next| next.at.start);
        Some(Left {
            text: text[start..end].trim().trim_end_matches(['(', ':', ' ']),
            says,
            first: pieces[..first].iter().all(|p| CONCLUDES.has(&p.small)),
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

    /// The value at the start of a sentence that says more than the question asks, as
    /// in "Jupiter is the largest planet in the solar system."
    fn subject<'a>(&self, text: &'a str, pieces: &[Piece]) -> Option<Left<'a>> {
        let end = (1..pieces.len()).find(|&at| self.whole(&pieces[..at]))?;
        let next = &pieces[end];
        // "Ana is taller than Ben" does not say that Ana is the tallest of three.
        let than = || {
            let same = |own: &Word| self.repeats(own, &pieces[end - 1], false);
            let at = self.own.iter().position(same);
            let before = at.and_then(|at| self.own.get(at.checked_sub(2)?..at));
            let most = before.is_some_and(|two| {
                ARTICLES.contains(&&*two[0].text) && MORE.contains(&&*two[1].text)
            });
            let form = at.map(|at| &self.own[at].text);
            let most =
                most || form.is_some_and(|own| own.ends_with("est") || own.ends_with("sten"));
            next.is(&THAN) && at.is_some() && (self.pair || !most)
        };
        let more = next.place() || next.is(&OF) || than();
        let text = &text[..next.at.start].trim_end();
        let left = self.left(text, &pieces[..end], Words::Common);
        // "Truck B is heavier than truck A."
        let named = |left: &Left| {
            let kind = |word: &Word| word.asked && word.text == pieces[0].small;
            left.text.len() == 1 && pieces[1].letter && self.own.iter().any(kind)
        };
        left.filter(|left| more && (left.first || named(left)))
    }

    /// The amount of a sentence that calls it by a noun of its own, as in "The
    /// distance is 3 km." after "How far is it?".
    fn amount<'a>(&self, text: &'a str, pieces: &[Piece]) -> Option<Left<'a>> {
        let left = self.left(text, pieces, Words::Sums)?;
        let number = left.text.trim_start_matches(|c: char| !c.is_alphanumeric());
        let number = number.starts_with(|c: char| c.is_ascii_digit());
        let fits = !self.verdict && !self.own.is_empty() && !self.tells(left.text);
        (number && fits).then_some(left)
    }

    /// Whether the words before a value say of it what the question asks.
    pub(super) fn allows(&self, before: &str, value: &str) -> bool {
        let text = format!("{before} {value}");
        let Some(pieces) = self.read(&text) else {
            return false;
        };
        let start = pieces.partition_point(|piece| piece.at.start < before.len());
        let known = |words| (0..start).all(|at| self.knows(&pieces, at, words));
        let all = [Words::Own, Words::Common, Words::Sums];
        let all = all
            .into_iter()
            .chain(self.whole(&pieces).then_some(Words::All));
        let end = pieces.len();
        start < end && all.into_iter().any(known) && self.states(&text, &pieces, start..end)
    }

    /// Whether a sentence says something only of a part, as "After Saturn, Jupiter is
    /// the largest planet." does.
    fn limits(&self, sentence: &str) -> bool {
        let known = |piece: &Piece| self.own.iter().any(|word| word.text == piece.small);
        let limits = |clause: &str| {
            let words = pieces(clause);
            let mut first = words.iter().skip_while(|word| CONCLUDES.has(&word.small));
            let amount = words.last().is_some_and(|word| word.number);
            let from = if amount { 7 } else { 0 };
            first
                .next()
                .is_some_and(|word| word.is(&LIMITS[from..]) && !known(word))
                || words.iter().any(|word| word.is(&IFS) && !known(word))
        };
        clauses(sentence).any(limits)
    }

    /// What an answer can say beside the words of the question, as Paris in "The
    /// capital of France is Paris."
    pub(super) fn values<'a>(&self, answer: &'a str) -> Vec<&'a str> {
        let text = short(answer);
        let Some(pieces) = self.read(text).filter(|_| !self.limits(text)) else {
            return Vec::new();
        };
        // "The total is 42. With the discount it is 37." begins with a step.
        let only = sentences(answer, 0..answer.len()).len() < 2;
        let others = [self.subject(text, &pieces), self.amount(text, &pieces)];
        let parts = self.parts(text, &pieces).filter(|left| left.says || only);
        let parts = parts.chain(others.into_iter().flatten());
        let mut found: Vec<&str> = parts.map(|left| left.text).collect();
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
        if self.verdict {
            return verdict(unmarked(sentence).trim()).map(|_| sentence);
        }
        let text = short(sentence);
        let read = self.read(text)?;
        // "Ankara, which is the capital of Turkey" says nothing of "which".
        let other = |piece: &Piece| {
            let word = &piece.small;
            BE.has(word) || CONCLUDES.has(word) || QUESTIONS.has(word) || piece.is(&["que", "che"])
        };
        let whole = |text: &str| alone(text) && !pieces(text).iter().any(other);
        let mut parts = self.parts(text, &read);
        let part = parts.find(|left| left.says && whole(left.text));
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
        if self.limits(sentence) {
            return None;
        }
        // "June 20, 1969 was a Sunday."
        let digit = |c: char| c.is_ascii_digit();
        let date = |before: &str, after: &str| before.ends_with(digit) && after.starts_with(digit);
        let clause = sentence
            .rsplit_once(", ")
            .filter(|(before, after)| !date(before, after));
        let clause = clause.map(|(_, clause)| clause);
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
