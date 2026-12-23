//! One value in several forms, as in "5√2 ≈ 7.07", "seven" and "x = 2 or x = -2".
use super::{
    amount::{Amount, Span, amount},
    same::{ROUGH, fold, unmarked},
    tongue::Tongue,
};

/// Words that join two forms of one value, as in "1/4, that is, 25%".
const JOINS: [&str; 18] = [
    "or ",
    "i.e. ",
    "i.e., ",
    "that is ",
    "that is, ",
    "which is ",
    "which equals ",
    "o ",
    "es decir ",
    "es decir, ",
    "que es ",
    "ou ",
    "soit ",
    "c'est-à-dire ",
    "oder ",
    "also ",
    "ou seja, ",
    "cioè ",
];

/// Signs between two forms of one value. The first ones also stand for "about".
const SIGNS: [char; 7] = ['≈', '≃', '≅', '≒', '=', '(', ')'];

/// A part of a text with one form of a value.
struct Side<'a> {
    text: &'a str,
    /// The sign before it.
    sign: char,
    /// Whether it is a rounded form of the ones before it, as in "or about 0.17".
    rough: bool,
    amount: Option<Amount>,
    span: Option<Span>,
}

impl<'a> Side<'a> {
    fn new(text: &'a str, sign: char) -> Self {
        let mut rest = text.trim_matches(|c: char| " .,;".contains(c));
        let mut rough = SIGNS[..4].contains(&sign);
        while let Some(after) = JOINS.iter().find_map(|word| after(rest, word)) {
            rest = after;
        }
        while let Some(after) = ROUGH.iter().find_map(|word| after(rest, word)) {
            rest = after.trim_start();
            rough = true;
        }
        // 9π has no value here.
        let known = |amount: &Amount| !amount.unit.contains(['π', '√']);
        Self {
            text: rest,
            sign,
            rough,
            amount: amount(rest).filter(known),
            span: Span::new(rest),
        }
    }

    /// Whether it is a formula whose value is not known here, as 5√2 and 6 × 7.
    fn formula(&self) -> bool {
        let long = |word: &str| word.chars().count() > 2;
        let mut words = self.text.split(|c: char| !c.is_alphabetic());
        let sign = |c: char| c.is_ascii_digit() || "√∛π(-".contains(c);
        let time = self.text.contains(':');
        self.amount.is_none() && self.text.starts_with(sign) && !time && !words.any(long)
    }

    /// Whether it can be the same value as one before it.
    fn agrees(&self, first: &Self) -> bool {
        let stated = self.rough || self.sign == '=';
        let Some((one, other)) = first.amount.as_ref().zip(self.amount.as_ref()) else {
            let formulas = [first, self].iter().all(|side| {
                let known = side.amount.is_some() || side.span.is_some();
                known || side.formula()
            });
            return formulas && (stated || self.same(first));
        };
        let equal = one.is(other) || one.shares(other) || self.same(first);
        equal || (self.rough || one.endless()) && one.rounds_to(other)
    }

    /// Whether both are the same length of time or of another kind.
    fn same(&self, first: &Self) -> bool {
        let spans = first.span.as_ref().zip(self.span.as_ref());
        spans.is_some_and(|(one, other)| one.is(other))
    }
}

/// What follows some words in any letters at the start of a text.
fn after<'a>(text: &'a str, words: &str) -> Option<&'a str> {
    let start = text.get(..words.len())?;
    (start.to_lowercase() == words).then(|| &text[words.len()..])
}

/// The forms of its value that a text gives, as 1/6 and 16.7% in "1/6, or about
/// 16.7%". "42 or 43" has two values and none here.
pub(super) fn sides(text: &str) -> Vec<&str> {
    // Nobody gives more of them, and no value is longer.
    const MOST: usize = 5;
    const LONG: usize = 200;
    const APART: [&str; 7] = [", ", "; ", " or ", " o ", " ou ", " oder ", " oppure "];
    let joined = text.contains(SIGNS) || APART.iter().any(|sign| text.contains(sign));
    if !joined || text.len() > LONG {
        return Vec::new();
    }
    let mut found: Vec<Side> = Vec::new();
    let mut sign = ' ';
    for (at, part) in parts(text, &SIGNS) {
        let mut rest = part;
        loop {
            let next = APART
                .iter()
                .filter_map(|sign| Some((rest.find(sign)?, *sign)));
            let next = next.min();
            let end = next.map_or(rest.len(), |(at, _)| at);
            let side = Side::new(&rest[..end], sign);
            if !side.text.is_empty() {
                found.push(side);
                sign = ' ';
            }
            let Some((at, apart)) = next else { break };
            // The word for "or" belongs to what follows.
            rest = rest[at + apart.len()..].trim_start();
        }
        sign = text[at + part.len()..].chars().next().unwrap_or(' ');
    }
    // The name before the first sign, as in x = 5.
    let name = |side: &Side| side.amount.is_none() && side.span.is_none() && !side.formula();
    let named = found.first().is_some_and(name) && found.get(1).is_some_and(|two| two.sign == '=');
    if named {
        found.remove(0);
    }
    let whole = (2..=MOST).contains(&found.len());
    let agree = || {
        let mut later = found.iter().skip(1);
        later.all(|side| side.agrees(&found[0]))
    };
    match whole && agree() {
        true => found.into_iter().map(|side| side.text).collect(),
        false => Vec::new(),
    }
}

/// The parts of a text between some signs, with the place of each.
fn parts<'a>(text: &'a str, signs: &'a [char]) -> impl Iterator<Item = (usize, &'a str)> {
    let mut from = 0;
    text.split(signs).map(move |part| {
        let at = from;
        let end = at + part.len();
        from = end + text[end..].chars().next().map_or(0, char::len_utf8);
        (at, part)
    })
}

/// The numbers from 0 to 20 in English and in the five other languages.
const ENGLISH: [&str; 21] = [
    "zero",
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
    "twenty",
];
const OTHERS: [&str; 21] = [
    "cero zéro null zero",
    "uno una un une eins ein eine einen um uma",
    "dos deux zwei dois duas due",
    "tres trois drei três tre",
    "cuatro quatre vier quatro quattro",
    "cinco cinq fünf cinque",
    "seis six sechs sei",
    "siete sept sieben sete sette",
    "ocho huit acht oito otto",
    "nueve neuf neun nove",
    "diez dix zehn dez dieci",
    "once onze elf undici",
    "doce douze zwölf doze dodici",
    "trece treize dreizehn treze tredici",
    "catorce quatorze vierzehn catorze quattordici",
    "quince quinze fünfzehn quindici",
    "dieciséis dieciseis seize sechzehn dezesseis dezasseis sedici",
    "diecisiete dix-sept siebzehn dezessete dezassete diciassette",
    "dieciocho dix-huit achtzehn dezoito diciotto",
    "diecinueve dix-neuf neunzehn dezenove dezanove diciannove",
    "veinte vingt zwanzig vinte venti",
];

/// Words for the sign of a number, as in "minus five".
pub(super) const MINUS: [&str; 5] = ["minus", "negative", "menos", "moins", "meno"];

/// A text with digits in place of the number in words that it begins with, as "7
/// continents" for "seven continents".
pub(super) fn digits(text: &str, tongue: Option<Tongue>) -> Option<String> {
    let first = |text: &str| {
        let end = text.find(|c: char| !c.is_alphabetic() && c != '-');
        end.unwrap_or(text.len())
    };
    let number = |word: &str| {
        let english = ENGLISH.iter().position(|name| *name == word);
        // In an English question "once" is no eleven.
        let foreign = tongue.is_some_and(|tongue| tongue != Tongue::English);
        let others = || {
            let null = word == "null" && tongue != Some(Tongue::German);
            let has = |names: &&str| names.split(' ').any(|name| name == word);
            OTHERS.iter().position(has).filter(|_| !null)
        };
        english.or_else(|| foreign.then(others)?)
    };
    let (word, rest) = text.split_at(first(text));
    let small = word.to_lowercase();
    let minus = MINUS.contains(&&*small);
    let (word, rest, sign) = match minus {
        true => {
            let after = rest.strip_prefix(' ')?;
            if after.starts_with(|c: char| c.is_ascii_digit()) {
                return Some(format!("-{after}"));
            }
            let (word, rest) = after.split_at(first(after));
            (word.to_lowercase(), rest, "-")
        }
        false => (small, rest, ""),
    };
    let digits = number(&word)?;
    // "twenty one" is another number.
    let next = rest.trim_start();
    let next = number(&next[..first(next)].to_lowercase());
    let ends = rest.is_empty() || rest.starts_with(' ');
    (ends && next.is_none()).then(|| format!("{sign}{digits}{rest}"))
}

/// Signs and words between two solutions.
const APART: [&str; 12] = [
    ", ", ";", " and ", " or ", " y ", " o ", " et ", " ou ", " und ", " oder ", " e ", " & ",
];

/// The solutions of an equation in any order, each with the name before it, as in
/// "x = 2 or x = -2" and "x = ±2".
pub(super) struct Solutions(Vec<(String, String)>);

impl Solutions {
    pub(super) fn new(text: &str) -> Option<Self> {
        // Nobody writes so many of them.
        const LONG: usize = 200;
        let mut text = Some(text).filter(|text| text.len() < LONG).map(unmarked)?;
        // The y of "x = 3, y = 1" is no word.
        let named = |rest: &str| rest.trim_start().starts_with(['=', '∈']);
        for sign in APART {
            let mut parts = text.split(sign);
            let first = parts.next().unwrap_or_default().to_owned();
            text = parts.fold(first, |text, part| {
                text + if named(part) { sign } else { "\n" } + part
            });
        }
        let mut found = Vec::new();
        let mut name = String::new();
        for item in text.split('\n') {
            let item = item.trim_matches(|c: char| " .,".contains(c));
            // "x = 2, or x = -2"
            let mut words = APART.iter().map(|word| word.trim_start());
            let joined = words.find_map(|word| item.strip_prefix(word).filter(|rest| !named(rest)));
            let item = fold(joined.unwrap_or(item));
            if item.is_empty() {
                continue;
            }
            let (own, value) = item.split_once(['=', '∈']).unwrap_or(("", &item));
            let mut letters = own.chars();
            let letter = letters.next().is_none_or(char::is_alphabetic);
            // The 1 of x_1 only tells one solution from the next.
            let index = letters.all(|c| c.is_ascii_digit() || c == '_' || c == '\'');
            let value = value.trim_matches(|c| "{}[]".contains(c));
            if !letter || !index || value.is_empty() {
                return None;
            }
            name = own.chars().next().map_or(name, String::from);
            let signs = if value.contains('±') {
                &["+", "-"][..]
            } else {
                &[""]
            };
            for sign in signs {
                let value = value.replace('±', sign);
                let value = value.strip_prefix('+').unwrap_or(&value);
                let formula = || {
                    let long = |word: &str| word.chars().count() > 2;
                    let words = value.split(|c: char| !c.is_alphabetic()).any(long);
                    value.contains(|c: char| c.is_ascii_digit()) && !words && !value.contains(' ')
                };
                let value = match amount(value) {
                    Some(amount) => amount.key(),
                    None if formula() => value.to_owned(),
                    None => return None,
                };
                found.push((name.clone(), value));
            }
        }
        found.sort_unstable();
        found.dedup();
        Some(Self(found)).filter(|all| !all.0.is_empty())
    }

    /// The only name of all these solutions, which is empty if they have none.
    fn name(&self) -> Option<&str> {
        let (first, _) = self.0.first()?;
        self.0
            .iter()
            .all(|(name, _)| name == first)
            .then_some(first)
    }

    /// Whether these are the solutions of the reference. `solves` tells whether the
    /// question asks for the solutions of one equation, and for a name whether this
    /// is its unknown.
    pub(super) fn are(&self, reference: &Self, solves: impl Fn(&str) -> bool) -> bool {
        let values = |all: &Self| {
            let mut values: Vec<_> = all.0.iter().map(|(_, value)| value.clone()).collect();
            values.sort_unstable();
            values
        };
        let same = || values(self) == values(reference);
        match (self.name(), reference.name()) {
            (Some(""), Some(name)) => solves(name) && same(),
            (Some(_), Some("")) => same(),
            _ => self.0 == reference.0,
        }
    }
}
