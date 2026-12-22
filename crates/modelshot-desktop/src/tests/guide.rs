//! What a new person meets first: the tour, the first steps, and the pages
//! that have nothing to show yet.
use super::*;
use crate::guide::{STEPS, spot};
use eframe::egui::Key;
use modelshot_core::bench::{Plan, Settings};

fn saved(app: &mut App, seed: u64) -> (PathBuf, PathBuf) {
    let (a, b) = modelshot_engine::example(seed).unwrap();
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
        let next = if i + 1 == STEPS.len() {
            "Finish"
        } else {
            "Next"
        };
        if i % 2 == 0 {
            click(&mut app, &ctx, next);
        } else {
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
    click(&mut app, &ctx, "Snapshots");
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
    app.turn(6);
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
    click(&mut app, &ctx, "Snapshots");
    let page = visible(&mut app, &ctx);
    assert!(page.contains("First steps\n1 of 4 done"), "{page}");

    // The step opens the form. Sending it stays with the person.
    click(&mut app, &ctx, "Recheck it");
    assert_eq!(app.page, Page::New);
    assert!(app.editor.paired && app.job.is_none());
    click(&mut app, &ctx, "Capture snapshot");
    finish(&mut app, &ctx);
    assert_eq!(app.page, Page::Compare);
    click(&mut app, &ctx, "Snapshots");
    let page = visible(&mut app, &ctx);
    assert!(page.contains("First steps\n2 of 4 done"), "{page}");
    assert!(!page.contains("Ask the same questions again"), "{page}");
    click(&mut app, &ctx, "Write your own questions");
    assert_eq!(app.page, Page::Library);
    click(&mut app, &ctx, "Snapshots");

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
    assert!(visible(&mut app, &ctx).contains("Take a snapshot first"));
    let (a, _) = saved(&mut app, 8);
    let page = visible(&mut app, &ctx);
    assert!(page.contains("Which snapshot should it repeat?"), "{page}");
    assert!(page.contains("All correct") && page.contains("Some incorrect"));
    assert!(!page.contains("perfect") && !page.contains("regressed"));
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
    for way_out in ["Snapshots", "Start new instead", "Schedule"] {
        app.perform(Action::Recheck).unwrap();
        assert_eq!(pinned(&app), Some(latest.as_str()));
        frame(&mut app, &ctx, vec![]);
        click(&mut app, &ctx, way_out);
        assert_eq!(pinned(&app), Some(first.as_str()), "{way_out}");
        assert!(app.comparison.is_some());
    }
    // Once it runs, the two that belong together are compared.
    app.perform(Action::Recheck).unwrap();
    click(&mut app, &ctx, "Capture snapshot");
    finish(&mut app, &ctx);
    assert_eq!(app.page, Page::Compare);
    assert_eq!(pinned(&app), Some(latest.as_str()));
}
