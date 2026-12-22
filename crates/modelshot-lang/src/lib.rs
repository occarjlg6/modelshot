//! The languages of the desktop application.
//!
//! English is written in the code, where a reader needs it, and is also the
//! key of its translations. [`t!`] marks a text and gives it in the language
//! of the moment, [`plural!`] does the same for a text with a count:
//!
//! ```
//! use modelshot_lang::{plural, t};
//! let model = "gpt-5-mini";
//! assert_eq!(t!("New snapshot"), "New snapshot");
//! assert_eq!(t!("Open {name}", name = model), "Open gpt-5-mini");
//! assert_eq!(plural!(2, "1 answer", "{n} answers"), "2 answers");
//! ```
//!
//! The translations are in `texts/`, one file for each language. A text
//! without one is shown in English, and a test names it. When the English
//! changes, the old translation no longer fits any text and the same test
//! says so. An outdated sentence about money or permission can therefore not
//! survive in another language.
//!
//! Only what a person reads on the screen belongs here. The crates that ask
//! models, grade answers and write files know nothing of languages, so
//! prompts, scores and saved evidence are the same in all of them. Their
//! messages are English. [`say`] translates them when they are shown.
mod figures;
mod messages;
mod texts;

pub use figures::{decimal, figure, percent, whole};
pub use messages::say;

use std::{
    cell::Cell,
    fmt::Display,
    sync::atomic::{AtomicU8, Ordering},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Language {
    #[default]
    English,
    Spanish,
    French,
    German,
    Portuguese,
    Italian,
}

impl Language {
    pub const ALL: [Self; 6] = [
        Self::English,
        Self::Spanish,
        Self::French,
        Self::German,
        Self::Portuguese,
        Self::Italian,
    ];

    /// What files, addresses and settings call it.
    pub fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Spanish => "es",
            Self::French => "fr",
            Self::German => "de",
            Self::Portuguese => "pt",
            Self::Italian => "it",
        }
    }

    /// What its own speakers call it. A list of languages is read by people
    /// who may not know the language it stands in.
    pub fn name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Spanish => "Español",
            Self::French => "Français",
            Self::German => "Deutsch",
            Self::Portuguese => "Português (Brasil)",
            Self::Italian => "Italiano",
        }
    }

    /// The language of a code or of a longer tag, such as `es`, `pt-BR` or
    /// `de_AT.UTF-8`.
    pub fn from_tag(tag: &str) -> Option<Self> {
        let first = tag.split(['-', '_', '.', '@']).next()?;
        Self::ALL
            .into_iter()
            .find(|language| first.eq_ignore_ascii_case(language.code()))
    }

    /// The first language of the operating system that is one of the six.
    /// English if there is none.
    pub fn of_system() -> Self {
        Self::first_of(sys_locale::get_locales())
    }

    fn first_of(tags: impl IntoIterator<Item = String>) -> Self {
        tags.into_iter()
            .find_map(|tag| Self::from_tag(&tag))
            .unwrap_or_default()
    }
}

/// The language of the application, as a place in `Language::ALL`.
static CHOSEN: AtomicU8 = AtomicU8::new(0);

thread_local! {
    /// The language of one thread, where it differs.
    static HERE: Cell<Option<Language>> = const { Cell::new(None) };
}

/// The language that texts are given in.
pub fn current() -> Language {
    HERE.get()
        .unwrap_or_else(|| Language::ALL[usize::from(CHOSEN.load(Ordering::Relaxed))])
}

/// Speak this language from now on.
pub fn speak(language: Language) {
    CHOSEN.store(language as u8, Ordering::Relaxed);
}

/// Speak this language on this thread alone. Tests run side by side and must
/// not change the language of each other.
pub fn speak_here(language: Language) {
    HERE.set(Some(language));
}

/// A text in the language of the moment. English is what the code says.
///
/// Every part in braces needs a value, and the compiler checks that each of
/// them has one. `t!("Open {name}", name)` is short for `name = name`.
///
/// Where one English word needs two translations, say what it is here:
/// `t!("Open" as verb)`. The translation is then found at `Open|verb`.
#[macro_export]
macro_rules! t {
    ($text:literal $(as $sense:ident)?) => {{
        const { assert!($crate::fits($text, &[]), "a part in braces has no value") };
        $crate::text($text, concat!($text $(, "|", stringify!($sense))?))
    }};
    ($text:literal $(as $sense:ident)?, $($name:ident $(= $value:expr)?),+ $(,)?) => {{
        const {
            assert!(
                $crate::fits($text, &[$(stringify!($name)),+]),
                "the parts in braces and the values differ"
            )
        };
        $crate::fill(
            $crate::text($text, concat!($text $(, "|", stringify!($sense))?)),
            &[$((stringify!($name), &$crate::value!($name $(, $value)?))),+],
        )
    }};
}

/// A text with a count, in the form that the count asks for. Give both
/// English forms: `plural!(count, "1 run is left.", "{n} runs are left.")`.
/// The count is `{n}`. Further values follow as in [`t!`].
///
/// The translations are found at the second form.
#[macro_export]
macro_rules! plural {
    ($count:expr, $one:literal, $other:literal $(, $name:ident $(= $value:expr)?)* $(,)?) => {{
        const {
            assert!(
                $crate::fits($other, &["n" $(, stringify!($name))*])
                    && $crate::covers($one, &["n" $(, stringify!($name))*]),
                "the parts in braces and the values differ"
            )
        };
        let count = $count;
        $crate::fill(
            $crate::counted($crate::Count::amount(&count), $one, $other),
            &[("n", &count) $(, (stringify!($name), &$crate::value!($name $(, $value)?)))*],
        )
    }};
}

/// Mark an English text that is translated later, with [`say`]. For tables
/// that are made before there is a language.
#[macro_export]
macro_rules! mark {
    ($text:literal) => {
        $text
    };
}

/// Say that a text is the same in every language: a name, an address, or
/// words that are sent, saved or compared with something in English. It does
/// nothing else. A test wants every text of the desktop to be marked, so that
/// none is forgotten.
#[macro_export]
macro_rules! same {
    ($text:literal) => {
        $text
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! value {
    ($name:ident) => {
        $name
    };
    ($name:ident, $value:expr) => {
        $value
    };
}

/// Whole numbers that things are counted in.
pub trait Count: Display {
    fn amount(&self) -> u64;
}

macro_rules! counts {
    ($($kind:ty)+) => {
        $(impl Count for $kind {
            fn amount(&self) -> u64 {
                u64::try_from(*self).unwrap_or(u64::MAX)
            }
        })+
    };
}
counts!(u8 u16 u32 u64 usize i32);

#[doc(hidden)]
pub fn text(english: &'static str, key: &'static str) -> &'static str {
    texts::of(current())
        .and_then(|texts| texts.plain(key))
        .unwrap_or(english)
}

#[doc(hidden)]
pub fn counted(count: u64, one: &'static str, other: &'static str) -> &'static str {
    let language = current();
    let Some(forms) = texts::of(language).and_then(|texts| texts.forms(other)) else {
        return if count == 1 { one } else { other };
    };
    // French and Portuguese use the singular for none as well. A singular
    // that does not say the number means exactly one.
    let single = match language {
        Language::French | Language::Portuguese => {
            count == 1 || count == 0 && forms.one.contains("{n}")
        }
        _ => count == 1,
    };
    if single { &forms.one } else { &forms.other }
}

/// Put values in the place of their names in braces.
#[doc(hidden)]
pub fn fill(text: &str, values: &[(&str, &dyn Display)]) -> String {
    use std::fmt::Write;
    let mut filled = String::with_capacity(text.len() + 16);
    for piece in pieces(text) {
        match piece {
            Piece::Words(words) => filled.push_str(words),
            Piece::Name(name) => match values.iter().find(|(known, _)| *known == name) {
                Some((_, value)) => {
                    let _ = write!(filled, "{value}");
                }
                // Cannot happen with the macros. Show it instead of losing it.
                None => {
                    let _ = write!(filled, "{{{name}}}");
                }
            },
        }
    }
    filled
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Piece<'a> {
    Words(&'a str),
    Name(&'a str),
}

/// A text cut at its names in braces. A brace on its own is a character.
fn pieces(text: &str) -> impl Iterator<Item = Piece<'_>> {
    let mut rest = text;
    std::iter::from_fn(move || {
        if rest.is_empty() {
            return None;
        }
        let name = (0..rest.len()).find_map(|at| Some((at, name_end(rest.as_bytes(), at)?)));
        let (piece, end) = match name {
            Some((0, end)) => (Piece::Name(&rest[1..end]), end + 1),
            Some((at, _)) => (Piece::Words(&rest[..at]), at),
            None => (Piece::Words(rest), rest.len()),
        };
        rest = &rest[end..];
        Some(piece)
    })
}

/// Whether every name in braces has a value and every value has a place.
#[doc(hidden)]
pub const fn fits(text: &str, values: &[&str]) -> bool {
    if !covers(text, values) {
        return false;
    }
    let mut i = 0;
    while i < values.len() {
        if !names(text, values[i]) {
            return false;
        }
        i += 1;
    }
    true
}

/// Whether every name in braces has a value.
#[doc(hidden)]
pub const fn covers(text: &str, values: &[&str]) -> bool {
    let text = text.as_bytes();
    let mut i = 0;
    while i < text.len() {
        if let Some(end) = name_end(text, i) {
            let mut known = false;
            let mut v = 0;
            while v < values.len() {
                known = known || same(text, i + 1, end, values[v].as_bytes());
                v += 1;
            }
            if !known {
                return false;
            }
            i = end;
        }
        i += 1;
    }
    true
}

const fn names(text: &str, value: &str) -> bool {
    let text = text.as_bytes();
    let mut i = 0;
    while i < text.len() {
        if let Some(end) = name_end(text, i) {
            if same(text, i + 1, end, value.as_bytes()) {
                return true;
            }
            i = end;
        }
        i += 1;
    }
    false
}

/// Where the name that starts with a brace at `from` ends. A name has small
/// letters, digits and underscores, so `{"city": "Paris"}` holds none.
const fn name_end(text: &[u8], from: usize) -> Option<usize> {
    if text[from] != b'{' {
        return None;
    }
    let mut end = from + 1;
    while end < text.len() && text[end] != b'}' {
        let c = text[end];
        if !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_') {
            return None;
        }
        end += 1;
    }
    if end < text.len() && end > from + 1 {
        Some(end)
    } else {
        None
    }
}

const fn same(text: &[u8], from: usize, to: usize, value: &[u8]) -> bool {
    if to - from != value.len() {
        return false;
    }
    let mut i = 0;
    while i < value.len() {
        if text[from + i] != value[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// A text with its first letter as at the start of a sentence, and a period.
pub fn sentence(message: &str) -> String {
    let said = say(message.trim());
    let mut letters = said.chars();
    let first = letters.next().map(char::to_uppercase);
    let mut text: String = first.into_iter().flatten().chain(letters).collect();
    if !text.ends_with(['.', '!', '?', '…']) {
        text.push('.');
    }
    text
}

/// Small letters without accents, so that a search for `informacion` finds
/// `Información`.
pub fn folded(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    for letter in text.chars().flat_map(char::to_lowercase) {
        plain.push_str(match letter {
            'á' | 'à' | 'â' | 'ã' | 'ä' => "a",
            'ç' => "c",
            'é' | 'è' | 'ê' | 'ë' => "e",
            'í' | 'ì' | 'î' | 'ï' => "i",
            'ñ' => "n",
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => "o",
            'ú' | 'ù' | 'û' | 'ü' => "u",
            'ÿ' => "y",
            'ß' => "ss",
            'œ' => "oe",
            'æ' => "ae",
            // A keyboard gives the straight apostrophe and the plain space.
            '’' => "'",
            '\u{a0}' | '\u{202f}' => " ",
            // What an accent leaves behind when it is a character of its own.
            '\u{300}'..='\u{36f}' => "",
            other => {
                plain.push(other);
                continue;
            }
        });
    }
    plain
}

#[cfg(test)]
mod tests;
