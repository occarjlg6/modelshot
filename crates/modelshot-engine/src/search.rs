//! Looking for words in recorded text, the same way in both clients. Upper
//! and lower case, accents and the kind of white space do not matter, and
//! every place that is found keeps its position in the original text.
use crate::names::readable;
use modelshot_core::{
    bench::Track,
    study::{Observation, Record},
};
use std::ops::Range;

/// Text to look for.
#[derive(Clone, PartialEq, Debug)]
pub struct Needle {
    phrase: Vec<char>,
    words: Vec<Vec<char>>,
}

/// One letter as it is compared. It stays one letter, so that no position
/// moves.
fn fold(c: char) -> char {
    let c = match c {
        c if c.is_ascii() => c.to_ascii_lowercase(),
        c => c.to_lowercase().next().unwrap_or(c),
    };
    match c {
        c if c.is_whitespace() => ' ',
        // The Greek small sigma has a second form at the end of a word.
        'ς' => 'σ',
        'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => 'a',
        'ç' | 'ć' | 'č' => 'c',
        'ď' => 'd',
        'é' | 'è' | 'ê' | 'ë' | 'ē' | 'ė' | 'ę' | 'ě' => 'e',
        'ğ' => 'g',
        'í' | 'ì' | 'î' | 'ï' | 'ī' | 'į' => 'i',
        'ľ' => 'l',
        'ñ' | 'ń' | 'ň' => 'n',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' | 'ō' | 'ő' => 'o',
        'ř' => 'r',
        'ś' | 'š' | 'ş' | 'ș' => 's',
        'ť' | 'ţ' | 'ț' => 't',
        'ú' | 'ù' | 'û' | 'ü' | 'ū' | 'ů' | 'ű' | 'ų' => 'u',
        'ý' | 'ÿ' => 'y',
        'ź' | 'ž' | 'ż' => 'z',
        c => c,
    }
}

/// How many bytes at the start of `text` match.
fn starts(text: &str, wanted: &[char]) -> Option<usize> {
    let mut chars = text.chars();
    let mut end = 0;
    for w in wanted {
        let c = chars.next()?;
        if fold(c) != *w {
            return None;
        }
        end += c.len_utf8();
    }
    Some(end)
}

fn places(text: &str, wanted: &[char]) -> Vec<Range<usize>> {
    let mut found: Vec<Range<usize>> = Vec::new();
    for (at, _) in text.char_indices() {
        if found.last().is_none_or(|last| last.end <= at)
            && let Some(length) = starts(&text[at..], wanted)
        {
            found.push(at..at + length);
        }
    }
    found
}

fn holds(text: &str, wanted: &[char]) -> bool {
    text.char_indices()
        .any(|(at, _)| starts(&text[at..], wanted).is_some())
}

/// Whether a name holds what was typed, letter by letter. Nothing typed is in
/// every name.
pub fn contains(name: &str, typed: &str) -> bool {
    let typed: Vec<char> = typed.trim().chars().map(fold).collect();
    typed.is_empty() || holds(name, &typed)
}

impl Needle {
    /// Nothing under two letters, which would match almost everywhere.
    pub fn new(query: &str) -> Option<Self> {
        let words: Vec<Vec<char>> = query
            .split_whitespace()
            .map(|word| word.chars().map(fold).collect())
            .collect();
        let phrase = words.join(&' ');
        (phrase.len() > 1).then_some(Self { phrase, words })
    }

    /// Only the whole phrase, for texts that hold it.
    fn exact(mut self) -> Self {
        self.words.clear();
        self
    }

    /// Where the text holds the whole phrase, or else any of its words.
    pub fn find(&self, text: &str) -> Vec<Range<usize>> {
        let whole = places(text, &self.phrase);
        if !whole.is_empty() || self.words.len() < 2 {
            return whole;
        }
        let words = self.words.iter().filter(|word| word.len() > 1);
        let mut all: Vec<_> = words.flat_map(|word| places(text, word)).collect();
        all.sort_by_key(|range| range.start);
        let mut end = 0;
        all.retain(|range| {
            let apart = range.start >= end;
            if apart {
                end = range.end;
            }
            apart
        });
        all
    }

    /// Whether these texts together hold every word.
    pub fn within(&self, texts: &[&str]) -> bool {
        let holds = |word: &[char]| texts.iter().any(|text| holds(text, word));
        self.words.iter().all(|word| holds(word))
    }
}

/// The recorded text that holds the words.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    Question,
    Expected,
    /// The answer of the baseline, and the later one.
    Before,
    After,
    /// The answer of a snapshot by itself.
    Response,
}

/// An answer that holds what was looked for.
#[derive(Clone, PartialEq, Debug)]
pub struct Hit {
    pub id: String,
    pub attempt: u8,
    pub category: String,
    pub skill: String,
    /// The answer is one of a pair, and both were read.
    pub paired: bool,
    /// The first text with the words, unless only a name holds them.
    pub quote: Option<Quote>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Quote {
    pub part: Part,
    /// One line around the words.
    pub text: String,
    /// Where they stand in that line.
    pub marked: Range<usize>,
    /// What to look for in the whole text.
    pub needle: Needle,
}

/// One line around a match: `… the words before it and after`.
fn around(text: &str, range: &Range<usize>) -> (String, Range<usize>) {
    const BEFORE: usize = 18;
    const AFTER: usize = 60;
    let from = text[..range.start]
        .char_indices()
        .rev()
        .take(BEFORE)
        .last()
        .map_or(range.start, |(at, _)| at);
    // Start at a word, unless all of it belongs to one.
    let from = match text[from..range.start].find(char::is_whitespace) {
        Some(gap) if from > 0 => from + gap,
        _ => from,
    };
    let flat = |text: &str| -> String {
        let mut line = String::new();
        for c in text.chars() {
            if !c.is_whitespace() {
                line.push(c);
            } else if !line.ends_with(' ') {
                line.push(' ');
            }
        }
        line
    };
    let mut line = String::from(if from > 0 { "…" } else { "" });
    line += flat(&text[from..range.start]).trim_start();
    let start = line.len();
    line += &flat(&text[range.clone()]);
    let end = line.len();
    let rest: String = text[range.end..].chars().take(AFTER).collect();
    line += &flat(&rest);
    (line, start..end)
}

/// The answers that hold every word, at most `most`, and whether there are
/// more. Those with the whole phrase come first. With a baseline, the answers
/// to the same question are read together.
pub fn answers(
    latest: &Record,
    baseline: Option<&Record>,
    needle: &Needle,
    most: usize,
) -> (Vec<Hit>, bool) {
    let (mut exact, mut loose) = (Vec::new(), Vec::new());
    let mut more = false;
    let mut before = baseline.map(|record| record.run().rows());
    for (task, observation) in latest.run().rows() {
        let old = before.as_mut().and_then(Iterator::next);
        // A comparison lists only the questions that both runs asked. The
        // others are read in the open snapshot by itself.
        let paired = baseline.is_some() && task.track == Track::Replay;
        let old = old.filter(|_| paired);
        let raw = |o: &Observation| o.response.raw.clone();
        let after = raw(observation).unwrap_or_default();
        let old = old.and_then(|(_, o)| raw(o)).unwrap_or_default();
        let last = if paired { Part::After } else { Part::Response };
        let parts = [
            (Part::Question, task.prompt.as_str()),
            (Part::Expected, task.reference.as_str()),
            (Part::Before, old.as_str()),
            (last, after.as_str()),
        ];
        let (category, skill) = (readable(&task.category), readable(&task.skill));
        let mut texts = vec![task.id.as_str(), &category, &skill];
        texts.extend(parts.iter().map(|(_, text)| *text));
        if !needle.within(&texts) {
            continue;
        }
        let whole = parts.iter().any(|(_, text)| holds(text, &needle.phrase));
        let first = whole || texts[..3].iter().any(|text| holds(text, &needle.phrase));
        let found = if first { &mut exact } else { &mut loose };
        if found.len() == most {
            more = true;
            continue;
        }
        let needle = if whole {
            needle.clone().exact()
        } else {
            needle.clone()
        };
        let place = parts.iter().find_map(|(part, text)| {
            let range = needle.find(text).into_iter().next()?;
            Some((*part, around(text, &range)))
        });
        found.push(Hit {
            id: task.id.clone(),
            attempt: observation.attempt,
            category,
            skill,
            paired,
            quote: place.map(|(part, (text, marked))| Quote {
                part,
                text,
                marked,
                needle,
            }),
        });
    }
    exact.append(&mut loose);
    more |= exact.len() > most;
    exact.truncate(most);
    (exact, more)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accents_and_case_never_hide_a_word_or_move_its_place() {
        let needle = Needle::new("ANALISIS").unwrap();
        for text in ["un análisis útil", "un Analisis útil"] {
            let found = needle.find(text);
            assert_eq!(found.len(), 1, "{text}");
            assert_eq!(text[found[0].clone()].chars().count(), 8);
        }
        let text = "El año en São Paulo";
        for (typed, whole) in [("ano", "año"), ("AÑO", "año"), ("sao paulo", "São Paulo")] {
            let found = Needle::new(typed).unwrap().find(text);
            assert_eq!(&text[found[0].clone()], whole);
        }
        assert!(contains("Lógica en español", "logica EN espanol"));
        assert!(contains("anything", "  "));
        assert!(!contains("Lógica", "música"));
        assert!(Needle::new("a").is_none());
    }

    #[test]
    fn a_line_is_read_around_the_words() {
        let text = "The first line\nand then the total is 85 minutes in all of them";
        let range = Needle::new("total").unwrap().find(text).remove(0);
        let (line, marked) = around(text, &range);
        assert_eq!(&line[marked], "total");
        assert!(line.starts_with('…') && !line.contains('\n'), "{line}");
    }
}
