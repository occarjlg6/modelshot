//! Asking about an option: with Ctrl and a click, with its sign and with F1.
//! A question opens the exact section and changes nothing else.
use super::*;
use crate::book::Shape as Room;
use crate::community::View;
use crate::help::{Kind, Target, Topic, targets};
use egui::{Key, Modifiers};
use modelshot_guide::manual;

const SMALL: Vec2 = vec2(880., 600.);

fn section(app: &App) -> &'static str {
    let book = &app.shell.book;
    let shown = book
        .is_open()
        .then(|| manual().section(book.place))
        .flatten();
    shown.map_or("", |s| &s.title)
}

/// Where a text is painted, the last one if it is there more than once.
pub fn find(app: &mut App, ctx: &Context, size: Vec2, wanted: &str) -> Rect {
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
    app.connections
        .enter(Provider::Anthropic, "sk-ant-synthetic-000111222");
}

#[test]
fn asking_about_permission_or_the_start_of_a_run_gives_and_starts_nothing() {
    let w = Workspace::new("ask");
    let mut app = w.app();
    let ctx = test_context();
    paid_review(&mut app);
    let consent =
        "I agree to send these questions to Anthropic and to pay what it charges for the answers.";
    ask(&mut app, &ctx, consent);
    assert_eq!(section(&app), "Authorize a check");
    assert!(!app.editor.consent && app.job.is_none());
    assert_eq!(app.page, Page::Confirm { schedule: false });
    assert_eq!(app.connections.entered().count(), 1);
    // The same click without Ctrl is an ordinary one again.
    let area = find(&mut app, &ctx, WINDOW, consent);
    press_at(&mut app, &ctx, WINDOW, area.center());
    assert!(app.editor.consent);
    // The main action can be asked about while it could be used.
    ask(&mut app, &ctx, "Check now");
    assert!(app.editor.consent && app.job.is_none(), "{:?}", app.status);
    assert!(app.shell.book.is_open());
    assert_eq!(app.page, Page::Confirm { schedule: false });
}

#[test]
fn asking_about_a_choice_does_not_choose_it() {
    let w = Workspace::new("choice");
    let mut app = w.app();
    let ctx = test_context();
    app.page = Page::New;
    let asked = |app: &mut App, all: &[(&str, &str)]| {
        for (words, expected) in all {
            ask(app, &ctx, words);
            assert_eq!(section(app), *expected, "{words}");
            app.shell.book.close();
        }
    };
    let first = [
        ("OpenRouter", "Provider"),
        ("Some incorrect", "Simulated responses"),
        ("More options", "Advanced settings"),
        ("Continue", "New check"),
        ("All checks", "All checks"),
    ];
    asked(&mut app, &first);
    assert_eq!(app.editor.step, steps::Step::Model);
    app.editor.step = steps::Step::Questions;
    click(&mut app, &ctx, "More options");
    asked(&mut app, &[("Thorough", "Question set size")]);
    assert_eq!(app.editor.settings.preset, Default::default());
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
    assert!(matches!(app.book_shape(WINDOW.x), Room::Docked(_)));
    // The form is still there and takes what is typed.
    let field = find(&mut app, &ctx, WINDOW, "example-lab/model");
    press_at(&mut app, &ctx, WINDOW, field.right_center());
    frame(&mut app, &ctx, vec![Input::Text("-2".into())]);
    assert_eq!(app.editor.name.len(), "example-lab/model-2".len());
    assert!(app.shell.book.is_open());
    key(&mut app, &ctx, Key::Escape);
    assert!(!app.shell.book.is_open());
    assert_eq!(app.page, Page::New);
}

#[test]
fn f1_explains_the_control_in_use_or_the_page() {
    let w = Workspace::new("f1");
    let mut app = w.app();
    let ctx = test_context();
    for (page, expected) in [
        // Without a check it is the page that says what Modelshot does.
        (Page::Home, "Quickstart"),
        (Page::Snapshots, "All checks"),
        (Page::New, "New check"),
        (Page::Schedule, "Schedule"),
        (Page::Library, "Question sets page"),
    ] {
        app.page = page;
        frame(&mut app, &ctx, vec![]);
        frame(&mut app, &ctx, vec![]);
        key(&mut app, &ctx, Key::F1);
        assert_eq!(section(&app), expected, "{page:?}");
        app.shell.book.close();
    }
    // Writing a benchmark is more than choosing how to begin one.
    app.page = Page::Library;
    app.write_benchmark();
    find(&mut app, &ctx, WINDOW, "Edit an example");
    key(&mut app, &ctx, Key::F1);
    assert_eq!(section(&app), "New question set");
    app.shell.book.close();
    click(&mut app, &ctx, "Edit an example");
    // A click on nothing takes the keyboard away from the name.
    let title = find(&mut app, &ctx, WINDOW, "New question set");
    press_at(
        &mut app,
        &ctx,
        WINDOW,
        title.right_center() + vec2(200., 0.),
    );
    assert_eq!(ctx.memory(|m| m.focused()), None);
    key(&mut app, &ctx, Key::F1);
    assert_eq!(section(&app), "Question set editor");
    app.shell.book.close();
    app.library.draft = None;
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
    assert!(matches!(app.book_shape(SMALL.x), Room::Floating(_)));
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
    assert!(!app.shell.book.is_open());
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
    app.review.as_mut().unwrap().marks[0].evidence = "Wrong total".into();
    frame(&mut app, &ctx, vec![]);
    frame(&mut app, &ctx, vec![]);
    key(&mut app, &ctx, Key::F1);
    frame(&mut app, &ctx, vec![]);
    assert_eq!(section(&app), "Review an answer");
    assert!(matches!(app.book_shape(WINDOW.x), Room::Floating(_)));
    key(&mut app, &ctx, Key::Escape);
    assert!(!app.shell.book.is_open());
    let review = app.review.as_ref();
    assert!(review.is_some_and(|r| r.name == "Ana" && r.error.is_none()));
    // The next one is for the review, which keeps what was written in it.
    frame(&mut app, &ctx, vec![]);
    key(&mut app, &ctx, Key::Escape);
    let review = app.review.as_ref().unwrap();
    assert!(review.error.as_ref().unwrap().contains("Cancel to discard"));
    assert_eq!(review.marks[0].evidence, "Wrong total");
}

#[test]
fn links_lead_on_and_back_leads_back() {
    let w = Workspace::new("links");
    let mut app = w.app();
    let ctx = test_context();
    app.page = Page::New;
    app.shell.book.read(Topic::Retries.place().unwrap());
    // Reading on moves the place that a link leads back to.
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
    focus(&mut app, "timeout");
    frame(&mut app, &ctx, vec![]);
    let from = app.shell.book.here();
    key(&mut app, &ctx, Key::Enter);
    assert_eq!(section(&app), "Timeout");
    assert_eq!(app.page, Page::New);
    focus(&mut app, "Back");
    key(&mut app, &ctx, Key::Enter);
    assert_eq!(app.shell.book.place, from);
}

#[test]
fn a_search_opens_its_best_match_with_enter() {
    let w = Workspace::new("search");
    let mut app = w.app();
    let ctx = test_context();
    app.shell.book.open_page();
    let field = find(&mut app, &ctx, WINDOW, "Search the manual");
    press_at(&mut app, &ctx, WINDOW, field.center());
    frame(&mut app, &ctx, vec![Input::Text("output token cap".into())]);
    let shown = visible(&mut app, &ctx);
    assert!(shown.contains("Output token cap") && shown.contains("Check a model"));
    key(&mut app, &ctx, Key::Enter);
    frame(&mut app, &ctx, vec![]);
    assert_eq!(section(&app), "Output token cap");
    assert!(app.shell.book.is_page() && app.shell.book.query.is_empty());
}

#[test]
fn the_whole_manual_takes_the_place_of_the_page_and_gives_it_back() {
    let w = Workspace::new("book");
    let mut app = w.app();
    let ctx = test_context();
    paid_review(&mut app);
    app.editor.consent = true;
    click(&mut app, &ctx, "Manual");
    assert!(app.shell.book.is_page());
    let shown = visible(&mut app, &ctx);
    assert!(shown.contains("Get started") && !shown.contains("requests at most"));
    assert_eq!(app.page, Page::Confirm { schedule: false });
    key(&mut app, &ctx, Key::Escape);
    let shown = visible(&mut app, &ctx);
    assert!(shown.contains("requests at most") && !shown.contains("Get started"));
    // Reading is no reason to forget what was typed and allowed.
    assert!(app.editor.consent && app.connections.entered().count() == 1);
    // Going to a page closes the book, like turning to something else.
    click(&mut app, &ctx, "Manual");
    click(&mut app, &ctx, "Question sets");
    assert_eq!(app.page, Page::Library);
    assert!(!app.shell.book.is_open());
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
        provider: Provider::Mock,
        scheduled: false,
        progress: 4,
        total: 12,
        waiting: None,
        base: None,
    });
    for size in [WINDOW, SMALL] {
        let manual = Pos2::new(30., size.y - 97.);
        frame_at(&mut app, &ctx, size, vec![]);
        press_at(&mut app, &ctx, size, manual);
        assert!(app.shell.book.is_open(), "{size}");
        assert!(matches!(app.book_shape(size.x), Room::Docked(_)));
        find(&mut app, &ctx, size, "Stop");
        press_at(&mut app, &ctx, size, manual);
        assert!(!app.shell.book.is_open(), "{size}");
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
    // A name typed without its ending opens as what it is.
    app.picked(Picker::Manual, w.0.join("manual v1")).unwrap();
    assert!(w.0.join("manual v1.pdf").is_file());
}

#[test]
fn the_button_of_the_pdf_has_the_cursor_again_after_the_file_dialog() {
    let w = Workspace::new("pdf-cursor");
    let mut app = w.app();
    let ctx = test_context();
    ctx.enable_accesskit();
    for size in [SMALL, WINDOW] {
        let press = |app: &mut App, code: Key| {
            for pressed in [true, false] {
                let event = Input::Key {
                    key: code,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                };
                frame_at(app, &ctx, size, vec![event]);
            }
        };
        // The sign has no text to look for, only a name.
        let sign = |app: &mut App| {
            frame_at(app, &ctx, size, vec![]);
            let output = frame_at(app, &ctx, size, vec![]);
            let update = output.platform_output.accesskit_update.unwrap();
            let named = |(_, n): &&(_, egui::accesskit::Node)| n.label() == Some("Save as PDF…");
            let node = update.nodes.iter().find(named).unwrap();
            let area = node.1.bounds().unwrap();
            let middle = |a: f64, b: f64| ((a + b) / 2.) as f32;
            Pos2::new(middle(area.x0, area.x1), middle(area.y0, area.y1))
        };
        app.navigate(Page::New);
        frame_at(&mut app, &ctx, size, vec![]);
        press(&mut app, Key::F1);
        let at = sign(&mut app);
        for _ in 0..80 {
            if forms::cursor_at(&ctx, at) {
                break;
            }
            press(&mut app, Key::Tab);
        }
        assert!(forms::cursor_at(&ctx, at));
        press(&mut app, Key::Enter);
        for _ in 0..4 {
            frame_at(&mut app, &ctx, size, vec![]);
        }
        assert!(matches!(app.picker, Some(Picker::Manual)));
        // One Escape leaves a dialog in which nothing was typed. Another one
        // would close the manual.
        press(&mut app, Key::Escape);
        for _ in 0..4 {
            frame_at(&mut app, &ctx, size, vec![]);
        }
        assert!(app.picker.is_none());
        let at = sign(&mut app);
        assert!(forms::cursor_at(&ctx, at), "{size:?}");
        app.close_book(&ctx);
        frame_at(&mut app, &ctx, size, vec![]);
    }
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

fn write(app: &mut App, ctx: &Context, size: Vec2, text: &str) {
    frame_at(app, ctx, size, vec![Input::Text(text.into())]);
}

/// The buttons of the manual have a picture and a name for screen readers.
fn reaches(app: &mut App, ctx: &Context, size: Vec2, wanted: &str) -> bool {
    for _ in 0..90 {
        let tab = Input::Key {
            key: Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        let output = frame_at(app, ctx, size, vec![tab]);
        let named = output.platform_output.events.iter().any(|event| {
            matches!(event, egui::output::OutputEvent::FocusGained(_))
                && event.widget_info().label.as_deref() == Some(wanted)
        });
        if named {
            return true;
        }
    }
    false
}

#[test]
fn typing_goes_on_while_the_manual_opens_and_closes_beside_the_page() {
    let w = Workspace::new("typing");
    for width in [1160., 1280., 1440., 1920.] {
        let mut app = w.app();
        let ctx = test_context();
        let size = vec2(width, 815.);
        app.page = Page::New;
        app.editor.provider = Provider::Openrouter;
        app.editor.name = "example-lab/model".into();
        let field = find(&mut app, &ctx, size, "example-lab/model");
        press_at(&mut app, &ctx, size, field.right_center());
        write(&mut app, &ctx, size, "-a");
        for (pressed, open, text) in [
            (Key::F1, true, "-b"),
            (Key::Escape, false, "-c"),
            (Key::F1, true, "-d"),
        ] {
            let event = Input::Key {
                key: pressed,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            };
            frame_at(&mut app, &ctx, size, vec![event]);
            frame_at(&mut app, &ctx, size, vec![]);
            assert_eq!(app.shell.book.is_open(), open, "{width}");
            write(&mut app, &ctx, size, text);
        }
        assert_eq!(app.editor.name, "example-lab/model-a-b-c-d", "{width}");
    }
}

#[test]
fn asking_about_an_entry_of_an_open_list_does_not_choose_it() {
    let w = Workspace::new("lists");
    let mut app = w.app();
    let ctx = test_context();
    let tall = vec2(WINDOW.x, 1500.);
    app.page = Page::New;
    app.editor.step = steps::Step::Questions;
    let more = find(&mut app, &ctx, tall, "More options");
    press_at(&mut app, &ctx, tall, more.center());
    let list = find(&mut app, &ctx, tall, "Mixed");
    press_at(&mut app, &ctx, tall, list.center());
    let level = find(&mut app, &ctx, tall, "3");
    ask_at(&mut app, &ctx, tall, level.center());
    assert_eq!(section(&app), "Difficulty");
    assert_eq!(app.editor.settings.difficulty, None);
    app.shell.book.close();
    // The two snapshots of a comparison are chosen in lists as well.
    built_in_pair(&mut app);
    click(&mut app, &ctx, "All correct → Some incorrect");
    let list = find(&mut app, &ctx, WINDOW, "Before");
    let below = list.left_bottom() + vec2(60., 22.);
    press_at(&mut app, &ctx, WINDOW, below);
    let pinned = app.baseline.as_ref().unwrap().entry.id.clone();
    let entry = find(&mut app, &ctx, WINDOW, "Some incorrect  ·  Quick");
    ask_at(&mut app, &ctx, WINDOW, entry.center());
    assert_eq!(section(&app), "Compare two checks");
    assert_eq!(app.baseline.as_ref().unwrap().entry.id, pinned);
}

#[test]
fn the_lists_of_the_marketplace_explain_their_entries_too() {
    let w = Workspace::new("market-lists");
    let mut app = w.app();
    let ctx = test_context();
    let tall = vec2(WINDOW.x, 2600.);
    market::visit(&mut app, &ctx);
    community::crowded(&mut app, View::Publish);
    let pack: modelshot_core::bench::Pack =
        serde_json::from_str(include_str!("../../../../examples/bbeh-30.modelshot-pack")).unwrap();
    app.home.add_pack(&pack).unwrap();
    app.library.reread();
    let label = |pack: &modelshot_core::bench::Pack| format!("{} {}", pack.name, pack.version);
    app.market.desk.choose(pack.clone(), None);
    let entry = app.market.first();
    let asked = |app: &mut App, list: &str, entry: &str, expected: &str| {
        let at = find(app, &ctx, tall, list);
        press_at(app, &ctx, tall, at.center());
        let at = find(app, &ctx, tall, entry);
        ask_at(app, &ctx, tall, at.center());
        assert_eq!(section(app), expected, "{list}");
        app.shell.book.close();
        // The list still shows what was chosen before.
        find(app, &ctx, tall, list);
        key(app, &ctx, Key::Escape);
        frame_at(app, &ctx, tall, vec![]);
    };
    let publish = "Publish a question set";
    let file = app.home.library().unwrap();
    let file = crate::community::told_apart(&file[0], &file);
    asked(&mut app, &label(&pack), &file, publish);
    asked(&mut app, "English", "Arabic", publish);
    let [first, second] = [0, 1].map(|i| {
        let (id, text) = modelshot_core::listing::LICENSES[i];
        format!("{id}. {text}.")
    });
    asked(&mut app, &first, &second, publish);

    app.market.desk.view = None;
    asked(
        &mut app,
        "Newest first",
        "Most downloaded, all time",
        "Find a shared question set",
    );
    app.market.open = Some(entry);
    let more = find(&mut app, &ctx, tall, "Report a problem");
    press_at(&mut app, &ctx, tall, more.center());
    let [first, second] = [0, 1].map(|i| modelshot_engine::account::REASONS[i].1);
    asked(&mut app, first, second, "Report a shared question set");
}

#[test]
fn over_a_dialog_or_beside_a_run_the_manual_offers_nothing_that_hides_them() {
    let w = Workspace::new("free");
    let mut app = w.app();
    let ctx = test_context();
    const TAKES_ROOM: [&str; 2] = ["Read the whole manual", "Save as PDF…"];
    app.page = Page::Library;
    app.shell.book.read(Topic::Library.place().unwrap());
    for name in TAKES_ROOM {
        assert!(reaches(&mut app, &ctx, WINDOW, name), "{name}");
    }
    app.shell.book.close();
    app.perform(Action::Demo).unwrap();
    app.page = Page::Inspect;
    app.perform(Action::PrepareReview("replay-001".into(), 1))
        .unwrap();
    frame(&mut app, &ctx, vec![]);
    frame(&mut app, &ctx, vec![]);
    key(&mut app, &ctx, Key::F1);
    assert_eq!(section(&app), "Review an answer");
    for name in TAKES_ROOM {
        assert!(!reaches(&mut app, &ctx, WINDOW, name), "{name}");
    }
    assert!(reaches(&mut app, &ctx, WINDOW, "Contents"));
    // Read as a page before, it still answers on top of a dialog.
    app.review = None;
    app.shell.book.close();
    app.shell.book.open_page();
    frame(&mut app, &ctx, vec![]);
    app.shell.dialog = Some(crate::overlay::Dialog::Keys);
    frame(&mut app, &ctx, vec![]);
    frame(&mut app, &ctx, vec![]);
    key(&mut app, &ctx, Key::F1);
    assert_eq!(section(&app), "Keyboard shortcuts");
    assert!(matches!(app.book_shape(WINDOW.x), Room::Floating(_)));
}

#[test]
fn closing_the_manual_presses_nothing_on_the_page_below() {
    let w = Workspace::new("held");
    let mut app = w.app();
    let ctx = test_context();
    paid_review(&mut app);
    let consent =
        "I agree to send these questions to Anthropic and to pay what it charges for the answers.";
    assert!(reaches(&mut app, &ctx, SMALL, consent));
    let area = find(&mut app, &ctx, SMALL, consent);
    let used = ctx.memory(|m| m.focused());
    ask_at(&mut app, &ctx, SMALL, area.center());
    frame_at(&mut app, &ctx, SMALL, vec![]);
    assert!(matches!(app.book_shape(SMALL.x), Room::Floating(_)));
    assert!(reaches(&mut app, &ctx, SMALL, "Close the manual"));
    let space = |pressed, repeat| Input::Key {
        key: Key::Space,
        physical_key: None,
        pressed,
        repeat,
        modifiers: Modifiers::NONE,
    };
    frame_at(&mut app, &ctx, SMALL, vec![space(true, false)]);
    for _ in 0..6 {
        frame_at(&mut app, &ctx, SMALL, vec![space(true, true)]);
    }
    assert!(!app.shell.book.is_open() && !app.editor.consent);
    frame_at(&mut app, &ctx, SMALL, vec![space(false, false)]);
    frame_at(&mut app, &ctx, SMALL, vec![]);
    frame_at(&mut app, &ctx, SMALL, vec![]);
    assert_eq!(ctx.memory(|m| m.focused()), used);
    assert!(used.is_some() && !app.editor.consent && app.job.is_none());
}

#[test]
fn a_control_used_before_does_not_get_the_keyboard_back_much_later() {
    let w = Workspace::new("later");
    let mut app = w.app();
    let ctx = test_context();
    app.page = Page::New;
    app.editor.provider = Provider::Openrouter;
    app.editor.name = "example-lab/model".into();
    let size = vec2(1600., 900.);
    let field = find(&mut app, &ctx, size, "example-lab/model");
    press_at(&mut app, &ctx, size, field.center());
    ask_at(&mut app, &ctx, size, field.center());
    assert_eq!(section(&app), "Model identifier");
    let model = ctx.memory(|m| m.focused());
    assert!(model.is_some());
    // The sidebar opens the whole manual and closes it again.
    let manual = Pos2::new(60., size.y - 97.);
    press_at(&mut app, &ctx, size, manual);
    assert!(app.shell.book.is_page());
    press_at(&mut app, &ctx, size, manual);
    assert!(!app.shell.book.is_open());
    for _ in 0..3 {
        frame_at(&mut app, &ctx, size, vec![]);
    }
    assert_ne!(ctx.memory(|m| m.focused()), model);
}

#[test]
fn after_a_question_the_page_scrolls_like_before() {
    let w = Workspace::new("scroll");
    let mut app = w.app();
    let ctx = test_context();
    app.page = Page::New;
    app.editor.provider = Provider::Compatible;
    click(&mut app, &ctx, "More options");
    ask(&mut app, &ctx, "OpenRouter");
    assert_eq!(section(&app), "Provider");
    for _ in 0..8 {
        frame(&mut app, &ctx, vec![]);
    }
    let before = find(&mut app, &ctx, WINDOW, "More options").top();
    let wheel = |app: &mut App| {
        let wheel = Input::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0., -160.),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: Modifiers::NONE,
        };
        let over = Input::PointerMoved(Pos2::new(420., 500.));
        frame(app, &ctx, vec![over, wheel]);
        for _ in 0..30 {
            frame(app, &ctx, vec![]);
        }
    };
    wheel(&mut app);
    let after = find(&mut app, &ctx, WINDOW, "More options").top();
    assert!(after < before - 30., "{before} {after}");
}

/// Reading goes on where it was, whatever moves the text.
#[test]
fn another_size_of_the_window_or_the_text_keeps_the_place_in_the_manual() {
    let w = Workspace::new("place");
    let mut app = w.app();
    let ctx = test_context();
    let settle = |app: &mut App, size: Vec2| {
        for _ in 0..12 {
            frame_at(app, &ctx, size, vec![]);
        }
    };
    app.shell.book.open_page();
    for topic in [Topic::Retries, Topic::Editor, Topic::Coverage] {
        app.shell.book.read(topic.place().unwrap());
        settle(&mut app, WINDOW);
        turn_wheel(&mut app, &ctx, WINDOW, -90.);
        let here = app.shell.book.here();
        for (size, zoom) in [
            (vec2(1900., 815.), 1.),
            (vec2(900., 600.), 1.),
            (vec2(900., 600.), 1.4),
            (WINDOW, 0.8),
            (WINDOW, 1.),
        ] {
            ctx.set_zoom_factor(zoom);
            settle(&mut app, size);
            assert_eq!(app.shell.book.here(), here, "{topic:?} {size} {zoom}");
        }
    }
    // The panel beside the page moves over it with the same width of text.
    app.shell.book.close();
    app.shell.book.read(Topic::Retries.place().unwrap());
    settle(&mut app, vec2(1159., 815.));
    let here = app.shell.book.here();
    for (width, docked) in [(1156., false), (1159., true), (1100., false)] {
        settle(&mut app, vec2(width, 815.));
        assert_eq!(matches!(app.book_shape(width), Room::Docked(_)), docked);
        assert_eq!(app.shell.book.here(), here, "{width}");
    }
}

#[test]
fn the_contents_show_the_section_that_is_being_read() {
    let w = Workspace::new("contents");
    let mut app = w.app();
    let ctx = test_context();
    app.shell.book.open_page();
    for chapter in [2, 7, 12] {
        let sections = &manual().chapters[chapter].sections;
        let last = sections.len() - 1;
        let section = Some(last);
        app.shell
            .book
            .read(modelshot_guide::Place { chapter, section });
        let title = &sections[last].title;
        for size in [WINDOW, SMALL] {
            let mut output = frame_at(&mut app, &ctx, size, vec![]);
            for _ in 0..40 {
                output = frame_at(&mut app, &ctx, size, vec![]);
            }
            let shown = output.shapes.iter().any(|s| match &s.shape {
                Shape::Text(t) if t.galley.text() == title => {
                    let area = t.visual_bounding_rect();
                    area.right() < size.x / 2. && s.clip_rect.contains_rect(area)
                }
                _ => false,
            });
            assert!(shown, "{title:?} is out of view in {size}");
        }
    }
}

/// The same list has a place of its own in the panel beside the page.
#[test]
fn the_contents_show_it_beside_the_page_too() {
    let w = Workspace::new("contents-beside");
    let mut app = w.app();
    let ctx = test_context();
    let size = vec2(1300., 700.);
    app.shell.book.open_page();
    app.shell.book.read(Topic::Export.place().unwrap());
    for _ in 0..40 {
        frame_at(&mut app, &ctx, size, vec![]);
    }
    for name in ["Read beside the page", "Contents"] {
        assert!(reaches(&mut app, &ctx, size, name), "{name}");
        key(&mut app, &ctx, Key::Enter);
        for _ in 0..40 {
            frame_at(&mut app, &ctx, size, vec![]);
        }
    }
    let output = frame_at(&mut app, &ctx, size, vec![]);
    let title = section(&app);
    let shown = output.shapes.iter().any(|s| match &s.shape {
        Shape::Text(t) if t.galley.text() == title => {
            s.clip_rect.contains_rect(t.visual_bounding_rect())
        }
        _ => false,
    });
    assert!(shown, "{title:?} is out of view");
}

/// Beside a form the manual is narrow, and its tables are narrower.
#[test]
fn no_word_of_the_manual_is_broken() {
    let w = Workspace::new("words");
    let mut app = w.app();
    let ctx = test_context();
    let tall = vec2(WINDOW.x, 9000.);
    let mut broken = std::collections::BTreeSet::new();
    for chapter in 0..manual().chapters.len() {
        let section = Some(0);
        app.shell
            .book
            .read(modelshot_guide::Place { chapter, section });
        frame_at(&mut app, &ctx, tall, vec![]);
        let output = frame_at(&mut app, &ctx, tall, vec![]);
        for shape in &output.shapes {
            let Shape::Text(text) = &shape.shape else {
                continue;
            };
            for pair in text.galley.rows.windows(2) {
                let (end, start) = (pair[0].glyphs.last(), pair[1].glyphs.first());
                if let (Some(end), Some(start)) = (end, start)
                    && !pair[0].ends_with_newline
                    && end.chr.is_alphanumeric()
                    && start.chr.is_alphanumeric()
                {
                    broken.insert(format!("{} | {}", pair[0].text(), pair[1].text()));
                }
            }
        }
    }
    assert!(broken.is_empty(), "{broken:#?}");
}

#[test]
fn what_is_opened_from_the_manual_takes_its_place() {
    let w = Workspace::new("manual-makes-room");
    let ctx = test_context();
    let mut app = w.app();
    let pack =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/bbeh-30.modelshot-pack");
    let theme = crate::find::PLACES.iter().find(|p| p.name == "Theme");
    let theme = theme.unwrap();
    app.navigate(Page::Settings);
    for what in [
        "a setting of the page behind it",
        "a file",
        "a new benchmark",
    ] {
        app.shell.book.open_page();
        frame(&mut app, &ctx, vec![]);
        assert!(app.shell.book.is_page());
        match what {
            "a file" => app.dropped(pack.clone()).unwrap(),
            "a new benchmark" => app.write_benchmark(),
            _ => app.go_to(&ctx, theme),
        }
        assert!(!app.shell.book.is_page(), "{what}");
    }
}

#[test]
fn f1_leaves_a_part_of_a_page_where_it_was() {
    let w = Workspace::new("small-window-manual");
    let mut app = w.app();
    let ctx = test_context();
    let size = vec2(640., 340.);
    app.navigate(Page::New);
    for _ in 0..3 {
        frame_at(&mut app, &ctx, size, vec![]);
    }
    turn_wheel(&mut app, &ctx, size, -400.);
    let press = |app: &mut App, key: Key| {
        let press = Input::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        frame_at(app, &ctx, size, vec![press]);
        (0..20).for_each(|_| drop(frame_at(app, &ctx, size, vec![])));
    };
    let places = |app: &mut App| {
        let output = frame_at(app, &ctx, size, vec![]);
        ["Model", "Simulation", "Question set"].map(|text| text_place(&output, text))
    };
    let before = places(&mut app);
    assert!(before.iter().any(Option::is_some), "{before:?}");
    press(&mut app, Key::F1);
    assert!(app.shell.book.is_open());
    press(&mut app, Key::Escape);
    assert!(!app.shell.book.is_open());
    assert_eq!(places(&mut app), before);
}

#[test]
fn a_manual_that_opens_again_starts_at_its_top_and_a_message_is_in_front() {
    let w = Workspace::new("manual-again");
    let mut app = w.app();
    let ctx = test_context();
    let press = |app: &mut App, code: Key| {
        let events = [true, false].map(|pressed| Input::Key {
            key: code,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        });
        frame_at(app, &ctx, SMALL, events.into());
    };
    app.navigate(Page::New);
    frame_at(&mut app, &ctx, SMALL, vec![]);
    let mut starts = Vec::new();
    for time in ["first", "second"] {
        press(&mut app, Key::F1);
        frame_at(&mut app, &ctx, SMALL, vec![]);
        assert!(app.floating(&ctx));
        // What the page or a link had is gone, as after a click on the page.
        ctx.memory_mut(|m| m.stop_text_input());
        frame_at(&mut app, &ctx, SMALL, vec![]);
        press(&mut app, Key::Tab);
        frame_at(&mut app, &ctx, SMALL, vec![]);
        starts.push(ctx.memory(|m| m.focused()).unwrap());
        for _ in 0..6 {
            press(&mut app, Key::Tab);
        }
        // The manual is not drawn behind the file dialog, and comes back to
        // the front in the same frame as the message.
        app.perform(Action::Dialog(Picker::Manual)).unwrap();
        for _ in 0..3 {
            frame_at(&mut app, &ctx, SMALL, vec![]);
        }
        app.file_dialog = Default::default();
        app.picker = None;
        app.status = None;
        let file = w.0.join(format!("{time}.pdf"));
        app.picked(Picker::Manual, file).unwrap();
        for _ in 0..3 {
            frame_at(&mut app, &ctx, SMALL, vec![]);
        }
        let text = app.status.clone().unwrap().0;
        let output = frame_at(&mut app, &ctx, SMALL, vec![]);
        let said = text_place(&output, &text).unwrap().center();
        let front = ctx.layer_id_at(said).unwrap();
        assert_eq!(front.id, egui::Id::unique("toast"), "the {time} time");
        press(&mut app, Key::Escape);
        frame_at(&mut app, &ctx, SMALL, vec![]);
        assert!(!app.shell.book.is_open());
    }
    assert_eq!(starts[0], starts[1]);
}

#[test]
fn tab_enters_the_manual_at_the_section_that_was_asked_for() {
    let w = Workspace::new("manual-tab");
    let mut app = w.app();
    let ctx = test_context();
    let (a, b) = modelshot_engine::simulated(17).unwrap();
    evidence::open_pair(&mut app, &a, &b);
    let press = |app: &mut App, size: Vec2, code: Key| {
        let events = [true, false].map(|pressed| Input::Key {
            key: code,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        });
        frame_at(app, &ctx, size, events.into());
        frame_at(app, &ctx, size, vec![]);
    };
    press(&mut app, SMALL, Key::F1);
    for _ in 0..4 {
        frame_at(&mut app, &ctx, SMALL, vec![]);
    }
    let asked = app.shell.book.here().section;
    assert!(asked > Some(0), "{asked:?}");
    // Past the buttons and the search at the top of the panel.
    let mut stops = 0;
    loop {
        press(&mut app, SMALL, Key::Tab);
        stops += 1;
        let focused = ctx.memory(|m| m.focused()).unwrap();
        let place = ctx.read_response(focused).unwrap().rect;
        if place.top() > 110. {
            break;
        }
        assert!(stops < 12);
    }
    assert_eq!(app.shell.book.here().section, asked);

    // Beside the page, Tab goes on from the page after the manual has closed.
    let wide = vec2(1800., 950.);
    press(&mut app, SMALL, Key::Escape);
    app.navigate(Page::New);
    press(&mut app, wide, Key::Tab);
    press(&mut app, wide, Key::Tab);
    let mut next = Vec::new();
    for tabs in [30, 0] {
        ctx.memory_mut(|m| m.stop_text_input());
        press(&mut app, wide, Key::F1);
        assert!(app.shell.book.is_open() && !app.floating(&ctx));
        press(&mut app, wide, Key::Tab);
        next.push(ctx.memory(|m| m.focused()).unwrap());
        for _ in 0..tabs {
            press(&mut app, wide, Key::Tab);
        }
        press(&mut app, wide, Key::Escape);
        assert!(!app.shell.book.is_open());
    }
    assert_eq!(next[0], next[1]);

    // The same when the search has opened it, also over the page.
    for (size, page) in [(wide, false), (SMALL, false), (wide, true)] {
        ctx.memory_mut(|m| m.stop_text_input());
        press(&mut app, size, Key::Tab);
        let at = ctx.memory(|m| m.focused()).unwrap();
        ctx.memory_mut(|m| m.stop_text_input());
        frame_at(&mut app, &ctx, size, vec![]);
        let words = if page { "Manual" } else { "interrupted" };
        app.shell.jump = Some(crate::overlay::Jump::new(words));
        for _ in 0..3 {
            frame_at(&mut app, &ctx, size, vec![]);
        }
        press(&mut app, size, Key::Enter);
        for _ in 0..3 {
            frame_at(&mut app, &ctx, size, vec![]);
        }
        assert!(app.shell.book.is_open() && app.shell.book.is_page() == page);
        press(&mut app, size, Key::Escape);
        assert!(!app.shell.book.is_open());
        ctx.memory_mut(|m| m.stop_text_input());
        assert_eq!(app.shell.left(), Some(at), "{size} {page}");
        press(&mut app, size, Key::Tab);
        assert_ne!(ctx.memory(|m| m.focused()), Some(at), "{size} {page}");
    }

    // Over a dialog, it leaves the place on the page below as it was.
    press(&mut app, wide, Key::Tab);
    let at = ctx.memory(|m| m.focused()).unwrap();
    ctx.memory_mut(|m| m.stop_text_input());
    frame_at(&mut app, &ctx, wide, vec![]);
    app.shell.dialog = Some(crate::overlay::Dialog::About);
    for code in [Key::Tab, Key::F1, Key::Escape, Key::Escape] {
        press(&mut app, wide, code);
        for _ in 0..3 {
            frame_at(&mut app, &ctx, wide, vec![]);
        }
    }
    assert!(!app.shell.book.is_open() && app.shell.dialog.is_none());
    assert_eq!(app.shell.left(), Some(at));
}
