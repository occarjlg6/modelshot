//! Numbers with a unit. "85 min", "85 minutes" and "1 hour and 25 minutes" are
//! one amount.
use super::{
    measure::unended,
    same::fold,
    units::{alike, behind, currency, kind, letter, plain, sign, spelled},
};
use crate::number::Number;

/// What can stand before a number and names its currency.
const BEFORE: [&str; 14] = [
    "$", "€", "£", "¥", "₹", "us$", "r$", "usd", "eur", "gbp", "jpy", "cny", "inr", "chf",
];

/// Words that multiply the number before them, and the power of ten of each.
const SCALES: [(&str, i64); 4] = [
    ("thousand thousands mil mille tausend mila", 3),
    (
        "million millions millon millones millionen mio milhao milhoes milione \
         milioni",
        6,
    ),
    (
        "billion billions milliard milliards milliarde milliarden mrd bilhao \
         bilhoes miliardo miliardi",
        9,
    ),
    (
        "trillion trillions billon billones billionen trilhao trilhoes",
        12,
    ),
];

/// The power of ten of such a word.
pub(super) fn power(word: &str) -> Option<i64> {
    let word = plain(word);
    let has = |names: &str| names.split(' ').any(|name| name == word);
    let found = SCALES.iter().find(|(names, _)| has(names));
    found.map(|(_, power)| *power)
}

/// The words after a number without those that multiply it, as in "mil millones
/// de euros", and the power of ten of these. A letter does this only beside a
/// price, as in $1.5M.
fn scaled(name: &str, priced: bool) -> (i64, &str) {
    let mut powers = 0;
    let mut rest = name;
    loop {
        let end = rest.find(|c: char| !c.is_alphabetic());
        let (word, after) = rest.split_at(end.unwrap_or(rest.len()));
        let price = priced || after.starts_with(['€', '$', '£']);
        let short = match word {
            "k" => Some(3),
            "m" | "mn" => Some(6),
            "b" | "bn" => Some(9),
            _ => None,
        };
        let Some(power) = power(word).or(short.filter(|_| price && powers == 0)) else {
            break;
        };
        powers += power;
        rest = after.trim_start_matches(['.', ' ']);
    }
    let mut links = ["of ", "de ", "di "].iter();
    let joined = links.find_map(|word| rest.strip_prefix(word));
    // "millions d'euros" has lost its sign.
    let elided = || rest.strip_prefix('d').filter(|rest| behind(rest).is_some());
    match powers {
        0 => (0, name),
        _ => (powers, joined.or_else(elided).unwrap_or(rest)),
    }
}

/// The currency before a number, as in $42 and "EUR 42", and the rest.
fn priced(text: &str) -> Option<(&str, &str)> {
    let name = BEFORE.iter().find(|name| text.starts_with(**name))?;
    let (name, rest) = text.split_at(name.len());
    let number = rest.trim_start();
    let begins = number.starts_with(|c: char| c.is_ascii_digit() || c == '.');
    begins.then_some((name, number))
}

/// A number and its unit, as in 1,500 m and $42. The unit of 42 is empty.
pub(super) struct Amount {
    number: Number,
    /// The number if its only sign separates the thousands, as in 1.234.
    thousands: Option<Number>,
    pub(super) unit: String,
    /// The words after the number, or the unit before it.
    pub(super) name: String,
    /// The power of ten that its words name, as 6 in "1.5 million".
    power: i64,
    /// Its number without this power, if the question names it.
    short: Option<Number>,
}

impl Amount {
    fn new(number: &str, unit: &str) -> Option<Self> {
        Some(Self {
            number: Number::read(number)?,
            thousands: Number::thousands(number),
            unit: unit.to_owned(),
            name: unit.to_owned(),
            power: 0,
            short: None,
        })
    }

    /// The same with a number that some words multiply.
    fn scaled(self, power: i64) -> Self {
        Self {
            number: self.number.scaled(power),
            thousands: self.thousands.map(|number| number.scaled(power)),
            power: self.power + power,
            ..self
        }
    }

    /// The same for a question that names a power of ten, as "What is the
    /// population in millions?" does. "68 million" and 68 are one answer then.
    pub(super) fn count(&mut self, power: i64) {
        let named = self.power == power;
        self.short = named.then(|| self.number.clone().scaled(-power));
    }

    /// Whether some words multiply its number, as in "1.5 million".
    pub(super) fn multiplied(&self) -> bool {
        self.power > 0
    }

    /// Whether it has nothing but digits.
    pub(super) fn plain(&self) -> bool {
        self.unit.is_empty() && self.power == 0
    }

    /// Whether a reply means the amount of the reference, where a point always
    /// stands before the decimals. A reply can write 1234 as 1.234 and 1.234
    /// as 1,234, because models write what their language writes. 2,000 is
    /// never 2.
    pub(super) fn is(&self, reference: &Self) -> bool {
        self.counts(reference) && alike(&self.unit, &reference.unit)
    }

    /// The same without their units.
    pub(super) fn counts(&self, reference: &Self) -> bool {
        let thousands = self.thousands.as_ref().is_some_and(|number| {
            *number == reference.number || Some(number) == reference.thousands.as_ref()
        });
        let named = self.short.is_some() || reference.short.is_some();
        let short = |amount: &'_ Self| amount.short.clone().unwrap_or(amount.number.clone());
        self.number == reference.number || thousands || named && short(self) == short(reference)
    }
}

/// The length of the power of ten after a number, as in 3 × 10^8 m/s, 10^6 km
/// and 3e8 m/s.
fn exponent(number: &str, after: &str) -> usize {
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

/// Whether a comma separates two numbers, as in "4, 5 km".
fn several(text: &str) -> bool {
    let digit = |c: char| c.is_ascii_digit();
    let mut commas = text.match_indices(", ");
    commas
        .any(|(at, sign)| text[..at].ends_with(digit) && text[at + sign.len()..].starts_with(digit))
}

/// Whether every digit of the name of a unit is a power, as in m^2.
fn named(name: &str) -> bool {
    let mut signs = name.char_indices();
    signs.all(|(at, c)| !c.is_ascii_digit() || name[..at].ends_with('^'))
}

/// The amount of a text that has nothing else.
pub(super) fn amount(text: &str) -> Option<Amount> {
    if let Some(amount) = Amount::new(text, "") {
        return Some(amount);
    }
    let digit = |c: char| c.is_ascii_digit();
    if several(text) {
        return None;
    }
    let text = fold(&spelled(text)).replace(" x 10^", "×10^");
    let (minus, text) = text
        .strip_prefix('-')
        .map_or(("", &*text), |rest| ("-", rest));
    let (before, rest) = priced(text).unwrap_or(("", text));
    let end = rest.char_indices().find(|&(at, c)| {
        let group = c == ' ' && rest[at + 1..].starts_with(digit);
        !digit(c) && !".,'".contains(c) && !group
    });
    let end = end.map_or(rest.len(), |(at, _)| at);
    let end = end + exponent(&rest[..end], &rest[end..]);
    let (number, after) = rest.split_at(end);
    let (power, name) = scaled(after.trim_start(), !before.is_empty());
    let after = if power == 0 { after } else { name };
    // "1.0-beta" is a version, and "5 km 300" has two numbers.
    let begins = |c: char| c.is_alphabetic() || "$€£¥₹%°¢".contains(c);
    let measures = name.starts_with(begins) && named(name);
    let unit = match (sign(before), behind(name)) {
        (None, Some(unit)) => {
            let amount = Amount::new(&format!("{minus}{number}"), &unit)?.scaled(power);
            return Some(Amount {
                name: name.to_owned(),
                ..amount
            });
        }
        // A program that prints "3 a" does not print "3a".
        (None, None) if measures => String::from(if name.len() == 1 { after } else { name }),
        (None, None) if name.is_empty() && power > 0 => String::new(),
        (Some(price), _) if after.is_empty() => price,
        // $42 USD, and in Mexico also $42 pesos.
        (Some(price), Some(unit)) if alike(&price, &unit) => price,
        (Some(price), Some(unit)) if price == "$" && unit == "peso" => unit,
        // €3/kg, and "$42 in total"
        (Some(_), None) if name.starts_with('/') => sign(&format!("{before}{name}"))?,
        (Some(_), None) if measures => format!("{before} {name}"),
        _ if minus.is_empty() => return coins(text),
        _ => return None,
    };
    Some(Amount::new(&format!("{minus}{number}"), &unit)?.scaled(power))
}

/// Words between two parts of an amount, as in "2 hours and 15 minutes".
const JOINS: [&str; 7] = [" and", " y", " con", " et", " und", " e", " &"];

/// The numbers of an amount and their units, as in 2 h 15 min and 2h15.
fn parts(text: &str) -> Option<Vec<(&str, String)>> {
    let digit = |c: char| c.is_ascii_digit();
    let mut found: Vec<(&str, String)> = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let end = rest.char_indices().find(|&(at, c)| {
            let group = c == ' ' && rest[at + 1..].starts_with(digit);
            !digit(c) && !".,'".contains(c) && !group
        });
        let end = end.map_or(rest.len(), |(at, _)| at);
        let end = end + exponent(&rest[..end], &rest[end..]);
        let (number, after) = rest.split_at(end);
        // The 2 of m^2 belongs to the unit.
        let mut next = after.match_indices(digit);
        let next = next.find(|(at, _)| !after[..*at].ends_with('^'));
        let (name, next) = after.split_at(next.map_or(after.len(), |(at, _)| at));
        let name = unended(name).trim_matches([' ', ',']);
        let joined = JOINS.iter().find_map(|word| name.strip_suffix(word));
        let name = joined.filter(|_| !next.is_empty()).unwrap_or(name);
        let name = name.trim_end_matches([' ', ',']);
        // "2 d 3 h" has days, and "2 d" alone can be anything.
        let several = !found.is_empty() || !next.is_empty();
        let unit = match found.last() {
            Some((_, last)) if name.is_empty() && last == "h" && number.len() == 2 => "min".into(),
            // "5 foot 2"
            Some((_, last)) if name.is_empty() && last == "ft" => "inch".into(),
            _ => behind(name).or_else(|| letter(name).filter(|_| several).map(str::to_owned))?,
        };
        found.push((number, unit));
        rest = next;
    }
    // In 2h15m the m stands for minutes.
    let time = |unit: &str| ["h", "s", "day"].contains(&unit);
    if found.iter().any(|(_, unit)| time(unit)) {
        let short = found.iter_mut().filter(|(_, unit)| unit == "m");
        short.for_each(|(_, unit)| *unit = "min".into());
    }
    (!found.is_empty()).then_some(found)
}

/// A height such as 5'2" and 5' 2" with the names of its units.
fn feet(text: &str) -> Option<String> {
    let (feet, inches) = text.split_once('\'')?;
    let inches = inches.trim_start();
    let inches = inches.strip_suffix(['"', '\'']).unwrap_or(inches);
    let short =
        |number: &str| (1..3).contains(&number.len()) && number.bytes().all(|b| b.is_ascii_digit());
    (short(feet) && short(inches)).then(|| format!("{feet} ft {inches} inch"))
}

/// An amount in the smallest unit of its kind. 135 minutes, 2 h 15 min and 2.25
/// hours are the same.
pub(super) struct Span {
    kind: usize,
    /// One size, or two if the point in 3.000 m can separate the thousands.
    sizes: Vec<i128>,
    units: Vec<String>,
    /// Whether the units have to be the same, too.
    pub(super) strict: bool,
}

impl Span {
    pub(super) fn new(text: &str) -> Option<Self> {
        // Enough for every decimal that somebody writes.
        const DECIMALS: i64 = 9;
        let text = Some(text).filter(|text| !several(text)).map(spelled)?;
        let text = fold(&feet(&text).unwrap_or(text));
        let parts = parts(&text)?;
        let (kind, first) = self::kind(&parts[0].1)?;
        let size = |number: Number| number.times_ten(DECIMALS)?.checked_mul(first);
        if let [(number, unit)] = &parts[..] {
            let sizes = [Number::read(number), Number::thousands(number)];
            return Some(Self {
                kind,
                sizes: sizes.into_iter().flatten().filter_map(size).collect(),
                units: vec![unit.clone()],
                strict: false,
            });
        }
        let one = 10_i128.pow(DECIMALS as u32);
        let mut total: i128 = 0;
        let mut above: Option<i128> = None;
        for (at, (number, unit)) in parts.iter().enumerate() {
            let (same, unit) = self::kind(unit)?;
            let part = Number::read(number)?
                .times_ten(DECIMALS)?
                .checked_mul(unit)?;
            let whole = at + 1 == parts.len() || part % (one * unit) == 0;
            // "1 hour and 65 minutes" is no usual way to write 2 h 5 min.
            let fits = above.is_none_or(|above| part < above * one && unit < above);
            if same != kind || !whole || !fits {
                return None;
            }
            total = total.checked_add(part)?;
            above = Some(unit);
        }
        Some(Self {
            kind,
            sizes: vec![total],
            units: parts.into_iter().map(|(_, unit)| unit).collect(),
            strict: false,
        })
    }

    /// Whether a reply means the amount of the reference.
    pub(super) fn is(&self, reference: &Self) -> bool {
        let size = reference.sizes.first();
        let same = size.is_some_and(|size| self.sizes.contains(size));
        same && self.kind == reference.kind && (!self.strict || self.units == reference.units)
    }
}

/// An amount of money with its cents apart, as in "10 euros and 80 cents".
fn coins(text: &str) -> Option<Amount> {
    let (currency, number) = priced(text).unwrap_or(("", text));
    let digits = number.find(|c: char| !c.is_ascii_digit())?;
    let main = match currency {
        "" => number.to_owned(),
        _ => format!("{} {currency}{}", &number[..digits], &number[digits..]),
    };
    let parts = parts(&main)?;
    let [(whole, unit), (cents, coin)] = &parts[..] else {
        return None;
    };
    let digits = |text: &str| text.bytes().all(|b| b.is_ascii_digit());
    let small = cents.len() < 3 && digits(cents) && digits(whole);
    let coins = ["¢", "penny"].map(String::from);
    let fits = small && self::currency(unit) && !coins.contains(unit) && coins.contains(coin);
    let number = format!("{whole}.{cents:0>2}");
    fits.then(|| Amount::new(&number, unit)).flatten()
}

/// Whether a text is nothing but an amount, as in "1 hour and 25 minutes" and "2
/// euros and 50 cents".
pub(super) fn measured(text: &str) -> bool {
    Span::new(text).is_some() || amount(text).is_some_and(|amount| currency(&amount.unit))
}

/// The M of a million or the m of a thousandth at the start of a unit. "5 mW"
/// is not 5 MW, while "5 KM" is 5 km.
pub(super) fn scale(text: &str) -> Option<char> {
    let number = text.trim_start_matches(|c: char| !c.is_alphabetic());
    let mut letters = number.chars();
    let first = letters.next().filter(|c| ['m', 'M'].contains(c))?;
    let symbol = letters.next().is_none_or(char::is_uppercase);
    (symbol && text.contains(|c: char| c.is_ascii_digit())).then_some(first)
}
