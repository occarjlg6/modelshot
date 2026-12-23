//! Decimal numbers as people and models write them, without rounding.

/// A number by its value, so 85 and 85.0 are the same. A binary fraction would
/// also make 9007199254740993 the same as 9007199254740992.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Number {
    negative: bool,
    /// Without zeros at either end. Empty for zero.
    digits: String,
    /// The power of ten that the last digit counts.
    power: i64,
    /// What all of this is divided by, as 3 in 1/3. Neither 2 nor 5 divides it,
    /// because decimals say these parts.
    below: u64,
}

/// What stands between groups of three digits, and what before the decimals.
/// Only the first form is read from any text. In the others the separators
/// have to be there.
const FORMS: [(Option<char>, char); 8] = [
    (None, '.'),
    (Some(','), '.'),
    (Some('.'), ','),
    (Some(' '), '.'),
    (Some(' '), ','),
    (Some('\''), '.'),
    (Some('\''), ','),
    (None, ','),
];

fn all_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}

/// The digits of a whole number, without what separates its groups of three.
fn whole(text: &str, group: Option<char>) -> Option<String> {
    let Some(group) = group else {
        return (text.is_empty() || all_digits(text)).then(|| text.to_owned());
    };
    let mut groups = text.split(group);
    let first = groups.next()?;
    let fits = (1..=3).contains(&first.len()) && all_digits(first) && !first.starts_with('0');
    let mut digits = first.to_owned();
    for next in groups {
        if next.len() != 3 || !all_digits(next) {
            return None;
        }
        digits.push_str(next);
    }
    (fits && digits.len() > first.len()).then_some(digits)
}

/// The digits before and after the decimal sign.
fn parts(text: &str) -> Option<(String, &str)> {
    FORMS.iter().find_map(|&(group, point)| {
        let (start, decimals) = match text.rsplit_once(point) {
            Some((start, decimals)) => (start, decimals),
            // Without its sign this form is no other than the first one.
            None if group.is_none() && point == ',' => return None,
            None => (text, ""),
        };
        let digits = whole(start, group)?;
        let some = !digits.is_empty() || !decimals.is_empty();
        (some && (decimals.is_empty() || all_digits(decimals))).then_some((digits, decimals))
    })
}

/// The digits of a number whose only sign stands before the last three. In
/// 1,234 and in 1.234 it separates the thousands in some countries and the
/// decimals in others.
fn grouped(text: &str) -> Option<String> {
    let sign = if text.contains(',') { ',' } else { '.' };
    let digits = whole(text, Some(sign))?;
    (text.matches(sign).count() == 1).then_some(digits)
}

/// The power of ten after a number, as in 6.02e23, 6.02 × 10^23 and
/// 6.02 × 10^{23}, and the number before it. 10^6 has none before it.
fn scaled(text: &str) -> Option<(&str, i64)> {
    if let Some((number, power)) = text.split_once(['e', 'E']) {
        return Some((number, power.parse::<i32>().ok()?.into()));
    }
    let Some((number, power)) = text.split_once("10^") else {
        return Some((text, 0));
    };
    let number = match number.trim_end() {
        "" => "1",
        number => number.strip_suffix(['×', '*', 'x', '·'])?,
    };
    let inside = power.strip_prefix('{').and_then(|p| p.strip_suffix('}'));
    let power = inside.unwrap_or(power).parse::<i32>().ok()?;
    Some((number.trim_end(), power.into()))
}

impl Number {
    /// Read a text that is a number and nothing else. A point stands before
    /// the decimals, and so does a comma, unless it separates groups of three
    /// digits. 1,234 is then one thousand, and 1.234 is a little more than one.
    pub fn read(text: &str) -> Option<Self> {
        let digits = |text: &str| {
            let (whole, decimals) = parts(text)?;
            Some((whole + decimals, decimals.len()))
        };
        Self::with(text, digits)
    }

    /// Read a number whose only sign stands before its last three digits, and
    /// take the sign for one that separates the thousands. 1,234 and 1.234 are
    /// both one thousand then.
    pub fn thousands(text: &str) -> Option<Self> {
        Self::with(text, |text| Some((grouped(text)?, 0)))
    }

    /// The number of a text, with its digits and how many of them are decimals.
    fn with(text: &str, digits: impl Fn(&str) -> Option<(String, usize)>) -> Option<Self> {
        let text = text.trim();
        let (negative, text) = match text.strip_prefix('-') {
            Some(rest) => (true, rest.trim_start()),
            None => (false, text.strip_prefix('+').unwrap_or(text)),
        };
        let (number, power) = scaled(text)?;
        let (digits, decimals) = digits(number)?;
        let power = power - i64::try_from(decimals).ok()?;
        let kept = digits.trim_end_matches('0');
        let zeros = i64::try_from(digits.len() - kept.len()).ok()?;
        let kept = kept.trim_start_matches('0');
        Some(match kept.is_empty() {
            true => Self {
                negative: false,
                digits: String::new(),
                power: 0,
                below: 1,
            },
            false => Self {
                negative,
                digits: kept.to_owned(),
                power: power + zeros,
                below: 1,
            },
        })
    }

    /// The value of a fraction in its lowest terms, as 0.75 for 3/4. 6/8 has
    /// none here, because it can also be a measure or a score.
    pub(crate) fn fraction(above: u64, below: u64) -> Option<Self> {
        let (mut one, mut other) = (above, below);
        while other > 0 {
            (one, other) = (other, one % other);
        }
        // More digits belong to no usual fraction.
        const MOST: u64 = 1_000_000_000;
        if one != 1 || below < 2 || above.max(below) > MOST {
            return None;
        }
        let (mut above, mut below, mut decimals) = (u128::from(above), below, 0);
        while below.is_multiple_of(2) || below.is_multiple_of(5) {
            let part = if below.is_multiple_of(10) {
                10
            } else if below.is_multiple_of(5) {
                5
            } else {
                2
            };
            below /= part;
            above *= u128::from(10 / part);
            decimals += 1;
        }
        let number = Self::read(&above.to_string())?;
        Some(Self {
            power: number.power - decimals,
            below,
            ..number
        })
    }

    /// The same number with the other sign.
    pub(crate) fn negated(mut self) -> Self {
        self.negative = !self.negative && !self.digits.is_empty();
        self
    }

    /// Whether no decimals say all of it, as in 1/3.
    pub(crate) fn endless(&self) -> bool {
        self.below > 1
    }

    pub(crate) fn decimals(&self) -> bool {
        self.power < 0
    }

    /// Whether the other number is this one with fewer decimals, as 0.17 is for
    /// 1/6. Its last digit can be rounded up or not.
    pub(crate) fn rounds_to(&self, other: &Self) -> bool {
        let value = |number: &Self| {
            let digits = number.digits.parse::<f64>().unwrap_or(0.0);
            let power = i32::try_from(number.power).unwrap_or(i32::MAX);
            digits * 10_f64.powi(power) / number.below as f64
        };
        let last = 10_f64.powi(i32::try_from(other.power).unwrap_or(i32::MAX));
        let apart = (value(self) - value(other)).abs();
        self.negative == other.negative && other.below == 1 && apart < last * 0.999
    }

    /// The number times a power of ten, as in 1.5 million.
    pub(crate) fn scaled(mut self, power: i64) -> Self {
        // Zero has only one form.
        self.power += if self.digits.is_empty() { 0 } else { power };
        self
    }

    /// The number times a power of ten, if that is a whole number of a usual
    /// length.
    pub(crate) fn times_ten(&self, power: i64) -> Option<i128> {
        if self.below > 1 {
            return None;
        }
        let zeros = u32::try_from(self.power + power).ok()?;
        let digits = match self.digits.is_empty() {
            true => 0,
            false => self.digits.parse::<i64>().ok()?.into(),
        };
        let size = 10_i128.checked_pow(zeros)?.checked_mul(digits)?;
        Some(if self.negative { -size } else { size })
    }

    /// Whether a text is one number for some readers and another for the rest,
    /// as 1,234 is.
    pub fn ambiguous(text: &str) -> bool {
        let text = text.trim().trim_start_matches(['-', '+']);
        text.contains(',') && grouped(text).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_is_the_same_in_every_form() {
        for (one, other) in [
            ("85", "85.0"),
            ("85", "+85"),
            ("85", "085.00"),
            ("-7036", "- 7036"),
            ("0", "-0.00"),
            ("0.5", ".5"),
            ("1000", "1e3"),
            ("1000", "1,000"),
            ("1000", "1 000"),
            ("1000", "1'000"),
            ("1234567.5", "1,234,567.50"),
            ("1234567.5", "1.234.567,5"),
            ("1234567", "1.234.567"),
            ("1234.5", "1 234,5"),
            ("10.5", "10,5"),
            ("0.125", "0,125"),
            ("3.1416", "3,1416"),
            ("602200000000000000000000", "6.022e23"),
            ("6.022e23", "6.022 × 10^23"),
            ("0.00012", "1.2 × 10^{-4}"),
            ("1e400", "10E399"),
            ("1000000", "10^6"),
            ("-0.001", "-10^-3"),
        ] {
            let [a, b] = [one, other].map(|text| Number::read(text).expect(text));
            assert_eq!(a, b, "{one} and {other}");
        }
    }

    #[test]
    fn numbers_with_another_value_differ_however_close_they_are() {
        for (one, other) in [
            ("9007199254740992", "9007199254740993"),
            ("1e400", "2e400"),
            ("1.0", "1.0000000000000001"),
            ("85", "-85"),
            ("85", "850"),
            ("1.234", "1234"),
            ("1.234", "1,234"),
            ("0.1", "0.01"),
        ] {
            let [a, b] = [one, other].map(|text| Number::read(text).expect(text));
            assert_ne!(a, b, "{one} and {other}");
        }
    }

    #[test]
    fn other_text_is_no_number() {
        for text in [
            "",
            "-",
            ".",
            ",",
            "1,2,3",
            "1, 234",
            "12,34,567",
            "1,23,456",
            "1.2.3",
            "0,1,234",
            "85 minutes",
            "85%",
            "1/2",
            "2 3",
            "inf",
            "NaN",
            "0x10",
            "1e",
            "1e99999999999",
            "110^3",
            "10^",
            "10^x",
            "٤٢",
            "2026-12-23",
        ] {
            assert_eq!(Number::read(text), None, "{text:?}");
        }
    }

    #[test]
    fn a_sign_before_the_last_three_digits_can_separate_the_thousands() {
        for (text, number) in [
            ("1,234", "1234"),
            ("1.234", "1234"),
            ("-12.500", "-12500"),
            ("999,000", "999000"),
            ("6,022e23", "6022e23"),
        ] {
            let thousands = Number::thousands(text).expect(text);
            assert_eq!(thousands, Number::read(number).expect(number), "{text}");
        }
        for text in [
            "",
            "1234",
            "1.23",
            "1.2345",
            "0.125",
            "0,125",
            "1234.567",
            "1.234.567",
            "1.234,5",
            "1, 234",
        ] {
            assert_eq!(Number::thousands(text), None, "{text:?}");
        }
    }

    #[test]
    fn a_comma_before_three_digits_can_mean_two_numbers() {
        for text in ["1,234", "-12,500", "999,000"] {
            assert!(Number::ambiguous(text), "{text}");
        }
        for text in [
            "1234",
            "1.234",
            "10,5",
            "0,125",
            "1,234,567",
            "1,234.5",
            "1, 234",
        ] {
            assert!(!Number::ambiguous(text), "{text}");
        }
    }
}
