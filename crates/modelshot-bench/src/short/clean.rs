//! One form for the signs that people and models write in several ways.

/// Where a box begins and ends. No keyboard types these characters, and none
/// of them stays in a reply.
pub(super) const BOX: [char; 2] = ['\u{e000}', '\u{e001}'];

/// How far a closing brace is looked for. A reply can come from a stranger,
/// and braces without an end would make it slow to read.
const NEAR: usize = 1024;

const RAISED: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];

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

/// The text between the brace that `text` starts with and the one that closes
/// it, and what follows.
fn braced(text: &str) -> Option<(&str, &str)> {
    let mut open = 0_u32;
    for (at, c) in text.char_indices().take_while(|(at, _)| *at < NEAR) {
        match c {
            '{' => open += 1,
            '}' => open = open.checked_sub(1)?,
            _ => {}
        }
        if open == 0 {
            return (at > 0).then(|| (&text[1..at], &text[at + 1..]));
        }
    }
    None
}

fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let next = &rest[c.len_utf8()..];
        rest = match c {
            '\\' => command(next, &mut out),
            '{' if next.starts_with(",}") => {
                out.push(',');
                &next[2..]
            }
            // 30^\circ is 30°.
            '^' if next.starts_with("\\circ") => next,
            '^' | '_' if let Some((raised, after)) = braced(next) => {
                if raised != "\\circ" {
                    out.push(c);
                }
                out.push_str(&plain(raised));
                after
            }
            c => {
                out.push(c);
                next
            }
        };
    }
    out
}

/// Write what follows a backslash as a plain sign, and return the text after
/// it. A command that is not known stays as it is.
fn command<'a>(text: &'a str, out: &mut String) -> &'a str {
    let name = text.trim_start_matches(|c: char| c.is_ascii_alphabetic());
    let (name, after) = text.split_at(text.len() - name.len());
    if let Some((_, sign)) = SIGNS.iter().find(|(known, _)| *known == name) {
        out.push_str(sign);
        return after;
    }
    match name {
        "" => match after.chars().next() {
            Some(',' | ';' | ':' | ' ') => {
                out.push(' ');
                return &after[1..];
            }
            Some('(' | ')' | '[' | ']' | '!') => return &after[1..],
            Some(c) if c.is_ascii_punctuation() => {
                out.push(c);
                return &after[1..];
            }
            _ => {}
        },
        "boxed" | "fbox" if let Some((inside, after)) = braced(after) => {
            out.push(BOX[0]);
            out.push_str(&plain(inside));
            out.push(BOX[1]);
            return after;
        }
        "frac" | "dfrac" | "tfrac"
            if let Some((top, after)) = braced(after)
                && let Some((bottom, after)) = braced(after) =>
        {
            out.push_str(&plain(top));
            out.push('/');
            out.push_str(&plain(bottom));
            return after;
        }
        "text" | "textbf" | "textit" | "textrm" | "textsf" | "texttt" | "emph" | "mbox"
        | "mathrm" | "mathbf" | "mathit" | "mathsf" | "mathtt" | "operatorname"
            if let Some((inside, after)) = braced(after) =>
        {
            out.push_str(&plain(inside));
            return after;
        }
        _ => {}
    }
    out.push('\\');
    out.push_str(name);
    after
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
    fn braces_without_an_end_take_no_time() {
        let open = r"\text{".repeat(100_000);
        assert_eq!(clean(&open), open);
        let nested = open + &"}".repeat(100_000);
        assert!(clean(&nested).len() <= nested.len());
    }
}
