//! Going back and forward between screens, and everything that must not happen
//! on the way.
use super::*;
use crate::visits::Way;
use egui::{Key, Modifiers};
use modelshot_engine::{draft, view::Filter};
use results::Tab;

fn button(app: &mut App, ctx: &Context, button: PointerButton) {
    for pressed in [true, false] {
        let event = Input::PointerButton {
            pos: Pos2::new(600., 400.),
            button,
            pressed,
            modifiers: Modifiers::NONE,
        };
        frame(app, ctx, vec![event]);
    }
    frame(app, ctx, vec![]);
}

fn back(app: &mut App, ctx: &Context) {
    button(app, ctx, PointerButton::Extra1);
}

fn forward(app: &mut App, ctx: &Context) {
    button(app, ctx, PointerButton::Extra2);
}

fn held(app: &mut App, ctx: &Context, key: Key, modifiers: Modifiers, repeat: bool) {
    let press = |pressed, repeat| Input::Key {
        key,
        physical_key: Some(key),
        pressed,
        repeat,
        modifiers,
    };
    frame(app, ctx, vec![press(true, repeat)]);
    if !repeat {
        frame(app, ctx, vec![press(false, false)]);
    }
}

fn go(app: &mut App, ctx: &Context, page: Page) {
    app.navigate(page);
    frame(app, ctx, vec![]);
}

/// Back and forward, as far as the arrows offer them.
fn ways(app: &App) -> [bool; 2] {
    [Way::Back, Way::Forward].map(|way| app.can_go(way))
}

/// Two saved runs, and an app that has them in its history.
fn saved(name: &str) -> (Workspace, App, Context, [PathBuf; 2]) {
    let w = Workspace::new(name);
    let mut app = w.app();
    let (a, b) = modelshot_engine::simulated(17).unwrap();
    let files = [&a, &b].map(|record| app.home.save(record, None).unwrap());
    app.perform(Action::Refresh).unwrap();
    let ctx = test_context();
    frame(&mut app, &ctx, vec![]);
    (w, app, ctx, files)
}

fn open_id(app: &App) -> &str {
    &app.current.as_ref().unwrap().entry.id
}

fn draft(app: &mut App) -> &mut crate::writer::Writing {
    app.library.draft.as_mut().unwrap()
}

#[test]
fn back_leads_to_the_same_tab_filter_and_answer() {
    let (_w, mut app, ctx, [a, b]) = saved("visits-answer");
    assert_eq!(ways(&app), [false, false]);
    app.perform(Action::Pin(a)).unwrap();
    app.perform(Action::CompareWith(b)).unwrap();
    frame(&mut app, &ctx, vec![]);
    let view = app.view().unwrap();
    let rows = view.listed(Filter::All, "replay");
    let chosen = (rows[2].id.clone(), rows[2].attempt);
    app.read(Some(Filter::All), Some(chosen.clone()));
    app.filter = "replay".into();
    frame(&mut app, &ctx, vec![]);
    go(&mut app, &ctx, Page::Settings);
    // Something else is read in between, with choices of its own.
    app.navigate(Page::Inspect);
    app.read(Some(Filter::Ungraded), None);
    app.filter = "other".into();
    frame(&mut app, &ctx, vec![]);
    let shown = |app: &App| {
        let reading = &app.reading;
        assert_eq!(app.page, Page::Compare);
        assert_eq!(reading.tab, Tab::Answers);
        assert_eq!(reading.filter, Some(Filter::All));
        assert_eq!(reading.selected, Some(chosen.clone()));
        assert_eq!(app.filter, "replay");
    };
    back(&mut app, &ctx);
    assert_eq!(app.page, Page::Settings);
    back(&mut app, &ctx);
    shown(&app);
    // The result came before the answers, and the list before that.
    back(&mut app, &ctx);
    assert_eq!((app.page, app.reading.tab), (Page::Compare, Tab::Result));
    back(&mut app, &ctx);
    assert_eq!(app.page, Page::Home);
    assert_eq!(ways(&app), [false, true]);
    back(&mut app, &ctx);
    assert_eq!(app.page, Page::Home);
    // The same way ahead, to its end.
    forward(&mut app, &ctx);
    assert_eq!((app.page, app.reading.tab), (Page::Compare, Tab::Result));
    forward(&mut app, &ctx);
    shown(&app);
    forward(&mut app, &ctx);
    assert_eq!(app.page, Page::Settings);
    forward(&mut app, &ctx);
    assert_eq!((app.page, app.reading.tab), (Page::Inspect, Tab::Answers));
    assert_eq!(app.reading.filter, Some(Filter::Ungraded));
    assert_eq!(app.filter, "other");
    assert_eq!(ways(&app), [true, false]);
    // Another way from the middle ends the one ahead.
    back(&mut app, &ctx);
    go(&mut app, &ctx, Page::Schedule);
    assert_eq!(ways(&app), [true, false]);
    back(&mut app, &ctx);
    assert_eq!(app.page, Page::Settings);
}

#[test]
fn a_filter_an_answer_and_a_search_are_no_steps() {
    let (_w, mut app, ctx, [a, _]) = saved("visits-same");
    app.perform(Action::Open(a)).unwrap();
    frame(&mut app, &ctx, vec![]);
    key(&mut app, &ctx, Key::Num3);
    frame(&mut app, &ctx, vec![]);
    for _ in 0..5 {
        key(&mut app, &ctx, Key::ArrowDown);
    }
    app.reading.filter = Some(Filter::Below);
    app.filter = "a".into();
    frame(&mut app, &ctx, vec![]);
    back(&mut app, &ctx);
    assert_eq!((app.page, app.reading.tab), (Page::Inspect, Tab::Result));
    back(&mut app, &ctx);
    assert_eq!(app.page, Page::Home);
}

/// Both kinds of systems, whatever the test runs on, and the key they hold.
fn systems() -> [(egui::os::OperatingSystem, Modifiers); 2] {
    let command = Modifiers {
        mac_cmd: true,
        command: true,
        ..Modifiers::NONE
    };
    [
        (egui::os::OperatingSystem::Windows, Modifiers::ALT),
        (egui::os::OperatingSystem::Mac, command),
    ]
}

#[test]
fn the_keys_leave_a_text_field_alone_and_the_mouse_does_not_need_to() {
    for (system, own) in systems() {
        let (_w, mut app, ctx, _) = saved("visits-field");
        ctx.set_os(system);
        go(&mut app, &ctx, Page::New);
        app.editor.provider = Provider::Ollama;
        app.editor.name = "two words".into();
        go(&mut app, &ctx, Page::Settings);
        held(&mut app, &ctx, Key::ArrowLeft, own, false);
        assert_eq!(app.page, Page::New);
        held(&mut app, &ctx, Key::ArrowRight, own, false);
        assert_eq!(app.page, Page::Settings);
        // Held down it goes one step.
        for _ in 0..4 {
            held(&mut app, &ctx, Key::ArrowLeft, own, true);
        }
        assert_eq!(app.page, Page::New);
        // AltGr on Windows arrives as both keys, and Shift marks text.
        for other in [Modifiers::CTRL | Modifiers::ALT, Modifiers::NONE] {
            held(&mut app, &ctx, Key::ArrowLeft, other, false);
            assert_eq!(app.page, Page::New, "{other:?}");
        }
        while !ctx.text_edit_focused() {
            key(&mut app, &ctx, Key::Tab);
        }
        let field = ctx.memory(|m| m.focused());
        for direction in [Key::ArrowLeft, Key::ArrowRight] {
            held(&mut app, &ctx, direction, own, false);
            assert_eq!(app.page, Page::New);
            assert_eq!(ctx.memory(|m| m.focused()), field);
        }
        back(&mut app, &ctx);
        assert_eq!(app.page, Page::Home);
        forward(&mut app, &ctx);
        assert_eq!(app.editor.name, "two words");
    }
}

#[test]
fn the_keys_of_some_keyboards_for_this_work_everywhere() {
    let (_w, mut app, ctx, _) = saved("visits-browser-keys");
    go(&mut app, &ctx, Page::Settings);
    held(&mut app, &ctx, Key::BrowserBack, Modifiers::NONE, false);
    assert_eq!(app.page, Page::Home);
    held(&mut app, &ctx, Key::BrowserForward, Modifiers::NONE, false);
    assert_eq!(app.page, Page::Settings);
}

#[test]
fn each_system_leaves_the_key_of_the_other_one_alone() {
    let [(windows, alt), (mac, command)] = systems();
    for (system, other) in [(windows, Modifiers::CTRL), (windows, command), (mac, alt)] {
        let (_w, mut app, ctx, _) = saved("visits-other-key");
        ctx.set_os(system);
        go(&mut app, &ctx, Page::Settings);
        held(&mut app, &ctx, Key::ArrowLeft, other, false);
        assert_eq!(app.page, Page::Settings, "{system:?} {other:?}");
    }
}

#[test]
fn the_arrows_beside_the_name_lead_where_the_mouse_does() {
    let (_w, mut app, ctx, _) = saved("visits-arrows");
    let find = |app: &mut App, part: &str| {
        ctx.enable_accesskit();
        frame(app, &ctx, vec![]);
        let output = frame(app, &ctx, vec![]);
        let tree = output.platform_output.accesskit_update.unwrap();
        let found = tree.nodes.into_iter().find_map(|(_, node)| {
            let name = node.label()?.to_owned();
            let area = node.bounds()?;
            let middle = [(area.x0 + area.x1) / 2., (area.y0 + area.y1) / 2.];
            let middle = Pos2::new(middle[0] as f32, middle[1] as f32) / ctx.pixels_per_point();
            name.contains(part)
                .then(|| (name, middle, node.is_disabled()))
        });
        found.unwrap()
    };
    for ((system, _), keys) in systems().into_iter().zip(["Alt+←", "⌘←"]) {
        ctx.set_os(system);
        let (name, _, off) = find(&mut app, "Go back");
        assert_eq!(name, format!("Go back  ({keys})"));
        assert!(off);
    }
    ctx.set_os(egui::os::OperatingSystem::Windows);
    go(&mut app, &ctx, Page::Settings);
    let (_, at, off) = find(&mut app, "Go back");
    assert!(!off);
    assert!(find(&mut app, "Go forward").2);
    press_at(&mut app, &ctx, WINDOW, at);
    assert_eq!(app.page, Page::Home);
    let (name, at, off) = find(&mut app, "Go forward");
    assert_eq!(name, "Go forward  (Alt+→)");
    assert!(!off);
    press_at(&mut app, &ctx, WINDOW, at);
    assert_eq!(app.page, Page::Settings);
}

#[test]
fn a_form_comes_back_with_its_text_and_without_its_permissions() {
    let (_w, mut app, ctx, _) = saved("visits-form");
    go(&mut app, &ctx, Page::New);
    app.editor.provider = Provider::Anthropic;
    app.editor.name = "example-model".into();
    app.connections
        .enter(Provider::Anthropic, "sk-ant-synthetic-000111222");
    app.page = Page::Confirm { schedule: false };
    frame(&mut app, &ctx, vec![]);
    app.editor.consent = true;
    app.editor.execute = true;
    // The review is a part of its form. Back leads there, like the button.
    back(&mut app, &ctx);
    assert_eq!(app.page, Page::New);
    assert!(!app.editor.consent && !app.editor.execute);
    assert_eq!(ways(&app), [true, false], "never forward to the review");
    forward(&mut app, &ctx);
    assert_eq!(app.page, Page::New);
    app.page = Page::Confirm { schedule: false };
    app.editor.consent = true;
    frame(&mut app, &ctx, vec![]);
    go(&mut app, &ctx, Page::Library);
    back(&mut app, &ctx);
    assert_eq!(app.page, Page::New, "and not in its review");
    assert_eq!(app.editor.name, "example-model");
    assert!(!app.editor.consent && !app.editor.execute && app.job.is_none());
}

#[test]
fn a_recheck_comes_back_as_it_was_left_and_takes_its_baseline_with_it() {
    let (_w, mut app, ctx, [a, b]) = saved("visits-recheck");
    app.perform(Action::Pin(a)).unwrap();
    let pinned = app.baseline.as_ref().unwrap().entry.id.clone();
    app.editor.name = "my own form".into();
    app.perform(Action::Open(b)).unwrap();
    let repeated = open_id(&app).to_owned();
    frame(&mut app, &ctx, vec![]);
    app.perform(Action::Recheck).unwrap();
    frame(&mut app, &ctx, vec![]);
    to_the_form(&mut app, &ctx);
    app.editor.name = "another model".into();
    app.editor.consent = true;
    frame(&mut app, &ctx, vec![]);
    let base = |app: &App| app.baseline.as_ref().unwrap().entry.id.clone();
    assert_eq!(base(&app), repeated);

    go(&mut app, &ctx, Page::Settings);
    assert_eq!(base(&app), pinned);
    back(&mut app, &ctx);
    assert_eq!(app.page, Page::New);
    assert!(app.editor.paired && !app.editor.consent);
    assert_eq!(app.editor.name, "another model");
    assert_eq!(base(&app), repeated);
    // The own form waits behind it, and nobody has pinned anything.
    assert_eq!(app.home.pinned_id().unwrap(), pinned);
    go(&mut app, &ctx, Page::New);
    assert!(!app.editor.paired);
    assert_eq!(app.editor.name, "my own form");
    assert_eq!(base(&app), pinned);
    back(&mut app, &ctx);
    assert_eq!(app.editor.name, "another model");
    back(&mut app, &ctx);
    assert_eq!(app.page, Page::Inspect);
    assert_eq!(open_id(&app), repeated);
    assert_eq!(base(&app), pinned);
    forward(&mut app, &ctx);
    assert_eq!(app.editor.name, "another model");
    assert!(app.job.is_none());
}

#[test]
fn the_form_of_a_schedule_comes_back_unless_another_baseline_is_pinned() {
    let (_w, mut app, ctx, [a, b]) = saved("visits-schedule");
    app.perform(Action::Pin(a)).unwrap();
    go(&mut app, &ctx, Page::Schedule);
    app.editor.name = "another model".into();
    frame(&mut app, &ctx, vec![]);
    go(&mut app, &ctx, Page::Settings);
    back(&mut app, &ctx);
    assert_eq!(app.page, Page::Schedule);
    assert_eq!(app.editor.name, "another model");
    go(&mut app, &ctx, Page::Snapshots);
    app.perform(Action::Pin(b)).unwrap();
    frame(&mut app, &ctx, vec![]);
    back(&mut app, &ctx);
    frame(&mut app, &ctx, vec![]);
    assert_eq!(app.page, Page::Schedule);
    let model = |base: &Opened| base.study().unwrap().run().model.requested.clone();
    assert_eq!(app.editor.name, model(app.baseline.as_ref().unwrap()));
    assert!(app.timer.is_none());
}

#[test]
fn a_run_is_never_repeated_by_going_back_and_forward() {
    let (_w, mut app, ctx, _) = saved("visits-run");
    go(&mut app, &ctx, Page::New);
    app.editor.provider = Provider::Mock;
    app.editor.name = "perfect".into();
    app.page = Page::Confirm { schedule: false };
    frame(&mut app, &ctx, vec![]);
    app.perform(Action::Capture).unwrap();
    // Nothing leads away from a run in progress.
    let limit = Instant::now() + Duration::from_secs(60);
    while app.job.is_some() {
        let page = app.page;
        back(&mut app, &ctx);
        assert!(app.job.is_none() || app.page == page);
        assert!(Instant::now() < limit, "the run did not end");
    }
    frame(&mut app, &ctx, vec![]);
    if app.page != Page::Inspect {
        forward(&mut app, &ctx);
    }
    assert_eq!(app.page, Page::Inspect);
    let runs = app.history.entries.len();
    let done = open_id(&app).to_owned();
    for _ in 0..3 {
        back(&mut app, &ctx);
        assert_eq!(app.page, Page::New);
        assert_eq!(app.editor.name, "perfect");
        back(&mut app, &ctx);
        assert_eq!(app.page, Page::Home);
        forward(&mut app, &ctx);
        forward(&mut app, &ctx);
        assert_eq!((app.page, open_id(&app)), (Page::Inspect, &*done));
        assert!(app.job.is_none());
    }
    app.perform(Action::Refresh).unwrap();
    assert_eq!(app.history.entries.len(), runs);
}

#[test]
fn nothing_moves_while_a_run_or_a_dialog_is_in_front() {
    let (_w, mut app, ctx, [a, _]) = saved("visits-covered");
    app.perform(Action::Open(a)).unwrap();
    frame(&mut app, &ctx, vec![]);
    go(&mut app, &ctx, Page::Settings);
    go(&mut app, &ctx, Page::Inspect);
    let stays = |app: &mut App, what: &str| {
        back(app, &ctx);
        held(app, &ctx, Key::ArrowLeft, Modifiers::ALT, false);
        assert_eq!(app.page, Page::Inspect, "{what}");
    };
    app.shell.dialog = Some(overlay::Dialog::Keys);
    stays(&mut app, "dialog");
    app.shell.dialog = None;
    app.shell.jump = Some(Default::default());
    stays(&mut app, "search");
    app.shell.jump = None;
    let view = app.view().unwrap();
    let row = &view.rows[0];
    app.perform(Action::PrepareReview(row.id.clone(), row.attempt))
        .unwrap();
    app.review.as_mut().unwrap().name = "Somebody".into();
    stays(&mut app, "review");
    assert_eq!(app.review.take().unwrap().name, "Somebody");
    app.perform(Action::Dialog(Picker::Open)).unwrap();
    stays(&mut app, "file dialog");
    app.picker = None;
    back(&mut app, &ctx);
    assert_eq!(app.page, Page::Settings);
}

#[test]
fn a_review_is_read_from_then_on_and_not_the_snapshot_before_it() {
    let (_w, mut app, ctx, [a, _]) = saved("visits-review");
    app.perform(Action::Open(a)).unwrap();
    frame(&mut app, &ctx, vec![]);
    let before = open_id(&app).to_owned();
    app.read(Some(Filter::All), None);
    frame(&mut app, &ctx, vec![]);
    let view = app.view().unwrap();
    let row = &view.rows[0];
    app.perform(Action::PrepareReview(row.id.clone(), row.attempt))
        .unwrap();
    let form = app.review.as_mut().unwrap();
    form.name = "Fixture reviewer".into();
    for mark in &mut form.marks {
        mark.pass = Some(false);
        mark.evidence = "A synthetic reason.".into();
    }
    app.perform(Action::SubmitReview).unwrap();
    frame(&mut app, &ctx, vec![]);
    let reviewed = open_id(&app).to_owned();
    assert_ne!(reviewed, before);
    back(&mut app, &ctx);
    assert_eq!((app.page, app.reading.tab), (Page::Inspect, Tab::Result));
    assert_eq!(open_id(&app), reviewed);
    back(&mut app, &ctx);
    assert_eq!(app.page, Page::Home);
    forward(&mut app, &ctx);
    assert_eq!(open_id(&app), reviewed);
}

#[test]
fn the_example_comes_back_with_its_own_baseline_and_pins_nothing() {
    let (_w, mut app, ctx, [a, _]) = saved("visits-example");
    app.perform(Action::Pin(a)).unwrap();
    let pinned = app.baseline.as_ref().unwrap().entry.id.clone();
    app.perform(Action::Demo).unwrap();
    frame(&mut app, &ctx, vec![]);
    let example = app.baseline.as_ref().unwrap().entry.id.clone();
    assert_ne!(example, pinned);
    go(&mut app, &ctx, Page::Snapshots);
    assert_eq!(app.baseline.as_ref().unwrap().entry.id, pinned);
    back(&mut app, &ctx);
    assert_eq!(app.page, Page::Compare);
    assert_eq!(app.baseline.as_ref().unwrap().entry.id, example);
    assert!(app.comparison.is_some());
    // Between its own pages too, and it goes again with them.
    key(&mut app, &ctx, Key::Num3);
    frame(&mut app, &ctx, vec![]);
    back(&mut app, &ctx);
    assert_eq!(app.reading.tab, Tab::Result);
    assert_eq!(app.baseline.as_ref().unwrap().entry.id, example);
    go(&mut app, &ctx, Page::Settings);
    go(&mut app, &ctx, Page::Schedule);
    assert_eq!(app.baseline.as_ref().unwrap().entry.id, pinned);
    assert_eq!(app.home.pinned_id().unwrap(), pinned);
}

#[test]
fn a_draft_is_never_dropped_for_the_page_before_it() {
    let (_w, mut app, ctx, _) = saved("visits-draft");
    go(&mut app, &ctx, Page::Library);
    app.write_benchmark();
    frame(&mut app, &ctx, vec![]);
    click(&mut app, &ctx, "Short answers");
    frame(&mut app, &ctx, vec![]);
    assert!(app.library.draft.is_some());
    // Nobody has written anything, so the way back shows the question again,
    // and the way ahead the same draft.
    let number = draft(&mut app).number();
    back(&mut app, &ctx);
    assert!(app.library.draft.is_none());
    assert!(visible(&mut app, &ctx).contains("Grading method"));
    back(&mut app, &ctx);
    assert!(visible(&mut app, &ctx).contains("Import question set…"));
    forward(&mut app, &ctx);
    forward(&mut app, &ctx);
    assert_eq!(draft(&mut app).number(), number);

    draft(&mut app).content.name = "Mine".into();
    frame(&mut app, &ctx, vec![]);
    back(&mut app, &ctx);
    assert_eq!(app.page, Page::Home, "past the list, which it hides");
    assert_eq!(draft(&mut app).content.name, "Mine");
    forward(&mut app, &ctx);
    assert_eq!(app.page, Page::Library);
    assert_eq!(draft(&mut app).content.name, "Mine");
    assert_eq!(ways(&app), [true, false]);
}

#[test]
fn a_saved_draft_is_no_stop_any_more() {
    let (_w, mut app, ctx, _) = saved("visits-saved");
    go(&mut app, &ctx, Page::Library);
    app.write_benchmark();
    frame(&mut app, &ctx, vec![]);
    app.library.draft = Some(draft::Draft::example().into());
    draft(&mut app).content.name = "Mine".into();
    frame(&mut app, &ctx, vec![]);
    go(&mut app, &ctx, Page::Settings);
    back(&mut app, &ctx);
    click(&mut app, &ctx, "Save question set");
    frame(&mut app, &ctx, vec![]);
    assert!(app.library.review.is_some(), "{:?}", app.status);
    back(&mut app, &ctx);
    assert!(app.library.draft.is_none() && app.library.review.is_none());
    assert!(visible(&mut app, &ctx).contains("Import question set…"));
    forward(&mut app, &ctx);
    assert_eq!(app.library.review.as_ref().unwrap().name, "Mine");
}

#[test]
fn the_text_on_the_spreadsheet_page_stays() {
    let (_w, mut app, ctx, _) = saved("visits-paste");
    go(&mut app, &ctx, Page::Library);
    app.library.draft = Some(draft::Draft::example().into());
    frame(&mut app, &ctx, vec![]);
    draft(&mut app).pasting(false);
    frame(&mut app, &ctx, vec![]);
    draft(&mut app).pasted("", false, "One?\t1".into());
    frame(&mut app, &ctx, vec![]);
    back(&mut app, &ctx);
    assert!(!draft(&mut app).importing());
    forward(&mut app, &ctx);
    assert!(draft(&mut app).importing());
    assert!(visible(&mut app, &ctx).contains("Add 1 question"));
}

#[test]
fn the_back_of_a_page_and_the_way_back_do_not_lead_to_each_other() {
    let (_w, mut app, ctx, _) = saved("visits-both");
    go(&mut app, &ctx, Page::Library);
    click(&mut app, &ctx, "BIG-Bench Extra Hard");
    frame(&mut app, &ctx, vec![]);
    assert!(app.library.review.is_some());
    click(&mut app, &ctx, "Back");
    frame(&mut app, &ctx, vec![]);
    assert!(app.library.review.is_none());
    back(&mut app, &ctx);
    assert_eq!(app.page, Page::Home);
    forward(&mut app, &ctx);
    forward(&mut app, &ctx);
    assert!(app.library.review.is_some());
    // The page it was opened from need not be the one that its Back shows.
    go(&mut app, &ctx, Page::Settings);
    app.page = Page::Library;
    frame(&mut app, &ctx, vec![]);
    click(&mut app, &ctx, "Back");
    frame(&mut app, &ctx, vec![]);
    assert!(app.library.review.is_none());
    back(&mut app, &ctx);
    assert!(app.library.review.is_some());
    back(&mut app, &ctx);
    assert_eq!(app.page, Page::Settings);
}

#[test]
fn a_shared_benchmark_is_a_stop_and_its_questions_another() {
    let (_w, mut app, ctx, _) = saved("visits-market");
    market::visit(&mut app, &ctx);
    click(&mut app, &ctx, "Dates and calendars");
    frame(&mut app, &ctx, vec![]);
    let entry = |app: &App| app.market.open.as_ref().map(|e| e.title.clone());
    let title = entry(&app).unwrap();
    click(&mut app, &ctx, "View all questions");
    market::wait(&mut app, &ctx);
    assert_eq!(app.page, Page::Library);
    let pack = app.library.review.clone().unwrap();
    back(&mut app, &ctx);
    assert_eq!((app.page, entry(&app)), (Page::Marketplace, Some(title)));
    back(&mut app, &ctx);
    assert_eq!((app.page, entry(&app)), (Page::Marketplace, None));
    back(&mut app, &ctx);
    assert_eq!(app.page, Page::Home);
    for _ in 0..3 {
        forward(&mut app, &ctx);
    }
    assert_eq!(app.library.review, Some(pack));
    // Its own Back leads to the same place.
    click(&mut app, &ctx, "Back");
    frame(&mut app, &ctx, vec![]);
    assert_eq!(app.page, Page::Marketplace);
    back(&mut app, &ctx);
    assert_eq!((app.page, entry(&app)), (Page::Marketplace, None));
}

#[test]
fn the_manual_in_the_place_of_a_page_is_a_stop() {
    let (_w, mut app, ctx, _) = saved("visits-manual");
    go(&mut app, &ctx, Page::New);
    app.editor.provider = Provider::Anthropic;
    app.editor.name = "example-model".into();
    app.page = Page::Confirm { schedule: false };
    frame(&mut app, &ctx, vec![]);
    app.editor.consent = true;
    frame(&mut app, &ctx, vec![]);
    // A section comes into view within a few frames.
    let settle = |app: &mut App| {
        for _ in 0..4 {
            frame(app, &ctx, vec![]);
        }
    };
    app.shell.book.toggle_page();
    settle(&mut app);
    let first = app.shell.book.place;
    let second = Topic::Schedule.place().unwrap();
    assert_ne!(first, second);
    app.shell.book.read(second);
    settle(&mut app);
    back(&mut app, &ctx);
    assert!(app.shell.book.is_page());
    assert_eq!(app.shell.book.place.chapter, first.chapter);
    settle(&mut app);
    // Reading never touches what lies below, not even a permission.
    back(&mut app, &ctx);
    assert!(!app.shell.book.is_open());
    assert_eq!(app.page, Page::Confirm { schedule: false });
    assert!(app.editor.consent);
    forward(&mut app, &ctx);
    forward(&mut app, &ctx);
    assert_eq!(app.shell.book.place, second);
    // Closed, it leaves no stop between the page and the one before it.
    app.close_book(&ctx);
    frame(&mut app, &ctx, vec![]);
    back(&mut app, &ctx);
    assert_eq!(app.page, Page::New);
    back(&mut app, &ctx);
    assert_eq!(app.page, Page::Home);
}

#[test]
fn over_the_manual_beside_a_page_the_mouse_turns_the_manual() {
    let (_w, mut app, ctx, _) = saved("visits-beside");
    go(&mut app, &ctx, Page::Settings);
    app.shell.book.read(Topic::Settings.place().unwrap());
    frame(&mut app, &ctx, vec![]);
    let first = app.shell.book.here();
    app.shell.book.read(Topic::Schedule.place().unwrap());
    frame(&mut app, &ctx, vec![]);
    let over = Input::PointerMoved(Pos2::new(WINDOW.x - 60., 400.));
    let press = |app: &mut App, x: f32| {
        let press = Input::PointerButton {
            pos: Pos2::new(x, 400.),
            button: PointerButton::Extra1,
            pressed: true,
            modifiers: Modifiers::NONE,
        };
        frame(
            app,
            &ctx,
            vec![Input::PointerMoved(Pos2::new(x, 400.)), press],
        );
        frame(app, &ctx, vec![]);
    };
    frame(&mut app, &ctx, vec![over]);
    press(&mut app, WINDOW.x - 60.);
    assert_eq!(app.shell.book.place, first);
    assert_eq!(app.page, Page::Settings);
    // Its pages are used up, so the window goes back. It stays open.
    press(&mut app, WINDOW.x - 60.);
    assert_eq!(app.page, Page::Home);
    assert!(app.shell.book.is_open());
}

#[test]
fn the_tour_leaves_no_steps_of_its_own() {
    let (_w, mut app, ctx, [a, _]) = saved("visits-tour");
    app.perform(Action::Open(a)).unwrap();
    frame(&mut app, &ctx, vec![]);
    app.perform(Action::Recheck).unwrap();
    frame(&mut app, &ctx, vec![]);
    to_the_form(&mut app, &ctx);
    app.editor.name = "another model".into();
    frame(&mut app, &ctx, vec![]);
    app.action = Some(Action::Tour);
    for _ in 0..4 {
        frame(&mut app, &ctx, vec![]);
        key(&mut app, &ctx, Key::Enter);
    }
    key(&mut app, &ctx, Key::Escape);
    frame(&mut app, &ctx, vec![]);
    frame(&mut app, &ctx, vec![]);
    assert!(app.shell.tour.is_none());
    while app.page != Page::New {
        assert!(app.can_go(Way::Back));
        back(&mut app, &ctx);
    }
    assert_eq!(app.editor.name, "another model");
    back(&mut app, &ctx);
    assert_eq!(app.page, Page::Inspect);
    back(&mut app, &ctx);
    assert_eq!(app.page, Page::Home);
    assert!(!app.can_go(Way::Back));
}

#[test]
fn the_keys_for_back_and_forward_do_not_turn_the_tour() {
    for (system, own) in systems() {
        let w = Workspace::new("visits-tour-keys");
        let mut app = w.app();
        let ctx = test_context();
        ctx.set_os(system);
        click(&mut app, &ctx, "Take the tour");
        key(&mut app, &ctx, Key::ArrowRight);
        frame(&mut app, &ctx, vec![]);
        assert!(visible(&mut app, &ctx).contains("2 of 8"));
        for arrow in [Key::ArrowLeft, Key::ArrowRight] {
            held(&mut app, &ctx, arrow, own, false);
            frame(&mut app, &ctx, vec![]);
            assert!(visible(&mut app, &ctx).contains("2 of 8"), "{system:?}");
        }
        key(&mut app, &ctx, Key::ArrowLeft);
        frame(&mut app, &ctx, vec![]);
        assert!(visible(&mut app, &ctx).contains("1 of 8"));
    }
}

#[test]
fn a_snapshot_that_comes_back_has_the_present_name_of_its_file() {
    let (_w, mut app, ctx, [a, b]) = saved("visits-renamed");
    app.perform(Action::Open(a.clone())).unwrap();
    app.reading.tab = Tab::Details;
    frame(&mut app, &ctx, vec![]);
    app.perform(Action::Open(b)).unwrap();
    frame(&mut app, &ctx, vec![]);
    let renamed = a.with_file_name("renamed.modelshot");
    std::fs::rename(&a, &renamed).unwrap();
    app.perform(Action::Refresh).unwrap();
    back(&mut app, &ctx);
    assert!(visible(&mut app, &ctx).contains("renamed.modelshot"));
    let open = app.current.clone().unwrap();
    assert_eq!(open.entry.path, a);
    app.perform(Action::Pin(app.file_of(&open.entry).into()))
        .unwrap();
    assert_eq!(app.baseline.as_ref().unwrap().entry.path, renamed);
}

#[test]
fn the_history_does_not_grow_without_end() {
    let (_w, mut app, ctx, _) = saved("visits-many");
    for _ in 0..40 {
        go(&mut app, &ctx, Page::Settings);
        go(&mut app, &ctx, Page::Library);
    }
    let mut steps = 0;
    while app.can_go(Way::Back) {
        back(&mut app, &ctx);
        steps += 1;
    }
    assert_eq!(steps, 50);
}

/// Open the manual in the place of the page.
fn book(app: &mut App, ctx: &Context) {
    app.shell.book.toggle_page();
    settle(app, ctx);
    assert!(app.shell.book.is_page());
}

fn settle(app: &mut App, ctx: &Context) {
    for _ in 0..4 {
        frame(app, ctx, vec![]);
    }
}

fn model(app: &mut App, ctx: &Context, name: &str) {
    app.editor.name = name.into();
    frame(app, ctx, vec![]);
}

/// Grade the first answer of the snapshot by hand, which saves another one.
fn grade(app: &mut App, ctx: &Context) {
    let row = &app.view().unwrap().rows[0];
    let (id, attempt) = (row.id.clone(), row.attempt);
    app.perform(Action::PrepareReview(id, attempt)).unwrap();
    let form = app.review.as_mut().unwrap();
    form.name = "Fixture reviewer".into();
    for mark in &mut form.marks {
        mark.pass = Some(false);
        mark.evidence = "A synthetic reason.".into();
    }
    app.perform(Action::SubmitReview).unwrap();
    frame(app, ctx, vec![]);
}

#[test]
fn a_recheck_goes_on_after_a_look_at_its_snapshot() {
    let (_w, mut app, ctx, [a, _]) = saved("visits-look");
    app.perform(Action::Open(a)).unwrap();
    frame(&mut app, &ctx, vec![]);
    click(&mut app, &ctx, "Check again");
    frame(&mut app, &ctx, vec![]);
    to_the_form(&mut app, &ctx);
    model(&mut app, &ctx, "half filled");
    app.editor.execute = true;
    back(&mut app, &ctx);
    // Another page ends the way forward, and the button leads to the form.
    key(&mut app, &ctx, Key::Num3);
    frame(&mut app, &ctx, vec![]);
    assert_eq!(ways(&app), [true, false]);
    click(&mut app, &ctx, "Check again");
    frame(&mut app, &ctx, vec![]);
    assert_eq!(app.page, Page::New);
    assert_eq!(app.editor.name, "half filled");
    assert!(!app.editor.execute);
    // It repeats the snapshot with the grades that were added meanwhile.
    back(&mut app, &ctx);
    grade(&mut app, &ctx);
    let graded = open_id(&app).to_owned();
    forward(&mut app, &ctx);
    assert_eq!(app.page, Page::New);
    assert_eq!(app.editor.name, "half filled");
    assert_eq!(app.baseline.as_ref().unwrap().entry.id, graded);
}

#[test]
fn a_recheck_and_a_schedule_of_one_baseline_keep_their_own_forms() {
    let (_w, mut app, ctx, [a, _]) = saved("visits-two-forms");
    app.perform(Action::Pin(a.clone())).unwrap();
    app.perform(Action::Open(a)).unwrap();
    frame(&mut app, &ctx, vec![]);
    click(&mut app, &ctx, "Check again");
    frame(&mut app, &ctx, vec![]);
    to_the_form(&mut app, &ctx);
    model(&mut app, &ctx, "for the recheck");
    book(&mut app, &ctx);
    go(&mut app, &ctx, Page::Schedule);
    model(&mut app, &ctx, "for the schedule");
    for _ in 0..2 {
        back(&mut app, &ctx);
        assert!(app.shell.book.is_page());
        back(&mut app, &ctx);
        assert_eq!(app.page, Page::New);
        assert_eq!(app.editor.name, "for the recheck");
        forward(&mut app, &ctx);
        forward(&mut app, &ctx);
        assert_eq!(app.page, Page::Schedule);
        assert_eq!(app.editor.name, "for the schedule");
    }
    // The page that is open already keeps its form, also below the manual.
    go(&mut app, &ctx, Page::Schedule);
    assert_eq!(app.editor.name, "for the schedule");
    book(&mut app, &ctx);
    go(&mut app, &ctx, Page::Schedule);
    assert!(!app.shell.book.is_open());
    assert_eq!(app.editor.name, "for the schedule");
}

#[test]
fn the_form_of_a_run_is_never_taken_for_a_schedule() {
    let (_w, mut app, ctx, [a, _]) = saved("visits-run-form");
    app.perform(Action::Open(a)).unwrap();
    frame(&mut app, &ctx, vec![]);
    click(&mut app, &ctx, "Check again");
    frame(&mut app, &ctx, vec![]);
    to_the_form(&mut app, &ctx);
    app.editor.provider = Provider::Mock;
    model(&mut app, &ctx, "regressed");
    app.perform(Action::Capture).unwrap();
    runs::wait(&mut app);
    frame(&mut app, &ctx, vec![]);
    assert_eq!(app.page, Page::Compare);
    back(&mut app, &ctx);
    assert_eq!(app.editor.name, "regressed");
    back(&mut app, &ctx);
    // The run made its snapshot the baseline, which the schedule repeats too.
    go(&mut app, &ctx, Page::Schedule);
    assert_ne!(app.editor.name, "regressed");
}

#[test]
fn a_result_comes_back_with_the_baseline_of_its_run() {
    let (_w, mut app, ctx, [a, b]) = saved("visits-meanwhile");
    app.perform(Action::Open(a)).unwrap();
    frame(&mut app, &ctx, vec![]);
    let base = open_id(&app).to_owned();
    click(&mut app, &ctx, "Check again");
    frame(&mut app, &ctx, vec![]);
    to_the_form(&mut app, &ctx);
    app.editor.provider = Provider::Mock;
    model(&mut app, &ctx, "regressed");
    app.perform(Action::Capture).unwrap();
    // Another program chooses a baseline while the run is in flight.
    let other = Opened::load(b).unwrap().entry.id;
    app.home.pin(Some(&other)).unwrap();
    runs::wait(&mut app);
    frame(&mut app, &ctx, vec![]);
    let id = |app: &App| app.baseline.as_ref().unwrap().entry.id.clone();
    let shown = |app: &App| (app.page, id(app), app.comparison.is_some());
    assert_eq!(shown(&app), (Page::Compare, base.clone(), true));
    go(&mut app, &ctx, Page::Settings);
    back(&mut app, &ctx);
    assert_eq!(shown(&app), (Page::Compare, base, true));
    forward(&mut app, &ctx);
    assert_eq!(app.home.pinned_id(), Some(other));
}

#[test]
fn an_answer_found_by_the_search_leaves_the_schedule_as_it_was() {
    let (_w, mut app, ctx, [a, b]) = saved("visits-found");
    app.perform(Action::Pin(a)).unwrap();
    app.perform(Action::Open(b)).unwrap();
    frame(&mut app, &ctx, vec![]);
    go(&mut app, &ctx, Page::Schedule);
    model(&mut app, &ctx, "for the schedule");
    let id = app.view().unwrap().rows[0].id.clone();
    let command = Modifiers::COMMAND | Modifiers::CTRL;
    held(&mut app, &ctx, Key::F, command, false);
    frame(&mut app, &ctx, vec![Input::Text(id)]);
    frame(&mut app, &ctx, vec![]);
    key(&mut app, &ctx, Key::Enter);
    frame(&mut app, &ctx, vec![]);
    assert_eq!((app.page, app.reading.tab), (Page::Inspect, Tab::Answers));
    click(&mut app, &ctx, "Check again");
    frame(&mut app, &ctx, vec![]);
    back(&mut app, &ctx);
    assert_eq!(app.page, Page::Inspect);
    back(&mut app, &ctx);
    assert_eq!(app.page, Page::Schedule);
    assert_eq!(app.editor.name, "for the schedule");
}

#[test]
fn an_empty_draft_does_not_cut_the_way_forward_short() {
    let (_w, mut app, ctx, _) = saved("visits-empty-draft");
    go(&mut app, &ctx, Page::Library);
    app.write_benchmark();
    frame(&mut app, &ctx, vec![]);
    click(&mut app, &ctx, "Edit an example");
    frame(&mut app, &ctx, vec![]);
    go(&mut app, &ctx, Page::Settings);
    go(&mut app, &ctx, Page::Library);
    let steps = |app: &mut App, way| {
        let mut steps = 0;
        while app.can_go(way) {
            app.go(&ctx, way);
            frame(app, &ctx, vec![]);
            steps += 1;
        }
        steps
    };
    assert_eq!(steps(&mut app, Way::Back), 5);
    assert_eq!(steps(&mut app, Way::Forward), 5);
    assert!(app.library.draft.is_some());
}

#[test]
fn a_benchmark_leads_to_its_list_after_a_look_at_its_editor() {
    let (_w, mut app, ctx, _) = saved("visits-look-editor");
    go(&mut app, &ctx, Page::Library);
    click(&mut app, &ctx, "BIG-Bench Extra Hard");
    frame(&mut app, &ctx, vec![]);
    click(&mut app, &ctx, "Edit");
    frame(&mut app, &ctx, vec![]);
    assert!(app.library.draft.is_some());
    back(&mut app, &ctx);
    assert!(app.library.review.is_some());
    click(&mut app, &ctx, "Back");
    frame(&mut app, &ctx, vec![]);
    assert!(app.library.review.is_none());
    assert!(visible(&mut app, &ctx).contains("Import question set…"));
}

#[test]
fn a_discarded_draft_leaves_no_older_reading_in_the_way() {
    let (_w, mut app, ctx, [a, _]) = saved("visits-discarded");
    app.perform(Action::Open(a)).unwrap();
    frame(&mut app, &ctx, vec![]);
    let view = app.view().unwrap();
    let answer = |at: usize| (view.rows[at].id.clone(), view.rows[at].attempt);
    app.read(Some(Filter::All), Some(answer(0)));
    frame(&mut app, &ctx, vec![]);
    app.library.draft = Some(draft::Draft::example().into());
    go(&mut app, &ctx, Page::Library);
    draft(&mut app).content.name = "Mine".into();
    frame(&mut app, &ctx, vec![]);
    go(&mut app, &ctx, Page::Inspect);
    app.read(Some(Filter::All), Some(answer(5)));
    frame(&mut app, &ctx, vec![]);
    go(&mut app, &ctx, Page::Library);
    click(&mut app, &ctx, "Back");
    click(&mut app, &ctx, "Discard draft");
    frame(&mut app, &ctx, vec![]);
    // The same answers lie on both sides of the draft that is gone.
    back(&mut app, &ctx);
    assert_eq!(app.reading.selected, Some(answer(5)));
    back(&mut app, &ctx);
    assert_eq!(app.reading.tab, Tab::Result);
    forward(&mut app, &ctx);
    assert_eq!(app.reading.selected, Some(answer(5)));
}

#[test]
fn each_form_to_publish_comes_back_unconfirmed() {
    use crate::community::View;
    let (_w, mut app, ctx, _) = saved("visits-publish");
    // Nobody answers there, and nothing here waits for an answer.
    let nobody = modelshot_engine::catalog::Source::parse("http://127.0.0.1:9/v1").unwrap();
    app.market.source = Some(nobody.clone());
    app.market.desk.connect(nobody.service(), &app.home);
    app.market.desk.session = Some(community::session("ada"));
    // Two edits of the same version.
    let mut one = draft::Draft::example();
    let first = one.pack().unwrap();
    one.content.questions.pop();
    let second = one.pack().unwrap();
    for (pack, title) in [(first, "The first one"), (second, "The second one")] {
        go(&mut app, &ctx, Page::Library);
        app.library.preview(pack.clone(), Default::default());
        frame(&mut app, &ctx, vec![]);
        app.publish(pack);
        let form = app.market.desk.form.as_mut().unwrap();
        form.describe(title);
        form.confirm("2026-12-22");
        frame(&mut app, &ctx, vec![]);
    }
    let shown = |app: &App| {
        assert_eq!(app.market.desk.view, Some(View::Publish));
        let form = app.market.desk.form.as_ref().unwrap();
        (form.facts().0.to_owned(), form.confirmed())
    };
    go(&mut app, &ctx, Page::Settings);
    back(&mut app, &ctx);
    assert_eq!(shown(&app), ("The second one".into(), false));
    while app.page != Page::Marketplace || shown(&app).0 != "The first one" {
        assert!(app.can_go(Way::Back));
        back(&mut app, &ctx);
    }
    assert!(!shown(&app).1);
}

#[test]
fn what_the_marketplace_no_longer_shows_is_no_stop() {
    use crate::community::View;
    use serde_json::{Value, json};
    let w = Workspace::new("visits-withdrawn");
    let ctx = test_context();
    let boss = Arc::new(AtomicBool::new(true));
    let gone = Arc::new(AtomicBool::new(false));
    let (moderator, withdrawn) = (boss.clone(), gone.clone());
    let place = community::Place::new(Box::new(move |what, _| {
        let boss = moderator.load(Ordering::Relaxed);
        match what {
            "GET index.json" => {
                let mut list: Value = serde_json::from_str(&community::index("someone")).unwrap();
                if withdrawn.load(Ordering::Relaxed) {
                    let entries = list["entries"].as_array_mut().unwrap();
                    entries.retain(|entry| entry["name"] != "read-sql");
                }
                (200, list.to_string())
            }
            "GET me" => {
                let mut profile = community::profile_of(if boss { "boss" } else { "bob" });
                profile["moderator"] = boss.into();
                (200, profile.to_string())
            }
            "GET moderation" => (200, json!({ "waiting": [], "reports": [] }).to_string()),
            what if what.starts_with("GET listings") => (404, "{}".into()),
            what if what.starts_with("GET") => {
                let none = json!({ "counts": [0, 0, 0, 0, 0], "ratings": [] });
                (200, none.to_string())
            }
            _ => (200, "{}".into()),
        }
    }));
    let mut app = community::visit(&place, &w, &ctx);
    app.market.open = Some(app.market.named("read-sql"));
    market::wait(&mut app, &ctx);
    go(&mut app, &ctx, Page::Marketplace);
    assert!(app.can_go(Way::Back));
    gone.store(true, Ordering::Relaxed);
    click(&mut app, &ctx, "Refresh");
    market::wait(&mut app, &ctx);
    back(&mut app, &ctx);
    assert!(app.market.open.is_none(), "a benchmark that is withdrawn");

    // What a moderator read is closed to the next account.
    go(&mut app, &ctx, Page::Marketplace);
    app.market.desk.adopt(community::session("boss"));
    let App { market, home, .. } = &mut app;
    market.desk.open(View::Account, home);
    market::wait(&mut app, &ctx);
    let App { market, home, .. } = &mut app;
    market.desk.open(View::Moderation, home);
    market::wait(&mut app, &ctx);
    assert_eq!(app.market.desk.view, Some(View::Moderation));
    go(&mut app, &ctx, Page::Settings);
    back(&mut app, &ctx);
    assert_eq!(app.market.desk.view, Some(View::Moderation));
    boss.store(false, Ordering::Relaxed);
    app.market.desk.adopt(community::session("bob"));
    for way in [Way::Back, Way::Forward] {
        while app.can_go(way) {
            app.go(&ctx, way);
            market::wait(&mut app, &ctx);
            assert_ne!(app.market.desk.view, Some(View::Moderation));
        }
    }
}

/// One press of a button at a place of a window of this size.
fn side(app: &mut App, ctx: &Context, size: Vec2, pos: Pos2, button: PointerButton) {
    let press = |pressed| Input::PointerButton {
        pos,
        button,
        pressed,
        modifiers: Modifiers::NONE,
    };
    frame_at(app, ctx, size, vec![Input::PointerMoved(pos)]);
    frame_at(app, ctx, size, vec![press(true)]);
    frame_at(app, ctx, size, vec![press(false)]);
    for _ in 0..4 {
        frame_at(app, ctx, size, vec![]);
    }
}

#[test]
fn a_manual_above_a_small_window_goes_forward_too() {
    let (_w, mut app, ctx, _) = saved("visits-floating");
    let small = vec2(880., 600.);
    let at = Pos2::new(700., 300.);
    app.navigate(Page::Settings);
    let read = |app: &mut App, topic: Topic| {
        app.shell.book.read(topic.place().unwrap());
        for _ in 0..4 {
            frame_at(app, &ctx, small, vec![]);
        }
        app.shell.book.here()
    };
    let first = read(&mut app, Topic::Settings);
    let second = read(&mut app, Topic::Schedule);
    assert!(app.floating(&ctx));
    let press = |app: &mut App, button| {
        side(app, &ctx, small, at, button);
        assert_eq!(app.page, Page::Settings);
        app.shell.book.here()
    };
    assert_eq!(press(&mut app, PointerButton::Extra1), first);
    assert_eq!(press(&mut app, PointerButton::Extra2), second);
    assert_eq!(press(&mut app, PointerButton::Extra1), first);
    // Another section ends the way forward, like in a browser.
    let third = read(&mut app, Topic::Provider);
    assert_eq!(press(&mut app, PointerButton::Extra2), third);

    // Nothing turns behind the question before the window closes.
    app.library.draft = Some(draft::Draft::example().into());
    draft(&mut app).content.name = "Mine".into();
    app.shell.closing = Some(crate::shell::Closing::Asked(None));
    assert_eq!(press(&mut app, PointerButton::Extra1), third);
    assert!(app.shell.closing.is_some());
}

#[test]
fn tab_reaches_the_arrows_in_reading_order() {
    let (_w, mut app, ctx, _) = saved("visits-tab");
    go(&mut app, &ctx, Page::Settings);
    go(&mut app, &ctx, Page::Library);
    back(&mut app, &ctx);
    let mut found: Vec<Rect> = Vec::new();
    for _ in 0..3 {
        key(&mut app, &ctx, Key::Tab);
        frame(&mut app, &ctx, vec![]);
        let id = ctx.memory(|m| m.focused()).unwrap();
        found.push(ctx.read_response(id).unwrap().rect);
    }
    // Go back, Go forward and the button of the sidebar, side by side.
    for pair in found.windows(2) {
        assert!(pair[0].right() <= pair[1].left() + 0.1, "{found:?}");
        assert_eq!(pair[0].center().y, pair[1].center().y);
    }
    // The left edge of the last one belongs to it.
    let edge = Pos2::new(found[2].left() + 2., found[2].center().y);
    press_at(&mut app, &ctx, WINDOW, edge);
    frame(&mut app, &ctx, vec![]);
    assert!(app.rail(&ctx));
    assert_eq!(app.page, Page::Settings);
}

#[test]
fn very_large_text_comes_back_where_it_was_read() {
    let (_w, mut app, ctx, _) = saved("visits-large");
    // The window of the other tests with the text at 200 percent.
    let size = vec2(580., 407.);
    let lines = |app: &mut App| {
        for _ in 0..4 {
            frame_at(app, &ctx, size, vec![]);
        }
        let output = frame_at(app, &ctx, size, vec![]);
        let texts = output.shapes.into_iter().filter_map(|s| match s.shape {
            Shape::Text(t) if s.clip_rect.intersects(t.visual_bounding_rect()) => {
                Some((t.galley.text().to_owned(), t.pos.y.round() as i32))
            }
            _ => None,
        });
        texts.collect::<Vec<_>>()
    };
    let open = |app: &mut App, page: Page| {
        app.navigate(page);
        for _ in 0..3 {
            frame_at(app, &ctx, size, vec![]);
        }
    };
    open(&mut app, Page::Settings);
    for _ in 0..6 {
        turn_wheel(&mut app, &ctx, size, -200.);
    }
    let read = lines(&mut app);
    open(&mut app, Page::New);
    turn_wheel(&mut app, &ctx, size, -200.);
    side(
        &mut app,
        &ctx,
        size,
        Pos2::new(300., 200.),
        PointerButton::Extra1,
    );
    assert_eq!(app.page, Page::Settings);
    // The hint of an arrow and what the pointer lights up are not compared.
    assert_eq!(lines(&mut app), read);
    // A page that is opened for the first time begins at its top.
    open(&mut app, Page::Schedule);
    let page = lines(&mut app);
    let title = |(text, y): &(String, i32)| text == "Schedule checks" && (0..60).contains(y);
    assert!(page.iter().any(title), "{page:?}");
}
