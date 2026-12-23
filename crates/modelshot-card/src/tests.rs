use super::*;
use crate::{
    canvas::{Canvas, Said, Type},
    draw::{Fit, MARGIN, SMALL, WIDTH as WIDE, along, apart, arrange, paint, reach},
    font::{Weight, balanced, broken, fitted, width, wrapped},
};

const LONG: &str = "example-lab/very-long-model-family-name-with-many-parts-instruct-preview-2026-12-01-quantized-q4-k-m:extended";

fn cells(parts: &[(Sign, usize)]) -> Vec<Sign> {
    parts
        .iter()
        .flat_map(|(sign, n)| std::iter::repeat_n(*sign, *n))
        .collect()
}

fn row(name: &str, columns: &[&[(Sign, usize)]]) -> Row {
    Row {
        name: name.into(),
        cells: columns.iter().map(|parts| cells(parts)).collect(),
    }
}

fn column(name: &str, score: &str, detail: &str) -> Column {
    Column {
        name: name.into(),
        score: score.into(),
        detail: detail.into(),
    }
}

/// One snapshot with every sign that it can have.
fn single(names: &[&str], each: usize) -> Card {
    use Sign::*;
    let kinds = [
        "Programming",
        "Math",
        "Reasoning",
        "Instructions",
        "Context",
    ];
    Card {
        names: names.iter().map(|name| (*name).into()).collect(),
        simulated: true,
        title: "148 of 300 answers earned full credit".into(),
        detail: "5 more were right, but in the wrong format. 54 answers have no grade.".into(),
        columns: vec![
            column("Fixed questions", "64–100%", "100% on the 96 graded answers. The other 54 could be right or wrong."),
            column("New questions", "66.7%", "150 answers graded"),
        ],
        change: None,
        rows: kinds
            .iter()
            .map(|name| row(name, &[&[(Full, each), (Below, 1), (Open, 1)], &[(Full, each), (Format, 1)]]))
            .collect(),
        legend: vec![
            (Full, "148 full credit".into()),
            (Format, "5 right content, wrong format".into()),
            (Below, "93 below full credit".into()),
            (Open, "54 without a grade".into()),
        ],
        facts: vec![
            "Modelshot Thorough benchmark · level 3 · 100 questions · 3 attempts each · graded automatically and by an AI judge · partial credit counts".into(),
            "OpenRouter (3 hosts) · temperature 0.7 · top-p 0.95 · reasoning high · output limit 32 768 tokens · own system prompt".into(),
            "Reported model version: example-lab/very-long-model-f…1-quantized-q4-k-m:extended".into(),
        ],
        date: "graded 22 Dec 2026, 16:40 UTC".into(),
        version: "0.3.0".into(),
    }
}

/// A comparison, with the names of the kinds or without them.
fn pair(names: &[&str], way: Way, own: bool, each: usize) -> Card {
    use Sign::*;
    let signs = [(Lower, 2), (Higher, 1), (Full, each), (Below, 1), (Open, 1)];
    Card {
        names: names.iter().map(|name| (*name).into()).collect(),
        simulated: false,
        title: "No clear difference on the same 100 questions".into(),
        detail: "12 lost full credit, 17 gained it. Chance alone gives a split this uneven 46% of the time (p = 0.4583).".into(),
        columns: vec![column("Average score", "71.4% → 99.9%", "98 of 100 questions graded alike in both runs")],
        change: Some(Change {
            text: if way == Way::Same { "No change".into() } else { "28.5 points".into() },
            way,
            clear: way == Way::Lower,
            range: Some((
                Range { change: -28.5, low: -48., high: -8.1 },
                "95% interval: −48 to −8.1 points".into(),
            )),
        }),
        rows: if own {
            vec![row("", &[&signs])]
        } else {
            ["Programming", "Math", "Reasoning", "Instructions", "Context"]
                .iter()
                .map(|name| row(name, &[&signs]))
                .collect()
        },
        legend: vec![
            (Lower, "12 scored lower".into()),
            (Higher, "17 scored higher".into()),
            (Full, "70 unchanged, full credit".into()),
            (Below, "8 unchanged, below full credit".into()),
            (Open, "2 left out, not graded alike".into()),
        ],
        facts: vec![
            "Right answers in the wrong format: 5 → 17 on the same questions".into(),
            "Also asked: 100 new questions in each run, 84% → 76%, not tested. Right in the wrong format: 3 → 12".into(),
            "Before: Ollama · temperature 0".into(),
            "After: LM Studio · temperature 0".into(),
            "Reported model version: f38aa0c53da5 → 17052f91a42e · quantization MXFP4 → Q4_K_M".into(),
        ],
        date: "2 Dec 2026, 09:05 → 22 Dec 2026, 16:40 UTC".into(),
        version: "0.3.0".into(),
    }
}

fn all() -> Vec<(String, Card)> {
    let mut cards = Vec::new();
    for (what, names) in [
        ("short", &["qwen3:8b"][..]),
        ("two", &["qwen3:8b", "qwen3.5:8b"]),
        ("long", &[LONG]),
        ("two long", &[LONG, LONG]),
        ("one long", &["qwen3:8b", LONG]),
    ] {
        for each in [1, 9, 30, 150] {
            // One snapshot has one model.
            let mut card = single(&names[names.len() - 1..], each);
            cards.push((format!("{what}, one of {each}"), card.clone()));
            card.simulated = false;
            card.columns.truncate(1);
            card.rows.iter_mut().for_each(|row| row.cells.truncate(1));
            cards.push((format!("{what}, one column of {each}"), card));
            for (own, ways) in [
                (false, &[Way::Lower, Way::Same][..]),
                (true, &[Way::Higher]),
            ] {
                for &way in ways {
                    let mut card = pair(names, way, own, each);
                    cards.push((
                        format!("{what}, pair of {each}, {way:?}, {own}"),
                        card.clone(),
                    ));
                    card.simulated = true;
                    card.date = "graded 21 Dec 2026, 09:05 → graded 22 Dec 2026, 16:40 UTC".into();
                    card.version = "0.3.0 → 0.3.1".into();
                    card.detail.clear();
                    card.change = None;
                    card.facts.truncate(1);
                    cards.push((format!("{what}, bare pair of {each}, {own}"), card));
                }
            }
        }
    }
    cards
}

#[test]
fn every_text_has_room_of_its_own_and_is_large_enough() {
    for (what, card) in all() {
        let (page, (wide, tall)) = arrange(&card, &LIGHT);
        assert_eq!(page.unknown, 0, "{what} has letters without a drawing");
        let said: &[Said] = &page.said;
        for (i, text) in said.iter().enumerate() {
            let area = text.area;
            assert!(
                area.x0 >= MARGIN - 1. && area.x1 <= wide - MARGIN + 1.,
                "{what}: {:?} leaves the page at {area:?}",
                text.text
            );
            assert!(area.y0 >= 0. && area.y1 <= tall, "{what}: {:?}", text.text);
            assert!(
                text.size >= SMALL - 0.01,
                "{what}: {:?} is small",
                text.text
            );
            for other in &said[..i] {
                let common = area.intersect(other.area);
                assert!(
                    common.width() < 2. || common.height() < 2.,
                    "{what}: {:?} lies on {:?}",
                    text.text,
                    other.text
                );
            }
        }
        // Networks cut a picture that is much taller than wide.
        assert!(tall < wide * 1.6, "{what} is {tall} tall");
    }
}

#[test]
fn what_makes_a_result_honest_is_always_drawn() {
    for (what, card) in all() {
        let (page, _) = arrange(&card, &DARK);
        let drawn: Vec<&str> = page.said.iter().map(|said| said.text.as_str()).collect();
        let drawn = drawn.join(" ");
        let words = |text: &str| -> Vec<String> { text.split(' ').map(Into::into).collect() };
        let mut wanted = words(&card.title);
        wanted.extend(words(&card.detail));
        for column in &card.columns {
            wanted.extend(words(&column.detail));
            wanted.push(column.score.clone());
        }
        for (_, meaning) in &card.legend {
            wanted.push(meaning.clone());
        }
        card.facts
            .iter()
            .for_each(|fact| wanted.extend(words(fact)));
        if let Some(change) = &card.change {
            wanted.push(change.text.clone());
            wanted.extend(change.range.iter().flat_map(|(_, text)| words(text)));
        }
        wanted.extend([
            card.date.clone(),
            card.version.clone(),
            "modelshot.dev".into(),
        ]);
        for word in wanted {
            assert!(drawn.contains(&word), "{what} does not say {word:?}");
        }
        assert_eq!(drawn.contains("SIMULATED, NO REAL MODEL"), card.simulated);
    }
}

#[test]
fn each_answer_has_a_square_inside_its_lane() {
    for lane in [400., 480., 900.] {
        for (rows, most) in [
            (5, 1),
            (5, 10),
            (5, 40),
            (5, 100),
            (1, 1),
            (1, 60),
            (1, 500),
        ] {
            let fit = Fit::new(lane, most, rows);
            let mut taken = Vec::new();
            for n in 0..most {
                let slot = fit.slot((0., 0.), n);
                assert!(
                    slot.x0 >= 0. && slot.x1 <= lane + 0.01,
                    "{n} of {most} in {lane}"
                );
                assert!(
                    slot.y1 <= fit.height(most) + 0.01,
                    "{n} of {most} in {lane}"
                );
                assert!(slot.width() >= 9., "{most} in {lane}");
                taken.push((slot.x0 as i64, slot.y0 as i64));
            }
            taken.sort_unstable();
            taken.dedup();
            assert_eq!(taken.len(), most, "two answers share a square");
        }
    }
}

#[test]
fn the_scale_has_zero_in_the_middle_and_never_zooms_in() {
    let range = |change, low, high| Range { change, low, high };
    assert_eq!(reach(range(0.2, -0.1, 0.5)), 25.);
    assert_eq!(reach(range(-10., -25., 5.)), 25.);
    assert_eq!(reach(range(-10., -26., 5.)), 50.);
    assert_eq!(reach(range(60., 10., 100.)), 100.);
    let ends = (10., 210.);
    assert_eq!(along(0., 50., ends), 110.);
    assert_eq!(along(-50., 50., ends), 10.);
    assert_eq!(along(25., 50., ends), 160.);
}

#[test]
fn a_long_name_loses_its_middle_and_a_long_line_no_word() {
    let short = fitted(LONG, Weight::Semibold, 38., 500.);
    assert!(short.starts_with("example-lab/") && short.ends_with("extended"));
    assert!(short.contains('…') && width(&short, Weight::Semibold, 38.) <= 500.);
    assert_eq!(fitted("qwen3:8b", Weight::Semibold, 38., 500.), "qwen3:8b");
    let text = "Chance alone gives a split this uneven 46% of the time, which is why no direction is clear here.";
    for room in [300., 520., 900.] {
        let lines = balanced(text, Weight::Regular, 32., room);
        assert_eq!(lines.join(" "), text);
        assert_eq!(lines.len(), wrapped(text, Weight::Regular, 32., room).len());
        for line in &lines {
            assert!(width(line, Weight::Regular, 32.) <= room, "{line}");
        }
    }
}

#[test]
fn a_word_that_fits_is_never_cut_to_make_lines_of_one_length() {
    let name = "example-lab/very-long-model-family-name";
    let text = format!("Answers of {name} by hand");
    let room = width(name, Weight::Regular, 32.) + 5.;
    let lines = balanced(&text, Weight::Regular, 32., room);
    assert!(lines.iter().any(|line| line == name), "{lines:?}");
}

#[test]
fn a_name_is_whole_in_up_to_three_lines_and_two_names_never_look_the_same() {
    let style = Type {
        weight: Weight::Semibold,
        size: 38.,
        ink: 0,
    };
    let lines = broken(LONG, style.weight, style.size, 1000.);
    assert!(lines.len() == 3 && lines.concat() == LONG, "{lines:?}");
    for line in &lines {
        assert!(width(line, style.weight, style.size) <= 1000., "{line}");
    }
    assert_eq!(broken("", style.weight, style.size, 1000.), [""]);

    // Without a sign to break after, a line is as long as it can be, or it
    // ends after a dot. Nothing of the name is lost.
    let dotted = |middle: &str| format!("my.{middle}.{}7b", "finetune.of.a.model.".repeat(3));
    let digest = format!("sha256-{}", "0f1e2d3c".repeat(8));
    for name in [dotted("v1"), dotted("v2"), digest] {
        let lines = broken(&name, style.weight, style.size, 900.);
        assert_eq!(lines.concat(), name);
        assert!(lines.len() > 1, "{lines:?}");
        for line in &lines {
            assert!(width(line, style.weight, style.size) <= 900., "{line}");
        }
    }
    assert!(broken(&dotted("v1"), style.weight, style.size, 900.)[0].ends_with('.'));

    let endless = "part-".repeat(80);
    let names = |middle: &str| format!("lab/{endless}{middle}{endless}end");
    let plain = "x".repeat(300);
    for (a, b) in [
        (names("q4-"), names("q8-")),
        (names(""), names("q8-")),
        (format!("{plain}a{plain}"), format!("{plain}b{plain}")),
        (plain.clone(), format!("{plain}x")),
    ] {
        let both = apart([&a, &b], style, [600., 900.]);
        assert!(both[0].concat() != both[1].concat(), "{both:?}");
        for (lines, room) in both.iter().zip([600., 900.]) {
            assert!(lines.len() <= 3);
            for line in lines {
                assert!(width(line, style.weight, style.size) <= room, "{line}");
            }
        }
    }
}

/// The contrast ratio of WCAG 2.
fn contrast(a: Ink, b: Ink) -> f64 {
    let light = |ink: Ink| {
        let [_, r, g, b] = ink.to_be_bytes();
        let linear = |value: u8| match f64::from(value) / 255. {
            x if x <= 0.04045 => x / 12.92,
            x => ((x + 0.055) / 1.055).powf(2.4),
        };
        0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
    };
    let (a, b) = (light(a), light(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[test]
fn every_word_and_sign_can_be_told_from_what_is_behind_it() {
    for c in [&LIGHT, &DARK] {
        for (what, card) in all().iter().step_by(7) {
            for said in arrange(card, c).0.said {
                let tag = said.text.starts_with("SIMULATED");
                let behind = if tag { c.warn_soft } else { c.page };
                let ratio = contrast(said.ink, behind);
                assert!(ratio >= 4.5, "{what}: {:?} at {ratio:.1}", said.text);
            }
        }
        // The shape on a square carries its meaning, so it needs as much.
        for (ink, behind) in [
            (c.on_mark, c.bad_mark),
            (c.on_mark, c.good_mark),
            (c.good, c.good_soft),
            (c.bad, c.bad_soft),
            (c.warn, c.warn_soft),
            (c.bad_mark, c.page),
            (c.good_mark, c.page),
            (c.warn_mark, c.page),
        ] {
            let ratio = contrast(ink, behind);
            assert!(ratio >= 3., "{ink:06X} on {behind:06X} at {ratio:.1}");
        }
    }
}

#[test]
fn a_right_answer_in_the_wrong_format_is_marked_with_lines_of_text() {
    let mut page = Canvas::default();
    let area = vello_cpu::kurbo::Rect::new(0., 0., 60., 60.);
    paint(&mut page, Sign::Format, area, &LIGHT);
    let (width, _, pixels) = page.paint((60., 60.), 1., LIGHT.page);
    let drawn = |y: usize| {
        let at = (y * usize::from(width) + 24) * 4;
        let ink = Ink::from_be_bytes([0, pixels[at], pixels[at + 1], pixels[at + 2]]);
        contrast(ink, LIGHT.warn_soft) > 2.
    };
    // Two would be the sign for equal, which the answer map does not have.
    let lines = (5..55).filter(|y| drawn(*y) && !drawn(y - 1)).count();
    assert_eq!(lines, 3);
}

#[test]
fn a_small_picture_has_the_shape_of_the_shared_one() {
    let card = pair(&["a", "b"], Way::Lower, false, 9);
    let (wide, tall) = card.size();
    let large = card.draw(&LIGHT, WIDTH);
    let small = card.draw(&LIGHT, 240);
    assert_eq!((large.width, small.width), (1920, 240));
    assert_eq!(f64::from(wide), WIDE);
    let ratio = f64::from(tall) / WIDE;
    for picture in [&large, &small] {
        let expected = picture.width as f64 * ratio;
        assert!((picture.height as f64 - expected).abs() <= 1.);
        assert_eq!(picture.pixels.len(), picture.width * picture.height * 4);
        assert!(
            picture
                .pixels
                .as_chunks::<4>()
                .0
                .iter()
                .all(|p| p[3] == 255)
        );
        // The page reaches every corner.
        assert_eq!(picture.pixels[..3], [255, 255, 255]);
    }
}

#[test]
fn a_file_holds_the_pixels_and_nothing_else() {
    let picture = single(&["qwen3:8b"], 2).draw(&DARK, 300);
    let file = picture.png().unwrap();
    let mut kinds = Vec::new();
    let mut rest = &file[8..];
    while let [a, b, c, d, kind @ ..] = rest {
        kinds.push(String::from_utf8(kind[..4].into()).unwrap());
        rest = &rest[12 + u32::from_be_bytes([*a, *b, *c, *d]) as usize..];
    }
    kinds.dedup();
    let known = ["IHDR", "sRGB", "gAMA", "cHRM", "IDAT", "IEND"];
    assert!(
        kinds.iter().all(|kind| known.contains(&kind.as_str())),
        "{kinds:?}"
    );
    let mut reader = png::Decoder::new(std::io::Cursor::new(&file))
        .read_info()
        .unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    assert_eq!(
        (info.width as usize, info.height as usize),
        (picture.width, picture.height)
    );
    let drawn: Vec<u8> = picture
        .pixels
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|p| [p[0], p[1], p[2]])
        .collect();
    assert!(pixels == drawn, "the file shows something else");
}

#[test]
fn a_letter_without_a_drawing_is_known_before_it_is_drawn() {
    assert!("aZ9é→–−·…жΩ".chars().all(known));
    assert!(!known('中') && !known('🌍'));
}
