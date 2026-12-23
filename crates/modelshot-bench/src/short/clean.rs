//! One form for the signs that people and models write in several ways.
use std::collections::BTreeMap;

/// Where a box begins and ends. No keyboard types these characters, and none
/// of them stays in a reply.
pub(super) const BOX: [char; 2] = ['\u{e000}', '\u{e001}'];
const END: &str = "\u{e001}";

const RAISED: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];

/// Commands of LaTeX that only change how the text in braces looks.
const STYLES: [&str; 14] = [
    "text",
    "textbf",
    "textit",
    "textrm",
    "textsf",
    "texttt",
    "emph",
    "mbox",
    "mathrm",
    "mathbf",
    "mathit",
    "mathsf",
    "mathtt",
    "operatorname",
];

/// Commands of LaTeX and what they stand for.
const SIGNS: [(&str, &str); 25] = [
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
    ("pi", "π"),
    ("infty", "∞"),
    ("le", "≤"),
    ("leq", "≤"),
    ("ge", "≥"),
    ("geq", "≥"),
    ("ne", "≠"),
    ("neq", "≠"),
    ("approx", "≈"),
    ("to", "→"),
    ("rightarrow", "→"),
    ("dots", "..."),
    ("ldots", "..."),
    ("cdots", "..."),
];

/// Text with plain signs instead of LaTeX, typographic characters and the
/// escapes of Markdown. A box stays marked, because it holds an answer.
pub(super) fn clean(text: &str) -> String {
    plain(&tidy(text))
}

/// One form for each space, quotation mark, dash and line break.
fn tidy(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    let mut raised = false;
    while let Some(c) = chars.next() {
        let power = RAISED.iter().zip('0'..='9').find(|(sign, _)| **sign == c);
        if let Some((_, digit)) = power {
            if !raised {
                out.push('^');
            }
            out.push(digit);
            raised = true;
            continue;
        }
        // The minus of 10⁻³ stands before the digits.
        raised = c == '⁻';
        match c {
            '⁻' => out.push_str("^-"),
            '\r' if chars.peek() == Some(&'\n') => {}
            '\r' | '\u{b}' | '\u{c}' | '\u{85}' | '\u{2028}' | '\u{2029}' => out.push('\n'),
            '\t' | '\u{a0}' | '\u{2000}'..='\u{200a}' | '\u{202f}' | '\u{205f}' | '\u{3000}' => {
                out.push(' ');
            }
            // Characters that nobody sees, the two that mark a box, and the
            // ticks that some models put beside an answer.
            '✅'
            | '✔'
            | '✓'
            | '☑'
            | '\u{ad}'
            | '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2060}'..='\u{2069}'
            | '\u{fe00}'..='\u{fe0f}'
            | '\u{feff}'
            | '\u{e000}'
            | '\u{e001}' => {}
            '\u{2010}'..='\u{2013}' | '\u{2212}' => out.push('-'),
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
            c => out.push(c),
        }
    }
    out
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

fn plain(text: &str) -> String {
    let pairs = pairs(text);
    let mut out = String::with_capacity(text.len());
    // What takes the place of each brace that closes a command, the next one
    // last.
    let mut closing: Vec<(usize, &str)> = Vec::new();
    let mut at = 0;
    while let Some(c) = text[at..].chars().next() {
        let next = at + c.len_utf8();
        if let Some((_, sign)) = closing.pop_if(|(end, _)| *end == at) {
            out.push_str(sign);
            // The second part of a fraction has braces, too.
            at = next + usize::from(sign == "/");
            continue;
        }
        at = next;
        match c {
            '{' if text[next..].starts_with(",}") => {
                out.push(',');
                at += 2;
            }
            // 30^\circ is 30°.
            '^' if text[next..].starts_with("\\circ") => {}
            '^' | '_' if let Some(end) = pairs.get(&next) => {
                if &text[next + 1..*end] != "\\circ" {
                    out.push(c);
                }
                closing.push((*end, ""));
                at += 1;
            }
            '\\' => {
                let after = text[next..].trim_start_matches(|c: char| c.is_ascii_alphabetic());
                let end = text.len() - after.len();
                let name = &text[next..end];
                at = end;
                if let Some((_, sign)) = SIGNS.iter().find(|(known, _)| *known == name) {
                    out.push_str(sign);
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
                } else if let Some(close) = pairs.get(&end) {
                    let second = pairs.get(&(close + 1));
                    match name {
                        "boxed" | "fbox" => {
                            out.push(BOX[0]);
                            closing.push((*close, END));
                            at += 1;
                        }
                        "frac" | "dfrac" | "tfrac" if let Some(second) = second => {
                            closing.extend([(*second, ""), (*close, "/")]);
                            at += 1;
                        }
                        _ if STYLES.contains(&name) => {
                            closing.push((*close, ""));
                            at += 1;
                        }
                        _ => out.push_str(&text[next - 1..end]),
                    }
                } else {
                    out.push_str(&text[next - 1..end]);
                }
            }
            c => out.push(c),
        }
    }
    out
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
        ] {
            assert_eq!(clean(text), expected);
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
            (r"\frac{a}b", r"\frac{a}b"),
            (r"\frac{\text{a}}{x^{2}}", "a/x^2"),
            (r"x^{a^{b}}", "x^a^b"),
            ("\\", "\\"),
        ] {
            assert_eq!(clean(text), expected);
        }
    }

    #[test]
    fn a_box_stays_marked() {
        assert_eq!(clean(r"$\boxed{\text{B}}$"), "$\u{e000}B\u{e001}$");
        assert_eq!(clean("\u{e000}B\u{e001}"), "B");
    }

    #[test]
    fn many_braces_take_no_time() {
        let open = r"\text{".repeat(100_000);
        assert_eq!(clean(&open), open);
        assert_eq!(clean(&(open + "42" + &"}".repeat(100_000))), "42");
    }
}
