//! The translations, read once from the files that are part of the program.
use crate::Language;
use serde::Deserialize;
use std::{collections::HashMap, sync::LazyLock};

/// One language: the English text, and what it is in that language.
#[derive(Deserialize)]
#[serde(transparent)]
pub struct Texts(HashMap<String, Text>);

#[derive(Deserialize)]
#[serde(untagged)]
pub enum Text {
    Plain(String),
    Counted(Forms),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Forms {
    pub one: String,
    pub other: String,
}

impl Texts {
    pub fn plain(&self, key: &str) -> Option<&str> {
        match self.0.get(key)? {
            Text::Plain(text) => Some(text),
            Text::Counted(_) => None,
        }
    }

    /// Every text with its key. One with a count is there in both forms.
    pub fn all(&self) -> impl Iterator<Item = (&str, &str)> {
        self.0.iter().flat_map(|(key, text)| {
            let (one, other) = match text {
                Text::Plain(text) => (text, None),
                Text::Counted(forms) => (&forms.one, Some(&forms.other)),
            };
            let forms = [Some(one), other].into_iter().flatten();
            forms.map(move |text| (key.as_str(), text.as_str()))
        })
    }

    pub fn forms(&self, key: &str) -> Option<&Forms> {
        match self.0.get(key)? {
            Text::Counted(forms) => Some(forms),
            Text::Plain(_) => None,
        }
    }
}

/// The file of a language. English needs none.
pub fn file(language: Language) -> Option<&'static str> {
    Some(match language {
        Language::English => return None,
        Language::Spanish => include_str!("../texts/es.json"),
        Language::French => include_str!("../texts/fr.json"),
        Language::German => include_str!("../texts/de.json"),
        Language::Portuguese => include_str!("../texts/pt.json"),
        Language::Italian => include_str!("../texts/it.json"),
    })
}

/// The translations of a language. A damaged file cannot get this far,
/// because a test reads all of them. The interface would be in English.
pub fn of(language: Language) -> Option<&'static Texts> {
    static READ: LazyLock<[Option<Texts>; 6]> =
        LazyLock::new(|| Language::ALL.map(|language| serde_json::from_str(file(language)?).ok()));
    READ[language as usize].as_ref()
}

/// What the window says in English instead of a message of another crate. The
/// files and the command line speak of a snapshot, a benchmark and a run, and
/// the window calls them a check and a question set.
pub fn reworded() -> Option<&'static Texts> {
    static READ: LazyLock<Option<Texts>> =
        LazyLock::new(|| serde_json::from_str(include_str!("../texts/en.json")).ok());
    READ.as_ref()
}
