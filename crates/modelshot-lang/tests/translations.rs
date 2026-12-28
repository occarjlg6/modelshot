//! Every text of the application has a translation that says the same in all
//! five languages. What a program can check is checked here: that nothing is
//! missing or left over, that values and names survive, and that a sentence
//! ends as it does in English. Whether it reads well is for a person.
mod source;

use serde_json::Value;
use source::Found;
use std::collections::BTreeMap;

const LANGUAGES: [(&str, &str); 5] = [
    ("es", include_str!("../texts/es.json")),
    ("fr", include_str!("../texts/fr.json")),
    ("de", include_str!("../texts/de.json")),
    ("pt", include_str!("../texts/pt.json")),
    ("it", include_str!("../texts/it.json")),
];

/// Names, units and exact words that no language changes.
const FIXED: [&str; 27] = [
    "Modelshot",
    "The answer is:",
    "SHA-256",
    "GitHub",
    "Docker",
    "Rust",
    "JSON",
    "HTML",
    "CSV",
    "PDF",
    "API",
    "USD",
    "UTC",
    "BBEH",
    "OpenAI",
    "Anthropic",
    "Google",
    "Gemini",
    "OpenRouter",
    "Ollama",
    "GNOME Keyring",
    "MODELSHOT_HOME",
    "preferences.json",
    ".private.json",
    "Holm",
    "McNemar",
    "Direct3D",
];

fn names(text: &str) -> Vec<&str> {
    let mut names: Vec<_> = text
        .split('{')
        .skip(1)
        .filter_map(|rest| rest.split_once('}'))
        .map(|(name, _)| name)
        .filter(|name| {
            !name.is_empty()
                && name
                    .bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
        })
        .collect();
    names.sort_unstable();
    names.dedup();
    names
}

/// The sign that ends a text, whatever a language puts before it.
fn end(text: &str) -> Option<char> {
    text.trim_end()
        .chars()
        .last()
        .filter(|c| ['.', '…', ':', '?', '!'].contains(c))
}

/// What is wrong with one translation of one English text.
fn faults(language: &str, english: &str, text: &str) -> Vec<String> {
    let mut faults = Vec::new();
    let mut fault = |what: String| faults.push(what);
    if text.trim().is_empty() {
        fault("is empty".into());
    }
    let edges = |s: &str| {
        (
            s.starts_with(char::is_whitespace),
            s.ends_with(char::is_whitespace),
        )
    };
    if edges(english) != edges(text) {
        fault("has other spaces at its ends".into());
    }
    if end(english) != end(text) {
        fault(format!("ends in {:?}, not {:?}", end(text), end(english)));
    }
    if english.matches('\n').count() != text.matches('\n').count() {
        fault("has other line breaks".into());
    }
    for word in FIXED {
        if english.contains(word) && !text.contains(word) {
            fault(format!("lost {word:?}"));
        }
    }
    if text.contains("  ") && !english.contains("  ") {
        fault("has two spaces".into());
    }
    if text.contains(" — ") || text.contains(" – ") {
        fault("has a dash where English has none".into());
    }
    let spaced = |sign: char| {
        text.char_indices()
            .filter(move |(_, c)| *c == sign)
            .all(|(at, _)| {
                matches!(
                    text[..at].chars().last(),
                    None | Some('\u{a0}' | '\u{202f}')
                )
            })
    };
    // A colon can also be a part of a time or an address.
    if language == "fr" && !(spaced('?') && spaced('!') && spaced(';')) {
        fault("needs a narrow space (U+202F) before ? ! or ;".into());
    }
    if language != "fr" && [" ?", " !", " ;", " :"].iter().any(|s| text.contains(s)) {
        fault("has a space before a sign".into());
    }
    if language == "es" {
        for (open, close) in [('¿', '?'), ('¡', '!')] {
            if text.matches(open).count() != text.matches(close).count() {
                fault(format!("needs {open} and {close}"));
            }
        }
    }
    faults
}

#[test]
fn every_text_has_a_translation_that_fits() {
    let texts = source::texts();
    let mut wrong = Vec::new();
    for (language, file) in LANGUAGES {
        let entries: BTreeMap<String, Value> =
            serde_json::from_str(file).unwrap_or_else(|e| panic!("texts/{language}.json: {e}"));
        for (
            key,
            Found {
                english,
                one,
                places,
            },
        ) in &texts
        {
            let mut report = |what: &str| {
                wrong.push(format!("{language}  {key:?} {what}  ({})", places[0]));
            };
            let mut check = |english: &str, text: &str, form: &str| {
                // A short month ends in a period where the language wants one.
                let short = key.ends_with("|month") || key.ends_with("{month}");
                let month = text.strip_suffix('.').filter(|_| short);
                let text = month.unwrap_or(text);
                for fault in faults(language, english, text) {
                    report(&format!("{form}{fault}"));
                }
            };
            match (entries.get(key), one) {
                (None, _) => report("has no translation"),
                (Some(Value::String(text)), None) => {
                    check(english, text, "");
                    if names(english) != names(text) {
                        report("has other names in braces");
                    }
                }
                (Some(Value::Object(forms)), Some(one)) => {
                    let form = |name: &str| forms.get(name).and_then(Value::as_str);
                    let (Some(single), Some(more), 2) = (form("one"), form("other"), forms.len())
                    else {
                        report("needs the forms \"one\" and \"other\" and no other");
                        continue;
                    };
                    check(one, single, "for one ");
                    check(english, more, "for more ");
                    // The number may be a word, or left out, when it is one.
                    let without = |text| {
                        let mut names = names(text);
                        names.retain(|name| *name != "n");
                        names
                    };
                    if names(english) != names(more) || without(one) != without(single) {
                        report("has other names in braces");
                    }
                }
                (Some(_), Some(_)) => report("needs two forms, because it has a count"),
                (Some(_), None) => report("needs one text, because it has no count"),
            }
        }
        for key in entries.keys().filter(|key| !texts.contains_key(*key)) {
            wrong.push(format!(
                "{language}  {key:?} is no text of the application any more"
            ));
        }
        // Sorted files merge without conflicts and show where to look.
        let sorted = serde_json::to_string_pretty(&entries).unwrap() + "\n";
        if sorted != file.replace("\r\n", "\n") {
            wrong.push(format!(
                "{language}  texts/{language}.json is not sorted. Run the example `texts`."
            ));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} texts need attention. docs/TRANSLATION.md says what to do.\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// The words of the window for the messages of the other crates. Those that say
/// the same in both places need no line.
#[test]
fn the_english_of_the_window_fits_the_messages() {
    let file = include_str!("../texts/en.json");
    let entries: BTreeMap<String, String> = serde_json::from_str(file).unwrap();
    let listed: Vec<_> = include_str!("../texts/messages.txt").lines().collect();
    let mut wrong = Vec::new();
    for (english, text) in &entries {
        if !listed.contains(&english.as_str()) {
            wrong.push(format!("{english:?} is no message any more"));
        }
        if english == text {
            wrong.push(format!("{english:?} says the same"));
        }
        if names(english) != names(text) {
            wrong.push(format!("{text:?} has other names in braces"));
        }
        for fault in faults("en", english, text) {
            wrong.push(format!("{text:?} {fault}"));
        }
    }
    let sorted = serde_json::to_string_pretty(&entries).unwrap() + "\n";
    if sorted != file.replace("\r\n", "\n") {
        wrong.push("texts/en.json is not sorted".into());
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A text that was forgotten would stay in English on every screen.
#[test]
fn every_text_of_the_desktop_is_marked() {
    let unmarked = source::unmarked();
    assert!(
        unmarked.is_empty(),
        "{} texts need t!, plural! or mark!, or same! if no language changes them. \
         docs/TRANSLATION.md says which.\n{}",
        unmarked.len(),
        unmarked.join("\n")
    );
}

#[test]
fn a_poor_translation_is_noticed() {
    let said = |language, english, text| faults(language, english, text).join(", ");
    assert_eq!(said("es", "Read it.", "Léelo."), "");
    assert_eq!(
        said("es", "Read it.", "Léelo"),
        "ends in None, not Some('.')"
    );
    assert_eq!(said("es", "Sure?", "Seguro?"), "needs ¿ and ?");
    assert_eq!(said("fr", "Sure?", "Sûr\u{202f}?"), "");
    assert_ne!(said("fr", "Sure?", "Sûr?"), "");
    assert_ne!(said("de", "Sure?", "Sicher ?"), "");
    assert_eq!(
        said("de", "Paste the API key", "Schlüssel einfügen"),
        "lost \"API\""
    );
    assert_ne!(
        said(
            "it",
            "End with “The answer is: …”",
            "Termina con “La risposta è: …”"
        ),
        ""
    );
}

/// Prompts, grades and files are the same in every language, because the
/// crates that make them cannot ask for it.
#[test]
fn only_the_desktop_knows_the_language() {
    let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut knowing = Vec::new();
    for entry in std::fs::read_dir(crates).unwrap() {
        let folder = entry.unwrap().path();
        if let Ok(manifest) = std::fs::read_to_string(folder.join("Cargo.toml"))
            && manifest
                .lines()
                .any(|line| line.starts_with("modelshot-lang"))
        {
            knowing.push(folder.file_name().unwrap().to_owned());
        }
    }
    knowing.retain(|name| name != "modelshot-desktop");
    assert!(
        knowing.is_empty(),
        "{knowing:?} should not depend on the language"
    );
}

/// The English of the other crates is recognized by its words, so each error
/// has to be in the list exactly as it is written there.
#[test]
fn every_error_of_the_other_crates_is_in_the_list() {
    let words = |text: &str| -> Vec<String> {
        let mut rest = text;
        let mut words = vec![String::new()];
        while let Some(at) = rest.find('{') {
            let Some(length) = rest[at..].find('}') else {
                break;
            };
            let quoted = rest[..at].ends_with('"');
            let before = rest[..at].strip_suffix('"').unwrap_or(&rest[..at]);
            words.last_mut().unwrap().push_str(before);
            words.push(String::new());
            rest = &rest[at + length + 1..];
            if quoted {
                rest = rest.strip_prefix('"').unwrap_or(rest);
            }
        }
        words.last_mut().unwrap().push_str(rest);
        words
    };
    let texts = source::texts();
    let known: Vec<_> = texts.values().map(|found| words(&found.english)).collect();
    let missing: Vec<_> = source::errors()
        .into_iter()
        // One that passes on another message as it is has no words.
        .filter(|(_, text)| !words(text).concat().is_empty() && !known.contains(&words(text)))
        // One of several lines lists files below a sentence. Only a command
        // makes it, about a name that somebody typed there.
        .filter(|(_, text)| !text.contains('\n'))
        .map(|(place, text)| format!("{place}: {text}"))
        .collect();
    assert!(
        missing.is_empty(),
        "add these to texts/messages.txt, with a name for each part that changes:\n{}",
        missing.join("\n")
    );
}
