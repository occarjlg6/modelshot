//! The options of a question, as in "A) Shark" and "(B) Dolphin". A reply can
//! choose one by its label and by its text.
use super::{
    after::Note,
    asked::Asked,
    clean::clean,
    kind::{Kind, bare, kind, words},
    measure::Measure,
    said::Says,
    same::{DENY, Forms, Texts, chosen, fold, option, reasoned, repeats, unmarked},
    trim::ARTICLES,
    words::{BAD, EXCEPT, FITS, GOOD, List, TRUTHS},
};
use std::{cell::OnceCell, ops::Range};

/// How the labels of one list are written.
#[derive(Clone, Copy, PartialEq)]
struct Style {
    open: Option<char>,
    close: char,
    /// The first label of the list: A, a or 1.
    first: char,
}

struct Label {
    style: Style,
    /// 1 for A, a and 1.
    number: usize,
    /// With its signs.
    at: Range<usize>,
    /// Whether nothing stands before it in its line.
    begins: bool,
}

/// The label that a text has at a place.
fn label(text: &str, at: usize, begins: bool) -> Option<Label> {
    let text = &text[at..];
    let open = text.chars().next().filter(|c| ['(', '['].contains(c));
    let start = usize::from(open.is_some());
    let inside = &text[start..];
    let letter = inside.chars().next()?;
    let end = inside.find(|c: char| !c.is_ascii_digit());
    let digits = end.unwrap_or(inside.len());
    let (first, number, size) = match digits {
        0 if letter.is_ascii_uppercase() => ('A', letter as usize - 'A' as usize + 1, 1),
        0 if letter.is_ascii_lowercase() => ('a', letter as usize - 'a' as usize + 1, 1),
        1 | 2 => ('1', inside[..digits].parse().ok()?, digits),
        _ => return None,
    };
    let mut after = inside[size..].chars();
    let close = after.next()?;
    let apart = after.next().is_none_or(char::is_whitespace);
    let closes = match open {
        Some('(') => close == ')',
        Some(_) => close == ']',
        None => close == ')' || begins && apart && ['.', ':'].contains(&close),
    };
    closes.then(|| Label {
        style: Style { open, close, first },
        number,
        at: at..at + start + size + 1,
        begins,
    })
}

/// The labels of a text that a list could have.
fn labels(text: &str) -> Vec<Label> {
    let mut found = Vec::new();
    let mut start = 0;
    for line in text.split_inclusive('\n') {
        let content = line.trim_start_matches([' ', '-', '*', '+', '•', '>']);
        let begins = line.len() - content.len();
        let mut after = true;
        for (at, c) in content.char_indices() {
            if after {
                found.extend(label(text, start + begins + at, at == 0));
            }
            after = c.is_whitespace();
        }
        start += line.len();
    }
    found
}

/// How many lists of a question count. A longer one can have an example with
/// options before every question.
const LISTS: usize = 16;

/// No option has a longer text.
const LONG: usize = 600;

/// The options of one list.
pub(super) struct Options {
    /// Where they stand in the question.
    at: Range<usize>,
    /// The first label: A, a or 1.
    first: char,
    texts: Vec<Texts>,
}

/// What a reply chooses.
pub(super) enum Choice {
    One(usize),
    /// Its label and its text belong to different options.
    Two,
    None,
}

/// The lists of options in a clean question. The last one comes first, because
/// a question often has something else above its options.
fn lists(question: &str) -> Vec<Options> {
    let text = unmarked(question);
    let mut open: Vec<Vec<Label>> = Vec::new();
    let mut lists: Vec<Vec<Label>> = Vec::new();
    for label in labels(&text) {
        let same = |list: &&mut Vec<Label>| list[0].style == label.style;
        match open.iter_mut().find(same) {
            Some(list) if label.number == list.len() + 1 => list.push(label),
            Some(list) if label.number == 1 => {
                lists.push(std::mem::replace(list, vec![label]));
            }
            None if label.number == 1 => open.push(vec![label]),
            _ => {}
        }
    }
    lists.extend(open);
    lists.retain(|list| list.len() > 1);
    lists.sort_by_key(|list| std::cmp::Reverse(list[0].at.start));
    lists.truncate(LISTS);
    lists.iter().map(|list| Options::new(&text, list)).collect()
}

/// The text of an option without what joins it to the next one, as in "(A) 3,
/// (B) 4 or (C) 5".
fn unjoined(text: &str, inline: bool) -> &str {
    const SIGNS: [char; 2] = [',', ';'];
    let joins = [
        " or", " o", " ou", " oder", " and", " y", " e", " et", " und",
    ];
    let text = text.trim_end_matches(SIGNS);
    let before = joins.iter().find_map(|word| text.strip_suffix(word));
    let before = before.filter(|_| inline);
    before.map_or(text, |before| before.trim_end_matches(SIGNS))
}

/// Whether a question asks for the option that holds, as in "Which one is
/// true?", or for the one that does not, as in "Which of these is not a mammal?"
fn asks(question: &str) -> Option<bool> {
    // What stands before the options of a line.
    let start = |line| match &labels(line)[..] {
        [first, ..] if first.begins => "",
        [first, _, ..] => &line[..first.at.start],
        _ => line,
    };
    let lines = question.lines().map(start);
    let own: Vec<_> = lines.filter(|line| !line.trim().is_empty()).collect();
    // Its end can also say how to answer.
    let words: Vec<_> = own
        .iter()
        .rev()
        .take(3)
        .flat_map(|line| words(line))
        .collect();
    let any = |lists: &[&List]| {
        let has = |word: &String| lists.iter().any(|list| list.has(word));
        words.iter().any(|(_, word)| has(word))
    };
    let denies = words.iter().any(|(_, word)| DENY.contains(&&**word));
    match any(&[&BAD, &EXCEPT]) || denies {
        true => Some(false),
        false => any(&[&GOOD, &TRUTHS, &FITS]).then_some(true),
    }
}

/// The end of a question, where it asks for something. A long text can stand
/// before it.
fn tail(question: &str) -> &str {
    const LONG: usize = 1 << 15;
    let start = question.len().saturating_sub(LONG);
    let start = (start..question.len()).find(|&at| question.is_char_boundary(at));
    &question[start.unwrap_or(0)..]
}

/// The question that a reply answers.
pub(super) struct Question {
    /// Its end, as a clean text.
    text: String,
    /// Only read for a reply that needs it.
    options: OnceCell<Vec<Options>>,
    measure: OnceCell<Measure>,
    asked: OnceCell<Asked>,
}

impl Question {
    pub(super) fn new(question: &str) -> Self {
        Self {
            text: clean(tail(question)),
            options: OnceCell::new(),
            measure: OnceCell::new(),
            asked: OnceCell::new(),
        }
    }

    /// Its lists of options, the last one first.
    pub(super) fn options(&self) -> &[Options] {
        self.options.get_or_init(|| lists(&self.text))
    }

    /// What its answer can have beside a number.
    pub(super) fn measure(&self) -> &Measure {
        self.measure.get_or_init(|| Measure::new(&self.text))
    }

    /// Which of its words an answer can repeat. The output of a program has
    /// none, and an option is an answer.
    pub(super) fn asked(&self) -> &Asked {
        self.asked.get_or_init(|| {
            if self.measure().exact {
                return Asked::default();
            }
            let text = unmarked(&self.text);
            let mut rest = String::with_capacity(text.len());
            let mut from = 0;
            for options in self.options().iter().rev() {
                rest.push_str(&text[from..options.at.start.max(from)]);
                from = from.max(options.at.end);
            }
            Asked::new(&(rest + &text[from..]), !self.options().is_empty())
        })
    }

    /// Whether it names both texts to choose one of them, as in "le livre ou la livre".
    pub(super) fn chooses(&self, one: &str, other: &str) -> bool {
        let (text, [one, other]) = (fold(&self.text), [one, other].map(fold));
        let has = |part: &str| {
            let edge = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
            !part.is_empty()
                && text.match_indices(part).any(|(at, _)| {
                    edge(text[..at].chars().next_back())
                        && edge(text[at + part.len()..].chars().next())
                })
        };
        !one.contains(&other) && !other.contains(&one) && has(&one) && has(&other)
    }

    /// Whether a line is one of the options with its text and no more. Without
    /// options nobody can tell.
    pub(super) fn spells(&self, line: &str) -> Option<bool> {
        let line = unmarked(line);
        let mut options = self.options().iter();
        (options.len() > 0).then(|| options.any(|o| o.spells(&line, self.measure())))
    }

    /// The sentence that chooses another option than the answer before it does,
    /// as in "C. Wait, it is the shark." What stands later counts more.
    pub(super) fn rival<'a>(
        &self,
        answer: &str,
        announced: bool,
        notes: &[Note<'a>],
    ) -> Option<&'a str> {
        if notes.is_empty() {
            return None;
        }
        let measure = self.measure();
        let texts = Texts::answer(answer, announced, measure);
        let chosen = self.options().iter().find_map(|options| {
            let choice = options.answer(&texts, announced, measure);
            match choice {
                Choice::One(given) => Some((options, given)),
                Choice::Two | Choice::None => None,
            }
        });
        let letter = |note: &Note| kind(note.name) == Kind::Letter;
        let same = |note: &Note| match chosen {
            Some((options, given)) => {
                let texts = Texts::answer(&unmarked(note.name), true, measure);
                let named = options.named(&texts, measure);
                let named = named.filter(|_| note.says == Says::Chosen || !letter(note));
                let one = named.or_else(|| options.labelled(note.name))?;
                Some(one == given)
            }
            // Another letter is another option in any question.
            None => letter(note).then(|| repeats(note.name, answer)),
        };
        // "B) Incorrect" can be an option with its text.
        let spelled = |note: &Note| {
            let whole = unmarked(note.sentence);
            chosen.is_some_and(|(options, _)| options.spells(&whole, measure))
        };
        let known = !self.text.is_empty();
        let asks = if known { asks(&self.text) } else { Some(true) };
        let mut rival = None;
        for note in notes {
            // Whether it says that this option is the answer.
            let chosen = match note.says {
                _ if !letter(note) || spelled(note) => Some(true),
                Says::Chosen => Some(true),
                // "C) Not a mammal" is not the text of the option.
                Says::Spelled(fits) => (fits && chosen.is_none()).then_some(true),
                // "C is wrong" can be said of an answer and of a claim.
                Says::Right(right) => (asks != Some(false)).then_some(right),
                Says::True(holds) => asks.map(|asked| asked == holds),
            };
            let at = Some(note.sentence);
            match (same(note), chosen) {
                (Some(same), Some(true)) => rival = at.filter(|_| !same),
                // "B is false" can answer a question that is not known.
                (Some(true), Some(false)) if known => rival = at,
                // "It is false" names no option. It can say why this one is chosen.
                (None, _) if note.says == Says::Right(false) && !letter(note) => {
                    rival = at.filter(|_| asks != Some(false)).or(rival);
                }
                _ => {}
            }
        }
        rival
    }
}

impl Options {
    fn new(text: &str, labels: &[Label]) -> Self {
        let inline = labels.iter().skip(1).any(|label| !label.begins);
        let last = labels[labels.len() - 1].at.end;
        let end = text[last..].find('\n').map_or(text.len(), |at| last + at);
        let part = |(at, label): (usize, &Label)| {
            let next = labels.get(at + 1).map(|next| next.at.start);
            let part = &text[label.at.end..next.unwrap_or(text.len())];
            let part = &part[..part.floor_char_boundary(LONG)];
            let part = match next {
                // The next label can have the sign of a list before it.
                Some(_) => part
                    .rsplit_once('\n')
                    .filter(|(_, line)| line.chars().all(|c| " -*+•>".contains(c)))
                    .map_or(part, |(part, _)| part),
                None => part.split('\n').next().unwrap_or_default(),
            };
            let words: Vec<&str> = part.split_whitespace().collect();
            let part = words.join(" ");
            let mut texts = Texts::reference(unjoined(&part, inline));
            // "... or (C) blue? Explain your answer."
            let ends = [". ", "? ", "! "].iter().filter_map(|end| part.find(end));
            if let Some(end) = ends.min().filter(|_| next.is_none()) {
                texts.all.extend(Texts::reference(&part[..=end]).all);
            }
            texts
        };
        Self {
            at: labels[0].at.start..end,
            first: labels[0].style.first,
            texts: labels.iter().enumerate().map(part).collect(),
        }
    }

    /// The option with a label such as "B", "(b)", "2." and "option B".
    fn labelled(&self, text: &str) -> Option<usize> {
        let label = chosen(text).trim_matches(|c| "()[].: ".contains(c));
        let number = match self.first {
            '1' => label.parse().ok()?,
            _ if label.len() == 1 => {
                let letter = label.chars().next()?.to_ascii_uppercase();
                let letter = Some(letter).filter(char::is_ascii_uppercase)?;
                letter as usize - 'A' as usize + 1
            }
            _ => return None,
        };
        (1..=self.texts.len()).contains(&number).then(|| number - 1)
    }

    /// The only option with the same text. "Let's eat, Grandma!" and "Lets eat
    /// Grandma!" can both be options, so the closest one counts.
    fn named(&self, texts: &Texts, measure: &Measure) -> Option<usize> {
        let forms: [fn(&str) -> String; 3] = [str::to_owned, str::to_lowercase, |text| {
            without_article(&text.to_lowercase()).to_owned()
        }];
        for form in forms {
            let all = |texts: &Texts| texts.all.iter().map(|text| form(text)).collect();
            let options: Vec<Vec<String>> = self.texts.iter().map(all).collect();
            for text in all(texts) {
                let mut same = (0..options.len()).filter(|&at| options[at].contains(&text));
                if let Some(one) = same.next() {
                    return same.next().is_none().then_some(one);
                }
            }
        }
        let answer = Forms::new(texts, Some(measure));
        let is = |option: &Texts| answer.is(&Forms::new(option, Some(measure)), &measure.moment);
        let mut same = (0..self.texts.len()).filter(|&at| is(&self.texts[at]));
        let one = same.next();
        one.filter(|_| same.next().is_none())
    }

    /// The option of a reference.
    pub(super) fn reference(&self, texts: &Texts, measure: &Measure) -> Option<usize> {
        let core = texts.all.iter().rev().find_map(|text| option(text, true));
        if let Some((label, name)) = core
            && let Some(one) = self.labelled(label)
        {
            let other = self.named(&Texts::reference(name), measure);
            return other.is_none_or(|other| other == one).then_some(one);
        }
        let label = texts.all.iter().find_map(|text| self.labelled(text));
        label.or_else(|| self.named(texts, measure))
    }

    /// Whether a text is the label of an option and its text. "B) Tuna - it has
    /// gills" says more.
    fn spells(&self, text: &str, measure: &Measure) -> bool {
        let pair = option(chosen(bare(text)), true);
        pair.is_some_and(|(label, name)| {
            let one = self.labelled(label);
            one.is_some() && one == self.named(&Texts::reference(reasoned(name)), measure)
        })
    }

    /// The option that a reply chooses.
    pub(super) fn answer(&self, texts: &Texts, announced: bool, measure: &Measure) -> Choice {
        // "Dolphin (B)" and "went (option B)"
        let note = |text| {
            let (name, label) = str::strip_suffix(text, ')')?.rsplit_once(" (")?;
            Some((label, name))
        };
        let pair = |text| option(chosen(text), true).or_else(|| note(text));
        let mut pairs = texts.all.iter().filter_map(|text| pair(text));
        if let Some((one, label, name)) =
            pairs.find_map(|(label, name)| Some((self.labelled(label)?, label, name)))
        {
            let named = self.named(&Texts::answer(name, true, measure), measure);
            let step = !announced && label.starts_with(|c: char| c.is_ascii_digit());
            return match named.or_else(|| self.labelled(name)) {
                Some(other) if other != one => Choice::Two,
                // "1. Convert the hours to minutes." can be a step.
                None if step => Choice::None,
                _ => Choice::One(one),
            };
        }
        let label = texts.all.iter().find_map(|text| self.labelled(text));
        let one = label.or_else(|| self.named(texts, measure));
        one.map_or(Choice::None, Choice::One)
    }
}

/// A text without the article before it, as in "the dolphin".
fn without_article(text: &str) -> &str {
    let after = text
        .split_once(' ')
        .filter(|(word, _)| ARTICLES.contains(word));
    after.map_or(text, |(_, rest)| rest)
}
