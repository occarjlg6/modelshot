use super::*;
use modelshot_card::Sign as Mark;
use modelshot_core::{
    bench::{Family, Pack, Preset, Rubric, Settings, Task},
    study::{self, Observation, Response, Review, Status, Verdict},
};

/// A run in which each answer is chosen by the number of its question.
fn answered(name: &str, plan: Plan, answer: impl Fn(usize, &Task) -> Option<String>) -> Record {
    with(Model::new(Provider::Ollama, name.into()), plan, answer)
}

fn with(model: Model, plan: Plan, answer: impl Fn(usize, &Task) -> Option<String>) -> Record {
    let mut rows = Vec::new();
    for (i, task) in plan.tasks.iter().enumerate() {
        for attempt in 1..=plan.repeats {
            let response = match answer(i, task) {
                Some(text) => Response::answer(text),
                None => Response::unavailable(Status::Timeout),
            };
            rows.push(Observation::new(task, attempt, response, None).unwrap());
        }
    }
    Record::new(model, plan, None, rows).unwrap()
}

fn right(_: usize, task: &Task) -> Option<String> {
    Some(task.reference.clone())
}

/// Wrong for the first `n` repeated questions.
fn wrong(n: usize) -> impl Fn(usize, &Task) -> Option<String> {
    move |i, task| match i < n && task.track == Track::Replay {
        true => Some("no idea".into()),
        false => Some(task.reference.clone()),
    }
}

fn plan(preset: Preset, repeats: u8) -> Plan {
    let settings = Settings {
        preset,
        ..Default::default()
    };
    Plan::new(settings, 3, repeats).unwrap()
}

fn pack(name: &str, families: usize, rubric: Rubric) -> Pack {
    let variant = |i: usize, n: usize| modelshot_core::bench::Example {
        prompt: format!("The private question number {i}, version {n}?"),
        reference: match rubric {
            Rubric::JsonFields => r#"{"a":1,"b":2}"#.into(),
            _ => format!("private answer {i}"),
        },
        rationale: "Because.".into(),
    };
    let family = |i: usize| Family {
        category: "secret-plans".into(),
        skill: "counting".into(),
        difficulty: 1,
        rubric: rubric.clone(),
        variants: (0..3).map(|n| variant(i, n)).collect(),
    };
    Pack {
        name: name.into(),
        version: "7".into(),
        families: (0..families).map(family).collect(),
        manifest: None,
    }
}

fn own(pack: Pack) -> Plan {
    let settings = Settings {
        pack: Some(pack),
        ..Default::default()
    };
    Plan::new(settings, 5, 1).unwrap()
}

fn count(card: &Card, sign: Mark) -> usize {
    let cells = card.rows.iter().flat_map(|row| row.cells.iter().flatten());
    cells.filter(|s| **s == sign).count()
}

#[test]
fn one_snapshot_says_how_many_answers_were_right_and_how_it_was_measured() {
    let record = answered("qwen3:8b", plan(Preset::Quick, 1), wrong(2));
    let card = picture(None, &record, true).unwrap();
    assert_eq!(card.title, "10 of 12 answers earned full credit");
    assert_eq!(card.names, ["qwen3:8b"]);
    assert!(!card.simulated && card.detail.is_empty() && card.change.is_none());
    let scores: Vec<_> = card
        .columns
        .iter()
        .map(|c| (&*c.name, &*c.score, &*c.detail))
        .collect();
    assert_eq!(
        scores,
        [
            ("Fixed questions", "66.7%", "6 answers graded"),
            ("New questions", "100%", "6 answers graded"),
        ]
    );
    assert_eq!(
        (count(&card, Mark::Full), count(&card, Mark::Below)),
        (10, 2)
    );
    assert_eq!(
        card.facts,
        [
            "Modelshot Quick benchmark · 12 questions · 1 attempt each · graded automatically",
            "Ollama · default temperature · up to 512 tokens",
        ]
    );
    let words = text(&card);
    assert!(words.starts_with("qwen3:8b\n10 of 12 answers earned full credit.\n\n- Fixed"));
    assert!(
        words.contains("- Answers: 10 full credit, 2 below full credit\n"),
        "{words}"
    );
}

#[test]
fn a_missing_answer_makes_the_score_a_range_and_not_a_number() {
    let gone = |i: usize, task: &Task| (i != 0).then(|| task.reference.clone());
    let record = answered("a", plan(Preset::Quick, 1), gone);
    let card = picture(None, &record, true).unwrap();
    assert_eq!(card.title, "11 of 12 answers earned full credit");
    assert_eq!(card.detail, "1 answer has no grade.");
    assert_eq!(card.columns[0].score, "83.3–100%");
    assert_eq!(
        card.columns[0].detail,
        "The 5 graded answers average 100%. The other 1 could be right or wrong."
    );
    assert_eq!(count(&card, Mark::Open), 1);

    let half = |_: usize, task: &Task| (task.track == Track::Fresh).then(|| task.reference.clone());
    let card = picture(None, &answered("a", plan(Preset::Quick, 1), half), true).unwrap();
    assert_eq!(card.columns[0].score, "No score");
    assert_eq!(card.columns[1].score, "100%");

    let none = answered("a", plan(Preset::Quick, 1), |_, _| None);
    assert_eq!(picture(None, &none, true), Err(Refusal::NoScore));
}

#[test]
fn a_simulation_is_never_shown_as_a_model() {
    let (a, b) = crate::example(42).unwrap();
    for card in [picture(None, &a, true), picture(Some(&a), &b, true)] {
        let card = card.unwrap();
        assert!(card.simulated);
        assert!(
            card.names
                .iter()
                .all(|name| name.starts_with("Simulation: "))
        );
        assert!(text(&card).contains("SIMULATED, no real model"));
        assert!(!text(&card).contains("temperature"));
    }
}

#[test]
fn a_comparison_calls_a_change_clear_only_when_the_exact_test_does() {
    let first = answered("a", plan(Preset::Standard, 1), right);
    let again = |n| answered("b", first.run().plan.recheck(9).unwrap(), wrong(n));
    for (n, title, clear) in [
        (0, "Same score on the same 25 questions", false),
        // An interval can leave out zero while the exact test is not sure.
        (4, "No clear difference on the same 25 questions", false),
        (5, "No clear difference on the same 25 questions", false),
        (6, "Scored lower on the same 25 questions", true),
    ] {
        let card = picture(Some(&first), &again(n), true).unwrap();
        assert_eq!(card.title, title, "{n}");
        let change = card.change.as_ref().unwrap();
        assert_eq!(change.clear, clear, "{n}");
        assert_eq!(change.way, if n == 0 { Way::Same } else { Way::Lower });
        assert_eq!(count(&card, Mark::Lower), n);
        assert_eq!(card.columns.len(), 1);
        assert_eq!(card.columns[0].detail, "25 questions in both runs");
        // Without any difference there is no interval to draw.
        assert_eq!(change.range.is_some(), n > 0);
        if let Some((range, said)) = &change.range {
            assert!((range.change + 4. * n as f64).abs() < 1e-9, "{n}");
            assert!(said.starts_with("95% interval: "), "{said}");
        }
    }
    let card = picture(
        Some(&again(6)),
        &answered("c", first.run().plan.recheck(8).unwrap(), right),
        true,
    )
    .unwrap();
    assert_eq!(card.title, "Scored higher on the same 25 questions");
    assert_eq!(card.columns[0].score, "76% → 100%");
    assert_eq!(card.change.unwrap().text, "24 points");
    assert_eq!(card.names, ["b", "c"]);
    assert_eq!(
        card.facts[0],
        "Also asked: 25 new questions in each run, 100% → 100%, not tested"
    );
}

#[test]
fn several_attempts_and_few_questions_have_no_verdict() {
    let first = answered("a", plan(Preset::Quick, 3), right);
    let second = answered("a", first.run().plan.recheck(9).unwrap(), wrong(6));
    let card = picture(Some(&first), &second, true).unwrap();
    assert_eq!(card.title, "Change on the same 6 questions, not tested");
    assert_eq!(
        card.detail,
        "6 scored lower and none higher. The exact test needs one attempt per question, and here are 3."
    );
    assert!(!card.change.unwrap().clear);
    assert_eq!(card.names, ["a"]);
}

#[test]
fn what_was_not_graded_alike_is_left_out_and_said() {
    let first = answered("a", plan(Preset::Quick, 1), right);
    let gone = |i: usize, task: &Task| (i > 1).then(|| task.reference.clone());
    let second = answered("a", first.run().plan.recheck(9).unwrap(), gone);
    let card = picture(Some(&first), &second, true).unwrap();
    assert_eq!(card.title, "Same score on the same 4 questions");
    assert_eq!(
        card.columns[0].detail,
        "4 of 6 questions graded alike in both runs"
    );
    assert_eq!((count(&card, Mark::Open), count(&card, Mark::Full)), (2, 4));
    assert!(
        card.legend
            .contains(&(Mark::Open, "2 left out, not graded alike".into()))
    );

    // The same grade from a person cannot be told from a change of the model.
    let id = &first.run().plan.tasks[0].id;
    let review = Review {
        reviewer: "Ana".into(),
        verdict: Verdict {
            marks: vec![study::Mark {
                pass: true,
                evidence: "right".into(),
            }],
        },
        recorded_ms: 1,
        judge: None,
    };
    let reviewed = first.review(id, 1, review).unwrap();
    let third = answered("a", first.run().plan.recheck(9).unwrap(), right);
    let card = picture(Some(&reviewed), &third, true).unwrap();
    assert_eq!(count(&card, Mark::Open), 1);
    assert!(
        card.facts
            .iter()
            .any(|f| f.ends_with("graded automatically and by a person"))
    );
}

#[test]
fn what_cannot_be_compared_is_refused_with_a_reason() {
    let first = answered("a", plan(Preset::Quick, 1), right);
    assert_eq!(picture(Some(&first), &first, true), Err(Refusal::Same));
    let other = answered("a", plan(Preset::Standard, 1), right);
    let refused = picture(Some(&first), &other, true).unwrap_err();
    assert!(matches!(refused, Refusal::Incompatible(_)));
    assert!(
        refused
            .to_string()
            .starts_with("these snapshots cannot be compared")
    );
    let gone = |_: usize, task: &Task| (task.track == Track::Fresh).then(|| task.reference.clone());
    let second = answered("a", first.run().plan.recheck(9).unwrap(), gone);
    assert_eq!(picture(Some(&first), &second, true), Err(Refusal::NoPairs));
}

#[test]
fn a_benchmark_of_somebody_is_named_only_on_request_or_when_it_is_published() {
    let mine = pack("Plans-for-the-merger", 6, Rubric::Exact);
    let record = answered("a", own(mine), right);
    assert!(named(&record.run().plan) && !published(&record.run().plan));
    let hidden = picture(None, &record, false).unwrap();
    assert!(hidden.facts[0].starts_with("A private benchmark · "));
    for card in [&hidden, &picture(None, &record, true).unwrap()] {
        // Its kinds of questions could say what it is about.
        assert!(card.rows.len() == 1 && card.rows[0].name.is_empty());
        assert!(!text(card).to_lowercase().contains("secret"));
        let names: Vec<_> = card.columns.iter().map(|c| &*c.name).collect();
        assert_eq!(names, ["Fixed questions", "New questions"]);
    }
    assert!(!text(&hidden).contains("merger"));
    assert!(text(&picture(None, &record, true).unwrap()).contains("Plans-for-the-merger"));

    // Every benchmark that was written here names an author and terms.
    let written = crate::draft::Draft::example().pack().unwrap();
    assert!(written.manifest.is_some() && !published(&own(written)));
    // The terms of this one let others share it. A changed copy is somebody's
    // own again.
    let example = crate::library::example().unwrap();
    let known = answered("a", own(example.clone()), right);
    assert!(published(&known.run().plan));
    let changed = crate::draft::Draft::edit(example).pack().unwrap();
    assert!(!published(&own(changed)));
    let card = picture(None, &known, true).unwrap();
    let said = &card.facts[0];
    assert!(said.starts_with("BBEH-Modelshot-30 v1 · "), "{said}");
    // Its questions stay the same, so there is one score.
    let names: Vec<_> = card.columns.iter().map(|c| &*c.name).collect();
    assert_eq!(names, ["Average score"]);
    let built_in = plan(Preset::Quick, 1);
    assert!(published(&built_in) && !named(&built_in));
}

#[test]
fn partial_credit_is_said_and_no_direction_is_called_clear() {
    let plan = own(pack("Fields", 12, Rubric::JsonFields));
    let first = answered("a", plan.clone(), |_, _| Some(r#"{"a":1,"b":0}"#.into()));
    let card = picture(None, &first, true).unwrap();
    assert_eq!(card.title, "None of 24 answers earned full credit");
    assert!(
        card.facts[0].ends_with("partial credit counts"),
        "{:?}",
        card.facts
    );
    let second = answered("a", plan, |i, _| {
        let half = r#"{"a":1,"b":0}"#;
        Some(if i < 6 { "{}" } else { half }.into())
    });
    let card = picture(Some(&first), &second, true).unwrap();
    assert_eq!(card.title, "No clear difference on the same 12 questions");
    assert_eq!(
        card.detail,
        "6 scored lower and none higher, but none crossed full credit, which is what the exact test counts."
    );
    assert!(!card.change.unwrap().clear);
}

/// Everything that a record knows and a picture must not say.
#[test]
fn a_picture_says_only_what_is_on_the_list() {
    let mut model = Model::new(Provider::Openrouter, "example-lab/model".into());
    model.system_prompt = Some("You are the secret assistant of Ana.".into());
    model.temperature = Some(0.25);
    model.top_p = Some(0.5);
    model.reasoning_effort = Some("high".into());
    model.max_output_tokens = Some(12_345);
    model.stop_at_usd = Some("7.77".parse().unwrap());
    let plan = own(pack("Private-name", 6, Rubric::Exact));
    let build = |plan: Plan| {
        let row = |task: &Task| {
            let mut response = Response::answer(task.reference.clone());
            response.serving_provider = Some("Example Host".into());
            response.request_id = Some("request-1".into());
            Observation::new(task, 1, response, None).unwrap()
        };
        let rows = plan.tasks.iter().map(row).collect();
        Record::new(model.clone(), plan, None, rows).unwrap()
    };
    let first = build(plan.clone());
    std::thread::sleep(std::time::Duration::from_millis(2));
    let second = build(plan.recheck(9).unwrap());
    for card in [
        picture(None, &first, false),
        picture(Some(&first), &second, false),
    ] {
        let card = card.unwrap();
        let setup = "OpenRouter (Example Host) · temperature 0.25 · top-p 0.5 · reasoning high · up to 12 345 tokens · own system prompt";
        let said = text(&card)
            .replace('\u{202f}', " ")
            .replace('\u{a0}', " ")
            .replace("12,345", "12 345");
        assert!(said.contains(setup), "{said}");
        let whole = format!("{card:?} {said}").to_lowercase();
        for secret in [
            "private question",
            "private answer",
            "private-name",
            "secret",
            "ana",
            "7.77",
            "request-1",
            "because",
            "counting",
            first.id(),
            second.id(),
        ] {
            assert!(!whole.contains(secret), "{secret:?} is in {whole}");
        }
    }
}

#[test]
fn a_model_that_is_named_by_its_file_keeps_its_folders_private() {
    for (requested, shown) in [
        ("qwen/qwen3.5-235b", "qwen/qwen3.5-235b"),
        ("qwen3:8b", "qwen3:8b"),
        ("/home/ana/models/llama.gguf", "llama.gguf"),
        ("~/models/llama", "llama"),
        ("./llama.gguf", "llama.gguf"),
        (r"C:\Users\Ana\models\llama.gguf", "llama.gguf"),
        ("C:/Users/Ana/llama.gguf", "llama.gguf"),
        ("work/ana/llama.GGUF", "llama.GGUF"),
        ("file:///home/ana/llama", "llama"),
        ("hf.co/lab/model:Q4_K_M", "hf.co/lab/model:Q4_K_M"),
        ("a\u{202e}b\u{200b}c  d", "abc d"),
        ("通义 qwen", "… qwen"),
        ("模型", "Unnamed model"),
    ] {
        let named = model(&Model::new(Provider::Ollama, requested.into()));
        assert_eq!(named, shown, "{requested}");
    }
}

#[test]
fn a_number_never_says_more_than_was_measured() {
    for (share, shown) in [
        (0., "0%"),
        (0.0001, "0.1%"),
        (1. / 3., "33.3%"),
        (0.5, "50%"),
        (0.9999, "99.9%"),
        (1., "100%"),
    ] {
        assert_eq!(percent(share), shown);
    }
    assert_eq!(points(0.01), "1 point");
    assert_eq!(points(0.0001), "0.1 points");
    assert_eq!(
        (&*signed(-0.485), &*signed(0.), &*signed(0.081)),
        ("−48.5", "0", "+8.1")
    );
    assert_eq!(day(1_797_958_800_000), "22 Dec 2026");
    assert_eq!(day(0), "1 Jan 1970");
}

#[test]
fn every_letter_of_a_picture_can_be_drawn() {
    let first = answered("a", plan(Preset::Standard, 1), right);
    let second = answered("b", first.run().plan.recheck(9).unwrap(), wrong(6));
    for card in [
        picture(None, &first, true),
        picture(Some(&first), &second, true),
    ] {
        let said = text(&card.unwrap());
        let odd: Vec<char> = said
            .chars()
            .filter(|c| *c != '\n' && !card::known(*c))
            .collect();
        assert!(odd.is_empty(), "{odd:?} in {said}");
    }
}
