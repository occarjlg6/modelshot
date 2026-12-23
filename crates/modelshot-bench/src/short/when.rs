//! Dates and times of day. "March 15, 2024", "15 de marzo de 2024" and
//! 2024-03-15 are one date, and "9:40 PM" is 21:40.
use super::{tongue::Tongue, trim::ordinal, units::plain};
use std::{collections::HashMap, sync::OnceLock};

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
const AFTER_NOON: [&str; 11] = [
    "in the afternoon",
    "in the evening",
    "de la tarde",
    "de lapres-midi",
    "du soir",
    "nachmittags",
    "abends",
    "da tarde",
    "del pomeriggio",
    "di pomeriggio",
    "di sera",
];

/// What stands behind an hour of the night, such as eleven, twelve and one.
const NIGHT: [&str; 5] = ["at night", "de la noche", "da noite", "nachts", "di notte"];

/// Names for twelve o'clock.
const NOONS: [&str; 8] = [
    "noon",
    "midday",
    "mediodia",
    "midi",
    "mittag",
    "mittags",
    "meio-dia",
    "mezzogiorno",
];
const MIDNIGHTS: [&str; 7] = [
    "midnight",
    "medianoche",
    "minuit",
    "mitternacht",
    "meia-noite",
    "mezzanotte",
    "mitternachts",
];

/// Words of a question for the two halves of the day, beside AM and PM.
const MORNING: [&str; 10] = [
    "morning",
    "manana",
    "madrugada",
    "matin",
    "morgens",
    "vormittag",
    "vormittags",
    "manha",
    "mattina",
    "mattino",
];
const EVENING: [&str; 15] = [
    "afternoon",
    "evening",
    "tonight",
    "night",
    "tarde",
    "noche",
    "soir",
    "apres-midi",
    "nachmittags",
    "nachmittag",
    "abends",
    "abend",
    "noite",
    "pomeriggio",
    "sera",
];

/// Parts of times in words.
const SPOKEN: [&str; 17] = [
    "half past",
    "quarter past",
    "quarter to",
    "oclock",
    "o'clock",
    "y media",
    "y cuarto",
    "menos cuarto",
    "et demie",
    "et quart",
    "le quart",
    " halb ",
    "viertel ",
    "e mezza",
    "e mezzo",
    "un quarto",
    "e meia",
];

/// Words of a question whose answer comes before the time that it names.
const BACK: [&str; 13] = [
    "before", "earlier", "ago", "behind", "antes", "atras", "hace", "avant", "vorher", "vor",
    "fruher", "prima", "fa",
];

/// The time zones that an answer can name.
const ZONES: [&str; 28] = [
    "utc", "gmt", "z", "cet", "cest", "wet", "west", "eet", "eest", "bst", "ist", "msk", "est",
    "edt", "et", "cst", "cdt", "ct", "mst", "mdt", "mt", "pst", "pdt", "pt", "jst", "aest", "mez",
    "mesz",
];

/// Words of a question for how long something takes.
const LASTS: [&str; 14] = [
    "how long",
    "how many hours",
    "how many minutes",
    "running time",
    "duration",
    "cuanto dura",
    "cuanto tiempo",
    "combien de temps",
    "wie lange",
    "dauer",
    "quanto tempo",
    "quanto dura",
    "duracion",
    "duree",
];

/// What a question says about the dates and the times in its answer.
#[derive(Default)]
pub(super) struct Moment {
    /// Its dates and its times.
    given: Vec<When>,
    /// All its numbers, without signs.
    numbers: Vec<String>,
    /// Its years, and those of the sentence that asks.
    years: Vec<u32>,
    asked: Vec<u32>,
    /// Whether this sentence asks for the year after or before.
    moves: bool,
    /// Whether it speaks of the morning and of the hours from noon on.
    earlier: bool,
    later: bool,
    /// Whether the time that it asks for comes before the one that it names.
    back: bool,
    /// Whether it names a time in words, as in "half past seven".
    spoken: bool,
    /// Whether it asks for a time of day. "9 h 40" can also be a duration.
    pub(super) time: bool,
    /// Whether it asks how long something takes.
    pub(super) lasts: bool,
    /// Whether it asks for a form, as in "Use HH:MM", and whether for hours with two
    /// digits.
    form: bool,
    pub(super) long: bool,
    /// The time zone that it asks for, as in "What time is it in UTC?".
    zone: Option<String>,
    tongue: Option<Tongue>,
}

/// Forms of dates and times that a question can ask for.
const FORMS: [&str; 65] = [
    "hh:mm",
    "h:mm",
    "hh.mm",
    "yyyy",
    "aaaa",
    "jjjj",
    "yy-mm",
    "dd/mm",
    "mm/dd",
    "mm/yy",
    "dd.mm",
    "tt.mm",
    "jj/mm",
    "gg/mm",
    "iso 8601",
    "iso format",
    "iso date",
    "24-hour",
    "12-hour",
    "24 hour",
    "12 hour",
    "24h",
    "12h",
    "de 24 horas",
    "de 12 horas",
    "24-stunden",
    "12-stunden",
    "24 heures",
    "am/pm",
    "am or pm",
    "a.m. or p.m",
    "a. m. o p. m",
    "format",
    "slashes",
    "dashes",
    "hyphens",
    "barras",
    "guiones",
    "schragstrich",
    "barre",
    "month/day",
    "day/month",
    "in words",
    "as a word",
    "in letters",
    "en letra",
    "con letra",
    "en toutes lettres",
    "en lettres",
    "in worten",
    "als wort",
    "in buchstaben",
    "por extenso",
    "in lettere",
    "with numbers",
    "as numbers",
    "only numbers",
    "solo numeros",
    "en chiffres",
    "in ziffern",
    "exactly as",
    "in the form",
    "civilian time",
    "military time",
    "standard time",
];

/// The same for the zeros that fill up a date or an hour.
const LONG: [&str; 15] = [
    "yyyy",
    "aaaa",
    "jjjj",
    "hh:mm",
    "hh.mm",
    "mm/yy",
    "dd/mm",
    "mm/dd",
    "dd.mm",
    "iso",
    "two digits",
    "dos digitos",
    "deux chiffres",
    "zweistellig",
    "due cifre",
];

/// Words before an example, as in "Give the date like this: 2024-12-31".
const LIKE: [&str; 13] = [
    "like", "example", "e.g", "ejemplo", "como", "exemple", "comme", "beispiel", "wie", "z.b",
    "exemplo", "esempio", "come",
];

/// The sentence of a question that asks, in a text without accents.
pub(super) fn asking(text: &str) -> &str {
    let end = text.rfind('?').unwrap_or(text.trim_end().len());
    let before = text[..end].trim_end_matches(['.', '!', '?', ' ', '\n']);
    let start = [". ", "? ", "! ", "\n", ": "].iter();
    let start = start.filter_map(|sign| Some(before.rfind(sign)? + sign.len()));
    &before[start.max().unwrap_or(0)..]
}

/// Whether a sentence without accents asks for a time of day or for a date. "When a
/// train leaves at 5:45, how far does it get?" asks for something else.
pub(super) fn timed(asked: &str) -> bool {
    const TIMES: [&str; 17] = [
        "what time",
        "which time",
        "when",
        "que hora",
        "cuando",
        "quelle heure",
        "quand",
        "wie viel uhr",
        "wieviel uhr",
        "wie spat",
        "welcher uhrzeit",
        "welche uhrzeit",
        "wann",
        "que horas",
        "quando",
        "che ora",
        "che ore",
    ];
    const OTHERS: [&str; 42] = [
        "how", "what", "which", "who", "where", "why", "que", "cual", "cuales", "cuanto", "cuanta",
        "cuantos", "cuantas", "quien", "donde", "como", "quel", "quelle", "combien", "qui", "ou",
        "comment", "quoi", "wie", "wer", "was", "wo", "welche", "welcher", "welches", "quanto",
        "quanta", "quantos", "quantas", "qual", "quem", "onde", "quale", "chi", "dove", "quanti",
        "quante",
    ];
    let whole = |at: usize| !asked[..at].ends_with(char::is_alphanumeric);
    let first = TIMES
        .iter()
        .filter_map(|time| asked.find(time).filter(|at| whole(*at)));
    let Some(at) = first.min() else { return false };
    let asks = |text: &str| {
        let mut words = text
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty());
        words.any(|word| OTHERS.contains(&word))
    };
    let next = asked[at..].split_once(", ").map_or("", |(_, next)| next);
    !asks(&asked[..at]) && !asks(next)
}

/// Whether it asks how long something takes.
pub(super) fn lasting(asked: &str) -> bool {
    LASTS.iter().any(|word| asked.contains(word))
}

/// The digits of a text, by the signs between them.
fn numbers(text: &str) -> impl Iterator<Item = &str> {
    let numbers = text.split(|c: char| !c.is_ascii_digit());
    numbers.filter(|number| !number.is_empty())
}

/// The years of a text.
fn years(text: &str) -> Vec<u32> {
    let numbers = numbers(text).filter(|number| number.len() == 4);
    let mut years: Vec<u32> = numbers.filter_map(|number| number.parse().ok()).collect();
    years.sort_unstable();
    years.dedup();
    years
}

impl Moment {
    /// From the text of a question in small letters.
    pub(super) fn new(question: &str) -> Self {
        const NEXT: [&str; 10] = [
            "year", "years", "ano", "anos", "annee", "annees", "jahr", "jahre", "anno", "anni",
        ];
        let text = plain(question);
        // Modelshot adds a line in English that asks for a last line in "this form".
        let lines: Vec<&str> = text
            .split('\n')
            .filter(|l| !l.contains("answer is"))
            .collect();
        let text = &*lines.join("\n");
        let asked = asking(text);
        let has = |words: &[&str]| words.iter().any(|word| text.contains(word));
        let digit = |c: char| c.is_ascii_digit();
        let own = |text: &str| -> Vec<String> {
            let words = text.split(|c: char| !c.is_alphanumeric() && c != '-');
            words
                .filter(|word| !word.is_empty())
                .map(str::to_owned)
                .collect()
        };
        let all = own(text);
        let any = |words: &[&str]| all.iter().any(|word| words.contains(&&**word));
        // "um 9:40 am Montag" is German.
        let marked = |marks: &[&str]| {
            let half = |(at, mark): (usize, &str)| {
                let before = text[..at].trim_end();
                let after = &text[at + mark.len()..];
                before.ends_with(digit) && !after.starts_with(char::is_alphanumeric)
            };
            !text.contains(" uhr") && marks.iter().flat_map(|m| text.match_indices(m)).any(half)
        };
        let (am, pm) = (
            marked(&["am", "a.m", "a. m"]),
            marked(&["pm", "p.m", "p. m"]),
        );
        let tongue = Tongue::of(question);
        let (given, like) = given(text, tongue);
        let words = own(asked);
        let next = words.iter().any(|word| NEXT.contains(&&**word));
        let zone = words.windows(2).find_map(|two| {
            let to = ["in", "en", "em", "to", "nach", "a", "auf"].contains(&&*two[0]);
            zone(&two[1]).filter(|_| to)
        });
        let time = timed(asked);
        let lasts = !time && lasting(asked);
        Self {
            given,
            numbers: numbers(text).map(str::to_owned).collect(),
            years: years(text),
            asked: years(asked),
            moves: next,
            earlier: am || any(&MORNING),
            later: pm || any(&EVENING),
            back: any(&BACK),
            spoken: has(&SPOKEN),
            time,
            lasts,
            form: has(&FORMS) || like,
            long: has(&LONG) || like,
            zone: zone.map(|name| name.to_owned()),
            tongue,
        }
    }

    /// Whether the note after a date or a time says nothing else, as in "20:30 (8:30 PM)",
    /// "5 March 2024 (Tuesday)" and "2024-03-05 (YYYY-MM-DD)", or repeats the question, as in
    /// "20:30 (left at 17:45)". "20:30 (departure)" is another time.
    pub(super) fn notes(&self, value: &When, before: &str, note: &str) -> bool {
        let any = Self::default();
        let same = |one: When| one.is(value, &any, false) || one.turns(value);
        let day = when(&format!("{note}, {before}"));
        let sum = note.contains(" + ") && !note.contains('=');
        let note = plain(note);
        let form = FORMS.iter().any(|form| note.contains(form));
        let known = |number: &str| {
            let clock = form && ["24", "12", "8601"].contains(&number);
            clock || self.numbers.iter().any(|known| known == number)
        };
        let told = form || numbers(&note).next().is_some();
        // "14:05 (UTC+2)"
        let first = note
            .split(|c: char| !c.is_alphanumeric())
            .next()
            .unwrap_or_default();
        let zoned = matches!(value, When::Time(Time { zone: None, .. })) && zone(first).is_some();
        let told = told && !zoned;
        sum || [when(&note), day].into_iter().flatten().any(same)
            || told && numbers(&note).all(known)
    }

    pub(super) fn tongue(&self) -> Option<Tongue> {
        self.tongue
    }

    /// Whether it asks for a form, as in "Write it in words".
    pub(super) fn form(&self) -> bool {
        self.form
    }

    pub(super) fn speaks(&self, tongue: Tongue) -> bool {
        self.tongue == Some(tongue)
    }

    /// Whether a point stands between thousands in the language of the question, as in
    /// 12.500 €.
    pub(super) fn points(&self) -> bool {
        use Tongue::{German, Italian, Portuguese, Spanish};
        let tongues = [German, Italian, Portuguese, Spanish];
        self.tongue.is_some_and(|tongue| tongues.contains(&tongue))
    }

    /// Whether only the form of a reference counts, because the question asks for
    /// one or has the same date or time in another one, as in "Write 8:30 PM the way
    /// a timetable shows it".
    pub(super) fn formal(&self, reference: &str) -> bool {
        let other = || {
            let reference = when(reference);
            reference.is_some_and(|reference| self.given.iter().any(|one| one.turns(&reference)))
        };
        self.form || other()
    }

    /// The year of a date that has none.
    fn year(&self, month: u32, day: Option<u32>) -> Option<u32> {
        let dates = self.given.iter().filter_map(|given| match given {
            When::Date(date) if (date.month, date.day) == (month, day) => date.year,
            _ => None,
        });
        let mut dates: Vec<u32> = dates.collect();
        dates.dedup();
        let only = |years: &[u32]| years.first().copied().filter(|_| years.len() == 1);
        match (&dates[..], &self.asked[..]) {
            ([], []) if self.moves => None,
            ([], []) => only(&self.years),
            ([], asked) => only(asked),
            (dates, _) => only(dates),
        }
    }
}

/// The dates and the times of a question, and whether one of them is an example of
/// the form that it asks for.
fn given(text: &str, tongue: Option<Tongue>) -> (Vec<When>, bool) {
    /// Longer than "Monday the 7 de marzo de 2024".
    const WORDS: usize = 5;
    /// How many words of a question count.
    const QUESTION: usize = 2000;
    let edge = |c: char| c.is_whitespace() || "\"'«»“”„‘’`()[]{}<>,;:.?!*=".contains(c);
    let mut words = Vec::new();
    let mut at = 0;
    for word in text.split(char::is_whitespace).take(QUESTION) {
        if !word.is_empty() {
            words.push(at..at + word.len());
        }
        at += word.len() + 1;
    }
    let digit = |c: char| c.is_ascii_digit();
    let (mut found, mut like) = (Vec::new(), false);
    let mut from = 0;
    while from < words.len() {
        let first = text[words[from].clone()].trim_matches(edge);
        let begins = first.starts_with(digit) || name(first).is_some();
        let sizes = (1..=WORDS.min(words.len() - from)).rev().filter(|_| begins);
        let mut read = sizes.filter_map(|size| {
            let last = from + size - 1;
            // Another sentence begins behind these signs.
            let ends = |at: usize| text[words[at].clone()].ends_with([':', ';', '?', '!']);
            let part = text[words[from].start..words[last].end].trim_matches(edge);
            let fits = part.contains(digit) && !(from..last).any(ends);
            Some((part, when(part).filter(|_| fits)?, size))
        });
        if let Some((_, one, size)) = read.next() {
            let near = &text[words[from.saturating_sub(3)].start..words[from].start];
            let mut near = near.split(|c: char| !(c.is_alphanumeric() || c == '.'));
            like |= near.any(|word| {
                // "The guests come at 5:45 PM."
                let verb = word == "come" && tongue != Some(Tongue::Italian);
                LIKE.contains(&word.trim_end_matches('.')) && !verb
            });
            found.push(one);
            from += size;
        } else {
            from += 1;
        }
    }
    (found, like)
}

pub(super) struct Date {
    year: Option<u32>,
    month: u32,
    day: Option<u32>,
    /// 0 for Monday.
    weekday: Option<u32>,
    /// Whether nobody can tell which month it has, as in 5/3/2024. It is read with
    /// the day first.
    open: bool,
    /// Its form, as "d march y" and 0000-00-00.
    form: String,
}

/// The month or the day of the week that a text in small letters without accents names, by
/// a number. The days follow the months.
fn name(text: &str) -> Option<u32> {
    static NAMES: OnceLock<HashMap<&str, u32>> = OnceLock::new();
    let names = NAMES.get_or_init(|| {
        let lists = (0..).zip(MONTHS.iter().chain(&DAYS));
        lists
            .flat_map(|(at, names)| names.split(' ').map(move |name| (name, at)))
            .collect()
    });
    names.get(text).copied()
}

/// The same for a month and for a day of the week alone, each from 0 on.
fn month_of(text: &str) -> Option<u32> {
    name(text).filter(|at| *at < 12)
}

fn day_of(text: &str) -> Option<u32> {
    name(text)?.checked_sub(12)
}

/// The month or the day of the week that a text names in any form, by the same number.
pub(super) fn named(text: &str) -> Option<u32> {
    name(&plain(&text.to_lowercase()))
}

/// Whether a point between two texts belongs to a date, as in "15. April". It
/// ends no sentence.
pub(super) fn dated(before: &str, after: &str) -> bool {
    if !before.ends_with(|c: char| c.is_ascii_digit()) {
        return false;
    }
    let after = after.trim_start();
    let end = after.find(|c: char| !c.is_alphabetic());
    month_of(&plain(&after[..end.unwrap_or(after.len())].to_lowercase())).is_some()
}

/// The digits that a text consists of, and how many.
fn digits(text: &str) -> Option<(u32, usize)> {
    let short = (1..5).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_digit());
    Some((text.parse().ok().filter(|_| short)?, text.len()))
}

impl Date {
    /// A date of digits only, as 2024-03-15, 15.3.2024 and 15/3/2024.
    fn plain(text: &str) -> Option<Self> {
        let sign = text
            .find(['-', '/', '.'])
            .and_then(|at| text.get(at..=at))?;
        let groups: Vec<_> = text.split(sign).map(digits).collect::<Option<_>>()?;
        let (year, month, day) = match groups[..] {
            [(year, 4), (month, 1 | 2), (day, 1 | 2)] => (year, month, Some(day)),
            [(month, 1 | 2), (day, 1 | 2), (year, 4)] if day > 12 && sign != "." => {
                (year, month, Some(day))
            }
            [(day, 1 | 2), (month, 1 | 2), (year, 4)] => (year, month, Some(day)),
            [(year, 4), (month, 2)] if sign == "-" => (year, month, None),
            [(month, 1 | 2), (year, 4)] if sign == "/" => (year, month, None),
            _ => return None,
        };
        let open = groups[0].1 < 4 && sign != "." && day.is_some_and(|d| d < 13 && d != month);
        let digit = |c: char| if c.is_ascii_digit() { '0' } else { c };
        Some(Self {
            year: Some(year),
            month,
            day,
            weekday: None,
            open,
            form: text.chars().map(digit).collect(),
        })
    }

    /// From a text in small letters and without accents.
    fn read(text: &str) -> Option<Self> {
        let mut found: Option<Self> = None;
        let (mut month, mut day, mut year, mut weekday) = (None, None, None, None);
        let mut form = Vec::new();
        let words = text
            .split([' ', ','])
            .map(|word| word.trim_end_matches('.'));
        for word in words.filter(|word| !word.is_empty() && !BETWEEN.contains(word)) {
            let before = match day_of(word) {
                Some(name) => weekday.replace(name),
                None if word.contains(['-', '/', '.']) && found.is_none() => {
                    // "15-Mar-2024"
                    let named = || Self::read(&word.replace(['-', '/', '.'], " "));
                    let some = word.contains(char::is_alphabetic).then(named);
                    let read = some.unwrap_or_else(|| Self::plain(word))?;
                    form.push(read.form.replace(' ', "-"));
                    found = Some(read);
                    None
                }
                None => match (digits(ordinal(word).unwrap_or(word)), month_of(word)) {
                    (Some((number, 1 | 2)), _) => {
                        form.push("d".to_owned());
                        day.replace(number)
                    }
                    (Some((number, 4)), _) => {
                        form.push("y".to_owned());
                        year.replace(number)
                    }
                    (None, Some(name)) => {
                        form.push(word.to_owned());
                        month.replace(name + 1)
                    }
                    // "d'octobre" has lost its sign.
                    (None, None) => {
                        form.push(word.to_owned());
                        month.replace(month_of(word.strip_prefix('d')?)? + 1)
                    }
                    _ => return None,
                },
            };
            if before.is_some() {
                return None;
            }
        }
        let form = form.join(" ");
        let date = match (found, month) {
            (Some(date), None) if day.or(year).is_none() => Self {
                weekday,
                form,
                ..date
            },
            (None, Some(month)) if day.or(year).is_some() => Self {
                year,
                month,
                day,
                weekday,
                open: false,
                form,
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

    /// Whether another text has the same date in another form.
    fn turns(&self, other: &Self) -> bool {
        let year = self.year.zip(other.year);
        let same = (self.month, self.day) == (other.month, other.day)
            || (self.open || other.open)
                && (Some(self.month), self.day) == (other.day, Some(other.month));
        let form = |date: &Self| match year {
            Some(_) => date.form.clone(),
            None => date.form.replace(" y", "").replace("y ", ""),
        };
        same && year.is_none_or(|(one, other)| one == other) && form(self) != form(other)
    }

    /// Whether a reply means the date of the reference. The year can be missing
    /// if the question tells which one it is. A reply can add the year and the day of
    /// the week if they are right.
    fn is(&self, reference: &Self, question: &Moment) -> bool {
        // An American says 5/3/2024 with the month first.
        let day_first = question
            .tongue
            .is_some_and(|tongue| tongue != Tongue::English);
        if self.open != reference.open && !day_first {
            return false;
        }
        let known = question.year(reference.month, reference.day);
        let years = match (self.year, reference.year) {
            (Some(year), Some(other)) => year == other,
            (Some(year), None) => question.years.is_empty() || known == Some(year),
            (None, Some(year)) => known == Some(year),
            (None, None) => true,
        };
        let weekdays = match (self.weekday, reference.weekday) {
            (Some(day), None) => {
                let year = self.year.or(reference.year).or(known);
                let right = year.zip(self.day);
                right.is_some_and(|(year, date)| Self::weekday(year, self.month, date) == day)
            }
            (day, other) => day == other,
        };
        let days = (self.month, self.day) == (reference.month, reference.day);
        days && years && weekdays
    }
}

pub(super) struct Time {
    /// From midnight on, as on a clock with 24 hours.
    seconds: u32,
    /// Whether it has AM or PM or words for them.
    marked: bool,
    /// Whether it says which half of the day it is in, as 21:40 and 08:30 do too.
    half: bool,
    /// Whether it can be nothing else. 9.40 can also be a number.
    clear: bool,
    /// Whether it says the half twice, as in "14:05 PM".
    twice: bool,
    /// How many digits its hour has.
    size: usize,
    /// Whether it says "min", as in "20 h 30 min". Nobody but a Frenchman gives a time
    /// of day so.
    long: bool,
    sign: Sign,
    zone: Option<String>,
    /// Whether it says that it is on the next day, or on the same one.
    next: Option<bool>,
}

/// What stands between the hour and the minutes of a time.
#[derive(Clone, Copy, PartialEq)]
enum Sign {
    Colon,
    /// As in "9.40 Uhr". Alone it also stands before decimals.
    Point,
    /// As in 9h40.
    Letter,
    /// As in "9 PM" and noon.
    None,
}

const HOUR: u32 = 3600;
const NOON: u32 = 12 * HOUR;

/// Words behind a time that say on which day it is.
const NEXT_DAY: [&str; 13] = [
    "next day",
    "following day",
    "+1 day",
    "+1",
    "dia siguiente",
    "lendemain",
    "nachsten tag",
    "nachster tag",
    "folgetag",
    "dia seguinte",
    "giorno dopo",
    "giorno successivo",
    "day after",
];
const SAME_DAY: [&str; 8] = [
    "same day",
    "mismo dia",
    "meme jour",
    "selben tag",
    "gleichen tag",
    "mesmo dia",
    "stesso giorno",
    "medesimo giorno",
];

/// The day at the end of a time, as in "00:15 (next day)", and what stands before.
fn dayed(text: &str) -> (&str, Option<bool>) {
    let end = text.strip_suffix(')').unwrap_or(text);
    let days = [(&NEXT_DAY[..], true), (&SAME_DAY, false)];
    let found = days.iter().find_map(|(names, next)| {
        let before = names.iter().find_map(|name| end.strip_suffix(name))?;
        let ends = |c: char| " (,-—".contains(c);
        let mut rest = before.trim_end_matches(ends);
        // "am", "on the" and "del"
        let small = [
            "on the", "the", "of the", "al", "del", "el", "le", "am", "no", "do", "il", "lo",
            "dello",
        ];
        while let Some((start, word)) = rest.rsplit_once(ends)
            && small
                .iter()
                .any(|small| small.split(' ').any(|small| small == word))
        {
            rest = start.trim_end_matches(ends);
        }
        Some((rest, Some(*next)))
    });
    found.unwrap_or((text, None))
}

/// The time zone at the end of a text, as in "17:00 UTC+1", and what stands before.
fn zoned(text: &str) -> (&str, Option<String>) {
    let Some((before, last)) = text.rsplit_once(' ') else {
        // "17:00Z"
        let before = text
            .strip_suffix('z')
            .filter(|b| b.ends_with(|c: char| c.is_ascii_digit()));
        return before.map_or((text, None), |before| (before, Some("utc".to_owned())));
    };
    let last = last.trim_matches(['(', ')']);
    let end = last.find(['+', '-']).unwrap_or(last.len());
    let known = zone(&last[..end]);
    let shift = last[end..].trim_start_matches(['+', '-']);
    let shift = if shift.bytes().all(|b| b == b'0' || b == b':') {
        ""
    } else {
        &last[end..]
    };
    match known {
        Some(zone) => (before, Some(format!("{zone}{shift}"))),
        None => (text, None),
    }
}

/// A time zone by the first of its names.
fn zone(name: &str) -> Option<&str> {
    let name = match name {
        "gmt" | "z" => "utc",
        "mez" => "cet",
        "mesz" => "cest",
        name => name,
    };
    ZONES.contains(&name).then_some(name)
}

impl Time {
    /// From a text in small letters, without accents.
    fn read(text: &str) -> Option<Self> {
        let marks = [("a. m", "am"), ("p. m", "pm"), ("a.m", "am"), ("p.m", "pm")];
        let text = marks.iter().fold(text.to_owned(), |text, (long, short)| {
            text.replace(long, short)
        });
        let (text, next) = dayed(text.trim_end_matches('.'));
        let (text, zone) = zoned(text);
        let text = text.trim_end_matches('.');
        let italian = text.strip_prefix("ore ");
        let text = italian.unwrap_or(text);
        // "noon" and "12 noon"
        let twelve = ["12:00 ", "12 uhr ", "12 ", ""];
        let twelve = twelve.iter().find_map(|hour| text.strip_prefix(hour));
        let twelve = twelve.map(|rest| {
            let small = ["del ", "de la ", "de ", "du ", "di ", "do ", "da ", "a "];
            small
                .iter()
                .find_map(|word| rest.strip_prefix(word))
                .unwrap_or(rest)
        });
        let named = |list: &[&str]| twelve.is_some_and(|name| list.contains(&name));
        if named(&NOONS) || named(&MIDNIGHTS) {
            return Some(Self {
                seconds: if named(&NOONS) { NOON } else { 0 },
                marked: true,
                half: true,
                clear: true,
                twice: false,
                size: 0,
                long: false,
                sign: Sign::None,
                zone,
                next,
            });
        }
        let size = text.find(|c: char| !c.is_ascii_digit());
        let (hour, rest) = text.split_at(size.unwrap_or(text.len()));
        let (hour, size) = digits(hour).filter(|(_, size)| *size < 3)?;
        let zero = text.starts_with('0');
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
            (" heures ", Sign::Letter),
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
        let (second, end) = seconds.unwrap_or((0, 0));
        let rest = rest[end..].trim_start();
        let long = sign == Sign::Letter && ["min", "minutes"].contains(&rest);
        let rest = if long { "" } else { rest };
        let units = [
            "uhr", "oclock", "hours", "hrs", "horas", "heures", "hs", "h",
        ];
        let unit = units.into_iter().find(|unit| {
            let after = rest.strip_prefix(unit);
            after.is_some_and(|after| after.is_empty() || after.starts_with(' '))
        });
        let rest = unit.map_or(rest, |unit| rest[unit.len()..].trim_start());
        let short = ["am", "pm"].contains(&rest);
        let night = NIGHT.contains(&rest);
        let half = match rest {
            "" => None,
            "am" => Some(false),
            "pm" => Some(true),
            _ if BEFORE_NOON.contains(&rest) => Some(false),
            _ if AFTER_NOON.contains(&rest) => Some(true),
            _ if night => Some((6..12).contains(&hour)),
            _ => return None,
        };
        let named = italian.is_some() || half.is_some() || matches!(unit, Some("uhr" | "oclock"));
        let fits = match sign {
            Sign::Colon => true,
            // "0.15" is a number.
            Sign::Point => named || hour > 0 || size == 2,
            Sign::Letter => unit.is_none(),
            // "17 hours" is no time of day.
            Sign::None => named || matches!(unit, Some("h" | "heures")),
        };
        let hour = match (half, hour) {
            _ if !fits => return None,
            (None | Some(true), 13..=23) | (None, 1..=12) | (None | Some(false), 0) => hour,
            (None, 24) if minute + second == 0 => 0,
            (Some(later), 1..=11) => hour + 12 * u32::from(later),
            (Some(later), 12) if short => 12 * u32::from(later),
            (Some(_), 12) if night => 0,
            _ => return None,
        };
        Some(Self {
            seconds: hour * HOUR + minute * 60 + second,
            marked: half.is_some(),
            half: half.is_some() || hour == 0 || hour > 12 || zero && sign != Sign::Point,
            clear: named || matches!(sign, Sign::Colon | Sign::Letter),
            twice: half.is_some() && text[..size].parse().is_ok_and(|hour: u32| hour > 12),
            size,
            long,
            sign,
            zone,
            next,
        })
    }

    /// Whether it is a full hour that a number alone can mean, as 20 for "20 h".
    pub(super) fn sharp(&self, hour: u32) -> bool {
        hour.checked_mul(HOUR) == Some(self.seconds) && !self.marked
    }

    /// Whether another text has the same time in another form.
    fn turns(&self, other: &Self) -> bool {
        self.seconds == other.seconds && self.form() != other.form()
    }

    fn form(&self) -> (bool, Sign) {
        (self.marked, self.sign)
    }

    /// Whether a reply means the time of the reference. If this has no AM or PM and
    /// the question tells which one it is, the reply can add it. If only the form
    /// counts, both have the same one.
    fn is(&self, reference: &Self, question: &Moment, formal: bool) -> bool {
        let unsure = !self.clear || !reference.clear;
        let long = self.long && question.tongue != Some(Tongue::French);
        // The last time that the question names.
        let last = question.given.iter().filter_map(|given| match given {
            When::Time(time) => Some(time.seconds),
            When::Date(_) => None,
        });
        let last = last.max().unwrap_or(0);
        let day = match (self.next, reference.next) {
            // A journey that begins at 22:30 and ends at 00:15 does so on the next day.
            (Some(next), None) => last > 0 && !question.back && next == (reference.seconds < last),
            (None, Some(_)) => false,
            (one, other) => one == other,
        };
        if long || question.lasts || unsure && !question.time || !day {
            return false;
        }
        if !self.zoned(reference, question) {
            return false;
        }
        if formal {
            let long = !question.long || self.size == reference.size;
            let same = self.form() == reference.form() && long && !self.twice;
            return same && self.seconds == reference.seconds;
        }
        let same = self.seconds == reference.seconds;
        if reference.half {
            return same && (self.half || !question.later);
        }
        if !self.half {
            return same;
        }
        let next = !question.back && reference.seconds >= last;
        let evening = reference.seconds + NOON;
        match (question.earlier, question.later) {
            (false, true) if reference.seconds < NOON => {
                !question.back && evening >= last && self.seconds == evening
            }
            (true, false) => next && same,
            // "It starts at 9:15" and ends at 10:00 AM.
            (false, false) => next && same && !question.spoken,
            _ => false,
        }
    }

    /// Whether the time zones of a reply and of the reference are the same one. The
    /// sentence that asks can name it for one of them.
    fn zoned(&self, reference: &Self, question: &Moment) -> bool {
        match (&self.zone, &reference.zone) {
            (Some(one), Some(other)) => one == other,
            (Some(zone), None) | (None, Some(zone)) => question.zone.as_ref() == Some(zone),
            (None, None) => true,
        }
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
    if text.len() > LONG {
        return None;
    }
    let text = text.to_lowercase().replace('\'', "");
    let text = plain(&text);
    let twelve = || {
        [&NOONS[..], &MIDNIGHTS]
            .iter()
            .any(|list| list.iter().any(|name| text.ends_with(name)))
    };
    if !text.contains(|c: char| c.is_ascii_digit()) && !twelve() {
        return None;
    }
    let time = Time::read(&text).map(When::Time);
    time.or_else(|| Date::read(&text).map(When::Date))
}

impl When {
    /// Whether another text has the same one in another form.
    fn turns(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Date(one), Self::Date(other)) => one.turns(other),
            (Self::Time(one), Self::Time(other)) => one.turns(other),
            _ => false,
        }
    }

    /// Whether two of them are not the same one, as 9:15 PM and 9:25 PM.
    pub(super) fn differs(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Time(one), Self::Time(other)) => one.seconds % NOON != other.seconds % NOON,
            (Self::Date(one), Self::Date(other)) => {
                let years = one.year.zip(other.year);
                let days = (one.month, one.day) != (other.month, other.day);
                years.is_some_and(|(one, other)| one != other) || days && !one.open && !other.open
            }
            _ => false,
        }
    }

    /// Whether a date only says of which day this day of the week is, as in "Sunday, 15 March
    /// 2026" after "Which day of the week is 15 March 2026?".
    pub(super) fn falls(&self, weekday: &str, question: &Moment) -> bool {
        let Self::Date(date) = self else {
            return false;
        };
        let Some(day) = date.weekday.filter(|day| named(weekday) == Some(day + 12)) else {
            return false;
        };
        let same = |given: &Self| match given {
            Self::Date(given) => {
                let years = given.year.zip(date.year);
                (given.month, given.day) == (date.month, date.day)
                    && years.is_none_or(|(one, other)| one == other)
                    && given.weekday.is_none_or(|given| given == day)
            }
            Self::Time(_) => false,
        };
        let whole = date.year.zip(date.day);
        let right = |(year, number)| Date::weekday(year, date.month, number) == day;
        whole.is_none_or(right) && question.given.iter().any(same)
    }

    /// Whether a reply means the date or the time of the reference. `formal` tells
    /// whether its form counts, too. That of a date is its text.
    pub(super) fn is(&self, reference: &Self, question: &Moment, formal: bool) -> bool {
        match (self, reference) {
            (Self::Date(one), Self::Date(other)) => !formal && one.is(other, question),
            (Self::Time(one), Self::Time(other)) => one.is(other, question, formal),
            _ => false,
        }
    }
}
