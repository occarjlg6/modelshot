//! Dates and times of day. "March 15, 2024", "15 de marzo de 2024" and
//! 2024-03-15 are one date, and "9:40 PM" is 21:40.
use super::{trim::ordinal, units::plain};

/// The names of the months in the six languages, without accents.
const MONTHS: [&str; 12] = [
    "january jan enero ene janvier janv januar janeiro gennaio gen",
    "february feb febrero fevrier fevr februar fevereiro fev febbraio",
    "march mar marzo mars marz mrz marco",
    "april apr abril abr avril avr aprile",
    "may mayo mai maio maggio mag",
    "june jun junio juin juni junho giugno giu",
    "july jul julio juillet juil juli julho luglio lug",
    "august aug agosto ago aout",
    "september sep sept septiembre setiembre septembre setembro set settembre",
    "october oct octubre octobre oktober okt outubro out ottobre ott",
    "november nov noviembre novembre novembro",
    "december dec diciembre dic decembre dezember dez dezembro dicembre",
];

/// The names of the days of the week, from Monday on.
const DAYS: [&str; 7] = [
    "monday mon lunes lundi montag segunda segunda-feira lunedi",
    "tuesday tue tues martes mardi dienstag terca terca-feira martedi",
    "wednesday wed miercoles mercredi mittwoch quarta quarta-feira mercoledi",
    "thursday thu thurs jueves jeudi donnerstag quinta quinta-feira giovedi",
    "friday fri viernes vendredi freitag sexta sexta-feira venerdi",
    "saturday sat sabado samedi samstag sonnabend sabato",
    "sunday sun domingo dimanche sonntag domenica",
];

/// Words between the parts of a date, as in "Monday the 15th of March".
const BETWEEN: [&str; 14] = [
    "the", "of", "de", "del", "le", "el", "il", "der", "den", "dem", "am", "dia", "day", "year",
];

/// What stands before noon and after it. After these words an hour is one of the
/// first eleven, because "12 de la mañana" is noon in some countries.
const BEFORE_NOON: [&str; 11] = [
    "in the morning",
    "de la manana",
    "de la madrugada",
    "du matin",
    "morgens",
    "vormittags",
    "da manha",
    "da madrugada",
    "di mattina",
    "del mattino",
    "della mattina",
];
const AFTER_NOON: [&str; 14] = [
    "in the afternoon",
    "in the evening",
    "de la tarde",
    "de la noche",
    "de lapres-midi",
    "du soir",
    "nachmittags",
    "abends",
    "da tarde",
    "da noite",
    "del pomeriggio",
    "di pomeriggio",
    "di sera",
    "della sera",
];

/// What a question says about the dates and the times in its answer.
#[derive(Default)]
pub(super) struct Moment {
    /// Its years.
    years: Vec<u32>,
    /// Whether its times have AM or PM. A time without them says too little then.
    halves: bool,
    /// Whether it asks for a time of day. "9 h 40" can also be a duration.
    time: bool,
    /// Whether it asks for a form, as in "Use HH:MM".
    form: bool,
}

impl Moment {
    /// From the text of a question in small letters.
    pub(super) fn new(question: &str) -> Self {
        const FORMS: [&str; 22] = [
            "hh:mm",
            "h:mm",
            "hh.mm",
            "yyyy",
            "aaaa",
            "jjjj",
            "yy-mm",
            "dd/mm",
            "mm/dd",
            "dd.mm",
            "tt.mm",
            "jj/mm",
            "gg/mm",
            "iso 8601",
            "iso format",
            "24-hour",
            "12-hour",
            "24 hour",
            "12 hour",
            "de 24 horas",
            "24-stunden",
            "24 heures",
        ];
        const TIMES: [&str; 12] = [
            "what time",
            "when",
            "que hora",
            "cuando",
            "quelle heure",
            "quand",
            "wie viel uhr",
            "wieviel uhr",
            "wann",
            "que horas",
            "quando",
            "che ora",
        ];
        let text = plain(question);
        let has = |words: &[&str]| words.iter().any(|word| text.contains(word));
        let digit = |c: char| c.is_ascii_digit();
        let numbers = text.split(|c: char| !digit(c));
        let years = numbers.filter(|number| number.len() == 4);
        let mut years: Vec<u32> = years.filter_map(|number| number.parse().ok()).collect();
        years.sort_unstable();
        years.dedup();
        // "um 9:40 am Montag" is German.
        let halves = !text.contains(" uhr") && {
            let half = |(at, mark): (usize, &str)| {
                let before = text[..at].trim_end();
                let after = &text[at + mark.len()..];
                before.ends_with(digit) && !after.starts_with(char::is_alphanumeric)
            };
            let marks = ["am", "pm", "a.m", "p.m", "a. m", "p. m"];
            let mut marks = marks.iter().flat_map(|mark| text.match_indices(mark));
            marks.any(half)
        };
        Self {
            years,
            halves,
            time: has(&TIMES),
            form: has(&FORMS),
        }
    }
}

/// How a date is written.
#[derive(Clone, Copy, PartialEq)]
enum Style {
    /// With the name of the month.
    Named,
    /// 2024-03-15
    Year,
    /// 15.3.2024 and 15/3/2024
    Day,
}

pub(super) struct Date {
    year: Option<u32>,
    month: u32,
    day: Option<u32>,
    /// 0 for Monday.
    weekday: Option<u32>,
    style: Style,
}

/// The place of a name in one of the lists above, from 0 on.
fn place(lists: &[&str], name: &str) -> Option<u32> {
    let has = |list: &&str| list.split(' ').any(|known| known == name);
    lists.iter().position(has)?.try_into().ok()
}

/// Whether a point between two texts belongs to a date, as in "15. April". It
/// ends no sentence.
pub(super) fn dated(before: &str, after: &str) -> bool {
    if !before.ends_with(|c: char| c.is_ascii_digit()) {
        return false;
    }
    let after = after.trim_start();
    let end = after.find(|c: char| !c.is_alphabetic());
    place(
        &MONTHS,
        &plain(&after[..end.unwrap_or(after.len())].to_lowercase()),
    )
    .is_some()
}

/// The digits that a text consists of, and how many.
fn digits(text: &str) -> Option<(u32, usize)> {
    let short = (1..5).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_digit());
    Some((text.parse().ok().filter(|_| short)?, text.len()))
}

impl Date {
    /// A date of digits only, as 2024-03-15, 15.3.2024 and 15/3/2024. Nobody can
    /// tell which month 5/3/2024 has.
    fn plain(text: &str) -> Option<Self> {
        let sign = text
            .find(['-', '/', '.'])
            .and_then(|at| text.get(at..=at))?;
        let groups: Vec<_> = text.split(sign).map(digits).collect::<Option<_>>()?;
        let (year, month, day, style) = match groups[..] {
            [(year, 4), (month, 1 | 2), (day, 1 | 2)] => (year, month, Some(day), Style::Year),
            [(day, 1 | 2), (month, 1 | 2), (year, 4)] if sign == "." => {
                (year, month, Some(day), Style::Day)
            }
            [(day, 1 | 2), (month, 1 | 2), (year, 4)] if day > 12 || day == month => {
                (year, month, Some(day), Style::Day)
            }
            [(month, 1 | 2), (day, 1 | 2), (year, 4)] if day > 12 => {
                (year, month, Some(day), Style::Day)
            }
            [(year, 4), (month, 2)] if sign == "-" => (year, month, None, Style::Year),
            [(month, 1 | 2), (year, 4)] if sign == "/" => (year, month, None, Style::Day),
            _ => return None,
        };
        Some(Self {
            year: Some(year),
            month,
            day,
            weekday: None,
            style,
        })
    }

    /// From a text in small letters and without accents.
    fn read(text: &str) -> Option<Self> {
        let mut found: Option<Self> = None;
        let (mut month, mut day, mut year, mut weekday) = (None, None, None, None);
        let words = text
            .split([' ', ','])
            .map(|word| word.trim_end_matches('.'));
        for word in words.filter(|word| !word.is_empty() && !BETWEEN.contains(word)) {
            let before = match place(&DAYS, word) {
                Some(name) => weekday.replace(name),
                None if word.contains(['-', '/', '.']) && found.is_none() => {
                    // "15-Mar-2024"
                    let named = || Self::read(&word.replace(['-', '/', '.'], " "));
                    let some = word.contains(char::is_alphabetic).then(named);
                    found = Some(some.unwrap_or_else(|| Self::plain(word))?);
                    None
                }
                None => match (digits(ordinal(word).unwrap_or(word)), place(&MONTHS, word)) {
                    (Some((number, 1 | 2)), _) => day.replace(number),
                    (Some((number, 4)), _) => year.replace(number),
                    (None, Some(name)) => month.replace(name + 1),
                    // "d'octobre" has lost its sign.
                    (None, None) => month.replace(place(&MONTHS, word.strip_prefix('d')?)? + 1),
                    _ => return None,
                },
            };
            if before.is_some() {
                return None;
            }
        }
        let date = match (found, month) {
            (Some(date), None) if day.or(year).is_none() => Self { weekday, ..date },
            (None, Some(month)) if day.or(year).is_some() => Self {
                year,
                month,
                day,
                weekday,
                style: Style::Named,
            },
            _ => return None,
        };
        date.exists().then_some(date)
    }

    fn exists(&self) -> bool {
        let leap = |year: u32| {
            let century = year.is_multiple_of(100) && !year.is_multiple_of(400);
            year.is_multiple_of(4) && !century
        };
        let days = match self.month {
            2 if self.year.is_none_or(leap) => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            1..=12 => 31,
            _ => return false,
        };
        let year = self.year.is_none_or(|year| year > 0);
        year && self.day.is_none_or(|day| (1..=days).contains(&day))
    }

    /// The day of the week, from 0 for Monday on.
    fn weekday(year: u32, month: u32, day: u32) -> u32 {
        // Sunday is 0 in this way to count, which begins the year in March.
        const SHIFTS: [u32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
        let year = if month < 3 { year - 1 } else { year };
        let shift = SHIFTS[month as usize - 1];
        (year + year / 4 - year / 100 + year / 400 + shift + day + 6) % 7
    }

    /// Whether a reply means the date of the reference. The year can be missing
    /// if the question has no other one. A reply can add the year and the day of
    /// the week if they are right.
    fn is(&self, reference: &Self, question: &Moment) -> bool {
        let known = &question.years;
        let years = match (self.year, reference.year) {
            (Some(year), Some(other)) => year == other,
            (Some(year), None) => known.is_empty() || known.contains(&year),
            (None, Some(year)) => *known == [year],
            (None, None) => true,
        };
        let weekdays = match (self.weekday, reference.weekday) {
            (Some(day), None) => {
                let year = self.year.or(reference.year);
                let year = year.or(known.first().copied().filter(|_| known.len() == 1));
                let right = year.zip(self.day);
                right.is_some_and(|(year, date)| Self::weekday(year, self.month, date) == day)
            }
            (day, other) => day == other,
        };
        let forms = !question.form || self.style == reference.style;
        let days = (self.month, self.day) == (reference.month, reference.day);
        days && years && weekdays && forms
    }
}

pub(super) struct Time {
    /// From midnight on, as on a clock with 24 hours.
    seconds: u32,
    /// Whether it has AM or PM or words for them.
    marked: bool,
    /// Whether it says which half of the day it is in, as 21:40 does too.
    half: bool,
    /// Whether it can be nothing else. "9 h 40" can also be a duration.
    clear: bool,
    sign: Sign,
}

/// What stands between the hour and the minutes of a time.
#[derive(Clone, Copy, PartialEq)]
enum Sign {
    Colon,
    /// As in "9.40 Uhr". Alone it stands before decimals.
    Point,
    /// As in 9h40.
    Letter,
    None,
}

const HOUR: u32 = 3600;

impl Time {
    /// From a text in small letters, without accents.
    fn read(text: &str) -> Option<Self> {
        let marks = [("a. m", "am"), ("p. m", "pm"), ("a.m", "am"), ("p.m", "pm")];
        let text = marks.iter().fold(text.to_owned(), |text, (long, short)| {
            text.replace(long, short)
        });
        let text = text.trim_end_matches('.');
        let italian = text.strip_prefix("ore ");
        let text = italian.unwrap_or(text);
        let size = text.find(|c: char| !c.is_ascii_digit());
        let (hour, rest) = text.split_at(size.unwrap_or(text.len()));
        let (hour, _) = digits(hour).filter(|(_, size)| *size < 3)?;
        let two = |rest: &str, sign: &str| {
            let after = rest.strip_prefix(sign)?;
            let (number, _) = digits(after.get(..2)?).filter(|(number, _)| *number < 60)?;
            let goes_on = after[2..].starts_with(|c: char| c.is_ascii_digit());
            (!goes_on).then_some((number, sign.len() + 2))
        };
        let signs = [
            (":", Sign::Colon),
            (" uhr ", Sign::Colon),
            (".", Sign::Point),
            (" h ", Sign::Letter),
            ("h ", Sign::Letter),
            ("h", Sign::Letter),
        ];
        let minutes = signs.into_iter().find_map(|(text, sign)| {
            let (minute, size) = two(rest, text)?;
            Some((minute, &rest[size..], sign))
        });
        let (minute, rest, sign) = minutes.unwrap_or((0, rest, Sign::None));
        let seconds = two(rest, ":").filter(|_| sign == Sign::Colon);
        let (second, size) = seconds.unwrap_or((0, 0));
        let rest = rest[size..].trim_start();
        let units = [
            "uhr", "oclock", "hours", "hrs", "horas", "heures", "hs", "h",
        ];
        let unit = units.into_iter().find(|unit| {
            let after = rest.strip_prefix(unit);
            after.is_some_and(|after| after.is_empty() || after.starts_with(' '))
        });
        let rest = unit.map_or(rest, |unit| rest[unit.len()..].trim_start());
        let short = ["am", "pm"].contains(&rest);
        let half = match rest {
            "" => None,
            "am" => Some(false),
            "pm" => Some(true),
            _ if BEFORE_NOON.contains(&rest) => Some(false),
            _ if AFTER_NOON.contains(&rest) => Some(true),
            _ => return None,
        };
        let named = italian.is_some() || half.is_some() || matches!(unit, Some("uhr" | "oclock"));
        let fits = match sign {
            Sign::Colon => true,
            Sign::Point => named,
            Sign::Letter => unit.is_none(),
            Sign::None => named || unit == Some("h"),
        };
        let hour = match (half, hour) {
            _ if !fits => return None,
            (None | Some(true), 13..=23) | (None, 1..=12) | (None | Some(false), 0) => hour,
            (None, 24) if minute + second == 0 => 0,
            (Some(later), 1..=11) => hour + 12 * u32::from(later),
            (Some(later), 12) if short => 12 * u32::from(later),
            _ => return None,
        };
        Some(Self {
            seconds: hour * HOUR + minute * 60 + second,
            marked: half.is_some(),
            half: half.is_some() || hour == 0 || hour > 12,
            clear: named || sign == Sign::Colon,
            sign,
        })
    }

    /// Whether a reply means the time of the reference. In a question with AM and
    /// PM one without them leaves it open, and the reply has to say it if the
    /// reference does.
    fn is(&self, reference: &Self, question: &Moment) -> bool {
        const NOON: u32 = 12 * HOUR;
        let same = match question.halves {
            true if !reference.half => self.seconds % NOON == reference.seconds % NOON,
            true if !self.half => false,
            _ => self.seconds == reference.seconds,
        };
        let form = |time: &Self| (time.marked, time.sign);
        let forms = !question.form || form(self) == form(reference);
        same && forms && (reference.clear || question.time)
    }
}

pub(super) enum When {
    Date(Date),
    Time(Time),
}

/// The date or the time of a text that has nothing else.
pub(super) fn when(text: &str) -> Option<When> {
    // Longer than any of them.
    const LONG: usize = 64;
    if text.len() > LONG || !text.contains(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let text = text.to_lowercase().replace('\'', "");
    let text = plain(&text);
    let time = Time::read(&text).map(When::Time);
    time.or_else(|| Date::read(&text).map(When::Date))
}

impl When {
    /// Whether a reply means the date or the time of the reference.
    pub(super) fn is(&self, reference: &Self, question: &Moment) -> bool {
        match (self, reference) {
            (Self::Date(one), Self::Date(other)) => one.is(other, question),
            (Self::Time(one), Self::Time(other)) => one.is(other, question),
            _ => false,
        }
    }
}
