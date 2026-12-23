//! What stands around an answer and changes nothing: small words, as in "on
//! Monday" and "the dolphin", and the noun that the question asks for, as in
//! "Box C".
use super::{measure::like, units::plain};

/// Articles of the six languages. "um" stands before a time in German, too.
pub(super) const ARTICLES: [&str; 38] = [
    "the", "a", "an", "el", "la", "los", "las", "un", "una", "unos", "unas", "le", "les", "une",
    "des", "du", "l'", "der", "die", "das", "den", "dem", "ein", "eine", "einen", "einem", "einer",
    "o", "os", "as", "um", "uma", "il", "lo", "i", "gli", "uno", "un'",
];

/// Words for a place or a time, each with its forms that have an article in
/// them. An answer can have one or leave it out, but "in the box" is not "on the
/// box".
pub(super) const PLACES: [&str; 13] = [
    "in im ins nel nello nella nell' nei negli nelle",
    "on",
    "at",
    "to into",
    "en em na nas nos",
    "à al au aux ao aos às ad all' alla allo alle ai agli",
    "am an ans",
    "auf",
    "zu zum zur",
    "bei beim",
    "dans",
    "sur",
    "su sul sull' sulla sullo sui",
];

/// Words that only a Portuguese question has. Its "no" is "in the".
pub(super) const PORTUGUESE: [&str; 18] = [
    "é", "não", "são", "quem", "quais", "onde", "quantos", "quantas", "uma", "ao", "aos", "ela",
    "foi", "tem", "há", "pelo", "pela", "você",
];

/// The same for words that a question has to have, too, as in "From whom is the
/// letter?".
const REPEATED: [&str; 19] = [
    "from",
    "for",
    "of",
    "by",
    "with",
    "de del d' della dell' dei",
    "para",
    "por",
    "con",
    "von vom",
    "für",
    "mit",
    "aus",
    "di",
    "da dal dalla",
    "per",
    "pour",
    "avec",
    "com",
];

/// Words of questions about a language. Small words can be the answer there, or
/// a part of it.
const LANGUAGE: [&str; 38] = [
    "translat",
    "ubersetz",
    "traduc",
    "tradui",
    "tradur",
    "traduz",
    "how do you say",
    "como se dice",
    "comment dit-on",
    "wie sagt man",
    "como se diz",
    "come si dice",
    "article",
    "articulo",
    "artikel",
    "artigo",
    "articolo",
    "preposi",
    "praposi",
    "pronoun",
    "pronom",
    "grammar",
    "gramati",
    "grammaire",
    "grammati",
    "gender",
    "genero",
    "genere",
    "genus",
    "spell",
    "deletre",
    "buchstabier",
    "fill in",
    "the gap",
    "the blank",
    "hueco",
    "lucke",
    "lacuna",
];

/// Words between a noun and the name or the number after it, as in "the city of
/// Paris" and "seat number 4".
const LINKS: [&str; 18] = [
    "of", "de", "del", "d'", "du", "di", "von", "number", "no.", "nº", "n.º", "n°", "nr.", "núm.",
    "número", "numéro", "numero", "nummer",
];

/// Nouns that make another name of the one before them. Mexico City is not
/// Mexico.
const CITIES: [&str; 6] = ["city", "ciudad", "ville", "stadt", "cidade", "città"];

/// What a question says of the words around its answer.
#[derive(Default)]
pub(super) struct Around {
    /// Whether they count.
    strict: bool,
    portuguese: bool,
    /// The places in `REPEATED` of those that it has.
    words: Vec<usize>,
    /// The words that can name what it asks for.
    nouns: Vec<String>,
}

/// An answer without what stands around it.
pub(super) struct Core {
    pub(super) text: String,
    /// Which word for a place it had.
    pub(super) place: Option<usize>,
}

/// The first word of a text in small letters, and what stands after it. The l'
/// of "l'acqua" is a word.
fn first(text: &str) -> Option<(String, &str)> {
    let at = text.find([' ', '\''])?;
    let end = at + usize::from(text[at..].starts_with('\''));
    Some((text[..end].to_lowercase(), text[end..].trim_start()))
}

/// The digits of a place in a row, as in 3rd, 3.º and 1er.
pub(super) fn ordinal(text: &str) -> Option<&str> {
    const ENDS: [&str; 12] = [
        "st", "nd", "rd", "th", "er", "re", "e", "ème", "eme", "º", "ª", "o",
    ];
    let end = text.find(|c: char| !c.is_ascii_digit())?;
    let after = text[end..].trim_start_matches(['.', '^']).to_lowercase();
    (end > 0 && ENDS.contains(&&*after)).then(|| &text[..end])
}

impl Around {
    /// From a question in small letters.
    pub(super) fn new(question: &str, nouns: Vec<String>) -> Self {
        let text = plain(question);
        let own: Vec<&str> = question.split(|c: char| !c.is_alphabetic()).collect();
        let has = |group: &&str| group.split(' ').any(|word| own.contains(&word));
        let words = REPEATED.iter().enumerate();
        Self {
            strict: question.trim().is_empty() || LANGUAGE.iter().any(|word| text.contains(word)),
            portuguese: own.iter().any(|word| PORTUGUESE.contains(word)),
            words: words
                .filter(|(_, group)| has(group))
                .map(|(at, _)| at)
                .collect(),
            nouns,
        }
    }

    /// Which word for a place this is, before some text.
    fn place(&self, word: &str, after: &str) -> Option<usize> {
        // "no sábado" is Portuguese. In other languages this word denies.
        const DAYS: [&str; 5] = ["sábado", "domingo", "dia", "mês", "ano"];
        let day = || DAYS.iter().any(|day| after.starts_with(day));
        let word = match word {
            "no" if self.portuguese || day() => "em",
            _ => word,
        };
        let has = |group: &&str| group.split(' ').any(|known| known == word);
        let repeated = || {
            let at = self.words.iter().find(|at| has(&REPEATED[**at]))?;
            Some(PLACES.len() + at)
        };
        PLACES.iter().position(has).or_else(repeated)
    }

    /// An answer without the small words before it.
    fn shorter<'a>(&self, text: &'a str) -> (&'a str, Option<usize>) {
        let mut rest = text;
        let mut place = None;
        // As in "a las 9:40" and "on the table".
        for _ in 0..3 {
            let Some((word, after)) = first(rest) else {
                break;
            };
            if !ARTICLES.contains(&&*word) {
                let found = self.place(&word, after).filter(|_| place.is_none());
                if found.is_none() {
                    break;
                }
                place = found;
            }
            // "the B" is an option.
            let letter = after.chars().nth(1).is_none() && !after.starts_with(char::is_numeric);
            if letter {
                break;
            }
            rest = after;
        }
        (rest, place)
    }

    /// The same for each item of a list, as in "the tuna, the shark". All of them
    /// have to stand in the same place.
    fn items(&self, text: &str) -> Option<Core> {
        let items: Vec<_> = text.split(", ").map(|item| self.shorter(item)).collect();
        let mut places = items.iter().filter_map(|(_, place)| *place);
        let place = places.next();
        let text: Vec<_> = items.iter().map(|(item, _)| *item).collect();
        places.all(|other| Some(other) == place).then(|| Core {
            text: text.join(", "),
            place,
        })
    }

    /// An answer without the noun that the question asks for, as C in "Box C",
    /// west in "west seat" and 4 in "seat number 4".
    fn bare<'a>(&self, text: &'a str) -> Option<&'a str> {
        let asked = |word: &str| self.nouns.iter().any(|noun| like(noun, word));
        let (word, after) = first(text)?;
        if asked(&word) {
            let mut rest = after;
            while let Some((link, after)) = first(rest)
                && LINKS.contains(&&*link)
            {
                rest = after;
            }
            return Some(self.shorter(rest).0);
        }
        let (before, word) = text.rsplit_once(' ')?;
        let word = word.to_lowercase();
        (asked(&word) && !CITIES.contains(&&*word)).then_some(before)
    }

    /// An answer in the forms that are left without these words.
    pub(super) fn cores(&self, text: &str) -> Vec<Core> {
        // No reference is longer.
        const LONG: usize = 2000;
        if self.strict || text.len() > LONG {
            return Vec::new();
        }
        let whole = Core {
            text: text.to_owned(),
            place: None,
        };
        let short = self.items(text).unwrap_or(whole);
        let place = short.place;
        let of = |text: &str| Core {
            text: text.to_owned(),
            place,
        };
        let number = |text: &str| {
            let (word, after) = first(text)?;
            let number = LINKS.contains(&&*word) && after.starts_with(|c: char| c.is_ascii_digit());
            number.then(|| of(after))
        };
        let mut found: Vec<Core> = [self.bare(&short.text).map(of), number(&short.text)]
            .into_iter()
            .flatten()
            .collect();
        found.push(short);
        let digits = |core: &Core| ordinal(&core.text).map(of);
        let ordinals: Vec<Core> = found.iter().filter_map(digits).collect();
        found.extend(ordinals);
        found.retain(|core| core.text != text && !core.text.is_empty());
        found
    }
}
