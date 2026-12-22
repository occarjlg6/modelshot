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
}

/// What people write above the two columns.
const HEADINGS: [&str; 12] = [
    "question",
    "questions",
    "prompt",
    "answer",
    "answers",
    "correct answer",
    "expected",
    "reference",
    "pregunta",
    "preguntas",
    "respuesta",
    "respuestas",
];

/// Read two columns, the question and its answer, and perhaps a third with
/// the reason. Tabs, commas and semicolons separate them, and a cell in
/// double quotes can hold any of these and more than one line.
pub(super) fn read(text: &str) -> Rows {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut lines = cells(text, separator(text));
    let heading = |cell: Option<&String>| {
        cell.is_some_and(|c| HEADINGS.contains(&c.trim().to_lowercase().as_str()))
    };
    if lines
        .first()
        .is_some_and(|line| heading(line.first()) && heading(line.get(1)))
    {
        lines.remove(0);
    }
    let mut rows = Rows::default();
    for line in lines {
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
            rows.incomplete += 1;
        } else {
            rows.found.push(row);
        }
    }
    rows
}

/// A spreadsheet copies tabs. A file uses the sign that splits most of its
/// lines, because a question often contains commas of its own.
fn separator(text: &str) -> char {
    if text.contains('\t') {
        return '\t';
    }
    let split = |sign| {
        let lines = cells(text, sign);
        lines
            .iter()
            .filter(|line| (2..=3).contains(&line.len()))
            .count()
    };
    if split(';') > split(',') { ';' } else { ',' }
}

fn cells(text: &str, separator: char) -> Vec<Vec<String>> {
    let mut lines = Vec::new();
    let mut line = Vec::new();
    let mut cell = String::new();
    let mut quoted = false;
    let mut letters = text.chars().peekable();
    while let Some(c) = letters.next() {
        match c {
            '"' if quoted && letters.peek() == Some(&'"') => {
                cell.push('"');
                letters.next();
            }
            '"' if quoted => quoted = false,
            // Only a cell that starts with a quote is a quoted one.
            '"' if cell.trim().is_empty() => {
                cell.clear();
                quoted = true;
            }
            _ if quoted => cell.push(c),
            '\r' if letters.peek() == Some(&'\n') => {}
            '\n' | '\r' => {
                line.push(std::mem::take(&mut cell));
                lines.push(std::mem::take(&mut line));
            }
            _ if c == separator => line.push(std::mem::take(&mut cell)),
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
    fn half_filled_lines_are_counted_and_empty_ones_are_not() {
        let rows = read("One?\t1\n\nTwo?\t\n\t\nThree?\t3");
        assert_eq!((rows.found.len(), rows.incomplete), (2, 1));
        assert_eq!(read("").found.len(), 0);
        assert_eq!(read("only text without columns").incomplete, 1);
    }
}
