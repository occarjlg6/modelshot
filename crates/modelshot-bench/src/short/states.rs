//! Whether a sentence says of its value what the question asks. Its other words
//! are those of the question and stand in their order. "Tom beat Kim" does not
//! answer "Who beat Tom?" with Kim, and "Kim beat Tom" does.
use super::{
    asked::{Asked, MORE, OF, Piece, Word},
    same::DENY,
    tongue::Tongue,
    trim::{ARTICLES, REPEATED},
    words::{BE, CONCLUDES, KINDS, MEASURES, QUESTIONS},
};
use std::ops::Range;

/// Verbs beside those of `BE` that put a value for a name, as in "Der Plural
/// lautet Häuser".
const IS: [&str; 5] = ["lautet", "lauten", "heißt", "equals", "equal"];

/// Words before the s of "it is".
const IT: [&str; 7] = ["it", "that", "he", "she", "this", "there", "here"];

/// Verbs that say something if the question has one of them, too, as in "Now
/// she has 8." after "How many apples does she have?"
pub(super) const HAS: [&str; 27] = [
    "has",
    "have",
    "had",
    "owns",
    "possesses",
    "tiene",
    "tienen",
    "tenía",
    "tenían",
    "posee",
    "ont",
    "avait",
    "possède",
    "hat",
    "haben",
    "hatte",
    "hatten",
    "besitzt",
    "tem",
    "têm",
    "tinha",
    "possui",
    "ha",
    "hanno",
    "aveva",
    "avevano",
    "possiede",
];

/// Verbs for what was so for some time, as in "Il cappotto costava 45 €". It does not say
/// what is so now.
const WAS: [&str; 32] = [
    "costaba",
    "costaban",
    "tenía",
    "tenían",
    "medía",
    "medían",
    "pesaba",
    "pesaban",
    "valía",
    "valían",
    "duraba",
    "coûtait",
    "coûtaient",
    "avait",
    "avaient",
    "mesurait",
    "pesait",
    "valait",
    "durait",
    "costava",
    "costavano",
    "aveva",
    "avevano",
    "misurava",
    "pesava",
    "valeva",
    "durava",
    "custava",
    "custavam",
    "tinha",
    "tinham",
    "valia",
];

/// What stands before another verb, as in "Ana has won" and "Ana will win". The
/// French and the Italian "a" is also another word.
const HELPS: [&str; 14] = [
    "will", "would", "can", "could", "a", "han", "avons", "habe", "habt", "ho", "abbiamo", "ai",
    "hay", "há",
];

/// What stands for the verb of a question, as in "Ana did".
pub(super) const DID: [&str; 4] = ["did", "does", "do", "will"];

/// Words before who did something, as in "It was painted by Leonardo". Those
/// after the first two do so only beside one of `PASSIVE`, and the last ones also
/// mean "of".
pub(super) const BY: [&str; 11] = [
    "by", "par", "por", "pelo", "pela", "dal", "dalla", "durch", "von", "vom", "da",
];
pub(super) const PASSIVE: [&str; 17] = [
    "fue", "fueron", "sido", "wurde", "wurden", "worden", "foi", "foram", "stato", "stata", "fu",
    "venne", "furono", "been", "été", "sida", "sidos",
];

/// Who does something and to whom it is done.
const WHO: [&str; 7] = ["who", "quién", "quiénes", "qui", "wer", "chi", "quem"];
const WHOM: [&str; 3] = ["whom", "wen", "wem"];
const WHOSE: [&str; 2] = ["whose", "wessen"];

/// Question words that stand before a noun.
const WHICH: [&str; 16] = [
    "which", "quel", "quelle", "quels", "quelles", "welche", "welcher", "welches", "welchen",
    "welchem", "cuál", "cuáles", "qual", "quais", "quale", "quali",
];

/// Questions for a place, a time or a way. Their answer can open a sentence, as
/// in "In 1945 the war ended".
const WHEN: [&str; 15] = [
    "when", "where", "how", "cuándo", "dónde", "cómo", "quand", "où", "comment", "wann", "wo",
    "quando", "onde", "dove", "wie",
];

/// Questions for an amount.
const HOW: [&str; 14] = [
    "how", "wie", "combien", "cuánto", "cuánta", "cuántos", "cuántas", "quanto", "quanta",
    "quantos", "quantas", "quanti", "quante", "wieviel",
];

/// What the Spanish, French, Italian and Portuguese "a" and the German "den" put
/// before the one to whom something is done.
pub(super) const TO: [&str; 14] = [
    "a", "al", "à", "au", "aux", "ao", "aos", "às", "ad", "all", "alla", "den", "dem", "to",
];

/// Words before a part of a sentence that can also open it, beside those of
/// `PLACES`, as in "After two changes, the car is green".
const PARTS: [&str; 45] = [
    "after",
    "before",
    "between",
    "during",
    "with",
    "without",
    "since",
    "until",
    "among",
    "for",
    "from",
    "of",
    "according",
    "después",
    "antes",
    "entre",
    "durante",
    "con",
    "sin",
    "desde",
    "hasta",
    "según",
    "tras",
    "après",
    "avant",
    "pendant",
    "avec",
    "sans",
    "depuis",
    "selon",
    "nach",
    "vor",
    "zwischen",
    "während",
    "mit",
    "ohne",
    "seit",
    "depois",
    "com",
    "sem",
    "dopo",
    "prima",
    "tra",
    "fra",
    "senza",
];

/// Words that begin a part which tells the thing of a sentence, as in "the river
/// that flows through Paris". Some are also articles.
const THAT: [&str; 14] = [
    "that", "who", "which", "que", "qui", "der", "die", "das", "che", "quien", "wer", "quem",
    "chi", "whose",
];

/// Words before the other thing of a comparison, as in "Carla is older than Ana".
pub(super) const THAN: [&str; 4] = ["than", "que", "als", "do"];

/// Words after a value that is only a wish or a guess, as in "Paris should be".
const GUESS: [&str; 24] = [
    "should", "must", "could", "might", "may", "would", "can", "ought", "debería", "podría",
    "sería", "devrait", "pourrait", "serait", "sollte", "könnte", "wäre", "deveria", "poderia",
    "seria", "dovrebbe", "potrebbe", "sarebbe", "cannot",
];

/// How the sentence of a question asks.
#[derive(Default)]
pub(super) struct Way {
    /// The words of its phrase, as those of "how many red boxes".
    phrase: Range<usize>,
    /// The first word behind the phrase that says something. Without "is" and
    /// "did" it is the verb, as beat in "Who beat Ben?".
    verb: Option<usize>,
    /// Whether it has "is" or no question word at all, as in "Name the largest
    /// planet."
    is: bool,
    did: bool,
    has: bool,
    pub(super) who: bool,
    whom: bool,
    whose: bool,
    when: bool,
    /// Whether it has a word such as "wurde".
    passive: bool,
    /// Whether it asks for a place or a time by its question word.
    pub(super) opens: bool,
    /// Whether it asks for an amount, as in "How many boxes are there?"
    counts: bool,
    /// Whether it has "of" before its question word or at its end, as in "Which
    /// country is Paris the capital of?"
    of: bool,
    /// The word that the value stands for, as price in "What is the price after
    /// the discount?".
    head: Option<usize>,
    /// The places of its words in the order of "Ana's father", also for "the
    /// father of Ana".
    ranks: Vec<usize>,
    /// Which of them belong together in this way, by a number for each group.
    groups: Vec<Option<usize>>,
    /// Which of them have a word such as "in" and "to" before them, and which have
    /// "by".
    parts: Vec<bool>,
    makers: Vec<bool>,
}

/// What a word does in such a group.
enum Part {
    Says,
    Of,
    /// The s of "Ana's".
    Owns,
    Small,
    /// It ends the group.
    Ends,
}

/// The places of words that say something, with the owner first, and the groups
/// that they form.
/// `parted` tells whether a sign ends a group before a word.
fn owners(
    size: usize,
    part: impl Fn(usize) -> Part,
    parted: impl Fn(usize) -> bool,
) -> (Vec<usize>, Vec<Option<usize>>) {
    let mut order = Vec::new();
    let mut groups = vec![None; size];
    // Its links are the words between two "of".
    let mut links: Vec<Vec<usize>> = Vec::new();
    let mut link = Vec::new();
    let mut owns = false;
    for at in 0..=size {
        let part = if at < size { part(at) } else { Part::Ends };
        if parted(at) || matches!(part, Part::Ends) {
            links.push(std::mem::take(&mut link));
            links.retain(|link| !link.is_empty());
            for &word in links.iter().flatten().filter(|_| owns || links.len() > 1) {
                groups[word] = Some(at);
            }
            order.extend(links.drain(..).rev().flatten());
            owns = false;
        }
        match part {
            Part::Says => link.push(at),
            Part::Of => links.push(std::mem::take(&mut link)),
            Part::Owns => owns = true,
            Part::Small | Part::Ends => {}
        }
    }
    (order, groups)
}

/// Whether a word asks. "was" does only in German.
fn asks(piece: &Piece, tongue: Option<Tongue>) -> bool {
    let other = piece.small == "was" && tongue != Some(Tongue::German);
    QUESTIONS.has(&piece.small) && !other
}

/// Whether a word puts a value for a name. A noun such as the English "war" does
/// not.
pub(super) fn is(piece: &Piece) -> bool {
    !piece.noun && (BE.has(&piece.small) || piece.is(&IS))
}

/// The same for what stands before another verb. Only the French "a" does.
fn helps(piece: &Piece, tongue: Option<Tongue>) -> bool {
    let helps = piece.is(&HELPS) && (tongue == Some(Tongue::French) || piece.small != "a");
    // The Portuguese "do" is "of the".
    let did = piece.is(&DID) && (tongue == Some(Tongue::English) || piece.small != "do");
    !piece.noun && (piece.is(&HAS) || helps || did)
}

/// Whether a word stands before who did something. `done` tells whether the sentence
/// has a word such as "wurde".
fn by(piece: &Piece, done: bool) -> bool {
    piece.is(&BY[..8]) || done && piece.is(&BY)
}

/// Whether a word puts something before the one to whom it is done. In English and in
/// Portuguese "a" is an article.
fn to(piece: &Piece, tongue: Option<Tongue>) -> bool {
    let article = [Some(Tongue::Portuguese), Some(Tongue::English), None].contains(&tongue);
    piece.is(&TO) && !(article && piece.small == "a")
}

/// The first word before a piece that is no article.
fn before<'a, 'b>(
    pieces: &'b [Piece<'a>],
    at: usize,
    tongue: Option<Tongue>,
) -> Option<&'b Piece<'a>> {
    pieces[..at]
        .iter()
        .rfind(|piece| !piece.is(&ARTICLES) || to(piece, tongue))
}

/// Whether a piece belongs to a part of a sentence such as "after the change" and "después
/// del cambio".
fn apart(pieces: &[Piece], at: usize, tongue: Option<Tongue>) -> bool {
    let before = |at: usize| {
        pieces[..at]
            .iter()
            .rposition(|piece| !piece.is(&ARTICLES) || to(piece, tongue))
    };
    before(at).is_some_and(|at| match pieces[at].is(&OF) {
        true => at.checked_sub(1).is_some_and(|at| opens(&pieces[at])),
        false => stands(&pieces[at], tongue),
    })
}

/// Whether a word stands before a part of a sentence, as in "after the change".
pub(super) fn opens(piece: &Piece) -> bool {
    piece.is(&PARTS) || piece.place()
}

/// The same for a word that denies or stands before a noun, as in "between two".
pub(super) fn small(word: &str) -> bool {
    PARTS.contains(&word) || TO.contains(&word) || OF.contains(&word) || DENY.contains(&word)
}

/// What a word does in a group such as "the father of Ana's boss".
fn part(text: &str, pieces: &[Piece], at: usize, tongue: Option<Tongue>) -> Part {
    let piece = &pieces[at];
    let asks = asks(piece, tongue) || piece.small == "that";
    match () {
        () if owns(text, piece) => Part::Owns,
        () if piece.is(&OF) => Part::Of,
        () if is(piece) || helps(piece, tongue) || opens(piece) || asks => Part::Ends,
        () if piece.says() => Part::Says,
        () => Part::Small,
    }
}

/// Whether a word stands before a noun that has another part in the sentence, as in "in
/// the box", "to Ana" and "with Ben".
fn stands(piece: &Piece, tongue: Option<Tongue>) -> bool {
    let group = |group: &&str| group.split(' ').any(|word| word == piece.small);
    opens(piece)
        || to(piece, tongue)
        || piece.is(&OF)
        || piece.is(&BY)
        || REPEATED.iter().any(group)
}

/// Whether a piece is the s of "Ana's".
fn owns(text: &str, piece: &Piece) -> bool {
    piece.small == "s" && text[..piece.at.start].ends_with('\'')
}

/// Whether a sign parts a piece from the one before it.
fn parted(text: &str, pieces: &[Piece], at: usize, signs: &[char]) -> bool {
    let before = at.checked_sub(1).map(|at| pieces[at].at.end);
    let next = pieces.get(at).map_or(text.len(), |piece| piece.at.start);
    before.is_some_and(|end| text[end..next].contains(signs))
}

/// Put the places of a date in order, as in "March 15, 2026" for "15 March 2026".
fn dated(pieces: &[Piece], value: &Range<usize>, places: &mut [Option<usize>]) {
    for at in (0..pieces.len()).filter(|&at| pieces[at].month()) {
        if places[at].is_none() {
            continue;
        }
        let near = |at: &usize| {
            let piece = &pieces[*at];
            !value.contains(at) && (piece.number || piece.fills() && places[*at].is_none())
        };
        let start = (0..at).rev().take(2).take_while(near).last();
        let end = (at + 1..pieces.len()).take(3).take_while(near).last();
        let date = start.unwrap_or(at)..=end.unwrap_or(at);
        let date: Vec<usize> = date.filter(|&at| places[at].is_some()).collect();
        let mut own: Vec<usize> = date.iter().filter_map(|&at| places[at]).collect();
        own.sort_unstable();
        // "15 de marzo de 2026" has five words.
        if own.last().is_some_and(|last| last - own[0] < 5) {
            for (at, place) in date.into_iter().zip(own) {
                places[at] = Some(place);
            }
        }
    }
}

impl Way {
    /// From the words of the sentence that asks.
    pub(super) fn new(
        text: &str,
        pieces: &[Piece],
        words: &[Word],
        tongue: Option<Tongue>,
    ) -> Self {
        let size = pieces.len();
        let asks = |at: &usize| asks(&pieces[*at], tongue);
        let that = || pieces.iter().position(|piece| piece.small == "that");
        let first = (0..size).find(asks).or_else(that);
        let all = |at: usize| part(text, pieces, at, tongue);
        let ends = |at: usize| parted(text, pieces, at, &[',', ';', ':', '(', '=']);
        let (order, groups) = owners(size, all, ends);
        let mut ranks = vec![usize::MAX; size];
        for (rank, &at) in order.iter().enumerate() {
            ranks[at] = rank;
        }
        let says = |at: &usize| words[*at].says;
        let Some(first) = first else {
            return Self {
                is: true,
                verb: (0..size).find(says),
                ranks,
                groups,
                parts: vec![false; size],
                makers: vec![false; size],
                ..Self::default()
            };
        };
        let mut start = first + 1;
        // "Qu'est-ce qu'Ana a acheté ?" and "Quem é que ganhou?"
        let next = |at: usize, words: &[&str]| {
            let mut words = words.iter().enumerate();
            words.all(|(i, word)| pieces.get(at + i).is_some_and(|p| p.small == **word))
        };
        for more in [&["est", "ce"][..], &["é", "que"]] {
            if next(start, more) {
                start += more.len();
            }
        }
        while start < size && asks(&start) {
            start += 1;
        }
        let asked = &pieces[first];
        let who = asked.is(&WHO);
        let verbal = |at: usize| {
            let piece = &pieces[at];
            let known = is(piece) || helps(piece, tongue) || !words[at].forms.is_empty();
            // "What caused the fire?"
            let before = |next: &Piece| next.is(&ARTICLES) || next.capital();
            let thing = || {
                let next = pieces.get(at + 1);
                let noun = first > 0 || asked.is(&WHICH);
                !noun && at == start && piece.says() && next.is_some_and(before)
            };
            // "Which weighs more per mole?"
            let measures = at == start && MEASURES.has(&piece.small);
            known || measures || thing()
        };
        let verb = (start..size).find(|&at| verbal(at));
        // The Italian "ora" is also "now".
        let content = (start..size).find(|at| says(at) || KINDS.has(&pieces[*at].small));
        // "Which king of England married Anne Boleyn?"
        let group = |mut end: usize| {
            while pieces.get(end).is_some_and(|piece| piece.is(&OF))
                && let Some(next) = (end..size).find(says)
            {
                end = next + 1;
            }
            end
        };
        let end = match verb {
            _ if who => start,
            Some(at) => at,
            // "Wann kommt er an?"
            None if asked.is(&WHEN) && !asked.is(&HOW) => start,
            None => content.map_or(start, |at| group(at + 1)),
        };
        // "Quel gaz les plantes absorbent-elles ?"
        let turned = |at: &usize| {
            let next = pieces.get(at + 1);
            let after =
                next.is_some_and(|next| next.is(&["t", "il", "elle", "ils", "elles", "on"]));
            says(at) && after && text[pieces[*at].at.end..].starts_with('-')
        };
        let turned = (end..size).find(turned);
        let verb = pieces.get(end).filter(|_| verb.is_some());
        let earlier = first.checked_sub(1).map(|at| &pieces[at]);
        let passive = pieces.iter().any(|piece| piece.is(&PASSIVE));
        let stands = |piece: &Piece| stands(piece, tongue);
        let before = |at: usize| before(pieces, at, tongue);
        let earlier = earlier.filter(|piece| stands(piece));
        let last = pieces.last().filter(|piece| stands(piece));
        let of = |piece: &&Piece| piece.is(&OF);
        let puts = verb.is_some_and(is);
        // The first group after "is" names the thing.
        let from = end + usize::from(puts);
        let group = (from..size)
            .take_while(|&at| at == from || !matches!(all(at), Part::Ends) && !ends(at));
        // "the latest version listed"
        let listed =
            |at: &usize| tongue == Some(Tongue::English) && pieces[*at].small.ends_with("ed");
        let group: Vec<usize> = group.filter(|at| says(at) && !listed(at)).collect();
        let head = group.iter().copied().max_by_key(|at| ranks[*at]);
        Self {
            phrase: start..end,
            verb: turned.or_else(|| (end..size).find(|at| says(at) && !is(&pieces[*at]))),
            parts: (0..size).map(|at| apart(pieces, at, tongue)).collect(),
            makers: (0..size)
                .map(|at| before(at).is_some_and(|piece| by(piece, passive)))
                .collect(),
            is: puts,
            did: verb.is_some_and(|piece| piece.is(&DID)),
            has: verb.is_some_and(|piece| helps(piece, tongue)),
            who: who && earlier.is_none(),
            whom: asked.is(&WHOM) || who && earlier.is_some(),
            whose: asked.is(&WHOSE),
            when: asked.is(&WHEN) || earlier.is_some(),
            passive,
            opens: asked.is(&WHEN),
            counts: asked.is(&HOW),
            of: earlier.filter(of).or(last.filter(of)).is_some(),
            head: head.filter(|at| puts && !asked.is(&WHEN) && !KINDS.has(&pieces[*at].small)),
            ranks,
            groups,
        }
    }
}

/// A sentence that has nothing but a value and words that are known.
struct Statement<'a> {
    asked: &'a Asked,
    text: &'a str,
    pieces: &'a [Piece<'a>],
    /// The words of the question that its own ones repeat.
    places: Vec<Option<usize>>,
    value: Range<usize>,
}

impl Asked {
    /// Whether the words around a value say of it what the question asks.
    pub(super) fn states(&self, text: &str, pieces: &[Piece], value: Range<usize>) -> bool {
        let Some(places) = self.places(pieces, &value) else {
            return false;
        };
        let statement = Statement {
            asked: self,
            text,
            pieces,
            places,
            value,
        };
        statement.holds()
    }

    /// Which words of the question those around a value repeat, each only once.
    fn places(&self, pieces: &[Piece], value: &Range<usize>) -> Option<Vec<Option<usize>>> {
        let mut places = vec![None; pieces.len()];
        let mut used = vec![false; self.own.len()];
        let mut last = 0;
        for at in (0..value.start).chain(value.end..pieces.len()) {
            let same = |i: &usize| {
                let word = &self.own[*i];
                word.says && self.repeats(word, &pieces[at], at == 0)
            };
            let mut all: Vec<usize> = (0..self.own.len()).filter(same).collect();
            if all.is_empty() {
                all.extend(self.done(pieces, at));
            }
            if all.is_empty() {
                continue;
            }
            let free = |i: &&usize| !used[**i];
            let next = all.iter().filter(free).find(|i| **i >= last);
            let &place = next.or_else(|| all.iter().find(free))?;
            used[place] = true;
            last = place;
            places[at] = Some(place);
        }
        dated(pieces, value, &mut places);
        Some(places)
    }
}

impl Statement<'_> {
    fn piece(&self, at: usize) -> &Piece<'_> {
        &self.pieces[at]
    }

    fn before(&self, at: usize) -> Option<&Piece<'_>> {
        before(self.pieces, at, self.asked.tongue)
    }

    /// Whether a sign stands before a piece.
    fn parted(&self, at: usize, signs: &[char]) -> bool {
        parted(self.text, self.pieces, at, signs)
    }

    /// Whether a piece is one of the phrase of the question, such as "how many
    /// red boxes".
    fn phrase(&self, at: usize) -> bool {
        self.places[at].is_some_and(|i| self.asked.way.phrase.contains(&i))
    }

    /// The same for a word that only names the kind of the answer.
    fn kind(&self, at: usize) -> bool {
        let named = |i: usize| {
            let word = &self.asked.own[i];
            word.name && !self.asked.speaks(Tongue::German) || word.number
        };
        self.phrase(at) && !self.places[at].is_some_and(named)
    }

    /// Whether a piece is the verb of the question.
    fn does(&self, at: usize) -> bool {
        let way = &self.asked.way;
        let Some(i) = self.places[at].filter(|_| !self.phrase(at)) else {
            return false;
        };
        let word = &self.asked.own[i];
        let noun = || {
            let before = at.checked_sub(1).map(|at| self.piece(at));
            before.is_none_or(|before| {
                before.is(&ARTICLES) || before.is(&OF) || before.number || before.small == "s"
            })
        };
        // "Who has won the race?" and "Wer hat das Rennen gewonnen?", but not "Which country
        // has the city of Lyon?"
        let end = way.phrase.end;
        let german = self.asked.speaks(Tongue::German);
        let helped = i == end + 1 || german && i + 1 == self.asked.own.len();
        let main = match way.has {
            true => helped && !word.name && !word.number && !self.piece(at).is(&DENY),
            false => way.verb == Some(i) && !way.did && !way.is,
        };
        let other = || !word.name && !word.number && !noun() && !self.piece(at).is(&DENY);
        // "The bridge opened in 1945." after "When was the bridge opened?"
        let done = || {
            let last = i + 1 == self.asked.own.len() && word.text.ends_with("ed");
            way.is && way.when && last && self.asked.speaks(Tongue::English) && !noun()
        };
        main || !word.forms.is_empty() || way.did && other() || done()
    }

    /// Whether a piece is a form of "to be", also as in "it's".
    fn is(&self, at: usize) -> bool {
        let piece = self.piece(at);
        let short = || at > 0 && piece.small == "s" && self.piece(at - 1).is(&IT);
        is(piece) || short()
    }

    fn verb(&self, at: usize) -> bool {
        let piece = self.piece(at);
        self.is(at) || self.helps(at) || MEASURES.has(&piece.small) || self.does(at)
    }

    fn helps(&self, at: usize) -> bool {
        helps(self.piece(at), self.asked.tongue)
    }

    fn holds(&self) -> bool {
        let Range { start, end } = self.value;
        // "Luis's friend" is not Luis.
        let owner = self
            .pieces
            .get(end)
            .is_some_and(|piece| owns(self.text, piece));
        let guess = self.piece(end - 1).is(&GUESS) && end - start > 1;
        if guess || owner != (self.asked.way.whose && end < self.pieces.len()) || !self.made() {
            return false;
        }
        let own = |piece: &Piece| self.asked.own.iter().any(|word| word.text == piece.small);
        // "Il cappotto costava 45 €" and "Tom will be 12" do not say what is so now.
        let past = |piece: &Piece| {
            let other = ["was", "were", "will", "would"].contains(&&*piece.small);
            (piece.is(&WAS) || self.asked.old && other) && !own(piece)
        };
        // "Anna has $45 left." after "How much did Anna pay?"
        let has = start
            .checked_sub(1)
            .is_some_and(|at| self.piece(at).is(&HAS));
        let has = has && self.asked.way.did && !self.asked.has();
        // "il y a 85 minutes"
        let ago = self.asked.lasts && self.text.to_lowercase().starts_with("il y a ");
        let amount = self.piece(start).number;
        if amount && (self.pieces.iter().any(past) || has || ago) {
            return false;
        }
        // "The journey takes 20:30" gives no time of day.
        let lasts = |piece: &Piece| MEASURES.has(&piece.small) && !own(piece);
        if self.asked.time && self.pieces[..start].iter().any(lasts) || self.compares() {
            return false;
        }
        // "ls -R"
        let sign = self.text[..self.piece(start).at.start].ends_with(" -") && !amount;
        if sign && end == self.pieces.len() && self.places[..start].iter().all(Option::is_some) {
            return true;
        }
        let said = (0..start).any(|at| self.verb(at)) || self.equation().is_some();
        if said { self.follows() } else { self.begins() }
    }

    /// Whether its value is only a difference that the question does not ask for, as in
    /// "Sam is 13 years older than Kim".
    fn compares(&self) -> bool {
        let than = |text: &str| ["than", "als"].contains(&text);
        let more = |at: usize| {
            let more = self.pieces[self.value.start..at]
                .iter()
                .any(|piece| piece.is(&MORE));
            self.piece(at).is(&["que", "di", "do"]) && more
        };
        let mut after = self.value.end..self.pieces.len();
        let asked = self
            .asked
            .own
            .iter()
            .any(|word| than(&word.text) || MORE.contains(&&*word.text));
        !asked && after.any(|at| than(&self.piece(at).small) || more(at))
    }

    /// Where a sign such as that of "x = 5" stands before the value.
    fn equation(&self) -> Option<usize> {
        (1..=self.value.start).rfind(|&at| self.parted(at, &['=']))
    }

    /// Whether a sentence that begins with its value says the right thing of it, as
    /// "Kim beat Tom" does.
    fn begins(&self) -> bool {
        let way = &self.asked.way;
        let Range { start, end } = self.value;
        // "A Napoleón lo venció Wellington."
        if way.who && (0..start).any(|at| to(self.piece(at), self.asked.tongue)) {
            return false;
        }
        let amount = self.piece(start).number;
        let small = |at: usize| self.piece(at).fills();
        // "Of the 12 eggs, 7 are left"
        let intro = (1..=start).rfind(|&at| self.parted(at, &[',', ':']));
        let mut before = intro.unwrap_or(0)..start;
        if !before.all(|at| small(at) || self.kind(at)) {
            return false;
        }
        if end == self.pieces.len() {
            // "From smallest to largest: 5, 9, 12", but "After Monday" is another day.
            let own = &self.asked.own;
            // In German every noun has a capital letter.
            let name = |i: usize| i > 0 && own[i].name && !self.asked.speaks(Tongue::German);
            let named = |i: usize| !(name(i) || own[i].number) || self.places.contains(&Some(i));
            let places: Vec<usize> = self.places[..start].iter().copied().flatten().collect();
            let told = |at: usize| own.iter().any(|word| word.text == self.piece(at).small);
            return self.parted(start, &[':'])
                && !places.is_empty()
                && places.is_sorted()
                && (0..start).all(|at| self.places[at].is_some() || small(at) || told(at))
                && (0..own.len()).all(named)
                && self.names();
        }
        // "42 apples are left" and "7 of the 12 eggs are left"
        let mut after = end..self.pieces.len();
        let verb = after
            .find(|&at| self.verb(at) || self.parted(at, &['=']) || !small(at) && !self.phrase(at));
        let Some(at) = verb.filter(|&at| self.verb(at) || self.parted(at, &['='])) else {
            // "5 more than Ben"
            let verb = (end..self.pieces.len()).any(|at| self.verb(at));
            return amount && way.counts && !verb && self.ordered(false);
        };
        let piece = self.piece(at);
        let last = at + 1 == self.pieces.len();
        if self.is(at) || self.parted(at, &['=']) {
            // "Ana is the winner" and "Ana is the one who won", but not "Ana was
            // beaten".
            let next = self.pieces.get(at + 1);
            let noun = next.is_some_and(|next| {
                next.is(&ARTICLES) || next.is(&THAT) || next.small.ends_with("ing")
            });
            return !way.whom
                && !way.of
                && (way.is || amount || noun && (at..self.pieces.len()).any(|at| self.does(at)))
                && self.ordered(false)
                && self.names()
                && !self.split();
        }
        // "Ana did"
        if last && piece.is(&DID) {
            return !way.whom;
        }
        let first = (at..self.pieces.len()).find(|&at| self.places[at].is_some());
        let first = first.is_none_or(|at| self.does(at)) || self.helps(at);
        // "Ana hat das Rennen gewonnen."
        let moves = self.helps(at) && !self.asked.speaks(Tongue::English);
        !way.whom && !(way.did && !way.when) && first && self.ordered(moves)
    }

    /// The same for one with its value behind a verb.
    fn follows(&self) -> bool {
        let way = &self.asked.way;
        let start = self.value.start;
        let piece = |at: usize| self.piece(at);
        let verb = (0..start).rfind(|&at| self.verb(at));
        let sign = self
            .equation()
            .filter(|&at| verb.is_none_or(|verb| at > verb));
        let link = sign.or(verb.map(|at| at + 1)).unwrap_or(0);
        let amount = {
            let value = self.pieces.get(start);
            value.is_some_and(|value| value.number)
        };
        let joins = |at: usize| self.is(at) || amount && MEASURES.has(&piece(at).small);
        let joins = sign.is_some() || verb.is_some_and(joins);
        // "Ben is Ana's son" says who Ben is to Ana.
        let owned = |at: usize| {
            let owner = self
                .pieces
                .get(at + 1)
                .is_some_and(|next| owns(self.text, next));
            owner && self.places[at].is_some_and(|i| self.asked.way.parts[i])
        };
        let direct = (link..start).all(|at| self.places[at].is_none() || owned(at));
        // The words before the value that belong to it, as in "of Ana".
        let small = (link..start)
            .rev()
            .take_while(|&at| self.places[at].is_none());
        let small: Vec<usize> = small.collect();
        let has = |words: &[&str]| small.iter().any(|&at| piece(at).is(words));
        // "The bag is heavier than the box."
        let that = |at: usize| piece(at).is(&THAT) && !piece(at).is(&ARTICLES);
        if has(&THAN[..3]) {
            return false;
        }
        let known = |word: &str| self.asked.own.iter().any(|own| own.text == word);
        // "Les plantes absorbent du dioxyde de carbone."
        let some = self.asked.speaks(Tongue::French) && !joins && has(&["du", "des"]);
        let of = has(&OF) && !some && !small.iter().any(|&at| piece(at).place());
        let of = has(&["of"]) || of;
        // "La duración es de 85 minutos."
        let of = of && !(amount && joins && piece(link).is(&OF) && link + 1 == start);
        let moves = !self.asked.speaks(Tongue::English) && !way.who;
        if joins && direct {
            // "80 is 25% of 20" has the number of another thing.
            let comma = (1..start).any(|at| self.parted(at, &[',']));
            let sum = || (0..start).all(|at| piece(at).number);
            let named = (0..start).any(|at| self.phrase(at) && !self.kind(at));
            if named && !comma && !sum() || way.of != of && of {
                return false;
            }
            let own = (0..start).filter(|&at| self.places[at].is_some());
            let own: Vec<usize> = own.collect();
            // "The winner is Ana" and "The river that flows through Paris is"
            let noun = |&at: &usize| {
                let before = (0..at).rev().find(|&at| self.places[at].is_none());
                self.does(at) && before.is_some_and(|at| piece(at).is(&ARTICLES))
            };
            let thing = way.is
                || amount
                || self.asked.translates
                || own.is_empty()
                || own.iter().any(|&at| self.kind(at))
                || own.iter().any(noun)
                || (0..start).any(that);
            return thing && self.names() && !self.split() && self.ordered(moves);
        }
        // "Google, the company that bought WhatsApp", and "It is the box under the bed"
        if (0..start).any(that) || joins && way.is && !way.of && !way.when {
            return false;
        }
        // "Paris is the capital of France" after "Which country has Paris as its capital?"
        let copula = verb.is_some_and(|at| self.is(at));
        if way.has && !way.did && copula && of {
            return self.ordered(false);
        }
        let passive = self.passive();
        let by = |at: usize| by(piece(at), passive) && !known(&piece(at).small);
        let by = small.iter().any(|&at| by(at));
        // "It was painted by Leonardo."
        let done = (0..start).any(|at| self.is(at) || piece(at).is(&PASSIVE));
        let done = done && !way.is && !way.passive;
        if by || done && !self.going() {
            return by && done && !way.did && self.ordered(true);
        }
        if way.who && !way.is && !way.did {
            // "Ganó Ana."
            let only = (0..start).filter(|&at| self.places[at].is_some()).count() == 1;
            let alone = only && !self.asked.speaks(Tongue::English) && !has(&TO);
            let helped = way.has && self.asked.speaks(Tongue::English) && self.ordered(false);
            return (alone || helped && !only) && self.value.end == self.pieces.len();
        }
        let whole = way.of || way.has && (0..start).any(|at| self.is(at));
        !(of && !whole && !known("of")) && !self.split() && self.ordered(moves || way.of)
    }

    /// Whether it has a word such as "wurde".
    fn passive(&self) -> bool {
        self.pieces.iter().any(|piece| piece.is(&PASSIVE))
    }

    /// Whether "by" stands before the same words as in the question. "Kim was hired by
    /// Leo" says something else than "Kim hired Leo".
    fn made(&self) -> bool {
        let done = self.passive();
        (0..self.pieces.len()).all(|at| {
            let maker = || self.before(at).is_some_and(|piece| by(piece, done));
            self.places[at].is_none_or(|i| self.asked.way.makers[i] == maker())
        })
    }

    /// Whether it has a form such as "is wearing".
    fn going(&self) -> bool {
        (1..self.pieces.len()).any(|at| {
            self.places[at].is_some() && self.is(at - 1) && self.piece(at).small.ends_with("ing")
        })
    }

    /// Whether it has the word that its value stands for, if it names a thing at all.
    fn names(&self) -> bool {
        let Some(head) = self.asked.way.head else {
            return true;
        };
        let own = |at: usize| self.places[at].is_some() && !self.kind(at);
        let mut own = (0..self.pieces.len()).filter(|&at| own(at)).peekable();
        own.peek().is_none()
            || own.any(|at| {
                let head = &self.asked.own[head];
                self.asked.repeats(head, self.piece(at), at == 0)
            })
    }

    /// Whether its value or its verb stands inside of a group such as "Ana's
    /// father".
    fn split(&self) -> bool {
        let groups = &self.asked.way.groups;
        let side = |range: Range<usize>| -> Vec<usize> {
            let all = range.filter_map(|at| self.places[at].filter(|_| !self.phrase(at)));
            all.filter_map(|i| groups[i]).collect()
        };
        let Range { start, end } = self.value;
        let verb = (0..start).rfind(|&at| self.is(at));
        let verb = verb.unwrap_or(start);
        let (first, next, last) = (
            side(0..verb),
            side(verb..start),
            side(end..self.pieces.len()),
        );
        let shared = |one: &[usize], other: &[usize]| one.iter().any(|group| other.contains(group));
        shared(&first, &next) || shared(&first, &last) || shared(&next, &last)
    }

    /// Whether the words of the question stand in its order. `moves` tells whether its
    /// verb can stand in another place, as in "El abrigo cuesta 45 €".
    fn ordered(&self, moves: bool) -> bool {
        // "The Spanish word for butterfly" and "Butterfly in Spanish"
        if self.asked.translates {
            return true;
        }
        let way = &self.asked.way;
        let Range { start, end } = self.value;
        // "25% of 80"
        let behind = (end..self.pieces.len())
            .take_while(|&at| self.phrase(at) || self.piece(at).fills() && !self.verb(at));
        let behind = end + behind.count();
        let counts =
            |at: &usize| !self.kind(*at) && !((end..behind).contains(at) && self.phrase(*at));
        let all = (0..start).chain(end..self.pieces.len()).filter(counts);
        let all: Vec<usize> = all.filter_map(|at| self.places[at]).collect();
        let up = |all: &[usize]| all.windows(2).all(|two| two[0] < two[1]);
        let rest: Vec<usize> = all
            .iter()
            .copied()
            .filter(|i| way.verb != Some(*i))
            .collect();
        if !self.marked() {
            return false;
        }
        if up(&all) || moves && up(&rest) {
            return true;
        }
        // "After two changes, the car is green."
        let rest = if moves { &rest } else { &all };
        let turned = rest.windows(2).position(|two| two[0] > two[1]);
        let turned = turned.is_some_and(|at| {
            let (part, first) = rest.split_at(at + 1);
            let begins = |i: usize| {
                let own = &self.asked.own;
                (i.saturating_sub(2)..=i).any(|i| own[i].opens)
            };
            let begin = (0..start).find(|&at| !CONCLUDES.has(&self.piece(at).small));
            up(part)
                && up(first)
                && first.last() < part.first()
                && begins(part[0])
                && begin.is_some_and(|at| opens(self.piece(at)))
        });
        turned || self.ranked()
    }

    /// Whether they do in the order of "Ana's father", also for "the father of Ana".
    fn ranked(&self) -> bool {
        let Range { start, end } = self.value;
        let all = |at: usize| match (start..end).contains(&at) {
            true => Part::Ends,
            false => part(self.text, self.pieces, at, self.asked.tongue),
        };
        let signs = |at: usize| self.parted(at, &[',', ';', ':', '(', '=']);
        let (order, groups) = owners(self.pieces.len(), all, signs);
        // "Mongolia lies north of" has no such group.
        let grouped = |at: usize| {
            let own = self.places[at].is_some_and(|i| self.asked.way.groups[i].is_some());
            !own || groups[at].is_some()
        };
        if !(0..self.pieces.len()).all(grouped) {
            return false;
        }
        let ranks = order.iter().filter(|&&at| !self.kind(at));
        let ranks = ranks.filter_map(|&at| Some(self.asked.way.ranks[self.places[at]?]));
        let ranks: Vec<usize> = ranks.collect();
        ranks.windows(2).all(|two| two[0] < two[1])
    }

    /// Whether the words before its verb still have what stands before them in the
    /// question, as in "Al Madrid lo venció el Barça" and "In the final Ana won".
    fn marked(&self) -> bool {
        let verb = (0..self.value.start).find(|&at| self.verb(at));
        (0..verb.unwrap_or(0)).all(|at| {
            let part = self.places[at].is_some_and(|i| self.asked.way.parts[i]);
            let owner = || {
                self.pieces
                    .get(at + 1)
                    .is_some_and(|next| owns(self.text, next))
            };
            let stands = |piece: &Piece| stands(piece, self.asked.tongue);
            !part || owner() || self.before(at).is_some_and(stands)
        })
    }
}
