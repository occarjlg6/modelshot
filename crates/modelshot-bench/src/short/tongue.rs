//! The language of a question. "an" stands for a place in German and is an article in
//! English, and "a Roma" says where somebody goes only in some languages.
use std::{collections::HashMap, sync::OnceLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tongue {
    English,
    German,
    French,
    Spanish,
    Portuguese,
    Italian,
}

/// Words that few of the other languages have.
const WORDS: [(Tongue, &str); 6] = [
    (
        Tongue::English,
        "the who what which where when how whose whom why is are was were does did of and has have \
         had it to at for by from be",
    ),
    (
        Tongue::German,
        "wer wie was wann wo wen wem wohin woher welche welcher welches welchen welchem ist sind \
         der das den dem ein eine und nicht von zu im am nach es hat haben wurde wird auf mit für",
    ),
    (
        Tongue::French,
        "qui quel quelle quels quelles combien où quand comment quoi est et le les des du une \
         dans il elle au aux sur pour sont qu en ont par été son sa ses avec",
    ),
    (
        Tongue::Spanish,
        "qué cuál cuáles cuánto cuánta cuántos cuántas quién quiénes cuándo dónde adónde cómo el \
         los las y es una del está son con en por tiene tienen más fue al su",
    ),
    (
        Tongue::Portuguese,
        "o os as qual quais quanto quanta quantos quantas quem quando onde aonde como é e uma do \
         da dos das em no na não são está com por tem têm mais foi ao pelo pela seu sua",
    ),
    (
        Tongue::Italian,
        "il lo gli che quale quali chi quanto quanta quanti quante quando dove come è e una del \
         della di nel nella sono con cosa ha hanno più suo sua dal dalla",
    ),
];

impl Tongue {
    /// The one with most of its words in a question in small letters.
    pub(super) fn of(question: &str) -> Option<Self> {
        // Modelshot adds a line in English to a question in any language.
        let lines = question
            .split('\n')
            .filter(|line| !line.contains("answer is"));
        let lines: Vec<&str> = lines.collect();
        let asks = |line: &&&str| line.contains('?');
        let last = lines.iter().rev().find(asks).and_then(|line| {
            let line = &line[..line.rfind('?')?];
            line.rsplit(['.', '?', '!']).next()
        });
        last.and_then(|sentence| Self::most(&[sentence]))
            .or_else(|| Self::most(&lines))
    }

    fn most(texts: &[&str]) -> Option<Self> {
        // The languages that have a word.
        static KNOWN: OnceLock<HashMap<&str, [bool; WORDS.len()]>> = OnceLock::new();
        let known = KNOWN.get_or_init(|| {
            let mut known: HashMap<_, [bool; WORDS.len()]> = HashMap::new();
            for (at, (_, words)) in WORDS.iter().enumerate() {
                for word in words.split_whitespace() {
                    known.entry(word).or_default()[at] = true;
                }
            }
            known
        });
        let mut counts = WORDS.map(|(tongue, _)| (0, tongue));
        let words = texts
            .iter()
            .flat_map(|text| text.split(|c: char| !c.is_alphabetic()));
        for has in words.filter_map(|word| known.get(word)) {
            for ((count, _), has) in counts.iter_mut().zip(has) {
                *count += usize::from(*has);
            }
        }
        counts.sort_by_key(|(count, _)| std::cmp::Reverse(*count));
        (counts[0].0 > counts[1].0).then_some(counts[0].1)
    }
}
