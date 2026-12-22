//! Finding the section that answers a question, however it is asked: with a
//! word, with the name of a button or as a whole question.
use crate::{Manual, Place};

/// A section that answers a search, with the words around the match.
#[derive(Debug, PartialEq, Eq)]
pub struct Hit {
    pub place: Place,
    pub excerpt: String,
    /// Whether the section holds every word and not only the most of them.
    pub whole: bool,
}

/// A small letter without its accent, because people leave accents out when
/// they search. Two letters in one count as two.
fn fold(c: char, into: &mut String) {
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' => into.push('a'),
        'ç' => into.push('c'),
        'é' | 'è' | 'ê' | 'ë' => into.push('e'),
        'í' | 'ì' | 'î' | 'ï' => into.push('i'),
        'ñ' => into.push('n'),
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => into.push('o'),
        'ú' | 'ù' | 'û' | 'ü' => into.push('u'),
        'ý' | 'ÿ' => into.push('y'),
        'œ' => into.push_str("oe"),
        'æ' => into.push_str("ae"),
        'ß' => into.push_str("ss"),
        c => into.push(c),
    }
}

/// The words of a text in small letters, without accents and punctuation.
fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut plain = String::with_capacity(word.len());
            for c in word.chars().flat_map(char::to_lowercase) {
                fold(c, &mut plain);
            }
            plain
        })
        .collect()
}

/// The words that say something, or all of them where none does. Without the
/// others "write my own questions" is the same as "write your own questions".
fn telling(text: &str, fillers: &[&str]) -> Vec<String> {
    let all = words(text);
    let tells = |word: &&String| !fillers.contains(&word.as_str());
    let telling: Vec<String> = all.iter().filter(tells).cloned().collect();
    if telling.is_empty() { all } else { telling }
}

/// What to look for. The plural finds the singular as well.
fn wanted(query: &str, fillers: &[&str]) -> Vec<String> {
    let mut wanted = telling(query, fillers);
    for word in &mut wanted {
        if word.chars().count() > 3 && word.ends_with('s') {
            word.pop();
        }
    }
    wanted
}

/// A word matches at its start, so "schedul" finds "schedule" and "rate" does
/// not find "generated". One letter has to be the whole word.
fn matches(word: &str, wanted: &str) -> bool {
    if wanted.chars().count() == 1 {
        word == wanted
    } else {
        word.starts_with(wanted)
    }
}

fn holds(text: &[String], wanted: &str) -> bool {
    text.iter().any(|word| matches(word, wanted))
}

/// Whether the words stand there one after the other.
fn says(text: &[String], phrase: &[String]) -> bool {
    phrase.len() > 1
        && text
            .windows(phrase.len())
            .any(|part| part.iter().zip(phrase).all(|(a, b)| matches(a, b)))
}

impl Manual {
    /// The sections that hold the most words of a search. A word in the title
    /// counts most, then one in the name of the chapter, in the first
    /// paragraph and anywhere else. The words in the same order, as in a
    /// message that somebody copied, count more than the same words apart.
    pub fn search(&self, query: &str) -> Vec<Hit> {
        let fillers = self.language.fillers;
        let wanted = wanted(query, fillers);
        let phrase = telling(query, fillers);
        let mut found = Vec::new();
        for (place, section) in self.sections() {
            let title = words(&section.title);
            let chapter = words(&self.chapters[place.chapter].title);
            let summary = words(&section.summary());
            let mut lines = Vec::new();
            for block in &section.blocks {
                block.lines(&mut lines);
            }
            let read: Vec<Vec<String>> = lines.iter().map(|line| telling(line, fillers)).collect();
            let mut held = 0;
            let mut rank = 0;
            for word in &wanted {
                rank += if title.first().is_some_and(|first| matches(first, word)) {
                    0
                } else if holds(&title, word) {
                    1
                } else if holds(&chapter, word) {
                    3
                } else if holds(&summary, word) {
                    4
                } else if read.iter().any(|line| holds(line, word)) {
                    9
                } else {
                    continue;
                };
                held += 1;
            }
            if held == 0 {
                continue;
            }
            if says(&telling(&section.title, fillers), &phrase) {
                rank -= 6;
            } else if read.iter().any(|line| says(line, &phrase)) {
                rank -= 5;
            }
            // The paragraph with the most of the words shows why it is here.
            let score = |line: &[String]| {
                let held = wanted.iter().filter(|word| holds(line, word)).count();
                (says(line, &phrase), held)
            };
            let mut best = 0;
            for (i, line) in read.iter().enumerate() {
                if score(line) > score(&read[best]) {
                    best = i;
                }
            }
            let excerpt = lines
                .get(best)
                .map(|line| around(line, &wanted, &phrase, fillers));
            let excerpt = excerpt.unwrap_or_default();
            let whole = held == wanted.len();
            let hit = Hit {
                place,
                excerpt,
                whole,
            };
            found.push((held, rank, hit));
        }
        let most = found.iter().map(|(held, ..)| *held).max();
        found.retain(|(held, ..)| Some(*held) == most);
        // The sort is stable, so equals stay in reading order.
        found.sort_by_key(|(_, rank, _)| *rank);
        found.into_iter().map(|(.., hit)| hit).collect()
    }
}

/// About a line of a paragraph, with the first word that was searched for, or
/// the whole phrase where it is there.
fn around(paragraph: &str, wanted: &[String], phrase: &[String], fillers: &[&str]) -> String {
    const LENGTH: usize = 130;
    let all: Vec<&str> = paragraph.split_whitespace().collect();
    let begins = |i: &usize| {
        let rest = telling(&all[*i..].join(" "), fillers);
        phrase.len() > 1 && rest.len() >= phrase.len() && says(&rest[..phrase.len()], phrase)
    };
    let holds = |word: &&str| {
        words(word)
            .iter()
            .any(|w| wanted.iter().any(|x| matches(w, x)))
    };
    let hit = (0..all.len())
        .find(begins)
        .or_else(|| all.iter().position(holds))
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
