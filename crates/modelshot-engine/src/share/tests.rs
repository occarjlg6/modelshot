use super::*;
use modelshot_card::Sign as Mark;
use modelshot_core::{
    bench::{Family, Pack, Preset, Rubric, Settings, Task},
    study::{self, JudgeEvidence, Observation, Response, Review, Status, Verdict, judge_prompt},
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
            "Ollama · default temperature · output limit 4,096 tokens",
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
        "100% on the 5 graded answers. The other one could be right or wrong."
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
    let (a, b) = crate::simulated(42).unwrap();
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
        "6 questions scored lower and none higher. The exact test needs one attempt per question, and here are 3."
    );
    // One square is one answer, so the legend does not count the same thing.
    assert_eq!(
        card.legend,
        [(Mark::Lower, "18 answers scored lower".into())]
    );
    assert!(!card.change.unwrap().clear);
    assert_eq!(card.names, ["a"]);

    // What one question gains, another one can lose.
    let miss = |lost: usize| {
        move |i: usize, task: &Task| match i == lost {
            true => Some("no idea".into()),
            false => Some(task.reference.clone()),
        }
    };
    let first = answered("a", plan(Preset::Quick, 3), miss(0));
    let second = answered("a", first.run().plan.recheck(9).unwrap(), miss(1));
    let card = picture(Some(&first), &second, true).unwrap();
    assert_eq!(
        card.title,
        "Same average on the same 6 questions, not tested"
    );
    assert!(
        card.detail
            .starts_with("1 question scored lower and 1 higher.")
    );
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
    let reviewed = reviewed(&first, 0, "Ana");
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
fn an_incomplete_score_is_the_same_in_every_sentence_that_has_it() {
    // One question of each kind loses two of its three answers, and the third
    // is wrong for one of them.
    let plan = plan(Preset::Quick, 3);
    let mut rows = Vec::new();
    for (i, task) in plan.tasks.iter().enumerate() {
        for attempt in 1..=3 {
            let response = match (task.id == plan.tasks[0].id, attempt) {
                (true, 1) => Response::answer("no idea".into()),
                (true, _) => Response::unavailable(Status::Timeout),
                _ if i == 11 && attempt > 1 => Response::unavailable(Status::Timeout),
                _ => Response::answer(task.reference.clone()),
            };
            rows.push(Observation::new(task, attempt, response, None).unwrap());
        }
    }
    let first = Record::new(
        Model::new(Provider::Ollama, "a".into()),
        plan.clone(),
        None,
        rows,
    )
    .unwrap();
    let card = picture(None, &first, true).unwrap();
    let said: Vec<_> = card
        .columns
        .iter()
        .map(|c| (&*c.score, &*c.detail))
        .collect();
    let average =
        |n: &str| format!("{n} on the 16 graded answers. The other 2 could be right or wrong.");
    // A question counts once, also with one graded answer of three.
    let summary = summarize(&first, None);
    let mean = |track| percent(summary.track(track).unwrap().mean.unwrap());
    assert_eq!(mean(Track::Replay), "83.3%");
    let (fixed, new) = (average("83.3%"), average("100%"));
    assert_eq!(said, [("83.3–94.4%", &*fixed), ("88.9–100%", &*new)]);

    // The new questions of a comparison say the same as each picture alone.
    let second = answered("a", plan.recheck(9).unwrap(), right);
    let card = picture(Some(&first), &second, true).unwrap();
    assert_eq!(
        card.columns[0].detail,
        "16 of 18 answers graded alike in both runs"
    );
    assert_eq!(
        card.facts[0],
        "Also asked: 6 new questions in each run, 88.9–100% → 100%, not tested. 2 answers have no grade"
    );
    let gone =
        |_: usize, task: &Task| (task.track == Track::Replay).then(|| task.reference.clone());
    let third = answered("a", plan.recheck(8).unwrap(), gone);
    let last = |a: &Record, b: &Record| picture(Some(a), b, true).unwrap().facts[0].clone();
    assert_eq!(
        last(&second, &third),
        "Also asked: 6 new questions in each run, 100% → no score, not tested. 18 answers have no grade"
    );
    assert_eq!(
        last(&third, &answered("a", plan.recheck(7).unwrap(), gone)),
        "Also asked: 6 new questions in each run, not graded"
    );
}

#[test]
fn what_changed_besides_the_model_is_said() {
    let plan = plan(Preset::Quick, 1);
    let mut model = Model::new(Provider::Compatible, "lab/model.gguf".into());
    let run = |model: &Model, version: &str, seed| {
        let plan = match seed {
            0 => plan.clone(),
            seed => plan.recheck(seed).unwrap(),
        };
        let row = |task: &Task| {
            let mut response = Response::answer(task.reference.clone());
            response.returned_model = Some(version.into());
            // Only OpenRouter names a host, and this is not OpenRouter.
            response.serving_provider = Some("10.0.0.7".into());
            Observation::new(task, 1, response, None).unwrap()
        };
        let rows = plan.tasks.iter().map(row).collect();
        Record::new(model.clone(), plan, None, rows).unwrap()
    };
    model.system_prompt = Some("Be good.".into());
    model.endpoint = Some("http://127.0.0.1:8080".into());
    let first = run(&model, "model-2026-05", 0);
    let last = |b: &Record| picture(Some(&first), b, true).unwrap();
    let same = last(&run(&model, "model-2026-05", 9));
    assert!(!text(&same).contains("Changed"), "{}", text(&same));
    assert!(!text(&same).contains("10.0.0.7"));
    // A run without an address went to the usual one.
    model.endpoint = None;
    let same = last(&run(&model, "model-2026-05", 9));
    assert!(!text(&same).contains("Changed"), "{}", text(&same));

    model.system_prompt = Some("Be bad.".into());
    let card = last(&run(&model, "model-2026-05", 9));
    assert_eq!(
        card.facts.last().unwrap(),
        "Changed between the runs: the system prompt"
    );
    model.endpoint = Some("http://127.0.0.1:9090".into());
    let card = last(&run(&model, "model-2026-11", 9));
    assert_eq!(
        card.facts[card.facts.len() - 2..],
        [
            "Reported model version: model-2026-05 → model-2026-11",
            "Changed between the runs: the system prompt and the server address"
        ]
    );
    assert!(!text(&card).contains("127.0.0.1"));

    // Two files of one name are two models.
    model.requested = "other/model.gguf".into();
    let card = last(&run(&model, "model-2026-05", 9));
    assert_eq!(card.names, ["model.gguf", "model.gguf (another model ID)"]);
    assert_eq!(
        card.facts.last().unwrap(),
        "Changed between the runs: the system prompt and the server address"
    );
    // A server that reports nothing does not report a change.
    model.requested = first.run().model.requested.clone();
    let card = last(&run(&model, " ", 9));
    let words = text(&card);
    assert!(!words.contains("the server reports"), "{words}");
    assert!(
        words.contains("version: model-2026-05 → not recorded\n"),
        "{words}"
    );
    // Nor is another setup of the server another version of the model.
    let set_up = |name: &str| {
        let plan = plan.recheck(9).unwrap();
        let row = |task: &Task| {
            let mut response = Response::answer(task.reference.clone());
            response.system_fingerprint = Some(name.into());
            Observation::new(task, 1, response, None).unwrap()
        };
        let rows = plan.tasks.iter().map(row).collect();
        Record::new(first.run().model.clone(), plan, None, rows).unwrap()
    };
    let (one, other) = (set_up("fp_1"), set_up("fp_2"));
    let card = picture(Some(&one), &other, true).unwrap();
    assert_eq!(
        card.facts.last().unwrap(),
        "Changed between the runs: the configuration that the server reports"
    );
    assert!(!text(&card).contains("fp_"));
}

#[test]
fn hosts_that_are_only_counted_are_still_told_apart() {
    let plan = plan(Preset::Quick, 1);
    let run = |hosts: [&str; 3], seed| {
        let plan = if seed == 0 {
            plan.clone()
        } else {
            plan.recheck(seed).unwrap()
        };
        let row = |(i, task): (usize, &Task)| {
            let mut response = Response::answer(task.reference.clone());
            response.serving_provider = Some(hosts[i % 3].into());
            Observation::new(task, 1, response, None).unwrap()
        };
        let rows = plan.tasks.iter().enumerate().map(row).collect();
        let model = Model::new(Provider::Openrouter, "lab/model".into());
        Record::new(model, plan, None, rows).unwrap()
    };
    let first = run(["One", "Two", "Three"], 0);
    let said = |b: &Record| text(&picture(Some(&first), b, true).unwrap());
    let same = said(&run(["Two", "Three", "One"], 9));
    assert!(same.contains("OpenRouter (3 hosts)") && !same.contains("Changed"));
    let other = said(&run(["One", "Two", "Four"], 9));
    assert!(
        other.contains("- Changed between the runs: the hosts that OpenRouter used\n"),
        "{other}"
    );
    // One or two are named, so the reader sees the change.
    let named = said(&run(["One", "One", "One"], 9));
    assert!(named.contains("Before: OpenRouter (3 hosts)"), "{named}");
    assert!(named.contains("After: OpenRouter (One)") && !named.contains("Changed"));
}

/// The same record with a grade from a person for one of its answers.
fn reviewed(record: &Record, index: usize, name: &str) -> Record {
    let review = Review {
        reviewer: name.into(),
        verdict: Verdict {
            marks: vec![study::Mark {
                pass: true,
                evidence: "right".into(),
            }],
        },
        recorded_ms: 1,
        judge: None,
    };
    let id = &record.run().plan.tasks[index].id;
    record.review(id, 1, review).unwrap()
}

/// The same record with every answer graded by this model.
fn judged(record: &Record, judge: &str) -> Record {
    judged_as(record, judge, &|_| {})
}

/// The same, with something about the judge changed.
fn judged_as(record: &Record, judge: &str, change: &dyn Fn(&mut JudgeEvidence)) -> Record {
    let verdict = r#"{"marks":[{"pass":true,"evidence":"right"}]}"#;
    let run = record.run();
    let mut last: Option<Record> = None;
    for (task, answer) in run.rows() {
        let mut evidence = JudgeEvidence {
            model: Model::new(Provider::Openrouter, judge.into()),
            prompt: judge_prompt(task, answer.response.raw.as_deref().unwrap()),
            response: Response::answer(verdict.into()),
        };
        change(&mut evidence);
        let record = last.as_ref().unwrap_or(record);
        last = Some(record.record_judgment(&task.id, 1, evidence).unwrap());
    }
    last.unwrap()
}

#[test]
fn another_grader_is_said_because_the_score_can_move_with_it() {
    let rubric = Rubric::Written {
        criteria: vec!["Is it clear?".into()],
    };
    let plan = own(pack("Essays", 6, rubric));
    let first = answered("a", plan.clone(), right);
    let second = answered("a", plan.recheck(9).unwrap(), right);
    let said = |a: &Record, b: &Record| text(&picture(Some(a), b, true).unwrap());
    let one = judged(&first, "lab/strict");
    let same = said(&one, &judged(&second, "lab/strict"));
    assert!(same.contains("graded by an AI judge") && !same.contains("Changed"));
    let other = said(&one, &judged(&second, "lab/kind"));
    assert!(
        other.contains("- Changed between the runs: the AI judge or its settings\n"),
        "{other}"
    );
    // The judge of another provider is another one too, but not its name.
    assert!(!other.contains("lab/"));
    // An alias can stand for another model, and other instructions can make
    // the same one stricter.
    let as_told =
        |change: &dyn Fn(&mut JudgeEvidence)| said(&one, &judged_as(&second, "lab/strict", change));
    for change in [
        &(|judge: &mut JudgeEvidence| judge.model.system_prompt = Some("Be kind.".into()))
            as &dyn Fn(&mut JudgeEvidence),
        &|judge| judge.model.temperature = Some(1.),
    ] {
        let told = as_told(change);
        assert!(told.contains("the AI judge or its settings"), "{told}");
        assert!(!told.contains("Be kind"));
    }
    // How often to try again leaves a verdict as it is.
    let told = as_told(&|judge| {
        judge.model.retries = 2;
        judge.model.timeout_seconds = 300;
        judge.model.stop_at_usd = Some("1".parse().unwrap());
    });
    assert!(!told.contains("Changed"), "{told}");
    let version = |name: &'static str| {
        move |judge: &mut JudgeEvidence| judge.response.returned_model = Some(name.into())
    };
    let may = judged_as(&first, "lab/strict", &version("strict-05"));
    let june = judged_as(&second, "lab/strict", &version("strict-06"));
    let told = said(&may, &june);
    assert!(told.contains("the AI judge or its settings"), "{told}");
    assert!(!told.contains("strict-0"));
    // A server that says nothing does not report a change.
    assert!(!said(&may, &judged(&second, "lab/strict")).contains("Changed"));

    let (ana, bea) = (reviewed(&first, 0, "Ana"), reviewed(&second, 0, "Bea"));
    let people = said(&ana, &bea);
    assert!(
        people.contains("- Changed between the runs: the person who graded\n"),
        "{people}"
    );
    assert!(!people.contains("Ana") && !people.contains("Bea"));
    let typed = said(&ana, &reviewed(&second, 0, " ana "));
    assert!(!typed.contains("Changed"), "{typed}");
}

#[test]
fn new_questions_that_were_graded_in_different_ways_show_no_change() {
    let first = answered("a", plan(Preset::Quick, 1), right);
    let second = answered("a", first.run().plan.recheck(9).unwrap(), wrong(0));
    let new = first.run().plan.tasks.iter();
    let new = new.clone().position(|t| t.track == Track::Fresh).unwrap();
    let by_hand = reviewed(&second, new, "Ana");
    let card = picture(Some(&first), &by_hand, true).unwrap();
    assert_eq!(
        card.facts[0],
        "Also asked: 6 new questions in each run, graded in different ways, not compared"
    );

    // The two grades need not stand at the same place. A person graded one
    // question of a group, and a rule the only other one with a grade.
    let mut few = pack("Few", 2, Rubric::Exact);
    for family in &mut few.families {
        family.category = "one".into();
        family.skill = "kind".into();
    }
    let few = own(few);
    let but = |skipped: usize| {
        move |i: usize, task: &Task| (i != skipped).then(|| task.reference.clone())
    };
    let first = answered("a", few.clone(), but(2));
    let second = answered("a", few.recheck(9).unwrap(), but(3));
    let by_hand = reviewed(&second, 2, "Ana");
    let comparison = compare(&first, &by_hand, None, 0.05).unwrap();
    let new = comparison.groups.iter().find(|d| d.track == Track::Fresh);
    assert_eq!(new.unwrap().usable, 0);
    let card = picture(Some(&first), &by_hand, true).unwrap();
    assert!(
        card.facts[0].contains("graded in different ways, not compared"),
        "{}",
        card.facts[0]
    );
}

#[test]
fn questions_that_come_back_are_not_called_new() {
    // Every kind has three versions, one of them for the repeated question. A
    // recheck takes the one that its parent did not have, so the third run
    // comes back to the first.
    let few = own(pack("Few", 6, Rubric::Exact));
    let second = few.recheck(9).unwrap();
    let third = second.recheck(9).unwrap();
    let first = answered("a", few.clone(), right);
    let said = |plan: Plan| {
        let next = answered("b", plan, right);
        picture(Some(&first), &next, true).unwrap().facts.remove(0)
    };
    let new = "Also asked: 6 new questions in each run, 100% → 100%, not tested";
    let same = "Also asked: 6 more questions, the same in both runs, 100% → 100%, not tested";
    assert_eq!((&*said(second), &*said(third)), (new, same));
    // So do two models that answer one set of questions.
    assert_eq!(said(few), same);

    // With one more version, one question comes back later than the others.
    let mut pack = pack("Few", 6, Rubric::Exact);
    let mut more = pack.families[0].variants[0].clone();
    more.prompt.push_str(" In other words?");
    pack.families[0].variants.push(more);
    let few = own(pack);
    let first = answered("a", few.clone(), right);
    let third = few.recheck(9).unwrap().recheck(9).unwrap();
    let fact = |plan| {
        let next = answered("a", plan, right);
        picture(Some(&first), &next, true).unwrap().facts.remove(0)
    };
    assert_eq!(
        fact(third),
        "Also asked: 6 changing questions in each run, some of them the same, 100% → 100%, not tested"
    );
}

#[test]
fn the_day_of_a_grade_is_not_shown_as_the_day_of_the_answers() {
    let first = answered("a", plan(Preset::Quick, 1), right);
    let (day, time) = moment(first.run().created_ms);
    let card = picture(None, &first, true).unwrap();
    assert_eq!(card.date, format!("{day}, {time} UTC"));
    let words = text(&card);
    assert!(
        words.ends_with(&format!(
            "- {day}, {time} UTC · Modelshot {}, https://modelshot.dev\n",
            card.version
        )),
        "{words}"
    );
    for graded in [reviewed(&first, 0, "Ana"), first.regrade().unwrap()] {
        let date = picture(None, &graded, true).unwrap().date;
        // The clock can go on to the next minute, or even to the next day.
        let (day, time) = moment(graded.run().created_ms);
        assert_eq!(date, format!("graded {day}, {time} UTC"));
        // The model answered once, so there is no change of it to show.
        for (a, b) in [(&first, &graded), (&graded, &first)] {
            assert_eq!(picture(Some(a), b, true), Err(Refusal::Regraded));
        }
        let second = answered("a", first.run().plan.recheck(9).unwrap(), right);
        let date = picture(Some(&graded), &second, true).unwrap().date;
        let (last, at) = moment(second.run().created_ms);
        assert_eq!(date, format!("graded {day}, {time} → {last}, {at} UTC"));
    }
    // A model that gives every answer again is a result and not a copy.
    let again = answered("b", first.run().plan.clone(), right);
    assert!(picture(Some(&first), &again, true).is_ok());
    std::thread::sleep(std::time::Duration::from_millis(2));
    let again = answered("a", first.run().plan.clone(), right);
    assert!(picture(Some(&first), &again, true).is_ok());
}

#[test]
fn two_times_say_no_more_than_they_have_to() {
    let first = answered("a", plan(Preset::Quick, 1), right);
    let graded = first.regrade().unwrap();
    let at = |record: &Record, ms| {
        let mut run = record.run().clone();
        run.created_ms = ms;
        run
    };
    const NOON: u64 = 1_797_940_800_000;
    const MINUTE: u64 = 60_000;
    let both = |a, b| both_dated(&at(&first, a), &at(&first, b));
    assert_eq!(both(NOON, NOON + 1), "22 Dec 2026, 12:00");
    assert_eq!(both(NOON, NOON + 5 * MINUTE), "22 Dec 2026, 12:00 → 12:05");
    let next = NOON + 24 * 60 * MINUTE;
    assert_eq!(both(NOON, next), "22 Dec 2026, 12:00 → 23 Dec 2026, 12:00");
    // Only one of the two is the time of a grade.
    assert_eq!(
        both_dated(&at(&graded, NOON), &at(&first, NOON + MINUTE)),
        "graded 22 Dec 2026, 12:00 → 22 Dec 2026, 12:01"
    );
    assert_eq!(
        both_dated(&at(&graded, NOON), &at(&graded, NOON + MINUTE)),
        "graded 22 Dec 2026, 12:00 → 12:01"
    );
}

/// A run in which each answer came from the version of the model that `said`
/// names, in the fields that this provider fills.
fn versioned(model: Model, plan: Plan, said: &dyn Fn(usize, &mut Response)) -> Record {
    let row = |(i, task): (usize, &Task)| {
        let mut response = Response::answer(task.reference.clone());
        said(i, &mut response);
        Observation::new(task, 1, response, None).unwrap()
    };
    let rows = plan.tasks.iter().enumerate().map(row).collect();
    Record::new(model, plan, None, rows).unwrap()
}

#[test]
fn the_exact_version_of_the_model_is_said_as_far_as_the_server_does() {
    let plan = plan(Preset::Quick, 1);
    let single = |provider, name: &str, said: &dyn Fn(usize, &mut Response)| {
        let record = versioned(Model::new(provider, name.into()), plan.clone(), said);
        let card = picture(None, &record, true).unwrap();
        let line = card
            .facts
            .iter()
            .find_map(|fact| fact.strip_prefix("Reported model version: "));
        line.map(str::to_owned)
    };
    let weights = |digit: &str, level: Option<&str>| {
        let (digest, level) = (
            format!("sha256:{}", digit.repeat(64)),
            level.map(str::to_owned),
        );
        move |_: usize, r: &mut Response| {
            r.local_digest = Some(digest.clone());
            r.quantization = level.clone();
        }
    };
    let ollama =
        |said: &dyn Fn(usize, &mut Response)| single(Provider::Ollama, "gpt-oss:20b", said);
    // The name that Ollama repeats is not a version.
    let echo = |_: usize, r: &mut Response| r.returned_model = Some("gpt-oss:20b".into());
    assert_eq!(ollama(&echo), None);
    assert_eq!(
        ollama(&weights("a", Some("MXFP4"))).unwrap(),
        "aaaaaaaaaaaa · quantization MXFP4"
    );
    assert_eq!(ollama(&weights("a", None)).unwrap(), "aaaaaaaaaaaa");
    let (a, b) = (weights("a", None), weights("b", None));
    let changing = |i: usize, r: &mut Response| if i < 5 { a(i, r) } else { b(i, r) };
    assert_eq!(ollama(&changing).unwrap(), "aaaaaaaaaaaa and bbbbbbbbbbbb");
    let each = |i: usize, r: &mut Response| weights(&(i % 3).to_string(), None)(i, r);
    assert_eq!(ollama(&each).unwrap(), "3 different");

    let named =
        |name: &'static str| move |_: usize, r: &mut Response| r.returned_model = Some(name.into());
    let openai = |name| single(Provider::Openai, "example-model", &named(name));
    assert_eq!(openai("example-model"), None);
    assert_eq!(openai("  "), None);
    assert_eq!(
        openai("example-model-2026-08-07").unwrap(),
        "example-model-2026-08-07"
    );
    let routed = |asked, name| single(Provider::Openrouter, asked, &named(name));
    assert_eq!(routed("lab/model:free", "lab/model"), None);
    assert_eq!(routed("lab/model:free", "model"), None);
    assert_eq!(routed("lab/model:free", "LAB/model:free"), None);
    let echo: &'static str = format!("lab/{}", "very-long-".repeat(12)).leak();
    assert_eq!(routed(echo, echo), None);
    assert_eq!(routed("模型-7b", "模型-7b"), None);
    // Another model often has a name that is a part of the requested one.
    for (asked, said) in [
        ("gpt-4o-mini", "gpt-4o"),
        ("lab/model:70b", "lab/model:8b"),
        ("lab/model-lite", "lab/model"),
        ("lab/model", "other/model"),
    ] {
        assert_eq!(routed(asked, said).as_deref(), Some(said));
    }
    let two = |i: usize, r: &mut Response| {
        r.returned_model = Some(["model", "model-mini"][i % 2].into());
    };
    assert_eq!(
        single(Provider::Openai, "model-mini", &two).unwrap(),
        "model and model-mini"
    );
    // The folders of a computer stay private here too.
    let served = |name| single(Provider::Compatible, "model", &named(name));
    assert_eq!(
        served("/home/ana/weights/Big-Q4_K_M.gguf").unwrap(),
        "Big-Q4_K_M.gguf"
    );
    // A server chose this name, and nobody may have looked at it.
    for place in [
        "http://192.168.1.20:8080",
        "https://gpu.example.lan",
        "192.168.1.20",
        "gpu.example.lan:8080/model",
        "localhost:8080",
        "file:/home/ana/models/Big",
        "Big (/home/ana/models/Big)",
        "Big from ~/models",
        "ana@gpu.example.lan:/srv/Big",
    ] {
        assert_eq!(served(place), None, "{place}");
    }
    for name in [
        "@cf/lab/llama-3.1-8b",
        "accounts/lab/models/llama-v3p1",
        "llama-3.1-8b:latest",
    ] {
        assert_eq!(served(name).as_deref(), Some(name));
    }
    assert_eq!(served("https://hub.example/lab/Big").unwrap(), "Big");
    assert_eq!(served(r"C:\Users\Ana\Big").unwrap(), "Big");
    let long = format!("lab/{}-2026-08-07", "very-long-".repeat(12));
    let long: &'static str = long.leak();
    let short = openai(long).unwrap();
    assert_eq!(short.chars().count(), 56);
    assert!(short.starts_with("lab/very") && short.ends_with("-2026-08-07"));
    let gemini = |_: usize, r: &mut Response| {
        r.returned_model = Some("name".into());
        r.model_version = Some("name-002".into());
    };
    assert_eq!(
        single(Provider::Gemini, "name", &gemini).unwrap(),
        "name-002"
    );
}

#[test]
fn a_comparison_shows_both_versions_once() {
    let plan = plan(Preset::Quick, 1);
    let run = |digit: &str, level: &str, seed| {
        let plan = match seed {
            0 => plan.clone(),
            seed => plan.recheck(seed).unwrap(),
        };
        versioned(
            Model::new(Provider::Ollama, "local".into()),
            plan,
            &|_, r| {
                if !digit.is_empty() {
                    r.local_digest = Some(format!("sha256:{}", digit.repeat(64)));
                    r.quantization = Some(level.to_owned()).filter(|level| !level.is_empty());
                }
            },
        )
    };
    // The arrow says that something changed, so no other line does.
    for (before, after, said) in [
        (
            ("a", "F16"),
            ("a", "F16"),
            "aaaaaaaaaaaa · quantization F16",
        ),
        // Snapshots of earlier versions have the digest alone.
        (("a", ""), ("a", "F16"), "aaaaaaaaaaaa · quantization F16"),
        (("a", ""), ("b", ""), "aaaaaaaaaaaa → bbbbbbbbbbbb"),
        (
            ("a", "F16"),
            ("b", "F16"),
            "aaaaaaaaaaaa → bbbbbbbbbbbb · quantization F16",
        ),
        (
            ("a", "F16"),
            ("b", "Q4_K_M"),
            "aaaaaaaaaaaa → bbbbbbbbbbbb · quantization F16 → Q4_K_M",
        ),
        (("", ""), ("a", "F16"), "not recorded → aaaaaaaaaaaa"),
        // Nobody blames the server for what an earlier version left out.
        (("a", ""), ("b", "F16"), "aaaaaaaaaaaa → bbbbbbbbbbbb"),
    ] {
        let (before, after) = (run(before.0, before.1, 0), run(after.0, after.1, 9));
        let card = picture(Some(&before), &after, true).unwrap();
        let last = card.facts.last().unwrap();
        assert_eq!(last, &format!("Reported model version: {said}"));
    }
    let nothing = picture(Some(&run("", "", 0)), &run("", "", 9), true).unwrap();
    assert!(!text(&nothing).contains("Reported"), "{}", text(&nothing));
}

/// Right for every question, with the first `n` repeated ones in a form that
/// nobody asked for.
fn wordy(n: usize) -> impl Fn(usize, &Task) -> Option<String> {
    move |i, task| match i < n && task.track == Track::Replay {
        true => Some(format!("The answer is **{}**.", task.reference)),
        false => Some(task.reference.clone()),
    }
}

#[test]
fn right_answers_in_the_wrong_format_are_told_from_wrong_ones() {
    let plan = plan(Preset::Quick, 1);
    let run = |answer: &dyn Fn(usize, &Task) -> Option<String>| answered("a", plan.clone(), answer);
    let format = |record: &Record| summarize(record, None).coverage().format_only;
    let detail = |record: &Record| picture(None, record, true).unwrap().detail;
    // The kinds of question for which the form is known.
    let most = format(&run(&wordy(6)));
    assert!(most > 1, "{most}");
    assert_eq!(
        detail(&run(&wordy(6))),
        format!("{most} more were right, but in the wrong format.")
    );
    let one = (1..6)
        .map(|n| run(&wordy(n)))
        .find(|r| format(r) == 1)
        .unwrap();
    assert_eq!(detail(&one), "1 more was right, but in the wrong format.");
    assert_eq!(detail(&run(&right)), "");
    assert_eq!(detail(&run(&wrong(3))), "");
    let gone = |i: usize, task: &Task| match i == plan.tasks.len() - 1 {
        true => None,
        false => wordy(6)(i, task),
    };
    assert_eq!(
        detail(&run(&gone)),
        format!("{most} more were right, but in the wrong format. 1 answer has no grade.")
    );
    let coverage = |format_only, total| Coverage {
        graded: total,
        total,
        format_only,
        unclear: 0,
    };
    let said = |n, full, total| misformatted(full, coverage(n, total)).unwrap();
    assert_eq!(said(1, 0, 1), "It was right, but in the wrong format.");
    assert_eq!(said(1, 0, 4), "1 was right, but in the wrong format.");
    assert_eq!(said(3, 0, 4), "3 were right, but in the wrong format.");

    let (good, bad) = (run(&right), run(&wordy(6)));
    for (a, b, counts) in [
        (&good, &bad, format!("0 → {most}")),
        (&bad, &good, format!("{most} → 0")),
    ] {
        let words = text(&picture(Some(a), b, true).unwrap());
        let line = format!("- Right answers in the wrong format: {counts} on the same questions\n");
        assert!(words.contains(&line), "{words}");
        assert!(!words.contains("Right in the wrong format"), "{words}");
    }
    // An answer that one run does not have changed nothing.
    let gone = |i: usize, task: &Task| wordy(6)(i, task).filter(|_| i > 2);
    let words = text(&picture(Some(&bad), &run(&gone), true).unwrap());
    let shown = words.split_once("wrong format: ").unwrap().1;
    let (counts, _) = shown.split_once(" on the same questions").unwrap();
    let (a, b) = counts.split_once(" → ").unwrap();
    assert!(a == b && a != most.to_string(), "{words}");
    // The new questions have a count of their own.
    let all = |_: usize, task: &Task| Some(format!("The answer is **{}**.", task.reference));
    let words = text(&picture(Some(&good), &run(&all), true).unwrap());
    let rest = format(&run(&all)) - most;
    assert!(rest > 0);
    assert!(
        words.contains(&format!(
            "not tested. Right in the wrong format: 0 → {rest}\n"
        )),
        "{words}"
    );
    let words = text(&picture(Some(&good), &run(&wrong(3)), true).unwrap());
    assert!(!words.contains("wrong format"), "{words}");
}

#[test]
fn answers_typed_in_by_hand_say_where_they_come_from() {
    use modelshot_core::study::Subject;
    for (subject, said) in [
        (Subject::Unknown, "Answers typed in by hand"),
        (
            Subject::Consumer,
            "Answers from a chat application, typed in by hand",
        ),
        (Subject::Agent, "Answers from an agent, typed in by hand"),
        (
            Subject::Local,
            "Answers from a local model, typed in by hand",
        ),
        (Subject::Api, "Answers from an API, typed in by hand"),
    ] {
        let mut model = Model::new(Provider::Manual, "a".into());
        model.subject = subject;
        let record = with(model, plan(Preset::Quick, 1), right);
        let card = picture(None, &record, true).unwrap();
        assert_eq!(card.facts.last().unwrap(), said);
    }
}

#[test]
fn a_name_that_looks_like_a_key_makes_no_picture() {
    let name = format!("sk-ant-{}", "a1B2".repeat(8));
    let record = answered(&name, plan(Preset::Quick, 1), right);
    assert_eq!(picture(None, &record, true), Err(Refusal::Key));
    // A long name from the server is cut, which must not hide the key in it.
    let plan = plan(Preset::Quick, 1);
    let said = format!("my-own-model/key={name}{}", "Zz9".repeat(12));
    let record = versioned(
        Model::new(Provider::Compatible, "a".into()),
        plan,
        &|_, r| {
            r.returned_model = Some(said.clone());
        },
    );
    assert_eq!(picture(None, &record, true), Err(Refusal::Key));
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
    let none = answered("a", first.run().plan.recheck(8).unwrap(), |_, _| None);
    assert_eq!(picture(Some(&first), &none, true), Err(Refusal::NoScore));
}

#[test]
fn only_a_benchmark_that_everybody_can_know_is_named_without_being_asked() {
    let folder = std::env::temp_dir().join(format!("modelshot-share-{}", std::process::id()));
    let home = Home(folder.clone());
    let mine = pack("Plans-for-the-merger", 6, Rubric::Exact);
    let record = answered("a", own(mine.clone()), right);
    assert!(named(&record.run().plan) && !published(&record.run().plan, &home));
    let hidden = picture(None, &record, false).unwrap();
    assert!(hidden.facts[0].starts_with("A custom benchmark, name not shown · "));
    for card in [&hidden, &picture(None, &record, true).unwrap()] {
        // Its kinds of questions could say what it is about.
        assert!(card.rows.len() == 1 && card.rows[0].name.is_empty());
        assert!(!text(card).to_lowercase().contains("secret"));
        let names: Vec<_> = card.columns.iter().map(|c| &*c.name).collect();
        assert_eq!(names, ["Fixed questions", "New questions"]);
    }
    assert!(!text(&hidden).contains("merger"));
    assert!(text(&picture(None, &record, true).unwrap()).contains("Plans-for-the-merger"));

    let example = crate::library::example().unwrap();
    let known = answered("a", own(example.clone()), right);
    assert!(published(&known.run().plan, &home));
    // What somebody types about a copy makes no difference.
    let mut copy = crate::draft::Draft::edit(example);
    copy.content.credits.selection = "The first 30 questions".into();
    let changed = copy.pack().unwrap();
    assert!(!published(&own(changed.clone()), &home));
    let card = picture(None, &known, true).unwrap();
    let said = &card.facts[0];
    assert!(said.starts_with("BBEH-Modelshot-30 v1 · "), "{said}");
    // Its questions stay the same, so there is one score.
    let names: Vec<_> = card.columns.iter().map(|c| &*c.name).collect();
    assert_eq!(names, ["Average score"]);
    let built_in = plan(Preset::Quick, 1);
    assert!(published(&built_in, &home) && !named(&built_in));

    // The marketplace offers the changed copy, so it is no secret any more.
    offer(&home, &changed);
    assert!(published(&own(changed), &home));
    assert!(!published(&own(mine), &home));
    std::fs::remove_dir_all(folder).unwrap();
}

/// The copy of the list of the public marketplace, with this one in it.
fn offer(home: &Home, pack: &Pack) {
    let digest = pack.fingerprint().unwrap();
    let index = serde_json::json!({"schema": 1, "entries": [{
        "name": pack.name, "version": pack.version, "title": "Some questions",
        "summary": "Thirty questions that everybody can download.", "language": "en",
        "tags": ["reasoning"], "license": "CC-BY-4.0", "author": "Somebody", "fixed": true,
        "questions": 30, "levels": [30, 0, 0], "grading": ["exact"], "skills": [],
        "sample": "A question", "bytes": 1000, "sha256": digest, "digest": digest,
        "added": "2026-12-22",
    }]});
    let place = modelshot_core::listing::sha256(catalog::OFFICIAL.as_bytes());
    let file = format!("marketplace/list-{}.json", &place[..16]);
    let saved = serde_json::json!({"fetched_ms": 1, "index": index.to_string()});
    std::fs::create_dir_all(home.0.join("marketplace")).unwrap();
    std::fs::write(home.0.join(file), saved.to_string()).unwrap();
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
        "6 questions scored lower and none higher, but none crossed full credit, which is what the exact test counts."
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
        let setup = "OpenRouter (Example Host) · temperature 0.25 · top-p 0.5 · reasoning high · output limit 12 345 tokens · own system prompt";
        let said = text(&card)
            .replace(['\u{202f}', '\u{a0}'], " ")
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
        ("work/ana/llama.gguf:Q4", "llama.gguf:Q4"),
        ("work/ana/model.safetensors", "model.safetensors"),
        ("file:///home/ana/llama", "llama"),
        ("hf.co/lab/model:Q4_K_M", "hf.co/lab/model:Q4_K_M"),
        ("a\u{202e}b\u{200b}c  d", "abc d"),
        ("通义 qwen", "… qwen"),
        ("模型", "Model name not displayable"),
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
    let time = |ms| {
        let (day, time) = moment(ms);
        format!("{day}, {time}")
    };
    assert_eq!(time(1_797_958_800_000), "22 Dec 2026, 17:00");
    assert_eq!(time(1_797_987_600_000 - 3_540_000), "23 Dec 2026, 00:01");
    assert_eq!(time(u64::MAX), "unknown day, unknown time");
    assert_eq!(time(0), "1 Jan 1970, 00:00");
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
