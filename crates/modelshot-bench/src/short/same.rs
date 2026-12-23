//! Whether two short answers are the same.
use super::clean::BOX;
use crate::number::Number;
use std::collections::BTreeSet;

/// What can stand before the letter of an option, as in "option B" and
/// "la respuesta es la B".
const OPTION: [&str; 14] = [
    "option",
    "choice",
    "letter",
    "opción",
    "opção",
    "opzione",
    "letra",
    "lettre",
    "lettera",
    "buchstabe",
    "the",
    "la",
    "a",
    "die",
];

/// What joins one answer to the next, as in "(A) and (C)".
const JOINS: [&str; 17] = [
    "and", "or", "also", "y", "o", "e", "también", "et", "ou", "aussi", "und", "oder", "auch",
    "também", "anche", "&", "+",
];

/// What begins the reason for an answer, or a remark about it as in "42, not
/// 43".
const REASONS: [&str; 26] = [
    " because ",
    " since ",
    ", as it ",
    ", as the ",
    ", which ",
    ", not ",
    " porque ",
    " ya que ",
    " puesto que ",
    ", pues ",
    ", no ",
    " parce que ",
    " puisque ",
    ", car ",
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

/// Where a remark after a dash begins, as in "42 — six times seven". "London -
/// Paris" and "7 - 3" have none.
fn remark(text: &str) -> Option<usize> {
    let at = text.find('—').or_else(|| text.find(" - "))?;
    let after = text[at..].trim_start_matches([' ', '-', '—']);
    let first = after.split(' ').next()?;
    let words = first.starts_with(char::is_lowercase) && after.split(' ').count() > 2;
    let more = JOINS.contains(&first) || after.contains('—') || after.contains(" - ");
    (words && !more).then_some(at)
}

/// The first sentence of a text, without a remark after a dash. The point of
/// 3.5 ends nothing.
pub(super) fn sentence(text: &str) -> &str {
    let text = text.find(". ").map_or(text, |at| &text[..=at]);
    remark(text).map_or(text, |at| text[..at].trim_end())
}

/// An answer without the reason that follows it.
pub(super) fn reasoned(text: &str) -> &str {
    let ends = REASONS.iter().filter_map(|reason| text.find(reason));
    ends.min().map_or(text, |at| &text[..at])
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
    // In "A (B)" the first letter is an option, too.
    while let Some((word, after)) = rest.split_once(' ')
        && word != "A"
        && OPTION.contains(&&*word.to_lowercase())
    {
        rest = after.trim_start_matches([' ', '*']);
    }
    let letter = rest.trim_start_matches(['(', '[']);
    let mut signs = letter.chars();
    let one = signs.next().is_some_and(|c| c.is_ascii_alphabetic())
        && !signs.next().is_some_and(char::is_alphanumeric);
    if one { rest } else { text }
}

/// The value of an equation, as in x = 5 and 6 × 7 = 42. "x = 5 or x = 6" has
/// two.
fn value(text: &str) -> Option<&str> {
    let (left, right) = text.rsplit_once('=')?;
    let compares = left.ends_with(['=', '!', '<', '>', ':']) || right.starts_with(['=', '>']);
    let mut steps = left.split('=').skip(1);
    let several = left.contains([',', ';']) || steps.any(|s| s.contains(char::is_alphabetic));
    (!compares && !several).then(|| right.trim())
}

/// Text without marks for bold and code, which can stand around any part of
/// it. In 5**2 and 5 ** 2 they are no marks.
pub(super) fn unmarked(text: &str) -> String {
    let mut text = text.replace(BOX, "");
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
    matches!(c, '\u{1f1e6}'..='\u{1faff}' | '✨' | '⭐')
}

/// A line without the marks of a quotation and of a title, as in "> 42" and
/// "#### 42".
pub(super) fn raised(line: &str) -> &str {
    let mut rest = line;
    while let Some(quoted) = rest.strip_prefix("> ") {
        rest = quoted.trim_start();
    }
    let title = rest.trim_start_matches('#');
    if title.len() < rest.len() && title.starts_with(' ') {
        rest = title.trim_start();
    }
    rest
}

/// The text without its outermost mark or its last sign.
fn inner(text: &str, reply: bool) -> Option<&str> {
    let pairs = if reply { &PAIRS[..] } else { &PAIRS[..6] };
    let around = pairs.iter().find_map(|(open, close)| {
        let inside = text.strip_prefix(open)?.strip_suffix(close)?;
        (!inside.contains(open) && !inside.contains(close)).then_some(inside)
    });
    let sign = || {
        let (at, last) = text.char_indices().next_back()?;
        let rest = &text[..at];
        // 5! is a number and "Paris!" is not.
        let word = rest.chars().rev().take_while(|c| c.is_alphabetic()).count() > 1;
        let ends = ['.', ',', ';', ':', '?'].contains(&last) || last == '!' && word;
        ends.then_some(rest)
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
    let next = around
        .or_else(sign)
        .or_else(|| reply.then(|| open().or_else(bare)).flatten());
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

/// Text to compare, without what never makes an answer another one.
fn fold(text: &str) -> String {
    let words: Vec<_> = text.split_whitespace().collect();
    let text = words.join(" ").to_lowercase();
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
            ' ' => ",$€£".contains(before) || ",$€£%°".contains(after),
            _ => false,
        };
        if !spare {
            out.push(c);
        }
    }
    out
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
    let text = fold(text);
    let (minus, text) = text
        .strip_prefix('-')
        .map_or(("", &*text), |rest| ("-", rest));
    let currency = text.starts_with(['$', '€', '£']);
    let rest = text.trim_start_matches(['$', '€', '£']);
    let end = rest.char_indices().find(|&(at, c)| {
        let group = c == ' ' && rest[at + 1..].starts_with(digit);
        !digit(c) && !".,'".contains(c) && !group
    });
    let (number, unit) = rest.split_at(end.map_or(rest.len(), |(at, _)| at));
    let name = unit.trim_start();
    // "1.0-beta" is a version, and "5 km 300" has two numbers.
    let measures = name.starts_with(|c: char| c.is_alphabetic() || "$€£%°".contains(c))
        && name
            .char_indices()
            .all(|(at, c)| !digit(c) || name[..at].ends_with('^'));
    let unit = match currency {
        true if unit.is_empty() => &text[..text.len() - rest.len()],
        false if !measures => return None,
        // A program that prints "3 a" does not print "3a".
        false if name.len() == 1 => unit,
        false => name,
        true => return None,
    };
    Amount::new(&format!("{minus}{number}"), unit)
}

/// A list with a comma in place of the word before its last item, as in "Ana,
/// Berta and Carla".
fn listed(text: &str) -> Option<String> {
    let words = [" and ", " & ", " y ", " e ", " et ", " und "];
    let last = words
        .iter()
        .filter_map(|word| Some((text.rfind(word)?, word)));
    let (at, word) = last.max()?;
    let before = text[..at].trim_end_matches(',');
    Some(format!("{before}, {}", &text[at + word.len()..]))
}

/// A text ready to compare.
struct Form {
    text: String,
    number: Option<Amount>,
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
        (same || equal) && !(self.bare && reference.bare)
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
        let texts = forms(&unmarked(text), false);
        let core = texts.last().cloned().unwrap_or_default();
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
        let mut texts = forms(&unmarked(text), true);
        let core = texts.last().cloned().unwrap_or_default();
        let text = chosen(reasoned(&core));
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
            parts.extend(value(first));
            parts.extend(list.as_deref());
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

/// A text as it is compared, from its first letter, digit or minus on.
fn start(text: &str) -> String {
    let text = unmarked(text).replace('$', "");
    fold(text.trim_start_matches(|c: char| !c.is_alphanumeric() && c != '-'))
}

/// An answer without what surrounds it.
fn core(answer: &str) -> String {
    let core = forms(&unmarked(answer), true).pop();
    core.map(|core| start(&core)).unwrap_or_default()
}

/// Whether nothing of a word or of a number follows.
fn ends(rest: &str) -> bool {
    let mut rest = rest.chars();
    let next = rest.next().unwrap_or(' ');
    let decimals = [',', '.'].contains(&next) && rest.next().is_some_and(char::is_numeric);
    !next.is_alphanumeric() && !decimals
}

/// Whether a text about the answer repeats the one that was given, as "the
/// answer is B, which breathes air" does after "Answer: B".
pub(super) fn repeats(text: &str, answer: &str) -> bool {
    let core = core(answer);
    let same = |one: &str, other: &str| Forms::answer(one, true).is(&Forms::reference(other));
    !core.is_empty() && start(text).strip_prefix(&*core).is_some_and(ends)
        || same(text, answer)
        || same(answer, text)
}

/// Whether a text contains an answer and does not deny it, as "not 42" does.
pub(super) fn mentions(text: &str, answer: &str) -> bool {
    let (text, core) = (fold(&unmarked(text)), core(answer));
    let mut places = text.match_indices(&*core);
    !core.is_empty()
        && places.any(|(at, _)| {
            let before = text[..at].trim_end();
            let word = before.rsplit(' ').next().unwrap_or_default();
            let begins = !text[..at].ends_with(char::is_alphanumeric);
            begins && !DENY.contains(&word) && ends(&text[at + core.len()..])
        })
}
