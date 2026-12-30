//! The first page of a result: one sentence that the exact test allows, the
//! counts behind it, and the questions that explain it.
use super::start::{answered, check, plan};
use super::*;
use crate::outcome::{Finding, Outcome};
use modelshot_core::study::Observation;
use modelshot_engine::{
    draft::{Draft, Grading},
    rows::Row,
    view::View,
};
use results::Tab;

/// Open the newest check the way the start page does.
fn open(app: &mut App, ctx: &Context, record: &Record) -> String {
    let entry = app.history.entries.iter().find(|e| e.id == record.id());
    let path = entry.unwrap().path.clone();
    app.perform(Action::Result(path)).unwrap();
    visible(app, ctx)
}

/// The result of two checks that somebody chose to compare.
fn side_by_side(app: &mut App, ctx: &Context, before: &Record, after: &Record) -> String {
    let path = |record: &Record| {
        let found = app.history.entries.iter().find(|e| e.id == record.id());
        found.unwrap().path.clone()
    };
    let [a, b] = [path(before), path(after)];
    app.perform(Action::Pin(a)).unwrap();
    app.perform(Action::CompareWith(b)).unwrap();
    app.reading.tab = Tab::Result;
    visible(app, ctx)
}

fn outcome(app: &App) -> Outcome {
    let base = app.baseline.as_ref().and_then(|b| b.study());
    let now = app.current.as_ref().unwrap().study().unwrap();
    Outcome::of(&View::new(base, now), app.comparison.as_ref())
}

#[test]
fn a_result_begins_with_the_finding_and_the_questions_behind_it() {
    let w = Workspace::new("finding");
    let (mut app, ctx) = (w.first(), test_context());
    let plan = plan(&mut app, 10);
    check(&mut app, &plan, "example", 10, 0);
    let after = check(&mut app, &plan, "example", 2, 0);
    let page = open(&mut app, &ctx, &after);
    for text in [
        "It got worse",
        "Before, it got 10 of 10 questions right. Now it gets 2.",
        "Can it be chance?",
        "One result does not prove a lasting change. Check again to confirm it.",
        "8 questions it got right before and gets wrong now",
    ] {
        assert!(page.contains(text), "missing {text:?} in {page}");
    }
    assert!(app.reading.tab == Tab::Result);
    // One click leads to the evidence, without leaving the page.
    assert!(!page.contains("Right answer"), "{page}");
    click(&mut app, &ctx, "What is 3 times 7?");
    let page = visible(&mut app, &ctx);
    for text in ["Right answer", "21", "Before: right", "Now: wrong"] {
        assert!(page.contains(text), "missing {text:?} in {page}");
    }
    assert!(app.reading.tab == Tab::Result && app.page == Page::Compare);
    // The ones that did not change are there too.
    click(&mut app, &ctx, "Show the other 2 questions");
    place(&mut app, &ctx, "What is 1 times 7?");
}

#[test]
fn only_the_exact_test_says_that_a_model_got_worse() {
    let w = Workspace::new("few-questions");
    let (mut app, ctx) = (w.first(), test_context());
    // Every answer is lost, and with five questions that can still be chance.
    let plan = plan(&mut app, 5);
    check(&mut app, &plan, "example", 5, 0);
    let after = check(&mut app, &plan, "example", 0, 0);
    let page = open(&mut app, &ctx, &after);
    assert!(
        page.contains("No clear change") && page.contains("Why no clear change?"),
        "{page}"
    );
    assert!(!page.contains("It got worse"), "{page}");
    assert_eq!(outcome(&app).finding, Finding::Unclear);
}

#[test]
fn an_answer_that_is_missing_is_not_counted_as_wrong() {
    let w = Workspace::new("missing-answers");
    let (mut app, ctx) = (w.first(), test_context());
    let plan = plan(&mut app, 10);
    let before = check(&mut app, &plan, "example", 10, 0);
    let after = check(&mut app, &plan, "example", 6, 4);
    let page = side_by_side(&mut app, &ctx, &before, &after);
    let found = outcome(&app);
    assert_eq!((found.before, found.now), (Some(6), 6));
    assert_eq!((found.total, found.left_out), (6, 4));
    for text in [
        "No clear change",
        "Before, it got 6 of 6 questions right. Now it gets 6.",
        "4 answers are missing or have no grade that can be compared. They are not counted, so the result can be off.",
    ] {
        assert!(page.contains(text), "missing {text:?} in {page}");
    }
    assert!(!page.contains("gets wrong now"), "{page}");
}

#[test]
fn another_model_is_worse_than_the_first_and_did_not_get_worse() {
    let w = Workspace::new("other-model");
    let (mut app, ctx) = (w.first(), test_context());
    let plan = plan(&mut app, 10);
    let first = check(&mut app, &plan, "larger", 10, 0);
    let other = check(&mut app, &plan, "smaller", 2, 0);
    // Alone it is a first check of this model.
    let page = open(&mut app, &ctx, &other);
    assert!(page.contains("2 of 10 right"), "{page}");
    assert!(!page.contains("orse"), "{page}");
    let page = side_by_side(&mut app, &ctx, &first, &other);
    assert!(page.contains("Worse than larger"), "{page}");
    assert!(!page.contains("It got worse"), "{page}");
}

/// The same answers from another model that reasons less. The result stays as
/// it is, and two notes say what else moved.
#[test]
fn another_answering_model_and_less_reasoning_stand_beside_the_result() {
    let w = Workspace::new("clues");
    let (mut app, ctx) = (w.first(), test_context());
    let plan = plan(&mut app, 10);
    let with = |app: &mut App, name: &str, tokens: u64| {
        let made = check(app, &plan, "example", 8, 0);
        let rows = made.run().rows().map(|(task, seen)| {
            let mut answer = seen.response.clone();
            answer.returned_model = Some(name.into());
            answer.usage.reasoning = Some(tokens);
            Observation::new(task, 1, answer, None).unwrap()
        });
        let rows = rows.collect();
        let record = Record::new(made.run().model.clone(), plan.clone(), None, rows).unwrap();
        app.home.save(&record, None).unwrap();
        app.perform(Action::Refresh).unwrap();
        record
    };
    let before = with(&mut app, "model-a", 1_200);
    let after = with(&mut app, "model-b", 420);
    let clues = [
        r#"The server named another model than before in 10 of 10 answers. Before: "model-a". Now: "model-b"."#,
        "The model reasoned 65% less than before: 4,200 tokens instead of 12,000. This does not count in the result.",
    ];
    let page = side_by_side(&mut app, &ctx, &before, &after);
    assert!(page.contains("No clear change"), "{page}");
    assert!(!page.contains("was different"), "{page}");
    for clue in clues {
        assert!(page.contains(clue), "missing {clue:?} in {page}");
    }
    assert_eq!(outcome(&app).finding, Finding::Unclear);
    app.reading.tab = Tab::Details;
    let page = visible(&mut app, &ctx);
    for clue in clues {
        assert!(page.contains(clue), "missing {clue:?} in {page}");
    }
    // Nothing is said about the same model.
    let again = with(&mut app, "model-b", 410);
    let page = side_by_side(&mut app, &ctx, &after, &again);
    assert!(
        !page.contains("reasoned") && !page.contains("named another"),
        "{page}"
    );
}

/// Nothing was taken away: what the first page of a result does not show is
/// one menu away.
#[test]
fn more_leads_to_everything_else_that_a_result_is_good_for() {
    let w = Workspace::new("more");
    let (mut app, ctx) = (w.first(), test_context());
    let plan = plan(&mut app, 10);
    check(&mut app, &plan, "example", 10, 0);
    let after = check(&mut app, &plan, "example", 2, 0);
    let page = open(&mut app, &ctx, &after);
    for term in ["p =", "Replay", "Fresh", " pp", "bootstrap", "coverage"] {
        assert!(!page.contains(term), "{term} on the first page: {page}");
    }
    let mut choose = |name: &str| {
        open(&mut app, &ctx, &after);
        app.reading.tab = Tab::Result;
        click(&mut app, &ctx, "More");
        click(&mut app, &ctx, name);
        frame(&mut app, &ctx, vec![]);
        let page = visible(&mut app, &ctx);
        assert!(app.job.is_none() && app.timer.is_none() && !app.editor.consent);
        (app.page, app.reading.tab, page)
    };
    let (_, tab, page) = choose("Statistics");
    assert!(tab == Tab::Statistics && page.contains("Change detected"));
    let (_, tab, page) = choose("All answers");
    assert!(tab == Tab::Answers && page.contains("What is 3 times 7?"));
    let (_, tab, _) = choose("Technical details");
    assert!(tab == Tab::Details);
    let (page, _, text) = choose("Earlier checks");
    assert_eq!(page, Page::Snapshots);
    assert!(text.contains("example"), "{text}");
    let (page, ..) = choose("Check every day");
    assert_eq!(page, Page::Schedule);
    let (page, _, text) = choose("Change the questions");
    assert_eq!(page, Page::New);
    assert!(text.contains("What is 3 times 7?"), "{text}");
    let (_, _, text) = choose("Try another model");
    let asked = "10 repeated in every check";
    assert!(
        text.contains("Try another model") && text.contains(asked),
        "{text}"
    );
    let (_, _, text) = choose("Share an image");
    assert!(text.contains("Copy image"), "{text}");
}

/// A model that writes the same answers in another way did not forget them.
#[test]
fn a_result_says_how_many_answers_are_wrong_only_for_the_format() {
    let w = Workspace::new("finding-format");
    let (mut app, ctx) = (w.first(), test_context());
    let row = |n: usize| Row {
        question: format!("What is {n} times 7? Reply with only the number."),
        answer: (n * 7).to_string(),
        why: String::new(),
    };
    let mut draft = Draft::new(Grading::Exact);
    draft.content.name = "Only the number".into();
    draft.filled((1..=10).map(row).collect(), true);
    let file = w.0.join("exact.modelshot-pack");
    modelshot_engine::storage::save_pack(&file, &draft.pack().unwrap()).unwrap();
    app.navigate(Page::New);
    app.editor.table = false;
    app.editor.select_pack(file).unwrap();
    let plan = app.editor.preview(None).unwrap().clone();
    let number = |n: usize| ((n + 1) * 7).to_string();
    let before = answered(&mut app, &plan, "example", |n| Some(number(n)));
    let after = answered(&mut app, &plan, "example", |n| {
        Some(match n {
            0..6 => format!("The answer is **{}**.", number(n)),
            6 => "1000".into(),
            _ => number(n),
        })
    });
    let page = open(&mut app, &ctx, &after);
    for text in [
        "It got worse",
        "Before, it got 10 of 10 questions right. Now it gets 3.",
        "6 answers are wrong now only for the format. Their content is right.",
        "7 questions it got right before and gets wrong now",
        "Format-only",
    ] {
        assert!(page.contains(text), "missing {text:?} in {page}");
    }
    assert_eq!(outcome(&app).format, 6);
    click(
        &mut app,
        &ctx,
        "What is 1 times 7? Reply with only the number.",
    );
    let page = visible(&mut app, &ctx);
    assert!(page.contains("Now: wrong, only for the format"), "{page}");
    // Nothing of the kind is said about answers that are right.
    let page = open(&mut app, &ctx, &before);
    assert!(page.contains("10 of 10 right"), "{page}");
    assert!(!page.contains("only for the format"), "{page}");
}
