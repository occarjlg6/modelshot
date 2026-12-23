//! Units and their names. "85 min", "85 minutes" and "85 minutos" have the same
//! one.
use std::{
    borrow::Cow,
    cell::LazyCell,
    collections::{HashMap, HashSet},
    sync::OnceLock,
};

/// Signs of usual units and their other names in the six languages, in small
/// letters and without accents. A name with two meanings, such as pound, stands
/// at both.
const UNITS: [(&str, &str); 40] = [
    ("€", "eur, euro, euros"),
    (
        "$",
        "usd, us$, dollar, dollars, us dollar, us dollars, dolares, dollaro, \
         dollari",
    ),
    (
        "£",
        "gbp, pound, pounds, pound sterling, pounds sterling, libra, libras, \
         libra esterlina, libras esterlinas, livre sterling, livres sterling, \
         pfund, sterlina, sterline",
    ),
    ("r$", "brl, real, reais"),
    ("peso", "pesos, mxn"),
    (
        "¢",
        "ct, cent, cents, centimo, centimos, centavo, centavos, centime, \
         centimes, centesimo, centesimi",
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
        "days, dia, dias, jour, jours, tag, tage, tagen, giorno, giorni",
    ),
    (
        "week",
        "weeks, wk, wks, semana, semanas, semaine, semaines, woche, wochen, \
         settimana, settimane",
    ),
    (
        "month",
        "months, mes, meses, mois, monat, monate, monaten, mese, mesi",
    ),
    (
        "year",
        "years, yr, yrs, ans, annee, annees, jahr, jahre, jahren, ano, anos, \
         anno, anni",
    ),
    (
        "mm",
        "millimetre, millimetres, millimeter, millimeters, milimetro, \
         milimetros, millimetern, millimetro, millimetri",
    ),
    (
        "cm",
        "centimetre, centimetres, centimeter, centimeters, centimetro, \
         centimetros, zentimeter, zentimetern, centimetri",
    ),
    (
        "m",
        "metre, metres, meter, meters, metro, metros, metern, metri",
    ),
    (
        "km",
        "kms, kilometre, kilometres, kilometer, kilometers, kilometro, \
         kilometros, kilometern, quilometro, quilometros, chilometro, \
         chilometri",
    ),
    (
        "mile",
        "mi, miles, milla, millas, meile, meilen, milha, milhas, miglio, \
         miglia",
    ),
    (
        "ft",
        "foot, feet, pie, pies, pied, pieds, fuß, piede, piedi",
    ),
    (
        "inch",
        "inches, pulgada, pulgadas, zoll, pouce, pouces, polegada, polegadas, \
         pollice, pollici",
    ),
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
    (
        "lb",
        "lbs, pound, pounds, libra, libras, pfund, libbra, libbre",
    ),
    (
        "oz",
        "ounce, ounces, onza, onzas, onces, unze, unzen, onca, oncas, oncia",
    ),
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
        "dl",
        "decilitre, decilitres, deciliter, deciliters, decilitro, decilitros, \
         deziliter, dezilitern, decilitri",
    ),
    (
        "l",
        "litre, litres, liter, liters, litro, litros, litern, litri",
    ),
    (
        "gallon",
        "gal, gallons, galon, galones, gallone, gallonen, galao, galoes, \
         galloni",
    ),
    (
        "°",
        "deg, degree, degrees, grado, grados, degre, degres, grad, grau, \
         graus, gradi",
    ),
    // C and F are also the symbols of these.
    (
        "°c",
        "celsius, deg c, degrees c, degree celsius, degrees celsius, grados \
         celsius, grados \
         centigrados, degres celsius, grad celsius, graus celsius, gradi \
         celsius, coulomb, coulombs, culombio, culombios",
    ),
    (
        "°f",
        "fahrenheit, degree fahrenheit, degrees fahrenheit, grados fahrenheit, \
         degres fahrenheit, grad fahrenheit, graus fahrenheit, gradi \
         fahrenheit, farad, farads, faradio, faradios",
    ),
    ("km/h", "kmh, kph, stundenkilometer, chilometri orari"),
    ("mile/h", "mph"),
    ("m^2", "sqm, qm"),
    ("ft^2", "sqft"),
    ("cm^3", "cc, ccm"),
];

/// Units that are less usual. A question that has one beside a usual one, as in
/// "A 12 V battery lasts 5 hours", seldom asks for it.
const RARE: [(&str, &str); 44] = [
    ("yen", "¥, jpy, yenes, yens, iene, ienes"),
    ("yuan", "¥, cny, rmb, renminbi, yuans, yuanes"),
    (
        "rupee",
        "₹, inr, rupees, rupia, rupias, roupie, roupies, rupie, rupien",
    ),
    (
        "chf",
        "franc, francs, swiss franc, swiss francs, francos, francos suizos, \
         francs suisses, franken, schweizer franken, francos suicos, franchi, \
         franchi svizzeri",
    ),
    ("penny", "pence, peniques"),
    (
        "yd",
        "yds, yard, yards, yarda, yardas, jarda, jardas, iarda, iarde",
    ),
    (
        "light year",
        "light years, ano luz, anos luz, annee lumiere, annees lumiere, \
         lichtjahr, lichtjahre, lichtjahren, anno luce, anni luce",
    ),
    (
        "hectare",
        "hectares, hectarea, hectareas, hektar, ettaro, ettari",
    ),
    ("acre", "acres, acri"),
    ("tablespoon", "tablespoons, tbsp, tbsps"),
    ("teaspoon", "teaspoons, tsp, tsps"),
    ("kelvin", "kelvins"),
    ("mol", "mole, moles, mols, moli"),
    (
        "rad",
        "radian, radians, radianes, radiant, radianos, radianti",
    ),
    (
        "decibel",
        "decibels, db, decibelio, decibelios, dezibel, decibeis",
    ),
    ("lumen", "lumens, lm, lumenes"),
    ("lux", "lx"),
    ("pixel", "pixels, px, pixeles"),
    (
        "atm",
        "atmosphere, atmospheres, atmosfera, atmosferas, atmosphare, \
         atmospharen, atmosfere",
    ),
    ("millibar", "millibars, mbar, milibar, milibares"),
    (
        "newton metre",
        "newton metres, newton meter, newton meters, newton m, newtonmeter, \
         newtonmetern, newton metro, newtons metro, newtons metres, \
         newtonmetro, newtonmetri",
    ),
    (
        "ppm",
        "parts per million, partes por millon, parties par million, partes por \
         milhao, parti per milione",
    ),
    (
        "frame/s",
        "fps, frames per second, fotogramas por segundo, cuadros por segundo, \
         images par seconde, bilder pro sekunde, quadros por segundo, \
         fotogrammi al secondo",
    ),
    (
        "beat/min",
        "bpm, beats per minute, latidos por minuto, pulsaciones por minuto, \
         battements par minute, schlage pro minute, batimentos por minuto, \
         battiti al minuto",
    ),
    (
        "turn/min",
        "rpm, revolutions per minute, rotations per minute, revoluciones por \
         minuto, tours par minute, umdrehungen pro minute, rotacoes por \
         minuto, giri al minuto",
    ),
    (
        "dot/inch",
        "dpi, ppp, dots per inch, puntos por pulgada, points par pouce, punkte \
         pro zoll, pontos por polegada, punti per pollice",
    ),
    ("microgram", "mcg"),
    (
        "dm",
        "decimetre, decimetres, decimeter, decimeters, decimetro, decimetros, \
         dezimeter, dezimetern, decimetri",
    ),
    ("bar", "bars, bares"),
    ("kiloohm", "kilohm, kilohms, kilohmio, kilohmios"),
    ("megaohm", "megohm, megohms, megohmio, megohmios"),
    (
        "kilocalorie",
        "calorie, calories, caloria, calorias, kalorie, kalorien",
    ),
    ("kilobit", "kbit"),
    ("megabit", "mbit"),
    ("gigabit", "gbit"),
    ("kilobit/s", "kbps"),
    ("megabit/s", "mbps"),
    ("gigabit/s", "gbps"),
    ("kibibyte", "kibibytes, kib"),
    ("mebibyte", "mebibytes, mib"),
    ("gibibyte", "gibibytes, gib"),
    ("tebibyte", "tebibytes, tib"),
    (
        "person",
        "people, persons, inhabitants, residents, persona, personas, \
         habitantes, personne, personnes, habitants, personen, menschen, \
         einwohner, pessoa, pessoas, persone, abitanti",
    ),
    // A figure without a scale has square units.
    (
        "unit",
        "units, unidad, unidades, unite, unites, einheit, einheiten, unidade, \
         unita",
    ),
];

/// Units that take prefixes: their symbol, the prefixes and their names. The
/// first name is the sign of the unit, unless a table above has it.
const SCALED: [(&str, &str, &str); 19] = [
    ("W", "GMkm", "watt, watts, vatio, vatios"),
    ("V", "Mkmμ", "volt, volts, voltio, voltios"),
    ("A", "kmμ", "ampere, amperes, amp, amps, amperio, amperios"),
    ("Ω", "GMkm", "ohm, ohms, ohmio, ohmios"),
    ("Hz", "TGMkm", "hertz, hercio, hercios"),
    ("N", "km", "newton, newtons"),
    ("Pa", "GMkhm", "pascal, pascals, pascales, pascais"),
    ("J", "GMkm", "joule, joules, julios"),
    (
        "Wh",
        "TGMk",
        "watt hour, watt hours, watthour, watthours, vatio hora, vatios hora, \
         wattheure, wattheures, watt heure, watt heures, watts heure, watts \
         heures, wattstunde, wattstunden, watt hora, watts hora, watthora, \
         wattora, wattore",
    ),
    (
        "Ah",
        "m",
        "ampere hour, ampere hours, amp hour, amp hours, amperio hora, \
         amperios hora, ampere heure, amperes heures, ampereheure, \
         ampereheures, amperestunde, amperestunden, ampere hora, amperes hora, \
         amperora",
    ),
    (
        "eV",
        "TGMkm",
        "electronvolt, electronvolts, electron volt, electron volts, \
         elektronenvolt",
    ),
    (
        "cal",
        "k",
        "calorie, calories, caloria, calorias, kalorie, kalorien",
    ),
    ("F", "mμn", "farad, farads, faradio, faradios"),
    ("C", "mμn", "coulomb, coulombs, culombio, culombios"),
    ("B", "TGMk", "byte, bytes, octet, octets"),
    ("b", "TGMk", "bit, bits"),
    (
        "s",
        "mμn",
        "second, seconds, segundo, segundos, ssegundo, ssegundos, seconde, \
         secondes, sekunde, sekunden, secondo, secondi",
    ),
    (
        "m",
        "μn",
        "metre, metres, meter, meters, metro, metros, metern, metri",
    ),
    (
        "g",
        "μ",
        "gram, grams, gramo, gramos, gramme, grammes, gramm, grama, gramas, \
         grammo, grammi",
    ),
];

/// Prefixes, their names and the power of ten that each one stands for. No
/// prefix has 9, so that all of them are whole numbers.
const PREFIXES: [(&str, &str, u32); 9] = [
    ("", "", 9),
    ("T", "tera", 21),
    ("G", "giga", 18),
    ("M", "mega", 15),
    ("k", "kilo, quilo, chilo", 12),
    ("h", "hecto, hekto, etto", 11),
    ("m", "milli, mili", 6),
    ("μ", "micro, mikro", 3),
    ("n", "nano", 0),
];
const ONE: i128 = 1_000_000_000;

/// Units of one kind, and how many of the same small part each of them has.
/// Those with a prefix come from the tables above. A megabyte has 1000 or 1024
/// kilobytes, so data have no sizes.
const KINDS: [&[(&str, i128)]; 11] = [
    &[
        ("s", ONE),
        ("min", 60 * ONE),
        ("h", 3_600 * ONE),
        ("day", 86_400 * ONE),
        ("week", 604_800 * ONE),
    ],
    &[("month", 1), ("year", 12)],
    &[
        ("mm", ONE / 1_000),
        ("cm", ONE / 100),
        ("dm", ONE / 10),
        ("m", ONE),
        ("km", ONE * 1_000),
    ],
    &[("inch", 1), ("ft", 12), ("yd", 36), ("mile", 63_360)],
    &[
        ("mm^2", 1),
        ("cm^2", 100),
        ("dm^2", 10_000),
        ("m^2", 1_000_000),
        ("hectare", 10_000_000_000),
        ("km^2", 1_000_000_000_000),
    ],
    &[
        ("ml", 1),
        ("cm^3", 1),
        ("cl", 10),
        ("dl", 100),
        ("l", 1_000),
        ("dm^3", 1_000),
        ("m^3", 1_000_000),
    ],
    &[
        ("mg", ONE / 1_000),
        ("g", ONE),
        ("kg", ONE * 1_000),
        ("t", ONE * 1_000_000),
    ],
    &[("oz", 1), ("lb", 16)],
    &[("joule", ONE), ("watt hour", 3_600 * ONE)],
    &[("calorie", ONE)],
    &[
        ("pascal", ONE),
        ("millibar", 100 * ONE),
        ("bar", 100_000 * ONE),
    ],
];

/// Symbols beside those of `SCALED` whose capital letters count.
const EXACT: [(&str, &str); 4] = [
    ("KB", "kilobyte"),
    ("Kb", "kilobit"),
    ("MBps", "megabyte/s"),
    ("Nm", "newton metre"),
];

/// Symbols that are also other words or letters of options. They count after a
/// number, and in a question also where it asks for a unit, as in "in W?". The
/// ones with a list need one of its words there, because "in A" can be a place.
const LETTERS: [(&str, &str, &[&str]); 15] = [
    ("W", "watt", &[]),
    ("V", "volt", &[]),
    ("N", "newton", &[]),
    ("J", "joule", &[]),
    ("K", "kelvin", &[]),
    ("ha", "hectare", &[]),
    // The octets of French.
    ("ko", "kilobyte", &[]),
    ("Ko", "kilobyte", &[]),
    ("Mo", "megabyte", &[]),
    ("Go", "gigabyte", &[]),
    ("To", "terabyte", &[]),
    ("B", "byte", &["size", "byte"]),
    (
        "A",
        "ampere",
        &[
            "current", "corrient", "courant", "corrent", "strom", "ampere", "volt", "ohm",
        ],
    ),
    ("C", "°c", &["temperat", "°", "celsius", "fahrenheit"]),
    ("F", "°f", &["temperat", "°", "celsius", "fahrenheit"]),
];

/// Short names that are also other words, as "in" and the Spanish "ha", or that
/// have many meanings. They count behind the number of an answer.
const SHORT: [(&str, &str); 23] = [
    ("a", "ampere"),
    ("ac", "acre"),
    ("ah", "ampere hour"),
    ("b", "bit"),
    ("c", "°c"),
    ("d", "day"),
    ("f", "°f"),
    ("go", "gigabyte"),
    ("ha", "hectare"),
    ("in", "inch"),
    ("j", "joule"),
    ("julio", "joule"),
    ("k", "kelvin"),
    ("ma", "milliampere"),
    ("mo", "month|megabyte"),
    ("n", "newton"),
    ("p", "penny"),
    ("pa", "pascal"),
    ("rs", "rupee"),
    ("to", "terabyte"),
    ("us", "microsecond"),
    ("v", "volt"),
    ("w", "watt"),
];

/// Units of length. Their squares and cubes are units, too.
const LENGTHS: [&str; 10] = [
    "mm", "cm", "dm", "m", "km", "mile", "ft", "inch", "yd", "unit",
];

/// What makes a square or a cube of the name of a length before it, as in
/// "metros cuadrados". A second has a square, too.
const POWERS: [(&str, &str); 32] = [
    ("^2", "^2"),
    ("2", "^2"),
    (" squared", "^2"),
    (" cuadrado", "^2"),
    (" cuadrados", "^2"),
    (" cuadradas", "^2"),
    (" al cuadrado", "^2"),
    (" carre", "^2"),
    (" carres", "^2"),
    (" carree", "^2"),
    (" carrees", "^2"),
    (" au carre", "^2"),
    (" zum quadrat", "^2"),
    (" quadrado", "^2"),
    (" quadrados", "^2"),
    (" quadradas", "^2"),
    (" ao quadrado", "^2"),
    (" quadrato", "^2"),
    (" quadrati", "^2"),
    (" quadrate", "^2"),
    (" al quadrato", "^2"),
    ("^3", "^3"),
    ("3", "^3"),
    (" cubed", "^3"),
    (" cubico", "^3"),
    (" cubicos", "^3"),
    (" cubicas", "^3"),
    (" cube", "^3"),
    (" cubes", "^3"),
    (" cubiques", "^3"),
    (" cubo", "^3"),
    (" cubi", "^3"),
];

/// Every name of a unit, ready to look it up. One with several meanings has all
/// of them with a bar between, as "£|lb" for pound.
#[derive(Default)]
struct Names {
    /// In small letters and without accents, and each sign itself.
    known: HashMap<String, String>,
    /// The first words of all these names.
    starts: HashSet<String>,
    /// Symbols with their capital letters.
    exact: HashMap<String, String>,
    /// The kind of a unit and its size.
    kinds: HashMap<String, (usize, i128)>,
}

impl Names {
    fn all() -> &'static Self {
        static ALL: OnceLock<Names> = OnceLock::new();
        ALL.get_or_init(|| {
            let mut all = Self::default();
            for (sign, names) in UNITS.iter().chain(&RARE) {
                let names = names.split(", ").chain([*sign]);
                names.for_each(|name| all.add(name.to_owned(), sign));
            }
            for (kind, units) in KINDS.iter().enumerate() {
                let units = units.iter().map(|(sign, size)| (sign, (kind, *size)));
                all.kinds
                    .extend(units.map(|(sign, kind)| (sign.to_string(), kind)));
            }
            for (at, unit) in SCALED.iter().enumerate() {
                all.scale(KINDS.len() + at, *unit);
            }
            // C and F are symbols of these, too.
            for (sign, unit) in [("°c", "coulomb"), ("°f", "farad")] {
                all.kinds.insert(sign.to_owned(), all.kinds[unit]);
            }
            let exact = EXACT
                .iter()
                .map(|(symbol, sign)| (symbol.to_string(), sign.to_string()));
            all.exact.extend(exact);
            let prefixes = PREFIXES.iter().flat_map(|(_, names, _)| names.split(", "));
            let words = all.known.keys().map(|name| start(name));
            let words = words.chain(prefixes).chain(["square", "sq", "cubic"]);
            all.starts = words.map(str::to_owned).collect();
            all
        })
    }

    fn add(&mut self, name: String, sign: &str) {
        let known = self.known.entry(name).or_default();
        if !known.split('|').any(|one| one == sign) {
            known.push_str(if known.is_empty() { "" } else { "|" });
            known.push_str(sign);
        }
    }

    /// A unit with each of its prefixes.
    fn scale(&mut self, kind: usize, (symbol, prefixes, names): (&str, &str, &str)) {
        let base = names.split(", ").next().unwrap_or_default();
        // Seconds, metres and grams have a sign and a kind already.
        let own = self.kinds.get(symbol).or_else(|| self.kinds.get(base));
        let (kind, one) = own.copied().unwrap_or((kind, ONE));
        for (prefix, before, power) in PREFIXES {
            if !prefixes.contains(prefix) || prefix.is_empty() && self.known.contains_key(symbol) {
                continue;
            }
            let sign = before.split(", ").next().unwrap_or_default().to_owned() + base;
            for before in before.split(", ") {
                let names = names.split(", ").map(|name| before.to_owned() + name);
                names.for_each(|name| self.add(name, &sign));
            }
            let symbol = prefix.to_owned() + symbol;
            let small = symbol.to_lowercase();
            // "Ms" is a title, and NC and EV are no units.
            let cased = small == "ms" || symbol.ends_with(['F', 'C', 'N']) || small.ends_with("ev");
            let exact = cased || symbol != small;
            if symbol.chars().count() > 1 && !cased && short(&small).is_none() {
                self.add(small, &sign);
            }
            if !symbol.ends_with(['B', 'b']) {
                let size = one / ONE * 10_i128.pow(power);
                self.kinds.insert(sign.clone(), (kind, size));
            }
            // Single letters are in a table of their own, and "kb" can also be
            // a kilobyte.
            if exact && symbol.len() > 1 {
                self.exact.insert(symbol, sign);
            }
        }
    }
}

/// The letters at the start of a name.
fn start(name: &str) -> &str {
    let end = name.find(|c: char| !c.is_alphabetic());
    &name[..end.unwrap_or(name.len())]
}

/// Whether a text can begin with the name of a unit. This is a quick answer for
/// all the other words of a question.
pub(super) fn begins(text: &str) -> bool {
    let word = plain(start(text));
    let joined = || {
        ["quadrat", "kubik"]
            .iter()
            .any(|first| word.starts_with(first))
    };
    Names::all().starts.contains(&*word) || joined()
}

/// A name without its accents, as "kilometros" for "kilómetros".
pub(super) fn plain(name: &str) -> Cow<'_, str> {
    if name.is_ascii() {
        return name.into();
    }
    let letter = |c: char| match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ñ' => 'n',
        'ç' => 'c',
        _ => c,
    };
    name.chars().map(letter).collect()
}

/// The sign of a unit that has a name or a sign of its own.
fn known(name: &str) -> Option<&'static str> {
    let find = |name: &str| Names::all().known.get(name).map(String::as_str);
    let name = &*plain(name);
    let joined = || {
        // "kilowatt-hours" and "kilo-octets"
        name.contains('-').then(|| {
            let words = find(&name.replace('-', " "));
            words.or_else(|| find(&name.replace('-', "")))
        })
    };
    find(name).or_else(|| joined()?)
}

/// The unit of a short name behind a number.
fn short(name: &str) -> Option<&'static str> {
    let unit = SHORT.iter().find(|(known, _)| *known == name);
    unit.map(|(_, sign)| *sign)
}

/// The same for a single letter, which a program can also print. "3 a" is not
/// "3a" then, so only its number and another name tell what it is.
pub(super) fn letter(unit: &str) -> Option<&'static str> {
    let unit = unit.trim();
    short(unit).filter(|_| unit.len() == 1)
}

/// The square or the cube of a length, as in "square metres" and m2.
fn power(name: &str) -> Option<String> {
    const BEFORE: [(&str, &str); 6] = [
        ("square ", "^2"),
        ("sq ", "^2"),
        ("sq. ", "^2"),
        ("quadrat", "^2"),
        ("cubic ", "^3"),
        ("kubik", "^3"),
    ];
    let name = plain(name);
    let of = |length: &str, power: &str| {
        let sign = known(length).filter(|sign| LENGTHS.contains(sign) || *sign == "s")?;
        Some(format!("{sign}{power}"))
    };
    let first = BEFORE.iter();
    let first = first.filter_map(|(word, power)| of(name.strip_prefix(word)?, power));
    let last = POWERS.iter();
    let last = last.filter_map(|(word, power)| of(name.strip_suffix(word)?, power));
    first.chain(last).next()
}

/// Words between two units, as in "kilometres per hour". The other ones also
/// stand between two things of a question, as in "She earns 9 € an hour".
const PER: [&str; 4] = ["per", "por", "par", "pro"];
pub(super) const EACH: [&str; 27] = [
    "per", "por", "par", "pro", "a", "an", "each", "every", "al", "el", "la", "cada", "le", "l",
    "au", "chaque", "je", "der", "die", "das", "jede", "jeden", "o", "ao", "il", "ogni", "all",
];

/// The sign of a unit from any of its names in small letters, such as km/h for
/// "kilometres per hour".
pub(super) fn sign(name: &str) -> Option<String> {
    ratio(name, &PER)
}

/// The same behind the number of an answer, where "2 € el kilo" is a price and
/// "5 in" is a length.
pub(super) fn behind(name: &str) -> Option<String> {
    let word = || short(name).filter(|_| name.len() > 1);
    ratio(name, &EACH).or_else(|| word().map(str::to_owned))
}

fn ratio(name: &str, words: &[&str]) -> Option<String> {
    // Longer than any name.
    const LONG: usize = 64;
    if name.len() > LONG || !begins(name) {
        return None;
    }
    let one = |name: &str| known(name).map(str::to_owned).or_else(|| power(name));
    let two = |above: &str, below: &str| {
        let (above, below) = (one(above)?, one(below)?);
        let below = |above| {
            below
                .split('|')
                .map(move |below| format!("{above}/{below}"))
        };
        Some(
            above
                .split('|')
                .flat_map(below)
                .collect::<Vec<_>>()
                .join("|"),
        )
    };
    let per = || {
        let mut spaces = name.match_indices(' ');
        spaces.find_map(|(at, _)| {
            let (above, below) = (&name[..at], &name[at + 1..]);
            // "km à l'heure" and "€ all'ora" have lost their sign.
            let joined = ["à l", "de l", "all", "l"].iter();
            let mut joined = joined.filter_map(|word| below.strip_prefix(word));
            let named = below
                .split_once(' ')
                .filter(|(word, _)| words.contains(word));
            let named = named.and_then(|(_, below)| two(above, below));
            named.or_else(|| joined.find_map(|below| two(above, below)))
        })
    };
    one(name).or_else(|| match name.split_once('/') {
        // "60 €/an"
        Some((above, "an")) => two(above, "ans"),
        Some((above, below)) => two(above, below),
        None => per(),
    })
}

/// Whether two units can be the same one, as pound and £ can.
pub(super) fn alike(one: &str, other: &str) -> bool {
    // "3/4 cup" and "0.75 cups"
    let plural = |one: &str, other: &str| {
        one.len() > 3 && one.strip_suffix('s').is_some_and(|one| one == other)
    };
    if one == other || plural(one, other) || plural(other, one) {
        return true;
    }
    let (one, other) = match (letter(one), letter(other)) {
        (Some(_), Some(_)) => return false,
        (first, last) => (first.unwrap_or(one), last.unwrap_or(other)),
    };
    let mut signs = one.split('|');
    signs.any(|sign| other.split('|').any(|other| other == sign))
}

/// Whether a unit measures a length, an area or a volume.
pub(super) fn spatial(sign: &str) -> bool {
    LENGTHS.contains(&sign.split('^').next().unwrap_or_default())
}

/// Whether a unit is a currency. A pound can be one.
pub(super) fn currency(sign: &str) -> bool {
    const ALL: [&str; 11] = [
        "€", "$", "£", "r$", "peso", "¢", "yen", "yuan", "rupee", "chf", "penny",
    ];
    sign.split('|').any(|sign| ALL.contains(&sign))
}

/// Units of two systems that measure the same.
const SYSTEMS: [[&str; 2]; 4] = [
    ["mm cm dm m km", "inch ft yd mile"],
    ["mg g kg t", "oz lb"],
    ["ml cl dl l", "gallon"],
    ["°c", "°f"],
];

/// Whether a unit contradicts one that the question uses, because it measures
/// the same: miles and metres after kilometres, and $ after €.
pub(super) fn rivals(used: &str, sign: &str) -> bool {
    // Areas and volumes have the units of their lengths.
    let length = |sign| str::split(sign, '^').next().unwrap_or_default();
    let (first, last) = (length(used), length(sign));
    let has = |units: &str, sign: &str| units.split(' ').any(|unit| unit == sign);
    let systems =
        |[a, b]: &[&str; 2]| has(a, first) && has(b, last) || has(a, last) && has(b, first);
    // Prices in cents have totals in dollars.
    let money = currency(used) && currency(sign) && !["¢", "penny"].contains(&used);
    let data = |unit: &str| used.ends_with(unit) && sign.ends_with(unit);
    let sizes = kind(first).zip(kind(last));
    let sizes = sizes.is_some_and(|(one, other)| one.0 == other.0 && one.1 != other.1);
    let same = SYSTEMS.iter().any(systems) || sizes || money || data("byte") || data("bit");
    first != last && same
}

/// Whether a unit is one that questions often ask for without its name.
pub(super) fn usual(sign: &str) -> bool {
    let first = sign.split(['|', '/', '^']).next();
    UNITS.iter().any(|(sign, _)| Some(*sign) == first)
}

/// The kind of a unit and its size.
pub(super) fn kind(sign: &str) -> Option<(usize, i128)> {
    let kinds = &Names::all().kinds;
    sign.split('|').find_map(|sign| kinds.get(sign)).copied()
}

/// Whether a text ends with a number of its own, as "A 12 V" does before its V
/// and "10^6 V", too. The 2 of 0x2F and of m^2 is none.
fn numbered(before: &str) -> bool {
    let digit = |c: char| c.is_ascii_digit();
    let text = before.trim_end_matches(' ');
    let rest = text.trim_end_matches(|c: char| digit(c) || ".,'".contains(c));
    let own = match rest.strip_suffix('^') {
        Some(base) => base.ends_with(digit),
        None => !rest.ends_with(char::is_alphabetic),
    };
    own && text.ends_with(digit)
}

/// Whether a word is one of these symbols.
pub(super) fn symbol(word: &str) -> bool {
    LETTERS.iter().any(|(symbol, ..)| *symbol == word)
}

/// Whether a question asks for the letter after this text as a unit. After "in"
/// it can also be a place, so some letters need a word that says what they
/// measure. "Convert 5 kW to W." says enough, unlike "40 minutes to B and".
fn asked(before: &str, letter: &str, ends: bool, measures: impl Fn() -> bool) -> bool {
    // Enough for "Convert 5 kW to", also in a text without spaces.
    const NEAR: usize = 40;
    let from = before.ceil_char_boundary(before.len().saturating_sub(NEAR));
    let near = before[from..].trim_end_matches(' ').to_lowercase();
    let mut words = near.rsplit([' ', '(', '\n', '¿']);
    match words.next() {
        _ if before.ends_with(['(', '/']) => measures(),
        Some("in" | "en" | "em") => measures(),
        Some("many" | "cuántos" | "cuantos" | "quantos" | "quanti" | "viele") => measures(),
        Some("of" | "de") => {
            let counts = ["number", "combien", "nombre", "número"];
            words.next().is_some_and(|word| counts.contains(&word)) && measures()
        }
        Some("to" | "a" | "para") if ends => {
            let digit = |c: char| c.is_ascii_digit();
            words.take(2).any(|word| word.contains(digit))
                || ["C", "F"].contains(&letter) && measures()
        }
        _ => false,
    }
}

/// The units whose letter can be anything else, because the question in small
/// letters has none of its words. The answer "4 A" can be a room.
pub(super) fn unsure(question: &str) -> Vec<&'static str> {
    let text = plain(question);
    let units = LETTERS.iter().filter(|(.., words)| {
        let said = words.iter().any(|word| text.contains(word));
        !words.is_empty() && !said
    });
    units.map(|(_, sign, _)| *sign).collect()
}

/// A text with names in place of the symbols of units whose capital letters
/// count, because to compare it loses them. "5 MW" is not 5 mW.
pub(super) fn spelled(text: &str) -> String {
    let text = text.replace('µ', "μ").replace(" · ", "·");
    let text = text.replace("N·m", "Nm");
    // To look for these again at each letter would take too long.
    let options = LazyCell::new(|| text.contains("(A)"));
    let measures = LazyCell::new(|| {
        let text = text.to_lowercase();
        let text = plain(&text);
        LETTERS.map(|(.., words)| words.is_empty() || words.iter().any(|word| text.contains(word)))
    });
    let mut out = String::with_capacity(text.len());
    let mut open = 0_usize;
    let mut start = 0;
    while let Some(at) = text[start..].find(char::is_alphabetic) {
        let (before, word) = text.split_at(start + at);
        for c in before[start..].chars() {
            open = match c {
                '(' => open + 1,
                ')' => open.saturating_sub(1),
                '\n' => 0,
                _ => open,
            };
        }
        let end = word.find(|c: char| !c.is_alphabetic());
        let (word, after) = word.split_at(end.unwrap_or(word.len()));
        let letter = || {
            let at = LETTERS.iter().position(|(letter, ..)| *letter == word)?;
            // "in W?" and "in W of a heater", and not "in N America" or "in C++"
            let next = after.trim_start_matches(' ');
            let small = after.len() > next.len() && next.starts_with(char::is_lowercase);
            let ends = next.is_empty() || next.starts_with(|c| "?.,;:!)(=/\n".contains(c));
            // "(A)" and the B in "5 B) 6" are options, and "3 A's" are letters.
            let option = after.starts_with(')') && (open == 0 || *options);
            let other = option || after.starts_with('\'');
            let asked = || (ends || small) && asked(before, word, ends, || measures[at]);
            (!other && (numbered(before) || asked())).then(|| LETTERS[at].1)
        };
        let exact = Names::all().exact.get(word).map(String::as_str);
        out.push_str(&before[start..]);
        out.push_str(exact.or_else(letter).unwrap_or(word));
        start = text.len() - after.len();
    }
    out + &text[start..]
}
