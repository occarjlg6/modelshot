//! Whether two short answers are the same.
use super::{
    clean::{BOX, MATH},
    kind::{self, Kind, figure},
    said::opening,
    words::HOLES,
};
use crate::number::Number;
use std::{collections::BTreeSet, ops::Range};

/// What names the letter or the number of an option after it, as in "option B"
/// and "la respuesta es la letra B".
const OPTION: [&str; 30] = [
    "option",
    "choice",
    "letter",
    "answer",
    "alternative",
    "opción",
    "respuesta",
    "alternativa",
    "letra",
    "inciso",
    "literal",
    "opção",
    "resposta",
    "item",
    "proposition",
    "réponse",
    "choix",
    "lettre",
    "antwort",
    "antwortmöglichkeit",
    "buchstabe",
    "opzione",
    "risposta",
    "lettera",
    // Articles.
    "the",
    "la",
    "el",
    "le",
    "a",
    "die",
];
const ARTICLES: usize = 6;

/// What joins one answer to the next, as in "(A) and (C)".
const JOINS: [&str; 17] = [
    "and", "or", "also", "y", "o", "e", "también", "et", "ou", "aussi", "und", "oder", "auch",
    "também", "anche", "&", "+",
];

/// What begins the reason for an answer, or a remark about it as in "42, not
/// 43".
const REASONS: [&str; 35] = [
    ", i.e. ",
    ", that is, ",
    " because ",
    " since ",
    " due to ",
    " given that ",
    ", as it ",
    ", as the ",
    ", which ",
    ", who ",
    ", not ",
    " porque ",
    " ya que ",
    " puesto que ",
    ", pues ",
    ", que ",
    ", quien ",
    ", no ",
    " parce que ",
    " puisque ",
    ", car ",
    ", qui ",
    ", pas ",
    " weil ",
    ", da ",
    ", denn ",
    ", nicht ",
    " já que ",
    ", pois ",
    ", não ",
    " perché ",
    " poiché ",
    " dato che ",
    ", che ",
    ", non ",
];

/// Words that deny what stands after them.
pub(super) const DENY: [&str; 13] = [
    "not", "no", "cannot", "never", "nunca", "jamás", "pas", "jamais", "nicht", "nie", "niemals",
    "non", "não",
];

/// Marks that stand around an answer. Those at the end can also belong to a
/// name, such as __init__.
const PAIRS: [(&str, &str); 8] = [
    ("$$", "$$"),
    ("$", "$"),
    ("*", "*"),
    ("\"", "\""),
    ("'", "'"),
    ("«", "»"),
    ("__", "__"),
    ("_", "_"),
];

const BRACKETS: [(char, char); 3] = [('(', ')'), ('[', ']'), ('{', '}')];

/// What makes the words after a dash more than a remark, as in "42 — minus the
/// 3 holidays" and "Monday — until Friday".
const CHANGES: [&str; 44] = [
    "minus", "plus", "less", "until", "till", "through", "unless", "except", "together", "with",
    "without", "times", "menos", "más", "hasta", "salvo", "excepto", "junto", "con", "sin", "por",
    "moins", "jusqu", "sauf", "avec", "sans", "fois", "bis", "außer", "mit", "ohne", "mal", "mais",
    "até", "exceto", "com", "sem", "vezes", "meno", "più", "fino", "tranne", "senza", "per",
];

/// Where a remark after a dash begins, as in "42 — six times seven". "London -
/// Paris", "10 - x + 3" and "7 - 3" have none.
fn remark(text: &str) -> Option<usize> {
    let at = text.find('—').or_else(|| text.find(" - "))?;
    let after = text[at..].trim_start_matches([' ', '-', '—']);
    let first = after.split([' ', '\'']).next()?;
    let word = first.starts_with(char::is_lowercase) && first.chars().nth(1).is_some();
    let more = [&JOINS[..], &CHANGES]
        .iter()
        .any(|list| list.contains(&first))
        || after.contains('—')
        || after.contains(" - ");
    (word && after.split(' ').count() > 2 && !more).then_some(at)
}

/// Words with a point that ends nothing before a number, as in "No. 5".
const SHORTENED: [&str; 10] = [
    "no", "nr", "núm", "vol", "fig", "art", "p", "pp", "ch", "sec",
];

/// Whether a point ends no sentence, because the text before it is a word such
/// as "No" and a number follows.
fn shortened(before: &str, after: &str) -> bool {
    let word = before.rsplit(|c: char| !c.is_alphabetic()).next();
    after.starts_with(|c: char| c.is_ascii_digit())
        && word.is_some_and(|word| SHORTENED.contains(&&*word.to_lowercase()))
}

/// The first sentence of a text, without a remark after a dash. The point of
/// 3.5 ends nothing.
pub(super) fn sentence(text: &str) -> &str {
    let end = text.find(". ");
    let end = end.filter(|&at| !shortened(&text[..at], &text[at + 2..]));
    let text = end.map_or(text, |at| &text[..=at]);
    remark(text).map_or(text, |at| text[..at].trim_end())
}

/// An answer without the reason that follows it.
pub(super) fn reasoned(text: &str) -> &str {
    let ends = REASONS.iter().filter_map(|reason| text.find(reason));
    ends.min().map_or(text, |at| &text[..at])
}

/// Whether a word begins a reason, as in "Because 3x = 126".
pub(super) fn reasons(word: &str) -> bool {
    let first = |reason: &&str| reason.trim_matches([' ', ',']).split(' ').next() == Some(word);
    REASONS.iter().any(first)
}

/// The first sentence of an answer, without the reason that follows it.
pub(super) fn short(text: &str) -> &str {
    sentence(reasoned(text))
}

/// Whether a word is the label of another option, such as "(C)" or "C:".
fn labels(word: &str, last: bool) -> bool {
    let mut signs = word.trim_start_matches(['(', '[']).chars();
    let Some(label) = signs.next().filter(char::is_ascii_alphanumeric) else {
        return false;
    };
    match signs.next() {
        Some(')' | ']') => true,
        Some('.' | ':') => label.is_ascii_uppercase() && signs.next().is_none() && !last,
        _ => false,
    }
}

/// The label of an option and its text, as in "(B) Dolphin", "B. Dolphin" and
/// "B - Dolphin". Only a letter counts unless `numbered`, because the steps of
/// an explanation have numbers.
pub(super) fn option(text: &str, numbered: bool) -> Option<(&str, &str)> {
    let inside = text.strip_prefix(['(', '[']);
    let label = inside.unwrap_or(text);
    let digits = label.len() - label.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let size = match digits {
        0 if label.starts_with(|c: char| c.is_ascii_alphabetic()) => 1,
        1 | 2 if numbered => digits,
        _ => return None,
    };
    let (label, rest) = label.split_at(size);
    let rest = match inside {
        Some(_) => rest
            .strip_prefix([')', ']'])?
            .trim_start_matches([':', '.']),
        None if digits == 0 && (rest.starts_with(" - ") || rest.starts_with(" (")) => rest,
        None => rest.strip_prefix([')', ':', '.'])?,
    };
    let rest = rest.strip_prefix(' ')?;
    let name = rest.trim_start_matches("- ").trim();
    let mut words = name.split(' ').peekable();
    let first = words.peek()?.trim_matches(['(', ')']).to_lowercase();
    // "A - B", "A (B)" and "A - B and C" name several options.
    let single = match first.len() {
        1 => name
            .split(' ')
            .nth(1)
            .is_none_or(|next| JOINS.contains(&next)),
        _ => false,
    };
    let mut several = JOINS.contains(&&*first) || rest.starts_with(['-', '(']) && single;
    while let Some(word) = words.next() {
        several |= labels(word, words.peek().is_none());
    }
    (!name.is_empty() && !several).then_some((label, name))
}

/// What a few words such as "option B" and "la letra B" name.
pub(super) fn chosen(text: &str) -> &str {
    let mut rest = text;
    let mut named = false;
    // In "A (B)" the first letter is an option, too.
    while let Some((word, after)) = rest.split_once(' ')
        && word != "A"
    {
        let word = word.to_lowercase();
        let word = word.strip_prefix("l'").unwrap_or(&word);
        let Some(at) = OPTION.iter().position(|known| *known == word) else {
            break;
        };
        named |= at < OPTION.len() - ARTICLES;
        rest = after.trim_start_matches([' ', '*']);
    }
    let label = rest.trim_start_matches(['(', '[']);
    let digits = label.len() - label.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let size = match digits {
        0 => usize::from(label.starts_with(|c: char| c.is_ascii_alphabetic())),
        1 | 2 if named => digits,
        _ => 0,
    };
    let ends = !label[size..].starts_with(char::is_alphanumeric);
    if size > 0 && ends { rest } else { text }
}

/// The value of an equation, as in x = 5 and 6 × 7 = 42. "x = 5 or x = 6" has
/// two.
pub(super) fn value(text: &str) -> Option<&str> {
    let (left, right) = text.rsplit_once('=')?;
    let compares = left.ends_with(['=', '!', '<', '>', ':']) || right.starts_with(['=', '>']);
    let mut steps = left.split('=').skip(1);
    let several = left.contains([',', ';']) || steps.any(|s| s.contains(char::is_alphabetic));
    (!compares && !several).then(|| right.trim())
}

/// The number before its calculation, as in "42 = 6 × 7".
fn explained(text: &str) -> Option<&str> {
    let (number, sum) = text.split_once(" = ")?;
    let one = amount(number).is_some() && amount(sum.trim_end_matches('.')).is_none();
    (one && !sum.contains('=')).then_some(number)
}

/// Whether what stands before a value can have it. "Undefined at x = 5" does
/// not give x a value.
fn gives(text: &str) -> bool {
    let name = text.split('=').next().unwrap_or_default().to_lowercase();
    !name.split(' ').any(|word| HOLES.has(word))
}

/// Text without marks for bold and code, which can stand around any part of
/// it. In 5**2 and 5 ** 2 they are no marks.
pub(super) fn unmarked(text: &str) -> String {
    let mut text = text.replace([BOX[0], BOX[1], MATH], "");
    for mark in ["**", "`"] {
        let mut out = String::with_capacity(text.len());
        let mut rest = &*text;
        while let Some((before, after)) = rest.split_once(mark) {
            out.push_str(before);
            let sides = [before.chars().next_back(), after.chars().next()];
            let within = |is: fn(char) -> bool| sides.iter().all(|side| side.is_some_and(is));
            if within(char::is_alphanumeric) || within(char::is_whitespace) {
                out.push_str(mark);
            }
            rest = after;
        }
        out.push_str(rest);
        text = out;
    }
    text
}

/// The picture that some models put beside an answer, as in "42 🎉". The suits
/// of cards and the signs of chess belong to an answer.
pub(super) fn picture(c: char) -> bool {
    matches!(
        c,
        '\u{1f1e6}'..='\u{1faff}' | '✨' | '⭐' | '❤' | '❗' | '❓' | '⚠' | '⚡'
    ) || matches!(
        c,
        '➡' | '⬅' | '⬆' | '⬇' | '☀' | '⏰' | '⌛' | '⏳' | '♻' | '✊'..='✍'
    )
}

/// A line without the marks of a quotation, of a title and of a result, as in
/// "> 42", "#### 42" and "→ 42".
pub(super) fn raised(line: &str) -> &str {
    let mut rest = line;
    let signs = ["> ", ">>> ", "=> ", "-> ", "→ ", "⇒ ", "∴ "];
    while let Some(quoted) = signs.iter().find_map(|sign| rest.strip_prefix(sign)) {
        rest = quoted.trim_start();
    }
    let title = rest.trim_start_matches('#');
    if title.len() < rest.len() && title.starts_with(' ') {
        rest = title.trim_start();
    }
    rest
}

/// The text before a note that names a source, such as `[1]`, `[^1]` and
/// 【1†source】.
fn cited(text: &str) -> Option<&str> {
    if let Some(text) = text.strip_suffix('】') {
        return text.rfind('【').map(|at| &text[..at]);
    }
    let (before, note) = text.strip_suffix(']')?.rsplit_once('[')?;
    let number = (1..4).contains(&note.len()) && note.bytes().all(|b| b.is_ascii_digit());
    // x[1] and x = [1] are answers.
    let end = before.trim_end();
    let ends = end.ends_with(|c: char| c.is_alphanumeric() || ".,!)]\"'%°".contains(c));
    let apart = end.len() < before.len() || !end.ends_with(char::is_alphanumeric);
    (note.starts_with('^') || number && ends && apart).then_some(before)
}

/// The text without its outermost mark or its last sign.
fn inner(text: &str, reply: bool) -> Option<&str> {
    let pairs = if reply { &PAIRS[..] } else { &PAIRS[..6] };
    let around = pairs.iter().find_map(|(open, close)| {
        let inside = text.strip_prefix(open)?.strip_suffix(close)?;
        (!inside.contains(open) && !inside.contains(close)).then_some(inside)
    });
    let sign = || {
        let last = text.chars().next_back()?;
        // A row of dots goes at once.
        let rest = text.trim_end_matches(last);
        // 5! is a number and "Paris!" is not.
        let word = rest.chars().rev().take_while(|c| c.is_alphabetic()).count() > 1;
        let ends = ['.', ',', ';', ':', '?'].contains(&last) || last == '!' && word;
        // "2, 3, 4, ..." goes on.
        let more = text.ends_with("...") && text.contains(", ");
        (ends && !more).then_some(rest)
    };
    // A mark can begin before the words that announce the answer, as in
    // (Answer: 42) and *Answer: 42*.
    let open = || {
        let odd = |mark: &str| text.matches(mark).count() % 2 == 1;
        let marks = ["*", "\"", "'", "__", "_"];
        let mark = marks.iter().find(|m| text.ends_with(**m) && odd(m));
        let count = |c: char| text.matches(c).count();
        let bracket = BRACKETS
            .iter()
            .find(|(a, b)| text.ends_with(*b) && count(*b) > count(*a));
        let long = mark.map(|m| m.len()).or(bracket.map(|_| 1))?;
        Some(&text[..text.len() - long])
    };
    let bare = || {
        let bare = raised(text).trim_matches(|c| picture(c) || c == ' ');
        (bare.len() < text.len()).then_some(bare)
    };
    let next = around.or_else(sign).or_else(|| {
        reply
            .then(|| open().or_else(bare).or_else(|| cited(text)))
            .flatten()
    });
    next.map(str::trim).filter(|text| !text.is_empty())
}

/// An answer in every form from the whole text to its core.
fn forms(text: &str, reply: bool) -> Vec<String> {
    let mut next = Some(text.trim()).filter(|text| !text.is_empty());
    let mut found = Vec::new();
    // Nobody writes this many marks, and a row of dots has thousands.
    while let Some(text) = next.filter(|_| found.len() < 12) {
        found.push(text.to_owned());
        next = inner(text, reply);
    }
    found
}

/// A date or a time without the zeros that only fill it up, as in 2028-02-09
/// and 08:30. The minutes of 8:05 keep theirs.
fn unpadded(digits: &str) -> String {
    let short = |group: &str| match group.as_bytes() {
        [b'0', b'1'..=b'9'] => group[1..].to_owned(),
        _ => group.to_owned(),
    };
    if digits.contains(':') {
        let hour = |time: &str| match time.as_bytes() {
            [b'0', b'0'..=b'9', b':', ..] => time[1..].to_owned(),
            _ => time.to_owned(),
        };
        return digits.split('-').map(hour).collect::<Vec<_>>().join("-");
    }
    let date = ["-", "/"].iter().find_map(|sign| {
        let groups: Vec<_> = digits.split(sign).collect();
        let whole = |group: &&str| {
            (1..5).contains(&group.len()) && group.chars().all(|c| c.is_ascii_digit())
        };
        let three = groups.len() == 3 && groups.iter().all(whole);
        three.then(|| groups.into_iter().map(short).collect::<Vec<_>>().join(sign))
    });
    date.unwrap_or_else(|| digits.to_owned())
}

/// Signs that mean the same with and without spaces around them, as in
/// y = 2x+3.
const TIGHT: &str = "=+-*/^×·÷<>≤≥≠≈:→⇒∪∩()[]{}";

/// Text to compare, without what never makes an answer another one.
fn fold(text: &str) -> String {
    let words: Vec<_> = text.split_whitespace().collect();
    let text = words.join(" ").to_lowercase().replace("sqrt(", "√(");
    let within = |c: char| c.is_ascii_digit() || ":-/".contains(c);
    let runs = text.split_inclusive(|c| !within(c)).map(|run| {
        let digits = run.trim_end_matches(|c| !within(c));
        unpadded(digits) + &run[digits.len()..]
    });
    let signs: Vec<char> = runs.collect::<String>().chars().collect();
    let mut out = String::with_capacity(text.len());
    for (i, &c) in signs.iter().enumerate() {
        let before = i.checked_sub(1).map_or(' ', |at| signs[at]);
        let after = signs.get(i + 1).copied().unwrap_or(' ');
        let spare = match c {
            // 5'3 and 53 differ, and so do ['1'] and [1].
            '\'' | '"' => !before.is_ascii_digit() && !after.is_ascii_digit(),
            ' ' => {
                let tight = TIGHT.contains(before) || TIGHT.contains(after);
                tight || ",$€£°".contains(before) || ",$€£%°".contains(after)
            }
            // Na^+ is Na+.
            '^' => {
                let next = signs.get(i + 2);
                "+-".contains(after) && !next.is_some_and(|c| c.is_alphanumeric())
            }
            _ => false,
        };
        if !spare {
            out.push(c);
        }
    }
    unbracketed(&out)
}

/// Text without the brackets around a number or a word that need none, as in
/// x^(2), √(2) and 1/(n).
fn unbracketed(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('(') {
        out.push_str(before);
        rest = after;
        let sign = before.chars().next_back().filter(|c| "^/√∛".contains(*c));
        let inside = match sign {
            Some('^') => after.strip_prefix('-').unwrap_or(after),
            _ => after,
        };
        let digits = inside.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.');
        let end = match digits.len() < inside.len() {
            true => digits,
            false => inside.trim_start_matches(char::is_alphabetic),
        };
        let single = sign.is_some() && end.len() < inside.len();
        // √(2)5 is not √25.
        let next = end.strip_prefix(')').filter(|next| {
            let digits = inside.starts_with(|c: char| c.is_ascii_digit());
            single && !(digits && next.starts_with(|c: char| c.is_ascii_digit()))
        });
        match next {
            Some(next) => {
                out.push_str(&after[..after.len() - end.len()]);
                rest = next;
            }
            None => out.push('('),
        }
    }
    out + rest
}

/// A number and its unit, as in 1,500 m and $42. The unit of 42 is empty.
struct Amount {
    number: Number,
    /// The number if its only sign separates the thousands, as in 1.234.
    thousands: Option<Number>,
    unit: String,
}

impl Amount {
    fn new(number: &str, unit: &str) -> Option<Self> {
        Some(Self {
            number: Number::read(number)?,
            thousands: Number::thousands(number),
            unit: unit.to_owned(),
        })
    }

    /// Whether a reply means the amount of the reference, where a point always
    /// stands before the decimals. A reply can write 1234 as 1.234 and 1.234
    /// as 1,234, because models write what their language writes. 2,000 is
    /// never 2.
    fn is(&self, reference: &Self) -> bool {
        let thousands = self.thousands.as_ref().is_some_and(|number| {
            *number == reference.number || Some(number) == reference.thousands.as_ref()
        });
        (self.number == reference.number || thousands) && self.unit == reference.unit
    }
}

/// Units with a sign and with a word or a code.
const UNITS: [(&str, &str); 14] = [
    ("eur", "€"),
    ("euro", "€"),
    ("euros", "€"),
    ("usd", "$"),
    ("dollar", "$"),
    ("dollars", "$"),
    ("gbp", "£"),
    ("percent", "%"),
    ("per cent", "%"),
    ("prozent", "%"),
    ("por ciento", "%"),
    ("por cento", "%"),
    ("pour cent", "%"),
    ("per cento", "%"),
];

/// The length of the power of ten after a number, as in 3 × 10^8 m/s, 10^6 km
/// and 3e8 m/s.
fn power(number: &str, after: &str) -> usize {
    let ten = after.strip_prefix(['×', '·', '*']);
    let ten = ten.and_then(|after| after.strip_prefix("10^"));
    let power = ten
        .or_else(|| after.strip_prefix('^').filter(|_| number == "10"))
        .or_else(|| after.strip_prefix('e'));
    let digits = |power: &str| {
        let rest = power.strip_prefix(['-', '+']).unwrap_or(power);
        let end = rest.trim_start_matches(|c: char| c.is_ascii_digit());
        (end.len() < rest.len()).then(|| after.len() - end.len())
    };
    power.and_then(digits).unwrap_or(0)
}

/// The amount of a text that has nothing else.
fn amount(text: &str) -> Option<Amount> {
    if let Some(amount) = Amount::new(text, "") {
        return Some(amount);
    }
    let digit = |c: char| c.is_ascii_digit();
    // "4, 5 km" has two numbers.
    let mut parts = text.split(',').skip(1);
    if parts.any(|part| part.starts_with(' ') && part.trim_start().starts_with(digit)) {
        return None;
    }
    let text = fold(text).replace(" x 10^", "×10^");
    let (minus, text) = text
        .strip_prefix('-')
        .map_or(("", &*text), |rest| ("-", rest));
    let currency = text.starts_with(['$', '€', '£']);
    let rest = text.trim_start_matches(['$', '€', '£']);
    let end = rest.char_indices().find(|&(at, c)| {
        let group = c == ' ' && rest[at + 1..].starts_with(digit);
        !digit(c) && !".,'".contains(c) && !group
    });
    let end = end.map_or(rest.len(), |(at, _)| at);
    let end = end + power(&rest[..end], &rest[end..]);
    let (number, unit) = rest.split_at(end);
    let name = unit.trim_start();
    let known = UNITS.iter().find(|(word, _)| *word == name);
    let sign = &text[..text.len() - rest.len()];
    // "1.0-beta" is a version, and "5 km 300" has two numbers.
    let measures = name.starts_with(|c: char| c.is_alphabetic() || "$€£%°".contains(c))
        && name
            .char_indices()
            .all(|(at, c)| !digit(c) || name[..at].ends_with('^'));
    let unit = match (currency, known) {
        (true, None) if unit.is_empty() => sign,
        // $42 USD
        (true, Some((_, other))) if sign == *other => sign,
        (true, _) => return None,
        (false, Some((_, sign))) => sign,
        (false, None) if !measures => return None,
        // A program that prints "3 a" does not print "3a".
        (false, None) if name.len() == 1 => unit,
        (false, None) => name,
    };
    Amount::new(&format!("{minus}{number}"), unit)
}

/// The M of a million or the m of a thousandth at the start of a unit. "5 mW"
/// is not 5 MW, while "5 KM" is 5 km.
fn scale(text: &str) -> Option<char> {
    let number = text.trim_start_matches(|c: char| !c.is_alphabetic());
    let mut letters = number.chars();
    let first = letters.next().filter(|c| ['m', 'M'].contains(c))?;
    let symbol = letters.next().is_none_or(char::is_uppercase);
    (symbol && text.contains(|c: char| c.is_ascii_digit())).then_some(first)
}

/// A list with commas in place of other signs and of the word before its last
/// item, as in "Ana, Berta and Carla", "Ana → Berta → Carla" and "2; 3; 4".
fn listed(text: &str) -> Option<String> {
    for sign in [" → ", " -> ", "; "] {
        if text.contains(sign) {
            return Some(text.replace(sign, ", "));
        }
    }
    let words = [" and ", " & ", " y ", " e ", " et ", " und "];
    let last = words
        .iter()
        .filter_map(|word| Some((text.rfind(word)?, word)));
    let (at, word) = last.max()?;
    // "2 and 3 and 4"
    if !text.contains(',') {
        return Some(text.replace(word, ", "));
    }
    let before = text[..at].trim_end_matches(',');
    Some(format!("{before}, {}", &text[at + word.len()..]))
}

/// The items of a list in one line, as in "1. Ana 2. Berta 3. Carla".
fn numbered(text: &str) -> Option<String> {
    let mark = |number: usize| [format!("{number}. "), format!("{number}) ")];
    let mut rest = mark(1).iter().find_map(|mark| text.strip_prefix(&**mark))?;
    let mut items = Vec::new();
    for number in 2.. {
        let next = mark(number);
        let next = next
            .iter()
            .find_map(|mark| rest.split_once(&format!(" {mark}")));
        let Some((item, after)) = next else { break };
        items.push(item.trim_end_matches([',', ';', '.']));
        rest = after;
    }
    items.push(rest);
    (items.len() > 1).then(|| items.join(", "))
}

/// Yes and no, and true and false.
const VERDICTS: [&str; 21] = [
    "yes",
    "no",
    "true",
    "false",
    "sí",
    "si",
    "verdadero",
    "falso",
    "oui",
    "non",
    "vrai",
    "faux",
    "ja",
    "nein",
    "wahr",
    "falsch",
    "sim",
    "não",
    "verdadeiro",
    "sì",
    "vero",
];

/// The yes or no at the start of a text, as in "No, 91 is not prime". "No one"
/// and "No. 5" have none, and "True, false, true" has three.
pub(super) fn verdict(text: &str) -> Option<&str> {
    let known = |text: &str| {
        let end = text
            .find(|c: char| !c.is_alphabetic())
            .unwrap_or(text.len());
        VERDICTS
            .contains(&&*text[..end].to_lowercase())
            .then_some(end)
    };
    let (word, after) = text.split_at(known(text)?);
    let ends = after.is_empty()
        || after.starts_with([',', '.', ';', ':', '!'])
        || [" —", " - ", " ("]
            .iter()
            .any(|sign| after.starts_with(sign));
    let next = after.trim_start_matches(|c: char| !c.is_alphanumeric());
    let number = after.starts_with('.') && next.starts_with(|c: char| c.is_ascii_digit());
    // "Yes, but no."
    let end = after.trim_end_matches(|c: char| !c.is_alphanumeric());
    let both = end
        .rsplit(' ')
        .next()
        .is_some_and(|last| known(last).is_some());
    (ends && !number && !both && known(next).is_none()).then_some(word)
}

/// What stands before a remark in brackets, as in "Paris (France)", "42 (6 ×
/// 7)" and "85 (1 hour 25 minutes)". "42 (or 43)" has none.
fn noted(text: &str) -> Option<&str> {
    let (before, note) = text.strip_suffix(')')?.rsplit_once(" (")?;
    if verdict(text).is_some() {
        return Some(before);
    }
    let words = || {
        note.split(|c: char| !c.is_alphanumeric())
            .map(str::to_lowercase)
            .filter(|word| !word.is_empty())
    };
    let first = words().next().unwrap_or_default();
    // "42 (without the last day)" can be another number, and "Carla (the only
    // one without an alibi)" is Carla.
    let number = figure(before).is_some();
    let open = JOINS.contains(&&*first)
        || words().any(|word| {
            let changes = DENY.contains(&&*word) || CHANGES.contains(&&*word);
            number && changes || IFS.contains(&&*word) || word == "or"
        });
    // "A (B and C)" has several options.
    let letters = [before, note]
        .iter()
        .all(|text| kind::kind(text) == Kind::Letter);
    if open || letters || note.chars().count() < 2 {
        return None;
    }
    if number {
        // "42 (minutes)" has a unit, and "42 (forty-two)" has none.
        let word = ROUGH.contains(&&*format!("{note} ")) || note.contains([' ', '-']);
        let digits = note.contains(|c: char| c.is_ascii_digit());
        // "42 (43)" has two answers.
        let unit = |text: &str| kind::words(text).into_iter().next().map(|(_, word)| word);
        let rival = figure(note).is_some_and(|other| Some(other) != figure(before));
        let same = !note.contains('%') && (unit(note).is_none() || unit(note) == unit(before));
        return (if digits { !(rival && same) } else { word }).then_some(before);
    }
    Some(before)
}

/// What begins a condition.
const IFS: [&str; 9] = [
    "if", "unless", "si", "wenn", "falls", "se", "maybe", "perhaps", "possibly",
];

/// What makes a number no exact one. The number counts all the same.
const ROUGH: [&str; 14] = [
    "approximately ",
    "approx. ",
    "about ",
    "around ",
    "roughly ",
    "aproximadamente ",
    "unos ",
    "environ ",
    "etwa ",
    "ungefähr ",
    "circa ",
    "ca. ",
    "≈",
    "~",
];

/// The number in "about 42" and "≈ 42".
fn rough(text: &str) -> Option<&str> {
    let small = text.to_lowercase();
    let word = ROUGH.iter().find(|word| small.starts_with(**word))?;
    let rest = text.get(word.len()..)?.trim_start();
    rest.starts_with(|c: char| c.is_ascii_digit() || "-$€£".contains(c))
        .then_some(rest)
}

/// A text ready to compare.
struct Form {
    text: String,
    number: Option<Amount>,
    scale: Option<char>,
    /// Whether the brackets around it were left out.
    bare: bool,
}

impl Form {
    /// A text, and also the one between its brackets.
    fn all(text: &str) -> impl Iterator<Item = Self> {
        let inside = BRACKETS.iter().find_map(|&(open, close)| {
            let inside = text.strip_prefix(open)?.strip_suffix(close)?;
            Some((inside.trim(), true))
        });
        let texts = [Some((text, false)), inside].into_iter().flatten();
        texts.map(|(text, bare)| Self {
            text: fold(text),
            number: amount(text),
            scale: scale(text),
            bare,
        })
    }

    /// Whether a reply is the same as the reference, letter by letter or by
    /// its value. Only one of them can have brackets that the other one has
    /// not.
    fn is(&self, reference: &Self) -> bool {
        let same = !self.text.is_empty() && self.text == reference.text;
        let numbers = self.number.as_ref().zip(reference.number.as_ref());
        let equal = numbers.is_some_and(|(one, other)| one.is(other));
        let scales = self.scale.zip(reference.scale);
        let scaled = scales.is_none_or(|(one, other)| one == other);
        (same || equal) && scaled && !(self.bare && reference.bare)
    }
}

/// An answer or a reference in every form that counts.
pub(super) struct Forms {
    all: Vec<Form>,
    /// The label and the text of an option, as in "B) Dolphin".
    option: Option<[Vec<Form>; 2]>,
}

impl Forms {
    fn new(mut texts: Vec<String>, option: Option<(&str, &str)>) -> Self {
        let mut seen = BTreeSet::new();
        texts.retain(|text| seen.insert(text.clone()));
        Self {
            all: texts.iter().flat_map(|text| Form::all(text)).collect(),
            option: option.map(|(label, name)| [label, name].map(|t| Form::all(t).collect())),
        }
    }

    pub(super) fn reference(text: &str) -> Self {
        let mut texts = forms(&unmarked(text), false);
        let core = texts.last().cloned().unwrap_or_default();
        texts.extend(listed(&core));
        // "B)" is the letter of an option.
        let label = core.strip_suffix([')', ']']).filter(|label| {
            let known = |c: char| c.is_ascii_alphanumeric();
            (1..3).contains(&label.len()) && label.chars().all(known)
        });
        texts.extend(label.map(str::to_owned));
        // "B. Dolphin" could be a name, as "J. Smith" is.
        let option = option(&core, true).filter(|(label, _)| {
            let after = core.trim_start_matches(['(', '[']).strip_prefix(label);
            after.is_some_and(|after| after.starts_with([')', ']']))
        });
        let mut forms = Self::new(texts, option);
        // The output "13 900" of a program is no number.
        let apart = |w: &[u8]| w[1] == b' ' && w[0].is_ascii_digit() && w[2].is_ascii_digit();
        if text.as_bytes().windows(3).any(apart) {
            forms.all.iter_mut().for_each(|form| form.number = None);
        }
        forms
    }

    /// The whole answer, the answer without the reason or the sentences that
    /// follow it, the label and the text of an option, and the value of an
    /// equation.
    pub(super) fn answer(text: &str, announced: bool) -> Self {
        // "Is it 42?" gives no answer.
        let asks = !announced && text.ends_with('?');
        let mut texts = forms(&unmarked(text), true);
        let core = texts.last().cloned().unwrap_or_default();
        let text = chosen(reasoned(&core));
        if let Some(list) = numbered(text) {
            texts.push(list);
            return Self::new(texts, None);
        }
        let option = option(text, announced);
        let mut parts = vec![text];
        if let Some((label, name)) = option {
            parts.extend([label, name, sentence(name)]);
        }
        // The point after a letter or after the number of a step ends nothing.
        let first = sentence(text);
        let letter = first.len() == 2 && first.starts_with(|c: char| c.is_ascii_alphabetic());
        let list = listed(first);
        if !letter && (announced || first != "1.") {
            parts.push(first);
            parts.extend(value(first).filter(|_| gives(first)));
            parts.extend(explained(first));
            parts.extend(list.as_deref());
            parts.extend(rough(first));
            parts.extend(verdict(text));
            parts.extend(noted(first));
            parts.extend(opening(text, true).filter(|_| !asks));
        }
        texts.extend(parts.into_iter().flat_map(|part| forms(part, true)));
        Self::new(texts, option)
    }

    /// Whether this answer is the one of the reference.
    pub(super) fn is(&self, reference: &Self) -> bool {
        let any = |others: &[Form]| self.all.iter().any(|one| others.iter().any(|o| one.is(o)));
        any(&reference.all)
            || reference.option.as_ref().is_some_and(|[label, name]| {
                // "C) Dolphin" is not the option "B) Dolphin".
                any(label) || self.option.is_none() && any(name)
            })
    }
}

/// Text in which another one is looked for. A sign between two values belongs to
/// none of them, as in "40, 42", "in total - 42" and "42 / 7".
fn apart(text: &str) -> String {
    let text = text.replace(", ", "; ").replace(" - ", " — ");
    fold(&text.replace(" / ", " ÷ "))
}

/// The same from its first letter, digit or minus on.
fn start(text: &str) -> String {
    let text = unmarked(text).replace('$', "");
    apart(text.trim_start_matches(|c: char| !c.is_alphanumeric() && c != '-'))
}

/// An answer without what surrounds it.
fn core(answer: &str) -> String {
    let core = forms(&unmarked(answer), true).pop();
    core.map(|core| start(&core)).unwrap_or_default()
}

/// Whether a part of a text is a whole word or a whole number. 42 is none in
/// 0.42, -42, 1/42, 42%, 42^2 and 42-45, and in 50-42 it is one.
fn whole(text: &str, part: Range<usize>) -> bool {
    let (before, after) = (&text[..part.start], &text[part.end..]);
    let mut before = before.chars().rev().chain([' ', ' ']);
    let mut after = after.chars().chain([' ', ' ']);
    let (last, next) = (before.next(), after.next());
    let digit = |c: Option<char>| c.is_some_and(char::is_numeric);
    let sign = |c: Option<char>, signs: &str| c.is_some_and(|c| signs.contains(c));
    let (above, below) = (before.next(), after.next());
    let minus = sign(last, "-") && !digit(above) && !sign(above, ")");
    let number = digit(text[part.clone()].chars().next());
    let begins = number && (minus || sign(last, ",.:") && digit(above));
    let number = digit(text[part].chars().next_back());
    let goes_on = number && (sign(next, "%") || sign(next, ",.:-") && digit(below));
    let joined = |c: Option<char>| c.is_some_and(char::is_alphanumeric) || sign(c, "/^");
    !joined(last) && !joined(next) && !begins && !goes_on
}

/// Whether a text to compare has a word or a number that no other word denies,
/// as "not 42" does.
fn holds(text: &str, core: &str) -> bool {
    // To prepare the search for a long core takes time, also in a short text.
    (1..=text.len()).contains(&core.len())
        && text.match_indices(core).any(|(at, _)| {
            let word = || text[..at].trim_end().rsplit(' ').next();
            whole(text, at..at + core.len()) && word().is_none_or(|word| !DENY.contains(&word))
        })
}

/// An answer, ready to be looked for in other texts.
pub(super) struct Known {
    text: String,
    core: String,
    answer: Forms,
    reference: Forms,
}

impl Known {
    pub(super) fn new(answer: &str) -> Self {
        Self {
            text: apart(&unmarked(answer)),
            core: core(answer),
            answer: Forms::answer(answer, true),
            reference: Forms::reference(answer),
        }
    }

    /// Whether a text about the answer repeats it, as "the answer is B, which
    /// breathes air" does after "Answer: B".
    pub(super) fn repeats(&self, text: &str) -> bool {
        let about = start(text);
        let begins = !self.core.is_empty() && about.starts_with(&self.core);
        begins && whole(&about, 0..self.core.len()) || self.is(text)
    }

    /// Whether a text is the same answer.
    pub(super) fn is(&self, text: &str) -> bool {
        Forms::answer(text, true).is(&self.reference) || self.answer.is(&Forms::reference(text))
    }

    /// Whether the answer stands in a text.
    pub(super) fn stands_in(&self, text: &str) -> bool {
        holds(&apart(&unmarked(text)), &self.core)
    }

    /// Whether a value is a part of the answer, as Ana in "Ana, Berta".
    pub(super) fn has(&self, value: &str) -> bool {
        holds(&self.text, &core(value))
    }
}

/// Whether a text about the answer repeats the one that was given.
pub(super) fn repeats(text: &str, answer: &str) -> bool {
    Known::new(answer).repeats(text)
}
