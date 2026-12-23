//! One form for the signs that people and models write in several ways.
use std::{collections::BTreeMap, ops::Range};

/// Where a box begins and ends. No keyboard types these characters, and none
/// of them stays in a reply.
pub(super) const BOX: [char; 2] = ['\u{e000}', '\u{e001}'];
const END: &str = "\u{e001}";

/// What stands for each $ around a formula. Any other $ is a currency.
pub(super) const MATH: char = '\u{e002}';
/// Stands behind a point that belongs to a name, as in "John F. Kennedy".
pub(super) const JOINT: char = '\u{e003}';

/// Raised signs, and what each one means after a ^.
const RAISED: (&str, &str) = ("⁰¹²³⁴⁵⁶⁷⁸⁹⁺⁻ⁿⁱ", "0123456789+-ni");
const LOWERED: (&str, &str) = ("₀₁₂₃₄₅₆₇₈₉", "0123456789");

const FRACTIONS: [(char, &str); 18] = [
    ('½', "1/2"),
    ('⅓', "1/3"),
    ('⅔', "2/3"),
    ('¼', "1/4"),
    ('¾', "3/4"),
    ('⅕', "1/5"),
    ('⅖', "2/5"),
    ('⅗', "3/5"),
    ('⅘', "4/5"),
    ('⅙', "1/6"),
    ('⅚', "5/6"),
    ('⅐', "1/7"),
    ('⅛', "1/8"),
    ('⅜', "3/8"),
    ('⅝', "5/8"),
    ('⅞', "7/8"),
    ('⅑', "1/9"),
    ('⅒', "1/10"),
];

/// Accents that a text can have as characters of their own, as the names of
/// files on a Mac do. After each one the letters without it and with it.
const ACCENTS: [(char, &str, &str); 12] = [
    ('\u{300}', "aeiou", "àèìòù"),
    ('\u{301}', "aeiouycnsz", "áéíóúýćńśź"),
    ('\u{302}', "aeiou", "âêîôû"),
    ('\u{303}', "aon", "ãõñ"),
    ('\u{304}', "aeiou", "āēīōū"),
    ('\u{306}', "ag", "ăğ"),
    ('\u{307}', "ezc", "ėżċ"),
    ('\u{308}', "aeiouy", "äëïöüÿ"),
    ('\u{30a}', "au", "åů"),
    ('\u{30b}', "ou", "őű"),
    ('\u{30c}', "cdenrstz", "čďěňřšťž"),
    ('\u{327}', "cst", "çşţ"),
];

/// Commands of LaTeX that only change how the text in braces looks.
const STYLES: [&str; 20] = [
    "text",
    "textbf",
    "textit",
    "textrm",
    "textsf",
    "texttt",
    "textnormal",
    "emph",
    "mbox",
    "mathrm",
    "mathbf",
    "mathit",
    "mathsf",
    "mathtt",
    "mathbb",
    "mathcal",
    "boldsymbol",
    "operatorname",
    "underline",
    // A chemical formula, as in \ce{H2O}.
    "ce",
];

/// Commands of LaTeX and what they stand for.
const SIGNS: [(&str, &str); 38] = [
    ("left", ""),
    ("right", ""),
    ("displaystyle", ""),
    ("quad", " "),
    ("qquad", " "),
    ("times", "×"),
    ("cdot", "·"),
    ("div", "÷"),
    ("pm", "±"),
    ("circ", "°"),
    ("degree", "°"),
    ("infty", "∞"),
    ("le", "≤"),
    ("leq", "≤"),
    ("ge", "≥"),
    ("geq", "≥"),
    ("lt", "<"),
    ("gt", ">"),
    ("ne", "≠"),
    ("neq", "≠"),
    ("approx", "≈"),
    ("to", "→"),
    ("rightarrow", "→"),
    ("Rightarrow", "⇒"),
    ("implies", "⇒"),
    ("in", "∈"),
    ("cup", "∪"),
    ("cap", "∩"),
    ("emptyset", "∅"),
    ("varnothing", "∅"),
    ("land", "∧"),
    ("lor", "∨"),
    ("neg", "¬"),
    ("lnot", "¬"),
    ("dots", "..."),
    ("ldots", "..."),
    ("cdots", "..."),
    ("bmod", "mod"),
];

/// Letters with a name in LaTeX, which leaves out the space after it.
const LETTERS: [(&str, &str); 20] = [
    ("alpha", "α"),
    ("beta", "β"),
    ("gamma", "γ"),
    ("delta", "δ"),
    ("epsilon", "ε"),
    ("varepsilon", "ε"),
    ("theta", "θ"),
    ("lambda", "λ"),
    ("mu", "μ"),
    ("pi", "π"),
    ("rho", "ρ"),
    ("sigma", "σ"),
    ("tau", "τ"),
    ("phi", "φ"),
    ("varphi", "φ"),
    ("omega", "ω"),
    ("Delta", "Δ"),
    ("Sigma", "Σ"),
    ("Phi", "Φ"),
    ("Omega", "Ω"),
];

/// Commands of LaTeX that stand for their own name.
const NAMES: [&str; 14] = [
    "log", "ln", "exp", "sin", "cos", "tan", "arcsin", "arccos", "arctan", "min", "max", "gcd",
    "lim", "det",
];

/// Text with plain signs instead of LaTeX, typographic characters, links and
/// the escapes of Markdown. A box stays marked, because it holds an answer.
pub(super) fn clean(text: &str) -> String {
    plain(&unstruck(&unlinked(tidy(text))))
}

/// Text without the words that a reply crosses out, as in "~~41~~ 42". An
/// answer that is crossed out as a whole stays.
fn unstruck(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once("~~") {
        let line = after.split('\n').next().unwrap_or_default();
        let Some((struck, next)) = line.split_once("~~") else {
            out.push_str(before);
            out.push_str("~~");
            rest = after;
            continue;
        };
        let alone = |text: &str| !text.contains(char::is_alphanumeric);
        out.push_str(before);
        if alone(before.rsplit('\n').next().unwrap_or_default()) && alone(next) {
            out.push_str(struck);
        }
        rest = &after[struck.len() + 2..];
    }
    out + rest
}

/// The same place of another row of signs.
fn mapped((signs, plain): (&str, &str), sign: char) -> Option<char> {
    let at = signs.chars().position(|c| c == sign)?;
    plain.chars().nth(at)
}

/// A letter with the accent that stands after it.
fn accented(letter: char, accent: char) -> Option<char> {
    let (_, without, with) = ACCENTS.iter().find(|(known, ..)| *known == accent)?;
    let small = letter.to_lowercase().next()?;
    let found = mapped((without, with), small)?;
    match letter == small {
        true => Some(found),
        false => found.to_uppercase().next(),
    }
}

/// Whether a text ends as a part of a chemical formula does, such as H, Na and
/// (OH). The number after it has no other sign.
fn element(text: &str) -> bool {
    let mut letters = text.chars().rev();
    let (last, before) = (letters.next(), letters.next());
    let capital = |c: Option<char>| c.is_some_and(|c| c.is_ascii_uppercase());
    let small = last.is_some_and(|c| c.is_ascii_lowercase()) && capital(before);
    capital(last) || small || last == Some(')')
}

/// One form for each space, quotation mark, dash and line break.
fn tidy(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_ascii() && !"\r\t\u{b}\u{c}".contains(c) {
            out.push(c);
            continue;
        }
        let digit = out.ends_with(|c: char| c.is_ascii_digit());
        // 10⁻³ is 10^-3, and 2ⁿ⁺¹ is 2^(n+1).
        if let Some(first) = mapped(RAISED, c) {
            let mut power = String::from(first);
            while let Some(next) = chars.peek().and_then(|c| mapped(RAISED, *c)) {
                power.push(next);
                chars.next();
            }
            out.push('^');
            grouped(&mut out, &power, Place::Raised);
            continue;
        }
        // H₂O is H2O, x₁ is x_1, and 10₂ is not 102.
        if let Some(sign) = mapped(LOWERED, c) {
            if !element(&out) {
                out.push('_');
            }
            out.push(sign);
            while let Some(next) = chars.peek().and_then(|c| mapped(LOWERED, *c)) {
                out.push(next);
                chars.next();
            }
            continue;
        }
        match c {
            '\r' if chars.peek() == Some(&'\n') => {}
            '\r' | '\u{b}' | '\u{c}' | '\u{85}' | '\u{2028}' | '\u{2029}' => out.push('\n'),
            '\t'
            | '\u{a0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200a}'
            | '\u{202f}'
            | '\u{205f}'
            | '\u{3000}' => out.push(' '),
            // Characters that nobody sees, the four with a meaning of their own
            // here, and the ticks that some models put beside an answer.
            '✅'
            | '✔'
            | '✓'
            | '☑'
            | '❌'
            | '❎'
            | '✗'
            | '✘'
            | '\u{ad}'
            | '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2060}'..='\u{2069}'
            | '\u{20e3}'
            | '\u{fe00}'..='\u{fe0f}'
            | '\u{feff}'
            | '\u{e000}'..='\u{e003}' => {}
            // Only a dash can begin the line of a list, and "− 5" is a number.
            '\u{2212}' => {
                let before = out.trim_end_matches([' ', '*', '$', '`']);
                let begins = before.is_empty() || before.ends_with('\n');
                out.push('-');
                if begins {
                    let after = chars.clone().find(|c| *c != ' ');
                    while after.is_some_and(|c| c.is_ascii_digit()) && chars.peek() == Some(&' ') {
                        chars.next();
                    }
                }
            }
            '\u{2010}'..='\u{2013}' => out.push('-'),
            '\u{2018}'..='\u{201b}' => out.push('\''),
            '\u{201c}'..='\u{201f}' => out.push('"'),
            // In Spanish the sign for degrees is often typed as an ordinal.
            '\u{ba}' | '\u{2da}' => out.push('°'),
            '\u{2026}' => out.push_str("..."),
            '\u{2044}' => out.push('/'),
            '\u{3002}' => out.push('.'),
            // ASCII as wide as a Chinese character.
            '\u{ff01}'..='\u{ff5e}' => {
                out.push(char::from_u32(c as u32 - 0xfee0).unwrap_or(c));
            }
            '\u{300}'..='\u{36f}' => {
                let letter = out.chars().next_back();
                match letter.and_then(|letter| Some((letter, accented(letter, c)?))) {
                    Some((letter, whole)) => {
                        out.truncate(out.len() - letter.len_utf8());
                        out.push(whole);
                    }
                    None => out.push(c),
                }
            }
            c => match FRACTIONS.iter().find(|(sign, _)| *sign == c) {
                // 2½ is not 21/2.
                Some((_, parts)) => {
                    out.push_str(if digit { " " } else { "" });
                    out.push_str(parts);
                }
                None => out.push(c),
            },
        }
    }
    out
}

/// The words of each link instead of all of it, as Paris for
/// [Paris](https://example.com).
fn unlinked(text: String) -> String {
    const LINK: &str = "](http";
    if !text.contains(LINK) {
        return text;
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = &*text;
    while let Some(at) = rest.find(LINK) {
        let (before, after) = rest.split_at(at);
        let open = before
            .rfind(['[', '\n'])
            .filter(|open| before[*open..].starts_with('['));
        // An address can have brackets, too. No browser opens a longer one.
        let mut depth = 0;
        let end = after.char_indices().skip(1).take(1000).find(|(_, c)| {
            depth += i32::from(*c == '(') - i32::from(*c == ')');
            depth == 0 || c.is_whitespace()
        });
        let end = end.filter(|(_, c)| *c == ')').map(|(end, _)| end + 1);
        match open.zip(end) {
            Some((open, end)) => {
                out.push_str(&before[..open]);
                out.push_str(&before[open + 1..]);
                rest = &after[end..];
            }
            None => {
                out.push_str(before);
                out.push_str(LINK);
                rest = &after[LINK.len()..];
            }
        }
    }
    out + rest
}

/// For each opening brace of a text, the place of the one that closes it. A
/// reply can come from a stranger, so this and `plain` read it only once.
fn pairs(text: &str) -> BTreeMap<usize, usize> {
    let mut open = Vec::new();
    let mut found = BTreeMap::new();
    let mut escaped = false;
    for (at, c) in text.char_indices() {
        match c {
            '{' if !escaped => open.push(at),
            '}' if !escaped => {
                if let Some(start) = open.pop() {
                    found.insert(start, at);
                }
            }
            _ => {}
        }
        escaped = c == '\\' && !escaped;
    }
    found
}

/// The places and lengths of the signs around formulas, as in $42$ and
/// $$42$$. In "$42 and $43" and in \$42 they are prices.
fn formulas(text: &str) -> BTreeMap<usize, usize> {
    let mut found = BTreeMap::new();
    let mut open: Option<Range<usize>> = None;
    let (mut at, mut escaped) = (0, false);
    while let Some(c) = text.as_bytes().get(at) {
        if *c != b'$' || escaped {
            escaped = *c == b'\\' && !escaped;
            // Only $$ goes on in the next line.
            open = open.filter(|open| *c != b'\n' || open.len() == 2);
            at += 1;
            continue;
        }
        let sign = at..at + 1 + usize::from(text[at + 1..].starts_with('$'));
        at = sign.end;
        let Some(start) = open.take() else {
            open = Some(sign);
            continue;
        };
        let inside = &text[start.end..sign.start];
        let closes = match sign.len() {
            2 => !inside.trim().is_empty(),
            _ => {
                let spaces = inside.starts_with(' ') == inside.ends_with(' ');
                let price = text[sign.end..].starts_with(|c: char| c.is_ascii_digit());
                !inside.trim().is_empty() && spaces && !price
            }
        };
        if start.len() == sign.len() && closes {
            found.extend([start, sign].map(|sign| (sign.start, sign.len())));
        } else {
            open = Some(if start.len() > sign.len() {
                start
            } else {
                sign
            });
        }
    }
    found
}

/// Where a part of a formula stands.
#[derive(Clone, Copy, PartialEq)]
enum Place {
    /// Over the line of a fraction.
    Above,
    Below,
    Raised,
    Lowered,
    Root,
}

/// Whether a part of a formula needs brackets in a line of text, as x + 1 in
/// \frac{x + 1}{2} and in x^{2y} do. A word such as km needs none.
fn compound(part: &str, place: Place) -> bool {
    // Nobody compares longer ones.
    if part.len() > 200 {
        return true;
    }
    let part = part.trim();
    let part = match place {
        Place::Above | Place::Raised => part.strip_prefix(['-', '+']).unwrap_or(part),
        _ => part,
    };
    let (mut factors, mut depth, mut joined) = (0, 0, false);
    let mut at = 0;
    while let Some(c) = part[at..].chars().next() {
        let run = |known: fn(char) -> bool| {
            let rest = &part[at + c.len_utf8()..];
            rest.len() - rest.trim_start_matches(known).len()
        };
        let mut size = c.len_utf8();
        let mut factor = false;
        let mut sign = c;
        match c {
            '\\' => {
                let name = &part[at + 1..at + 1 + run(|c| c.is_ascii_alphabetic())];
                size += name.len().max(1);
                let known = SIGNS.iter().find(|(known, _)| *known == name);
                sign = known.map_or(' ', |(_, sign)| sign.chars().next().unwrap_or(' '));
                factor = known.is_none() && !name.is_empty();
                if name.ends_with("frac") {
                    sign = '/';
                }
            }
            c if c.is_ascii_digit() => {
                size += run(|c| c.is_ascii_digit() || ".,".contains(c));
                factor = true;
            }
            c if c.is_alphabetic() => {
                size += run(char::is_alphabetic);
                factor = true;
            }
            '(' | '[' => factor = true,
            _ => {}
        }
        at = (at + size).min(part.len());
        if depth == 0 {
            // The minus of Na^{2-} is no sign between two parts.
            let ends = part[at..].is_empty() && place == Place::Raised;
            match sign {
                '+' | '-' if ends => {}
                '+' | '-' | '=' | '<' | '>' | ',' | ';' | '±' | '≤' | '≥' | '≠' | '≈' | '→' =>
                {
                    return true;
                }
                '*' | '/' | '×' | '·' | '÷' if place != Place::Above => return true,
                '^' if place == Place::Root => return true,
                '^' | '_' => joined = true,
                _ if factor => {
                    factors += usize::from(!joined);
                    joined = false;
                }
                _ => {}
            }
        }
        depth += i32::from("{([".contains(c)) - i32::from("})]".contains(c));
    }
    factors > 1 && place != Place::Above
}

/// Write a part of a formula, in brackets if it needs them.
fn grouped(out: &mut String, part: &str, place: Place) {
    let [open, close] = brackets(part, place);
    out.push_str(open);
    out.push_str(part);
    out.push_str(close);
}

fn brackets(part: &str, place: Place) -> [&'static str; 2] {
    match compound(part, place) {
        true => ["(", ")"],
        false => ["", ""],
    }
}

/// The same for a part in braces. \sqrt{2}5 is √(2)5, because √25 is another
/// number.
fn enclosed(text: &str, part: &Range<usize>, place: Place) -> [&'static str; 2] {
    let digit = |c: char| c.is_ascii_digit();
    let inside = &text[part.clone()];
    let after = text[part.end..].strip_prefix('}');
    let joined = inside.ends_with(digit) && after.is_some_and(|after| after.starts_with(digit));
    match joined {
        true => ["(", ")"],
        false => brackets(inside, place),
    }
}

fn digits(text: &str) -> bool {
    text.bytes().all(|b| b.is_ascii_digit())
}

/// A part of a command, such as the {12}, the 1 or the \pi after \frac.
struct Part {
    inside: Range<usize>,
    /// Where the text goes on.
    next: usize,
}

impl Part {
    fn new(text: &str, at: usize, pairs: &BTreeMap<usize, usize>) -> Option<Self> {
        let rest = text[at..].trim_start_matches(' ');
        let start = text.len() - rest.len();
        if let Some(end) = pairs.get(&start) {
            return Some(Self {
                inside: start + 1..*end,
                next: end + 1,
            });
        }
        let next = match rest.strip_prefix('\\') {
            Some(name) => {
                let after = name.trim_start_matches(|c: char| c.is_ascii_alphabetic());
                (after.len() < name.len()).then(|| text.len() - after.len())?
            }
            None => {
                start
                    + rest
                        .chars()
                        .next()
                        .filter(|c| c.is_alphanumeric())?
                        .len_utf8()
            }
        };
        Some(Self {
            inside: start..next,
            next,
        })
    }
}

/// What to write at the end of a part, and where the text goes on.
struct Close {
    end: usize,
    signs: [&'static str; 3],
    next: usize,
}

fn plain(text: &str) -> String {
    let pairs = pairs(text);
    let formulas = formulas(text);
    let mut out = String::with_capacity(text.len());
    // The next one is the last.
    let mut closing: Vec<Close> = Vec::new();
    let mut at = 0;
    loop {
        if let Some(close) = closing.pop_if(|close| close.end == at) {
            out.extend(close.signs);
            at = close.next;
            continue;
        }
        let Some(c) = text[at..].chars().next() else {
            break out;
        };
        let (start, next) = (at, at + c.len_utf8());
        at = next;
        match c {
            '$' if let Some(size) = formulas.get(&start) => {
                out.push(MATH);
                at = start + size;
            }
            // The space of LaTeX, as in 5~\text{km}.
            '~' if text[..start].ends_with(|c: char| c.is_alphanumeric() || "{}".contains(c))
                && text[next..].starts_with(|c: char| c.is_alphanumeric() || c == '\\') =>
            {
                out.push(' ');
            }
            '{' if text[next..].starts_with(",}") => {
                out.push(',');
                at += 2;
            }
            // 30^\circ is 30°.
            '^' if text[next..].starts_with("\\circ") => {}
            // H_2O is H2O.
            '_' if element(&out) && text[next..].starts_with(|c: char| c.is_ascii_digit()) => {}
            '^' | '_' if let Some(end) = pairs.get(&next) => {
                let inside = &text[next + 1..*end];
                let place = if c == '^' {
                    Place::Raised
                } else {
                    Place::Lowered
                };
                let [open, close] = enclosed(text, &(next + 1..*end), place);
                // 5^{\text{th}} is 5th.
                let word = inside.strip_prefix("\\text{").unwrap_or(inside);
                let ordinal = ["st", "nd", "rd", "th"].contains(&word.trim_end_matches('}'));
                let atoms = c == '_' && element(&out) && digits(inside);
                if inside != "\\circ" && !ordinal && !atoms {
                    out.push(c);
                }
                out.push_str(open);
                closing.push(Close {
                    end: *end,
                    signs: [close, "", ""],
                    next: end + 1,
                });
                at += 1;
            }
            '\\' => {
                let after = text[next..].trim_start_matches(|c: char| c.is_ascii_alphabetic());
                let end = text.len() - after.len();
                let name = &text[next..end];
                at = end;
                let known = |list: &[(&str, &'static str)]| {
                    let found = list.iter().find(|(known, _)| *known == name);
                    found.map(|(_, sign)| *sign)
                };
                if let Some(sign) = known(&SIGNS) {
                    out.push_str(sign);
                } else if let Some(letter) = known(&LETTERS) {
                    out.push_str(letter);
                    at = text.len() - after.trim_start_matches(' ').len();
                } else if NAMES.contains(&name) {
                    out.push_str(name);
                } else if name.is_empty() {
                    let sign = after.chars().next().filter(char::is_ascii_punctuation);
                    match sign {
                        Some(',' | ';' | ':') => out.push(' '),
                        Some('(' | ')' | '[' | ']' | '!') => {}
                        Some(c) => out.push(c),
                        // An escaped space is a space.
                        None if after.starts_with(' ') => {}
                        None => out.push(c),
                    }
                    at += usize::from(sign.is_some());
                } else if name == "sqrt" {
                    let index = after
                        .strip_prefix('[')
                        .and_then(|index| index.split_once(']'));
                    let from = index.map_or(end, |(index, _)| end + index.len() + 2);
                    let Some(part) = Part::new(text, from, &pairs) else {
                        out.push_str(&text[start..end]);
                        continue;
                    };
                    match index.map(|(index, _)| index.trim()) {
                        None | Some("2") => out.push('√'),
                        Some("3") => out.push('∛'),
                        Some(index) => out.extend([index, "√"]),
                    }
                    let [open, close] = enclosed(text, &part.inside, Place::Root);
                    out.push_str(open);
                    at = part.inside.start;
                    closing.push(Close {
                        end: part.inside.end,
                        signs: [close, "", ""],
                        next: part.next,
                    });
                } else if ["frac", "dfrac", "tfrac", "cfrac"].contains(&name) {
                    let above = Part::new(text, end, &pairs);
                    let below = above.as_ref().and_then(|p| Part::new(text, p.next, &pairs));
                    let Some((above, below)) = above.zip(below) else {
                        out.push_str(&text[start..end]);
                        continue;
                    };
                    let [top, bottom] = [&above, &below].map(|part| &text[part.inside.clone()]);
                    // 2\frac{3}{4} is 2 3/4 and not 23/4.
                    let whole = out.trim_end_matches(' ');
                    if digits(top)
                        && digits(bottom)
                        && whole.ends_with(|c: char| c.is_ascii_digit())
                    {
                        out.truncate(whole.len());
                        out.push(' ');
                    }
                    let [first, second] = brackets(top, Place::Above);
                    let [third, fourth] = enclosed(text, &below.inside, Place::Below);
                    out.push_str(first);
                    at = above.inside.start;
                    closing.push(Close {
                        end: below.inside.end,
                        signs: [fourth, "", ""],
                        next: below.next,
                    });
                    closing.push(Close {
                        end: above.inside.end,
                        signs: [second, "/", third],
                        next: below.inside.start,
                    });
                } else if let Some(close) = pairs.get(&end) {
                    let sign = match name {
                        "boxed" | "fbox" => {
                            out.push(BOX[0]);
                            END
                        }
                        _ if STYLES.contains(&name) => "",
                        _ => {
                            out.push_str(&text[start..end]);
                            continue;
                        }
                    };
                    closing.push(Close {
                        end: *close,
                        signs: [sign, "", ""],
                        next: close + 1,
                    });
                    at += 1;
                } else {
                    out.push_str(&text[start..end]);
                }
            }
            c => out.push(c),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::clean;

    #[test]
    fn signs_have_one_form() {
        for (text, expected) in [
            ("a\r\nb\rc\u{2028}d", "a\nb\nc\nd"),
            ("4\u{a0}200\u{202f}000", "4 200 000"),
            ("“a” ‘b’ «c»", "\"a\" 'b' «c»"),
            ("−7 – 8", "-7 - 8"),
            ("4\u{200b}2\u{feff}", "42"),
            ("Ａ：４２。", "A:42."),
            ("10²³ m² 10⁻³", "10^23 m^2 10^-3"),
            ("1…", "1..."),
            ("30º", "30°"),
            ("✔\u{fe0f} 42", " 42"),
            ("2ⁿ⁺¹ Na⁺ SO₄²⁻", "2^(n+1) Na^+ SO4^2-"),
            ("H₂O, (OH)₂, x₁₂, 1010₂", "H2O, (OH)2, x_12, 1010_2"),
            ("½ 2½ 1⅓", "1/2 2 1/2 1 1/3"),
            ("10 − 5\n− 5\n**− 5**", "10 - 5\n-5\n**-5**"),
            (
                "Peru\u{301} E\u{301} n\u{303} x\u{301}",
                "Perú É ñ x\u{301}",
            ),
            (
                "[Paris](https://a.org/x_(y)) ([B](http://b.org))",
                "Paris (B)",
            ),
            ("x[1](2) [a](http b", "x[1](2) [a](http b"),
        ] {
            assert_eq!(clean(text), expected);
        }
    }

    /// The places of words are counted with one byte for each space.
    #[test]
    fn every_space_takes_one_byte() {
        for space in ('\0'..=char::MAX).filter(|c| c.is_whitespace()) {
            let text = clean(&format!("a{space}b"));
            assert!(["a b", "a\nb"].contains(&text.as_str()), "{space:?}");
        }
    }

    #[test]
    fn latex_and_escapes_become_plain_signs() {
        for (text, expected) in [
            (r"\(42\)", "42"),
            (r"\[42\]", "42"),
            (r"\text{42 \textbf{minutes}}", "42 minutes"),
            (r"42\,000", "42 000"),
            (r"1{,}234", "1,234"),
            (r"42\%", "42%"),
            (r"\$42", "$42"),
            (r"snake\_case", "snake_case"),
            (r"\frac{1}{2}", "1/2"),
            (r"1.2 \times 10^{-3}", "1.2 × 10^-3"),
            (r"30^\circ and 30^{\circ}", "30° and 30°"),
            (r"\left(1, 2\right)", "(1, 2)"),
            (r"\{1, 2\}", "{1, 2}"),
            (r"C:\new\file", r"C:\new\file"),
            (r"\d+\.\d", r"\d+.\d"),
            (r"\text{42", r"\text{42"),
            (r"\frac{a", r"\frac{a"),
            (r"\frac{x + 1}{2}", "(x + 1)/2"),
            (r"\frac{1}{x + 1}", "1/(x + 1)"),
            (r"\frac{1}{(x + 1)}", "1/(x + 1)"),
            (r"\frac{1}{2x} \frac{2x}{3}", "1/(2x) 2x/3"),
            (r"\frac{1}{x^2} \frac{1}{\sqrt{2}}", "1/x^2 1/√2"),
            (r"\frac{a}{\frac{b}{c}}", "a/(b/c)"),
            (r"\frac{\frac{a}{b}}{c}", "a/b/c"),
            (r"\frac{\text{km}}{\text{h}}", "km/h"),
            (r"\frac{-1}{2} \frac{1,5}{2}", "-1/2 1,5/2"),
            (
                r"\frac12 \frac1{23} \frac{1}2 \frac\pi2",
                "1/2 1/23 1/2 π/2",
            ),
            (r"2\frac{3}{4} 2 \frac{x}{4}", "2 3/4 2 x/4"),
            (r"\sqrt{2} \sqrt2 \sqrt[3]{8}", "√2 √2 ∛8"),
            (r"\sqrt{2}5 2^{3}4 \frac{1}{2}3", "√(2)5 2^(3)4 1/(2)3"),
            (r"\sqrt{x+1} \sqrt{2x} \sqrt{x^2}", "√(x+1) √(2x) √(x^2)"),
            (
                r"2^{n+1} x^{2y} e^{-x} 10^{12}",
                "2^(n+1) x^(2y) e^-x 10^12",
            ),
            (r"x_{12} x_{n+1} \log_2 8", "x_12 x_(n+1) log_2 8"),
            (r"5^{\text{th}} \text{SO}_4^{2-}", "5th SO4^2-"),
            (r"C_6H_{12}O_6 NaCl_2 item_1", "C6H12O6 NaCl2 item_1"),
            (r"\pi r^2, \sin x, \alpha", "πr^2, sin x, α"),
            (r"5~\text{km} \mathrm{~km} ~42 a ~ b", "5 km  km ~42 a ~ b"),
            (r"\frac{\text{a}}{x^{2}}", "a/x^2"),
            (r"x^{a^{b}}", "x^a^b"),
            ("\\", "\\"),
        ] {
            assert_eq!(clean(text), expected);
        }
    }

    #[test]
    fn a_box_stays_marked() {
        assert_eq!(clean(r"\boxed{\text{B}}"), "\u{e000}B\u{e001}");
        assert_eq!(clean("\u{e000}B\u{e001}\u{e002}\u{e003}"), "B");
    }

    #[test]
    fn a_dollar_is_a_price_or_stands_around_a_formula() {
        for (text, expected) in [
            ("$42$ km", "|42| km"),
            ("$2$, $3$", "|2|, |3|"),
            ("$$\n42\n$$", "|\n42\n|"),
            ("$ 42 $", "| 42 |"),
            (r"$\$42$", "|$42|"),
            ("$42 and $43", "$42 and $43"),
            ("$5-$10", "$5-$10"),
            (r"\$42 or \$43", "$42 or $43"),
            ("$42\n$43", "$42\n$43"),
            ("$42", "$42"),
            ("$$", "$$"),
        ] {
            assert_eq!(clean(text), expected.replace('|', "\u{e002}"), "{text}");
        }
    }

    #[test]
    fn many_braces_take_no_time() {
        let open = r"\text{".repeat(100_000);
        assert_eq!(clean(&open), open);
        assert_eq!(clean(&(open + "42" + &"}".repeat(100_000))), "42");
        for part in [
            r"\frac{", r"\sqrt{", "^{", "$", "− ", "[a](http", "a\u{301}",
        ] {
            clean(&part.repeat(100_000));
        }
    }
}
