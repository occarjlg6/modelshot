//! Where a reply gives its final answer.
use super::{
    after::{Note, after, restates, settles},
    asked::Asked,
    clean::BOX,
    kind::{
        Kind, MARKS, alone, bare, contradicts, figure, kind, numbers, shape, stressed, supposes,
        words,
    },
    list::lettered,
    options::Question,
    said::{self, Says, concluding, judged, listing, negates},
    same::{
        self, DENY, Known, chosen, option, picture, raised, reasoned, reasons, repeats, short,
        unmarked, value,
    },
    words::{
        BAD, BE, BETWEEN, ELSE, GOOD, GUESSES, JOINS, LANGUAGES, List, NO, PARTINGS, PLURALS,
        QUALITIES, STOPS, TITLES, TRUTHS, VAGUE, WRONG, Words, YES,
    },
};
use crate::number::Number;
use std::ops::Range;

/// No short answer is longer. What a stranger writes after it is not read.
const LONG: usize = 2560;

/// How many places of one line can announce an answer. The last ones count.
const PLACES: usize = 8;

/// How many words can stand from "answer" to "is" in "The answer in whole
/// minutes is 85".
const WORDS: usize = 8;

/// How many words of a sentence can stand between a condition and the answer.
const SENTENCE: usize = 40;

/// What names the order of several things, as in "Final order: Ana, Ben, Carla".
const ORDERS: [&str; 6] = ["order", "orden", "ordre", "reihenfolge", "ordem", "ordine"];

/// Verbs for what a program does, as in "The program prints:".
const PRINTS: [&str; 16] = [
    "print",
    "prints",
    "printed",
    "output",
    "outputs",
    "returns",
    "imprime",
    "imprimirá",
    "muestra",
    "affiche",
    "affichera",
    "druckt",
    "gibt",
    "stampa",
    "exibe",
    "mostra",
];

/// The words of a line, in small letters and with their places.
type Line = [(Range<usize>, String)];

/// Where the text after a colon begins, if only marks or a remark in brackets
/// stand before it, as in `**Answer** (in minutes): 85`.
fn colon(text: &str) -> Option<usize> {
    let skip = |from: usize| {
        let rest = text[from..].trim_start_matches(|c| MARKS.contains(&c) || c == ')' || c == ']');
        text.len() - rest.len()
    };
    let at = skip(0);
    let at = match text[at..].starts_with('(') {
        true => {
            let (end, _) = text[at..]
                .char_indices()
                .take(40)
                .find(|(_, c)| *c == ')')?;
            skip(at + end)
        }
        false => at,
    };
    text[at..].starts_with([':', '=']).then_some(at + 1)
}

/// The words of a line that announce an answer, such as "the final answer is".
struct Phrase {
    place: Range<usize>,
    /// "The answer is: 42" gives an answer. "The answer is 42" may only talk
    /// about it.
    gives: bool,
    /// The name of a field, as in {"answer": 42}.
    field: bool,
    /// "I do not think the answer is 42" gives none.
    denied: bool,
    /// "If you count both days, the answer is 43" and "A common wrong answer
    /// is 43" change nothing in a reply that has another answer.
    aside: bool,
}

/// Whether only marks stand between two words of a line.
fn joined(line: &str, one: &Range<usize>, next: &Range<usize>) -> bool {
    let gap = &line[one.end..next.start];
    !gap.is_empty() && gap.chars().all(|c| MARKS.contains(&c))
}

/// The phrases of a line. At the `edge` of a reply, which is its first and its
/// last line, "Total: 42" is one, too.
fn phrases(line: &str, edge: bool) -> Vec<Phrase> {
    let words = words(line);
    let mut found = Vec::new();
    for at in 0..words.len() {
        let first = found.is_empty();
        let mut languages = LANGUAGES.iter();
        found.extend(languages.find_map(|l| phrase(line, &words, at, l, first, edge)));
    }
    let mut found = found.split_off(found.len().saturating_sub(PLACES));
    for Phrase { place, .. } in &mut found {
        // Past the marks that close here, as in `**Answer:** 42`.
        while let Some(mark) = ["**", "__", "*", "_", "`", "\"", "'"].iter().find(|mark| {
            line[place.end..].starts_with(**mark)
                && line[..place.end].matches(**mark).count() % 2 == 1
        }) {
            place.end += mark.len();
        }
    }
    found
}

/// Whether a text announces an answer.
pub(super) fn announces(text: &str) -> bool {
    !phrases(text, false).is_empty()
}

/// The first word that belongs to a noun, as "the" in "the final answer".
fn opening(line: &str, words: &Line, noun: usize, language: &Words) -> usize {
    let mut first = noun;
    while first > 0
        && language.before.has(&words[first - 1].1)
        && joined(line, &words[first - 1].0, &words[first].0)
    {
        first -= 1;
    }
    first
}

/// The first word after a remark in brackets, as "is" in "The answer (in
/// minutes) is 42".
fn beyond(line: &str, words: &Line, last: usize) -> Option<usize> {
    let rest = line[words[last].0.end..].trim_start_matches(|c| MARKS.contains(&c));
    let inside = rest.strip_prefix('(')?;
    let (at, _) = inside.char_indices().take(40).find(|(_, c)| *c == ')')?;
    let close = line.len() - inside.len() + at + 1;
    let next = words.partition_point(|(place, _)| place.start < close);
    let gap = &line[close..words.get(next)?.0.start];
    gap.chars().all(|c| MARKS.contains(&c)).then_some(next)
}

/// The length of the words between a verb and the answer, as in "The answer
/// is, therefore, 42". "The answer is then." has none.
fn linked(text: &str, links: &List) -> usize {
    let skip = |from: usize| {
        let rest = text[from..].trim_start_matches(|c| MARKS.contains(&c) || c == ',');
        text.len() - rest.len()
    };
    let mut end = 0;
    while let Some(rest) = links.after(&text[skip(end)..]) {
        end = text.len() - rest.len();
    }
    let next = &text[skip(end)..];
    let more = next.contains(char::is_alphanumeric) && !next.starts_with(['.', '!', '?', ';']);
    let comma = text[end..].starts_with(',');
    if more && end > 0 {
        end + usize::from(comma)
    } else {
        0
    }
}

/// The phrase around the noun at a place of a line, if it is one.
fn phrase(
    line: &str,
    words: &Line,
    noun: usize,
    language: &Words,
    only: bool,
    edge: bool,
) -> Option<Phrase> {
    let is = |at: usize, list: &List| words.get(at).is_some_and(|(_, word)| list.has(word));
    let joined = |at: usize| joined(line, &words[at].0, &words[at + 1].0);
    let other = is(noun, &language.others);
    if !other && !is(noun, &language.nouns) {
        return None;
    }
    let own = opening(line, words, noun, language);
    let plural = is(noun, &PLURALS);
    if plural && own > 0 && is(own - 1, &ELSE) {
        return None;
    }
    let (mut first, mut last) = (own, noun);
    while is(last + 1, &language.after) && joined(last) {
        last += 1;
    }
    let label = other && !(first..=last).any(|at| is(at, &QUALITIES));
    if label && !edge {
        return None;
    }
    let verb = match is(last + 1, &language.verbs) && joined(last) {
        true => Some(last + 1),
        false => beyond(line, words, last).filter(|&at| is(at, &language.verbs)),
    };
    // "Daher ist die Antwort 42" and "Da 3x = 126 ist, ist die Antwort 42".
    let turned = verb.is_none() && !language.turned.is_empty() && own > 0 && {
        let lead = own > 1 && is(own - 2, &language.turned) && joined(own - 2);
        let comma = own > 1 && line[words[own - 2].0.end..words[own - 1].0.start].contains(',');
        first -= if lead { 2 } else { usize::from(comma) };
        (lead || comma) && is(own - 1, &language.verbs) && joined(own - 1)
    };
    if !turned {
        first = own;
    }
    last = verb.unwrap_or(last);
    let verb = verb.is_some() || turned;
    let end = words[last].0.end;
    let (before, after) = (&line[..words[first].0.start], &line[end..]);
    // Some models write <answer>42</answer>.
    let tag = before.ends_with('<') && after.starts_with('>');
    let field = before.ends_with('"') && after.starts_with('"');
    while first > 0 && is(first - 1, &language.leads) && joined(first - 1) {
        first -= 1;
    }
    let start = words[first].0.start;
    let sentence = line[..start].trim_end_matches(|c: char| !c.is_alphanumeric());
    let gap = &line[sentence.len()..start];
    let opens = sentence.is_empty() || gap.contains(['.', '!', '?', ':', ';', ',', ')']);
    let link = if verb {
        linked(after, &language.links)
    } else {
        0
    };
    // "Answer - 42"
    let dash = || {
        let sign = [" - ", " — "].iter().find(|sign| after.starts_with(**sign));
        sign.filter(|sign| sentence.is_empty() && (!verb || **sign == " — "))
            .map(|sign| sign.len())
    };
    let colon = colon(&after[link..]).map(|at| at + link).or_else(dash);
    if label {
        // "Total = 42" is a line of a calculation.
        let given = colon.is_some_and(|at| {
            after[..at].ends_with(':') && after[at..].contains(char::is_alphanumeric)
        });
        return (sentence.is_empty() && !verb && given).then(|| Phrase {
            place: start..end + colon.unwrap_or(0),
            gives: false,
            field: false,
            denied: false,
            aside: true,
        });
    }
    // "## Final answer" and "Here is the answer" stand above it. "B is the
    // answer" does not.
    let heading = only
        && !gap.ends_with('/')
        && (sentence.is_empty() || first == own)
        && !after.contains(|c: char| c.is_alphanumeric() || ".!?".contains(c));
    let gives = match verb {
        true => colon.is_some(),
        false => tag || (opens || field) && (colon.is_some() || heading),
    };
    // "Why these answers are wrong: ..."
    if !gives && (!verb || plural && is(last + 1, &BAD)) {
        return None;
    }
    let wrong = own > 0 && is(own - 1, &WRONG) && joined(own - 1);
    // "If A lies, B is right, so the answer is B" draws a conclusion.
    let concludes = own > 0
        && is(own - 1, &language.leads)
        && !ends(&line[words[own - 1].0.end..words[own].0.start]);
    let condition = !tag && !field && !concludes && supposed(line, words, own, language);
    Some(Phrase {
        place: start..end + if tag { 1 } else { colon.unwrap_or(link) },
        gives,
        field,
        denied: disowned(line, &words[..=own], language) || guessed(&line[..start]),
        // "The answer is: a if b else c" gives all of it.
        aside: wrong || condition || !gives && depends(line, words, last, language),
    })
}

/// Whether a sentence ends in a text. The point of 3.5 ends none.
fn ends(text: &str) -> bool {
    text.char_indices().any(|(at, c)| match c {
        '.' => !text[at + 1..].starts_with(|c: char| c.is_ascii_digit()),
        _ => ['!', '?', ';'].contains(&c),
    })
}

/// Whether a condition stands before a word in its sentence, as in "If you
/// count both days, the answer is 43".
fn supposed(line: &str, words: &Line, at: usize, language: &Words) -> bool {
    let near = (0..at).rev().take(SENTENCE);
    near.take_while(|&at| !ends(&line[words[at].0.end..words[at + 1].0.start]))
        .any(|at| language.ifs.has(&words[at].1))
}

/// Whether a condition stands after a word and an answer, as in "The answer is
/// 43 if you count both days". In "la respuesta es si" it is the answer.
fn depends(line: &str, words: &Line, at: usize, language: &Words) -> bool {
    let near = (at + 1..words.len()).take(SENTENCE);
    let given = |to: usize| line[words[at].0.end..to].contains(char::is_alphanumeric);
    near.take_while(|&at| !ends(&line[words[at - 1].0.end..words[at].0.start]))
        .any(|at| language.ifs.has(&words[at].1) && given(words[at].0.start))
}

/// Whether the words before the last one deny it, as in "I do not think the"
/// and "The answer cannot be". Another part of the sentence denies nothing.
fn disowned(line: &str, words: &Line, language: &Words) -> bool {
    for at in (0..words.len() - 1).rev().take(WORDS) {
        if !joined(line, &words[at].0, &words[at + 1].0) {
            return false;
        }
        if negates(words, at) {
            return true;
        }
        let lists = [&BETWEEN, &language.verbs, &language.after];
        if !lists.iter().any(|list| list.has(&words[at].1)) {
            return false;
        }
    }
    false
}

/// Whether the words before a phrase give the answer of somebody else, as in
/// "You might think that the answer is 42". "I would say" gives the own one.
fn guessed(text: &str) -> bool {
    let from = text.ceil_char_boundary(text.len().saturating_sub(100));
    let small = text[from..].to_lowercase();
    GUESSES.iter().any(|guess| {
        small.rmatch_indices(guess).next().is_some_and(|(at, _)| {
            let after = small[at + guess.len()..].trim_start_matches(',');
            let near = after.split_whitespace().count() < 5 && !after.contains([',', '.', ';']);
            near && !small[..at].trim_end().ends_with(" i") && small[..at].trim_end() != "i"
        })
    })
}

/// Where the answer begins in a line that announces it in words of its own, as
/// "The answer in minutes is 85" does.
fn loosely(line: &str) -> Option<usize> {
    let words = words(line);
    (0..words.len()).rev().find_map(|at| {
        let language = LANGUAGES.iter().find(|l| l.nouns.has(&words[at].1))?;
        let near = &words[at..words.len().min(at + WORDS)];
        let joined = near.windows(2).take_while(|w| {
            let gap = &line[w[0].0.end..w[1].0.start];
            !gap.is_empty() && gap.chars().all(|c| MARKS.contains(&c) || "(),".contains(c))
        });
        let last = joined.count();
        let verb = |i: &usize| language.verbs.has(&near[*i].1);
        let colon = |i: usize| {
            let rest = &line[near[i].0.end..];
            colon(rest).filter(|at| rest[..*at].ends_with(':'))
        };
        let ends = (0..=last).find_map(|i| Some((i, colon(i)?)));
        // "The answer is wrong: 42" does not give 42.
        let ends = ends.filter(|(i, _)| verb(i) || !(0..*i).any(|i| verb(&i)));
        // In "The answer you are looking for is 85" the last verb counts.
        let (i, skip) = ends.or_else(|| {
            let i = (0..=last).rfind(verb)?;
            Some((i, linked(&line[near[i].0.end..], &language.links)))
        })?;
        let first = opening(line, &words, at, language);
        let denied = disowned(line, &words[..=first], language)
            || disowned(line, &near[..=i], language)
            || guessed(&line[..words[first].0.start]);
        (!denied).then_some(near[i].0.end + skip)
    })
}

/// Whether a text denies what follows it, as "The answer is not" and "This is
/// not the answer:" do.
fn denies(text: &str) -> bool {
    let words = words(text);
    let known = |word: &str| {
        LANGUAGES.iter().any(|l| {
            let lists = [&l.before, &l.nouns, &l.others, &l.after, &l.verbs];
            lists.iter().any(|list| list.has(word))
        })
    };
    let Some((place, _)) = words.last() else {
        return false;
    };
    let ended = text[place.end..].contains(['.', '!', '?']);
    let last = words.iter().rposition(|(_, word)| !known(word));
    !ended && last.is_some_and(|at| negates(&words, at))
}

/// The places of `line` in a box.
fn boxes(line: &str) -> Vec<Range<usize>> {
    let mut found = Vec::new();
    let mut open = Vec::new();
    for (at, c) in line.char_indices() {
        if c == BOX[0] {
            open.push(at + c.len_utf8());
        } else if c == BOX[1]
            && let Some(start) = open.pop()
            && open.is_empty()
        {
            found.push(start..at);
        }
    }
    found
}

/// The place of an answer in a box.
struct Boxed {
    /// With what touches the box, as in -\boxed{42} and \boxed{42} km.
    whole: Range<usize>,
    /// What the box holds, if only a unit stands beside it.
    inside: Option<Range<usize>>,
}

/// What belongs to the box at a place of a line.
fn boxed(line: &str, place: Range<usize>) -> Boxed {
    let sign = |c: &char| "-±√¬~≈<>≤≥$€£¥₹".contains(*c);
    let invisible = |c: char| MARKS.contains(&c) && c != ' ';
    let before = line[..place.start].trim_end_matches(invisible);
    let start = match before.chars().next_back().filter(sign) {
        Some(c) => before.len() - c.len_utf8(),
        None => place.start,
    };
    let held = &line[place.clone()];
    let rest = &line[place.end..];
    let after = rest.trim_start_matches(|c| MARKS.contains(&c));
    let from = line.len() - after.len();
    let whole = |end: usize| Boxed {
        whole: start..end,
        inside: None,
    };
    if let Some(sign) = after.chars().next().filter(|c| "%°‰".contains(*c)) {
        return whole(from + sign.len_utf8());
    }
    if rest
        .trim_start_matches(invisible)
        .starts_with(['/', '^', '*', '×', '·', '+', '-'])
    {
        let end = after.find([' ', ',']).unwrap_or(after.len());
        return whole(from + end);
    }
    // "A and C" and "42, or 43 if you count both days".
    let next = after.trim_start_matches([',', ' ']);
    if let Some(other) = JOINS.after(next) {
        let other = other.trim_start_matches(|c| MARKS.contains(&c));
        if kind(other) == kind(held) && kind(held) != Kind::Word {
            return whole(line.len());
        }
    }
    let mut end = from;
    let mut words = 0;
    for word in after.split_inclusive(' ') {
        let name = word.trim_end_matches(|c: char| c.is_whitespace() || ".,;:!?)".contains(c));
        let unit = name.starts_with(char::is_alphabetic) && !STOPS.has(&name.to_lowercase());
        if !unit {
            break;
        }
        words += 1;
        end += name.len();
        if name.len() + 1 != word.len() || !word.ends_with(' ') {
            break;
        }
        end += 1;
    }
    let unit = (1..4).contains(&words) && figure(held).is_some();
    Boxed {
        whole: start..if unit {
            line[..end].trim_end().len()
        } else {
            place.end
        },
        inside: (unit && start == place.start).then_some(place),
    }
}

/// Where the value of a JSON field ends.
fn field(text: &str) -> usize {
    let next = text.match_indices(',').find(|(at, _)| {
        let name = text[at + 1..].trim_start().strip_prefix('"');
        let after = name.and_then(|name| name.split_once('"'));
        after.is_some_and(|(_, after)| after.trim_start().starts_with(':'))
    });
    let text = next.map_or(text, |(at, _)| &text[..at]);
    let count = |c: char| text.matches(c).count();
    match text.rfind('}') {
        Some(at) if count('}') > count('{') => at,
        _ => text.len(),
    }
}

/// How sure it is that a place gives the answer.
#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Force {
    /// It could be a remark, as in "the answer is clear from the text", or a
    /// sentence such as "Let me think."
    Remark,
    Stressed,
    Said,
    Given,
}

/// An answer that a reply gives.
struct Cue {
    answer: Range<usize>,
    /// Another form of it: what a box holds when a unit stands beside it, or an
    /// earlier answer that this one repeats in a sentence.
    also: Option<Range<usize>>,
    /// Whether it takes the place of any answer before it.
    gives: bool,
    /// How well it stands against an answer after it.
    force: Force,
    announced: bool,
    /// Whether it counts only in a reply that has no other.
    aside: bool,
    /// A later place of the reply that contradicts it.
    rival: Option<Range<usize>>,
}

impl Cue {
    fn new(answer: Range<usize>, force: Force) -> Self {
        Self {
            answer,
            also: None,
            gives: force == Force::Given,
            force,
            announced: true,
            aside: false,
            rival: None,
        }
    }
}

/// Whether a line holds only marks, such as the first line of a block of code.
fn blank(line: &str) -> bool {
    let line = line.trim();
    let marks = |c: char| MARKS.contains(&c) || "$>#".contains(c);
    let rule = |c: char| line.len() > 2 && line.chars().all(|other| other == c);
    let fence = line.strip_prefix("```");
    line.chars().all(marks)
        || ['-', '=', '~'].into_iter().any(rule)
        || fence.is_some_and(|name| !name.contains(['`', ' ']))
}

/// Whether a control sign after this text only ends it. In "The answer is:
/// <|im_end|>" the sign is the answer.
pub(super) fn said(text: &str) -> bool {
    let text = text.trim_end();
    let line = text.rsplit('\n').next().unwrap_or_default();
    let line = &line[line.ceil_char_boundary(line.len().saturating_sub(LONG))..];
    let open = line.starts_with("<|") || line.ends_with([':', '=', '`', '"', '\'', '(']);
    let phrases = phrases(line, false);
    let asked = phrases.last().map(|phrase| &line[phrase.place.end..]);
    !blank(line) && !open && !asked.is_some_and(blank)
}

/// A line without the marks that Markdown puts before its text.
fn item(line: &str) -> &str {
    let rest = raised(line);
    let marks = ["- ", "* ", "+ ", "• "];
    let item = marks.iter().find_map(|mark| rest.strip_prefix(mark));
    item.map_or(rest, str::trim_start)
}

/// The items of a list that has become one line, as in "- Ana, Berta, Carla".
fn entries(line: &str) -> &str {
    let item = item(line);
    if item.contains(", ") { item } else { line }
}

/// Whether two lines give two answers, as the options of a question do. A line
/// such as "= 42" goes on with the one above it, and "35, 7" lists what 42 is
/// made of.
fn rivals(one: &str, other: &str) -> bool {
    let two = alone(one) && alone(other) && !other.starts_with('=');
    // "Step 2: Ben" does not have the form of "Ana", and "35, 7" has none of 42.
    let forms = [one, other].map(|line| (line.contains(", "), line.contains(": ")));
    two && forms[0] == forms[1] && kind(one) == kind(other) && !repeats(one, other)
}

/// A line of a calculation, such as "3x = 126" or "x = 42".
struct Step<'a> {
    /// Where it begins, as after "Therefore,".
    from: usize,
    /// What has the value in "x = 42". In "3x = 126" nothing has it.
    name: Option<&'a str>,
    value: &'a str,
}

impl Step<'_> {
    /// Whether another line gives the same name another value, as the two
    /// solutions of an equation do.
    fn contradicts(&self, other: &Self) -> bool {
        self.name.is_some() && self.name == other.name && self.differs(other)
    }

    fn differs(&self, other: &Self) -> bool {
        let (one, other) = (self.value, other.value);
        match (figure(one), figure(other)) {
            (Some(one), Some(other)) => one != other,
            (None, None) => rivals(one, other),
            _ => false,
        }
    }
}

/// The value of a line that only gives a name one, as in "x = 42".
pub(super) fn solved(line: &str) -> Option<&str> {
    step(line)
        .filter(|step| step.name.is_some())
        .map(|step| step.value)
}

fn step(line: &str) -> Option<Step<'_>> {
    let word = |text: &str| text.chars().all(char::is_alphabetic);
    let lead = line.split_once(", ").filter(|(lead, _)| word(lead));
    let text = lead.map_or(line, |(_, rest)| rest);
    let core = text.trim_matches(|c| MARKS.contains(&c) || c == '$');
    let value = value(core)?;
    let name = core.split('=').next()?.trim();
    // "Check: 6 × 7 = 42" and "Because 3x = 126" are remarks, and "1) x = 42"
    // belongs to a list.
    let explains = words(name)
        .first()
        .is_some_and(|(_, word)| supposes(word) || reasons(word));
    let remark = name.is_empty() || name.contains(':') || explains;
    let listed = item(text) != text || option(core, true).is_some();
    let named = name.starts_with(char::is_alphabetic)
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || " _".contains(c));
    (!remark && !listed && alone(value)).then_some(Step {
        from: line.len() - text.len(),
        name: named.then_some(name),
        value,
    })
}

/// The line with the result of a reply that begins with a calculation, and
/// another line that gives the same name another value. The last line counts.
fn result(lines: &[&str]) -> Option<(usize, Option<usize>)> {
    let first = step(lines[0])?;
    let last = lines.len() - 1;
    let below = lines[1..].iter().take_while(|line| step(line).is_some());
    let below = below.count();
    let at = match step(lines[last]) {
        Some(_) => last,
        None => below,
    };
    let end = step(lines[at])?;
    // "3 × 42 = 126" can explain the "x = 42" at the top.
    let checks = end.name.is_none() && first.name.is_some();
    if checks && (below < last || !end.differs(&first)) {
        return Some((0, None));
    }
    Some(match end.contradicts(&first) {
        true => (0, Some(at)),
        false => (at, None),
    })
}

/// A part of `text` without spaces at its ends, and not longer than an answer.
fn part(text: &str, range: Range<usize>) -> Range<usize> {
    let end = range.end.min(text.floor_char_boundary(range.start + LONG));
    let inside = &text[range.start..end];
    let start = range.start + inside.len() - inside.trim_start().len();
    start..start + inside.trim().len()
}

/// Where a part of a text stands in it.
fn place(text: &str, part: &str) -> Range<usize> {
    let start = part.as_ptr() as usize - text.as_ptr() as usize;
    start..start + part.len()
}

/// Where an answer ends, as in <answer>42</answer>. The tag that closes one of
/// its own belongs to it, as in "The answer is: <b>old</b>".
fn closed(answer: &str) -> usize {
    let mut tags = answer.match_indices("</");
    let end = tags.find(|&(at, _)| {
        let (before, after) = (&answer[..at], &answer[at + 2..]);
        let name = after.split(|c: char| !c.is_alphanumeric() && !"_-".contains(c));
        let opens = name.map(|name| format!("<{name}")).next();
        !blank(before) && !opens.is_some_and(|tag| before.contains(&tag))
    });
    end.map_or(answer.len(), |(at, _)| at)
}

/// What stands after a phrase.
struct Content {
    answer: Range<usize>,
    inside: Option<Range<usize>>,
    /// Whether it is the next line with text.
    under: bool,
    /// The line after it, if that gives one more answer.
    rival: Option<Range<usize>>,
}

/// Whether a second line goes on with the list of the first one, or with the
/// same block of code. Short lists have already become one line.
fn goes_on(text: &str, one: &Range<usize>, next: &Range<usize>) -> bool {
    let fence = |text: &str| text.contains("```");
    let above = text[..one.start].trim_end();
    let above = above.rsplit('\n').next().unwrap_or_default();
    let between = &text[one.end..next.start];
    let [one, next] = [one, next].map(|line| &text[line.clone()]);
    let marked = |line: &str| item(line) != line;
    let options = lettered(item(one)).zip(lettered(item(next)));
    // The reasons against the other options can follow the answer.
    let ordered = options.is_some_and(|(one, next)| one < next && item(next).len() < 60);
    let size = |line: &str| item(line).split(' ').count();
    // "42" and "6 boxes with 7 pens" are no list.
    let alike = marked(one)
        && marked(next)
        && (size(one) > 1 || size(next) == 1)
        && size(one).abs_diff(size(next)) < 3
        && one.ends_with('.') == next.ends_with('.');
    above.starts_with("```") && !fence(between) || ordered || options.is_none() && alike
}

/// Where the answer after a phrase stands. `below` are the next two lines.
fn content(
    text: &str,
    from: usize,
    line: &Range<usize>,
    field: bool,
    below: &[Range<usize>],
) -> Option<Content> {
    let open = |place: Range<usize>| {
        let place = part(text, place);
        place.start..place.start + closed(&text[place])
    };
    let mut place = open(from..line.end);
    if field {
        place.end = place.start + self::field(&text[place.clone()]);
    }
    let under = blank(&text[place.clone()]);
    let mut rival = None;
    if under {
        let below = below.first()?;
        let line = item(&text[below.clone()]);
        let again = |phrase: &Phrase| {
            blank(&line[..phrase.place.start])
                && line[phrase.place.end..].contains(char::is_alphanumeric)
        };
        // The next line announces the answer itself.
        if phrases(line, false).first().is_some_and(again) {
            return None;
        }
        place = open(below.end - line.len()..below.end);
    }
    let whole = if under { below.first() } else { Some(line) };
    if let Some((one, next)) = whole.zip(below.get(usize::from(under))) {
        let adjacent = text[one.end..next.start].matches('\n').count() == 1;
        let given = &text[place.clone()];
        let more = adjacent
            && super::list::single(given, &text[next.clone()])
            && contradicts(&text[next.clone()], given);
        rival = (under && goes_on(text, one, next) || !under && more).then(|| next.clone());
    }
    let mut inside = None;
    if let [only] = &boxes(&text[place.clone()])[..] {
        let boxed = boxed(&text[place.clone()], only.clone());
        let at = |range: Range<usize>| place.start + range.start..place.start + range.end;
        inside = boxed.inside.map(at);
        place = at(boxed.whole);
    }
    let answer = part(text, place);
    (!blank(&text[answer.clone()])).then_some(Content {
        answer,
        inside,
        under,
        rival,
    })
}

/// Whether a text begins with "not" and goes on, as in "The answer is not 42".
fn denied(text: &str) -> bool {
    let mut words = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty());
    let first = words.next().map(str::to_lowercase);
    first.is_some_and(|word| ["not", "nicht"].contains(&&*word)) && words.next().is_some()
}

/// The answer of a reply whose last line gives it in words of its own, as "The
/// answer in minutes is 85" and "So it is 85" do.
fn loose(text: &str, line: &Range<usize>) -> Option<Cue> {
    let words = &text[line.clone()];
    let announced = loosely(words).and_then(|from| {
        let from = line.start + from;
        let Content { answer, inside, .. } = content(text, from, line, false, &[])?;
        let given = &text[answer.clone()];
        let given = alone(reasoned(given)) && !denies(&text[line.start..answer.start]);
        given.then(|| Cue {
            also: inside,
            ..Cue::new(answer, Force::Said)
        })
    });
    announced.or_else(|| {
        let answer = part(text, place(text, concluding(words)?));
        Some(Cue::new(answer, Force::Said))
    })
}

/// The same in a reply with a calculation above that line. "42 × 2 = 84" and
/// "There are 84 chairs." give the number with and without its unit.
fn result_of(text: &str, line: &Range<usize>, above: Option<&Cue>) -> Option<Cue> {
    let cue = loose(text, line)?;
    let step = above.and_then(|above| step(&text[above.answer.clone()]));
    let same = step.filter(|step| {
        let number = figure(step.value);
        number.is_some() && number == figure(&text[cue.answer.clone()])
    });
    Some(Cue {
        also: cue.also.or(same.map(|step| place(text, step.value))),
        ..cue
    })
}

/// How sure it is that the text after a phrase is an answer and no remark.
fn force(phrase: &Phrase, given: &str, long: bool) -> Force {
    let marked = given.starts_with(|c: char| MARKS.contains(&c) || c == '$');
    let short = short(given);
    let first = words(short).into_iter().next();
    let vague = first.is_some_and(|(_, word)| VAGUE.has(&word));
    match (phrase.gives, kind(given)) {
        (true, _) if alone(short) && !phrase.aside => Force::Given,
        // An explanation can begin below "Answer:".
        (true, _) if long => Force::Remark,
        (false, Kind::Word) if marked && vague => Force::Stressed,
        (false, Kind::Word) if vague => Force::Remark,
        (false, Kind::Word) if !alone(short) => Force::Stressed,
        _ => Force::Said,
    }
}

/// The answers that the first of these lines announces.
fn cues(text: &str, lines: &[Range<usize>], edge: bool) -> Vec<Cue> {
    let line = &lines[0];
    let words = &text[line.clone()];
    let phrases = phrases(words, edge);
    let mut found = Vec::new();
    let boxes = boxes(words);
    let opening = phrases
        .first()
        .map_or(words.len(), |first| first.place.start);
    if let Some((first, last)) = boxes.first().zip(boxes.last())
        && first.start <= opening
        && !denies(&words[..first.start])
    {
        // Two boxes in a line are one answer.
        let boxed = match boxes.len() {
            1 => boxed(words, first.clone()),
            _ => Boxed {
                whole: first.start..last.end,
                inside: None,
            },
        };
        let at = |place: Range<usize>| line.start + place.start..line.start + place.end;
        found.push(Cue {
            also: boxed.inside.map(at),
            ..Cue::new(part(text, at(boxed.whole)), Force::Given)
        });
    }
    for (i, phrase) in phrases.iter().enumerate() {
        let from = line.start + phrase.place.end;
        let next = phrases.get(i + 1).map(|next| line.start + next.place.start);
        // "Final answer: the answer is 42" announces one answer twice.
        let twice = next.is_some_and(|next| next <= from || blank(&text[from..next]));
        if twice || phrase.denied {
            continue;
        }
        let Some(content) = content(text, from, line, phrase.field, &lines[1..]) else {
            continue;
        };
        let answer = content.answer;
        if denies(&text[from..answer.start]) || !phrase.gives && denied(&text[from..line.end]) {
            continue;
        }
        let long = content.under && lines.len() > 2;
        let force = force(phrase, &text[answer.clone()], long);
        found.push(Cue {
            gives: phrase.gives && force > Force::Remark && !phrase.aside,
            aside: phrase.aside,
            also: content.inside,
            rival: content.rival.filter(|_| force == Force::Given),
            ..Cue::new(answer, force)
        });
    }
    found
}

/// Whether a line is only a title such as "Solution", "**Step 1**" and
/// "Analysis of the text:".
fn heading(line: &str) -> bool {
    let words = words(line);
    let Some((_, first)) = words.first() else {
        return false;
    };
    let noun = words.len() == 1 && LANGUAGES.iter().any(|l| l.others.has(first));
    let digits = line.contains(|c: char| c.is_ascii_digit());
    let title = TITLES.has(first) && words.len() < 6;
    noun && !digits || title && (words.len() == 1 || stressed(line) || line.ends_with(':'))
}

/// Whether a line is a title such as "**Why other answers are wrong:**".
fn refutes(line: &str) -> bool {
    let title = line.ends_with([':', '?']) || line.starts_with('#') || stressed(line);
    let words = if title { words(line) } else { Vec::new() };
    let has = |list: &List| words.iter().any(|(_, word)| list.has(word));
    has(&PLURALS) && (has(&ELSE) || has(&BAD))
}

/// Whether a line tells what holds of an option, as "C: wrong, it has gills" and
/// "(C) is a fish" do.
fn explains(line: &str) -> bool {
    let line = bare(line).trim_matches(|c| MARKS.contains(&c));
    let Some((_, name)) = option(chosen(line), false) else {
        return speaks(line);
    };
    let words = words(name);
    let first = words.first().map_or("", |(_, word)| word);
    let judges = [&BAD, &GOOD, &TRUTHS, &YES, &NO];
    let judges = judges.iter().any(|list| list.has(first)) || DENY.contains(&first);
    let verb = |word: &str| LANGUAGES.iter().any(|language| language.verbs.has(word));
    // "C) Tuna is a fish"
    let sentence = words.get(1).is_some_and(|(_, word)| verb(word));
    judges || verb(first) || sentence
}

/// Whether lines about other options explain the one above them, as "B) Shark:
/// it has gills" does below "A) Dolphin". Options that only repeat the question
/// all look the same.
fn annotated(line: &str, below: &[&str], question: &Question) -> bool {
    let bold = |line: &str| item(line).starts_with("**");
    if bold(line) && !below.iter().any(|line| bold(line)) {
        return true;
    }
    let spells = question.spells(below[0]);
    if spells == Some(true) {
        return false;
    }
    let signs = [": ", " - ", " — ", " ("];
    let notes = |line: &str| signs.iter().any(|sign| unmarked(line).contains(sign));
    let apart = |is: &dyn Fn(&str) -> bool| !is(line) && below.iter().all(|line| is(line));
    let whole = || lettered(&unmarked(line)).is_none() || question.spells(line) == Some(true);
    spells.is_some() && whole()
        || apart(&notes)
        || apart(&|line| item(line) != line)
        || apart(&explains)
}

/// Whether a line is a sentence about an option, as "C is right" and "C has
/// gills" are. "C) green" is an option.
fn speaks(line: &str) -> bool {
    let line = line.trim_matches(|c| MARKS.contains(&c));
    let label = chosen(line).split_once(' ');
    label.is_some_and(|(label, rest)| {
        label.trim_matches('*').len() == 1 && rest.starts_with(char::is_lowercase)
    })
}

/// Whether a line with the letter of an option chooses it. "C is wrong" and "C
/// has gills" do not.
fn chooses(line: &str) -> bool {
    let no = [Says::Right(false), Says::True(false)];
    judged(line).map_or(!speaks(line), |(_, says)| !no.contains(&says))
}

/// Whether a line is a number, a time, a date or an option and nothing else.
fn settled(line: &str) -> bool {
    let core = line
        .trim_matches(|c| MARKS.contains(&c) || c == '$' || picture(c))
        .trim_end_matches('.');
    let number = || Number::read(core).is_some() || shape(core).is_some();
    alone(line) && (kind(line) == Kind::Letter && chooses(line) || number())
}

/// Whether two lines are lists that share an item, as two orders of the same
/// names do. "60, 2" and "70, 3" are two lists, too.
fn reordered(one: &str, other: &str) -> bool {
    let [one, other] = [one, other].map(|line| line.trim_matches(|c| MARKS.contains(&c)));
    let items = |line: &str| -> Vec<String> {
        let items = line.trim_end_matches('.').split(", ");
        items.map(|item| item.trim().to_lowercase()).collect()
    };
    let (first, second) = (items(one), items(other));
    let shared = || first.iter().any(|item| second.contains(item));
    let list = |line: &str, items: &[String]| {
        items.len() > 1 && alone(line) && !line.contains([':', '=', '?'])
    };
    let lists = list(one, &first) && list(other, &second);
    // "Actually, Ana, Ben" gives "Ana, Ben" again.
    let same = || repeats(other, one) || listing(other) == listing(one);
    lists && (numbers(one) && numbers(other) || shared()) && !same()
}

/// Whether a line only takes its leave, as "Hope this helps!" does.
pub(super) fn parting(line: &str) -> bool {
    let line = item(line).trim_start_matches(|c| MARKS.contains(&c));
    PARTINGS.after(&line.to_lowercase()).is_some()
}

/// The value that a sentence stresses at its end, as in "The distance is **3
/// km**." and `The missing word is "the".`
fn pointed<'a>(sentence: &'a str, asked: &Asked) -> Option<&'a str> {
    const PAIRS: [(&str, &str); 7] = [
        ("**", "**"),
        ("`", "`"),
        ("\"", "\""),
        ("“", "”"),
        ("„", "“"),
        ("«", "»"),
        ("\u{e002}", "\u{e002}"),
    ];
    let end = |text: &str| text.trim_end_matches(['.', '!', ' ']).len();
    let core = &sentence[..end(sentence)];
    let (before, value) = PAIRS.iter().find_map(|(open, close)| {
        let inside = core.strip_suffix(close)?;
        let (before, value) = inside.rsplit_once(open)?;
        let one = !before.contains(open) && !before.contains(close);
        one.then(|| (before, value[..end(value)].trim()))
    })?;
    let words = words(before);
    let (_, verb) = words.last()?;
    let sure = BE.has(verb) && !(0..words.len()).any(|at| negates(&words, at));
    let supposed = || words.iter().any(|(_, word)| supposes(word));
    let fits = sure && !value.is_empty() && !supposed();
    (fits && asked.allows(before, value)).then_some(value)
}

/// Whether a line is a sentence such as "Let me think."
fn sentence(line: &str) -> bool {
    let line = line.trim_matches(|c| MARKS.contains(&c));
    line.ends_with('.') && line.split(' ').count() > 2 && kind(line) != Kind::Number
}

impl Cue {
    /// The answer, if a later sentence gives it again, as "Answer: Ana came
    /// second." does after "The answer is: Ana".
    fn restated(&self, text: &str, sentence: &str) -> Option<Range<usize>> {
        let forms = [Some(&self.answer), self.also.as_ref()];
        let same = |at: &&Range<usize>| restates(sentence, &text[(*at).clone()]);
        let found = forms.into_iter().flatten().find(same);
        found.filter(|_| self.force > Force::Remark).cloned()
    }
}

/// The final answer of a reply.
pub(super) enum Found<'a> {
    One {
        answer: Range<usize>,
        also: Option<Range<usize>>,
        notes: Vec<Note<'a>>,
        announced: bool,
    },
    /// Two places that give different answers.
    Two([Range<usize>; 2]),
}

/// Find the final answer of a reply, or `None` in one without text.
pub(super) fn find<'a>(text: &'a str, question: &Question) -> Option<Found<'a>> {
    let mut all = Vec::new();
    let mut start = 0;
    for line in text.split('\n') {
        let inside = start + line.len() - line.trim_start().len();
        all.push(inside..inside + line.trim().len());
        start += line.len() + 1;
    }
    let filled: Vec<usize> = (0..all.len())
        .filter(|&i| !blank(&text[all[i].clone()]))
        .collect();
    let lines: Vec<Range<usize>> = filled.iter().map(|&i| all[i].clone()).collect();
    let line = |i: usize| &text[lines[i].clone()];
    let whole = |i: usize, force| {
        let from = step(line(i)).map_or(0, |step| step.from);
        Cue {
            gives: false,
            announced: false,
            ..Cue::new(part(text, lines[i].start + from..lines[i].end), force)
        }
    };
    let last = lines.len().checked_sub(1)?;
    let last = (0..=last).rfind(|&i| !parting(line(i))).unwrap_or(last);
    let label = |i: usize| lettered(&unmarked(line(i))).map(str::to_owned);
    let below: Vec<_> = (1..=last)
        .map_while(|i| label(i).map(|_| line(i)))
        .collect();
    // Options in their order can only repeat the question.
    let letter = last > 0 && kind(line(0)) == Kind::Letter;
    let listed = last > 0
        && match (label(0), label(1)) {
            (Some(one), Some(next)) => one < next && !annotated(line(0), &below, question),
            // "A" above "B) Shark: it has gills" and "C is wrong."
            (None, Some(_)) if letter => !annotated(line(0), &below, question),
            (_, None) if letter && explains(line(1)) => false,
            _ => rivals(line(0), line(1)) && kind(line(0)).plain() || reordered(line(0), line(1)),
        };
    // A title such as "Final answer" is no answer.
    let title = line(0).starts_with('#') || !phrases(line(0), true).is_empty() || heading(line(0));
    let begins = !title && item(line(0)) == line(0);
    let texts: Vec<&str> = lines.iter().map(|line| &text[line.clone()]).collect();
    let force = match settled(line(0)) {
        true => Force::Given,
        false if sentence(line(0)) => Force::Remark,
        false => Force::Said,
    };
    let result = result(&texts).filter(|_| begins);
    let asked = question.asked();
    // "The trip takes 85 minutes. It leaves at 9:40." A first step, as "They
    // have 8 apples in total." can be, gives way to the result in the last line.
    let told = || {
        let (first, end) = (same::sentence(line(0)), line(last));
        let value = asked.complete(first).filter(|value| !asked.tells(value))?;
        let results = [
            asked.concluded(end).and_then(|end| asked.given(end)),
            loose(text, &lines[last]).map(|cue| &text[cue.answer]),
            step(end).map(|step| step.value),
            Some(end).filter(|end| alone(end) && !end.contains(", ")),
        ];
        let mut results = results.into_iter().flatten();
        let step = results.any(|result| contradicts(result, value));
        (!step).then(|| Cue {
            answer: part(text, place(text, first)),
            ..whole(0, Force::Given)
        })
    };
    let mut best = match result {
        Some((at, rival)) => Some(Cue {
            rival: rival.map(|at| lines[at].clone()),
            ..whole(at, Force::Said)
        }),
        None if !begins || listed => None,
        None => told().or_else(|| match alone(line(0)) {
            true => Some(whole(0, force)),
            false => said::opening(line(0), last == 0).map(|value| Cue {
                answer: part(text, place(text, value)),
                ..whole(0, Force::Said)
            }),
        }),
    };
    let refuted = (0..=last).find(|&i| refutes(line(i))).unwrap_or(last);
    for i in 0..lines.len() {
        // "* Answer: 43" below "Why other answers are wrong:"
        let other = i > refuted && item(line(i)) != line(i);
        for cue in cues(text, &lines[i..], i == 0 || i == last) {
            let cue = Cue {
                gives: cue.gives && !other,
                aside: cue.aside || other,
                ..cue
            };
            let Some(old) = &mut best else {
                best = Some(cue);
                continue;
            };
            let (new, given) = (&text[cue.answer.clone()], &text[old.answer.clone()]);
            let firm = old.announced && old.force > Force::Remark || kind(given).plain();
            if cue.aside && !old.aside && firm {
                continue;
            }
            // "The answer is: Carla. … Final order: Ana, Ben, Carla"
            let order = || {
                let start = lines[i].start.min(cue.answer.start);
                let title = words(&text[start..cue.answer.start]);
                let names = title.iter().any(|(_, word)| ORDERS.contains(&&**word));
                let one = same::items(given).len() == 1 && same::items(new).len() > 1;
                names && one && Known::new(given).stands_in(new)
            };
            if cue.gives && old.gives && order() {
                old.also = Some(cue.answer);
            } else if cue.gives {
                let also = cue.also.clone().or_else(|| old.restated(text, new));
                best = Some(Cue { also, ..cue });
            } else if repeats(new, given) {
                old.rival = None;
            } else if old.force == Force::Given {
                if cue.force > Force::Remark && contradicts(new, given) {
                    old.rival = Some(cue.answer);
                }
            } else if cue.force >= old.force && (cue.force > Force::Remark || old.announced) {
                best = Some(cue);
            }
        }
    }
    let mut spelled = None;
    // An explanation can end with the answer in a line of its own.
    if last > 0 {
        let at = filled[last];
        let fence = |i: usize| {
            all.get(i)
                .is_some_and(|l| text[l.clone()].starts_with("```"))
        };
        let block = at > 0 && fence(at - 1) && fence(at + 1);
        let end = raised(line(last));
        let above = line(last - 1);
        let step = step(end);
        // "B" below the options of the question is no other one.
        let repeated = question.spells(above) == Some(true) && label(last - 1) >= label(last);
        let other = !repeated
            && match (&step, self::step(above)) {
                (Some(step), above) => above.is_some_and(|above| step.contradicts(&above)),
                (None, None) => {
                    rivals(entries(above), entries(end)) || item(above) != above && item(end) != end
                }
                (None, Some(_)) => false,
            };
        // "Total: 42" has a phrase for its answer, and the list "42 apples, 3
        // pears" can explain an answer above it.
        let list = entries(end) != end;
        let stands = (block || (alone(end) || step.is_some()) && !other)
            && (kind(end) != Kind::Letter || chooses(end))
            && !denies(above)
            && !(list && best.is_some())
            && phrases(end, true).is_empty();
        // "6 × 7 = 42" can explain the answer in the first line.
        let plain = kind(end).plain() && step.is_none();
        let clear = block || stressed(end) || plain;
        let vague = match &best {
            None => true,
            Some(best) if best.aside => plain,
            Some(best) if best.announced => best.force < Force::Said && clear,
            Some(best) if best.force == Force::Remark => {
                !sentence(end) && item(end) == end || clear
            }
            Some(best) => best.force != Force::Given && clear,
        };
        if stands && vague {
            best = Some(match list {
                true => Cue {
                    answer: part(text, place(text, entries(end))),
                    ..whole(last, Force::Given)
                },
                false => whole(last, Force::Given),
            });
        } else if stands && let Some(best) = &mut best {
            let given = &text[best.answer.clone()];
            // "Paris" and "London" in the last line, but not "That is why."
            let size = |line: &str| line.split(' ').count();
            let verb = |word: &str| LANGUAGES.iter().any(|l| l.verbs.has(word));
            let says = words(end).iter().any(|(_, word)| verb(word));
            let name = matches!(kind(end), Kind::Name | Kind::Word) && !says;
            let two = name && size(end) == size(given) && !settles(end) && !heading(end);
            // "Total = 43"
            let total = |step: &Step| {
                let name = step.name.unwrap_or_default().to_lowercase();
                let known = LANGUAGES.iter().any(|l| l.others.has(&name));
                known && settled(step.value) && settled(given) && contradicts(step.value, given)
            };
            let contradicts = contradicts(end, given);
            // What "C) Trout" and "C is right" say depends on the question.
            let label = lettered(chosen(bare(end))).filter(|_| kind(end) == Kind::Letter);
            spelled = label
                .filter(|_| contradicts && settled(end))
                .map(|name| Note {
                    sentence: line(last),
                    name,
                    says: Says::Spelled(!explains(end)),
                });
            let option = settled(end) && label.is_none() && !speaks(end);
            let rival = (option || two) && contradicts;
            if rival || reordered(given, end) || step.as_ref().is_some_and(total) {
                best.rival = Some(lines[last].clone());
            }
        }
    }
    // "The answer in minutes is 85" says more than a calculation above it, and
    // "The true count is 43" says more than "The naive answer is 42".
    let sure = best.as_ref().is_some_and(|best| {
        !best.aside && best.force > Force::Remark && (best.announced || result.is_none())
    });
    // "**B**. The statement is correct." begins with its answer.
    let first = same::sentence(line(0));
    let opens = last == 0
        && first.len() < line(0).len()
        && (settled(first) || stressed(first.trim_end_matches('.')));
    let best = match sure || opens {
        true => best,
        false => {
            let stated = || {
                let clause = asked.concluded(line(last))?;
                Some(Cue::new(place(text, clause), Force::Said))
            };
            // "The program prints:" stands above the output.
            let printed = || {
                let words = words(line(0));
                let prints = words.iter().any(|(_, word)| PRINTS.contains(&&**word));
                let program = question.measure().exact && prints && line(0).ends_with(':');
                let below = content(text, lines[0].end, &lines[0], false, &lines[1..]);
                let below = below.filter(|below| program && below.rival.is_none());
                below.map(|below| Cue::new(below.answer, Force::Said))
            };
            // "Ben came second. … The winner is **Ana**."
            let weak = best
                .as_ref()
                .is_none_or(|best| best.force == Force::Remark && !best.announced);
            let called = || {
                let end = line(last);
                let sentence = said::sentences(end, 0..end.len()).pop()?;
                let value = pointed(&end[sentence], asked).or_else(|| asked.measured(end))?;
                Some(Cue::new(place(text, value), Force::Said))
            };
            let result = result_of(text, &lines[last], best.as_ref());
            let result = result.or_else(stated).or_else(printed);
            result.or_else(|| called().filter(|_| weak)).or(best)
        }
    };
    let Some(best) = best.or_else(|| (!listed).then(|| whole(0, Force::Said))) else {
        return Some(Found::Two([lines[0].clone(), lines[1].clone()]));
    };
    let after = |answer: &Range<usize>| after(text, &lines, answer, false);
    let later = after(&best.answer);
    // "10 days. … So the snail needs 8 days."
    let overtaken = || match best.announced {
        true => None,
        false => asked.overtaken(text, &lines, &best.answer),
    };
    let rival = best.rival.clone().or(later.rival).or_else(overtaken);
    Some(match rival {
        Some(rival) => Found::Two([best.answer, part(text, rival)]),
        None => Found::One {
            also: best
                .also
                .or_else(|| {
                    let sentence = short(&text[best.answer.clone()]);
                    Some(place(text, pointed(sentence, asked)?))
                })
                .filter(|also| after(also).rival.is_none()),
            notes: later.notes.into_iter().chain(spelled).collect(),
            answer: best.answer,
            announced: best.announced,
        },
    })
}
