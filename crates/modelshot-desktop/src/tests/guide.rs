//! What a new person meets first: the tour, the first steps, and the pages
//! that have nothing to show yet.
use super::*;
use crate::guide::{STEPS, spot};
use eframe::egui::Key;
use modelshot_core::bench::{Plan, Settings};

fn saved(app: &mut App, seed: u64) -> (PathBuf, PathBuf) {
    let (a, b) = modelshot_engine::simulated(seed).unwrap();
    let paths = (
        app.home.save(&a, None).unwrap(),
        app.home.save(&b, None).unwrap(),
    );
    app.perform(Action::Refresh).unwrap();
    paths
}

fn pinned(app: &App) -> Option<&str> {
    app.baseline.as_ref().map(|b| b.entry.id.as_str())
}

#[test]
fn the_tour_ends_at_an_empty_form_and_leaves_nothing_behind() {
    let w = Workspace::new("tour");
    let mut app = w.app();
    let ctx = test_context();
    click(&mut app, &ctx, "Take the tour");
    for (i, step) in STEPS.iter().enumerate() {
        let page = visible(&mut app, &ctx);
        let place = format!("{} of {}", i + 1, STEPS.len());
        assert!(page.contains(&place) && page.contains(step.title), "{page}");
        assert!(
            spot(&ctx).is_some(),
            "{} has nothing to point at",
            step.title
        );
        assert!(app.job.is_none() && !app.editor.consent && !app.editor.execute);
        // The keyboard alone is enough, and it can go back.
        if i == 2 {
            key(&mut app, &ctx, Key::ArrowLeft);
            frame(&mut app, &ctx, vec![]);
            assert!(visible(&mut app, &ctx).contains(STEPS[1].title));
            key(&mut app, &ctx, Key::ArrowRight);
            frame(&mut app, &ctx, vec![]);
        }
        // Also from the form, behind which the example still lies.
        if i + 1 == STEPS.len() {
            for _ in 0..i {
                key(&mut app, &ctx, Key::ArrowLeft);
                frame(&mut app, &ctx, vec![]);
                assert!(spot(&ctx).is_some() && app.comparison.is_some());
            }
            assert!(visible(&mut app, &ctx).contains(STEPS[0].title));
            for _ in 0..i {
                key(&mut app, &ctx, Key::ArrowRight);
                frame(&mut app, &ctx, vec![]);
            }
        }
        let next = if i + 1 == STEPS.len() {
            "Finish"
        } else {
            "Next"
        };
        if i % 2 == 0 {
            click(&mut app, &ctx, next);
        } else {
            // Also after a click beside the card, which takes the keyboard away.
            click(&mut app, &ctx, step.title);
            key(&mut app, &ctx, Key::Enter);
        }
        frame(&mut app, &ctx, vec![]);
    }
    assert!(app.shell.tour.is_none() && spot(&ctx).is_none());
    assert!(app.interface.tour_taken);
    assert_eq!(app.page, Page::New);
    assert!(app.current.is_none() && app.baseline.is_none());
    assert!(app.history.entries.is_empty() && !app.editor.paired);
    // The start now leads with the next thing to do.
    click(&mut app, &ctx, "Your models");
    assert!(visible(&mut app, &ctx).contains("Take the tour again"));
}

#[test]
fn leaving_the_tour_returns_to_what_was_open() {
    let w = Workspace::new("leave-tour");
    let mut app = w.app();
    let ctx = test_context();
    // Someone new can look around in the example.
    click(&mut app, &ctx, "Take the tour");
    key(&mut app, &ctx, Key::Escape);
    assert!(app.shell.tour.is_none() && !app.interface.tour_taken);
    assert_eq!(app.page, Page::Compare);
    assert!(app.comparison.is_some());

    let (a, b) = saved(&mut app, 5);
    app.perform(Action::Pin(a)).unwrap();
    app.perform(Action::Open(b)).unwrap();
    let before = (
        app.current.as_ref().unwrap().entry.id.clone(),
        pinned(&app).map(str::to_owned),
    );
    app.perform(Action::Tour).unwrap();
    frame(&mut app, &ctx, vec![]);
    assert_ne!(pinned(&app).map(str::to_owned), before.1);
    app.turn(STEPS.len() - 1);
    frame(&mut app, &ctx, vec![]);
    assert_eq!(app.page, Page::New);
    key(&mut app, &ctx, Key::Escape);
    assert!(app.shell.tour.is_none());
    let after = (
        app.current.as_ref().unwrap().entry.id.clone(),
        pinned(&app).map(str::to_owned),
    );
    assert_eq!(before, after);
    assert_eq!(app.page, Page::Inspect);
}

#[test]
fn first_steps_lead_on_and_can_be_put_away() {
    let w = Workspace::new("first-steps");
    let mut app = w.app();
    let ctx = test_context();
    assert!(!visible(&mut app, &ctx).contains("First steps"));
    let plan = Plan::new(Settings::default(), 3, 1).unwrap();
    let model = Model::new(Provider::Mock, "perfect".into());
    app.start(
        Capture {
            model,
            plan,
            parent_id: None,
            answers: None,
        },
        Permissions::default(),
        None,
        false,
    )
    .unwrap();
    finish(&mut app, &ctx);
    click(&mut app, &ctx, "All checks");
    let page = visible(&mut app, &ctx);
    assert!(page.contains("First steps\n1 of 4 done"), "{page}");

    // The step opens the review. Sending it stays with the person.
    click(&mut app, &ctx, "Check it again");
    assert_eq!(app.page, Page::Confirm { schedule: false });
    assert!(app.editor.paired && app.job.is_none());
    click(&mut app, &ctx, "Check now");
    finish(&mut app, &ctx);
    assert_eq!(app.page, Page::Compare);
    click(&mut app, &ctx, "All checks");
    let page = visible(&mut app, &ctx);
    assert!(page.contains("First steps\n2 of 4 done"), "{page}");
    assert!(!page.contains("Ask the same questions again"), "{page}");
    click(&mut app, &ctx, "Write your own questions");
    assert_eq!(app.page, Page::Library);
    // Someone else's benchmark in the library is not one's own.
    let pack = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/dispatch.json");
    app.import_benchmark(&pack).unwrap();
    click(&mut app, &ctx, "Add to library");
    click(&mut app, &ctx, "All checks");
    assert!(visible(&mut app, &ctx).contains("2 of 4 done"));
    app.write_benchmark();
    click(&mut app, &ctx, "Edit an example");
    click(&mut app, &ctx, "Save question set");
    click(&mut app, &ctx, "All checks");
    assert!(visible(&mut app, &ctx).contains("3 of 4 done"));

    click(&mut app, &ctx, "Hide");
    assert!(!visible(&mut app, &ctx).contains("First steps"));
    assert!(app.interface.steps_hidden);
    click(&mut app, &ctx, "Settings");
    assert!(visible(&mut app, &ctx).contains("First steps"));
    click(&mut app, &ctx, "Restore defaults");
    assert!(!app.interface.steps_hidden);
}

pub(super) fn finish(app: &mut App, ctx: &Context) {
    let expiry = Instant::now() + Duration::from_secs(20);
    while app.job.is_some() && Instant::now() < expiry {
        frame(app, ctx, vec![]);
        std::thread::yield_now();
    }
    assert!(app.job.is_none(), "the run did not finish");
}

#[test]
fn a_schedule_without_a_baseline_offers_what_there_is() {
    let w = Workspace::new("schedule-start");
    let mut app = w.app();
    let ctx = test_context();
    click(&mut app, &ctx, "Schedule");
    assert!(visible(&mut app, &ctx).contains("Check a model first"));
    let (a, _) = saved(&mut app, 8);
    let page = visible(&mut app, &ctx);
    assert!(page.contains("Check to repeat"), "{page}");
    assert!(page.contains("All correct") && page.contains("Some incorrect"));
    assert!(!page.contains("perfect") && !page.contains("regressed"));
    // Two that would look the same say when they were taken.
    assert!(
        page.contains("Just now") && !page.contains(" UTC"),
        "{page}"
    );
    saved(&mut app, 9);
    let page = visible(&mut app, &ctx);
    assert_eq!(page.matches(" UTC").count(), 4, "{page}");
    app.perform(Action::Pin(a.clone())).unwrap();
    assert!(visible(&mut app, &ctx).contains("Review schedule"));
    assert!(app.timer.is_none() && !app.editor.consent);
}

#[test]
fn looking_at_a_recheck_leaves_the_baseline_alone() {
    let w = Workspace::new("look-at-recheck");
    let mut app = w.app();
    let ctx = test_context();
    let (a, b) = saved(&mut app, 9);
    app.perform(Action::Pin(a)).unwrap();
    app.perform(Action::CompareWith(b)).unwrap();
    let first = pinned(&app).unwrap().to_owned();
    let latest = app.current.as_ref().unwrap().entry.id.clone();
    for way_out in ["All checks", "Start new instead", "Schedule"] {
        app.perform(Action::Recheck).unwrap();
        assert_eq!(pinned(&app), Some(latest.as_str()));
        to_the_form(&mut app, &ctx);
        click(&mut app, &ctx, way_out);
        assert_eq!(pinned(&app), Some(first.as_str()), "{way_out}");
        assert!(app.comparison.is_some());
    }
    // Once it runs, the two that belong together are compared.
    app.perform(Action::Recheck).unwrap();
    click(&mut app, &ctx, "Check now");
    finish(&mut app, &ctx);
    assert_eq!(app.page, Page::Compare);
    assert_eq!(pinned(&app), Some(latest.as_str()));
}

#[test]
fn a_recheck_that_brings_no_answers_keeps_the_baseline() {
    let w = Workspace::new("failed-recheck");
    let mut app = w.app();
    let ctx = test_context();
    let (a, b) = saved(&mut app, 12);
    app.perform(Action::Pin(a)).unwrap();
    app.perform(Action::Open(b)).unwrap();
    let first = pinned(&app).unwrap().to_owned();
    app.perform(Action::Recheck).unwrap();
    let (sender, events) = mpsc::channel();
    sender
        .send(Event::Done(Err("The disk is full.".into())))
        .unwrap();
    app.job = Some(Job {
        events,
        cancel: Arc::new(false.into()),
        provider: Provider::Mock,
        scheduled: false,
        progress: 0,
        total: 12,
        waiting: None,
        base: app.current.clone(),
    });
    frame(&mut app, &ctx, vec![]);
    assert!(app.job.is_none());
    assert!(visible(&mut app, &ctx).contains("The disk is full."));
    click(&mut app, &ctx, "All checks");
    assert_eq!(pinned(&app), Some(first.as_str()));
}

#[test]
fn an_open_snapshot_is_shown_from_the_sidebar_after_a_look_at_its_recheck() {
    let w = Workspace::new("recent-recheck");
    let mut app = w.app();
    let ctx = test_context();
    let (a, b) = saved(&mut app, 13);
    app.perform(Action::Pin(a)).unwrap();
    app.perform(Action::Open(b)).unwrap();
    let first = pinned(&app).unwrap().to_owned();
    app.page = Page::Inspect;
    app.perform(Action::Recheck).unwrap();
    // The name of the open one stands in the form as well. The first is the
    // one in the sidebar.
    click(&mut app, &ctx, "Some incorrect");
    assert_eq!(app.page, Page::Compare);
    assert_eq!(pinned(&app), Some(first.as_str()));
    let current = &app.current.as_ref().unwrap().entry.id;
    assert_ne!(*current, first);
}

#[test]
fn the_tour_returns_to_a_page_that_still_holds() {
    let w = Workspace::new("tour-from");
    let mut app = w.app();
    let ctx = test_context();
    let (a, b) = saved(&mut app, 14);
    let round = |app: &mut App, from: Page, back: Page| {
        app.page = from;
        app.take_tour().unwrap();
        frame(app, &ctx, vec![]);
        key(app, &ctx, Key::Escape);
        assert!(app.shell.tour.is_none());
        assert_eq!(app.page, back, "from {from:?}");
        assert!(!app.editor.consent && !app.editor.paired);
        frame(app, &ctx, vec![]);
    };
    // Nothing is open, but there is something to come back to.
    round(&mut app, Page::Snapshots, Page::Snapshots);
    assert!(app.current.is_none() && app.comparison.is_none());
    round(&mut app, Page::Confirm { schedule: false }, Page::New);
    app.perform(Action::Pin(a)).unwrap();
    round(&mut app, Page::Confirm { schedule: true }, Page::Schedule);
    app.perform(Action::Open(b)).unwrap();
    app.perform(Action::Recheck).unwrap();
    round(&mut app, Page::Confirm { schedule: false }, Page::Inspect);
}

#[test]
fn a_dropped_file_ends_the_tour_and_opens() {
    let w = Workspace::new("tour-drop");
    let mut app = w.app();
    let ctx = test_context();
    app.take_tour().unwrap();
    frame(&mut app, &ctx, vec![]);
    app.end_tour(&ctx, false);
    let pack =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/bbeh-30.modelshot-pack");
    app.dropped(pack).unwrap();
    assert_eq!(app.page, Page::Library);
    assert!(visible(&mut app, &ctx).contains("Add to library"));
}

#[test]
fn the_schedule_offers_its_choice_of_snapshots_again() {
    let w = Workspace::new("schedule-again");
    let mut app = w.app();
    let ctx = test_context();
    let (a, b) = saved(&mut app, 15);
    app.perform(Action::Pin(a.clone())).unwrap();
    let first = pinned(&app).unwrap().to_owned();
    click(&mut app, &ctx, "Schedule");
    click(&mut app, &ctx, "Choose another");
    let page = visible(&mut app, &ctx);
    assert!(page.contains("Check to repeat"), "{page}");
    assert!(page.contains("Quick  ·  Simulation"), "{page}");
    click(&mut app, &ctx, "Keep the current one");
    assert!(visible(&mut app, &ctx).contains("Review schedule"));
    assert_eq!(pinned(&app), Some(first.as_str()));

    // Leaving the page is a way out as well.
    click(&mut app, &ctx, "Choose another");
    click(&mut app, &ctx, "All checks");
    click(&mut app, &ctx, "Schedule");
    assert!(visible(&mut app, &ctx).contains("Review schedule"));

    click(&mut app, &ctx, "Choose another");
    app.perform(Action::Pin(b)).unwrap();
    assert!(visible(&mut app, &ctx).contains("Review schedule"));
    assert_ne!(pinned(&app), Some(first.as_str()));
    assert_eq!(app.editor.name, "regressed");
    assert!(app.timer.is_none() && !app.editor.consent);
}

#[test]
fn leaving_a_tour_that_began_at_the_example_returns_to_the_example() {
    let w = Workspace::new("tour-example");
    let mut app = w.app();
    let ctx = test_context();
    let opened = |app: &App| {
        let current = app.current.as_ref().unwrap().entry.path.clone();
        (current, app.baseline.as_ref().unwrap().entry.path.clone())
    };
    let again = |app: &mut App| {
        app.reading.tab = results::Tab::Answers;
        let before = opened(app);
        app.take_tour().unwrap();
        // The last steps leave the example for the form of a new snapshot.
        app.turn(6);
        frame(app, &ctx, vec![]);
        key(app, &ctx, Key::Escape);
        assert!(app.shell.tour.is_none());
        assert_eq!(app.page, Page::Compare);
        assert!(app.reading.tab == results::Tab::Answers);
        assert_eq!(opened(app), before);
        assert!(app.comparison.is_some());
    };
    app.perform(Action::Demo).unwrap();
    again(&mut app);
    app.navigate(Page::Snapshots);
    assert!(app.baseline.is_none());

    // A pin of your own waits behind the example and comes back after it.
    let (a, _) = saved(&mut app, 5);
    app.perform(Action::Pin(a)).unwrap();
    let own = pinned(&app).unwrap().to_owned();
    app.perform(Action::Demo).unwrap();
    again(&mut app);
    assert_ne!(pinned(&app), Some(own.as_str()));
    app.navigate(Page::Snapshots);
    assert_eq!(pinned(&app), Some(own.as_str()));
}
