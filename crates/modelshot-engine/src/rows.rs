//! Questions and answers copied from a spreadsheet or read from a CSV file.

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Row {
    pub question: String,
    pub answer: String,
    pub why: String,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Rows {
    pub found: Vec<Row>,
    /// Lines with something in them that lack a question or an answer.
    pub incomplete: usize,
    /// What the first of those says, to find it again.
    pub first: String,
    /// Lines with more columns than there is a meaning or a heading for.
    pub wide: usize,
    /// The heading of a column before the question that only numbers it. The
    /// column is left out, and whoever brought it should know.
    pub numbers: Option<String>,
    /// The heading of the third column, if it does not say that the column
    /// holds the reason. It is read as that, and no model sees it.
    pub other: Option<String>,
}

/// What people write above the column of the questions, one language per line.
const ASKED: [&str; 6] = [
    "question, questions, q, prompt, prompts, problem, problems",
    "pregunta, preguntas, enunciado, enunciados, problema, problemas",
    "problème, problèmes, énoncé, énoncés, enonce, enonces, intitulé, intitulés, consigne, consignes, exercice, exercices",
    "frage, fragen, aufgabe, aufgaben",
    "pergunta, perguntas, questão, questões",
    "domanda, domande, problemi",
];

/// The same for the answers. An input is here too, because the instruction in
/// front of it belongs to the question.
const ANSWERED: [&str; 6] = [
    "input, answer, answers, a, correct, correct answer, correct answers, right answer, expected, expected answer, expected answers, expected output, output, reference, reference answer, solution, solutions, criterion, criteria",
    "respuesta, respuestas, correcta, respuesta correcta, respuestas correctas, respuesta esperada, solución, solucion, soluciones, criterio, criterios",
    "réponse, réponses, reponse, reponses, bonne réponse, bonnes réponses, réponse correcte, réponse exacte, réponse attendue, réponses attendues, corrigé, corrigés, critère, critères",
    "antwort, antworten, richtige antwort, korrekte antwort, erwartete antwort, lösung, lösungen, kriterium, kriterien",
    "resposta, respostas, resposta correta, resposta certa, resposta esperada, solução, critério, critérios",
    "risposta, risposte, risposta corretta, risposta esatta, risposta attesa, soluzione, soluzioni, criteri",
];

/// Those above that also name the way to an answer. Beside another answer
/// they are the reason.
const SOLVED: [&str; 1] = [
    "solution, solutions, solución, solucion, soluciones, solução, lösung, lösungen, soluzione, soluzioni",
];

/// What people write above a column that only numbers the questions.
/// Portuguese and Italian share the words of the second line.
const NUMBERED: [&str; 4] = [
    "#, id, ids, no, no., nr, nr., num, num., number, question id, question no, question no., question number",
    "n.º, nº, núm, núm., número, numero",
    "n°, numéro",
    "nummer, lfd. nr., frage nr, frage nr.",
];

/// What people write above the reason, which is a note and part of no question.
const REASONED: [&str; 6] = [
    "why, why it is right, reason, reasons, explanation, explanations, rationale, reasoning, justification, note, notes, comment, comments, remark, remarks, evidence, source, sources",
    "motivo, motivos, razón, razon, razones, por qué, porqué, explicación, explicacion, explicaciones, justificación, justificacion, nota, notas, comentario, comentarios, observación, observaciones, aclaración, aclaraciones, fuente, fuentes",
    "raison, raisons, pourquoi, explication, explications, remarque, remarques, commentaire, commentaires, observation, observations",
    "grund, gründe, warum, begründung, begründungen, erklärung, erklärungen, hinweis, hinweise, anmerkung, anmerkungen, kommentar, kommentare, notiz, notizen, erläuterung, erläuterungen, bemerkung, bemerkungen, lösungsweg, quelle, quellen",
    "razão, razões, por que, porque, por quê, explicação, explicações, justificativa, justificação, comentário, comentários, observação, observações, fonte, fontes",
    "ragione, ragioni, motivi, perché, perche, spiegazione, spiegazioni, giustificazione, nota, note, commento, commenti, motivazione, motivazioni, osservazione, osservazioni, fonte, fonti",
];

fn among(words: &[&str], cell: &str) -> bool {
    let cell = cell.trim().to_lowercase().replace('_', " ");
    let mut known = words.iter().flat_map(|line| line.split(", "));
    known.any(|word| word == cell)
}

fn heading(cell: &str) -> bool {
    among(&ASKED, cell) || among(&ANSWERED, cell)
}

/// Whether a line only says what is in the first two columns.
fn headed(line: &[String]) -> bool {
    matches!(line, [first, second, ..] if heading(first) && heading(second))
}

/// Whether a line says that the answer is in one column and the question in
/// the next.
fn turned(first: &str, second: &str) -> bool {
    among(&ANSWERED, first) && among(&ASKED, second)
}

/// Whether a line is a question itself. One such as "Which comes last, A, Q or
/// M?" can hold the words of headings between its commas.
fn asks(line: &[String]) -> bool {
    line.iter().any(|cell| cell.contains('?'))
}

/// Whether a line names the question and its answer behind another column. One
/// such as `Input` or `Problem` can be a part of the question.
fn shifted(line: &[String]) -> bool {
    !asks(line)
        && matches!(line, [first, second, third, ..]
        if among(&ASKED, second) && among(&ANSWERED, third)
            || turned(second, third) && !among(&ASKED, first))
}

/// Where a line of headings puts the question and its answer. It has to name
/// one of each, and `None` says that nobody can tell which is which.
fn places(line: &[String]) -> Option<(usize, usize)> {
    let all = |words: &[&str]| -> Vec<usize> {
        let found = line.iter().enumerate();
        let found = found.filter(|(_, cell)| among(words, cell));
        found.map(|(i, _)| i).collect()
    };
    let (asked, solved, mut answered) = (all(&ASKED), all(&SOLVED), all(&ANSWERED));
    if answered.len() > 1 {
        answered.retain(|i| !solved.contains(i));
    }
    match (&asked[..], &answered[..]) {
        ([question], [answer]) => Some((*question, *answer)),
        _ => None,
    }
}

/// Whether a line is one of headings that leave open which column is which. A
/// column without a known heading in front of these two, or between them, can
/// be a part of the question.
fn unclear(line: &[String]) -> bool {
    let some = |words: &[&str]| line.iter().any(|cell| among(words, cell));
    !asks(line) && some(&ASKED) && some(&ANSWERED) && !(headed(line) && places(line).is_some())
}

/// Read two columns, the question and its answer, and perhaps a third with
/// the reason. Tabs, commas and semicolons separate them, and a cell in
/// double quotes can hold any of these and more than one line. The answer
/// comes first only when the headings say so.
///
/// A line that cannot be understood is counted and left out. Guessing would
/// give a question the wrong answer.
pub fn read(text: &str) -> Rows {
    understood(text, false)
}

/// The same from a file whose name ends in `.csv`, where a tab is seldom the
/// sign between two cells.
pub fn read_csv(text: &str) -> Rows {
    understood(text, true)
}

fn understood(text: &str, csv: bool) -> Rows {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let (told, text) = named(filled(text));
    let (titles, text) = titled(text);
    let separator = told.unwrap_or_else(|| separator(text, csv));
    let (mut lines, numbers) = table(text, separator);
    if lines.first().is_some_and(|line| unclear(line)) {
        let full = |line: &&Vec<String>| line.iter().any(|cell| !cell.trim().is_empty());
        return Rows {
            wide: lines.iter().skip(1).filter(full).count(),
            ..Rows::default()
        };
    }
    // The columns of the question, its answer and the reason.
    let mut order = [0, 1, 2];
    // How many cells a line can have. A comma that the headings know nothing
    // about belongs to a sentence, and nobody can tell to which one. A tab
    // does not.
    let mut most = 3;
    let mut other = None;
    if lines.first().is_some_and(|line| headed(line)) {
        let names = lines.remove(0);
        if let Some((question, answer)) = places(&names).filter(|_| !among(&["input"], &names[0])) {
            let left = |i: &usize| ![question, answer].contains(i);
            order = [question, answer, (0..3).find(left).unwrap_or(2)];
        }
        let known = |name: &&str| {
            let name = name.trim_matches(['¿', '?', ' ', '\u{a0}']);
            among(&REASONED, name) || among(&SOLVED, name)
        };
        let third = names.get(order[2]).map(|name| name.trim());
        other = third
            .filter(|name| !name.is_empty() && !known(name))
            .map(str::to_owned);
        if separator.sign != '\t' {
            most = most.min(names.iter().filter(|name| !name.trim().is_empty()).count());
        }
    }
    let mut rows = Rows {
        numbers,
        incomplete: titles.len(),
        first: titles.into_iter().next().unwrap_or_default(),
        ..Rows::default()
    };
    for mut line in lines {
        while line.last().is_some_and(|cell| cell.trim().is_empty()) {
            line.pop();
        }
        if line.len() > most {
            rows.wide += 1;
            continue;
        }
        let [question, answer, why] = order.map(|i| {
            line.get(i)
                .map_or_else(String::new, |cell| cell.trim().to_owned())
        });
        let row = Row {
            question,
            answer,
            why,
        };
        if row.question.is_empty() && row.answer.is_empty() {
            continue;
        }
        if row.question.is_empty() || row.answer.is_empty() {
            if rows.incomplete == 0 {
                rows.first = format!("{}{}", row.question, row.answer);
            }
            rows.incomplete += 1;
        } else {
            rows.found.push(row);
        }
    }
    rows.other = other.filter(|_| rows.found.iter().any(|row| !row.why.is_empty()));
    rows
}

/// Whether a line below another one names the columns. A sentence with commas
/// can hold the same words.
fn names(line: &[String]) -> bool {
    let short = |cell: &String| cell.split_whitespace().count() < 4;
    if headed(line) {
        // Two words for a question, as in a list of vocabulary, are no headings.
        places(line).is_some() || unclear(line) || !among(&ASKED, &line[1])
    } else {
        line.iter().all(short) && (shifted(line) || unclear(line))
    }
}

/// The titles that stand alone in the first lines, above the headings, and the
/// text from the headings on. A spreadsheet often begins with one, and the
/// headings below it still say which column is which.
fn titled(text: &str) -> (Vec<String>, &str) {
    let full = |line: &[String]| line.iter().filter(|cell| !cell.trim().is_empty()).count();
    let loose = |sign| Separator { sign, tight: false };
    let tight = |sign| Separator { sign, tight: true };
    let mut above = 0;
    for line in text.split_inclusive('\n').take(6) {
        let before = &text[..above];
        above += line.len();
        let mut split = Vec::new();
        for own in ['\t', ';', ','].map(loose) {
            let line = cells(line, own).into_iter().next().unwrap_or_default();
            if full(&line) > 1 {
                split.push((own, line));
            }
        }
        let [(own, line)] = &split[..] else {
            continue;
        };
        if !names(line) {
            continue;
        }
        let signs = [*own, loose('\t'), tight(';'), tight(',')];
        let read = signs.map(|sign| cells(before, sign));
        // It stands inside a cell in quotes.
        if read.iter().flatten().any(|line| torn(line)) {
            continue;
        }
        // A question and its answer stand above, so this is another one.
        if read.iter().flatten().any(|line| full(line) > 1) {
            break;
        }
        let titles = read[0].iter().flatten().map(|cell| cell.trim());
        let titles = titles.filter(|cell| !cell.is_empty());
        return (titles.map(str::to_owned).collect(), &text[before.len()..]);
    }
    (Vec::new(), text)
}

/// The text from its first line that says something.
fn filled(mut text: &str) -> &str {
    let nothing = |line: &str| line.chars().all(|c| c.is_whitespace() || ",;".contains(c));
    while let Some((_, rest)) = text.split_once('\n').filter(|(line, _)| nothing(line)) {
        text = rest;
    }
    text
}

/// The sign that a first line such as `sep=;` names for Excel, and the text
/// below it.
fn named(text: &str) -> (Option<Separator>, &str) {
    let (line, rest) = text.split_once('\n').unwrap_or((text, ""));
    let line = line.trim_end_matches('\r').trim_matches('"');
    match line.strip_prefix("sep=") {
        Some(sign @ ("," | ";" | "\t")) => {
            let sign = sign.chars().next().unwrap_or(',');
            let tight = false;
            (Some(Separator { sign, tight }), filled(rest))
        }
        _ => (None, text),
    }
}

/// What stands between two cells.
#[derive(Clone, Copy)]
struct Separator {
    sign: char,
    /// It has no space after it, so one with a space belongs to a sentence.
    tight: bool,
}

/// How a text looks when it is split at one sign.
#[derive(Clone, Copy)]
struct Reading {
    separator: Separator,
    lines: usize,
    /// The lines with two or three columns.
    split: usize,
    /// The lines with more.
    wide: usize,
    /// All of them are such lines, apart from empty ones.
    whole: bool,
    /// Some cell in quotes is cut.
    torn: bool,
    /// The first line names both columns.
    headed: bool,
    /// Every nonempty row has exactly as many cells as the headings.
    fits_header: bool,
    /// A line begins with a part of its question, as `In Rome, what river?`
    /// does when it is split at the comma.
    cut: bool,
    /// Every line has the same number of columns, and it is more than that.
    even: bool,
}

impl Reading {
    /// Whether the lines look like a table with too many columns, and what
    /// another sign makes of them does not look like a table at all.
    fn beats(&self, other: &Self) -> bool {
        self.even && !other.even && !(other.whole && other.separator.tight)
    }
}

/// How many columns a line has. Spreadsheets write empty ones at the end when
/// another line had something there. The second stays, because a question
/// without its answer is still a question.
fn columns(line: &[String]) -> usize {
    let last = line.iter().rposition(|cell| !cell.trim().is_empty());
    last.map_or(0, |i| i + 1).max(line.len().min(2))
}

/// A spreadsheet copies tabs, and a file uses the sign that splits the largest
/// part of its lines in two or three, because a question often has commas or
/// code of its own. Between equals it is the tab, then the semicolon: programs
/// write it where the comma belongs to the numbers. Headings that a sign leaves
/// whole go before all that.
fn separator(text: &str, csv: bool) -> Separator {
    let read = |sign, tight| {
        let separator = Separator { sign, tight };
        let (lines, _) = table(text, separator);
        // Nobody writes a tab in a sentence, so more columns than there is a
        // meaning for are still columns.
        let most = if sign == '\t' { usize::MAX } else { 3 };
        let split = |line: &Vec<String>| (2..=most).contains(&columns(line)) && !torn(line);
        let empty = |line: &[String]| line.iter().all(|cell| cell.trim().is_empty());
        let mut full = lines.iter().filter(|line| !empty(line)).map(Vec::len);
        let width = full.next().unwrap_or_default();
        let after = lines.iter().skip(1).filter(|line| split(line)).count();
        let reading = Reading {
            separator,
            lines: lines.len(),
            split: lines.iter().filter(|line| split(line)).count(),
            wide: lines.iter().filter(|line| columns(line) > 3).count(),
            whole: lines.iter().all(|line| split(line) || empty(line)),
            torn: lines.iter().any(|line| torn(line)),
            headed: lines
                .first()
                .is_some_and(|line| headed(line) || shifted(line) || unclear(line)),
            fits_header: (2..=3).contains(&width) && full.clone().all(|n| n == width),
            cut: lines.iter().any(|line| {
                let asks = |cell: &String| cell.trim_end().ends_with('?');
                line.len() > 1 && !asks(&line[0]) && asks(&line[1])
            }),
            even: tight && width > 3 && full.next() == Some(width) && full.all(|n| n == width),
        };
        (reading, after)
    };
    let best = |sign| {
        let ((tight, after), (loose, _)) = (read(sign, true), read(sign, false));
        // A space can follow just one separator. Prefer the reading that
        // fills the named columns before treating spaces as part of a sentence,
        // unless it cuts a question that nobody put in quotes.
        let fits = loose.fits_header && !loose.cut && !tight.fits_header;
        if loose.headed && (!tight.headed || fits) {
            loose
        } else if after > 0 || tight.split >= loose.split {
            tight
        } else {
            loose
        }
    };
    let better = |usual: Reading, other: Reading| {
        if usual.headed != other.headed {
            return if usual.headed { usual } else { other };
        }
        if usual.beats(&other) || other.beats(&usual) {
            return if usual.even { usual } else { other };
        }
        // Parts of a whole, compared without a division.
        let (a, b) = (other.split * usual.lines, usual.split * other.lines);
        let firm = usual.separator.tight || usual.separator.sign == '\t';
        let more = a > b || a == b && other.separator.tight && !firm;
        // Where tabs, or semicolons without a space, split at least half of
        // the lines, a sign with one belongs to the sentences. It does not
        // when only this sign leaves every line and every cell in quotes whole.
        // In a CSV file every line is enough, because its sign is seldom the
        // tab.
        let csv = csv && usual.separator.sign == '\t';
        let own = other.headed || other.whole && (usual.torn || csv && !usual.whole);
        let settled = firm && 2 * usual.split >= usual.lines && !own;
        if more && !(settled && !other.separator.tight) {
            other
        } else {
            usual
        }
    };
    let (semicolon, comma) = (best(';'), best(','));
    let mut found = better(semicolon, comma);
    if text.contains('\t') {
        found = better(read('\t', false).0, found);
    }
    // With too many columns in every line, they are at least counted as that.
    if found.split == 0 && !found.headed && !found.even && comma.wide > semicolon.wide {
        found = comma;
    }
    found.separator
}

/// The cells of each line. A column in front of the question is left out when
/// its heading or every cell of it says that it only numbers the questions.
/// Its heading comes back too.
fn table(text: &str, separator: Separator) -> (Vec<Vec<String>>, Option<String>) {
    // A cell with a space can be a sentence that the question needs.
    let number = |cell: &str| {
        let cell = cell.trim();
        cell.is_empty() || cell.contains(char::is_numeric) && !cell.contains(char::is_whitespace)
    };
    let mut lines = cells(text, separator);
    let first = lines.first().filter(|line| shifted(line));
    let numbers = first
        .map(|line| line[0].trim().to_owned())
        .filter(|name| !among(&ANSWERED, name))
        .filter(|name| among(&NUMBERED, name) || lines.iter().skip(1).all(|line| number(&line[0])))
        .or_else(|| counted(&lines).then(String::new));
    if numbers.is_some() {
        for line in &mut lines {
            // A line without columns is told as one that is not complete.
            if line.len() > 1 || number(&line[0]) {
                line.remove(0);
            }
        }
    }
    (lines, numbers)
}

/// Whether the first column of a table without headings counts its lines, as
/// 1, 2, 3 do. A question in words and its answer have to stand behind it.
fn counted(lines: &[Vec<String>]) -> bool {
    let empty = |line: &&Vec<String>| line.iter().all(|cell| cell.trim().is_empty());
    let full: Vec<_> = lines.iter().filter(|line| !empty(line)).collect();
    let number = |line: &Vec<String>| line[0].trim().parse::<u32>().ok();
    let from = full.first().and_then(|line| number(line));
    from.is_some_and(|from| {
        (full.len() > 1 || from == 1)
            && full.iter().all(|line| columns(line) > 2)
            && full
                .iter()
                .all(|line| line[1].contains(char::is_alphabetic))
            && (from..).zip(&full).all(|(n, line)| number(line) == Some(n))
    })
}

/// Whether a line is only a part of a cell in quotes, which begins or ends on
/// another line. The wrong sign leaves such pieces.
fn torn(line: &[String]) -> bool {
    line.iter()
        .any(|cell| cell.trim_start().starts_with('"') && cell.matches('"').count() % 2 == 1)
}

/// The end of a cell in quotes that starts at `text`, and what it holds. A
/// quote that is never closed, or closed in the middle of the cell, is a
/// quote of the text itself.
fn quoted(text: &str, sign: char) -> Option<(String, usize)> {
    let inside = text.strip_prefix('"')?;
    let mut held = String::new();
    let mut letters = inside.char_indices().peekable();
    while let Some((i, c)) = letters.next() {
        if c != '"' {
            held.push(c);
        } else if letters.peek().is_some_and(|(_, next)| *next == '"') {
            held.push('"');
            letters.next();
        } else {
            let rest = &inside[i + 1..];
            let spaces = rest.len() - rest.trim_start_matches(' ').len();
            let closes = rest[spaces..]
                .chars()
                .next()
                .is_none_or(|next| next == sign || next == '\n' || next == '\r');
            return closes.then_some((held, 1 + i + 1 + spaces));
        }
    }
    None
}

fn cells(text: &str, separator: Separator) -> Vec<Vec<String>> {
    let Separator { sign, tight } = separator;
    let mut lines = Vec::new();
    let mut line = Vec::new();
    let mut cell = String::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        if c == '"'
            && cell.trim().is_empty()
            && let Some((held, end)) = quoted(rest, sign)
        {
            cell = held;
            rest = &rest[end..];
            continue;
        }
        rest = &rest[c.len_utf8()..];
        let opens = rest.trim_start_matches(' ').starts_with('"');
        match c {
            '\r' if rest.starts_with('\n') => {}
            '\n' | '\r' => {
                line.push(std::mem::take(&mut cell));
                lines.push(std::mem::take(&mut line));
            }
            _ if c == sign && !(tight && rest.starts_with(' ') && !opens) => {
                line.push(std::mem::take(&mut cell));
            }
            _ => cell.push(c),
        }
    }
    if !cell.is_empty() || !line.is_empty() {
        line.push(cell);
        lines.push(line);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairs(text: &str) -> Vec<(String, String)> {
        let rows = read(text).found.into_iter();
        rows.map(|r| (r.question, r.answer)).collect()
    }

    fn pair(question: &str, answer: &str) -> (String, String) {
        (question.into(), answer.into())
    }

    #[test]
    fn a_copied_selection_and_every_kind_of_csv_become_rows() {
        let wanted = [
            pair("Capital of France?", "Paris"),
            pair("2 + 2, in digits?", "4"),
        ];
        for text in [
            "Capital of France?\tParis\n2 + 2, in digits?\t4",
            "Question\tAnswer\r\nCapital of France?\tParis\r\n2 + 2, in digits?\t4\r\n",
            "\u{feff}pregunta;respuesta\nCapital of France?;Paris\n2 + 2, in digits?;4\n",
            "question,answer\nCapital of France?,Paris\n\"2 + 2, in digits?\",4",
        ] {
            assert_eq!(pairs(text), wanted, "{text:?}");
        }
    }

    #[test]
    fn a_tab_inside_a_cell_does_not_split_a_file_with_other_signs() {
        let code = "What does this print?\n\tprint(1, 2)";
        let list = format!(
            "question,answer\nCapital of France?,Paris\n\"{code}\",1 2\nCapital of Spain?,Madrid"
        );
        assert_eq!(
            pairs(&list),
            [
                pair("Capital of France?", "Paris"),
                pair(code, "1 2"),
                pair("Capital of Spain?", "Madrid"),
            ]
        );
        let list = "question;answer\nCapital of France?;Paris\nCols a\tb?;ab";
        assert_eq!(
            pairs(list),
            [
                pair("Capital of France?", "Paris"),
                pair("Cols a\tb?", "ab")
            ]
        );
        // Neither does a space after those signs.
        for list in [
            "question, answer\nWhat is a\tb?, ab\nWhat is c\td?, cd\nCapital of Spain?, Madrid",
            "question; answer\nWhat is a\tb?; ab\nWhat is c\td?; cd\nCapital of Spain?; Madrid",
        ] {
            let wanted = [
                pair("What is a\tb?", "ab"),
                pair("What is c\td?", "cd"),
                pair("Capital of Spain?", "Madrid"),
            ];
            assert_eq!(pairs(list), wanted, "{list:?}");
        }
        let (one, two) = ("What is this?\n\tprint(1)", "And this?\n\tprint(2)");
        assert_eq!(
            pairs(&format!("\"{one}\", 1\n\n\"{two}\", 2\n")),
            [pair(one, "1"), pair(two, "2")]
        );
        // Copied cells with sentences keep their tabs, whatever is missing.
        assert_eq!(
            pairs("If Ana has 2, how many?\t2\nIf Ben has 3, how many?"),
            [pair("If Ana has 2, how many?", "2")]
        );
        let wide = read("Which one, please?\tA\tB\tC\tB\nAnd now, please?\tA\tB\tC\tC");
        assert_eq!((wide.found.len(), wide.wide), (0, 2));
        // The name of a CSV file speaks for the sign that leaves no line over.
        let list = "What is a\tb?, ab\nWhat is c\td?, cd\nCapital of Spain?, Madrid";
        assert_eq!(read(list).found.len(), 2);
        assert_eq!(read_csv(list).found.len(), 3);
        assert_eq!(read_csv("One, two?\t2\nThree, or four?\t4").found.len(), 2);
        let list = "Si x es 2, ¿cuánto es 2x?;4\nSi y es 3, ¿cuánto es 2y?;6\nY esto, ¿qué es?";
        assert_eq!(read_csv(list).found[0].answer, "4");
    }

    #[test]
    fn the_usual_headings_are_no_question() {
        for line in [
            "Prompt,Expected answer,Why",
            "PREGUNTA;Respuesta correcta;Motivo",
            "Question,Réponse",
            "Frage\tAntwort",
            "Pergunta;Resposta",
            "Domanda;Risposta",
            "question,correct_answer,explanation",
            "Problem,Answer",
        ] {
            let sign = line.chars().find(|c| ",;\t".contains(*c)).unwrap();
            let text = format!("{line}\nOne?{sign}1");
            assert_eq!(pairs(&text), [pair("One?", "1")], "{line}");
        }
        // Words that are only close to a heading stay.
        assert_eq!(pairs("Answer to life?,42").len(), 1);
    }

    #[test]
    fn a_column_with_numbers_before_the_question_is_left_out() {
        for text in [
            "No,Question,Answer\n1,Capital of France?,Paris\n2,Capital of Spain?,Madrid",
            "id;pregunta;respuesta correcta;motivo\nq-1;Capital of France?;Paris;Yes\n;Capital of Spain?;Madrid;",
            "Frage Nr.\tFrage\tAntwort\n1\tCapital of France?\tParis\n2\tCapital of Spain?\tMadrid",
        ] {
            let wanted = [
                pair("Capital of France?", "Paris"),
                pair("Capital of Spain?", "Madrid"),
            ];
            assert_eq!(pairs(text), wanted, "{text:?}");
        }
        // Without headings only a column that counts the lines says what it is.
        for text in [
            "1,Capital of France?,Paris\n2,Capital of Spain?,Madrid",
            "1\tCapital of France?\tParis\tIt is.",
        ] {
            let rows = read(text);
            assert_eq!(rows.numbers.as_deref(), Some(""), "{text:?}");
            assert_eq!(rows.found[0].question, "Capital of France?");
            assert_eq!(rows.found[0].answer, "Paris");
        }
        for text in [
            "12,144,It is the square.\n13,169,It is too.",
            "7,seven\n8,eight",
            "7,seven,It is so.\n9,nine,It is so.",
        ] {
            let rows = read(text);
            assert_eq!((rows.found.len(), rows.numbers), (2, None), "{text}");
        }
        let rows = read("Pregunta;Enunciado;Respuesta\n1;¿Capital de Francia?;París");
        assert_eq!(rows.numbers.as_deref(), Some("Pregunta"));
        assert_eq!(rows.found[0].question, "¿Capital de Francia?");
        for heading in [
            "Énoncé;Réponse",
            "Consigne;Corrigé",
            "ÉNONCÉ;Réponse exacte",
        ] {
            let rows = read(&format!("{heading}\nCapitale de la France ?;Paris"));
            assert_eq!(rows.found.len(), 1, "{heading}");
        }
        let rows = read("ID,Question,Answer\nspain,Capital of Spain?,Madrid\nno columns");
        assert_eq!(rows.numbers.as_deref(), Some("ID"));
        assert_eq!((rows.found.len(), rows.first.as_str()), (1, "no columns"));
        assert_eq!(read("Question,Answer\nOne?,1").numbers, None);
        // A text there can belong to the question, so nobody drops it.
        for text in [
            "Context,Question,Answer\nAna is two.,How old is Ana?,2",
            "Context,Question,Answer\nAna has 2 dogs.,How many dogs has Ana?,2",
            "Word,Question,Answer\nbank,Is it a noun?,yes",
            "Language,Question,Answer,Why\nFrench,How do you say yes?,oui,It is.",
            "Topic,Answer,Question\nspace,9,How many planets were there?",
            "Input,Question,Answer\nAna,How long is this name?,3",
            // So can one whose heading speaks of a question itself.
            "Problem,Question,Answer\nAna has 2 dogs.,How many dogs has Ana?,2",
            // Either of the other two can be the answer.
            "Reference,Question,Answer\n12,How many months has a year?,twelve",
            "Question,Answer,Correct answer\nCapital of Australia?,Sydney,Canberra",
            // The choices are a part of the question.
            "Question,Options,Answer\nWhich one swims?,A) Cat B) Fish,B",
            "ID,Question,Options,Answer\n1,Which one swims?,A) Cat B) Fish,B",
        ] {
            let rows = read(text);
            assert_eq!((rows.found.len(), rows.wide), (0, 1), "{text}");
            assert_eq!(rows.incomplete, 0, "{text}");
        }
        // Only the name of the first column is unknown here.
        let rows = read("Question text,Answer,Solution\nCapital of France?,Paris,It is.");
        assert_eq!(rows.found[1].answer, "Paris");
    }

    #[test]
    fn an_answer_that_comes_first_is_read_as_the_headings_say() {
        for text in [
            "answer,question\nParis,Capital of France?\nMadrid,Capital of Spain?",
            "Respuesta;Pregunta;Motivo\nParis;Capital of France?;Yes\nMadrid;Capital of Spain?;",
            "No,Answer,Question\n1,Paris,Capital of France?\n2,Madrid,Capital of Spain?",
        ] {
            let wanted = [
                pair("Capital of France?", "Paris"),
                pair("Capital of Spain?", "Madrid"),
            ];
            assert_eq!(pairs(text), wanted, "{text:?}");
        }
        let rows = read("Answer,Question,Why\nParis,Capital of France?,It is.\nRome");
        assert_eq!(rows.found[0].why, "It is.");
        assert_eq!((rows.incomplete, rows.first.as_str()), (1, "Rome"));
        // The way to an answer is the reason, wherever it stands.
        for text in [
            "Question,Solution,Answer\n2 + 2?,Add them,4",
            "Solution,Question,Answer\nAdd them,2 + 2?,4",
            "ID,Question,Answer,Solution\n1,2 + 2?,4,Add them",
        ] {
            let rows = read(text);
            let row = &rows.found[0];
            assert_eq!((&*row.question, &*row.answer), ("2 + 2?", "4"), "{text}");
            assert_eq!(row.why, "Add them", "{text}");
        }
        assert_eq!(pairs("Question,Solution\nOne?,1"), [pair("One?", "1")]);
        let twice = read("Solution,Solutions,Question,Answer\nAdd,Add them,2 + 2?,4");
        assert_eq!((twice.found.len(), twice.wide), (0, 1));
        // Two columns with answers, and one that says nothing about an answer.
        for text in ["Input,Output\nOne?,1", "Input,Question\nOne?,1"] {
            assert_eq!(pairs(text), [pair("One?", "1")], "{text:?}");
        }
    }

    #[test]
    fn a_space_after_the_sign_is_read_below_a_header_without_one() {
        for (text, wanted) in [
            (
                "question,answer\nCapital of Spain?, Madrid\nCapital of Italy?, Rome",
                vec![
                    pair("Capital of Spain?", "Madrid"),
                    pair("Capital of Italy?", "Rome"),
                ],
            ),
            (
                "pregunta; respuesta\n¿Capital de Francia?; París\n¿Cuánto es 0,5 + 0,5?; 1",
                vec![
                    pair("¿Capital de Francia?", "París"),
                    pair("¿Cuánto es 0,5 + 0,5?", "1"),
                ],
            ),
            (
                "question,answer\n\"Which is larger, 2 or 3?\", 3",
                vec![pair("Which is larger, 2 or 3?", "3")],
            ),
        ] {
            assert_eq!(pairs(text), wanted, "{text:?}");
        }
    }

    #[test]
    fn spaces_after_some_separators_do_not_move_the_reason_into_the_answer() {
        for text in [
            "Question,Answer,Why\nOne?, 1,First\nTwo?,2,Second",
            "Question,Answer,Why\n\"One?\", 1,First\nTwo?,2,Second",
            "Question;Answer;Why\nOne?;1; First\nTwo?;2;Second",
        ] {
            // The same table can come as a file or as pasted text.
            for rows in [read_csv(text), read(text)] {
                assert_eq!(rows.found.len(), 2);
                let one = &rows.found[0];
                assert_eq!(
                    (&*one.question, &*one.answer, &*one.why),
                    ("One?", "1", "First")
                );
            }
        }
        // Without a reason such a line has as many commas as one with it.
        let list =
            "Question,Answer,Why\nCapital of Spain?,Madrid,It is\nIn Rome, what river?,Tiber";
        let rows = read_csv(list);
        assert_eq!(
            (&*rows.found[1].question, &*rows.found[1].answer),
            ("In Rome, what river?", "Tiber")
        );
    }

    #[test]
    fn quotes_hold_lines_and_quotes_and_a_third_column_is_the_reason() {
        let rows = read("\"Say \"\"hi\"\"\nin one word\"\thi\tIt was asked\n");
        assert_eq!(
            rows.found,
            [Row {
                question: "Say \"hi\"\nin one word".into(),
                answer: "hi".into(),
                why: "It was asked".into(),
            }]
        );
        // A quote inside a sentence is only a quote.
        assert_eq!(pairs("The 5\" pipe\tfits"), [pair("The 5\" pipe", "fits")]);
    }

    #[test]
    fn commas_and_quotes_of_a_sentence_stay_in_it() {
        for (text, question, answer) in [
            (
                "Si x es 2, ¿cuánto es 2x?;4",
                "Si x es 2, ¿cuánto es 2x?",
                "4",
            ),
            ("¿Cuánto es 1/2?;0,5", "¿Cuánto es 1/2?", "0,5"),
            (
                "Which is larger, 2 or 3?,3",
                "Which is larger, 2 or 3?",
                "3",
            ),
            (
                "What are 2, 3 and 5, added?,10",
                "What are 2, 3 and 5, added?",
                "10",
            ),
            ("What is this; a or b?,b", "What is this; a or b?", "b"),
            ("Capital of France?, Paris", "Capital of France?", "Paris"),
            (
                "\"Hamlet\" was written by whom?\tShakespeare",
                "\"Hamlet\" was written by whom?",
                "Shakespeare",
            ),
        ] {
            assert_eq!(pairs(text), [pair(question, answer)], "{text:?}");
        }
        // A quote that is never closed does not swallow the lines below it.
        let lines = pairs("One?\t\"\nTwo?\t2\nThree?\t3");
        assert_eq!(
            lines,
            [pair("One?", "\""), pair("Two?", "2"), pair("Three?", "3")]
        );
    }

    #[test]
    fn a_passage_in_quotes_does_not_change_the_sign() {
        let ana = "Ana, la mayor, vive en Madrid.\nLuis, su hermano, vive en Lugo.\n¿Y Ana?";
        let eva =
            "Eva, la menor, vive en Vigo.\nPablo, su primo, vive en Jaén.\nDi, ¿dónde vive Eva?";
        let file = |sign: char| {
            format!("pregunta{sign}respuesta\n\"{ana}\"{sign}Madrid\n\"{eva}\"{sign}Vigo\n")
        };
        let wanted = [pair(ana, "Madrid"), pair(eva, "Vigo")];
        for text in [file(';'), file(',')] {
            assert_eq!(pairs(&text), wanted, "{text:?}");
            let one = pairs(text.split_once("\n\"Eva").unwrap().0);
            assert_eq!(one, wanted[..1], "{text:?}");
        }
        // A long one has more lines with commas than the file has rows.
        let long = "El lunes, a las 9, salió un tren.\n".repeat(9);
        let text = format!("pregunta;respuesta\n\"{long}¿Cuándo salió?\";el lunes\n");
        let asked = format!("{long}¿Cuándo salió?");
        assert_eq!(pairs(&text), [pair(&asked, "el lunes")]);
        // The same with signs of a sentence that look like the end of a cell.
        let text = format!("\"{}\",Madrid", ana.replace(',', ";"));
        assert_eq!(pairs(&text), [pair(&ana.replace(',', ";"), "Madrid")]);
    }

    #[test]
    fn an_unfinished_line_is_counted_and_does_not_shift_the_others() {
        let rows = read(
            "Which is larger, 2 or 3?,3\nIn 1492, who reached America?,Columbus\nOf these, which is a fruit?",
        );
        let found: Vec<_> = rows.found.iter().map(|r| r.answer.as_str()).collect();
        assert_eq!((found, rows.incomplete), (vec!["3", "Columbus"], 1));
        let rows = read(
            "Si x es 2, ¿cuánto es 2x?;4\nSi y es 3, ¿cuánto es 2y?;6\nDe estas, ¿cuál es una fruta?",
        );
        let found: Vec<_> = rows.found.iter().map(|r| r.answer.as_str()).collect();
        assert_eq!((found, rows.incomplete), (vec!["4", "6"], 1));
        // One sign inside a word does not decide for the whole list.
        let list = "question, answer\nWho sang for AC;DC?, Bon Scott\nCapital of Spain?, Madrid";
        assert_eq!(
            pairs(list),
            [
                pair("Who sang for AC;DC?", "Bon Scott"),
                pair("Capital of Spain?", "Madrid"),
            ]
        );
    }

    #[test]
    fn lines_with_too_many_columns_are_left_out_and_counted() {
        let rows = read("Which is a mammal?\tPenguin\tDolphin\tShark\tDolphin\nTwo?\t2\t\t\t");
        assert_eq!((rows.found.len(), rows.wide, rows.incomplete), (1, 1, 0));
        for text in [
            "Question,Answer,Explanation,Level\nCapital of France?,Paris,because,2",
            "Capital of France?;Paris;because;2",
        ] {
            let rows = read(text);
            assert_eq!((rows.found.len(), rows.wide, rows.incomplete), (0, 1, 0));
        }
    }

    #[test]
    fn a_sign_inside_a_cell_does_not_hide_the_columns() {
        // The headings are split by one sign only.
        for text in [
            "ID;Pregunta;Respuesta;Motivo\n1;¿Es mayor, 2 o 3?;3;Lo es\n2;¿La mitad?;0,5;Lo es",
            "Pregunta;Respuesta;Motivo;Tema\n¿Es mayor, 2 o 3?;3;Lo es;a\n¿La mitad?;0,5;Lo es;b",
            "Question, Answer, Why, Topic\nOne; or two?, 1, It is, a\nThree?, 3, It is, b",
            "Question,Answer,Why,Topic\nOne; or two?,1,It is,a\nThree?,3,It is,b",
            // Without them, the sign that splits every line.
            "1;¿Es mayor, 2 o 3?;3;Lo es\n2;¿La mitad?;0,5;Lo es",
            "1,One; or two?,1,It is\n2,Three?,3,It is",
        ] {
            let rows = read(text);
            let seen = (rows.found.len(), rows.wide, rows.incomplete);
            let wanted = if text.starts_with(['I', '1']) {
                (2, 0, 0)
            } else {
                (0, 2, 0)
            };
            assert_eq!(seen, wanted, "{text}");
        }
    }

    #[test]
    fn a_cell_without_a_heading_is_not_taken_for_an_answer() {
        for text in [
            "ID,Question,Answer\n1,Which is larger,2 or 3?,3\n2,Two?,2,",
            "Answer,Question\n3,Which is larger,2 or 3?\n2,Two?",
        ] {
            let rows = read(text);
            assert_eq!(rows.found.len(), 1, "{text}");
            assert_eq!((rows.found[0].question.as_str(), rows.wide), ("Two?", 1));
        }
        // Nobody writes a tab in a sentence.
        let rows = read("Question\tAnswer\nTwo?\t2\tIt is");
        assert_eq!(rows.found[0].why, "It is");
    }

    #[test]
    fn a_third_column_that_is_no_reason_is_named() {
        for (text, other) in [
            ("Question,Answer,Options\nOne?,1,1 or 2", Some("Options")),
            ("Answer\tQuestion\tTopic\n1\tOne?\tNumbers", Some("Topic")),
            ("No,Question,Answer,Points\n1,One?,1,5", Some("Points")),
            // Nothing is in it, or it is the reason.
            ("Question,Answer,Options\nOne?,1,", None),
            ("Question,Answer,Why\nOne?,1,It is", None),
            ("Pregunta;Respuesta;Explicación\n¿Uno?;1;Lo es", None),
            ("Pregunta;Respuesta;¿Por qué?\n¿Uno?;1;Lo es", None),
            ("Question,Solution,Answer\nOne?,It is,1", None),
            // A table without headings, or without one here, says nothing.
            ("One?,1,It is", None),
            ("Question\tAnswer\nOne?\t1\tIt is", None),
        ] {
            let rows = read(text);
            assert_eq!((rows.found.len(), rows.other.as_deref()), (1, other));
        }
    }

    #[test]
    fn headings_are_found_below_an_empty_line_and_the_sign_for_excel() {
        for text in [
            "sep=;\r\nRespuesta;Pregunta\r\nParís;¿Capital de Francia?",
            "\"sep=,\"\nAnswer,Question\nParís,¿Capital de Francia?",
            "\n;\nRespuesta;Pregunta\nParís;¿Capital de Francia?",
            "\n\t\nAnswer\tQuestion\nParís\t¿Capital de Francia?",
        ] {
            assert_eq!(
                pairs(text),
                [pair("¿Capital de Francia?", "París")],
                "{text:?}"
            );
        }
        // A title or two above them, as spreadsheets have.
        for text in [
            "My quiz\nAnswer,Question\nParís,¿Capital de Francia?",
            "My quiz,\n,\nAnswer,Question\nParís,¿Capital de Francia?",
            "sep=;\nMy quiz;\nRespuesta;Pregunta\nParís;¿Capital de Francia?",
            "My quiz\t\t\nNo\tAnswer\tQuestion\n1\tParís\t¿Capital de Francia?",
            "\"My quiz\"\r\n\r\nPregunta;Respuesta\r\n¿Capital de Francia?;París",
        ] {
            let rows = read(text);
            assert_eq!(
                (pairs(text), rows.incomplete, &*rows.first),
                (vec![pair("¿Capital de Francia?", "París")], 1, "My quiz"),
                "{text:?}"
            );
        }
        // Nobody can tell which column is which, also below a title.
        let rows = read("My quiz\nQuestion,Options,Answer\nOne?,\"1, 2\",1");
        assert_eq!((rows.found.len(), rows.wide), (0, 1));
        // A question and its answer above them are no title.
        let rows = read("One?,1\nQuestion,Answer\nTwo?,2");
        assert_eq!((rows.found.len(), rows.incomplete), (3, 0));
        // Neither are the same words in a cell or in a sentence.
        for (text, found, incomplete) in [
            (
                "\"What comes next?\nInput,Output\n1,2\n2,4\n3,?\",6\nCapital of France?,Paris",
                2,
                0,
            ),
            (
                "Two?\t2\n\"What is this?\nQuestion;Answer\"\tHeadings\nThree?\t3",
                3,
                0,
            ),
            (
                "Capital of France?\tParis\nWhich are billed, prompt, output, or both?\tBoth\nTwo?\t2",
                3,
                0,
            ),
            (
                "Two?\nWhich tokens are billed, prompt, output, or both?,Both\nThree?,3",
                2,
                1,
            ),
            ("Which letter comes last, A, Q, or M?;Q\nTwo?;2", 2, 0),
            ("Words\nproblem,problema\nhouse,casa", 2, 1),
        ] {
            let rows = read(text);
            let seen = (rows.found.len(), rows.incomplete, rows.wide);
            assert_eq!(seen, (found, incomplete, 0), "{text:?}");
        }
        assert_eq!(read("sep=;").found.len(), 0);
        assert_eq!(read("\n\n;;\n").incomplete, 0);
    }

    #[test]
    fn a_table_with_more_columns_is_split_at_its_own_sign() {
        // Empty columns at the end mean nothing.
        for text in [
            "Pregunta;Respuesta;;\r\nEn 1492, ¿quién llegó?;Colón;;\r\n¿Quién pintó esto?;Picasso;;\r\n",
            "Nr;Pregunta;Respuesta;Motivo;;\n1;En 1492, ¿quién llegó?;Colón;;;\n2;¿Quién pintó esto?;Picasso;;;",
            "En 1492, ¿quién llegó?;Colón;;\n¿Quién pintó esto?;Picasso;;",
        ] {
            let wanted = [
                pair("En 1492, ¿quién llegó?", "Colón"),
                pair("¿Quién pintó esto?", "Picasso"),
            ];
            assert_eq!(pairs(text), wanted, "{text:?}");
        }
        // A question that holds the other sign does not make it the sign.
        for text in [
            "Question,Answer,Why,Level\nIn C; what is int?,a type,because,2\nCapital of France?,Paris,because,2",
            "In C; what is int?,a type,because,2\nCapital of France?,Paris,because,2",
            "Arte;En 1500, ¿quién pintó?;Dürer;Sí\nArte;En 1937, ¿quién pintó?;Picasso;Sí",
        ] {
            let rows = read(text);
            assert_eq!((rows.found.len(), rows.wide, rows.incomplete), (0, 2, 0));
        }
        let rows = read(
            "Tema;Pregunta;Respuesta;Motivo\nHistoria;En 1492, ¿quién llegó?;Colón;Sí\nArte;¿Quién pintó esto?;Picasso;Sí",
        );
        assert_eq!((rows.found.len(), rows.wide), (0, 2));
        // Code with semicolons in every question stays in its cell.
        let code =
            "What does a=1;b=2;c=3;print(a) print?,1\nWhat does a=2;b=2;c=3;print(a) print?,2";
        assert_eq!(pairs(code)[1].1, "2");
        // A question without its answer is not cut at a comma.
        let rows = read("If Ana has 2, how many?\t\nIf Ben has 3, how many?\t");
        assert_eq!((rows.found.len(), rows.incomplete), (0, 2));
    }

    #[test]
    fn half_filled_lines_are_counted_and_empty_ones_are_not() {
        let rows = read("One?\t1\n\nTwo?\t\n\t\nThree?\t3");
        assert_eq!((rows.found.len(), rows.incomplete), (2, 1));
        assert_eq!(read("").found.len(), 0);
        assert_eq!(read("only text without columns").incomplete, 1);
    }
}
