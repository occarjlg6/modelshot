//! Numbers as each language writes them, after the Unicode CLDR. Only for
//! what is read. A number that a person types, that is sent to a provider or
//! that stands in a file keeps its period in every language.
use crate::{Language, current};

/// Rounded to a number of places: 0.5, or 0,5.
pub fn decimal(value: f64, places: usize) -> String {
    let text = format!("{value:.places$}");
    match current() {
        Language::English => text,
        _ => text.replace('.', ","),
    }
}

/// A number that comes as text, such as a cost with all its places, with the
/// decimal sign of the language.
pub fn figure(number: &str) -> String {
    match current() {
        Language::English => number.into(),
        _ => number.replace('.', ","),
    }
}

/// A share of one as a percentage: 66.7%, 66,7% or 66,7 %.
pub fn percent(share: f64, places: usize) -> String {
    let number = decimal(share * 100., places);
    match current() {
        Language::English | Language::Portuguese | Language::Italian => format!("{number}%"),
        Language::Spanish | Language::German => format!("{number}\u{a0}%"),
        Language::French => format!("{number}\u{202f}%"),
    }
}

/// A whole number with its thousands apart: 12,040, 12.040 or 12 040.
pub fn whole(number: impl Into<u128>) -> String {
    let digits = number.into().to_string();
    let (mark, from) = match current() {
        Language::English => (',', 4),
        Language::French => ('\u{202f}', 4),
        // Spanish leaves four digits together.
        Language::Spanish => ('.', 5),
        Language::German | Language::Portuguese | Language::Italian => ('.', 4),
    };
    if digits.len() < from {
        return digits;
    }
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(mark);
        }
        out.push(digit);
    }
    out
}
