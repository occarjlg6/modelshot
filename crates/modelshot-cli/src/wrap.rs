//! Text as wide as a page, for a person who reads it in a terminal.

/// Text broken at spaces, so that a terminal does not cut words. A list goes
/// on below its first word, and code stays as it is typed.
pub fn wrapped(text: &str, width: usize) -> String {
    let mut lines = Vec::new();
    for line in text.lines() {
        if line.starts_with("    ") {
            lines.push(line.to_owned());
            continue;
        }
        let words = line.trim_start();
        let mark = match words.split_once(' ') {
            Some(("-", _)) => 2,
            Some((first, _)) if first.strip_suffix('.').is_some_and(numbers) => first.len() + 1,
            _ => 0,
        };
        let start = " ".repeat(line.len() - words.len());
        let next = format!("{start}{}", " ".repeat(mark));
        let mut row = start;
        let mut empty = true;
        for word in words.split(' ') {
            if !empty && row.chars().count() + 1 + word.chars().count() > width {
                lines.push(std::mem::replace(&mut row, next.clone()));
                empty = true;
            }
            if !empty {
                row.push(' ');
            }
            row.push_str(word);
            empty = false;
        }
        lines.push(row);
    }
    lines.join("\n")
}

fn numbers(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::wrapped;

    #[test]
    fn a_terminal_gets_whole_words_and_lists_that_line_up() {
        let text = "Seed\n\nThe same number gives the same questions again.\n\n- Empty: the date and the time decide.\n12. Then choose Review snapshot.\n    modelshot capture --seed 7 --provider ollama --model llama";
        assert_eq!(
            wrapped(text, 24),
            "Seed\n\nThe same number gives\nthe same questions\nagain.\n\n- Empty: the date and\n  the time decide.\n12. Then choose Review\n    snapshot.\n    modelshot capture --seed 7 --provider ollama --model llama"
        );
        assert_eq!(wrapped(text, 500), text);
    }
}
