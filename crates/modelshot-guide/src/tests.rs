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
    assert_eq!(manual().broken_link(), None);
}

/// The original and its translations, with their texts.
fn languages() -> impl Iterator<Item = (&'static str, &'static Manual)> {
    let others = TRANSLATIONS.iter().map(|(code, language, source)| {
        // Also finds a heading that is missing and a link that leads nowhere.
        if let Err(e) = Manual::translated(source, manual(), language) {
            panic!("docs/manual/{code}.md: {e}");
        }
        (*source, manual_in(code))
    });
    std::iter::once((SOURCE, manual())).chain(others)
}

/// A number without the sign between its thousands, which is a comma, a period
/// or a space.
fn whole(text: &str) -> String {
    let groups: Vec<&str> = text.split([',', '.', ' ']).collect();
    let digits = groups.iter().all(|g| g.bytes().all(|b| b.is_ascii_digit()));
    if digits && groups[0] != "0" && groups[1..].iter().all(|g| g.len() == 3) {
        groups.concat()
    } else {
        text.to_owned()
    }
}

/// The parts of a block that no language changes: its form, what is typed and
/// where its links lead.
fn frame(block: &Block) -> String {
    let form = match block {
        Block::Paragraph(_) => "paragraph".to_owned(),
        Block::Bullets(items) => format!("{} points", items.len()),
        Block::Steps(items) => format!("{} steps", items.len()),
        Block::Table { head, rows } => format!("table of {} by {}", rows.len(), head.len()),
        Block::Warning(_) => "warning".into(),
        Block::Code(text) => format!("{} lines of code", text.lines().count()),
    };
    let mut kept: Vec<String> = Vec::new();
    for span in block.runs().into_iter().flatten() {
        match span {
            Span::Code(text) => kept.push(format!("`{}`", whole(text))),
            Span::Link { target, .. } => kept.push(target.clone()),
            Span::Bold(_) => kept.push("**".into()),
            Span::Text(_) => {}
        }
    }
    // Another order of words is another order of names.
    kept.sort_unstable();
    format!("{form} with {}", kept.join(" "))
}

#[test]
fn a_translation_has_every_part_of_the_original() {
    let mut wrong = Vec::new();
    for (code, ..) in TRANSLATIONS {
        let other = manual_in(code);
        assert_ne!(other, manual(), "docs/manual/{code}.md");
        let (from, to) = (blocks(manual()), blocks(other));
        for ((place, original), (_, block)) in from.iter().zip(&to) {
            let (needs, has) = (frame(original), frame(block));
            if needs != has {
                wrong.push(format!("{code}, {place}: {has}, not {needs}"));
                // What follows is only moved.
                break;
            }
        }
        if from.len() != to.len() {
            wrong.push(format!("{code}: {} parts, not {}", to.len(), from.len()));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Nobody should read an old sentence about money because another language
/// was forgotten.
#[test]
fn the_translations_follow_the_original() {
    let follows = include_str!("../../../docs/manual/follows.txt");
    let known: BTreeSet<_> = follows.lines().collect();
    let changed = fingerprints()
        .into_iter()
        .filter(|(at, sum)| !known.contains(format!("{at} {sum}").as_str()));
    let changed: Vec<_> = changed.map(|(at, _)| at).collect();
    assert!(
        changed.is_empty(),
        "these parts of docs/MANUAL.md have changed. Translate them in docs/manual/, then run \
         `cargo run -p modelshot-guide --example follows`:\n{}",
        changed.join("\n")
    );
}

/// The application shows the first paragraph beside the option, before
/// anything is opened. It has to be short, plain and complete.
#[test]
fn every_section_starts_with_its_answer() {
    for (_, manual) in languages() {
        starts_with_the_answer(manual);
    }
}

fn starts_with_the_answer(manual: &Manual) {
    // Other languages need more letters.
    let most = if manual.language == &ENGLISH {
        220
    } else {
        300
    };
    for (_, section) in manual.sections() {
        let title = &section.title;
        let Some(Block::Paragraph(spans)) = section.blocks.first() else {
            panic!("{title:?} does not start with a paragraph");
        };
        assert!(
            matches!(spans.as_slice(), [Span::Text(_)]),
            "{title:?} starts with formatted text"
        );
        let length = section.summary().chars().count();
        assert!((30..=most).contains(&length), "{title:?} takes {length}");
        assert!(section.summary().ends_with('.'), "{title:?}");
    }
}

#[test]
fn the_text_uses_only_what_every_reader_can_show() {
    for (source, manual) in languages() {
        can_be_shown(source, manual);
    }
}

fn can_be_shown(source: &str, manual: &Manual) {
    let tag = manual.language.tag;
    for (n, line) in source.lines().enumerate() {
        let n = format!("{} of {tag}", n + 1);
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
    for (place, block) in blocks(manual) {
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
        ("how do I stop a check", "Check progress"),
        ("what is a replay", "Replay score"),
        ("could not be read or written", "A file does not open"),
        ("docker container", "Code execution"),
        ("import excel", "Import from a spreadsheet"),
        ("dark mode", "Theme"),
        ("font size", "Text size"),
        ("make letters bigger", "Text size"),
        ("rate limit 429", "Requests fail"),
        ("which model name do I type", "Model identifier"),
        ("delete a check", "All checks"),
        ("backup", "Back up or move your data"),
        ("write my own questions", "Your questions"),
        ("claude", "Provider"),
        ("p-value", "Interpreting score changes"),
        ("exit code", "Command line basics"),
        ("why did my score go down", "Replay score"),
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

/// Who names an option means that option, whatever other sections say.
#[test]
fn the_name_of_an_option_in_a_question_comes_first() {
    for (question, wanted) in [
        ("set API key", "API key"),
        ("how do I use New check", "New check"),
        ("set text size", "Text size"),
        ("system prompt setting", "System prompt"),
        ("open Export a report", "Export a report"),
        ("server address ollama", "Server address"),
    ] {
        let hits = manual().search(question);
        let first = hits.first().and_then(|hit| manual().section(hit.place));
        assert_eq!(first.unwrap().title, wanted, "{question}");
    }
    // A whole page in the field is no question. It ends, and soon.
    let page = &SOURCE[..SOURCE.floor_char_boundary(60_000)];
    let start = std::time::Instant::now();
    assert!(!manual().search(page).is_empty());
    assert!(start.elapsed().as_secs() < 5, "{:?}", start.elapsed());
}

/// The manual quotes what the application says between quotation marks. Who
/// copies such a message has to come to a section that explains it.
#[test]
fn a_copied_message_finds_the_section_that_quotes_it() {
    let mut quoted = BTreeSet::new();
    let mut lines = Vec::new();
    for (_, block) in blocks(manual()) {
        block.lines(&mut lines);
    }
    for line in &lines {
        // Every second part stands between two marks.
        let parts = line.split('"').skip(1).step_by(2);
        quoted.extend(parts.filter(|text| text.split_whitespace().count() > 4));
    }
    assert!(quoted.len() > 15, "{} messages", quoted.len());
    let mut missed = Vec::new();
    for message in quoted {
        let hits = manual().search(message);
        let first = hits.first().and_then(|hit| manual().section(hit.place));
        let first = first.expect(message);
        let mut lines = Vec::new();
        for block in &first.blocks {
            block.lines(&mut lines);
        }
        if !lines.iter().any(|line| line.contains(message)) {
            missed.push(format!("{message:?} finds {:?}", first.title));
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
        let name = format!("({}) [", section.address);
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

/// Every "?" of the application asks for an address in English, whatever the
/// language of the reader.
#[test]
fn a_translation_keeps_the_addresses() {
    static SPANISH: Language = Language {
        tag: "es",
        contents: "Índice",
        version: "Versión",
        of: "de",
        fillers: &["como", "de", "el", "la", "un"],
    };
    let original =
        Manual::read("# Manual\n\n## Take it\n\n### Seed\n\nA number.\n\n### Retries\n\nAgain.\n");
    let read = |text: &str| Manual::translated(text, &original, &SPANISH);
    let own = "# Guía\n\n## Hacer una captura\n\n### Semilla\n\nUn número.\n\n### Reintentos\n\nComo dice [la semilla](#seed), otra vez según el número de la opción.\n";
    let spanish = read(own).unwrap();
    let place = spanish.find("retries").unwrap();
    assert_eq!(spanish.section(place).unwrap().title, "Reintentos");
    assert!(spanish.find("take-it").is_some() && spanish.find("semilla").is_none());
    // Accents and small words do not matter, in either text.
    let hits = spanish.search("según el número de opcion");
    assert_eq!(hits.len(), 1);
    assert!(hits[0].whole && hits[0].place == place);
    let text = String::from_utf8_lossy(&pdf(&spanish, "1")).into_owned();
    assert!(text.contains("/Lang (es)") && text.contains("(retries) ["));

    let short = own.replace("### Reintentos\n\n", "");
    assert!(read(&short).unwrap_err().contains("1 sections"));
    assert_eq!(read("# Guía\n").unwrap_err(), "0 chapters instead of 1");
    let lost = own.replace("(#seed)", "(#semilla)");
    assert!(read(&lost).unwrap_err().contains("semilla"));
}

#[test]
fn the_contents_name_the_right_pages() {
    let pages = pdf::pages(manual());
    assert_eq!(pages.len(), manual().sections().count());
    assert!(pages.is_sorted(), "{pages:?}");
    assert!(*pages.last().unwrap() > manual().chapters.len());
}
