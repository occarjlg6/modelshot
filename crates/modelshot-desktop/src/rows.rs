//! Questions and answers copied from a spreadsheet or read from a CSV file.

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Row {
    pub question: String,
    pub answer: String,
    pub why: String,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Rows {
    pub found: Vec<Row>,
    /// Lines with something in them that lack a question or an answer.
    pub incomplete: usize,
    /// What the first of those says, to find it again.
    pub first: String,
    /// Lines with more columns than there is a meaning for.
    pub wide: usize,
}

/// What people write above the columns.
const QUESTIONS: [&str; 5] = ["question", "questions", "prompt", "pregunta", "preguntas"];
const ANSWERS: [&str; 11] = [
    "answer",
    "answers",
    "correct answer",
    "expected",
    "expected answer",
    "reference",
    "solution",
    "solución",
    "respuesta",
    "respuestas",
    "respuesta correcta",
];
/// A number for each line, which says nothing about the question.
const NUMBERS: [&str; 7] = ["id", "no", "no.", "nr", "#", "n.º", "nº"];

/// Read two columns, the question and its answer, and perhaps a third with
/// the reason. Tabs, commas and semicolons separate them, and a cell in
/// double quotes can hold any of these and more than one line. A line of
/// headings says which column is which. Without one, the question is first.
///
/// A line that cannot be understood is counted and left out. Guessing would
/// give a question the wrong answer.
pub(super) fn read(text: &str) -> Rows {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut lines = cells(text, separator(text));
    let order = lines.first().and_then(|line| columns(line));
    if order.is_some() {
        lines.remove(0);
    }
    let mut rows = Rows::default();
    for mut line in lines {
        if let Some(order) = &order {
            // Cells beyond the last heading keep their place at the end.
            let beyond = line.split_off(line.len().min(order.width));
            let mut cell = |i: &usize| line.get_mut(*i).map(std::mem::take).unwrap_or_default();
            line = order.cells.iter().map(&mut cell).collect();
            line.extend(beyond);
        }
        while line.last().is_some_and(|cell| cell.trim().is_empty()) {
            line.pop();
        }
        if line.len() > 3 {
            rows.wide += 1;
            continue;
        }
        let mut cells = line.into_iter().map(|cell| cell.trim().to_owned());
        let mut next = || cells.next().unwrap_or_default();
        let row = Row {
            question: next(),
            answer: next(),
            why: next(),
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
    rows
}

/// Where the cells of a line stand.
struct Columns {
    /// How many headings there are.
    width: usize,
    /// The question, the answer and whatever is left, in this order.
    cells: Vec<usize>,
}

/// The columns by their headings, if this line names a question and an answer.
fn columns(line: &[String]) -> Option<Columns> {
    let names: Vec<_> = line.iter().map(|c| c.trim().to_lowercase()).collect();
    let place = |known: &[&str]| names.iter().position(|name| known.contains(&name.as_str()));
    let (question, answer) = (place(&QUESTIONS)?, place(&ANSWERS)?);
    let mut cells = vec![question, answer];
    cells.extend((0..names.len()).filter(|i| {
        let number = NUMBERS.contains(&names[*i].as_str());
        *i != question && *i != answer && !number
    }));
    Some(Columns {
        width: names.len(),
        cells,
    })
}

/// What stands between two cells.
#[derive(Clone, Copy)]
struct Separator {
    sign: char,
    /// It has no space after it, so one with a space belongs to a sentence.
    tight: bool,
}

/// A spreadsheet copies tabs. A file uses the sign that splits the largest
/// part of its lines in two or three, because a question often has commas of
/// its own. Between equals it is the semicolon: programs write it where the
/// comma belongs to the numbers. A table with more columns than that has no
/// such line, and then the sign without spaces that splits more of them.
fn separator(text: &str) -> Separator {
    if text.contains('\t') {
        return Separator {
            sign: '\t',
            tight: false,
        };
    }
    let read = |sign, tight| {
        let separator = Separator { sign, tight };
        let lines = cells(text, separator);
        let split = |line: &&Vec<String>| (2..=3).contains(&line.len()) && !torn(line);
        let after = lines.iter().skip(1).filter(split).count();
        (lines.iter().filter(split).count(), after, lines.len())
    };
    let best = |sign| {
        let ((tight, after, lines), loose) = (read(sign, true), read(sign, false));
        // A header has no spaces, so it alone says nothing about the rest.
        if after > 0 || tight >= loose.0 {
            (tight, lines, Separator { sign, tight: true })
        } else {
            (loose.0, loose.2, Separator { sign, tight: false })
        }
    };
    let (semicolon, comma) = (best(';'), best(','));
    if semicolon.0 == 0 && comma.0 == 0 {
        let wide = |sign| {
            let lines = cells(text, Separator { sign, tight: true });
            lines.iter().filter(|line| line.len() > 3).count()
        };
        let sign = if wide(',') > wide(';') { ',' } else { ';' };
        return Separator { sign, tight: true };
    }
    // Parts of a whole, compared without a division.
    let (a, b) = (comma.0 * semicolon.1, semicolon.0 * comma.1);
    let more = a > b || a == b && comma.2.tight && !semicolon.2.tight;
    // Where semicolons without a space split at least half of the lines, a
    // comma with one belongs to the sentences.
    let settled = semicolon.2.tight && 2 * semicolon.0 >= semicolon.1;
    if more && !(settled && !comma.2.tight) {
        comma.2
    } else {
        semicolon.2
    }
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
    }

    #[test]
    fn a_line_of_headings_says_which_column_is_which() {
        let wanted = [pair("Capital of France?", "Paris"), pair("2 + 2?", "4")];
        for text in [
            "Answer,Question\nParis,Capital of France?\n4,2 + 2?",
            "Respuesta;Pregunta\nParis;Capital of France?\n4;2 + 2?",
            "ID,Question,Answer\n1,Capital of France?,Paris\n2,2 + 2?,4",
            "#\tExpected\tPrompt\n1\tParis\tCapital of France?\n2\t4\t2 + 2?",
        ] {
            assert_eq!(pairs(text), wanted, "{text:?}");
        }
        // Whatever is left is the reason, and a line may end before it.
        let rows = read("Why,Answer,Question\nIt is,Paris,Capital of France?\n,4,2 + 2?");
        assert_eq!(rows.found[0].why, "It is");
        assert_eq!(rows.found[1].why, "");
        let rows = read("ID,Question,Answer,Why\n1,Capital of France?,Paris,It is\n2,2 + 2?,4");
        assert_eq!((rows.found.len(), rows.wide), (2, 0));
        assert_eq!(rows.found[0].why, "It is");
        // A question about answers is not a heading.
        let rows = read("Question\tWhat you ask\nAnswer\tWhat you get");
        assert_eq!(rows.found.len(), 2);
    }

    #[test]
    fn a_table_with_too_many_columns_says_so_whatever_separates_it() {
        let table = "Question,Answer,Why,Topic\nCapital of France?,Paris,It is,geo\nCapital of Spain?,Madrid,It is,geo";
        for sign in [",", ";", "\t"] {
            let rows = read(&table.replace(',', sign));
            let seen = (rows.found.len(), rows.wide, rows.incomplete);
            assert_eq!(seen, (0, 2, 0), "{sign:?}");
        }
        // The commas of a sentence are no columns.
        let rows = read("Of these, which, if any, is a fruit?");
        assert_eq!((rows.wide, rows.incomplete), (0, 1));
    }

    #[test]
    fn half_filled_lines_are_counted_and_empty_ones_are_not() {
        let rows = read("One?\t1\n\nTwo?\t\n\t\nThree?\t3");
        assert_eq!((rows.found.len(), rows.incomplete), (2, 1));
        assert_eq!(read("").found.len(), 0);
        assert_eq!(read("only text without columns").incomplete, 1);
    }
}
