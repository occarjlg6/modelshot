//! Sharing a result as an image: what the dialog shows, copies and saves.
use super::*;
use modelshot_core::bench::{Plan, Settings};
use modelshot_engine::card::{self, Picture};
use std::cell::RefCell;

thread_local! {
    /// What each copy on this thread left behind, or why there is no
    /// clipboard.
    static COPIED: RefCell<Vec<Picture>> = const { RefCell::new(Vec::new()) };
    static BROKEN: RefCell<bool> = const { RefCell::new(false) };
}

/// Stands in for the clipboard of whoever runs the tests.
pub struct Clipboard;

impl Clipboard {
    pub fn new() -> std::result::Result<Self, std::io::Error> {
        Ok(Self)
    }

    pub fn copy(&mut self, picture: &Picture) -> std::result::Result<(), std::io::Error> {
        if BROKEN.with_borrow(|broken| *broken) {
            return Err(std::io::Error::other("no clipboard"));
        }
        COPIED.with_borrow_mut(|copied| copied.push(picture.clone()));
        Ok(())
    }
}

/// Copy while there is no clipboard for pictures.
pub fn fail_to_copy(app: &mut App, ctx: &Context) {
    BROKEN.set(true);
    click(app, ctx, "Copy image");
    BROKEN.set(false);
}

fn copied() -> Vec<Picture> {
    COPIED.with_borrow_mut(std::mem::take)
}

fn example(app: &mut App) -> [PathBuf; 2] {
    let (a, b) = modelshot_engine::simulated(42).unwrap();
    [a, b].map(|record| app.home.save(&record, None).unwrap())
}

fn both(app: &mut App) {
    let [a, b] = example(app);
    app.perform(Action::Pin(a)).unwrap();
    app.perform(Action::CompareWith(b)).unwrap();
    statistics(app);
}

/// The picture that the dialog shows, as it was handed to the screen.
fn preview(output: &egui::FullOutput) -> Option<Rect> {
    output.shapes.iter().find_map(|s| match &s.shape {
        Shape::Rect(r) if r.brush.is_some() => Some(r.rect),
        Shape::Mesh(mesh) if mesh.texture_id != egui::TextureId::default() => {
            Some(mesh.calc_bounds())
        }
        _ => None,
    })
}

#[test]
fn what_is_copied_is_the_picture_in_the_dialog() {
    let w = Workspace::new("share-copy");
    let mut app = w.app();
    let ctx = test_context();
    both(&mut app);
    click(&mut app, &ctx, "Share");
    let shown = visible(&mut app, &ctx);
    assert!(shown.contains("Share an image"), "{shown}");
    assert!(shown.contains("no question or answer"));
    let area = preview(&frame(&mut app, &ctx, vec![])).expect("a preview");
    click(&mut app, &ctx, "Copy image");
    let light = copied().pop().expect("a picture");
    assert_eq!(light.width, usize::from(card::WIDTH));
    let ratio = |w: f64, h: f64| h / w;
    let shape = ratio(area.width().into(), area.height().into());
    let whole = ratio(light.width as f64, light.height as f64);
    assert!((shape - whole).abs() < 0.01, "{shape} and {whole}");
    assert!(visible(&mut app, &ctx).contains("Image copied."));

    // Another choice is another picture, so nothing says that it was copied.
    click(&mut app, &ctx, "Dark");
    assert!(!visible(&mut app, &ctx).contains("Image copied."));
    click(&mut app, &ctx, "Copy image");
    let dark = copied().pop().expect("a picture");
    assert_eq!(dark.pixels[..3], [0x14, 0x1A, 0x18]);
    assert_eq!((dark.width, dark.height), (light.width, light.height));
    key(&mut app, &ctx, egui::Key::Escape);
    assert!(app.shell.dialog.is_none() && app.sharing.is_none());
}

#[test]
fn the_picture_starts_like_the_window() {
    let w = Workspace::new("share-dark");
    let mut app = w.app();
    let ctx = test_context();
    app.interface.theme = modelshot_engine::interface::Theme::Dark;
    app.adapt(&ctx);
    both(&mut app);
    click(&mut app, &ctx, "Share");
    click(&mut app, &ctx, "Copy image");
    let picture = copied().pop().expect("a picture");
    assert_eq!(picture.pixels[..3], [0x14, 0x1A, 0x18]);
}

#[test]
fn a_copy_that_fails_says_so_and_offers_to_save() {
    let w = Workspace::new("share-fail");
    let mut app = w.app();
    let ctx = test_context();
    both(&mut app);
    click(&mut app, &ctx, "Share");
    fail_to_copy(&mut app, &ctx);
    let shown = visible(&mut app, &ctx);
    assert!(
        shown.contains("No clipboard. Save the image instead."),
        "{shown}"
    );
    assert!(!shown.contains("Image copied") && copied().is_empty());
    click(&mut app, &ctx, "Copy image");
    assert_eq!(copied().len(), 1);
}

#[test]
fn the_text_says_what_the_picture_says() {
    let w = Workspace::new("share-text");
    let mut app = w.app();
    let ctx = test_context();
    both(&mut app);
    click(&mut app, &ctx, "Share");
    let place = place(&mut app, &ctx, "Copy text");
    button_at(&mut app, &ctx, WINDOW, place, true);
    let up = Input::PointerButton {
        pos: place,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: egui::Modifiers::NONE,
    };
    let output = frame(&mut app, &ctx, vec![up]);
    let text = output
        .platform_output
        .commands
        .iter()
        .find_map(|c| match c {
            egui::OutputCommand::CopyText(text) => Some(text.clone()),
            _ => None,
        });
    let text = text.expect("a text");
    let (old, new) = (app.baseline.clone().unwrap(), app.current.clone().unwrap());
    let card = modelshot_engine::share::picture(old.study(), new.study().unwrap(), true).unwrap();
    assert_eq!(text, modelshot_engine::share::text(&card));
    assert!(visible(&mut app, &ctx).contains("Text copied."));
}

#[test]
fn a_saved_picture_gets_its_ending_and_replaces_nothing() {
    let w = Workspace::new("share-save");
    let mut app = w.app();
    let ctx = test_context();
    let [a, _] = example(&mut app);
    app.perform(Action::Open(a)).unwrap();
    app.page = Page::Inspect;
    statistics(&mut app);
    click(&mut app, &ctx, "Share");
    click(&mut app, &ctx, "Save image…");
    frame(&mut app, &ctx, vec![]);
    let dialog = visible(&mut app, &ctx);
    let name = |line: &str| line.starts_with("modelshot-20") && line.ends_with("Z.png");
    assert!(dialog.lines().any(name), "{dialog}");
    assert!(matches!(app.picker, Some(Picker::Picture)) && app.shell.dialog.is_none());

    // Without a file the picture is still there to copy.
    key(&mut app, &ctx, egui::Key::Escape);
    frame(&mut app, &ctx, vec![]);
    assert!(app.picker.is_none() && app.sharing.is_some());
    assert!(visible(&mut app, &ctx).contains("Copy image"));

    let folder = app.home.exports().unwrap();
    app.picked(Picker::Picture, folder.join("mine")).unwrap();
    let file = fs::read(folder.join("mine.png")).unwrap();
    assert!(file.starts_with(b"\x89PNG"));
    assert!(app.sharing.is_none());
    assert!(
        app.status
            .as_ref()
            .unwrap()
            .0
            .starts_with("Saved the image to ")
    );
}

#[test]
fn a_picture_that_cannot_be_saved_stays_as_it_was_chosen() {
    let w = Workspace::new("share-taken");
    let mut app = w.app();
    let ctx = test_context();
    both(&mut app);
    let folder = app.home.exports().unwrap();
    let taken = folder.join("mine.png");
    fs::write(&taken, "something else").unwrap();
    click(&mut app, &ctx, "Share");
    click(&mut app, &ctx, "Dark");
    click(&mut app, &ctx, "Save image…");
    app.picker = None;
    app.picked(Picker::Picture, folder.join("mine")).unwrap();
    assert_eq!(fs::read(&taken).unwrap(), b"something else");
    let shown = visible(&mut app, &ctx);
    assert!(
        shown.contains("already exists") && shown.contains("Copy image"),
        "{shown}"
    );
    let chosen = app.sharing.as_ref().unwrap().picture();
    click(&mut app, &ctx, "Copy image");
    let copied = copied().remove(0);
    assert!(copied.pixels == chosen.pixels && copied.pixels[0] < 0x80);
    app.picked(Picker::Picture, folder.join("other")).unwrap();
    assert!(folder.join("other.png").exists() && app.sharing.is_none());
}

#[test]
fn enter_on_the_button_asks_where_to_save_and_saves_nothing_yet() {
    let w = Workspace::new("share-enter");
    let mut app = w.app();
    let ctx = test_context();
    both(&mut app);
    click(&mut app, &ctx, "Share");
    let folder = app.home.exports().unwrap();
    let files = || fs::read_dir(&folder).unwrap().count();
    let button = place(&mut app, &ctx, "Save image…");
    let reached = |ctx: &Context| {
        let used = ctx.memory(|m| m.focused())?;
        ctx.read_response(used).filter(|r| r.rect.contains(button))
    };
    for _ in 0..40 {
        if reached(&ctx).is_none() {
            key(&mut app, &ctx, egui::Key::Tab);
        }
    }
    assert!(reached(&ctx).is_some(), "the button was never reached");
    let enter = |pressed, modifiers| Input::Key {
        key: egui::Key::Enter,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers,
    };
    let (none, ctrl) = (egui::Modifiers::NONE, egui::Modifiers::CTRL);
    for modifiers in [ctrl, none] {
        frame(&mut app, &ctx, vec![enter(true, modifiers)]);
        assert!(app.picker.is_some());
        // Whoever holds the key has not chosen a file either.
        for _ in 0..3 {
            frame(&mut app, &ctx, vec![enter(true, modifiers)]);
        }
        assert_eq!(files(), 0, "nobody has chosen a file yet");
        if modifiers == ctrl {
            frame(&mut app, &ctx, vec![enter(false, modifiers)]);
            key(&mut app, &ctx, egui::Key::Escape);
            frame(&mut app, &ctx, vec![]);
            assert!(app.picker.is_none() && app.shell.dialog.is_some());
            for _ in 0..40 {
                if reached(&ctx).is_none() {
                    key(&mut app, &ctx, egui::Key::Tab);
                }
            }
        }
    }
    // Now it is the button of the file dialog.
    frame(&mut app, &ctx, vec![enter(false, none)]);
    frame(&mut app, &ctx, vec![enter(true, none)]);
    frame(&mut app, &ctx, vec![]);
    assert_eq!(files(), 1);
}

#[test]
fn the_name_of_the_file_can_be_typed_at_once() {
    let w = Workspace::new("share-name");
    let mut app = w.app();
    let ctx = test_context();
    both(&mut app);
    click(&mut app, &ctx, "Share");
    let button = place(&mut app, &ctx, "Save image…");
    forms::tab_until(&mut app, &ctx, button);
    key(&mut app, &ctx, egui::Key::Enter);
    // Somebody can type faster than the dialog opens.
    for letter in ["m", "i", "n", "e", "", "", "s"] {
        frame(&mut app, &ctx, vec![Input::Text(letter.into())]);
    }
    assert!(ctx.text_edit_focused());
    let dialog = visible(&mut app, &ctx);
    assert!(
        dialog.contains("mines.png") && !dialog.contains("modelshot-20"),
        "{dialog}"
    );

    // Without a file the cursor returns to the button.
    key(&mut app, &ctx, egui::Key::Escape);
    key(&mut app, &ctx, egui::Key::Escape);
    for _ in 0..4 {
        frame(&mut app, &ctx, vec![]);
    }
    assert!(app.picker.is_none());
    let button = place(&mut app, &ctx, "Save image…");
    assert!(forms::cursor_at(&ctx, button));
}

#[test]
fn the_name_of_an_own_benchmark_goes_in_only_when_it_is_ticked() {
    let w = Workspace::new("share-name");
    let mut app = w.app();
    let ctx = test_context();
    let pack = modelshot_engine::draft::Draft::example().pack().unwrap();
    let settings = Settings {
        pack: Some(pack),
        ..Default::default()
    };
    let plan = Plan::new(settings, 5, 1).unwrap();
    let rows = plan.tasks.iter().map(|task| {
        let answer = modelshot_core::study::Response::answer(task.reference.clone());
        modelshot_core::study::Observation::new(task, 1, answer, None).unwrap()
    });
    let rows = rows.collect();
    let model = Model::new(Provider::Manual, "example".into());
    let record = Record::new(model, plan, None, rows).unwrap();
    let path = app.home.save(&record, None).unwrap();
    app.perform(Action::Open(path)).unwrap();
    app.page = Page::Inspect;
    statistics(&mut app);
    click(&mut app, &ctx, "Share");
    let facts = |app: &App| app.sharing.as_ref().unwrap().said_in_words();
    assert!(facts(&app).contains("A custom benchmark, name not shown"));
    click(&mut app, &ctx, "Show the name of the question set");
    assert!(
        facts(&app).contains("Everyday-questions"),
        "{}",
        facts(&app)
    );
}

#[test]
fn a_key_of_this_session_never_gets_into_a_picture() {
    let w = Workspace::new("share-key");
    let mut app = w.app();
    let secret = "synthetic-key-for-tests-only";
    let plan = Plan::new(Settings::default(), 5, 1).unwrap();
    let rows = plan.tasks.iter().map(|task| {
        let answer = modelshot_core::study::Response::answer(task.reference.clone());
        modelshot_core::study::Observation::new(task, 1, answer, None).unwrap()
    });
    let rows = rows.collect();
    // Pasted into the wrong field.
    let model = Model::new(Provider::Manual, secret.into());
    let record = Record::new(model, plan, None, rows).unwrap();
    let path = app.home.save(&record, None).unwrap();
    app.perform(Action::Open(path)).unwrap();
    app.page = Page::Inspect;
    app.connections.enter(Provider::Anthropic, secret);
    let error = app.perform(Action::Share).unwrap_err().to_string();
    assert!(error.contains("credential") && !error.contains(secret));
    assert!(app.sharing.is_none() && app.shell.dialog.is_none());
}

#[test]
fn the_button_is_there_when_a_picture_can_tell_the_result() {
    let w = Workspace::new("share-where");
    let mut app = w.app();
    let ctx = test_context();
    let offered = |app: &mut App| {
        statistics(app);
        frame(app, &ctx, vec![]);
        text_place(&frame(app, &ctx, vec![]), "Share").is_some()
    };
    let [a, b] = example(&mut app);
    app.perform(Action::Open(b)).unwrap();
    app.page = Page::Compare;
    // One snapshot on the page for two is no comparison yet.
    assert!(app.comparison.is_none() && !offered(&mut app));
    app.page = Page::Inspect;
    assert!(offered(&mut app));
    app.perform(Action::Pin(a)).unwrap();
    app.page = Page::Compare;
    app.update_comparison();
    assert!(offered(&mut app));
    let old = w.0.join("first-version.json");
    modelshot_core::demo(9).unwrap().1.save(&old).unwrap();
    app.perform(Action::Open(old)).unwrap();
    app.page = Page::Inspect;
    assert!(!offered(&mut app));
}

#[test]
fn the_picture_has_the_colors_of_the_window() {
    for (window, picture) in [(&LIGHT, &card::LIGHT), (&DARK, &card::DARK)] {
        for (what, a, b) in [
            ("ink", window.ink, picture.ink),
            ("secondary", window.secondary, picture.secondary),
            ("good", window.good, picture.good),
            ("good_soft", window.good_soft, picture.good_soft),
            ("good_mark", window.good_mark, picture.good_mark),
            ("bad", window.bad, picture.bad),
            ("bad_soft", window.bad_soft, picture.bad_soft),
            ("bad_mark", window.bad_mark, picture.bad_mark),
            ("warn", window.warn, picture.warn),
            ("warn_soft", window.warn_soft, picture.warn_soft),
            ("warn_mark", window.warn_mark, picture.warn_mark),
            ("on_mark", window.on_mark, picture.on_mark),
        ] {
            let [_, red, green, blue] = b.to_be_bytes();
            assert_eq!(a, Color32::from_rgb(red, green, blue), "{what}");
        }
    }
}
