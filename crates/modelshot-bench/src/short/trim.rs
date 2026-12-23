//! What stands around an answer and changes nothing: small words, as in "on
//! Monday" and "the dolphin", and the noun that the question asks for, as in
//! "Box C".
use super::{
    measure::like,
    tongue::Tongue,
    units::{plain, sign},
    words::QUESTIONS,
};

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

/// The articles of a language and its words for a place, if the question tells which one
/// it is.
fn small(tongue: Tongue) -> (&'static str, &'static str) {
    match tongue {
        Tongue::English => ("the a an", "in on at to into"),
        Tongue::German => (
            "der die das den dem des ein eine einen einem einer um",
            "in im ins am an ans auf zu zum zur bei beim",
        ),
        Tongue::French => ("le la les l' un une des du", "à au aux en dans sur"),
        Tongue::Spanish => ("el la los las un una unos unas", "en a al"),
        Tongue::Portuguese => ("o a os as um uma", "em na nas no nos ao aos à às"),
        Tongue::Italian => (
            "il lo la l' i gli le un uno una un'",
            "in nel nello nella nell' nei negli nelle a ad al all' alla allo alle ai agli su sul \
             sull' sulla sullo sui",
        ),
    }
}

/// What an article makes another word of. "La mañana" is not tomorrow.
const TOMORROW: [&str; 2] = ["mañana", "morgen"];

/// Names that are other places without their article.
const NAMES: [&str; 2] = ["el salvador", "la palma"];

/// Numbers in a row that are fractions behind an article, as in "a third".
const PARTS: [&str; 20] = [
    "third", "quarter", "tercio", "cuarto", "quarto", "quinto", "sexto", "séptimo", "octavo",
    "noveno", "décimo", "terço", "sétimo", "oitavo", "nono", "terzo", "sesto", "settimo", "ottavo",
    "decimo",
];
const ONE: [&str; 9] = ["a", "an", "one", "un", "uno", "una", "um", "uma", "ein"];

/// Articles that are a number before a unit and before these words, as in "une heure"
/// and "una menos cuarto".
const HOUR: [&str; 7] = ["un", "una", "uno", "une", "um", "uma", "ein"];
const PAST: [&str; 15] = [
    "e", "y", "et", "menos", "moins", "meno", "da", "de", "del", "di", "en", "uhr", "in", "du",
    "ed",
];

/// The same for words that a question has to have, too, as in "From whom is the
/// letter?".
pub(super) const REPEATED: [&str; 19] = [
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

/// Words that belong to the name after them, as in "South Dakota".
const SIDES: [&str; 22] = [
    "north", "south", "east", "west", "new", "united", "norte", "sur", "este", "oeste", "nord",
    "sud", "est", "ouest", "nueva", "nuevo", "nouvelle", "neu", "nova", "novo", "nuova", "white",
];

/// What a question says of the words around its answer.
#[derive(Default)]
pub(super) struct Around {
    /// Whether they count.
    strict: bool,
    tongue: Option<Tongue>,
    /// Whether it asks for a place, as in "Où va-t-elle ?"
    goes: bool,
    /// Whether it counts or measures something. "A las 8" is no answer to "How many hours
    /// does it take?" then.
    counts: bool,
    /// The words before its question words, as in "In how many days?".
    before: Vec<String>,
    /// The places in `REPEATED` of those that it has.
    words: Vec<usize>,
    /// The words that can name what it asks for.
    nouns: Vec<String>,
}

/// An answer without what stands around it.
pub(super) struct Core {
    pub(super) text: String,
    /// Whether it had the noun that the question asks for, as 4 in "seat 4".
    pub(super) named: bool,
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
    pub(super) fn new(question: &str, nouns: Vec<String>, counts: bool) -> Self {
        let text = plain(question);
        // "Ich gehe ... Arzt."
        let gap = [" ... ", " … ", "__"].iter().any(|gap| text.contains(gap));
        let own: Vec<&str> = question.split(|c: char| !c.is_alphabetic()).collect();
        let has = |group: &&str| group.split(' ').any(|word| own.contains(&word));
        let words = REPEATED.iter().enumerate();
        Self {
            strict: question.trim().is_empty()
                || gap
                || LANGUAGE.iter().any(|word| text.contains(word)),
            tongue: Tongue::of(question),
            goes: ["où", "onde", "aonde"]
                .iter()
                .any(|word| own.contains(word)),
            counts,
            before: own
                .windows(2)
                .filter(|two| QUESTIONS.has(two[1]))
                .map(|two| two[0].to_owned())
                .collect(),
            words: words
                .filter(|(_, group)| has(group))
                .map(|(at, _)| at)
                .collect(),
            nouns,
        }
    }

    /// Whether a word is an article in the language of the question.
    fn article(&self, word: &str) -> bool {
        match self.tongue {
            // "du marché" and "a Lisboa" say from where and where to.
            _ if self.goes && ["du", "des", "a"].contains(&word) => false,
            Some(tongue) => small(tongue).0.split(' ').any(|article| article == word),
            None => ARTICLES.contains(&word),
        }
    }

    /// Which word for a place this is.
    fn place(&self, word: &str) -> Option<usize> {
        let own = match self.tongue {
            Some(Tongue::Portuguese) if self.goes && word == "a" => true,
            Some(tongue) => small(tongue).1.split(' ').any(|place| place == word),
            None => true,
        };
        // "no" is "in the" only in Portuguese, and an "a" for a place is no article.
        let word = match word {
            "no" if own && self.tongue.is_some() => "em",
            "a" if own && self.tongue.is_some() => "à",
            _ => word,
        };
        let has = |group: &&str| group.split(' ').any(|known| known == word);
        let repeated = || {
            let at = self.words.iter().find(|at| has(&REPEATED[**at]))?;
            Some(PLACES.len() + at)
        };
        PLACES
            .iter()
            .position(has)
            .filter(|_| own)
            .or_else(repeated)
    }

    /// An answer without the small words before it: one for a place and then an article,
    /// as in "a las 9:40" and "on the table".
    fn shorter<'a>(&self, text: &'a str) -> (&'a str, Option<usize>) {
        // "the B" is an option.
        let letter =
            |after: &str| after.chars().nth(1).is_none() && !after.starts_with(char::is_numeric);
        let another = |word: &str, after: &str| {
            let after = after.to_lowercase();
            let part = PARTS.contains(&&*after) || after.ends_with("th") || after.ends_with("ième");
            let next = after.split([' ', '\'']).next().unwrap_or_default();
            let one = HOUR.contains(&word) && (PAST.contains(&next) || sign(next).is_some());
            let number = after.starts_with(|c: char| c.is_ascii_digit());
            let counted = self.counts && number && !self.before.iter().any(|own| own == word);
            TOMORROW.contains(&&*after) || ONE.contains(&word) && part || one || counted
        };
        let next = |text: &'a str| {
            first(text).filter(|(word, after)| !letter(after) && !another(word, after))
        };
        let (mut rest, mut place) = (text, None);
        if NAMES.contains(&&*text.to_lowercase()) {
            return (rest, place);
        }
        if let Some((word, after)) = next(rest)
            && let Some(found) = self.place(&word)
        {
            place = Some(found);
            rest = after;
        }
        if let Some((word, after)) = next(rest)
            && self.article(&word)
        {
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
            named: false,
            place,
        })
    }

    /// An answer without the noun that the question asks for, as C in "Box C",
    /// west in "west seat" and 4 in "seat number 4".
    fn bare<'a>(&self, text: &'a str) -> Option<&'a str> {
        let asked = |word: &str| self.nouns.iter().any(|noun| like(noun, word));
        // "v1.10.2"
        let version = text.strip_prefix(['v', 'V']);
        let version = version.filter(|rest| rest.starts_with(|c: char| c.is_ascii_digit()));
        if let Some(number) = version
            && self
                .nouns
                .iter()
                .any(|noun| plain(noun).starts_with("versi"))
        {
            return Some(number);
        }
        let (word, after) = first(text)?;
        if asked(&word) && !SIDES.contains(&&*word) {
            let mut rest = after;
            while let Some((link, after)) = first(rest)
                && LINKS.contains(&&*link)
            {
                rest = after;
            }
            return Some(self.shorter(rest).0);
        }
        // "4 seats" is a number of them, and "seat 4" is one.
        let (before, word) = text.rsplit_once(' ')?;
        let word = word.to_lowercase();
        let counts = before.bytes().all(|b| b.is_ascii_digit());
        (asked(&word) && !counts && !CITIES.contains(&&*word)).then_some(before)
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
            named: false,
            place: None,
        };
        let short = self.items(text).unwrap_or(whole);
        let place = short.place;
        let of = |text: &str| Core {
            text: text.to_owned(),
            named: true,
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
        // "5th" is no amount.
        let place = !self.counts && !self.nouns.is_empty();
        let digits = |core: &Core| ordinal(&core.text).map(of).filter(|_| place);
        let ordinals: Vec<Core> = found.iter().filter_map(digits).collect();
        found.extend(ordinals);
        found.retain(|core| core.text != text && !core.text.is_empty());
        found
    }
}
