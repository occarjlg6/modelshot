//! Numbers with a unit. A unit has several names, so "85 min", "85 minutes" and
//! "85 minutos" are one amount.
use super::{measure::unended, same::fold};
use crate::number::Number;
use std::{collections::HashMap, sync::OnceLock};

/// Signs of units and their other names in the six languages, in small letters.
const UNITS: [(&str, &str); 37] = [
    ("€", "eur, euro, euros"),
    (
        "$",
        "usd, dollar, dollars, dólar, dólares, dollaro, dollari",
    ),
    ("£", "gbp"),
    ("r$", "brl, real, reais"),
    ("peso", "pesos, mxn"),
    (
        "¢",
        "ct, cent, cents, céntimo, céntimos, centavo, centavos, centime, \
         centimes, cêntimo, cêntimos, centesimo, centesimi",
    ),
    (
        "%",
        "percent, per cent, percentage, por ciento, porcentaje, pour cent, \
         pourcentage, prozent, prozentsatz, por cento, porcentagem, \
         percentagem, per cento, percentuale",
    ),
    (
        "s",
        "sec, secs, second, seconds, seg, segundo, segundos, seconde, \
         secondes, sek, sekunde, sekunden, secondo, secondi",
    ),
    (
        "min",
        "mins, minute, minutes, minuto, minutos, minuten, minuti",
    ),
    (
        "h",
        "hr, hrs, hour, hours, hora, horas, heure, heures, std, stunde, \
         stunden, ora, ore",
    ),
    (
        "day",
        "days, día, días, jour, jours, tag, tage, tagen, dia, dias, giorno, \
         giorni",
    ),
    (
        "week",
        "weeks, semana, semanas, semaine, semaines, woche, wochen, settimana, \
         settimane",
    ),
    (
        "month",
        "months, mes, meses, mois, monat, monate, monaten, mês, mese, mesi",
    ),
    (
        "year",
        "years, año, años, ans, année, années, jahr, jahre, jahren, ano, anos, \
         anno, anni",
    ),
    (
        "mm",
        "millimetre, millimetres, millimeter, millimeters, milímetro, \
         milímetros, millimètre, millimètres, millimetern, millimetro, \
         millimetri",
    ),
    (
        "cm",
        "centimetre, centimetres, centimeter, centimeters, centímetro, \
         centímetros, centimètre, centimètres, zentimeter, zentimetern, \
         centimetro, centimetri",
    ),
    (
        "m",
        "metre, metres, meter, meters, metro, metros, mètre, mètres, metern, \
         metri",
    ),
    (
        "km",
        "kms, kilometre, kilometres, kilometer, kilometers, kilómetro, \
         kilómetros, kilomètre, kilomètres, kilometern, quilômetro, \
         quilômetros, quilómetro, quilómetros, chilometro, chilometri",
    ),
    (
        "mile",
        "mi, miles, milla, millas, meile, meilen, milha, milhas, miglio, \
         miglia",
    ),
    ("ft", "foot, feet"),
    ("inch", "inches, pulgada, pulgadas"),
    (
        "mg",
        "milligram, milligrams, miligramo, miligramos, milligramme, \
         milligrammes, milligramm, miligrama, miligramas, milligrammo, \
         milligrammi",
    ),
    (
        "g",
        "gr, gram, grams, gramo, gramos, gramme, grammes, gramm, grama, \
         gramas, grammo, grammi",
    ),
    (
        "kg",
        "kgs, kilo, kilos, kilogram, kilograms, kilogramo, kilogramos, \
         kilogramme, kilogrammes, kilogramm, quilo, quilos, quilograma, \
         quilogramas, chilo, chili, chilogrammo, chilogrammi",
    ),
    (
        "t",
        "tonne, tonnes, ton, tons, tonelada, toneladas, tonnen, tonnellata, \
         tonnellate",
    ),
    ("lb", "lbs, pound, pounds"),
    ("oz", "ounce, ounces"),
    (
        "ml",
        "millilitre, millilitres, milliliter, milliliters, mililitro, \
         mililitros, millilitern, millilitro, millilitri",
    ),
    (
        "cl",
        "centilitre, centilitres, centiliter, centiliters, centilitro, \
         centilitros, zentiliter, zentilitern, centilitri",
    ),
    (
        "l",
        "litre, litres, liter, liters, litro, litros, litern, litri",
    ),
    ("gallon", "gal, gallons"),
    (
        "°",
        "deg, degree, degrees, grado, grados, degré, degrés, grad, grau, \
         graus, gradi",
    ),
    (
        "°c",
        "celsius, degree celsius, degrees celsius, grados celsius, grados \
         centígrados, degrés celsius, grad celsius, graus celsius, gradi \
         celsius",
    ),
    (
        "°f",
        "fahrenheit, degree fahrenheit, degrees fahrenheit, grados fahrenheit, \
         degrés fahrenheit, grad fahrenheit, graus fahrenheit, gradi \
         fahrenheit",
    ),
    ("km/h", "kmh, kph, stundenkilometer, chilometri orari"),
    ("m^2", "sqm, qm"),
    ("mile/h", "mph"),
];

/// Units of length. Their squares and cubes are units, too.
const LENGTHS: [&str; 7] = ["mm", "cm", "m", "km", "mile", "ft", "inch"];

/// Words after the name of a length that make a square or a cube of it, as in
/// "metros cuadrados".
const POWERS: [(&str, &str); 14] = [
    ("cuadrado", "^2"),
    ("cuadrados", "^2"),
    ("carré", "^2"),
    ("carrés", "^2"),
    ("quadrado", "^2"),
    ("quadrados", "^2"),
    ("quadrato", "^2"),
    ("quadrati", "^2"),
    ("cúbico", "^3"),
    ("cúbicos", "^3"),
    ("cube", "^3"),
    ("cubes", "^3"),
    ("cubo", "^3"),
    ("cubi", "^3"),
];

/// The sign of a unit that has a name or a sign of its own.
fn known(name: &str) -> Option<&'static str> {
    static ALL: OnceLock<HashMap<&str, &str>> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        let names = |(sign, names): &(&'static str, &'static str)| {
            let sign = *sign;
            let all = names.split(", ").chain([sign]);
            all.map(move |name| (name, sign))
        };
        UNITS.iter().flat_map(names).collect()
    });
    all.get(name).copied()
}

/// The square or the cube of a length, as in "square metres" and m2.
fn power(name: &str) -> Option<String> {
    let before = [
        ("square ", "^2"),
        ("sq ", "^2"),
        ("quadrat", "^2"),
        ("cubic ", "^3"),
        ("kubik", "^3"),
    ];
    let after = [("^2", "^2"), ("2", "^2"), ("^3", "^3"), ("3", "^3")];
    let first = before
        .iter()
        .find_map(|(word, power)| Some((name.strip_prefix(word)?, *power)));
    let last = || {
        let (length, word) = name.split_once(' ')?;
        let (_, power) = POWERS.iter().find(|(known, _)| *known == word)?;
        Some((length, *power))
    };
    let sign = || {
        let mut signs = after.iter();
        signs.find_map(|(sign, power)| Some((name.strip_suffix(sign)?, *power)))
    };
    let (length, power) = first.or_else(last).or_else(sign)?;
    let length = known(length).filter(|sign| LENGTHS.contains(sign))?;
    Some(format!("{length}{power}"))
}

/// Words between two units, as in "kilometres per hour". The other ones also
/// stand between two things of a question, as in "She earns 9 € an hour".
const PER: [&str; 4] = ["per", "por", "par", "pro"];
pub(super) const EACH: [&str; 26] = [
    "per", "por", "par", "pro", "a", "an", "each", "every", "al", "el", "la", "cada", "le", "au",
    "chaque", "je", "der", "die", "das", "jede", "jeden", "o", "ao", "il", "ogni", "all",
];

/// The sign of a unit from any of its names in small letters, such as km/h for
/// "kilometres per hour".
pub(super) fn sign(name: &str) -> Option<String> {
    ratio(name, &PER)
}

/// The same in an answer, where "2 € el kilo" is a price, too.
pub(super) fn rate(name: &str) -> Option<String> {
    ratio(name, &EACH)
}

fn ratio(name: &str, words: &[&str]) -> Option<String> {
    let one = |name: &str| known(name).map(str::to_owned).or_else(|| power(name));
    one(name).or_else(|| {
        let (above, below) = name.split_once('/').or_else(|| {
            let (above, rest) = name.split_once(' ')?;
            let (word, below) = rest.split_once([' ', '\''])?;
            words.contains(&word).then_some((above, below))
        })?;
        Some(format!("{}/{}", one(above)?, one(below)?))
    })
}

/// Whether a unit measures a length, an area or a volume.
pub(super) fn spatial(sign: &str) -> bool {
    LENGTHS.contains(&sign.split('^').next().unwrap_or_default())
}

/// Whether a unit is a currency.
pub(super) fn currency(sign: &str) -> bool {
    ["€", "$", "£", "r$", "peso", "¢"].contains(&sign)
}

/// What can stand before a number and names its currency.
const BEFORE: [(&str, &str); 8] = [
    ("$", "$"),
    ("€", "€"),
    ("£", "£"),
    ("us$", "$"),
    ("r$", "r$"),
    ("usd", "$"),
    ("eur", "€"),
    ("gbp", "£"),
];

/// The currency before a number, as in $42 and "EUR 42", and the rest.
fn priced(text: &str) -> Option<(&'static str, &str)> {
    let found = |(name, sign): &(&str, &'static str)| Some((*sign, text.strip_prefix(name)?));
    let (sign, rest) = BEFORE.iter().find_map(found)?;
    let number = rest.trim_start();
    let begins = number.starts_with(|c: char| c.is_ascii_digit() || c == '.');
    begins.then_some((sign, number))
}

/// A number and its unit, as in 1,500 m and $42. The unit of 42 is empty.
pub(super) struct Amount {
    number: Number,
    /// The number if its only sign separates the thousands, as in 1.234.
    thousands: Option<Number>,
    pub(super) unit: String,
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
    pub(super) fn is(&self, reference: &Self) -> bool {
        let thousands = self.thousands.as_ref().is_some_and(|number| {
            *number == reference.number || Some(number) == reference.thousands.as_ref()
        });
        (self.number == reference.number || thousands) && self.unit == reference.unit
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

/// The amount of a text that has nothing else.
pub(super) fn amount(text: &str) -> Option<Amount> {
    if let Some(amount) = Amount::new(text, "") {
        return Some(amount);
    }
    let digit = |c: char| c.is_ascii_digit();
    if several(text) {
        return None;
    }
    let text = fold(text).replace(" x 10^", "×10^");
    let (minus, text) = text
        .strip_prefix('-')
        .map_or(("", &*text), |rest| ("-", rest));
    let (currency, rest) = priced(text).unwrap_or(("", text));
    let end = rest.char_indices().find(|&(at, c)| {
        let group = c == ' ' && rest[at + 1..].starts_with(digit);
        !digit(c) && !".,'".contains(c) && !group
    });
    let end = end.map_or(rest.len(), |(at, _)| at);
    let end = end + exponent(&rest[..end], &rest[end..]);
    let (number, unit) = rest.split_at(end);
    let name = unit.trim_start();
    // "1.0-beta" is a version, and "5 km 300" has two numbers.
    let measures = || {
        name.starts_with(|c: char| c.is_alphabetic() || "$€£%°¢".contains(c))
            && name
                .char_indices()
                .all(|(at, c)| !digit(c) || name[..at].ends_with('^'))
    };
    let unit = match (currency, sign(name)) {
        ("", Some(sign)) => sign,
        // A program that prints "3 a" does not print "3a".
        ("", None) if measures() => String::from(if name.len() == 1 { unit } else { name }),
        (_, _) if !currency.is_empty() && unit.is_empty() => currency.to_owned(),
        // $42 USD, and in Mexico also $42 pesos.
        (_, Some(sign)) if sign == currency || currency == "$" && sign == "peso" => sign,
        // €3/kg, and "$42 in total"
        (_, None) if !currency.is_empty() && measures() => format!("{currency} {name}"),
        (_, None) if !currency.is_empty() && name.starts_with('/') => {
            sign(&format!("{currency}{name}"))?
        }
        _ if minus.is_empty() => return coins(text),
        _ => return None,
    };
    Amount::new(&format!("{minus}{number}"), &unit)
}

/// Units of one kind, and how many of the smallest one each of them has.
const KINDS: [&[(&str, i128)]; 7] = [
    &[
        ("s", 1),
        ("min", 60),
        ("h", 3_600),
        ("day", 86_400),
        ("week", 604_800),
    ],
    &[("month", 1), ("year", 12)],
    &[("mm", 1), ("cm", 10), ("m", 1_000), ("km", 1_000_000)],
    &[("inch", 1), ("ft", 12), ("mile", 63_360)],
    &[
        ("mg", 1),
        ("g", 1_000),
        ("kg", 1_000_000),
        ("t", 1_000_000_000),
    ],
    &[("oz", 1), ("lb", 16)],
    &[("ml", 1), ("cl", 10), ("l", 1_000)],
];

/// The kind of a unit and its size.
fn kind(sign: &str) -> Option<(usize, i128)> {
    KINDS.iter().enumerate().find_map(|(kind, units)| {
        let (_, size) = units.iter().find(|(unit, _)| *unit == sign)?;
        Some((kind, *size))
    })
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
        let (number, after) = rest.split_at(end.map_or(rest.len(), |(at, _)| at));
        let (name, next) = after.split_at(after.find(digit).unwrap_or(after.len()));
        let name = unended(name).trim_matches([' ', ',']);
        let joined = JOINS.iter().find_map(|word| name.strip_suffix(word));
        let name = joined.filter(|_| !next.is_empty()).unwrap_or(name);
        let unit = match found.last() {
            Some((_, last)) if name.is_empty() && last == "h" && number.len() == 2 => "min".into(),
            _ => sign(name.trim_end_matches([' ', ',']))?,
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
        let text = Some(text).filter(|text| !several(text)).map(fold)?;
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
    let fits = small && self::currency(unit) && unit != "¢" && coin == "¢";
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
