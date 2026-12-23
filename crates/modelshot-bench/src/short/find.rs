//! Where a reply gives its final answer.
use super::{
    clean::BOX,
    same::{
        DENY, chosen, mentions, option, picture, raised, reasoned, repeats, sentence, short,
        unmarked,
    },
};
use crate::number::Number;
use std::ops::Range;

/// The words that announce an answer in one language, in small letters.
struct Words {
    /// What can stand before the noun, as in "Final answer: 42".
    before: &'static [&'static str],
    nouns: &'static [&'static str],
    /// Nouns that announce one only as in "the correct option is B" and "the
    /// final result is 42". Any other result can be a step on the way.
    others: &'static [&'static str],
    /// What can stand after it, as in "La respuesta final es 42".
    after: &'static [&'static str],
    verbs: &'static [&'static str],
    /// What makes "Here is the answer: 42" an answer, while "Check the
    /// answer: 6 × 7" is none.
    leads: &'static [&'static str],
    /// What begins a condition, as in "If you count both days, the answer is
    /// 43".
    ifs: &'static [&'static str],
}

const LANGUAGES: [Words; 6] = [
    Words {
        before: &["the", "my", "final", "correct", "right", "best", "short"],
        nouns: &["answer", "answers"],
        others: &["option", "choice", "result", "solution"],
        after: &["to", "the", "this", "question", "should", "would", "must"],
        verbs: &["is", "are", "be"],
        leads: &["here", "is", "s", "this", "so", "thus", "therefore"],
        ifs: &["if"],
    },
    Words {
        before: &["la", "las", "el", "mi", "mejor"],
        nouns: &["respuesta", "respuestas"],
        others: &["opción", "alternativa", "resultado", "solución"],
        after: &[
            "a",
            "la",
            "pregunta",
            "final",
            "finales",
            "correcta",
            "correctas",
            "correcto",
            "corta",
            "debe",
            "debería",
        ],
        verbs: &["es", "son", "ser", "sería"],
        leads: &["aquí", "está", "tienes", "esta", "es", "entonces"],
        ifs: &["si"],
    },
    Words {
        before: &[
            "la",
            "les",
            "le",
            "ma",
            "bonne",
            "bonnes",
            "bon",
            "meilleure",
        ],
        nouns: &["réponse", "réponses"],
        others: &["option", "choix", "résultat", "solution"],
        after: &[
            "à",
            "la",
            "question",
            "final",
            "finale",
            "finales",
            "correct",
            "correcte",
            "correctes",
            "courte",
            "doit",
            "devrait",
        ],
        verbs: &["est", "sont", "être", "serait"],
        leads: &["voici", "c", "est", "donc"],
        ifs: &["si"],
    },
    Words {
        before: &[
            "die",
            "das",
            "meine",
            "finale",
            "endgültige",
            "richtige",
            "korrekte",
            "beste",
            "kurze",
        ],
        nouns: &["antwort", "antworten", "endantwort", "endergebnis"],
        others: &["option", "ergebnis", "lösung"],
        after: &["auf", "die", "frage"],
        verbs: &["ist", "sind", "lautet", "lauten", "wäre"],
        leads: &["hier", "ist", "das", "also"],
        ifs: &["wenn", "falls"],
    },
    Words {
        before: &["a", "as", "o", "minha", "melhor"],
        nouns: &["resposta", "respostas"],
        others: &["opção", "alternativa", "resultado", "solução"],
        after: &[
            "à", "a", "para", "pergunta", "final", "finais", "correta", "corretas", "correto",
            "certa", "curta", "deve", "deveria",
        ],
        verbs: &["é", "são", "ser", "seria"],
        leads: &["aqui", "está", "esta", "é", "então"],
        ifs: &["se"],
    },
    Words {
        before: &["la", "le", "il", "mia", "migliore"],
        nouns: &["risposta", "risposte"],
        others: &["opzione", "alternativa", "risultato", "soluzione"],
        after: &[
            "alla", "domanda", "finale", "finali", "corretta", "corrette", "corretto", "giusta",
            "breve", "deve", "dovrebbe",
        ],
        verbs: &["è", "sono", "essere", "sarebbe"],
        leads: &["ecco", "questa", "è", "quindi"],
        ifs: &["se"],
    },
];

/// What makes an option or a result the answer.
const QUALITIES: [&str; 25] = [
    "final",
    "finale",
    "correct",
    "right",
    "best",
    "correcta",
    "correcto",
    "mejor",
    "bonne",
    "bon",
    "correcte",
    "meilleure",
    "richtige",
    "korrekte",
    "beste",
    "endgültige",
    "correta",
    "correto",
    "certa",
    "melhor",
    "corretta",
    "corretto",
    "giusta",
    "migliore",
    "finales",
];

/// What can stand between a denial and what it denies, as in "I do not think
/// that the answer is" and "The answer cannot be".
const BETWEEN: [&str; 30] = [
    "can", "could", "may", "might", "will", "possibly", "think", "believe", "true", "that",
    "puede", "podría", "creo", "cierto", "verdad", "que", "peut", "pourrait", "pense", "crois",
    "vrai", "pode", "poderia", "acho", "verdade", "può", "potrebbe", "credo", "vero", "che",
];

/// What makes "A common wrong answer is 43" no answer of the reply.
const WRONG: [&str; 5] = ["wrong", "incorrect", "mauvaise", "fausse", "falsche"];

/// What begins a sentence that takes the answer before it back, or adds
/// another one, as in "The answer is 42. Actually, 41."
const TURNS: [&str; 42] = [
    "actually",
    "wait",
    "sorry",
    "correction",
    "oops",
    "hmm",
    "hold on",
    "on second thought",
    "alternatively",
    "maybe",
    "perhaps",
    "en realidad",
    "espera",
    "perdón",
    "corrección",
    "mejor dicho",
    "quizás",
    "tal vez",
    "en fait",
    "attends",
    "attendez",
    "pardon",
    "plutôt",
    "peut-être",
    "eigentlich",
    "moment",
    "warte",
    "entschuldigung",
    "korrektur",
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
    "forse",
];

/// The same, but only before a comma or a point. "No other option fits" takes
/// nothing back.
const DENIALS: [&str; 4] = ["no", "non", "nein", "não"];

/// What begins a sentence with another answer, as in "42. Or 43."
const OTHERS: [&str; 5] = ["or", "o", "ou", "oder", "oppure"];

/// Marks that Markdown, LaTeX and quotations put around words.
const MARKS: [char; 8] = [' ', '*', '_', '`', '"', '\'', BOX[0], BOX[1]];

/// No short answer is longer. What a stranger writes after it is not read.
const LONG: usize = 1024;

/// How many places of one line can announce an answer. The last ones count.
const PLACES: usize = 8;

/// How many words can stand from "answer" to "is" in "The answer in whole
/// minutes is 85".
const WORDS: usize = 8;

/// How many words of a sentence can stand between a condition and the answer.
const SENTENCE: usize = 40;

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

fn phrases(line: &str) -> Vec<Phrase> {
    let words = words(line);
    let mut found = Vec::new();
    for at in 0..words.len() {
        let first = found.is_empty();
        let mut languages = LANGUAGES.iter();
        found.extend(languages.find_map(|language| phrase(line, &words, at, language, first)));
    }
    found.split_off(found.len().saturating_sub(PLACES))
}

/// The first word that belongs to a noun, as "the" in "the final answer".
fn opening(line: &str, words: &[(Range<usize>, String)], noun: usize, language: &Words) -> usize {
    let mut first = noun;
    while first > 0
        && language.before.contains(&&*words[first - 1].1)
        && joined(line, &words[first - 1].0, &words[first].0)
    {
        first -= 1;
    }
    first
}

/// The phrase around the noun at a place of a line, if it is one.
fn phrase(
    line: &str,
    words: &[(Range<usize>, String)],
    noun: usize,
    language: &Words,
    only: bool,
) -> Option<Phrase> {
    let is = |at: usize, list: &[&str]| words.get(at).is_some_and(|(_, w)| list.contains(&&**w));
    let joined = |at: usize| joined(line, &words[at].0, &words[at + 1].0);
    let other = is(noun, language.others);
    if !other && !is(noun, language.nouns) {
        return None;
    }
    let own = opening(line, words, noun, language);
    let (mut first, mut last) = (own, noun);
    while is(last + 1, language.after) && joined(last) {
        last += 1;
    }
    if other && !(first..=last).any(|at| is(at, &QUALITIES)) {
        return None;
    }
    let verb = is(last + 1, language.verbs) && joined(last);
    last += usize::from(verb);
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
    if !verb && !gives {
        return None;
    }
    let mut end = end + if tag { 1 } else { colon.unwrap_or(0) };
    // Past the marks that close here, as in `**Answer:** 42`.
    while let Some(mark) = ["**", "__", "*", "_", "`", "\"", "'"].iter().find(|mark| {
        line[end..].starts_with(**mark) && line[..end].matches(**mark).count() % 2 == 1
    }) {
        end += mark.len();
    }
    let wrong = own > 0 && is(own - 1, &WRONG) && joined(own - 1);
    // "If A lies, B is right, so the answer is B" draws a conclusion.
    let concludes = own > 0
        && is(own - 1, language.leads)
        && !ends(&line[words[own - 1].0.end..words[own].0.start]);
    let condition = !tag && !field && !concludes && supposed(line, words, own, language);
    Some(Phrase {
        place: start..end,
        gives,
        field,
        denied: disowned(line, &words[..=own], language),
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
fn supposed(line: &str, words: &[(Range<usize>, String)], at: usize, language: &Words) -> bool {
    let near = (0..at).rev().take(SENTENCE);
    near.take_while(|&at| !ends(&line[words[at].0.end..words[at + 1].0.start]))
        .any(|at| language.ifs.contains(&&*words[at].1))
}

/// Whether a condition stands after a word and an answer, as in "The answer is
/// 43 if you count both days". In "la respuesta es si" it is the answer.
fn depends(line: &str, words: &[(Range<usize>, String)], at: usize, language: &Words) -> bool {
    let near = (at + 1..words.len()).take(SENTENCE);
    let given = |to: usize| line[words[at].0.end..to].contains(char::is_alphanumeric);
    near.take_while(|&at| !ends(&line[words[at - 1].0.end..words[at].0.start]))
        .any(|at| language.ifs.contains(&&*words[at].1) && given(words[at].0.start))
}

/// Whether a word denies what stands after it. In "isn't" it is a t.
fn negates(words: &[(Range<usize>, String)], at: usize) -> bool {
    let word = &&*words[at].1;
    DENY.contains(word) || at > 0 && *word == "t" && words[at - 1].1.ends_with('n')
}

/// Whether the words before the last one deny it, as in "I do not think the"
/// and "The answer cannot be". Another part of the sentence denies nothing.
fn disowned(line: &str, words: &[(Range<usize>, String)], language: &Words) -> bool {
    for at in (0..words.len() - 1).rev().take(WORDS) {
        if !joined(line, &words[at].0, &words[at + 1].0) {
            return false;
        }
        if negates(words, at) {
            return true;
        }
        let lists = [&BETWEEN, language.verbs, language.after];
        if !lists.iter().any(|list| list.contains(&&*words[at].1)) {
            return false;
        }
    }
    false
}

/// Where the answer begins in a line that announces it in words of its own, as
/// "The answer in minutes is 85" does.
fn loosely(line: &str) -> Option<usize> {
    let words = words(line);
    let noun = |language: &Words, at: usize| language.nouns.contains(&&*words[at].1);
    (0..words.len()).rev().find_map(|at| {
        let language = LANGUAGES.iter().find(|language| noun(language, at))?;
        let near = &words[at..words.len().min(at + WORDS)];
        let joined = near
            .windows(2)
            .take_while(|w| joined(line, &w[0].0, &w[1].0));
        let last = joined.count();
        let ends = (0..=last).find_map(|i| Some((i, colon(&line[near[i].0.end..])?)));
        // In "The answer you are looking for is 85" the last verb counts.
        let verb = |i: &usize| language.verbs.contains(&&*near[*i].1);
        let (i, skip) = ends.or_else(|| Some(((0..=last).rfind(verb)?, 0)))?;
        let denied = disowned(
            line,
            &words[..=opening(line, &words, at, language)],
            language,
        ) || disowned(line, &near[..=i], language);
        (!denied).then_some(near[i].0.end + skip)
    })
}

/// Whether a text denies what follows it, as "The answer is not" and "This is
/// not the answer:" do.
fn denies(text: &str) -> bool {
    let words = words(text);
    let known = |word: &str| {
        LANGUAGES.iter().any(|l| {
            let lists = [l.before, l.nouns, l.others, l.after, l.verbs];
            lists.iter().any(|list| list.contains(&word))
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

impl Kind {
    /// Whether it is an answer even in a line without any other word.
    fn plain(self) -> bool {
        matches!(self, Self::Number | Self::Letter)
    }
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
    /// Whether it counts only in a reply that has no other.
    aside: bool,
    /// A later place of the reply that contradicts it.
    rival: Option<Range<usize>>,
}

impl Cue {
    fn new(answer: Range<usize>, force: Force) -> Self {
        Self {
            answer,
            gives: force == Force::Given,
            force,
            announced: true,
            aside: false,
            rival: None,
        }
    }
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

/// Whether the text after an answer takes it back or adds another one.
fn retracts(text: &str, given: &str) -> bool {
    let text = text.trim_start_matches(|c: char| !c.is_alphanumeric());
    let small = text.to_lowercase();
    let after = |words: &[&str]| {
        words.iter().find_map(|word| {
            let rest = small.strip_prefix(word)?;
            (!rest.starts_with(char::is_alphanumeric)).then_some(rest)
        })
    };
    let few = |rest: &str| rest.split_whitespace().count() <= 3;
    let kind = kind(given);
    if let Some(rest) = after(&OTHERS) {
        let another = text
            .split_once(' ')
            .is_some_and(|(_, rest)| self::kind(rest) == kind);
        return another && few(rest) && !mentions(rest, given);
    }
    let denial = after(&DENIALS).filter(|rest| rest.starts_with([',', '.']));
    let Some(rest) = after(&TURNS).or(denial) else {
        return false;
    };
    let another = text.split(' ').skip(1).any(|word| {
        let word = word.trim_matches(|c: char| !c.is_alphanumeric());
        let letter = word.len() == 1 && word.starts_with(|c: char| c.is_ascii_uppercase());
        match kind {
            Kind::Number => word.starts_with(|c: char| c.is_ascii_digit()),
            // "A" and "I" are also words.
            Kind::Letter => letter && !["A", "I"].contains(&word),
            _ => false,
        }
    });
    (another || few(rest)) && !mentions(rest, given)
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

/// A line without the marks that Markdown puts before its text.
fn item(line: &str) -> &str {
    let rest = raised(line);
    let marks = ["- ", "* ", "+ ", "• "];
    let item = marks.iter().find_map(|mark| rest.strip_prefix(mark));
    item.map_or(rest, str::trim_start)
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

/// Where the answer after a phrase stands, and whether that is the next line
/// with text, `below`.
fn content(
    text: &str,
    from: usize,
    line: &Range<usize>,
    field: bool,
    below: Option<&Range<usize>>,
) -> Option<(Range<usize>, bool)> {
    // Some models write <answer>42</answer>.
    let open = |place: Range<usize>| {
        let place = part(text, place);
        let end = text[place.clone()].find("</");
        place.start..end.map_or(place.end, |end| place.start + end)
    };
    let mut place = open(from..line.end);
    if field {
        place.end = place.start + value(&text[place.clone()]);
    }
    let under = blank(&text[place.clone()]);
    if under {
        let below = below?;
        let line = item(&text[below.clone()]);
        let again = |phrase: &Phrase| {
            blank(&line[..phrase.place.start])
                && line[phrase.place.end..].contains(char::is_alphanumeric)
        };
        // The next line announces the answer itself.
        if phrases(line).first().is_some_and(again) {
            return None;
        }
        place = open(below.end - line.len()..below.end);
    }
    if let [only] = &boxes(&text[place.clone()])[..] {
        place = place.start + only.start..place.start + only.end;
    }
    let place = part(text, place);
    (!blank(&text[place.clone()])).then_some((place, under))
}

/// Whether a text begins with "not" and goes on, as in "The answer is not 42".
fn denied(text: &str) -> bool {
    let mut words = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty());
    let first = words.next().map(str::to_lowercase);
    first.is_some_and(|word| ["not", "nicht"].contains(&&*word)) && words.next().is_some()
}

/// The answer of a reply whose last line announces it in words of its own.
fn loose(text: &str, line: &Range<usize>) -> Option<Cue> {
    let from = line.start + loosely(&text[line.clone()])?;
    let (answer, _) = content(text, from, line, false, None)?;
    let given = alone(reasoned(&text[answer.clone()])) && !denies(&text[line.start..answer.start]);
    given.then(|| Cue::new(answer, Force::Said))
}

/// The answers that the first of these lines announces.
fn cues(text: &str, lines: &[Range<usize>]) -> Vec<Cue> {
    let line = &lines[0];
    let words = &text[line.clone()];
    let phrases = phrases(words);
    let mut found = Vec::new();
    let boxed = boxes(words);
    let opening = phrases
        .first()
        .map_or(words.len(), |first| first.place.start);
    if let [first, .., last] | [first @ last] = &boxed[..]
        && first.start <= opening
        && !denies(&words[..first.start])
    {
        // Two boxes in a line are one answer.
        let place = line.start + first.start..line.start + last.end;
        found.push(Cue::new(part(text, place), Force::Given));
    }
    for (i, phrase) in phrases.iter().enumerate() {
        let from = line.start + phrase.place.end;
        let next = phrases.get(i + 1).map(|next| line.start + next.place.start);
        // "Final answer: the answer is 42" announces one answer twice.
        let twice = next.is_some_and(|next| next <= from || blank(&text[from..next]));
        if twice || phrase.denied {
            continue;
        }
        let Some((answer, under)) = content(text, from, line, phrase.field, lines.get(1)) else {
            continue;
        };
        let given = &text[answer.clone()];
        if denies(&text[from..answer.start]) || !phrase.gives && denied(&text[from..line.end]) {
            continue;
        }
        let marked = given.starts_with(|c: char| MARKS.contains(&c) || c == '$');
        let force = match (phrase.gives, kind(given)) {
            (true, _) if alone(short(given)) && !phrase.aside => Force::Given,
            // An explanation can begin below "Answer:".
            (true, _) if under && lines.len() > 2 => Force::Remark,
            (false, Kind::Word) if marked => Force::Stressed,
            (false, Kind::Word) => Force::Remark,
            _ => Force::Said,
        };
        found.push(Cue {
            gives: phrase.gives && force > Force::Remark && !phrase.aside,
            aside: phrase.aside,
            ..Cue::new(answer, force)
        });
    }
    found
}

/// Whether a line is a number or an option and nothing else.
fn settled(line: &str) -> bool {
    let core = line
        .trim_matches(|c| MARKS.contains(&c) || c == '$' || picture(c))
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
        gives: false,
        announced: false,
        ..Cue::new(part(text, lines[i].clone()), force)
    };
    let last = lines.len().checked_sub(1)?;
    let label = |i: usize| option(line(i), true).map(|(label, _)| label);
    let listed = last > 0
        && (rivals(line(0), line(1)) && kind(line(0)).plain()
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
        for cue in cues(text, &lines[i..]) {
            let Some(old) = &mut best else {
                best = Some(cue);
                continue;
            };
            let (new, given) = (&text[cue.answer.clone()], &text[old.answer.clone()]);
            let firm = old.announced && old.force > Force::Remark || kind(given).plain();
            if cue.aside && !old.aside && firm {
                continue;
            }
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
        let end = raised(line(last));
        let stands =
            (block || alone(end) && !rivals(line(last - 1), end)) && !denies(line(last - 1));
        let plain = kind(end).plain();
        let clear = block || stressed(end) || plain;
        let vague = match &best {
            None => true,
            Some(best) if best.aside => plain,
            Some(best) if best.announced => best.force == Force::Remark && clear,
            Some(best) => best.force != Force::Given && clear,
        };
        if stands && vague {
            best = Some(whole(last, Force::Given));
        } else if stands
            && settled(end)
            && let Some(best) = &mut best
            && contradicts(end, &text[best.answer.clone()])
        {
            best.rival = Some(lines[last].clone());
        }
    }
    let sure = best.as_ref().is_some_and(|best| best.force > Force::Remark);
    let best = match sure {
        true => best,
        false => loose(text, &lines[last]).or(best),
    };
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
