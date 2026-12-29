//! The start page: what the application is for, and then one row for each
//! model with what its newest check says.
use super::*;
use modelshot_core::bench::Plan;

/// The questions of a person, asked through the form.
pub fn plan(app: &mut App, count: usize) -> Plan {
    let lines: Vec<_> = (1..=count)
        .map(|n| (format!("What is {n} times 7?"), (n * 7).to_string()))
        .collect();
    let lines: Vec<_> = lines.iter().map(|(q, a)| (&q[..], &a[..])).collect();
    app.navigate(Page::New);
    app.editor.table = true;
    app.editor.sheet.type_for_a_test(&lines);
    app.go_to_check();
    assert_eq!(app.page, Page::Confirm { schedule: false });
    app.editor.preview(None).unwrap().clone()
}

/// A saved check of a model that answers the first `right` questions, misses
/// the ones after them and leaves the last `silent` ones without an answer.
pub fn check(app: &mut App, plan: &Plan, model: &str, right: usize, silent: usize) -> Record {
    let count = plan.requests();
    let answer = |n: usize| match n {
        n if n >= count - silent => None,
        n if n < right => Some(format!("The answer is: {}", (n + 1) * 7)),
        _ => Some("The answer is: 1000".into()),
    };
    answered(app, plan, model, answer)
}

/// A saved check of a model that gives this answer to each question.
pub fn answered(
    app: &mut App,
    plan: &Plan,
    model: &str,
    answer: impl FnMut(usize) -> Option<String>,
) -> Record {
    // Every check has a time of its own.
    std::thread::sleep(Duration::from_millis(2));
    let record = Capture {
        model: Model::new(Provider::Manual, model.into()),
        plan: plan.clone(),
        parent_id: None,
        answers: Some((0..plan.requests()).map(answer).collect()),
    }
    .run(Permissions::default(), |_, _, _| {})
    .unwrap();
    app.home.save(&record, None).unwrap();
    app.perform(Action::Refresh).unwrap();
    record
}

fn start(name: &str) -> (Workspace, App, Context) {
    let w = Workspace::new(name);
    let app = w.first();
    (w, app, test_context())
}

/// The start page once its rows have read their files.
fn rows(app: &mut App, ctx: &Context) -> Vec<String> {
    app.navigate(Page::Home);
    frame(app, ctx, vec![]);
    let mut page = texts(frame(app, ctx, vec![]));
    // A frame reads files for a limited time, and at least one of them. A slow
    // computer needs more frames until nothing on the page changes.
    loop {
        let next = texts(frame(app, ctx, vec![]));
        if next == page {
            return page;
        }
        page = next;
    }
}

#[test]
fn a_new_installation_starts_with_the_question_and_everything_else_is_in_the_menu() {
    let (_w, mut app, ctx) = start("first-page");
    let page = visible(&mut app, &ctx);
    for text in [
        "Does your AI model answer worse than before?",
        "Add a model",
        "See an example",
        "Take the tour",
        "Menu",
    ] {
        assert!(page.contains(text), "missing {text:?} in {page}");
    }
    let places = [
        ("Your models", Page::Home),
        ("All checks", Page::Snapshots),
        ("Question sets", Page::Library),
        ("Schedule", Page::Schedule),
        ("Marketplace", Page::Marketplace),
        ("Settings", Page::Settings),
    ];
    for (name, _) in places {
        assert!(!page.contains(name), "{name} is in the way: {page}");
    }
    // The terms of the method come later.
    for term in ["snapshot", "Snapshot", "Baseline", "Replay", "Benchmark"] {
        assert!(!page.contains(term), "{term} on the first page: {page}");
    }
    for (name, wanted) in places {
        click(&mut app, &ctx, "Menu");
        click(&mut app, &ctx, name);
        assert_eq!(app.page, wanted, "{name}");
    }
    // Whoever prefers the names in view has them beside every page.
    click(&mut app, &ctx, "Sidebar");
    app.navigate(Page::Home);
    let page = visible(&mut app, &ctx);
    assert!(
        page.contains("Question sets") && !page.contains("Menu"),
        "{page}"
    );
    assert_eq!(app.interface.navigation, Navigation::Sidebar);
}

#[test]
fn each_model_has_one_row_that_says_whether_it_got_worse() {
    let (_w, mut app, ctx) = start("models");
    let plan = plan(&mut app, 10);
    check(&mut app, &plan, "falling", 10, 0);
    check(&mut app, &plan, "rising", 1, 0);
    check(&mut app, &plan, "steady", 9, 0);
    check(&mut app, &plan, "falling", 2, 0);
    check(&mut app, &plan, "rising", 10, 0);
    check(&mut app, &plan, "steady", 8, 0);
    check(&mut app, &plan, "asked once", 7, 0);
    let page = rows(&mut app, &ctx);
    for (model, finding, counts) in [
        ("falling", "It got worse", "Before 10 of 10, now 2"),
        ("rising", "It got better", "Before 1 of 10, now 10"),
        // Nine and eight right answers can be the same model.
        ("steady", "No clear change", "Before 9 of 10, now 8"),
    ] {
        assert_eq!(page.iter().filter(|t| *t == model).count(), 1, "{page:?}");
        for text in [finding, counts] {
            assert!(page.iter().any(|t| t.contains(text)), "{text}: {page:?}");
        }
    }
    assert!(page.iter().any(|t| t == "7 of 10 right"), "{page:?}");
    assert!(page.iter().any(|t| t == "See all 7 checks"), "{page:?}");

    // A row opens the comparison behind its words, and pins nothing.
    click(&mut app, &ctx, "falling");
    assert_eq!(app.page, Page::Compare);
    let result = visible(&mut app, &ctx);
    assert!(result.contains("It got worse"), "{result}");
    click(&mut app, &ctx, "Your models");
    assert_eq!(app.page, Page::Home);
    assert!(app.baseline.is_none());
}

#[test]
fn a_model_that_gets_a_little_worse_each_time_does_not_go_unnoticed() {
    let (_w, mut app, ctx) = start("slow-decline");
    let plan = plan(&mut app, 10);
    check(&mut app, &plan, "example", 10, 0);
    check(&mut app, &plan, "example", 7, 0);
    let page = rows(&mut app, &ctx);
    assert!(page.iter().any(|t| t == "No clear change"), "{page:?}");
    // No clear change from the check before it either, but from the first one.
    check(&mut app, &plan, "example", 4, 0);
    let page = rows(&mut app, &ctx);
    assert!(page.iter().any(|t| t == "It got worse"), "{page:?}");
    let counts = "Before 10 of 10, now 4";
    assert!(page.iter().any(|t| t.contains(counts)), "{page:?}");
}

#[test]
fn a_check_that_was_stopped_does_not_hide_the_whole_one_before_it() {
    let (_w, mut app, ctx) = start("stopped-check");
    let plan = plan(&mut app, 10);
    check(&mut app, &plan, "example", 9, 0);
    check(&mut app, &plan, "example", 1, 9);
    let page = rows(&mut app, &ctx);
    assert!(page.iter().any(|t| t == "9 of 10 right"), "{page:?}");
    assert!(page.iter().any(|t| t == "See all 2 checks"), "{page:?}");
}
