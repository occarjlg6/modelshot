//! Reading the Markdown of the manual. It uses a small part of the language,
//! which every place that shows it can draw. The tests refuse the rest, so
//! nothing here has to guess and nothing can fail while a user reads.
use crate::{Chapter, ENGLISH, Manual, Section};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    Paragraph(Vec<Span>),
    Bullets(Vec<Vec<Span>>),
    Steps(Vec<Vec<Span>>),
    Table {
        head: Vec<Vec<Span>>,
        rows: Vec<Vec<Vec<Span>>>,
    },
    /// Money, privacy or lost data. Used rarely, so that it is read.
    Warning(Vec<Span>),
    /// Commands and file contents, line by line as they are typed.
    Code(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Span {
    Text(String),
    /// Words exactly as they stand on the screen.
    Bold(String),
    /// Something that is typed, or the name of a file.
    Code(String),
    Link {
        text: String,
        target: String,
    },
}

impl Span {
    pub fn text(&self) -> &str {
        match self {
            Self::Text(text) | Self::Bold(text) | Self::Code(text) | Self::Link { text, .. } => {
                text
            }
        }
    }
}

/// Spans without their formatting.
pub fn plain(spans: &[Span]) -> String {
    spans.iter().map(Span::text).collect()
}

/// The same for a text without bold letters. A message of the application
/// that ends like a sentence needs quotation marks there, or nobody could
/// tell where it stops.
fn quoted(spans: &[Span]) -> String {
    let say = |span: &Span| match span {
        Span::Bold(text) if text.ends_with('.') || text.contains(". ") => format!("\"{text}\""),
        span => span.text().to_owned(),
    };
    spans.iter().map(say).collect()
}

/// The same for a terminal, where a link to the web is no use without its
/// address. The text of any other link is the name of a section.
fn typed(spans: &[Span]) -> String {
    let say = |span: &Span| match span {
        Span::Link { text, target } if !target.starts_with('#') => format!("{text} ({target})"),
        span => quoted(std::slice::from_ref(span)),
    };
    spans.iter().map(say).collect()
}

impl Block {
    /// The texts of a block: a paragraph, an item or a row each.
    pub fn lines(&self, into: &mut Vec<String>) {
        match self {
            Self::Paragraph(spans) | Self::Warning(spans) => into.push(quoted(spans)),
            Self::Bullets(items) | Self::Steps(items) => {
                into.extend(items.iter().map(|item| quoted(item)));
            }
            Self::Table { head, rows } => {
                for row in std::iter::once(head).chain(rows) {
                    let cells: Vec<String> = row.iter().map(|cell| quoted(cell)).collect();
                    into.push(cells.join(", "));
                }
            }
            Self::Code(text) => into.extend(text.lines().map(str::to_owned)),
        }
    }

    /// The block without any styling, for a terminal.
    pub fn printed(&self) -> String {
        let joined = |lines: Vec<String>| lines.join("\n");
        match self {
            Self::Paragraph(spans) => typed(spans),
            Self::Warning(spans) => format!("Note: {}", typed(spans)),
            Self::Bullets(items) => {
                joined(items.iter().map(|i| format!("- {}", typed(i))).collect())
            }
            Self::Steps(items) => {
                let steps = items.iter().enumerate();
                joined(
                    steps
                        .map(|(n, i)| format!("{}. {}", n + 1, typed(i)))
                        .collect(),
                )
            }
            // Every cell keeps the name of its column, at any width.
            Self::Table { head, rows } => joined(
                rows.iter()
                    .map(|row| {
                        let cells = head.iter().zip(row);
                        let cells = cells.map(|(h, c)| format!("{}: {}", typed(h), typed(c)));
                        format!("- {}", cells.collect::<Vec<_>>().join("; "))
                    })
                    .collect(),
            ),
            Self::Code(text) => joined(text.lines().map(|l| format!("    {l}")).collect()),
        }
    }

    /// Every run of formatted text in a block.
    pub fn runs(&self) -> Vec<&[Span]> {
        match self {
            Self::Paragraph(spans) | Self::Warning(spans) => vec![spans],
            Self::Bullets(items) | Self::Steps(items) => items.iter().map(Vec::as_slice).collect(),
            Self::Table { head, rows } => std::iter::once(head)
                .chain(rows)
                .flatten()
                .map(Vec::as_slice)
                .collect(),
            Self::Code(_) => Vec::new(),
        }
    }
}

/// The address of a heading, by the rule of GitHub: small letters, hyphens
/// for spaces, and no punctuation.
pub fn address(title: &str) -> String {
    title
        .chars()
        .filter_map(|c| match c {
            ' ' => Some('-'),
            '-' | '_' => Some(c),
            _ if c.is_alphanumeric() => Some(c.to_ascii_lowercase()),
            _ => None,
        })
        .collect()
}

pub fn read(source: &str) -> Manual {
    let mut manual = Manual {
        title: String::new(),
        intro: Vec::new(),
        chapters: Vec::new(),
        language: &ENGLISH,
        places: Default::default(),
        indexed: Default::default(),
    };
    let mut lines = source.lines().peekable();
    while let Some(line) = lines.next() {
        if line.trim().is_empty() {
            continue;
        }
        if let Some(title) = line.strip_prefix("# ") {
            manual.title = title.trim().into();
            continue;
        }
        if let Some(title) = line.strip_prefix("## ") {
            manual.chapters.push(Chapter {
                title: title.trim().into(),
                address: address(title.trim()),
                intro: Vec::new(),
                sections: Vec::new(),
            });
            continue;
        }
        if let (Some(title), Some(chapter)) =
            (line.strip_prefix("### "), manual.chapters.last_mut())
        {
            chapter.sections.push(Section {
                title: title.trim().into(),
                address: address(title.trim()),
                blocks: Vec::new(),
            });
            continue;
        }
        let block = if line.starts_with("```") {
            let mut text = Vec::new();
            for line in lines.by_ref().take_while(|line| !line.starts_with("```")) {
                text.push(line);
            }
            Block::Code(text.join("\n"))
        } else if let Some(warning) = line.strip_prefix("> ") {
            Block::Warning(spans(warning))
        } else if let Some(first) = bullet(line) {
            let mut items = vec![spans(first)];
            while let Some(item) = lines.peek().copied().and_then(bullet) {
                items.push(spans(item));
                lines.next();
            }
            Block::Bullets(items)
        } else if let Some(first) = step(line) {
            let mut items = vec![spans(first)];
            while let Some(item) = lines.peek().copied().and_then(step) {
                items.push(spans(item));
                lines.next();
            }
            Block::Steps(items)
        } else if line.starts_with('|') {
            let head = cells(line);
            // The line that separates the header from the rows.
            lines.next_if(|line| line.starts_with("| -") || line.starts_with("|-"));
            let mut rows = Vec::new();
            while let Some(row) = lines.next_if(|line| line.starts_with('|')) {
                let mut row = cells(row);
                row.resize(head.len(), Vec::new());
                rows.push(row);
            }
            Block::Table { head, rows }
        } else {
            Block::Paragraph(spans(line))
        };
        let home = match manual.chapters.last_mut() {
            None => &mut manual.intro,
            Some(chapter) => match chapter.sections.last_mut() {
                None => &mut chapter.intro,
                Some(section) => &mut section.blocks,
            },
        };
        home.push(block);
    }
    manual
}

fn bullet(line: &str) -> Option<&str> {
    line.strip_prefix("- ")
}

fn step(line: &str) -> Option<&str> {
    let (number, rest) = line.split_once(". ")?;
    let counts = !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit());
    counts.then_some(rest)
}

fn cells(row: &str) -> Vec<Vec<Span>> {
    let row = row.trim().trim_start_matches('|');
    let row = row.strip_suffix('|').unwrap_or(row);
    row.split('|').map(|cell| spans(cell.trim())).collect()
}

/// A line cut into plain and formatted pieces. A mark without its partner is
/// an ordinary character.
fn spans(line: &str) -> Vec<Span> {
    fn between<'a>(text: &'a str, open: &str, close: &str) -> Option<(&'a str, &'a str)> {
        let (inside, after) = text.strip_prefix(open)?.split_once(close)?;
        (!inside.is_empty()).then_some((inside, after))
    }
    let mut found = Vec::new();
    let mut words = String::new();
    let mut rest = line.trim();
    while let Some(first) = rest.chars().next() {
        let marked =
            match first {
                '*' => between(rest, "**", "**")
                    .map(|(text, after)| (Span::Bold(text.to_owned()), after)),
                '`' => between(rest, "`", "`")
                    .map(|(text, after)| (Span::Code(text.to_owned()), after)),
                '[' => between(rest, "[", "](").and_then(|(text, after)| {
                    let (target, after) = after.split_once(')')?;
                    let link = Span::Link {
                        text: text.to_owned(),
                        target: target.to_owned(),
                    };
                    Some((link, after))
                }),
                _ => None,
            };
        match marked {
            Some((span, after)) => {
                if !words.is_empty() {
                    found.push(Span::Text(std::mem::take(&mut words)));
                }
                found.push(span);
                rest = after;
            }
            None => {
                words.push(first);
                rest = &rest[first.len_utf8()..];
            }
        }
    }
    if !words.is_empty() {
        found.push(Span::Text(words));
    }
    found
}
