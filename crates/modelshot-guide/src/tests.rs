//! What the manual promises: every link leads somewhere, every section can
//! stand beside an option, and every place that shows the text can draw it.
use super::*;
use std::collections::BTreeSet;

fn blocks(manual: &Manual) -> Vec<(String, &Block)> {
    let mut all: Vec<_> = manual
        .intro
        .iter()
        .map(|block| ("the first page".to_owned(), block))
        .collect();
    for chapter in &manual.chapters {
        all.extend(chapter.intro.iter().map(|b| (chapter.title.clone(), b)));
        for section in &chapter.sections {
            all.extend(section.blocks.iter().map(|b| (section.title.clone(), b)));
        }
    }
    all
}

#[test]
fn every_heading_has_its_own_address() {
    let mut seen = BTreeSet::new();
    for chapter in &manual().chapters {
        let titles = chapter.sections.iter().map(|s| &s.title);
        for title in std::iter::once(&chapter.title).chain(titles) {
            assert!(seen.insert(address(title)), "{title:?} is used twice");
        }
        assert!(!chapter.sections.is_empty(), "{:?} is empty", chapter.title);
    }
    assert_eq!(address("Output token cap"), "output-token-cap");
    assert_eq!(address("ID, category, skill"), "id-category-skill");
}

#[test]
fn every_link_leads_somewhere() {
    for (place, block) in blocks(manual()) {
        for span in block.runs().into_iter().flatten() {
            let Span::Link { text, target } = span else {
                continue;
            };
            let known = match target.strip_prefix('#') {
                Some(name) => manual().find(name).is_some(),
                None => target.starts_with("https://"),
            };
            assert!(known, "{place}: {text:?} leads to {target:?}");
        }
    }
}

/// The application shows the first paragraph beside the option, before
/// anything is opened. It has to be short, plain and complete.
#[test]
fn every_section_starts_with_its_answer() {
    for (_, section) in manual().sections() {
        let title = &section.title;
        let Some(Block::Paragraph(spans)) = section.blocks.first() else {
            panic!("{title:?} does not start with a paragraph");
        };
        assert!(
            matches!(spans.as_slice(), [Span::Text(_)]),
            "{title:?} starts with formatted text"
        );
        let length = section.summary().chars().count();
        assert!((30..=220).contains(&length), "{title:?} takes {length}");
        assert!(section.summary().ends_with('.'), "{title:?}");
    }
}

#[test]
fn the_text_uses_only_what_every_reader_can_show() {
    for (n, line) in SOURCE.lines().enumerate() {
        let n = n + 1;
        for c in line.chars() {
            assert!(
                pdf::known(c),
                "line {n} has {c:?}, which the PDF cannot show"
            );
            assert!(!"–—".contains(c), "line {n} has a dash: {line:?}");
        }
        assert!(!line.starts_with("####"), "line {n} is too deep a heading");
        let nested = line.starts_with(' ') && line.trim_start().starts_with(['-', '*', '1']);
        assert!(
            !nested || line.starts_with("    "),
            "line {n}: a nested list"
        );
    }
    for (place, block) in blocks(manual()) {
        for span in block.runs().into_iter().flatten() {
            // A mark that is still there had no partner or stood in another.
            let odd = match span {
                Span::Text(text) => text.contains("**") || text.contains('`'),
                Span::Bold(text) => text.contains(['`', '[']),
                Span::Code(_) => false,
                Span::Link { text, .. } => text.contains(['*', '`']),
            };
            assert!(!odd, "{place}: {span:?}");
        }
        match block {
            Block::Table { head, rows } => {
                assert!(
                    (2..=4).contains(&head.len()),
                    "{place}: {} columns",
                    head.len()
                );
                assert!(!rows.is_empty(), "{place}: a table without rows");
                for row in rows {
                    let filled = row.iter().filter(|cell| !cell.is_empty()).count();
                    assert_eq!(filled, head.len(), "{place}: {row:?}");
                }
            }
            Block::Code(text) => {
                for line in text.lines() {
                    assert!(line.chars().count() <= 72, "{place}: {line:?} is long");
                }
            }
            _ => {}
        }
    }
}

#[test]
fn a_search_finds_the_title_first() {
    let sample = Manual::read(
        "# Manual\n\n## One\n\n### Seed\n\nA number that chooses the questions.\n\n### Retries\n\nHow often to ask again. The seed stays the same.\n\n## Two\n\n### Timeout\n\nHow long to wait.\n\n- Slow servers need **more** time.\n",
    );
    let titles = |query: &str| -> Vec<String> {
        let hits = sample.search(query);
        let found = hits.iter().filter_map(|h| sample.section(h.place));
        found.map(|s| s.title.clone()).collect()
    };
    assert_eq!(titles("seed"), ["Seed", "Retries"]);
    assert_eq!(titles("SEED again"), ["Retries"]);
    assert_eq!(titles("more"), ["Timeout"]);
    assert!(titles("nothing like it").is_empty() && titles("  ").is_empty());
    let hits = sample.search("slow");
    assert_eq!(hits[0].excerpt, "Slow servers need more time.");
}

/// What somebody might type into the search, with the section that has to be
/// among the first three. The words are not those of the headings.
#[test]
fn a_question_finds_its_section() {
    let asked = [
        ("where do I put my api key?", "API key"),
        ("is my data private", "Private information"),
        ("how do I stop a run", "A run in progress"),
        ("what is a replay", "Replay score"),
        ("snapshot I/O failed", "A file does not open"),
        ("docker container", "Code execution"),
        ("import excel", "Import a benchmark"),
        ("dark mode", "Theme"),
        ("font size", "Text size"),
        ("make letters bigger", "Text size"),
        ("rate limit 429", "Requests fail"),
        ("which model name do I type", "Model identifier"),
        ("delete a snapshot", "Snapshots page"),
        ("backup", "Back up or move your data"),
        ("write my own questions", "New benchmark"),
        ("claude", "Provider"),
        ("p-value", "How sure a comparison is"),
        ("exit code", "Command line basics"),
    ];
    let mut missed = Vec::new();
    for (question, wanted) in asked {
        let hits = manual().search(question);
        let first = hits.iter().filter_map(|hit| manual().section(hit.place));
        let first: Vec<_> = first.take(3).map(|s| s.title.as_str()).collect();
        if !first.contains(&wanted) {
            missed.push(format!("{question:?} finds {first:?}, not {wanted:?}"));
        }
    }
    assert!(missed.is_empty(), "{}", missed.join("\n"));
}

#[test]
fn a_text_is_read_block_by_block() {
    let read = Manual::read(
        "# Title\r\n\r\nHello.\r\n\r\n## One\r\n\r\n### First\r\n\r\nUse **Save**, `a|b` or [this](#first).\r\n\r\n1. One\r\n2. Two\r\n\r\n> Costs money.\r\n\r\n```sh\r\nmodelshot init\r\n\r\nls\r\n```\r\n\r\n| A | B |\r\n| --- | --- |\r\n| 1 | **2** |\r\n",
    );
    assert_eq!(read.title, "Title");
    assert_eq!(read.intro.len(), 1);
    let blocks = &read.chapters[0].sections[0].blocks;
    let Block::Paragraph(spans) = &blocks[0] else {
        panic!("{blocks:?}");
    };
    assert_eq!(plain(spans), "Use Save, a|b or this.");
    assert_eq!(spans.len(), 7);
    assert!(matches!(&blocks[1], Block::Steps(items) if items.len() == 2));
    assert!(matches!(&blocks[2], Block::Warning(_)));
    assert_eq!(blocks[3], Block::Code("modelshot init\n\nls".into()));
    let Block::Table { head, rows } = &blocks[4] else {
        panic!("{blocks:?}");
    };
    assert_eq!((head.len(), rows.len()), (2, 1));
    assert_eq!(rows[0][1], [Span::Bold("2".into())]);
    // A mark without a partner is an ordinary character.
    let odd = Manual::read("## A\n\n### B\n\n2 * 3, a[1] and `open\n");
    let lines = odd.chapters[0].sections[0].summary();
    assert_eq!(lines, "2 * 3, a[1] and `open");
}

#[test]
fn the_pdf_is_whole_and_always_the_same() {
    let file = pdf(manual(), "1.2.3");
    assert!(file == pdf(manual(), "1.2.3"), "two builds differ");
    assert!(file.starts_with(b"%PDF-1.7") && file.ends_with(b"%%EOF\n"));
    // Every entry of the table at the end points at its object.
    let text = String::from_utf8_lossy(&file);
    let table = text.rsplit("startxref\n").next().unwrap();
    let table: usize = table.lines().next().unwrap().parse().unwrap();
    assert!(file[table..].starts_with(b"xref\n0 "));
    let rows = file[table..].split(|b| *b == b'\n').skip(3);
    let mut count = 0;
    for (i, row) in rows.take_while(|r| r.ends_with(b" n ")).enumerate() {
        let start: usize = std::str::from_utf8(&row[..10]).unwrap().parse().unwrap();
        let head = format!("{} 0 obj\n", i + 1);
        assert!(
            file[start..].starts_with(head.as_bytes()),
            "object {}",
            i + 1
        );
        count += 1;
    }
    assert!(count > manual().sections().count());
    for (_, section) in manual().sections() {
        let name = format!("({}) [", section.address());
        assert!(text.contains(&name), "{name} has no page");
    }
}

/// The letters of other languages have to survive on the page and in the list
/// of bookmarks, for a manual that somebody translates.
#[test]
fn accents_can_be_printed() {
    for c in "áàâãäåçéèêëíìîïñóòôõöúùûüÿßœÁÉÍÓÚÑÇŒ¿¡«»„“”‘’€".chars()
    {
        assert!(pdf::known(c), "{c:?}");
    }
    assert!(!pdf::known('→') && !pdf::known('漢'));
    let own = Manual::read("# Guía\n\n## Más\n\n### Tamaño (1)\n\nUn número así: ñ.\n");
    let text = String::from_utf8_lossy(&pdf(&own, "1")).into_owned();
    assert!(text.contains("/Title <FEFF0047007500ED0061>"), "the title");
    assert!(text.contains("/Title <FEFF00540061006D006100F1006F0020002800310029>"));
}

#[test]
fn the_contents_name_the_right_pages() {
    let pages = pdf::pages(manual());
    assert_eq!(pages.len(), manual().sections().count());
    assert!(pages.is_sorted(), "{pages:?}");
    assert!(*pages.last().unwrap() > manual().chapters.len());
}
