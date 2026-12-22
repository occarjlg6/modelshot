//! The user manual. One Markdown text, `docs/MANUAL.md`, is the only source.
//! The desktop shows it beside the option it explains, the command line
//! prints it, `pdf` turns it into a file to keep, and a repository page shows
//! it as it is. So the four can never say different things.
//!
//! A heading is also an address. `### Output token cap` is found at
//! `output-token-cap`, which is the rule of GitHub, so the same link works in
//! all four places.
mod pdf;
mod text;

pub use pdf::pdf;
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
        let blocks: Vec<String> = self.blocks.iter().map(Block::printed).collect();
        format!("{}\n\n{}", self.title, blocks.join("\n\n"))
    }
}

/// Where something stands: a chapter, and one of its sections or its top.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Place {
    pub chapter: usize,
    pub section: Option<usize>,
}

/// A section that answers a search, with the words around the match.
#[derive(Debug, PartialEq, Eq)]
pub struct Hit {
    pub place: Place,
    pub excerpt: String,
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

    /// The sections that hold every word of a search. A word in the title
    /// counts most, then one in the first paragraph, then one anywhere else.
    pub fn search(&self, query: &str) -> Vec<Hit> {
        let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
        if words.is_empty() {
            return Vec::new();
        }
        let mut found = Vec::new();
        for (place, section) in self.sections() {
            let title = section.title.to_lowercase();
            let summary = section.summary().to_lowercase();
            let mut paragraphs = Vec::new();
            for block in &section.blocks {
                block.lines(&mut paragraphs);
            }
            let mut rank = 0;
            for word in &words {
                rank += if title.starts_with(word.as_str()) {
                    0
                } else if title.contains(word.as_str()) {
                    1
                } else if summary.contains(word.as_str()) {
                    4
                } else if paragraphs.iter().any(|p| p.to_lowercase().contains(word)) {
                    9
                } else {
                    rank = usize::MAX;
                    break;
                };
            }
            if rank == usize::MAX {
                continue;
            }
            // The paragraph with the most of the words shows why it is here.
            let held = |p: &String| {
                let p = p.to_lowercase();
                words.iter().filter(|w| p.contains(w.as_str())).count()
            };
            let mut best = paragraphs.first();
            for p in &paragraphs {
                if held(p) > best.map_or(0, held) {
                    best = Some(p);
                }
            }
            let excerpt = best.map(|p| around(p, &words)).unwrap_or_default();
            found.push((rank, Hit { place, excerpt }));
        }
        // The sort is stable, so equals stay in reading order.
        found.sort_by_key(|(rank, _)| *rank);
        found.into_iter().map(|(_, hit)| hit).collect()
    }
}

/// About a line of a paragraph, with the first word that was searched for.
fn around(paragraph: &str, words: &[String]) -> String {
    const LENGTH: usize = 130;
    let all: Vec<&str> = paragraph.split_whitespace().collect();
    let hit = all
        .iter()
        .position(|w| {
            let w = w.to_lowercase();
            words.iter().any(|wanted| w.contains(wanted.as_str()))
        })
        .unwrap_or(0);
    let from = hit.saturating_sub(6);
    let mut text = String::new();
    let mut end = from;
    for word in &all[from..] {
        if !text.is_empty() && text.chars().count() + word.chars().count() > LENGTH {
            break;
        }
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(word);
        end += 1;
    }
    let start = if from > 0 { "… " } else { "" };
    let rest = if end < all.len() { " …" } else { "" };
    format!("{start}{text}{rest}")
}

#[cfg(test)]
mod tests;
