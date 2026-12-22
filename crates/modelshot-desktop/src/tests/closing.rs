//! What closing the window would end or lose, and the question about it.
use super::*;
use egui::{Key, ViewportCommand, ViewportEvent, ViewportId};

/// Ask the window to close, and return what is asked of the window. Nothing
/// is painted, as when the next request comes before the next picture.
fn request(app: &mut App, ctx: &Context) -> Vec<ViewportCommand> {
    let mut input = RawInput::default();
    let window = input.viewports.get_mut(&ViewportId::ROOT).unwrap();
    window.events.push(ViewportEvent::Close);
    let mut output = ctx.run_ui(input, |ui| app.tick(ui.ctx()));
    output.textures_delta.clear();
    output.viewport_output[&ViewportId::ROOT].commands.clone()
}

/// The same. True when it stays open.
fn stays(app: &mut App, ctx: &Context) -> bool {
    let asked = request(app, ctx);
    asked.contains(&ViewportCommand::CancelClose)
}

fn arm(app: &mut App) {
    let (a, _) = modelshot_engine::example(4).unwrap();
    let path = app.home.save(&a, None).unwrap();
    app.perform(Action::Refresh).unwrap();
    app.perform(Action::Pin(path)).unwrap();
    app.edit_recheck(&a);
    app.perform(Action::Arm).unwrap();
}

fn write(app: &mut App, ctx: &Context) {
    app.write_benchmark();
    click(app, ctx, "Change a finished example");
    app.library.draft.as_mut().unwrap().content.name = "Mine".into();
}

#[test]
fn a_draft_is_never_lost_in_silence() {
    let w = Workspace::new("close-draft");
    let mut app = w.app();
    let ctx = test_context();
    assert!(!stays(&mut app, &ctx));
    write(&mut app, &ctx);
    let draft = app.library.draft.as_mut().unwrap();
    let name = std::mem::replace(&mut draft.content.name, "Everyday questions".into());
    // The example as it came can be had again.
    assert!(!app.library.draft.as_ref().unwrap().changed());
    assert!(!stays(&mut app, &ctx));
    app.library.draft.as_mut().unwrap().content.name = name;
    click(&mut app, &ctx, "Snapshots");
    assert!(stays(&mut app, &ctx));
    // A second request before the question was on the screen is no answer.
    assert!(stays(&mut app, &ctx));
    assert!(visible(&mut app, &ctx).contains("Leave without saving?"));
    // Out of sight the question does not count as answered either.
    click(&mut app, &ctx, "Snapshots");
    assert!(stays(&mut app, &ctx));
    assert_eq!(app.page, Page::Library);
    frame(&mut app, &ctx, vec![]);
    assert!(!stays(&mut app, &ctx));
}

#[test]
fn a_schedule_ends_only_with_an_answer() {
    let w = Workspace::new("close-schedule");
    let mut app = w.app();
    let ctx = test_context();
    arm(&mut app);
    app.page = Page::Schedule;
    let asked = request(&mut app, &ctx);
    // A minimized window could not show the question.
    for wanted in [
        ViewportCommand::CancelClose,
        ViewportCommand::Minimized(false),
        ViewportCommand::Focus,
    ] {
        assert!(asked.contains(&wanted), "{wanted:?} in {asked:?}");
    }
    assert!(stays(&mut app, &ctx), "nobody has seen the question yet");
    let page = visible(&mut app, &ctx);
    assert!(page.contains("Close Modelshot?"), "{page}");
    assert!(
        page.contains("This ends the schedule. 7 runs are left."),
        "{page}"
    );
    // The sign for help stands beside the title, not below it.
    let title = help::find(&mut app, &ctx, WINDOW, "Close Modelshot?");
    let sign = crate::help::targets(&ctx).into_iter().find(|t| {
        t.kind == crate::help::Kind::Sign && t.topic == Topic::Closing && t.rect.left() > 0.
    });
    let sign = sign.unwrap().rect;
    assert!(
        title.y_range().contains(sign.center().y) && sign.left() > title.right(),
        "{sign:?} beside {title:?}"
    );
    key(&mut app, &ctx, Key::Escape);
    assert!(app.timer.is_some() && app.shell.closing.is_none());

    // It asks again the next time, and "Close" is an answer.
    assert!(stays(&mut app, &ctx));
    frame(&mut app, &ctx, vec![]);
    click(&mut app, &ctx, "Keep it open");
    assert!(app.timer.is_some() && app.shell.closing.is_none());
    assert!(stays(&mut app, &ctx));
    frame(&mut app, &ctx, vec![]);
    click(&mut app, &ctx, "Close");
    assert!(app.timer.is_some(), "the window has not closed yet");
    assert!(!stays(&mut app, &ctx));
    assert!(app.timer.is_none());
}

#[test]
fn a_judgment_in_progress_is_kept_until_it_is_let_go() {
    let w = Workspace::new("close-review");
    let mut app = w.app();
    let ctx = test_context();
    app.perform(Action::Demo).unwrap();
    app.page = Page::Inspect;
    app.perform(Action::PrepareReview("replay-001".into(), 1))
        .unwrap();
    // An empty form is nothing to lose.
    assert!(!stays(&mut app, &ctx));
    let form = app.review.as_mut().unwrap();
    form.marks[0].evidence = "It forgets the second bus.".into();
    assert!(stays(&mut app, &ctx));
    let page = visible(&mut app, &ctx);
    assert!(
        page.contains("Your judgment of an answer is not saved yet."),
        "{page}"
    );
    assert!(!page.contains("Save review"), "{page}");
    key(&mut app, &ctx, Key::Escape);
    let page = visible(&mut app, &ctx);
    assert!(page.contains("It forgets the second bus."), "{page}");
    assert!(page.contains("Save review"), "{page}");
    assert!(stays(&mut app, &ctx));
    frame(&mut app, &ctx, vec![]);
    assert!(!stays(&mut app, &ctx));
}

#[test]
fn a_publication_that_someone_began_is_not_lost_in_silence() {
    let w = Workspace::new("close-publication");
    let mut app = w.app();
    let ctx = test_context();
    let pack = include_str!("../../../../examples/bbeh-30.modelshot-pack");
    let pack: modelshot_core::bench::Pack = serde_json::from_str(pack).unwrap();
    let mut other = pack.clone();
    other.name = "Another one".into();
    app.publish(pack.clone());
    // Nobody has written anything yet.
    assert!(!stays(&mut app, &ctx));
    let form = app.market.desk.form.as_mut().unwrap();
    form.entitle("My questions");
    // It also counts while the form of another benchmark is open.
    app.publish(other);
    app.page = Page::Snapshots;
    assert!(stays(&mut app, &ctx));
    let page = visible(&mut app, &ctx);
    assert!(
        page.contains("A publication you began is not sent yet."),
        "{page}"
    );
    click(&mut app, &ctx, "Keep it open");
    app.publish(pack);
    let form = app.market.desk.form.as_ref().unwrap();
    assert_eq!(form.facts().0, "My questions");
    assert!(stays(&mut app, &ctx));
    frame(&mut app, &ctx, vec![]);
    assert!(!stays(&mut app, &ctx));
}

#[test]
fn a_draft_and_a_schedule_are_asked_about_one_after_the_other() {
    let w = Workspace::new("close-both");
    let mut app = w.app();
    let ctx = test_context();
    arm(&mut app);
    write(&mut app, &ctx);
    assert!(stays(&mut app, &ctx));
    assert!(visible(&mut app, &ctx).contains("Leave without saving?"));
    assert!(stays(&mut app, &ctx) && app.timer.is_some());
    assert!(visible(&mut app, &ctx).contains("Close Modelshot?"));
    assert!(!stays(&mut app, &ctx) && app.timer.is_none());
}

#[test]
fn nothing_covers_the_question() {
    let w = Workspace::new("close-covered");
    let mut app = w.app();
    let ctx = test_context();
    arm(&mut app);
    let covers: [fn(&mut App); 4] = [
        |app| app.take_tour().unwrap(),
        |app| app.shell.dialog = Some(overlay::Dialog::Keys),
        |app| app.shell.jump = Some(Default::default()),
        |app| app.action = Some(Action::Dialog(Picker::Open)),
    ];
    for (i, cover) in covers.into_iter().enumerate() {
        cover(&mut app);
        frame(&mut app, &ctx, vec![]);
        frame(&mut app, &ctx, vec![]);
        assert!(stays(&mut app, &ctx));
        click(&mut app, &ctx, "Keep it open");
        assert!(app.shell.closing.is_none(), "cover {i}");
        assert!(app.shell.tour.is_none() && app.picker.is_none());
        assert!(!app.shell.covers(), "cover {i}");
        assert!(app.timer.is_some());
    }
}
