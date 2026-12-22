//! Draw example cards into a folder: `cargo run -p modelshot-card --example samples -- FOLDER`.
use Sign::*;
use modelshot_card::*;

fn cells(parts: &[(Sign, usize)]) -> Vec<Sign> {
    parts
        .iter()
        .flat_map(|(s, n)| std::iter::repeat_n(*s, *n))
        .collect()
}

fn main() {
    let folder = std::env::args().nth(1).expect("a folder");
    let row = |name: &str, columns: &[&[(Sign, usize)]]| Row {
        name: name.into(),
        cells: columns.iter().map(|c| cells(c)).collect(),
    };
    let clear = Card {
        names: vec!["qwen3:8b".into(), "qwen3.5:8b".into()],
        simulated: false,
        title: "Scored lower on the same 25 questions".into(),
        detail: "8 lost full credit, 1 gained it. Chance alone gives a split this uneven 3.9% of the time (p = 0.0391).".into(),
        columns: vec![Column { name: "Same questions in both runs".into(), score: "96% → 68%".into(), detail: "25 graded in both runs".into() }],
        change: Some(Change { text: "28 points".into(), way: Way::Lower, clear: true, range: Some((Range { change: -28., low: -48., high: -8. }, "95% interval: −48 to −8 points".into())) }),
        rows: vec![
            row("Programming", &[&[(Lower, 4), (Full, 1)]]),
            row("Math", &[&[(Lower, 2), (Full, 3)]]),
            row("Reasoning", &[&[(Lower, 1), (Higher, 1), (Full, 3)]]),
            row("Instructions", &[&[(Full, 5)]]),
            row("Context", &[&[(Lower, 1), (Full, 4)]]),
        ],
        legend: vec![(Lower, "8 lower".into()), (Higher, "1 higher".into()), (Full, "16 the same, full credit".into())],
        facts: vec!["25 new questions as well: 84% → 76%, not tested".into(), "Standard benchmark · 1 attempt per question · graded automatically".into(), "Ollama · temperature 0 · 512 tokens at most".into()],
        date: "2 Dec 2026 → 22 Dec 2026".into(),
        version: "0.3.0".into(),
    };
    let one = Card {
        names: vec!["anthropic/claude-sonnet-5-6".into()],
        simulated: true,
        title: "8 of 12 answers earned full credit".into(),
        detail: String::new(),
        columns: vec![
            Column {
                name: "Fixed questions".into(),
                score: "66.7%".into(),
                detail: "6 of 6 graded".into(),
            },
            Column {
                name: "New questions".into(),
                score: "66.7%".into(),
                detail: "6 of 6 graded".into(),
            },
        ],
        change: None,
        rows: vec![
            row("Programming", &[&[(Below, 1)], &[(Below, 1)]]),
            row("Math", &[&[(Full, 1)], &[(Full, 1)]]),
            row(
                "Reasoning",
                &[&[(Below, 1), (Full, 1)], &[(Format, 1), (Full, 1)]],
            ),
            row("Instructions", &[&[(Full, 1)], &[(Full, 1)]]),
            row("Context", &[&[(Full, 1)], &[(Open, 1)]]),
        ],
        legend: vec![
            (Full, "8 full credit".into()),
            (Below, "3 below full credit".into()),
            (Format, "1 right content, wrong format".into()),
            (Open, "1 no grade".into()),
        ],
        facts: vec![
            "Quick benchmark · 12 questions · 1 attempt each · graded automatically".into(),
        ],
        date: "22 Dec 2026".into(),
        version: "0.3.0".into(),
    };
    let unclear = Card {
        names: vec!["meta-llama/llama-4-maverick-17b-128e-instruct".into(), "qwen/qwen3.5-235b-a22b-thinking-2607".into()],
        simulated: false,
        title: "No clear difference on these 100 questions".into(),
        detail: "12 lost full credit, 17 gained it. Chance alone gives a split this uneven 46% of the time (p = 0.4583).".into(),
        columns: vec![Column { name: "Same questions in both runs".into(), score: "71% → 76%".into(), detail: "98 of 100 graded in both runs".into() }],
        change: Some(Change { text: "5 points".into(), way: Way::Higher, clear: false, range: Some((Range { change: 5., low: -6., high: 16. }, "95% interval: −6 to +16 points".into())) }),
        rows: vec![row("", &[&[(Lower, 12), (Higher, 17), (Full, 59), (Below, 10), (Open, 2)]])],
        legend: vec![(Lower, "12 lower".into()), (Higher, "17 higher".into()), (Full, "59 the same, full credit".into()), (Below, "10 the same, below full credit".into()), (Open, "2 without a grade".into())],
        facts: vec!["BBEH-Modelshot-30 v1.0 · 1 attempt per question · graded automatically".into(), "OpenRouter · temperature 0 · 2 settings differ: requested model, max output tokens".into()],
        date: "22 Dec 2026".into(),
        version: "0.3.0".into(),
    };
    for (name, card) in [("clear", clear), ("one", one), ("unclear", unclear)] {
        for (look, palette) in [("light", &LIGHT), ("dark", &DARK)] {
            let start = std::time::Instant::now();
            let picture = card.draw(palette, WIDTH);
            let drawn = start.elapsed();
            let file = picture.png().unwrap();
            println!(
                "{name}-{look} {}x{} {drawn:?} {:?} {} KB",
                picture.width,
                picture.height,
                start.elapsed(),
                file.len() / 1024
            );
            std::fs::write(format!("{folder}/{name}-{look}.png"), file).unwrap();
        }
    }
}
