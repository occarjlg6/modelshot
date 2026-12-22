//! The user manual. One Markdown text, `docs/MANUAL.md`, is the only source.
//! The desktop shows it beside the option it explains, the command line
//! prints it, `pdf` turns it into a file to keep, and a repository page shows
//! it as it is. So the four can never say different things.
//!
//! A heading is also an address. `### Output token cap` is found at
//! `output-token-cap`, which is the rule of GitHub, so the same link works in
//! all four places.
mod pdf;
mod search;
mod text;

pub use pdf::pdf;
pub use search::Hit;
pub use text::{Block, Span, address, plain};

use std::collections::BTreeMap;
use std::sync::LazyLock;

/// The text as it is written, for whoever wants to read the source.
pub const SOURCE: &str = include_str!("../../../docs/MANUAL.md");

static MANUAL: LazyLock<Manual> = LazyLock::new(|| Manual::read(SOURCE));

/// The manual of this version of Modelshot.
pub fn manual() -> &'static Manual {
    &MANUAL
}

#[derive(Debug, PartialEq, Eq)]
pub struct Manual {
    pub title: String,
    pub intro: Vec<Block>,
    pub chapters: Vec<Chapter>,
    /// Every address, so that a screen full of signs is cheap to draw.
    places: BTreeMap<String, Place>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Chapter {
    pub title: String,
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
    pub blocks: Vec<Block>,
}

impl Section {
    pub fn address(&self) -> String {
        address(&self.title)
    }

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
        let mut places = BTreeMap::new();
        for (chapter, c) in manual.chapters.iter().enumerate() {
            let named = std::iter::once((None, address(&c.title)));
            let sections = c.sections.iter().enumerate();
            for (section, address) in named.chain(sections.map(|(i, s)| (Some(i), s.address()))) {
                // The first one keeps an address that is used twice.
                places.entry(address).or_insert(Place { chapter, section });
            }
        }
        manual.places = places;
        manual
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
