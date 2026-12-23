//! Numbers as people type them. The fields of the window and the options of the
//! terminal take the same ones.

use std::borrow::Cow;

/// The digits of a whole number that was typed in groups of three, such as
/// 4,096. Modelshot writes them that way, and so does the manual. Anything
/// else stays as it is, and is refused where it is no whole number.
pub fn ungrouped(text: &str) -> Cow<'_, str> {
    let text = text.trim();
    let digits = |part: &str| part.bytes().all(|b| b.is_ascii_digit());
    let grouped = |mark: char| {
        let mut parts = text.split(mark);
        let first = parts.next().unwrap_or_default();
        let mut rest = parts.peekable();
        (1..=3).contains(&first.len())
            && digits(first)
            // 0,200 is a part of one, and not two hundred.
            && !first.starts_with('0')
            && rest.peek().is_some()
            && rest.all(|part| part.len() == 3 && digits(part))
    };
    // A narrow space, a wide one and the marks of other languages.
    match [',', '.', ' ', '\'', '\u{a0}', '\u{202f}']
        .into_iter()
        .find(|mark| grouped(*mark))
    {
        Some(mark) => text.replace(mark, "").into(),
        None => text.into(),
    }
}

/// A number with a comma as its decimal sign, as many languages write it.
/// `1,500` could be either, so it stays as it is and is refused.
pub fn decimal(text: &str) -> Cow<'_, str> {
    let text = text.trim();
    match text.split_once(',') {
        Some((whole, rest))
            if (rest.len() != 3 || matches!(whole, "0" | "-0"))
                && !text.contains('.')
                && !rest.contains(',') =>
        {
            format!("{whole}.{rest}").into()
        }
        _ => text.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_comma_is_a_decimal_sign_only_where_it_can_mean_nothing_else() {
        for (typed, plain) in [
            ("0,7", "0.7"),
            (" 0,05 ", "0.05"),
            ("0,125", "0.125"),
            ("-0,125", "-0.125"),
            ("1,5", "1.5"),
            ("0.7", "0.7"),
            ("1,500", "1,500"),
            ("1,000.5", "1,000.5"),
            ("1,2,3", "1,2,3"),
            ("", ""),
        ] {
            assert_eq!(decimal(typed), plain, "{typed:?}");
        }
    }
}
