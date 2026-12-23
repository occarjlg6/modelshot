//! What a question asks to count or to measure, as minutes in "How many minutes
//! does it take?". The answer to it is right with this unit and without it.
use super::units::{EACH, currency, rate, sign, spatial};

/// Words after which a question names what it counts.
const COUNTS: [&str; 22] = [
    "how many",
    "number of",
    "amount of",
    "cuántos",
    "cuántas",
    "cuantos",
    "cuantas",
    "número de",
    "cantidad de",
    "combien de",
    "combien d",
    "nombre de",
    "quantité de",
    "wie viele",
    "wieviele",
    "anzahl der",
    "quantos",
    "quantas",
    "quantidade de",
    "quanti",
    "quante",
    "numero di",
];

/// The same if a unit follows. "Wie viel kostet es?" counts nothing.
const AMOUNTS: [&str; 5] = ["wie viel", "wieviel", "how much", "cuánto", "quanto"];

/// Words before the unit of the answer, as in "in euros" and "to grams".
const BEFORE: [&str; 13] = [
    "in", "into", "to", "as", "en", "a", "em", "para", "como", "auf", "zu", "als", "come",
];

/// Words that can stand between these words and the unit, as in "how many whole
/// minutes".
const SIZES: [&str; 26] = [
    "more",
    "fewer",
    "less",
    "extra",
    "additional",
    "other",
    "whole",
    "full",
    "total",
    "different",
    "us",
    "the",
    "los",
    "las",
    "otros",
    "otras",
    "más",
    "ganze",
    "ganzen",
    "volle",
    "vollen",
    "weitere",
    "mehr",
    "mais",
    "altri",
    "altre",
];

/// Words that end the name of what is counted, as in "how many cents per euro".
const STOPS: [&str; 74] = [
    "in", "of", "per", "to", "from", "for", "with", "on", "at", "by", "a", "an", "the", "and",
    "or", "than", "if", "when", "that", "which", "who", "en", "de", "por", "al", "para", "con",
    "y", "o", "que", "si", "el", "la", "los", "las", "un", "una", "d", "par", "à", "au", "pour",
    "avec", "et", "ou", "qui", "le", "les", "une", "des", "du", "von", "pro", "mit", "auf", "und",
    "oder", "der", "die", "das", "ein", "eine", "im", "em", "com", "e", "os", "as", "um", "uma",
    "di", "il", "che", "nel",
];

/// Words that belong to no unit. They can stand beside one and change nothing.
const SMALL: [&str; 32] = [
    "of", "the", "a", "an", "in", "on", "for", "de", "del", "la", "las", "los", "el", "en", "du",
    "des", "le", "les", "von", "der", "die", "das", "den", "im", "do", "da", "dos", "o", "os",
    "di", "della", "dei",
];

/// The same at the end of an answer, as in "42 in total".
const ENDS: [&str; 24] = [
    "in total",
    "in all",
    "total",
    "altogether",
    "overall",
    "exactly",
    "left",
    "remaining",
    "old",
    "en total",
    "exactamente",
    "restantes",
    "au total",
    "en tout",
    "restants",
    "insgesamt",
    "genau",
    "übrig",
    "alt",
    "no total",
    "ao todo",
    "in totale",
    "in tutto",
    "esattamente",
];

/// Words that make another number of the one before them. "42 million euros" is
/// not 42 euros.
const MULTIPLES: [&str; 28] = [
    "hundred",
    "thousand",
    "million",
    "millions",
    "billion",
    "billions",
    "dozen",
    "dozens",
    "k",
    "mil",
    "millón",
    "millones",
    "docena",
    "docenas",
    "mille",
    "milliard",
    "milliards",
    "douzaine",
    "hundert",
    "tausend",
    "millionen",
    "milliarden",
    "dutzend",
    "milhão",
    "milhões",
    "mila",
    "milioni",
    "miliardi",
];

/// Names of units that are also other words, as in "mi hermana", "the second
/// number" and "real numbers".
const WORDS: [&str; 14] = [
    "mi", "mes", "real", "ton", "second", "tag", "cent", "ore", "s", "m", "l", "h", "g", "t",
];

/// Units of time. Only their plural names the unit of an answer, because "in
/// day 3" and "para año nuevo" name none.
const TIMES: [&str; 7] = ["s", "min", "h", "day", "week", "month", "year"];

/// How many words can stand after a number and still be its unit, as in "42
/// boxes of red apples in total".
const UNIT: usize = 12;

/// Words that ask for an age.
const AGES: [&str; 7] = ["how old", "edad", "âge", "wie alt", "idade", "età", "age"];

#[derive(Clone, Copy, PartialEq)]
enum Token<'a> {
    Number,
    Word(&'a str),
    Sign(char),
}

impl<'a> Token<'a> {
    fn word(self) -> Option<&'a str> {
        match self {
            Self::Word(word) => Some(word),
            _ => None,
        }
    }
}

/// The length of a word or of the sign of a unit at the start of a text, such as
/// minutes, €, °c, r$ and m^2.
fn atom(text: &str) -> usize {
    let mut letters = text.chars();
    let next = |text: &str, sign: char| text.starts_with(sign);
    match letters.next() {
        Some(c) if "€$£¢%".contains(c) => c.len_utf8(),
        Some('°') => {
            let named = letters.next().is_some_and(|c| ['c', 'f'].contains(&c));
            let ends = !letters.next().is_some_and(char::is_alphabetic);
            '°'.len_utf8() + usize::from(named && ends)
        }
        Some(c) if c.is_alphabetic() => {
            let end = text.find(|c: char| !c.is_alphabetic());
            let (word, after) = text.split_at(end.unwrap_or(text.len()));
            let digit = |text: &str| text.starts_with(|c: char| c.is_ascii_digit());
            word.len()
                + match after.strip_prefix('^') {
                    Some(power) if digit(power) => 2,
                    _ if next(after, '$') && ["r", "us"].contains(&word) => 1,
                    _ if digit(after) && sign(&text[..=word.len()]).is_some() => 1,
                    _ => 0,
                }
        }
        _ => 0,
    }
}

/// The numbers, words and signs of a text in small letters.
fn tokens(text: &str) -> Vec<Token<'_>> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let digit = |c: char| c.is_ascii_digit();
        let size = if digit(c) {
            let end = rest.char_indices().find(|&(at, c)| {
                !digit(c) && !(".,'".contains(c) && rest[at + 1..].starts_with(digit))
            });
            end.map_or(rest.len(), |(at, _)| at)
        } else {
            let one = atom(rest);
            let other = rest[one..].strip_prefix('/').map_or(0, atom);
            one + if one > 0 && other > 0 { 1 + other } else { 0 }
        };
        let (part, after) = rest.split_at(size.max(c.len_utf8()));
        rest = after;
        match size {
            0 if c == ' ' => {}
            0 => found.push(Token::Sign(c)),
            _ if digit(c) => found.push(Token::Number),
            _ => found.push(Token::Word(part)),
        }
    }
    found
}

/// Whether some words stand at a place of a text.
fn stands(tokens: &[Token], at: usize, words: &str) -> bool {
    let mut rest = tokens[at..].iter();
    words
        .split(' ')
        .all(|word| rest.next() == Some(&Token::Word(word)))
}

/// The unit at a place of a question.
struct Unit<'a> {
    sign: String,
    name: &'a str,
    /// Where the text goes on.
    end: usize,
    /// Whether a number stands beside it, as in "5 km" and "$5".
    numbered: bool,
}

impl Unit<'_> {
    /// The € of "9 € per hour".
    fn above(mut self) -> Self {
        let above = self.sign.find('/').unwrap_or(self.sign.len());
        self.sign.truncate(above);
        self
    }
}

fn unit<'a>(tokens: &[Token<'a>], at: usize) -> Option<Unit<'a>> {
    let name = tokens.get(at)?.word()?;
    let (sign, end) = (1..=4).rev().find_map(|size| {
        let words = tokens.get(at..at + size)?.iter().map(|token| token.word());
        let words = words.collect::<Option<Vec<_>>>()?;
        Some((sign(&words.join(" "))?, at + size))
    })?;
    let number = |token: Option<&Token>| token == Some(&Token::Number);
    let before = |back: usize| at.checked_sub(back).and_then(|at| tokens.get(at));
    let joined = before(1) == Some(&Token::Sign('-')) && number(before(2));
    let after = currency(&sign) && number(tokens.get(end));
    Some(Unit {
        numbered: number(before(1)) || joined || after,
        sign,
        name,
        end,
    })
}

/// What a sentence asks for.
#[derive(Default)]
struct Wanted {
    units: Vec<String>,
    things: Vec<String>,
}

/// What a sentence counts from some place on, as in "how many whole apples are
/// left".
fn counted(tokens: &[Token], at: usize) -> Wanted {
    let mut wanted = Wanted::default();
    let mut at = at;
    let mut sizes = true;
    while let Some(token) = tokens.get(at) {
        match (token, unit(tokens, at)) {
            (Token::Sign('\''), _) => {}
            (_, Some(unit)) if sizes && !unit.numbered => {
                return Wanted {
                    units: vec![unit.sign],
                    things: Vec::new(),
                };
            }
            (Token::Word(word), _) if !STOPS.contains(word) && wanted.things.len() < 4 => {
                sizes &= SIZES.contains(word);
                wanted.things.push((*word).to_owned());
            }
            _ => break,
        }
        at += 1;
    }
    wanted
}

/// Whether a sentence asks for a unit after a word such as "in" or "to". "2 € a
/// kilo" and "in second place" do not.
fn asks(tokens: &[Token], before: usize, unit: &Unit) -> bool {
    let word = tokens[before].word();
    // "in Cent" is German, and "in ore" is Italian.
    if word == Some("in") && ["cent", "ore"].contains(&unit.name) {
        return true;
    }
    if WORDS.contains(&unit.name) && unit.name.len() > 1 {
        return false;
    }
    let short = unit.name.len() < 3;
    let plural = unit.name.ends_with(['s', 'i']);
    match word {
        Some("a") => {
            let price = before.checked_sub(1).map(|at| tokens[at]);
            let price = price.is_some_and(|token| {
                token == Token::Number || token.word().and_then(sign).is_some_and(|s| currency(&s))
            });
            (short || plural) && !price
        }
        _ if TIMES.contains(&&*unit.sign) => {
            short || plural || unit.name.ends_with('n') || unit.name == "min"
        }
        _ => true,
    }
}

/// The units that a sentence names for its answer, as in "in euros", "to grams",
/// "(km)" and "what percentage".
fn named(tokens: &[Token]) -> Vec<String> {
    let mut found = Vec::new();
    for at in 0..tokens.len() {
        let bracket = tokens[at] == Token::Sign('(');
        let before = tokens[at].word().is_some_and(|word| BEFORE.contains(&word));
        let mut next = at + 1;
        let size = |token: &Token| token.word().is_some_and(|word| SIZES.contains(&word));
        while before && tokens.get(next).is_some_and(size) {
            next += 1;
        }
        let number = |at: usize| tokens.get(at) == Some(&Token::Number);
        let named = unit(tokens, next).filter(|unit| {
            let closed = tokens.get(unit.end) == Some(&Token::Sign(')'));
            // "in week 3" and "apple(s)"
            let other = unit.numbered || number(unit.end);
            let asks = before && asks(tokens, at, unit);
            !other && (asks || bracket && closed && unit.name != "s")
        });
        found.extend(named.map(|unit| unit.sign));
        let share = unit(tokens, at).filter(|unit| unit.sign == "%" && !unit.numbered);
        found.extend(share.map(|unit| unit.sign));
    }
    found
}

/// What a sentence asks for, if it says so.
fn wanted(tokens: &[Token]) -> Option<Wanted> {
    let counts = |at: usize| {
        let after = |words: &&&str| stands(tokens, at, words);
        let size = |words: &&str| at + words.split(' ').count();
        let count = COUNTS.iter().find(after);
        let count = count.map(|words| counted(tokens, size(words)));
        count.or_else(|| {
            let words = AMOUNTS.iter().find(after)?;
            Some(counted(tokens, size(words))).filter(|wanted| !wanted.units.is_empty())
        })
    };
    let count = (0..tokens.len()).rev().find_map(counts).unwrap_or_default();
    if !count.units.is_empty() {
        return Some(count);
    }
    let units = named(tokens);
    let things = count.things;
    (!units.is_empty() || !things.is_empty()).then_some(Wanted { units, things })
}

/// The only unit of the numbers in a question, if none is asked for. A
/// percentage is of something else, and an area has another unit than its sides.
fn only(tokens: &[Token]) -> Option<String> {
    let units = (0..tokens.len()).filter_map(|at| unit(tokens, at));
    let units = units.filter(|unit| unit.numbered).map(Unit::above);
    let signs: Vec<String> = units
        .map(|unit| unit.sign)
        .filter(|sign| sign != "%")
        .collect();
    let one = |mut signs: Vec<&String>| {
        signs.dedup();
        let [only] = signs[..] else { return None };
        Some(only.clone())
    };
    let price = |sign: &&String| currency(sign);
    let price = one(signs.iter().filter(price).collect());
    price.or_else(|| one(signs.iter().collect()).filter(|sign| !spatial(sign)))
}

/// Whether two words are the same one, also in the plural.
fn like(one: &str, other: &str) -> bool {
    let same = one.chars().zip(other.chars()).take_while(|(a, b)| a == b);
    let (same, long) = (same.count(), one.chars().count().max(other.chars().count()));
    one == other || same >= 3 && same + 2 >= long
}

/// A unit without words that change nothing at its end, as in "minutes in
/// total".
pub(super) fn unended(text: &str) -> &str {
    let end = ENDS.iter().find_map(|end| {
        let before = text.strip_suffix(end)?;
        (before.is_empty() || before.ends_with(' ')).then(|| before.trim_end())
    });
    end.unwrap_or(text)
}

/// What the answer to a question can have beside its number.
#[derive(Default)]
pub(super) struct Measure {
    /// The unit that it can have and leave out.
    unit: Option<String>,
    /// Whether the question asks for this unit, as in "in minutes". Then no
    /// other one is right.
    pub(super) strict: bool,
    /// What it counts, as apples in "How many apples are left?".
    things: Vec<String>,
    /// The words that can stand after them.
    words: Vec<String>,
    /// The units for each of which it asks, as kg in "What is the price per
    /// kilogram?".
    rates: Vec<String>,
}

impl Measure {
    /// What a question asks for, from its clean text.
    pub(super) fn new(question: &str) -> Self {
        let text = question.to_lowercase();
        let tokens = tokens(&text);
        let end = |token: &Token| matches!(token, Token::Sign('.' | '?' | '!' | '\n'));
        // The last sentence that asks for something counts.
        let asks = tokens
            .rsplit(end)
            .find_map(|part| Some((part, wanted(part)?)));
        let strict = asks
            .as_ref()
            .is_some_and(|(_, wanted)| !wanted.units.is_empty());
        let (part, wanted) = asks.unwrap_or_else(|| {
            let old = |at: usize| AGES.iter().any(|words| stands(&tokens, at, words));
            let age = (0..tokens.len()).any(old).then(|| "year".to_owned());
            let units = age.or_else(|| only(&tokens)).into_iter().collect();
            let things = Vec::new();
            (&tokens, Wanted { units, things })
        });
        let part = if wanted.things.is_empty() {
            &tokens
        } else {
            part
        };
        let mut words: Vec<String> = part
            .iter()
            .filter_map(|token| token.word().map(str::to_owned))
            .collect();
        // To compare, "d'eau" loses its apostrophe.
        words.extend(part.windows(3).filter_map(|part| match part {
            [Token::Word(one), Token::Sign('\''), Token::Word(other)] => {
                Some(format!("{one}{other}"))
            }
            _ => None,
        }));
        words.sort_unstable();
        words.dedup();
        let mut units = wanted.units;
        units.dedup();
        // The last question, which can have instructions after it.
        let asked = tokens
            .iter()
            .rposition(|token| *token == Token::Sign('?'))
            .and_then(|at| tokens[..at].rsplit(end).next())
            .unwrap_or(&tokens);
        let each = |at: usize| {
            let each = asked[at].word().is_some_and(|word| EACH.contains(&word));
            // "If it loses 2 litres per hour" asks for nothing.
            let given = |from: usize| unit(asked, from).is_some_and(|u| u.numbered && u.end >= at);
            let given = (at.saturating_sub(4)..at).any(given);
            unit(asked, at + 1).filter(|unit| each && !unit.numbered && !given)
        };
        let rates = (0..asked.len()).filter_map(each);
        Self {
            unit: units.pop().filter(|_| units.is_empty()),
            strict,
            things: wanted.things,
            words,
            rates: rates.map(|unit| unit.sign).collect(),
        }
    }

    /// Whether a unit is the one of the question. In the answer to "What is the
    /// price per kilogram?" $/kg is the $ that the question uses.
    fn asked(&self, sign: &str) -> bool {
        let unit = |sign: &str| self.unit.as_deref() == Some(sign);
        let rate = |(above, below): (&str, &str)| {
            unit(above) && self.rates.iter().any(|sign| sign == below)
        };
        unit(sign) || sign.split_once('/').is_some_and(rate)
    }

    /// What is left of the unit of an answer without what the question says
    /// already. Nothing is left of "minutes in total" in the answer to "How many
    /// minutes does it take?".
    pub(super) fn rest(&self, unit: &str) -> String {
        // The spaces around the € of "2 € per kilo" are gone.
        let text = unended(unit.trim()).replace('€', "€ ").replace("€ /", "€/");
        let words: Vec<&str> = text.split_whitespace().collect();
        if words.is_empty() {
            return String::new();
        }
        if words.len() > UNIT {
            return unit.to_owned();
        }
        let known = |word: &&str| {
            let named = self.words.iter().any(|name| like(name, word));
            !MULTIPLES.contains(word) && (named || SMALL.contains(word))
        };
        // "4 whole weeks"
        let size = |word: &&&str| SIZES.contains(*word) && known(word);
        let words = &words[words.iter().take_while(size).count()..];
        let sizes = (1..=words.len().min(4)).rev();
        let mut signs = sizes.filter_map(|size| Some((rate(&words[..size].join(" "))?, size)));
        match signs.next() {
            Some((sign, size)) if words[size..].iter().all(known) => match self.asked(&sign) {
                true => String::new(),
                false => sign,
            },
            None if words
                .first()
                .is_some_and(|word| self.things.iter().any(|thing| like(thing, word)))
                && words[1..].iter().all(known) =>
            {
                String::new()
            }
            _ => unit.to_owned(),
        }
    }
}
