//! Every screen in the other languages: longer words in the same room, and
//! nothing that stayed in English.
use super::*;
use modelshot_guide::{Block, Span};
use modelshot_lang::{Language, speak_here, translations};
use std::collections::{HashMap, HashSet};

/// Whether a text of the screen says what this English one does.
pub fn says(text: &str, english: &str) -> bool {
    let mut plain = false;
    let said = translations().any(|(key, translation)| {
        let key = key.split('|').next().unwrap();
        plain |= key == english;
        // The key of a text with a count is its plural.
        let one = key.strip_suffix('s').unwrap_or(key);
        let same = key == english
            || key.contains('{') && (made_from(english, key) || made_from(english, one));
        same && made_from(text, translation)
    });
    // A name, or English itself.
    said || !plain && text == english
}

/// What the simulated models and the built-in questions are called. They stand
/// where the names stand that people give, and give way like them.
const NAMES: [&str; 21] = [
    "All correct",
    "Some incorrect",
    "Some unavailable",
    "Programming",
    "Reasoning",
    "Math",
    "Instructions",
    "Context",
    "Writing",
    "Precedence",
    "Integer reasoning",
    "Rust iterators",
    "JSON constraints",
    "Two hop retrieval",
    "Fictional policy",
    "Grounded explanation",
    "Inventory flow",
    "Rust stdin",
    "Rust repository repair",
    "Spatial reasoning",
    "Temporal sequence",
];

/// How the texts begin that stay as somebody wrote them on these screens, or
/// as they were said before the language was another one.
const WRITTEN: [&str; 11] = [
    "Paris",
    "Everyday questions",
    "Hard reasoning, 30 questions",
    "Complete the fields marked in red.",
    // A skill of the benchmark about dates, not the topic of that name.
    "Time zones",
    "Arrange ABC from left to right.",
    "Arrange ABCD from left to right.",
    "Question  ·  Order the letters ",
    "No clipboard. ",
    "PARTIAL baseline. ",
    "The schedule stopped. A long reason. ",
];

/// Whether a text is a whole label of the interface, which nothing may cut.
pub fn is_label(text: &str) -> bool {
    translations().any(|(key, said)| said == text && !NAMES.contains(&key))
}

/// Whether values in the place of the names in braces give this text. A count
/// has to be a number, and so does the day or the year of a date: any sentence
/// at all would pass for a date otherwise.
fn made_from(text: &str, pattern: &str) -> bool {
    let Some((first, mut rest)) = pattern.split_once('{') else {
        return text == pattern;
    };
    let Some(mut text) = text.strip_prefix(first) else {
        return false;
    };
    while let Some((name, after)) = rest.split_once('}') {
        let (fixed, next) = after.split_once('{').unwrap_or((after, ""));
        // The last words have to be the end, the others stand anywhere.
        let found = match next {
            "" if text.ends_with(fixed) => Some(text.len() - fixed.len()),
            "" => None,
            _ => text.find(fixed),
        };
        let Some(at) = found else { return false };
        let digits = text[..at].chars().all(|c| !c.is_alphabetic());
        // French says "1er" for the first day of a month.
        let number = digits || (name, &text[..at]) == ("day", "1er");
        if matches!(name, "n" | "number" | "day" | "year") && !number {
            return false;
        }
        (text, rest) = (&text[at + fixed.len()..], next);
    }
    true
}

/// The English words of a text that should be in another language, if it has
/// any. What people wrote, such as a question, is no text of the interface.
fn left_in_english(text: &str) -> Option<&'static str> {
    // The list of languages names each by its own word.
    let own = |language: &Language| language.name() == text;
    if WRITTEN.iter().any(|w| text.starts_with(w)) || Language::ALL.iter().any(own) {
        return None;
    }
    // Several languages share words, such as "Status" and "Format".
    if translations().any(|(_, translation)| made_from(text, translation)) {
        return None;
    }
    translations()
        .map(|(key, _)| key.split('|').next().unwrap())
        .find(|key| {
            let letters = |s: &str| s.chars().filter(|c| c.is_alphabetic()).count();
            let mut fixed = 0;
            let mut rest = *key;
            while let Some((before, name)) = rest.split_once('{') {
                fixed += letters(before);
                rest = name.split_once('}').map_or("", |(_, rest)| rest);
            }
            fixed + letters(rest) > 3 && made_from(text, key)
        })
}

/// Where the widest cards end. A column that needs more room than it has
/// pushes its card over the margin of the page.
fn reach(output: &FullOutput, size: Vec2) -> f32 {
    let cards = output.shapes.iter().filter_map(|s| match &s.shape {
        Shape::Rect(r) if (0.45..0.98).contains(&(r.rect.width() / size.x)) => Some(r.rect.right()),
        _ => None,
    });
    cards.fold(0., f32::max)
}

/// The narrow windows, where long words matter, and the usual one.
const NARROW: [Vec2; 4] = [SIZES[0], SIZES[1], WINDOW, window::LEAST];

fn check_language(language: Language) {
    let ctx = test_context();
    let mut wrong = Vec::new();
    // The same words stand on many screens.
    let mut read = HashSet::new();
    each_screen(&Fixture::new(language.code()), &ctx, |screen, app| {
        // The way to a screen is described with its English words.
        for size in NARROW {
            speak_here(Language::English);
            let edge = reach(&settle(app, &ctx, size), size);
            app.interface.language = Some(language.code().into());
            speak_here(language);
            app.shell.book.turn();
            let output = settle(app, &ctx, size);
            let now = reach(&output, size);
            if now > edge + 0.5 {
                let place = format!("{} at {}×{}", screen.name, size.x, size.y);
                wrong.push(format!("{place}: a card ends at {now}, not at {edge}"));
            }
            wrong.extend(problems(screen, size, &output));
            wrong.extend(book::signs(screen, size, &ctx, &output));
            for (_, text, _) in shown(screen, &output, size) {
                let text = text.galley.text();
                if read.insert(text.to_owned())
                    && let Some(english) = left_in_english(text)
                {
                    wrong.push(format!("{}: {text:?} is {english:?}", screen.name));
                }
            }
        }
        speak_here(Language::English);
    });
    assert!(wrong.is_empty(), "{}\n{}", wrong.len(), wrong.join("\n"));
}

// One test for each language, so that they run side by side.
#[test]
fn every_page_fits_in_spanish() {
    check_language(Language::Spanish);
}
#[test]
fn every_page_fits_in_french() {
    check_language(Language::French);
}
#[test]
fn every_page_fits_in_german() {
    check_language(Language::German);
}
#[test]
fn every_page_fits_in_portuguese() {
    check_language(Language::Portuguese);
}
#[test]
fn every_page_fits_in_italian() {
    check_language(Language::Italian);
}

/// Words that the manual has in English in every language, although the window
/// translates them: the exported report, the shared image and the terminal say
/// them so.
const ALWAYS_ENGLISH: [&str; 6] = [
    "Overview",
    "graded",
    "MODELSHOT_HOME must be an absolute path",
    "could not find a user data folder. Set MODELSHOT_HOME",
    "remote access requires explicit --allow-remote",
    "reasoning effort is unsupported by this provider",
];

/// A reader looks on the screen for the words that the manual has in bold.
#[test]
fn the_manual_names_the_words_of_the_screen() {
    let bold = |blocks: &[Block]| -> Vec<String> {
        let spans = blocks.iter().flat_map(Block::runs).flatten();
        let bold = spans.filter_map(|span| match span {
            Span::Bold(text) => Some(text.trim_end_matches(['.', ':']).to_owned()),
            _ => None,
        });
        bold.collect()
    };
    let mut wrong = Vec::new();
    for language in Language::ALL {
        speak_here(language);
        let mut known: HashMap<&str, Vec<&str>> = HashMap::new();
        for (key, text) in translations() {
            let english = key.split('|').next().unwrap();
            let words = known.entry(english.trim_end_matches(['.', ':']));
            words.or_default().push(text.trim_end_matches(['.', ':']));
        }
        let manual = crate::help::manual();
        let sections = modelshot_guide::manual().sections().zip(manual.sections());
        for ((_, original), (_, section)) in sections {
            for (from, to) in original.blocks.iter().zip(&section.blocks) {
                let named = bold(std::slice::from_ref(to));
                for words in bold(std::slice::from_ref(from)) {
                    if let Some(said) = known.get(words.as_str())
                        && !named.iter().any(|name| said.contains(&name.as_str()))
                        && !(ALWAYS_ENGLISH.contains(&words.as_str()) && named.contains(&words))
                    {
                        let code = language.code();
                        let title = &original.title;
                        wrong.push(format!("{code}, {title}: {words:?} is {said:?}"));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}\n{}", wrong.len(), wrong.join("\n"));
}
