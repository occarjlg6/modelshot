//! Whether two short answers are the same.
use super::{
    amount::{Amount, Shape, Span, amount, scale},
    asked::OF,
    clean::{BOX, JOINT, MATH},
    kind::{self, Kind, figure},
    measure::Measure,
    said::{opening, titled},
    tongue::Tongue,
    trim::Around,
    units::{alike, sign},
    value::{MINUS, digits, sides},
    when::{Moment, When, dated, named, when},
    words::HOLES,
};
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
pub(super) const JOINS: [&str; 17] = [
    "and", "or", "also", "y", "o", "e", "también", "et", "ou", "aussi", "und", "oder", "auch",
    "também", "anche", "&", "+",
];

/// What begins the reason for an answer, or a remark about it as in "42, not
/// 43".
const REASONS: [&str; 52] = [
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
    " dado que ",
    " debido a ",
    ", pues ",
    ", que ",
    ", quien ",
    ", no ",
    " parce que ",
    " puisque ",
    " étant donné que ",
    ", car ",
    ", qui ",
    ", pas ",
    " weil ",
    ", da ",
    ", denn ",
    ", nicht ",
    " já que ",
    " uma vez que ",
    " devido a ",
    ", pois ",
    ", não ",
    " perché ",
    " poiché ",
    " dato che ",
    " in quanto ",
    ", che ",
    ", non ",
    ", while ",
    ", whereas ",
    ", mientras ",
    ", tandis que ",
    ", alors que ",
    ", während ",
    ", wohingegen ",
    ", enquanto ",
    ", ao passo que ",
    ", mentre ",
    ", unlike ",
];

/// What begins a remark only behind an answer, as in "Canberra, located in the southeast"
/// and "1.10.2, released in July".
const REMARKS: [&str; 23] = [
    ", and not ",
    ", y no ",
    ", et non ",
    ", et pas ",
    ", und nicht ",
    ", e não ",
    ", e non ",
    ", located ",
    ", situated ",
    ", released ",
    ", published ",
    ", founded ",
    ", built ",
    ", born ",
    ", known ",
    ", situada ",
    ", situado ",
    ", ubicada ",
    ", située ",
    ", situé ",
    ", gelegen ",
    ", localizada ",
    ", situata ",
];

/// The words after the French "car", as in "B car les dauphins respirent". In
/// English a car is a thing.
const CAR: [&str; 30] = [
    "il", "ils", "elle", "elles", "je", "j", "nous", "le", "la", "les", "l", "un", "une", "c",
    "ce", "cet", "cette", "ces", "cela", "ça", "son", "sa", "ses", "leur", "leurs", "d", "des",
    "du", "aucun", "aucune",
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
pub(super) const CHANGES: [&str; 44] = [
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
const SHORTENED: [&str; 14] = [
    "no", "nr", "núm", "vol", "fig", "art", "p", "pp", "ch", "sec", "approx", "aprox", "ca", "env",
];

/// Whether a point ends no sentence, because the text before it is a word such
/// as "No" and a number follows, or because it belongs to a date.
fn shortened(before: &str, after: &str) -> bool {
    let word = before.rsplit(|c: char| !c.is_alphabetic()).next();
    let number = after.starts_with(|c: char| c.is_ascii_digit())
        && word.is_some_and(|word| SHORTENED.contains(&&*word.to_lowercase()));
    number || dated(before, after) || titled(before, after)
}

/// The first sentence of a text, without a remark after a dash. The point of
/// 3.5 ends nothing.
pub(super) fn sentence(text: &str) -> &str {
    let mut ends = text.match_indices(". ").map(|(at, _)| at);
    let end = ends.find(|&at| !shortened(&text[..at], &text[at + 2..]));
    let text = end.map_or(text, |at| &text[..=at]);
    remark(text).map_or(text, |at| text[..at].trim_end())
}

/// An answer without the reason that follows it.
pub(super) fn reasoned(text: &str) -> &str {
    let french = |&(at, car): &(usize, &str)| {
        let mut after = text[at + car.len()..].split(|c: char| !c.is_alphanumeric());
        after.next().is_some_and(|word| CAR.contains(&word))
    };
    let car = text.match_indices(" car ").find(french).map(|(at, _)| at);
    let remarks = REASONS.iter().chain(&REMARKS);
    let ends = remarks.filter_map(|remark| text.find(remark));
    ends.chain(car).min().map_or(text, |at| &text[..at])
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
    // "2: 3" is no option.
    if digits > 0 && text[digits..].starts_with(':') && figure(name).is_some() {
        return None;
    }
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

/// The letter of an option before its text, as in `B, "went", a past tense` and
/// "B, the dolphin". "B, D" has two.
fn glossed(text: &str) -> Option<&str> {
    let (label, rest) = text.split_at_checked(1)?;
    let after = rest.strip_prefix(", ")?;
    let first = after.split([' ', '\'']).next()?;
    let article = [
        "the", "an", "el", "la", "un", "una", "le", "une", "der", "die", "das", "ein", "eine",
        "um", "uma", "il", "lo",
    ];
    let named = after.starts_with(['"', '«', '\'']) || article.contains(&first);
    (label.starts_with(|c: char| c.is_ascii_uppercase()) && named).then_some(label)
}

/// The value of an equation, as in x = 5 and 6 × 7 = 42. "x = 5 or x = 6" has
/// two.
pub(super) fn value(text: &str) -> Option<&str> {
    let (left, right) = text.rsplit_once('=')?;
    let compares = left.ends_with(['=', '!', '<', '>', ':']) || right.starts_with(['=', '>']);
    let mut steps = left.split('=').skip(1);
    // The comma of 0,25 is none between two values.
    let digit = |c: char| c.is_ascii_digit();
    let mut signs = left.match_indices([',', ';']);
    let apart = signs.any(|(at, c)| c == ";" || !left[at + 1..].starts_with(digit));
    let several = apart || steps.any(|s| s.contains(char::is_alphabetic));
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
    let mut text = text.replace([BOX[0], BOX[1], MATH, JOINT], "");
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
    while let Some(quoted) = ["> ", ">>> "]
        .iter()
        .find_map(|sign| rest.strip_prefix(sign))
    {
        rest = quoted.trim_start();
    }
    let inside = marked(rest);
    if inside.len() < rest.len() && inside.starts_with("> ") {
        return raised(inside);
    }
    inside
}

/// The same for a text inside of a line, where "> 42" is a comparison.
fn marked(text: &str) -> &str {
    let mut rest = text;
    let signs = ["=> ", "-> ", "→ ", "⇒ ", "∴ "];
    while let Some(after) = signs.iter().find_map(|sign| rest.strip_prefix(sign)) {
        rest = after.trim_start();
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
        let bare = marked(text).trim_matches(|c| picture(c) || c == ' ');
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
pub(super) fn fold(text: &str) -> String {
    folded(&text.to_lowercase(), true, false)
}

/// The same with its capital letters. `short` tells whether the zeros that fill up a
/// date go, too, and `quotes` whether apostrophes and quotation marks stay.
fn folded(text: &str, short: bool, quotes: bool) -> String {
    let words: Vec<_> = text.split_whitespace().collect();
    let text = words.join(" ").replace("sqrt(", "√(");
    let within = |c: char| c.is_ascii_digit() || ":-/".contains(c);
    let mut signs: Vec<char> = Vec::with_capacity(text.len());
    for run in text.split_inclusive(|c| !within(c)) {
        let digits = run.trim_end_matches(|c| !within(c));
        match short && !digits.is_empty() {
            true => signs.extend(unpadded(digits).chars().chain(run[digits.len()..].chars())),
            false => signs.extend(run.chars()),
        }
    }
    let mut out = String::with_capacity(text.len());
    for (i, &c) in signs.iter().enumerate() {
        let before = i.checked_sub(1).map_or(' ', |at| signs[at]);
        let after = signs.get(i + 1).copied().unwrap_or(' ');
        let spare = match c {
            // 5'3 and 53 differ, and so do ['1'] and [1].
            '\'' | '"' => !quotes && !before.is_ascii_digit() && !after.is_ascii_digit(),
            ' ' => {
                let near = |at: Option<usize>| at.and_then(|at| signs.get(at)).copied();
                // "J. K. Rowling" is J.K. Rowling.
                let letter = |at| near(at).is_some_and(char::is_alphabetic);
                let first = letter(i.checked_sub(2)) && !letter(i.checked_sub(3));
                let next = letter(Some(i + 1)) && near(Some(i + 2)) == Some('.');
                let tight = TIGHT.contains(before) || TIGHT.contains(after);
                let initials = before == '.' && first && next;
                tight || initials || ",$€£¥₹°".contains(before) || ",$€£¥₹%°".contains(after)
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

/// The items of a list such as "Ana, Berta and Carla".
pub(super) fn items(text: &str) -> Vec<String> {
    let text = unmarked(text);
    let text = text.trim_matches(|c| " .[](){}".contains(c));
    let list = listed(text);
    let items = list.as_deref().unwrap_or(text).split(", ");
    items.map(str::to_owned).collect()
}

/// The items of a list with only spaces between them, as in "e n o s t" for "e,
/// n, o, s, t". "1 234" is a number.
fn spaced(text: &str) -> Option<String> {
    let items: Vec<&str> = text.split(", ").collect();
    let whole = |item: &&str| {
        let digits = item.chars().all(|c| c.is_ascii_digit());
        !item.is_empty() && !item.contains([' ', ',']) && !(digits && item.len() == 3)
    };
    let bracket = text.contains(['(', ')', '[', ']', '{', '}']);
    (items.len() > 1 && !bracket && items.iter().all(whole)).then(|| items.join(" "))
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

/// The no before a sentence that begins with a number, as in "No. 91 = 7 × 13".
/// "No. 5" is a number.
fn denied(text: &str) -> Option<&str> {
    let (word, rest) = text.split_once(". ")?;
    let number = rest.starts_with(|c: char| c.is_ascii_digit());
    let goes_on = rest.trim_end_matches('.').contains(' ');
    (number && goes_on && word.eq_ignore_ascii_case("no")).then_some(word)
}

/// What stands before a remark in brackets, as in "Paris (France)", "42 (6 ×
/// 7)" and "85 (1 hour 25 minutes)". "42 (or 43)" has none.
fn noted<'a>(text: &'a str, question: &Measure) -> Option<&'a str> {
    let (before, note) = text.strip_suffix(')')?.rsplit_once(" (")?;
    if verdict(text).is_some() {
        return Some(before);
    }
    let small = note.to_lowercase();
    let words = || {
        let words = small.split(|c: char| !c.is_alphanumeric());
        words.filter(|word| !word.is_empty())
    };
    let first = words().next().unwrap_or_default();
    // "Friday (actually Saturday)"
    if TURNS.iter().any(|turn| small.starts_with(turn)) || JOINS.contains(&first) {
        return None;
    }
    // "accommodate (not accomodate or acommodate)"
    let denies = small
        .split_once(' ')
        .is_some_and(|(word, _)| DENY.contains(&word));
    if denies && figure(before).is_none() && !small.contains(" but ") {
        return Some(before);
    }
    // "3 (three)"
    let moment = &question.moment;
    let told =
        |one: &str, other: &str| digits(one, moment.tongue()).is_some_and(|one| one == other);
    if told(before, note) || told(&small, before) {
        return Some(before);
    }
    // "9 h 40 min (580 minutes)"
    let spans = Span::new(before).zip(Span::new(note));
    let rounded = note.contains(['.', ',']);
    if let Some(same) = spans.and_then(|(one, other)| one.near(&other, rounded)) {
        return same.then_some(before);
    }
    if let Some(given) = when(before) {
        return moment.notes(&given, before, &small).then_some(before);
    }
    // "Friday (Saturday)" and "8 hours (8 AM)"
    if let Some((one, other)) = named(before).zip(named(note)) {
        return (one == other).then_some(before);
    }
    // "42 (without the last day)" can be another number, and "Carla (the only
    // one without an alibi)" is Carla. "$60 (per year)" can repeat the question.
    let number = figure(before).is_some();
    let repeats = words().all(|word| question.tells(word));
    let digits = note.contains(|c: char| c.is_ascii_digit());
    let open = words().any(|word| {
        let lists = [&DENY[..], &CHANGES, &BOUNDS];
        let changes = lists.iter().any(|list| list.contains(&word));
        // "60 € (5 € par mois)" says it of another number.
        let part = !digits && PARTLY.contains(&word);
        number && (changes || part) && !repeats || IFS.contains(&word) || word == "or"
    }) || matches!(when(note), Some(When::Time(_)));
    // "$60 (a month)"
    let rate = small
        .strip_prefix("a ")
        .or_else(|| small.strip_prefix("an "));
    let open = open || number && rate.is_some_and(|unit| sign(unit).is_some());
    // "A (B and C)" has several options.
    let letters = [before, note]
        .iter()
        .all(|text| kind::kind(text) == Kind::Letter);
    // "Sunday (4)" is the fourth item of a list.
    let item =
        note.chars().count() < 2 && (number || !note.starts_with(|c: char| c.is_ascii_digit()));
    if open || letters || item {
        return None;
    }
    if number {
        // "42 (minutes)" has a unit, and "42 (forty-two)" has none.
        let word = ROUGH.contains(&&*format!("{note} ")) || note.contains([' ', '-']);
        // "42 (43)" has two answers.
        let unit = |text: &str| kind::words(text).into_iter().next().map(|(_, word)| word);
        let rival = figure(note).is_some_and(|other| Some(other) != figure(before));
        let same = !note.contains('%') && (unit(note).is_none() || unit(note) == unit(before));
        return (if digits { !(rival && same) } else { word }).then_some(before);
    }
    Some(before)
}

/// What takes back the value before it, as in "Canberra (actually Sydney)".
const TURNS: [&str; 22] = [
    "actually",
    "no, ",
    "wrong",
    "incorrect",
    "not correct",
    "false",
    "eigentlich",
    "tatsächlich",
    "falsch",
    "nein, ",
    "en realidad",
    "incorrecto",
    "en fait",
    "faux",
    "non, ",
    "na verdade",
    "errado",
    "não, ",
    "in realtà",
    "anzi",
    "sbagliato",
    "correction",
];

/// Words that make a limit of a number, as in "1492 (at the earliest)".
const BOUNDS: [&str; 22] = [
    "least",
    "most",
    "earliest",
    "latest",
    "minimum",
    "maximum",
    "mínimo",
    "máximo",
    "pronto",
    "tardar",
    "tôt",
    "tard",
    "mindestens",
    "höchstens",
    "frühestens",
    "spätestens",
    "almeno",
    "massimo",
    "presto",
    "tardi",
    "cedo",
    "tarde",
];

/// Words that make a number one of a part or before a change, as in "60 € (par mois)" and
/// "$12.50 (before tax)".
const PARTLY: [&str; 28] = [
    "only",
    "each",
    "par",
    "pro",
    "before",
    "excluding",
    "way",
    "outbound",
    "nur",
    "jeweils",
    "vor",
    "solo",
    "sólo",
    "solamente",
    "cada",
    "antes",
    "ida",
    "seulement",
    "chacun",
    "chacune",
    "avant",
    "hors",
    "aller",
    "apenas",
    "somente",
    "soltanto",
    "ciascuno",
    "prima",
];

/// What begins a condition.
const IFS: [&str; 9] = [
    "if", "unless", "si", "wenn", "falls", "se", "maybe", "perhaps", "possibly",
];

/// What makes a number no exact one. The number counts all the same.
pub(super) const ROUGH: [&str; 34] = [
    "approximately ",
    "approx. ",
    "approx ",
    "about ",
    "around ",
    "roughly ",
    "aproximadamente ",
    "aprox. ",
    "unos ",
    "unas ",
    "cerca de ",
    "alrededor de ",
    "en torno a ",
    "environ ",
    "env. ",
    "autour de ",
    "à peu près ",
    "approximativement ",
    "etwa ",
    "ungefähr ",
    "rund ",
    "ca. ",
    "ca ",
    "zirka ",
    "circa ",
    "intorno a ",
    "approssimativamente ",
    "por volta de ",
    "uns ",
    "umas ",
    "≈",
    "≃",
    "~",
    "∼",
];

/// What says that a number is all of it, as in "exactly 5".
const EXACTLY: [&str; 24] = [
    "exactly ",
    "precisely ",
    "only ",
    "just ",
    "exactamente ",
    "justo ",
    "solo ",
    "sólo ",
    "solamente ",
    "exactement ",
    "seulement ",
    "genau ",
    "nur ",
    "exatamente ",
    "apenas ",
    "só ",
    "esattamente ",
    "soltanto ",
    "a total of ",
    "un total de ",
    "insgesamt ",
    "um total de ",
    "un totale di ",
    "+",
];

/// What stands before the answer of a question for a command, as in "Use `ls -a`".
const USES: [&str; 12] = [
    "use ",
    "you can use ",
    "usa ",
    "utiliza ",
    "puedes usar ",
    "utilise ",
    "utilisez ",
    "verwende ",
    "nutze ",
    "benutze ",
    "puoi usare ",
    "usare ",
];

/// Signs that make another value of the one after them, also with a space, as in
/// "< 10 hours" and "- 5".
const SIGNS: [&str; 19] = [
    "<=", ">=", "!=", "=/=", "<>", "<", ">", "≤", "≥", "⩽", "⩾", "≲", "≳", "≠", "±", "√", "-", "—",
    "¬",
];

/// What stands before a value without such signs.
pub(super) fn unsigned(before: &str) -> &str {
    let mut rest = before.trim_end();
    while let Some(less) = SIGNS.iter().find_map(|sign| rest.strip_suffix(sign)) {
        // "-> 42" points to it.
        if before.contains("->") || before.contains("=>") {
            return before;
        }
        rest = less.trim_end();
    }
    match rest.len() < before.trim_end().len() {
        true => rest,
        false => before,
    }
}

/// The number in "about 42", "≈ 42" and "exactly 42".
fn rough(text: &str) -> Option<&str> {
    let small = text.to_lowercase();
    let mut words = ROUGH.iter().chain(&EXACTLY);
    let word = words.find(|word| small.starts_with(**word))?;
    let rest = text.get(word.len()..)?.trim_start();
    rest.starts_with(|c: char| c.is_ascii_digit() || "-$€£¥₹".contains(c))
        .then_some(rest)
}

/// The command in "Use `ls -a`".
fn used(text: &str) -> Option<&str> {
    let small = text.to_lowercase();
    let word = USES.iter().find(|word| small.starts_with(**word))?;
    text.get(word.len()..).map(str::trim_start)
}

/// What counts beside the value of a reference.
#[derive(Clone, Copy, Default)]
struct Rules {
    /// Whether only its form counts, as in "Write it as DD/MM/YYYY".
    formal: bool,
    /// Whether its first zeros count, as those of 007.
    zeros: bool,
    /// Whether its capital letters and its apostrophes count, and if they do, whether its
    /// first letter does, too.
    spelling: Option<bool>,
    /// Whether it is the output of a program.
    output: bool,
    /// Whether the form of its number counts, and if it does, whether that of its decimals
    /// does, too.
    shape: Option<bool>,
    /// Whether 25% is 0.25.
    shares: bool,
}

/// Whether capital letters count in a text by itself, as in -v, \d, the address of a page
/// and kR7tQ2.
fn coded(text: &str) -> bool {
    let has = |fits: fn(&char) -> bool| text.chars().filter(fits).count();
    let option = text.starts_with('-') && {
        let name = text.trim_start_matches('-');
        name.starts_with(char::is_alphabetic) && !name.contains(' ')
    };
    let mixed = !text.contains(' ')
        && has(char::is_ascii_digit) > 0
        && has(|c| c.is_lowercase()) > 0
        && has(|c| c.is_uppercase()) > 1;
    option || mixed || text.contains('\\') || text.contains("://")
}

/// The digits behind the point of a number.
fn decimals(text: &str) -> usize {
    let after = text.rsplit_once('.').map_or("", |(_, after)| after);
    after.len() - after.trim_start_matches(|c: char| c.is_ascii_digit()).len()
}

/// A text to compare with one form for each product and power, as 5√2 for "5·√2" and
/// "5 √2", 2π for 2*pi, πr^2 for "π × r^2", x^2 for x**2 and 2p2 for 2p^2, the electrons of
/// an atom.
fn joined(text: &str) -> String {
    let text = text.replace("**", "^");
    let signs: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    while let Some(&c) = signs.get(at) {
        let near = |at: usize| signs.get(at).copied().unwrap_or(' ');
        let mut back = out.chars().rev();
        let mut last = || back.next().unwrap_or(' ');
        let (last, second, next) = (last(), last(), near(at + 1));
        let word = c == 'p' && next == 'i' && !last.is_alphabetic();
        if word && !near(at + 2).is_alphabetic() {
            out.push('π');
            at += 2;
            continue;
        }
        let factor = |c: char| "√∛π(".contains(c) || c.is_alphabetic();
        let product = "*·×".contains(c) && factor(next) || c == ' ' && "√∛π".contains(next);
        let single = last.is_alphabetic() && !second.is_alphabetic();
        let begins = last.is_ascii_digit() || c != ' ' && single;
        let electrons = c == '^' && "spdf".contains(last) && next.is_ascii_digit();
        if !(product && begins || electrons && second.is_ascii_digit()) {
            out.push(c);
        }
        at += 1;
    }
    out
}

/// A text ready to compare.
struct Form {
    text: String,
    /// The same with the zeros that fill up a date.
    whole: String,
    /// The same with its capital letters and its quotation marks, too.
    raw: String,
    number: Option<Amount>,
    span: Option<Span>,
    when: Option<When>,
    /// The unit, if it is a known one.
    unit: Option<String>,
    scale: Option<char>,
    /// Whether the brackets around it were left out.
    bare: bool,
    /// Which word for a place was left out before it.
    place: Option<usize>,
    /// Whether its number has no unit, or one that the question lets it add.
    plain: bool,
    adds: bool,
}

impl Form {
    fn new(text: &str, bare: bool, place: Option<usize>) -> Self {
        let number = amount(text);
        let metres = number.as_ref().is_some_and(|amount| amount.unit == "m");
        // "$1.5M" and "$1.5m" are one price.
        let power = number.as_ref().is_some_and(Amount::multiplied);
        Self {
            text: joined(&fold(text)),
            whole: folded(&text.to_lowercase(), false, false),
            raw: folded(&text.replace('"', "'"), false, true),
            span: Span::new(text),
            when: when(text),
            unit: number.as_ref().and_then(|amount| sign(&amount.unit)),
            // "5 M" is not 5 metres.
            scale: scale(text).or(metres.then_some('m')).filter(|_| !power),
            plain: number.as_ref().is_some_and(|number| number.unit.is_empty()),
            adds: false,
            number,
            bare,
            place,
        }
    }

    /// A text and the one between its brackets, each also without the words that
    /// change nothing around it.
    fn all(text: &str, question: Option<&Measure>) -> Vec<Self> {
        let inside = BRACKETS.iter().find_map(|&(open, close)| {
            let inside = text.strip_prefix(open)?.strip_suffix(close)?;
            Some((inside.trim(), true))
        });
        let mut forms = Vec::new();
        for (text, bare) in [Some((text, false)), inside].into_iter().flatten() {
            forms.push(Self::new(text, bare, None));
            let cores = match question {
                Some(question) => question.cores(text),
                None => Around::default().cores(text),
            };
            let cores = cores.iter();
            forms.extend(cores.map(|core| {
                let form = Self::new(&core.text, bare, core.place);
                Self {
                    // "Chapter 6" has no number of chapters.
                    plain: form.plain && !core.named,
                    ..form
                }
            }));
        }
        if let Some(question) = question {
            forms.iter_mut().for_each(|form| form.measure(question));
        }
        forms
    }

    /// Read the point of its number as one between thousands.
    fn grouped(&mut self, sure: bool) {
        if let Some(number) = self.number.as_mut() {
            number.grouped(sure);
        }
        if let Some(span) = self.span.as_mut().filter(|_| sure) {
            span.grouped();
        }
    }

    /// Leave out what a question says already about the unit.
    fn measure(&mut self, question: &Measure) {
        if question.exact || question.label {
            self.span = None;
            self.when = None;
        }
        if question.exact {
            self.number.take_if(|number| !number.plain());
        }
        if question.label {
            self.number = None;
        }
        if question.moment.speaks(Tongue::French) {
            self.number = self.number.take().map(Amount::french);
        }
        // "20 h" is no amount of hours in "When does it end?".
        if question.moment.time && matches!(self.when, Some(When::Time(_))) {
            self.span = None;
            self.number = None;
        }
        if let Some(span) = self.span.as_mut() {
            span.strict = question.strict;
        }
        if let Some(number) = self.number.as_mut()
            && !(self.scale == Some('M') && number.unit == "m")
        {
            question.power.iter().for_each(|power| number.count(*power));
            number.unit = question.rest(number);
            self.adds = question.adds(&number.unit, lettered(&self.text));
        }
    }

    /// Whether the text of a reply is the one of the reference.
    fn spells(&self, reference: &Self, rules: Rules) -> bool {
        let first = |text: &str| {
            let mut letters = text.chars();
            letters
                .next()
                .map(|c| c.to_lowercase().collect::<String>() + letters.as_str())
        };
        match rules {
            Rules { output: true, .. } => self.raw == reference.raw,
            Rules {
                spelling: Some(whole),
                ..
            } => {
                let (one, other) = (joined(&self.raw), joined(&reference.raw));
                one == other || !whole && first(&one) == first(&other)
            }
            Rules { zeros: true, .. } => self.whole == reference.whole,
            _ => self.text == reference.text,
        }
    }

    /// Whether a reply is the same as the reference, letter by letter or by
    /// its value. Only one of them can have brackets that the other one has
    /// not.
    fn is(&self, reference: &Self, moment: &Moment, rules: Rules) -> bool {
        let formal = rules.formal;
        // Without capital letters 12 Mb looks like 12 MB.
        let units = self.unit.as_ref().zip(reference.unit.as_ref());
        let same = !self.text.is_empty()
            && self.spells(reference, rules)
            && units.is_none_or(|(one, other)| alike(one, other));
        // A program that prints 5.0 does not print 5.
        let minus = |form: &Self| form.raw.starts_with('-');
        let written = |_: &(&Amount, &Amount)| {
            let same = || decimals(&self.raw) == decimals(&reference.raw);
            !rules.output || same() && minus(self) == minus(reference)
        };
        // "Write 7 with two decimals" and "Give a fraction"
        let ten = |form: &Self| form.text.contains("10^");
        let shaped = |(one, other): &(&Amount, &Amount)| {
            let shape = one.shape == other.shape && ten(self) == ten(reference);
            let same = || decimals(&self.raw) == decimals(&reference.raw);
            rules.shape.is_none_or(|all| shape && (!all || same()))
        };
        let numbers = self.number.as_ref().zip(reference.number.as_ref());
        let numbers = numbers.filter(written).filter(shaped);
        // "20" is "20 h" in "At what time does it end?"
        let sharp = |number: &Option<Amount>, when: &Option<When>| match (number, when) {
            (Some(number), Some(When::Time(time))) if moment.time && !formal => {
                number.plain() && number.whole().is_some_and(|hour| time.sharp(hour))
            }
            _ => false,
        };
        let hour = || sharp(&self.number, &reference.when) || sharp(&reference.number, &self.when);
        let spans = self.span.as_ref().zip(reference.span.as_ref());
        let whens = self.when.as_ref().zip(reference.when.as_ref());
        let added = self.adds && reference.plain;
        let shares = |one: &Amount, other: &Amount| rules.shares && one.shares(other);
        let equal = numbers.is_some_and(|(one, other)| {
            one.is(other) || added && one.counts(other) || shares(one, other)
        }) || spans.is_some_and(|(one, other)| one.is(other))
            || whens.is_some_and(|(one, other)| one.is(other, moment, formal))
            || self
                .when
                .as_ref()
                .is_some_and(|when| when.falls(&reference.text, moment))
            || hour();
        let scales = self.scale.zip(reference.scale);
        let scaled = scales.is_none_or(|(one, other)| one == other);
        // "in the box" is not "on the box".
        let places = self.place.zip(reference.place);
        let placed = places.is_none_or(|(one, other)| one == other);
        let bare = match rules.output {
            true => self.bare || reference.bare,
            false => self.bare && reference.bare,
        };
        !bare && placed && (same || equal) && scaled
    }
}

/// Whether a text to compare is a number with one letter, as in 4a and "4 a".
fn lettered(text: &str) -> bool {
    let rest = text.strip_suffix(char::is_alphabetic).map(str::trim_end);
    rest.is_some_and(|rest| rest.ends_with(|c: char| c.is_ascii_digit()))
}

/// An answer or a reference in every form that counts, from the whole text to
/// its core.
pub(super) struct Texts {
    pub(super) all: Vec<String>,
    /// The label and the text of an option, as in "B) Dolphin".
    pub(super) option: Option<(String, String)>,
}

impl Texts {
    fn new(mut all: Vec<String>, option: Option<(&str, &str)>) -> Self {
        let mut seen = BTreeSet::new();
        all.retain(|text| seen.insert(text.clone()));
        Self {
            all,
            option: option.map(|(label, name)| (label.to_owned(), name.to_owned())),
        }
    }

    pub(super) fn reference(text: &str) -> Self {
        let mut texts = forms(&unmarked(text), false);
        let core = texts.last().cloned().unwrap_or_default();
        texts.extend(listed(&core));
        texts.extend(spaced(&core));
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
        Self::new(texts, option)
    }

    /// The whole answer, the answer without the reason or the sentences that
    /// follow it, the label and the text of an option, and the value of an
    /// equation.
    pub(super) fn answer(text: &str, announced: bool, question: &Measure) -> Self {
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
            parts.extend(used(first));
            parts.extend(glossed(first));
            parts.extend(verdict(text).or_else(|| denied(text)));
            parts.extend(noted(first, question));
            parts.extend(sides(sentence(&core)));
            // "To the right of Ana" is not right.
            let of = |text: &&str| {
                kind::words(text)
                    .first()
                    .is_some_and(|(_, w)| OF.contains(&&**w))
            };
            parts.extend(opening(text, true).filter(|text| !asks && !of(text)));
        }
        texts.extend(parts.into_iter().flat_map(|part| forms(part, true)));
        Self::new(texts, option)
    }
}

/// The same, ready to compare.
pub(super) struct Forms {
    all: Vec<Form>,
    option: Option<[Vec<Form>; 2]>,
    rules: Rules,
}

impl Forms {
    /// For somebody who knows the question, or for a comparison inside a reply.
    pub(super) fn new(texts: &Texts, question: Option<&Measure>) -> Self {
        let forms = |text: &String| Form::all(text, question);
        let option = texts.option.as_ref();
        Self {
            all: texts.all.iter().flat_map(forms).collect(),
            option: option.map(|(label, name)| [label, name].map(forms)),
            rules: Rules::default(),
        }
    }

    /// The answer of a reply, also with a number in words, as in "seven continents".
    pub(super) fn reply(texts: &Texts, question: &Measure) -> Self {
        let mut forms = Self::new(texts, Some(question));
        let per = texts.all.iter().filter_map(|text| question.per(text));
        let per = per.flat_map(|text| Form::all(text, Some(question)));
        forms.all.extend(per.collect::<Vec<_>>());
        let tongue = question.moment.tongue();
        // "minus five"
        let word = |text: &str| {
            let mut words = text.split(' ').skip_while(|word| MINUS.contains(word));
            words.next().map(str::to_lowercase).unwrap_or_default()
        };
        let own = |text: &&String| !question.has(&word(text));
        let texts = texts.all.iter().filter(own);
        let written = texts.filter_map(|text| digits(text, tongue));
        let written = written.filter(|_| !question.exact && !question.moment.form());
        let written = written.flat_map(|text| Form::all(&text, Some(question)));
        forms.all.extend(written.collect::<Vec<_>>());
        forms
    }

    pub(super) fn reference(text: &str, question: Option<&Measure>) -> Self {
        let output = question.is_some_and(|question| question.exact);
        let mut texts = Texts::reference(text);
        // The quotation marks of 'a' belong to it.
        if output && text.contains(['"', '\'']) {
            texts.all.truncate(1);
        }
        let core = texts.all.last().cloned().unwrap_or_default();
        // "How many continents are there?" can have a number in words as its answer.
        let counting = question.filter(|q| q.counting() && !q.moment.form());
        let written = counting.and_then(|question| {
            let written = digits(&core, question.moment.tongue())?;
            let number = written.split(' ').next().unwrap_or_default();
            (!question.has(number)).then_some(written)
        });
        texts.all.extend(written);
        texts.all.extend(rough(&core).map(str::to_owned));
        // "20:30 (8:30 PM)" has one time twice.
        let twice = core
            .strip_suffix(')')
            .and_then(|core| core.rsplit_once(" ("));
        let twice = twice.filter(|(one, other)| {
            let one = Self::new(&Texts::reference(one), question);
            one.valued()
                && one.is(
                    &Self::new(&Texts::reference(other), question),
                    &Moment::default(),
                )
        });
        texts.all.extend(
            twice
                .into_iter()
                .flat_map(|(one, other)| [one, other])
                .map(str::to_owned),
        );
        let mut forms = Self::new(&texts, question);
        let digit = |b: u8| b.is_ascii_digit();
        // The output "13 900" of a program is no number, and neither is 007.
        let apart = |w: &[u8]| w[1] == b' ' && digit(w[0]) && digit(w[2]);
        // "18 500 €" is one.
        let thousand = || {
            let mut runs = core.split(|c: char| c != ' ' && !c.is_ascii_digit());
            let run = runs
                .find(|run| run.trim().contains(' '))
                .unwrap_or_default();
            let mut groups = run.split_whitespace();
            groups
                .next()
                .is_some_and(|first| first.len() < 4 && !first.starts_with('0'))
                && groups.all(|group| group.len() == 3)
        };
        let label = question.is_some_and(|question| question.label);
        let zeros = core.len() > 1 && core.starts_with('0') && core.bytes().all(digit);
        let grouped = output && core.contains(',');
        let mixed = amount(&core).is_some_and(|amount| amount.shape == Shape::Mixed);
        let whole = mixed || !output && !label && thousand();
        if text.as_bytes().windows(3).any(apart) && !whole || zeros || grouped {
            forms.all.iter_mut().for_each(|form| form.number = None);
        }
        // In Spanish nobody writes 12.5 as 12.500.
        if question.is_some_and(|question| question.moment.points()) {
            let mut runs = core.split(|c: char| !c.is_ascii_digit() && c != '.');
            let sure = runs.any(|run| run.contains('.') && run.ends_with('0'));
            forms.all.iter_mut().for_each(|form| form.grouped(sure));
        }
        // A symbol such as Au, and not the first word of a sentence.
        let symbol = || {
            let letters: Vec<char> = core.chars().skip(1).collect();
            letters.len() < 3 || letters.iter().any(|c| c.is_uppercase())
        };
        let cased = question.filter(|question| question.cased).map(|_| symbol());
        let told = question.and_then(|question| question.spells(&core));
        forms.rules = Rules {
            formal: question.is_some_and(|question| question.moment.formal(text)),
            zeros: zeros || question.is_some_and(|q| q.label || q.moment.long),
            spelling: if coded(&core) {
                Some(true)
            } else {
                told.max(cased)
            },
            output,
            shape: question.and_then(|question| question.shapes(&core)),
            shares: question.is_none_or(|question| !question.percent),
        };
        forms
    }

    pub(super) fn answer(text: &str, announced: bool) -> Self {
        Self::new(&Texts::answer(text, announced, &Measure::default()), None)
    }

    /// Whether it is a number, a time or a date.
    fn valued(&self) -> bool {
        let valued =
            |form: &Form| form.number.is_some() || form.span.is_some() || form.when.is_some();
        self.all.iter().any(valued)
    }

    /// The units of its numbers.
    pub(super) fn units(&self) -> impl Iterator<Item = &str> {
        let numbers = self.all.iter().filter_map(|form| form.number.as_ref());
        let units = numbers.map(|number| &*number.unit);
        units.filter(|unit| !unit.is_empty())
    }

    /// Whether this answer is the one of the reference.
    pub(super) fn is(&self, reference: &Self, moment: &Moment) -> bool {
        let rules = reference.rules;
        let same = |one: &Form, others: &[Form]| others.iter().any(|o| one.is(o, moment, rules));
        let any = |others: &[Form]| self.all.iter().any(|one| same(one, others));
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

/// The places of a word or a number in a text to compare where no other word
/// denies it, as "not 42" does.
fn places<'a>(text: &'a str, core: &'a str) -> impl Iterator<Item = Range<usize>> {
    // To prepare the search for a long core takes time, also in a short text.
    let fits = (1..=text.len()).contains(&core.len());
    let found = fits.then(|| text.match_indices(core)).into_iter().flatten();
    found.map(|(at, _)| at..at + core.len()).filter(|part| {
        let word = || text[..part.start].trim_end().rsplit(' ').next();
        whole(text, part.clone()) && word().is_none_or(|word| !DENY.contains(&word))
    })
}

/// Whether a text to compare has one.
fn holds(text: &str, core: &str) -> bool {
    places(text, core).next().is_some()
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
            reference: Forms::reference(answer, None),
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
        let any = Moment::default();
        Forms::answer(text, true).is(&self.reference, &any)
            || self.answer.is(&Forms::reference(text, None), &any)
    }

    /// Whether the answer stands in a text.
    pub(super) fn stands_in(&self, text: &str) -> bool {
        holds(&apart(&unmarked(text)), &self.core)
    }

    /// The same without another answer beside it, as in "Ana came second", but
    /// not in "Ana and Ben came second".
    pub(super) fn alone_in(&self, text: &str) -> bool {
        let text = apart(&unmarked(text));
        places(&text, &self.core).any(|part| {
            let (before, after) = (text[..part.start].trim_end(), text[part.end..].trim_start());
            let word = |word: Option<&str>| word.is_some_and(|word| JOINS.contains(&word));
            let joined = word(before.rsplit(' ').next()) || word(after.split(' ').next());
            !joined && !before.ends_with(';') && !after.starts_with(';')
        })
    }

    /// Whether a text has this list and no other item beside it, as "Ana, Berta
    /// and Carla are there" has "Ana, Berta, Carla".
    pub(super) fn listed_in(&self, text: &str) -> bool {
        self.alone_in(text) || listed(text).is_some_and(|text| self.alone_in(&text))
    }

    /// Whether a text has one of these items, as "Ana first" has Ana.
    pub(super) fn holds_any(text: &str, items: &[String]) -> bool {
        let text = apart(&unmarked(text));
        items.iter().any(|item| holds(&text, item))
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
