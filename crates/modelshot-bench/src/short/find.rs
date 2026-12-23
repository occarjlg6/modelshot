//! Where a reply gives its final answer.
use super::{
    clean::BOX,
    same::{chosen, mentions, option, repeats, sentence, short, unmarked},
};
use crate::number::Number;
use std::ops::Range;

/// The words that announce an answer in one language, in small letters.
struct Words {
    /// What can stand before the noun, as in "Final answer: 42".
    before: &'static [&'static str],
    nouns: &'static [&'static str],
    /// What can stand after it, as in "La respuesta final es 42".
    after: &'static [&'static str],
    verbs: &'static [&'static str],
    /// What makes "Here is the answer: 42" an answer, while "Check the
    /// answer: 6 × 7" is none.
    leads: &'static [&'static str],
}

const LANGUAGES: [Words; 6] = [
    Words {
        before: &["the", "my", "final", "correct", "right", "short"],
        nouns: &["answer", "answers"],
        after: &["to", "the", "this", "question", "should", "would", "must"],
        verbs: &["is", "are", "be"],
        leads: &["here", "is", "s", "this", "so", "thus", "therefore"],
    },
    Words {
        before: &["la", "las", "mi"],
        nouns: &["respuesta", "respuestas"],
        after: &[
            "a",
            "la",
            "pregunta",
            "final",
            "finales",
            "correcta",
            "correctas",
            "corta",
            "debe",
            "debería",
        ],
        verbs: &["es", "son", "ser", "sería"],
        leads: &["aquí", "está", "tienes", "esta", "es", "entonces"],
    },
    Words {
        before: &["la", "les", "ma", "bonne", "bonnes"],
        nouns: &["réponse", "réponses"],
        after: &[
            "à",
            "la",
            "question",
            "finale",
            "finales",
            "correcte",
            "correctes",
            "courte",
            "doit",
            "devrait",
        ],
        verbs: &["est", "sont", "être", "serait"],
        leads: &["voici", "c", "est", "donc"],
    },
    Words {
        before: &[
            "die",
            "meine",
            "finale",
            "endgültige",
            "richtige",
            "korrekte",
            "kurze",
        ],
        nouns: &["antwort", "antworten", "endantwort"],
        after: &["auf", "die", "frage"],
        verbs: &["ist", "sind", "lautet", "lauten", "wäre"],
        leads: &["hier", "ist", "das", "also"],
    },
    Words {
        before: &["a", "as", "minha"],
        nouns: &["resposta", "respostas"],
        after: &[
            "à", "a", "para", "pergunta", "final", "finais", "correta", "corretas", "curta",
            "deve", "deveria",
        ],
        verbs: &["é", "são", "ser", "seria"],
        leads: &["aqui", "está", "esta", "é", "então"],
    },
    Words {
        before: &["la", "le", "mia"],
        nouns: &["risposta", "risposte"],
        after: &[
            "alla", "domanda", "finale", "finali", "corretta", "corrette", "breve", "deve",
            "dovrebbe",
        ],
        verbs: &["è", "sono", "essere", "sarebbe"],
        leads: &["ecco", "questa", "è", "quindi"],
    },
];

/// What begins a sentence that takes the answer before it back, or adds
/// another one, as in "The answer is 42. Actually, 41."
const TURNS: [&str; 47] = [
    "actually",
    "wait",
    "sorry",
    "correction",
    "oops",
    "hmm",
    "hold on",
    "on second thought",
    "or",
    "alternatively",
    "maybe",
    "perhaps",
    "en realidad",
    "espera",
    "perdón",
    "corrección",
    "mejor dicho",
    "o",
    "quizás",
    "tal vez",
    "en fait",
    "attends",
    "attendez",
    "pardon",
    "plutôt",
    "ou",
    "peut-être",
    "eigentlich",
    "moment",
    "warte",
    "entschuldigung",
    "korrektur",
    "oder",
    "vielleicht",
    "na verdade",
    "espere",
    "desculpe",
    "correção",
    "aliás",
    "talvez",
    "in realtà",
    "aspetta",
    "scusa",
    "correzione",
    "anzi",
    "oppure",
    "forse",
];

/// The same, but only before a comma or a point. "No other option fits" takes
/// nothing back.
const DENIALS: [&str; 4] = ["no", "non", "nein", "não"];

/// Marks that Markdown, LaTeX and quotations put around words.
const MARKS: [char; 8] = [' ', '*', '_', '`', '"', '\'', BOX[0], BOX[1]];

/// No short answer is longer. What a stranger writes after it is not read.
const LONG: usize = 1024;

/// How many places of one line can announce an answer. The last ones count.
const PLACES: usize = 8;

/// The words of `line`, in small letters and with their places.
fn words(line: &str) -> Vec<(Range<usize>, String)> {
    let mut found = Vec::new();
    let mut start = None;
    for (at, c) in line.char_indices().chain([(line.len(), ' ')]) {
        match (c.is_alphabetic(), start) {
            (true, None) => start = Some(at),
            (false, Some(from)) => {
                found.push((from..at, line[from..at].to_lowercase()));
                start = None;
            }
            _ => {}
        }
    }
    found
}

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
}

fn phrases(line: &str) -> Vec<Phrase> {
    let words = words(line);
    let is = |at: usize, list: &[&str]| words.get(at).is_some_and(|(_, w)| list.contains(&&**w));
    // Whether only marks stand between a word and the next one.
    let joined = |at: usize| {
        let gap = &line[words[at].0.end..words[at + 1].0.start];
        !gap.is_empty() && gap.chars().all(|c| MARKS.contains(&c))
    };
    let mut found = Vec::new();
    for (i, (_, word)) in words.iter().enumerate() {
        let Some(language) = LANGUAGES.iter().find(|l| l.nouns.contains(&&**word)) else {
            continue;
        };
        let (mut first, mut last) = (i, i);
        while is(last + 1, language.after) && joined(last) {
            last += 1;
        }
        let verb = is(last + 1, language.verbs) && joined(last);
        last += usize::from(verb);
        while first > 0 && is(first - 1, language.before) && joined(first - 1) {
            first -= 1;
        }
        let end = words[last].0.end;
        let (before, after) = (&line[..words[first].0.start], &line[end..]);
        // Some models write <answer>42</answer>.
        let tag = before.ends_with('<') && after.starts_with('>');
        let field = before.ends_with('"') && after.starts_with('"');
        while first > 0 && is(first - 1, language.leads) && joined(first - 1) {
            first -= 1;
        }
        let start = words[first].0.start;
        let sentence = line[..start].trim_end_matches(|c: char| !c.is_alphanumeric());
        let gap = &line[sentence.len()..start];
        let opens = sentence.is_empty() || gap.contains(['.', '!', '?', ':', ';', ',', ')']);
        let colon = colon(after);
        // "## Final answer" stands above the answer.
        let heading =
            found.is_empty() && !gap.ends_with('/') && !after.contains(char::is_alphanumeric);
        let gives = match verb {
            true => colon.is_some(),
            false => tag || (opens || field) && (colon.is_some() || heading),
        };
        if !verb && !gives {
            continue;
        }
        let mut end = end + if tag { 1 } else { colon.unwrap_or(0) };
        // Past the marks that close here, as in `**Answer:** 42`.
        while let Some(mark) = ["**", "__", "*", "_", "`", "\"", "'"].iter().find(|mark| {
            line[end..].starts_with(**mark) && line[..end].matches(**mark).count() % 2 == 1
        }) {
            end += mark.len();
        }
        found.push(Phrase {
            place: start..end,
            gives,
            field,
        });
    }
    found.split_off(found.len().saturating_sub(PLACES))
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

/// Where the value of a JSON field ends.
fn value(text: &str) -> usize {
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

/// What an answer is, as far as its first word tells.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Number,
    Letter,
    Name,
    /// It begins with a small letter, as "clear from the text" does.
    Word,
}

fn kind(answer: &str) -> Kind {
    let answer = answer.trim_start_matches(|c: char| !c.is_alphanumeric());
    let mut letters = chosen(answer).trim_start_matches(['(', '[', '*']).chars();
    let first = letters.next().unwrap_or(' ');
    let next = letters.next().unwrap_or('.');
    match first {
        _ if first.is_numeric() => Kind::Number,
        // "A dolphin" and "I think" do not name an option.
        'A' | 'I' if next == ' ' => Kind::Name,
        // "a number" is no option, and "a)" is.
        _ if first.is_uppercase() && !next.is_alphanumeric() => Kind::Letter,
        _ if first.is_lowercase() && [')', '.', ',', ':', '*'].contains(&next) => Kind::Letter,
        _ if first.is_lowercase() => Kind::Word,
        _ => Kind::Name,
    }
}

/// How sure it is that a place gives the answer.
#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Force {
    /// It could be a remark, as in "the answer is clear from the text".
    Remark,
    Stressed,
    Said,
    Given,
}

/// An answer that a reply gives.
struct Cue {
    answer: Range<usize>,
    /// Whether it takes the place of any answer before it.
    gives: bool,
    /// How well it stands against an answer after it.
    force: Force,
    announced: bool,
    /// A later place of the reply that contradicts it.
    rival: Option<Range<usize>>,
}

/// The number that a text begins with. 6 × 7 has none, because it can explain
/// the answer 42.
fn figure(text: &str) -> Option<Number> {
    let text = unmarked(text);
    let text = text.trim_start_matches(|c: char| !c.is_alphanumeric() && c != '-');
    let end = text.find(|c: char| !c.is_ascii_digit() && !"-.,".contains(c));
    let (number, rest) = text.split_at(end.unwrap_or(text.len()));
    let sum = ['+', '-', '*', '/', '×', '·', '÷', '=', '^'];
    let sum = rest.trim_start().starts_with(sum);
    Number::read(number.trim_end_matches(['.', ','])).filter(|_| !sum)
}

/// Whether a later answer is another one than the first.
fn contradicts(new: &str, given: &str) -> bool {
    kind(new) == kind(given)
        && !repeats(new, given)
        && match kind(new) {
            Kind::Number => figure(new).is_some_and(|new| Some(new) != figure(given)),
            _ => alone(short(new)),
        }
}

/// Whether the text after an answer takes it back.
fn retracts(text: &str, given: &str) -> bool {
    let text = text.trim_start_matches(|c: char| !c.is_alphanumeric());
    let small = text.to_lowercase();
    let after = |word: &str| {
        small
            .strip_prefix(word)
            .filter(|r| !r.starts_with(char::is_alphanumeric))
    };
    let turn = TURNS.iter().find_map(|word| after(word));
    let denial = DENIALS
        .iter()
        .find_map(|word| after(word).filter(|r| r.starts_with([',', '.'])));
    let Some(rest) = turn.or(denial) else {
        return false;
    };
    let same = kind(given);
    let another = text.split(' ').skip(1).any(|word| {
        let word = word.trim_matches(|c: char| !c.is_alphanumeric());
        match same {
            Kind::Number => word.starts_with(|c: char| c.is_ascii_digit()),
            Kind::Letter => {
                word.len() == 1 && word != "I" && word != "A" && word == word.to_uppercase()
            }
            _ => false,
        }
    });
    !mentions(rest, given) && (another || rest.split_whitespace().count() <= 3)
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

/// Whether a line as a whole is stressed, as models do with a final answer.
fn stressed(line: &str) -> bool {
    ["**", "$$", "$", "`"].iter().any(|mark| {
        let inside = line.strip_prefix(mark).and_then(|l| l.strip_suffix(mark));
        inside.is_some_and(|inside| !inside.is_empty() && !inside.contains(mark))
    })
}

/// A line without the mark of a list.
fn item(line: &str) -> &str {
    let line = line.trim_start_matches([' ', '>', '#']);
    let marks = ["- ", "* ", "+ ", "• "];
    marks
        .iter()
        .find_map(|mark| line.strip_prefix(mark))
        .unwrap_or(line)
}

/// Whether a text can be an answer and nothing else. A sentence cannot, and
/// neither can a numbered step.
fn alone(text: &str) -> bool {
    let core = text.trim_matches(|c| MARKS.contains(&c));
    let open = [":", "!", "?", ",", ".."];
    let brief = |part: &str| part.trim().split(' ').count() <= 3;
    let whole = match option(core, true) {
        Some((label, _)) => !label.starts_with(|c: char| c.is_ascii_digit()),
        None => core.split(',').all(brief) || stressed(text),
    };
    whole && !open.iter().any(|sign| core.ends_with(sign))
}

/// Whether two lines give two answers, as the options of a question do.
fn rivals(one: &str, other: &str) -> bool {
    alone(one) && alone(other) && kind(one) == kind(other) && !repeats(one, other)
}

/// A part of `text` without spaces at its ends, and not longer than an answer.
fn part(text: &str, range: Range<usize>) -> Range<usize> {
    let end = range.end.min(text.floor_char_boundary(range.start + LONG));
    let inside = &text[range.start..end];
    let start = range.start + inside.len() - inside.trim_start().len();
    start..start + inside.trim().len()
}

/// The answers that a line announces. `below` is the next line with text.
fn cues(text: &str, line: Range<usize>, below: Option<Range<usize>>) -> Vec<Cue> {
    let content = &text[line.clone()];
    let phrases = phrases(content);
    let mut found = Vec::new();
    let boxed = boxes(content);
    let opening = phrases
        .first()
        .map_or(content.len(), |first| first.place.start);
    if let Some(first) = boxed.first().filter(|first| first.start <= opening) {
        // Two boxes in a line are one answer.
        let end = boxed.last().map_or(first.end, |last| last.end);
        found.push(Cue {
            answer: part(text, line.start + first.start..line.start + end),
            gives: true,
            force: Force::Given,
            announced: true,
            rival: None,
        });
    }
    for (i, phrase) in phrases.iter().enumerate() {
        let mut answer = part(text, line.start + phrase.place.end..line.end);
        let next = phrases.get(i + 1).map(|next| line.start + next.place.start);
        // "Final answer: the answer is 42" announces one answer twice.
        if next.is_some_and(|next| blank(&text[line.start + phrase.place.end..next])) {
            continue;
        }
        if let Some(end) = text[answer.clone()].find("</") {
            answer.end = answer.start + end;
        }
        if phrase.field {
            answer.end = answer.start + value(&text[answer.clone()]);
        }
        let mut under = false;
        if blank(&text[answer.clone()]) {
            let Some(below) = below.clone() else { continue };
            let next = item(&text[below.clone()]);
            let start = below.end - next.len();
            let again = self::phrases(next);
            if again
                .first()
                .is_some_and(|first| blank(&next[..first.place.start]))
            {
                continue;
            }
            under = true;
            answer = part(text, start..below.end);
            if let Some(end) = text[answer.clone()].find("</") {
                answer.end = answer.start + end;
            }
        }
        if let [only] = &boxes(&text[answer.clone()])[..] {
            answer = part(text, answer.start + only.start..answer.start + only.end);
        }
        answer = part(text, answer);
        let given = &text[answer.clone()];
        let word = given.split(' ').next().unwrap_or_default().to_lowercase();
        if blank(given) || !phrase.gives && ["not", "nicht"].contains(&&*word) {
            continue;
        }
        let marked = given.starts_with(|c: char| MARKS.contains(&c) || c == '$');
        let force = match (phrase.gives, kind(given)) {
            (true, _) if alone(short(given)) => Force::Given,
            // An explanation can stand below "Answer:".
            (true, _) if under => Force::Remark,
            (true, _) => Force::Said,
            (false, Kind::Word) if marked => Force::Stressed,
            (false, Kind::Word) => Force::Remark,
            (false, _) => Force::Said,
        };
        found.push(Cue {
            answer,
            gives: phrase.gives && force > Force::Remark,
            force,
            announced: true,
            rival: None,
        });
    }
    found
}

/// Whether a line is a number or an option and nothing else.
fn settled(line: &str) -> bool {
    let core = line
        .trim_matches(|c| MARKS.contains(&c) || c == '$')
        .trim_end_matches('.');
    alone(line) && (kind(line) == Kind::Letter || Number::read(core).is_some())
}

/// The final answer of a reply.
pub(super) enum Found {
    One {
        answer: Range<usize>,
        announced: bool,
    },
    /// Two places that give different answers.
    Two([Range<usize>; 2]),
}

/// Find the final answer of a reply, or `None` in one without text.
pub(super) fn find(text: &str) -> Option<Found> {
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
    let whole = |i: usize, force| Cue {
        answer: part(text, lines[i].clone()),
        gives: false,
        force,
        announced: false,
        rival: None,
    };
    let last = lines.len().checked_sub(1)?;
    let label = |i: usize| option(line(i), true).map(|(label, _)| label);
    let listed = last > 0
        && (rivals(line(0), line(1)) && [Kind::Number, Kind::Letter].contains(&kind(line(0)))
            || label(0).is_some() && label(1).is_some() && label(0) != label(1));
    // A title such as "Final answer" is no answer.
    let title = line(0).starts_with('#') || !phrases(line(0)).is_empty();
    let lone = alone(line(0)) && !title && item(line(0)) == line(0);
    let force = if settled(line(0)) {
        Force::Given
    } else {
        Force::Said
    };
    let mut best = (lone && !listed).then(|| whole(0, force));
    for i in 0..lines.len() {
        for cue in cues(text, lines[i].clone(), lines.get(i + 1).cloned()) {
            let Some(old) = &mut best else {
                best = Some(cue);
                continue;
            };
            let (new, given) = (&text[cue.answer.clone()], &text[old.answer.clone()]);
            if cue.gives {
                best = Some(cue);
            } else if repeats(new, given) {
                old.rival = None;
            } else if old.force == Force::Given {
                if cue.force > Force::Remark && contradicts(new, given) {
                    old.rival = Some(cue.answer);
                }
            } else if cue.force >= old.force {
                best = Some(cue);
            }
        }
    }
    // An explanation can end with the answer in a line of its own.
    if last > 0 {
        let at = filled[last];
        let fence = |i: usize| {
            all.get(i)
                .is_some_and(|l| text[l.clone()].starts_with("```"))
        };
        let block = at > 0 && fence(at - 1) && fence(at + 1);
        let stands = block || alone(line(last)) && !rivals(line(last - 1), line(last));
        let clear = block
            || stressed(line(last))
            || [Kind::Number, Kind::Letter].contains(&kind(line(last)));
        let vague = match &best {
            None => true,
            Some(best) if best.announced => best.force == Force::Remark && clear,
            Some(best) => best.force != Force::Given && clear,
        };
        if stands && vague {
            best = Some(whole(last, Force::Given));
        } else if stands
            && settled(line(last))
            && let Some(best) = &mut best
            && contradicts(line(last), &text[best.answer.clone()])
        {
            best.rival = Some(lines[last].clone());
        }
    }
    let Some(best) = best.or_else(|| (!listed).then(|| whole(0, Force::Said))) else {
        return Some(Found::Two([lines[0].clone(), lines[1].clone()]));
    };
    let rival = best
        .rival
        .clone()
        .or_else(|| retraction(text, &lines, &best.answer));
    Some(match rival {
        Some(rival) => Found::Two([best.answer, part(text, rival)]),
        None => Found::One {
            answer: best.answer,
            announced: best.announced,
        },
    })
}

/// The place after an answer that takes it back: in the same line, or at the
/// start of the next one.
fn retraction(text: &str, lines: &[Range<usize>], answer: &Range<usize>) -> Option<Range<usize>> {
    let given = &text[answer.clone()];
    let given = &given[..sentence(given).len()];
    let at = lines.partition_point(|line| line.end < answer.start);
    let line = lines.get(at)?;
    let mut from = answer.start + given.len();
    let end = line.end.min(text.floor_char_boundary(from + LONG));
    while from < end {
        if retracts(&text[from..end], given) {
            return Some(from..end);
        }
        let ends = text[from..end].find(['.', '!', '?', '—'])?;
        from = text.ceil_char_boundary(from + ends + 1);
    }
    let next = lines.get(at + 1)?;
    retracts(&text[part(text, next.clone())], given).then(|| next.clone())
}
