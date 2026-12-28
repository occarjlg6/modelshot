//! An incomplete run never reads like a complete one, and a comparison says
//! which questions its scores rest on.
use super::*;
use eframe::egui::Key;
use modelshot_core::{
    bench::{Plan, Track},
    study::{Observation, Response},
};

/// The offline example, and a run of the same questions that lost the grade
/// of two answers in each group.
fn runs(app: &mut App) -> [PathBuf; 3] {
    let (a, b) = modelshot_engine::simulated(13).unwrap();
    let plan: Plan = a.run().plan.recheck(14).unwrap();
    let capture = Capture {
        model: Model::new(Provider::Mock, "flaky".into()),
        plan,
        parent_id: Some(a.id().to_owned()),
        answers: None,
    };
    let partial = capture.run(Permissions::default(), |_, _, _| {}).unwrap();
    let saved = [&a, &b, &partial].map(|record| app.home.save(record, None).unwrap());
    app.perform(Action::Refresh).unwrap();
    saved
}

#[test]
fn an_incomplete_run_leads_with_its_count_and_not_with_a_perfect_score() {
    let w = Workspace::new("incomplete-run");
    let mut app = w.app();
    let ctx = test_context();
    let [_, _, partial] = runs(&mut app);
    app.perform(Action::Open(partial)).unwrap();
    statistics(&mut app);
    let output = frame(&mut app, &ctx, vec![]);
    // Nothing on the page shows the score at the size of a result.
    let large: Vec<String> = output
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            Shape::Text(t) if t.galley.job.sections[0].format.font_id.size == size::DISPLAY => {
                Some(t.galley.text().to_owned())
            }
            _ => None,
        })
        .collect();
    assert_eq!(large, ["4/6", "4/6"]);
    let page = visible(&mut app, &ctx);
    assert_eq!(
        page.matches("100.0% on the graded answers").count(),
        2,
        "{page}"
    );

    // The list says the same, beside the complete runs.
    app.navigate(Page::Snapshots);
    let list = visible(&mut app, &ctx);
    assert_eq!(list.matches("4/6 graded").count(), 2, "{list}");
    assert_eq!(list.matches("100.0% of those").count(), 2, "{list}");
    let whole = list.lines().filter(|line| *line == "100.0%").count();
    assert_eq!(whole, 2, "only the complete run shows a bare 100%: {list}");
}

#[test]
fn right_answers_in_the_wrong_format_stand_beside_the_strict_score() {
    let w = Workspace::new("wrong-format");
    let mut app = w.app();
    let ctx = test_context();
    let (first, _) = modelshot_engine::simulated(13).unwrap();
    let plan: Plan = first.run().plan.recheck(14).unwrap();
    let answers = plan.tasks.iter().enumerate().map(|(i, task)| {
        let text = match (task.track, i) {
            (Track::Replay, 0..3) => format!("I worked it out.\n\n{}", task.reference),
            (Track::Replay, 3) => format!("{} or something else", task.reference),
            _ => task.reference.clone(),
        };
        Observation::new(task, 1, Response::answer(text), None).unwrap()
    });
    let answers = answers.collect();
    let model = first.run().model.clone();
    let later = Record::new(model, plan, Some(first.id().into()), answers).unwrap();
    let [before, after] = [&first, &later].map(|record| app.home.save(record, None).unwrap());
    app.perform(Action::Refresh).unwrap();
    app.perform(Action::Open(after.clone())).unwrap();
    statistics(&mut app);
    let page = visible(&mut app, &ctx);
    for text in [
        // Two of six.
        "33.3%",
        "6/6 graded",
        "Right answers in the wrong format: 3",
        "Unclear answers: 1",
    ] {
        assert!(page.lines().any(|line| line == text), "{text}\n{page}");
    }
    // The Fresh answers are all right, so nothing is said of them.
    assert_eq!(page.matches("in the wrong format").count(), 1, "{page}");
    app.perform(Action::Pin(before)).unwrap();
    app.perform(Action::CompareWith(after)).unwrap();
    statistics(&mut app);
    let page = visible(&mut app, &ctx);
    for text in [
        "Right answers in the wrong format: 0 → 3",
        "Unclear answers: 0 → 1",
    ] {
        assert!(page.lines().any(|line| line == text), "{text}\n{page}");
    }
    // Each answer has its own second look, also on the way back.
    app.reading
        .open(Some(modelshot_engine::view::Filter::All), None);
    let mut told = |pressed| {
        key(&mut app, &ctx, pressed);
        let page = visible(&mut app, &ctx);
        ["match", "unclear"].map(|word| page.contains(&format!("Content {word} · Format mismatch")))
    };
    assert_eq!(told(Key::ArrowUp), [true, false], "the first answer");
    told(Key::ArrowDown);
    assert_eq!(told(Key::ArrowDown), [true, false], "the third");
    assert_eq!(told(Key::ArrowDown), [false, true], "the fourth");
    assert_eq!(told(Key::ArrowDown), [false, false], "a right one");
    told(Key::ArrowUp);
    assert_eq!(told(Key::ArrowUp), [true, false], "the third again");
}

#[test]
fn a_comparison_with_gaps_names_the_questions_behind_both_scores() {
    let w = Workspace::new("shared-questions");
    let mut app = w.app();
    let ctx = test_context();
    let [_, regressed, partial] = runs(&mut app);
    let before = Opened::load(regressed.clone()).unwrap().entry;
    app.perform(Action::Pin(regressed)).unwrap();
    app.perform(Action::CompareWith(partial)).unwrap();
    statistics(&mut app);
    let replay = app.comparison.as_ref().unwrap().groups[0].clone();
    // The scores below are the ones the comparison computes. This run lost
    // the grade of answers that the earlier one had, so they differ from it.
    assert_eq!((replay.usable, replay.tasks), (4, 6));
    assert_ne!(pct(replay.before), pct(before.replay));
    let page = visible(&mut app, &ctx);
    for text in [
        format!(
            "{} → {} on the 4 questions graded the same way in both checks",
            pct(replay.before),
            pct(replay.after)
        ),
        // Fresh asks other questions of the same skills.
        "on the skills graded the same way in both checks".into(),
        points(replay.effect.unwrap()),
        "6/6 graded before, 4/6 after".into(),
        format!("Every graded answer: {} → 100.0%", pct(before.replay)),
        "Scores and changes use only what both checks have graded.".into(),
    ] {
        assert!(page.contains(&text), "missing {text:?} in {page}");
    }
    assert!(!page.contains("Was "), "{page}");
    key(&mut app, &ctx, egui::Key::Num4);
    frame(&mut app, &ctx, vec![]);
    let output = frame_at(&mut app, &ctx, vec2(WINDOW.x, 2000.), vec![]);
    let analysis = texts(output).join("\n");
    let why = "so they can differ from the score of each one.";
    assert!(analysis.contains(why), "{analysis}");
}

#[test]
fn a_comparison_of_some_attempts_counts_them_and_not_their_questions() {
    let w = Workspace::new("shared-attempts");
    let mut app = w.app();
    let ctx = test_context();
    let plan = Plan::new(Default::default(), 42, 2).unwrap();
    let run = |plan| {
        let capture = Capture {
            model: Model::new(Provider::Mock, "regressed".into()),
            plan,
            parent_id: None,
            answers: None,
        };
        capture.run(Permissions::default(), |_, _, _| {}).unwrap()
    };
    let (before, after) = (run(plan.clone()), run(plan.recheck(9).unwrap()));
    // Every question still counts, but one answer has no counterpart.
    let review = Review {
        reviewer: "Ana".into(),
        recorded_ms: 1,
        verdict: Verdict {
            marks: vec![Mark {
                pass: true,
                evidence: "Read by a person.".into(),
            }],
        },
        judge: None,
    };
    let after = after.review("replay-001", 1, review).unwrap();
    let [before, after] = [before, after].map(|r| app.home.save(&r, None).unwrap());
    app.perform(Action::Refresh).unwrap();
    app.perform(Action::Pin(before)).unwrap();
    app.perform(Action::CompareWith(after)).unwrap();
    statistics(&mut app);
    let page = visible(&mut app, &ctx);
    for text in [
        "on the 11 attempts graded the same way in both checks",
        "12/12 graded before, 12/12 after",
        "Every graded answer: ",
    ] {
        assert!(page.contains(text), "missing {text:?} in {page}");
    }
}

#[test]
fn a_comparison_without_gaps_keeps_both_scores_plain() {
    let w = Workspace::new("whole-questions");
    let mut app = w.app();
    let ctx = test_context();
    app.perform(Action::Demo).unwrap();
    statistics(&mut app);
    let page = visible(&mut app, &ctx);
    assert!(page.contains("Was 91.7%"), "{page}");
    assert!(!page.contains("in both runs"), "{page}");
    key(&mut app, &ctx, egui::Key::Num4);
    let analysis = visible(&mut app, &ctx);
    assert!(!analysis.contains("in both runs"), "{analysis}");
}

#[test]
fn the_baseline_of_a_recheck_is_remembered_and_the_example_replaces_nothing() {
    let w = Workspace::new("recheck-baseline");
    let mut app = w.app();
    let ctx = test_context();
    let [first, second, _] = runs(&mut app);
    app.perform(Action::Pin(first)).unwrap();
    let before = app.baseline.as_ref().unwrap().entry.id.clone();
    app.perform(Action::Open(second)).unwrap();
    app.perform(Action::Recheck).unwrap();
    let chosen = app.baseline.as_ref().unwrap().entry.id.clone();
    // Looking at the form chooses nothing yet. Running it does.
    assert_eq!(w.app().baseline.unwrap().entry.id, before);
    click(&mut app, &ctx, "Check now");
    guide::finish(&mut app, &ctx);
    let again = w.app();
    assert_eq!(again.baseline.as_ref().unwrap().entry.id, chosen);
    // Nothing else comes back with it: no consent, no recheck form, no run.
    assert!(!again.editor.consent && !again.editor.execute && !again.editor.paired);
    assert!(again.job.is_none() && again.timer.is_none());

    // The example lives in a folder of its own. Rechecking it is for now.
    app.perform(Action::Demo).unwrap();
    app.perform(Action::Recheck).unwrap();
    click(&mut app, &ctx, "Check now");
    guide::finish(&mut app, &ctx);
    assert_ne!(app.baseline.as_ref().unwrap().entry.id, chosen);
    assert_eq!(w.app().baseline.unwrap().entry.id, chosen);
}
