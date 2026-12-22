//! The user manual. One Markdown text, `docs/MANUAL.md`, is the only source.
//! The desktop shows it beside the option it explains, the command line
//! prints it, `pdf` turns it into a file to keep, and a repository page shows
//! it as it is. So the four can never say different things.
//!
//! A heading is also an address. `### Output token cap` is found at
//! `output-token-cap`, which is the rule of GitHub, so the same link works in
//! all four places.
mod language;
mod pdf;
mod search;
mod text;

pub use language::{ENGLISH, FRENCH, GERMAN, ITALIAN, Language, PORTUGUESE, SPANISH};
pub use pdf::pdf;
pub use search::Hit;
pub use text::{Block, Span, address, plain};

use std::collections::BTreeMap;
use std::sync::{LazyLock, OnceLock};

/// The text as it is written, for whoever wants to read the source.
pub const SOURCE: &str = include_str!("../../../docs/MANUAL.md");

static MANUAL: LazyLock<Manual> = LazyLock::new(|| Manual::read(SOURCE));

/// The manual of this version of Modelshot, in English.
pub fn manual() -> &'static Manual {
    &MANUAL
}

/// The translations, by the code of the language. Each one has the headings
/// of the original in the same order.
const TRANSLATIONS: [(&str, &Language, &str); 5] = [
    ("es", &SPANISH, include_str!("../../../docs/manual/es.md")),
    ("fr", &FRENCH, include_str!("../../../docs/manual/fr.md")),
    ("de", &GERMAN, include_str!("../../../docs/manual/de.md")),
    (
        "pt",
        &PORTUGUESE,
        include_str!("../../../docs/manual/pt.md"),
    ),
    ("it", &ITALIAN, include_str!("../../../docs/manual/it.md")),
];

/// The manual in the language with this code. The places are the same in all
/// of them. A language without a manual reads the original, and so would one
/// whose text is damaged, which the tests do not let through.
pub fn manual_in(code: &str) -> &'static Manual {
    static READ: [OnceLock<Option<Manual>>; TRANSLATIONS.len()] =
        [const { OnceLock::new() }; TRANSLATIONS.len()];
    let found = TRANSLATIONS.iter().zip(&READ).find(|(t, _)| t.0 == code);
    found
        .and_then(|((_, language, source), read)| {
            read.get_or_init(|| Manual::translated(source, manual(), language).ok())
                .as_ref()
        })
        .unwrap_or(manual())
}

/// The address of every part of the original, with a number made from its
/// text. `docs/manual/follows.txt` keeps the numbers that the translations
/// were made from, so a test can name each part that has changed since.
pub fn fingerprints() -> Vec<(String, String)> {
    let mut found: Vec<(String, u64)> = Vec::new();
    let mut code = false;
    for line in SOURCE.lines() {
        code ^= line.starts_with("```");
        let heading = ["# ", "## ", "### "]
            .iter()
            .find_map(|mark| line.strip_prefix(mark));
        // In an example the same sign begins a comment.
        if let Some(title) = heading.filter(|_| !code) {
            // The start value and the factor of the hash FNV-1a.
            found.push((address(title.trim()), 0xcbf2_9ce4_8422_2325));
        }
        let Some((_, sum)) = found.last_mut() else {
            continue;
        };
        for byte in line.trim_end().bytes().chain(*b"\n") {
            *sum = (*sum ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    let parts = found.into_iter();
    parts.map(|(at, sum)| (at, format!("{sum:016x}"))).collect()
}

#[derive(Debug, PartialEq, Eq)]
pub struct Manual {
    pub title: String,
    pub intro: Vec<Block>,
    pub chapters: Vec<Chapter>,
    pub language: &'static Language,
    /// Every address, so that a screen full of signs is cheap to draw.
    places: BTreeMap<String, Place>,
    /// Made by the first search.
    indexed: OnceLock<Vec<search::Indexed>>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Chapter {
    pub title: String,
    pub address: String,
    pub intro: Vec<Block>,
    pub sections: Vec<Section>,
}

impl Chapter {
    /// The chapter for a terminal: its first words, and what each of its
    /// sections is about.
    pub fn printed(&self) -> String {
        let mut text = printed(&self.title, &self.intro);
        for section in &self.sections {
            text += &format!("\n\n{}\n{}", section.title, section.summary());
        }
        text
    }

    /// The chapter for a terminal with all of its sections.
    pub fn whole(&self) -> String {
        let mut text = printed(&self.title, &self.intro);
        for section in &self.sections {
            text += &format!("\n\n{}", section.printed());
        }
        text + "\n"
    }
}

fn printed(title: &str, blocks: &[Block]) -> String {
    let blocks = blocks.iter().map(Block::printed);
    let parts: Vec<String> = std::iter::once(title.to_owned()).chain(blocks).collect();
    parts.join("\n\n")
}

/// What one "?" opens: everything there is to say about one option or page.
#[derive(Debug, PartialEq, Eq)]
pub struct Section {
    pub title: String,
    pub address: String,
    pub blocks: Vec<Block>,
}

impl Section {
    /// The first paragraph, which answers the question in a sentence or two.
    pub fn summary(&self) -> String {
        match self.blocks.first() {
            Some(Block::Paragraph(spans)) => plain(spans),
            _ => String::new(),
        }
    }

    /// The section without any styling, for a terminal.
    pub fn printed(&self) -> String {
        printed(&self.title, &self.blocks)
    }
}

/// Where something stands: a chapter, and one of its sections or its top.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Place {
    pub chapter: usize,
    pub section: Option<usize>,
}

impl Manual {
    pub fn read(source: &str) -> Self {
        let mut manual = text::read(source);
        manual.index();
        manual
    }

    /// A translation. Its headings stand in the order of the original and
    /// keep the addresses of the original, so every "?" and every link leads
    /// to the same section in all languages. A heading more or less would
    /// send readers to the wrong one, so that is an error, and so is a link
    /// that leads nowhere.
    pub fn translated(
        source: &str,
        original: &Manual,
        language: &'static Language,
    ) -> Result<Self, String> {
        let mut manual = text::read(source);
        manual.language = language;
        let (has, needs) = (manual.chapters.len(), original.chapters.len());
        if has != needs {
            return Err(format!("{has} chapters instead of {needs}"));
        }
        for (chapter, from) in manual.chapters.iter_mut().zip(&original.chapters) {
            let (has, needs) = (chapter.sections.len(), from.sections.len());
            if has != needs {
                return Err(format!(
                    "{:?} has {has} sections, and {:?} has {needs}",
                    chapter.title, from.title
                ));
            }
            chapter.address.clone_from(&from.address);
            for (section, from) in chapter.sections.iter_mut().zip(&from.sections) {
                section.address.clone_from(&from.address);
            }
        }
        manual.index();
        match manual.broken_link() {
            Some(link) => Err(link),
            None => Ok(manual),
        }
    }

    fn index(&mut self) {
        self.places.clear();
        for (chapter, c) in self.chapters.iter().enumerate() {
            let named = std::iter::once((None, &c.address));
            let sections = c.sections.iter().enumerate();
            for (section, address) in named.chain(sections.map(|(i, s)| (Some(i), &s.address))) {
                // The first one keeps an address that is used twice.
                let place = Place { chapter, section };
                self.places.entry(address.clone()).or_insert(place);
            }
        }
    }

    /// The first link that leads neither to a section nor to the web.
    fn broken_link(&self) -> Option<String> {
        let mut all = vec![(&self.title, &self.intro)];
        for chapter in &self.chapters {
            all.push((&chapter.title, &chapter.intro));
            all.extend(chapter.sections.iter().map(|s| (&s.title, &s.blocks)));
        }
        for (title, blocks) in all {
            for span in blocks.iter().flat_map(Block::runs).flatten() {
                let Span::Link { text, target } = span else {
                    continue;
                };
                let known = match target.strip_prefix('#') {
                    Some(name) => self.find(name).is_some(),
                    None => target.starts_with("https://"),
                };
                if !known {
                    return Some(format!("{title:?}: the link {text:?} leads to {target:?}"));
                }
            }
        }
        None
    }

    /// The place with an address, with or without its number sign.
    pub fn find(&self, wanted: &str) -> Option<Place> {
        self.places.get(wanted.trim_start_matches('#')).copied()
    }

    pub fn section(&self, place: Place) -> Option<&Section> {
        self.chapters
            .get(place.chapter)?
            .sections
            .get(place.section?)
    }

    /// Every section, in reading order.
    pub fn sections(&self) -> impl Iterator<Item = (Place, &Section)> {
        self.chapters.iter().enumerate().flat_map(|(chapter, c)| {
            c.sections.iter().enumerate().map(move |(i, s)| {
                let section = Some(i);
                (Place { chapter, section }, s)
            })
        })
    }
}

#[cfg(test)]
mod tests;
