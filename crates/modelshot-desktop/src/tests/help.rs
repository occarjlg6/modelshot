//! Asking about an option: with Ctrl and a click, with its sign and with F1.
//! A question opens the exact section and changes nothing else.
use super::*;
use crate::guide::Shape as Room;
use crate::help::{Kind, Target, Topic, targets};
use egui::{Key, Modifiers};
use modelshot_guide::manual;

const SMALL: Vec2 = vec2(880., 600.);

fn section(app: &App) -> &'static str {
    let guide = &app.shell.guide;
    let shown = guide
        .is_open()
        .then(|| manual().section(guide.place))
        .flatten();
    shown.map_or("", |s| &s.title)
}

/// Where a text is painted, the last one if it is there more than once.
fn find(app: &mut App, ctx: &Context, size: Vec2, wanted: &str) -> Rect {
    frame_at(app, ctx, size, vec![]);
    let output = frame_at(app, ctx, size, vec![]);
    let found = output.shapes.iter().rev().find_map(|s| match &s.shape {
        Shape::Text(t) if t.galley.text() == wanted => Some(t.visual_bounding_rect()),
        _ => None,
    });
    found.unwrap_or_else(|| panic!("no {wanted:?} on {:?}", app.page))
}

/// A click at a point with Ctrl held, as the window system reports it.
fn ask_at(app: &mut App, ctx: &Context, size: Vec2, pos: Pos2) {
    let held = Modifiers::COMMAND;
    let control = |pressed| Input::Key {
        key: Key::ControlLeft,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: if pressed { held } else { Modifiers::NONE },
    };
    let button = |pressed| Input::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: held,
    };
    let start = vec![
        Input::PointerMoved(pos),
        Input::ModifiersChanged(held),
        control(true),
        button(true),
    ];
    frame_at(app, ctx, size, start);
    frame_at(app, ctx, size, vec![button(false)]);
    let end = vec![Input::ModifiersChanged(Modifiers::NONE), control(false)];
    frame_at(app, ctx, size, end);
}

fn ask(app: &mut App, ctx: &Context, wanted: &str) {
    let area = find(app, ctx, WINDOW, wanted);
    ask_at(app, ctx, WINDOW, area.center());
}

fn sign(ctx: &Context, topic: Topic) -> Target {
    let all = targets(ctx);
    let found = all
        .iter()
        .find(|t| t.topic == topic && t.kind == Kind::Sign);
    *found.unwrap_or_else(|| panic!("no sign for {topic:?}"))
}

fn paid_review(app: &mut App) {
    app.editor.provider = Provider::Anthropic;
    app.editor.name = "example-model".into();
    app.page = Page::Confirm { schedule: false };
    *app.editor.temporary = "sk-synthetic-000111222".into();
}

#[test]
fn asking_about_permission_or_the_start_of_a_run_gives_and_starts_nothing() {
    let w = Workspace::new("ask");
    let mut app = w.app();
    let ctx = test_context();
    paid_review(&mut app);
    let consent = "I authorize sending these prompts and paying for this run.";
    ask(&mut app, &ctx, consent);
    assert_eq!(section(&app), "Authorize a run");
    assert!(!app.editor.consent && app.job.is_none());
    assert_eq!(app.page, Page::Confirm { schedule: false });
    assert_eq!(app.editor.temporary.as_str(), "sk-synthetic-000111222");
    // The same click without Ctrl is an ordinary one again.
    let area = find(&mut app, &ctx, WINDOW, consent);
    press_at(&mut app, &ctx, WINDOW, area.center());
    assert!(app.editor.consent);
    // The main action can be asked about while it could be used.
    ask(&mut app, &ctx, "Capture snapshot");
    assert!(app.editor.consent && app.job.is_none(), "{:?}", app.status);
    assert!(app.shell.guide.is_open());
    assert_eq!(app.page, Page::Confirm { schedule: false });
}

#[test]
fn asking_about_a_choice_does_not_choose_it() {
    let w = Workspace::new("choice");
    let mut app = w.app();
    let ctx = test_context();
    app.page = Page::New;
    for (words, expected) in [
        ("OpenRouter", "Provider"),
        ("Some incorrect", "Simulated responses"),
        ("Thorough", "Benchmark size"),
        ("Advanced settings", "Advanced settings"),
        ("Capture snapshot", "New snapshot"),
        ("Snapshots", "Snapshots page"),
    ] {
        ask(&mut app, &ctx, words);
        assert_eq!(section(&app), expected, "{words}");
        app.shell.guide.close();
    }
    assert_eq!(app.page, Page::New);
    assert_eq!(app.editor.provider, Provider::Mock);
    assert_eq!(app.editor.name, "perfect");
    assert!(app.job.is_none());
}

#[test]
fn a_sign_opens_its_section_beside_the_form_and_typing_goes_on() {
    let w = Workspace::new("sign");
    let mut app = w.app();
    let ctx = test_context();
    app.page = Page::New;
    app.editor.provider = Provider::Openrouter;
    app.editor.name = "example-lab/model".into();
    frame(&mut app, &ctx, vec![]);
    frame(&mut app, &ctx, vec![]);
    let at = sign(&ctx, Topic::Model).rect.center();
    press_at(&mut app, &ctx, WINDOW, at);
    frame(&mut app, &ctx, vec![]);
    assert_eq!(section(&app), "Model identifier");
    assert!(matches!(app.guide_shape(WINDOW.x), Room::Docked(_)));
    // The form is still there and takes what is typed.
    let field = find(&mut app, &ctx, WINDOW, "example-lab/model");
    press_at(&mut app, &ctx, WINDOW, field.right_center());
    frame(&mut app, &ctx, vec![Input::Text("-2".into())]);
    assert_eq!(app.editor.name.len(), "example-lab/model-2".len());
    assert!(app.shell.guide.is_open());
    key(&mut app, &ctx, Key::Escape);
    assert!(!app.shell.guide.is_open());
    assert_eq!(app.page, Page::New);
}

#[test]
fn f1_explains_the_control_in_use_or_the_page() {
    let w = Workspace::new("f1");
    let mut app = w.app();
    let ctx = test_context();
    for (page, expected) in [
        (Page::Snapshots, "Your first five minutes"),
        (Page::New, "New snapshot"),
        (Page::Schedule, "Schedule"),
        (Page::Library, "Benchmarks page"),
    ] {
        app.page = page;
        frame(&mut app, &ctx, vec![]);
        frame(&mut app, &ctx, vec![]);
        key(&mut app, &ctx, Key::F1);
        assert_eq!(section(&app), expected, "{page:?}");
        app.shell.guide.close();
    }
    // The control that the keyboard is on.
    app.page = Page::New;
    app.editor.provider = Provider::Openrouter;
    app.editor.name = "example-lab/model".into();
    let field = find(&mut app, &ctx, WINDOW, "example-lab/model");
    press_at(&mut app, &ctx, WINDOW, field.center());
    frame(&mut app, &ctx, vec![]);
    key(&mut app, &ctx, Key::F1);
    assert_eq!(section(&app), "Model identifier");
}

#[test]
fn in_a_small_window_the_manual_covers_the_page_and_gives_the_keyboard_back() {
    let w = Workspace::new("small");
    let mut app = w.app();
    let ctx = test_context();
    app.page = Page::New;
    app.editor.provider = Provider::Openrouter;
    app.editor.name = "example-lab/model".into();
    let field = find(&mut app, &ctx, SMALL, "example-lab/model");
    press_at(&mut app, &ctx, SMALL, field.center());
    frame_at(&mut app, &ctx, SMALL, vec![]);
    let used = ctx.memory(|m| m.focused());
    assert!(used.is_some());
    ask_at(&mut app, &ctx, SMALL, field.center());
    frame_at(&mut app, &ctx, SMALL, vec![]);
    assert_eq!(section(&app), "Model identifier");
    assert!(matches!(app.guide_shape(SMALL.x), Room::Floating(_)));
    // The page below neither reacts to a shortcut nor to a click.
    let snapshots = Input::Key {
        key: Key::Num1,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::COMMAND,
    };
    frame_at(&mut app, &ctx, SMALL, vec![snapshots]);
    assert_eq!(app.page, Page::New);
    // A click beside the manual closes it, like any dialog.
    press_at(&mut app, &ctx, SMALL, Pos2::new(200., 200.));
    for _ in 0..3 {
        frame_at(&mut app, &ctx, SMALL, vec![]);
    }
    assert!(!app.shell.guide.is_open());
    assert_eq!(ctx.memory(|m| m.focused()), used);
    assert_eq!(app.editor.provider, Provider::Openrouter);
}

#[test]
fn escape_closes_the_manual_before_the_dialog_it_explains() {
    let w = Workspace::new("escape");
    let mut app = w.app();
    let ctx = test_context();
    app.perform(Action::Demo).unwrap();
    app.page = Page::Inspect;
    app.perform(Action::PrepareReview("replay-001".into(), 1))
        .unwrap();
    app.review.as_mut().unwrap().name = "Ana".into();
    frame(&mut app, &ctx, vec![]);
    frame(&mut app, &ctx, vec![]);
    key(&mut app, &ctx, Key::F1);
    frame(&mut app, &ctx, vec![]);
    assert_eq!(section(&app), "Review an answer");
    assert!(matches!(app.guide_shape(WINDOW.x), Room::Floating(_)));
    key(&mut app, &ctx, Key::Escape);
    assert!(!app.shell.guide.is_open());
    let review = app.review.as_ref();
    assert_eq!(review.map(|r| r.name.as_str()), Some("Ana"));
    frame(&mut app, &ctx, vec![]);
    key(&mut app, &ctx, Key::Escape);
    assert!(app.review.is_none());
}

#[test]
fn links_lead_on_and_back_leads_back() {
    let w = Workspace::new("links");
    let mut app = w.app();
    let ctx = test_context();
    app.page = Page::New;
    app.shell.guide.read(Topic::Retries.place().unwrap());
    let focus = |app: &mut App, wanted: &str| {
        for _ in 0..200 {
            let tab = Input::Key {
                key: Key::Tab,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            };
            let output = frame(app, &ctx, vec![tab]);
            let named = output.platform_output.events.iter().any(|event| {
                let info = event.widget_info();
                matches!(event, egui::output::OutputEvent::FocusGained(_))
                    && info.label.as_deref() == Some(wanted)
            });
            if named {
                return;
            }
        }
        panic!("Tab does not reach {wanted:?}");
    };
    focus(&mut app, "Max requests");
    key(&mut app, &ctx, Key::Enter);
    assert_eq!(section(&app), "Max requests");
    assert_eq!(app.page, Page::New);
    focus(&mut app, "Back");
    key(&mut app, &ctx, Key::Enter);
    assert_eq!(section(&app), "Retries");
}

#[test]
fn a_search_opens_its_best_match_with_enter() {
    let w = Workspace::new("search");
    let mut app = w.app();
    let ctx = test_context();
    app.shell.guide.open_book();
    let field = find(&mut app, &ctx, WINDOW, "Search the manual");
    press_at(&mut app, &ctx, WINDOW, field.center());
    frame(&mut app, &ctx, vec![Input::Text("output token cap".into())]);
    let shown = visible(&mut app, &ctx);
    assert!(shown.contains("Output token cap") && shown.contains("Take a snapshot"));
    key(&mut app, &ctx, Key::Enter);
    frame(&mut app, &ctx, vec![]);
    assert_eq!(section(&app), "Output token cap");
    assert!(app.shell.guide.is_book() && app.shell.guide.query.is_empty());
}

#[test]
fn the_whole_manual_takes_the_place_of_the_page_and_gives_it_back() {
    let w = Workspace::new("book");
    let mut app = w.app();
    let ctx = test_context();
    paid_review(&mut app);
    app.editor.consent = true;
    click(&mut app, &ctx, "Manual");
    assert!(app.shell.guide.is_book());
    let shown = visible(&mut app, &ctx);
    assert!(shown.contains("Start here") && !shown.contains("Capture snapshot"));
    assert_eq!(app.page, Page::Confirm { schedule: false });
    key(&mut app, &ctx, Key::Escape);
    let shown = visible(&mut app, &ctx);
    assert!(shown.contains("Capture snapshot") && !shown.contains("Start here"));
    // Reading is no reason to forget what was typed and allowed.
    assert!(app.editor.consent && !app.editor.temporary.is_empty());
    // Going to a page closes the book, like turning to something else.
    click(&mut app, &ctx, "Manual");
    click(&mut app, &ctx, "Benchmarks");
    assert_eq!(app.page, Page::Library);
    assert!(!app.shell.guide.is_open());
}

#[test]
fn a_run_goes_on_beside_the_manual_with_its_stop_button() {
    let w = Workspace::new("run");
    let mut app = w.app();
    let ctx = test_context();
    let (_sender, events) = mpsc::channel();
    app.job = Some(Job {
        events,
        cancel: Arc::new(false.into()),
        scheduled: false,
        progress: 4,
        total: 12,
        base: None,
    });
    for size in [WINDOW, SMALL] {
        let manual = Pos2::new(30., size.y - 62.);
        frame_at(&mut app, &ctx, size, vec![]);
        press_at(&mut app, &ctx, size, manual);
        assert!(app.shell.guide.is_open(), "{size}");
        assert!(matches!(app.guide_shape(size.x), Room::Docked(_)));
        find(&mut app, &ctx, size, "Stop after request");
        press_at(&mut app, &ctx, size, manual);
        assert!(!app.shell.guide.is_open(), "{size}");
    }
    assert!(app.job.is_some());
}

#[test]
fn the_manual_is_saved_as_a_pdf_and_never_replaces_a_file() {
    let w = Workspace::new("pdf");
    let mut app = w.app();
    let path = w.0.join("manual.pdf");
    app.picked(Picker::Manual, path.clone()).unwrap();
    assert!(fs::read(&path).unwrap().starts_with(b"%PDF-1.7"));
    fs::write(&path, "mine").unwrap();
    let error = app.picked(Picker::Manual, path.clone()).unwrap_err();
    assert!(error.to_string().contains("already exists"), "{error}");
    assert_eq!(fs::read(&path).unwrap(), b"mine");
}

#[test]
fn holding_ctrl_shows_what_can_be_asked_and_a_shortcut_does_not() {
    let w = Workspace::new("hold");
    let mut app = w.app();
    let ctx = test_context();
    app.page = Page::New;
    // The outlines are painted at the end, in the color of a question.
    let mut at = 0.;
    let mut shapes = |app: &mut App, events: Vec<Input>| {
        at += 0.5;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, WINDOW)),
            time: Some(at),
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| app.frame(ui));
        output.textures_delta.clear();
        output.shapes.len()
    };
    shapes(&mut app, vec![]);
    let plain = shapes(&mut app, vec![]);
    let press = Input::ModifiersChanged(Modifiers::COMMAND);
    shapes(&mut app, vec![press.clone()]);
    let held = shapes(&mut app, vec![]);
    assert!(held > plain + 20, "{plain} shapes, {held} with Ctrl");
    let release = Input::ModifiersChanged(Modifiers::NONE);
    assert_eq!(shapes(&mut app, vec![release]), plain);
    // Ctrl and another key is a shortcut, however long it is held.
    let key = Input::Key {
        key: Key::Z,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::COMMAND,
    };
    shapes(&mut app, vec![press, key]);
    assert_eq!(shapes(&mut app, vec![]), plain);
}
