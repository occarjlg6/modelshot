use super::*;
use egui::{
    Color32, Context, Event as Input, PointerButton, Pos2, RawInput, Rect, Shape, Vec2,
    collapsing_header::CollapsingState, vec2,
};
use std::{
    fs,
    sync::atomic::{AtomicUsize, Ordering},
};

mod adding;
mod benchmarks;
mod clicks;
mod closing;
mod community;
pub(super) mod connect;
mod evidence;
mod find;
mod finding;
mod follow;
mod forms;
mod guide;
mod help;
mod history;
mod interface;
mod keyboard;
mod layout;
mod market;
mod partial;
mod reading;
mod removal;
pub(super) mod runs;
mod same;
mod saved;
pub(super) mod share;
mod start;
mod visits;
mod ways;

struct Workspace(PathBuf);
impl Workspace {
    fn new(name: &str) -> Self {
        // Tests run side by side, and two can ask for one name in the same
        // millisecond. macOS once reported a new name as taken, so a taken
        // name leads to the next one.
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        loop {
            let path = std::env::temp_dir().join(format!(
                "modelshot-{name}-{}-{}-{}",
                std::process::id(),
                now_ms().unwrap(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(e) => panic!("{}: {e}", path.display()),
            }
        }
    }

    /// The app of somebody who knows it: with the sidebar, whose entries are
    /// always there to click, and with the simulation and the built-in
    /// questions chosen for a new check. `first` is what a new installation
    /// shows.
    fn app(&self) -> App {
        let mut app = self.first();
        app.interface.navigation = Navigation::Sidebar;
        simulate(&mut app);
        app
    }

    fn first(&self) -> App {
        App::from_home(Home(self.0.clone()), None).unwrap()
    }
}
impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Two simulated snapshots of the built-in benchmark, compared like those of
/// the offline example. They have other models and Fresh questions too.
fn built_in_pair(app: &mut App) {
    let (first, last) = modelshot_engine::simulated(42).unwrap();
    let folder = app.home.0.join("examples");
    fs::create_dir_all(&folder).unwrap();
    let open = |record, name| {
        let file = app.home.save(record, Some(&folder.join(name))).unwrap();
        Arc::new(Opened::load(file).unwrap())
    };
    let first = open(&first, "first.modelshot");
    let last = open(&last, "last.modelshot");
    app.set_current(last);
    app.replaced = Some(app.baseline.replace(first));
    app.update_comparison();
    app.page = Page::Compare;
    app.reading.tab = results::Tab::Statistics;
}

/// Choose the simulation and the built-in questions for a new check, which both
/// wait under "More options".
fn simulate(app: &mut App) {
    app.editor.chosen = true;
    app.editor.table = false;
}

/// Unfold "More options" of a step, as somebody left it who uses them.
fn unfold(ctx: &Context, step: steps::Step) {
    let id = steps::more_id(step);
    let mut state = CollapsingState::load_with_default_open(ctx, id, false);
    state.set_open(true);
    state.store(ctx);
}

/// Go on from the form of a new check to its last step.
fn to_the_check(app: &mut App, ctx: &Context) {
    for _ in 0..2 {
        if app.page == Page::New {
            click(app, ctx, "Continue");
        }
    }
    assert_eq!(app.page, Page::Confirm { schedule: false });
}

/// From the review of a repeated check, which opens at once, to its form.
fn to_the_form(app: &mut App, ctx: &Context) {
    assert_eq!(app.page, Page::Confirm { schedule: false });
    click(app, ctx, "Change model or settings");
    assert!(app.page == Page::New && app.editor.paired);
}

/// Show the numbers behind the open result.
fn statistics(app: &mut App) {
    app.reading.tab = results::Tab::Statistics;
}

/// The window size the application starts with.
const WINDOW: Vec2 = vec2(1160., 815.);

fn frame(app: &mut App, ctx: &Context, events: Vec<Input>) -> egui::FullOutput {
    frame_at(app, ctx, WINDOW, events)
}

fn frame_at(app: &mut App, ctx: &Context, size: Vec2, events: Vec<Input>) -> egui::FullOutput {
    frame_when(app, ctx, size, None, events)
}

/// A frame at a time of its own, for what depends on how fast somebody is.
fn frame_when(
    app: &mut App,
    ctx: &Context,
    size: Vec2,
    time: Option<f64>,
    events: Vec<Input>,
) -> egui::FullOutput {
    let input = RawInput {
        time,
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
        events,
        ..Default::default()
    };
    let mut result = ctx.run_ui(input, |ui| {
        app.tick(ui.ctx());
        app.frame(ui);
    });
    // The test reads widget positions without a renderer.
    result.textures_delta.clear();
    result
}

fn click(app: &mut App, ctx: &Context, title: &str) {
    let pos = place(app, ctx, title);
    press_at(app, ctx, WINDOW, pos);
}

/// Where a button with this text is, also further down on the page.
fn place(app: &mut App, ctx: &Context, title: &str) -> Pos2 {
    frame(app, ctx, vec![]);
    for distance in [100_000.].into_iter().chain([-300.; 12]) {
        let output = frame(app, ctx, vec![]);
        if let Some(found) = text_place(&output, title) {
            return found.center();
        }
        turn_wheel(app, ctx, WINDOW, distance);
    }
    panic!("Cannot find button {title} on {:?}", app.page)
}

/// Where a picture of the window shows a text.
fn text_place(output: &egui::FullOutput, wanted: &str) -> Option<Rect> {
    output.shapes.iter().find_map(|s| match &s.shape {
        Shape::Text(t) if t.galley.text() == wanted => Some(t.visual_bounding_rect()),
        _ => None,
    })
}

/// A click some time after the last one.
fn press_at(app: &mut App, ctx: &Context, size: Vec2, pos: Pos2) {
    ctx.input_mut(|i| i.time += 0.6);
    press_again(app, ctx, size, pos);
}

/// A click right after the last one, as in a double click.
fn press_again(app: &mut App, ctx: &Context, size: Vec2, pos: Pos2) {
    for pressed in [true, false] {
        button_at(app, ctx, size, pos, pressed);
    }
}

fn button_at(app: &mut App, ctx: &Context, size: Vec2, pos: Pos2, pressed: bool) {
    let button = Input::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    frame_at(app, ctx, size, vec![Input::PointerMoved(pos), button]);
}

/// Turn the wheel over the page and wait until it has come to rest. A
/// negative distance goes down.
fn turn_wheel(app: &mut App, ctx: &Context, size: Vec2, distance: f32) {
    let wheel = Input::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: vec2(0., distance),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: Default::default(),
    };
    let over = Input::PointerMoved(Pos2::new(size.x * 0.52, size.y * 0.6));
    frame_at(app, ctx, size, vec![over, wheel]);
    for _ in 0..30 {
        frame_at(app, ctx, size, vec![]);
    }
}

/// Press a key and let it go.
fn key(app: &mut App, ctx: &Context, key: egui::Key) {
    let events = [true, false].map(|pressed| Input::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    });
    frame(app, ctx, events.into());
}

#[test]
fn desktop_click_through_demo_review_export_and_recovery() {
    let workspace = Workspace::new("desktop");
    let mut app = workspace.app();
    let ctx = Context::default();
    install(&ctx);
    app.perform(Action::Demo).unwrap();
    let expiry = Instant::now() + Duration::from_secs(10);
    while app.job.is_some() && Instant::now() < expiry {
        frame(&mut app, &ctx, vec![]);
        std::thread::yield_now();
    }
    assert!(app.job.is_none());
    assert_eq!(app.page, Page::Compare, "{:?}", app.status);
    assert!(app.comparison.is_some());
    assert!(app.history.entries.is_empty());
    assert!(
        app.current
            .as_ref()
            .unwrap()
            .entry
            .path
            .starts_with(app.home.0.join("examples"))
    );
    let latest = app.current.as_ref().unwrap().entry.path.clone();
    let before = fs::read(&latest).unwrap();
    app.picked(Picker::Open, latest.clone()).unwrap();
    assert_eq!(app.page, Page::Compare);
    let path = workspace.0.join("report.html");
    app.picked(Picker::Export, path.clone()).unwrap();
    assert!(fs::read_to_string(&path).unwrap().contains("replay-001"));
    let prior = fs::read(&path).unwrap();
    let error = app
        .picked(Picker::Export, path.clone())
        .unwrap_err()
        .to_string();
    assert!(error.contains("already exists"), "{error}");
    assert_eq!(fs::read(path).unwrap(), prior);
    app.perform(Action::Regrade).unwrap();
    assert!(app.history.entries.is_empty());
    assert!(
        app.status
            .as_ref()
            .unwrap()
            .0
            .contains("No changes to save")
    );
    click(&mut app, &ctx, "This check");
    assert_eq!(app.page, Page::Inspect);
    app.perform(Action::PrepareReview("replay-001".into(), 1))
        .unwrap();
    app.action = Some(Action::SubmitReview);
    frame(&mut app, &ctx, vec![]);
    let review = app.review.as_mut().unwrap();
    assert!(review.error.as_deref().unwrap().contains("reviewer name"));
    review.name = "Fixture reviewer".into();
    for mark in &mut review.marks {
        mark.pass = Some(false);
        mark.evidence = "The simulated answer differs from the reference.".into();
    }
    app.perform(Action::SubmitReview).unwrap();
    assert_eq!(app.history.entries.len(), 1);
    assert_eq!(fs::read(&latest).unwrap(), before);
    fs::remove_file(app.home.index_path()).unwrap();
    let restored = App::from_home(app.home.clone(), Some(latest)).unwrap();
    assert_eq!(restored.history.entries.len(), 1);
    assert_eq!(restored.page, Page::Inspect);
    assert!(restored.home.index_path().is_file());
}

#[test]
fn capture_permissions_never_arm_a_remote_schedule_or_sandbox() {
    let workspace = Workspace::new("consent");
    let mut app = workspace.app();
    let ctx = Context::default();
    install(&ctx);
    app.page = Page::New;
    app.editor.provider = Provider::Openai;
    app.editor.name = "sample".into();
    app.editor.consent = true;
    app.editor.settings.code = true;
    app.editor.execute = true;
    click(&mut app, &ctx, "Schedule");
    assert_eq!(app.page, Page::Schedule);
    assert!(!app.editor.consent);
    assert!(!app.editor.execute);
    assert!(app.timer.is_none());
    assert!(app.job.is_none());
    app.perform(Action::SaveDefaults).unwrap();
    let restored = workspace.app();
    assert_eq!(restored.editor.provider, Provider::Openai);
    assert!(restored.editor.settings.code);
    assert!(!restored.editor.consent);
    assert!(restored.timer.is_none());
    assert!(restored.job.is_none());
}

#[test]
fn a_bad_open_does_not_prevent_access_to_other_files() {
    let workspace = Workspace::new("invalid");
    let mut app =
        App::from_home(Home(workspace.0.clone()), Some(workspace.0.join("missing"))).unwrap();
    assert!(matches!(app.status, Some((_, true))));
    assert_eq!(app.page, Page::Home);
    let ctx = Context::default();
    install(&ctx);
    for page in [
        Page::Home,
        Page::Snapshots,
        Page::New,
        Page::Inspect,
        Page::Compare,
        Page::Schedule,
        Page::Library,
        Page::Settings,
    ] {
        app.page = page;
        assert!(!frame(&mut app, &ctx, vec![]).shapes.is_empty());
    }
}

#[test]
fn damaged_defaults_allow_offline_work_and_explicit_recovery() {
    let workspace = Workspace::new("repair");
    let home = Home(workspace.0.clone());
    home.init().unwrap();
    let damaged = b"{broken personal settings";
    fs::write(home.preferences_path(), damaged).unwrap();
    let mut app = workspace.app();
    assert!(app.preferences_issue);
    assert_eq!(app.editor.provider, Provider::Mock);
    assert!(!app.editor.consent);
    assert!(app.perform(Action::SaveDefaults).is_err());
    let ctx = Context::default();
    install(&ctx);
    app.perform(Action::Demo).unwrap();
    let expiry = Instant::now() + Duration::from_secs(10);
    while app.job.is_some() && Instant::now() < expiry {
        frame(&mut app, &ctx, vec![]);
        std::thread::yield_now();
    }
    assert_eq!(app.page, Page::Compare, "{:?}", app.status);
    let latest = app.current.as_ref().unwrap().entry.path.clone();
    let mut restarted = App::from_home(home.clone(), Some(latest)).unwrap();
    assert_eq!(restarted.page, Page::Inspect);
    assert_eq!(fs::read(home.preferences_path()).unwrap(), damaged);
    click(&mut restarted, &ctx, "Keep old file and reset defaults");
    assert!(!restarted.preferences_issue, "{:?}", restarted.status);
    assert_eq!(home.settings().unwrap().provider, Provider::Mock);
    assert!(restarted.history.entries.is_empty());
}
#[test]
fn comparison_metadata_controls_are_independent() {
    let workspace = Workspace::new("columns");
    let mut app = workspace.app();
    built_in_pair(&mut app);
    app.reading.open(None, None);
    let ctx = Context::default();
    install(&ctx);
    ctx.global_style_mut(|s| s.animation_time = 0.);
    // A tall viewport covers the whole evidence section. Click the real
    // controls by the coordinates painted by egui on the previous frame.
    let mut draw = |events: Vec<Input>| {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1250., 3000.))),
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| app.frame(ui));
        output.textures_delta.clear();
        output
            .shapes
            .into_iter()
            .filter_map(|s| match s.shape {
                Shape::Text(t) => Some((
                    t.galley.text().to_owned(),
                    t.visual_bounding_rect().center(),
                )),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let mut press = |prefix: &str, index: usize| {
        draw(vec![]);
        let labels = draw(vec![]);
        let pos = labels
            .iter()
            .filter(|(s, _)| s.starts_with(prefix))
            .nth(index)
            .unwrap_or_else(|| panic!("Cannot find {prefix} #{index} among {labels:?}"))
            .1;
        for pressed in [true, false] {
            draw(vec![
                Input::PointerMoved(pos),
                Input::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                },
            ]);
        }
        draw(vec![]);
        let items = draw(vec![]);
        assert!(!items.iter().any(|(s, _)| s.contains("use of widget ID")));
        let visible = |name: &str| {
            items
                .iter()
                .any(|(s, _)| s.contains(&format!("returned {name:?}")))
        };
        (visible("perfect"), visible("regressed"))
    };
    assert_eq!(press("replay-001", 0), (false, false));
    assert_eq!(press("Response metadata", 0), (true, false));
    assert_eq!(press("Response metadata", 1), (true, true));
    assert_eq!(press("Response metadata", 0), (false, true));
    assert_eq!(press("Response metadata", 1), (false, false));
}

#[test]
fn pins_survive_restart_and_scheduled_results_do_not_steal_focus() {
    let workspace = Workspace::new("pins");
    let mut app = workspace.app();
    let (a, b) = modelshot_engine::simulated(19).unwrap();
    let first = app.home.save(&a, None).unwrap();
    let second = app.home.save(&b, None).unwrap();
    app.perform(Action::Refresh).unwrap();
    app.perform(Action::Pin(first)).unwrap();
    let mut app = workspace.app();
    assert_eq!(app.baseline.as_ref().unwrap().entry.id, a.id());
    assert!(!app.editor.paired);
    assert!(!app.editor.consent);
    assert!(!app.editor.execute);
    app.perform(Action::Open(second.clone())).unwrap();
    app.perform(Action::PrepareReview("replay-001".into(), 1))
        .unwrap();
    let (tx, events) = mpsc::channel();
    tx.send(Event::Done(Ok(second))).unwrap();
    // Simulate only delivery of a result, without ever arming a timer.
    app.job = Some(Job {
        events,
        cancel: Arc::new(false.into()),
        provider: Provider::Mock,
        scheduled: true,
        progress: 1,
        total: 1,
        waiting: None,
        base: app.current.clone(),
    });
    app.poll(&Context::default()).unwrap();
    assert_eq!(app.page, Page::Inspect);
    assert!(app.review.is_some());
    assert_eq!(app.baseline.as_ref().unwrap().entry.id, a.id());
    app.perform(Action::Unpin).unwrap();
    assert!(workspace.app().baseline.is_none());
}

#[test]
fn local_form_defaults_preserve_endpoint_and_extras_without_permissions() {
    let workspace = Workspace::new("local-prefs");
    let mut app = workspace.app();
    let mut model = Model::new(Provider::Compatible, "local".into());
    model.endpoint = Some("http://127.0.0.1:6789".into());
    app.editor = Editor::from(modelshot_engine::storage::Preferences {
        provider: model.provider,
        model: model.requested.clone(),
        desktop_endpoint: model.endpoint.clone(),
        desktop_code: true,
        desktop_writing: true,
        desktop_repository: true,
        ..Default::default()
    });
    app.editor.consent = true;
    app.editor.execute = true;
    app.perform(Action::SaveDefaults).unwrap();
    let restored = workspace.app();
    assert_eq!(restored.editor.model().unwrap(), model);
    let s = &restored.editor.settings;
    assert!(s.code && s.writing && s.repository);
    assert!(!restored.editor.execute && !restored.editor.consent && restored.timer.is_none());
}
#[test]
fn a_panic_during_capture_waits_for_the_request_in_flight() {
    let workspace = Workspace::new("panic-during-capture");
    let mut app = workspace.app();
    let (sender, events) = mpsc::channel();
    let cancel = Arc::new(AtomicBool::new(false));
    app.job = Some(Job {
        events,
        cancel: Arc::clone(&cancel),
        provider: Provider::Mock,
        scheduled: false,
        progress: 1,
        total: 4,
        waiting: None,
        base: None,
    });
    let worker = std::thread::spawn(move || {
        let end = Instant::now() + Duration::from_secs(10);
        while !cancel.load(Ordering::Acquire) && Instant::now() < end {
            std::thread::yield_now();
        }
        // Without a waiting app the receiver is gone and these sends fail.
        std::thread::sleep(Duration::from_millis(50));
        sender.send(Event::Progress(2, 4)).is_ok()
            && sender.send(Event::Done(Ok("saved".into()))).is_ok()
    });
    let lost = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let _app = app;
        panic!("window lost");
    }));
    assert!(lost.is_err() && worker.join().unwrap());
}

#[test]
fn pick_pack_prepare_and_import_a_manual_sheet() {
    let workspace = Workspace::new("desktop-manual");
    let mut app = workspace.app();
    let pack = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/dispatch.json");
    app.picked(Picker::SelectPack, pack).unwrap();
    app.editor.name = "local answer sheet".into();
    app.editor.provider = Provider::Manual;
    app.editor.seed = "142".into();
    let path = app.home.exports().unwrap().join("manual answers.json");
    app.picked(Picker::Prepare, path.clone()).unwrap();
    assert!(manual::companion(&path).is_file());
    let mut sheet: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert!(sheet.get("plan").is_none());
    let rows = sheet["responses"].as_array_mut().unwrap();
    assert_eq!(rows.len(), 2);
    for row in rows {
        assert!(row.get("reference").is_none());
        row["answer"] = serde_json::Value::String(r#"{"minutes":14,"route":"direct"}"#.into());
    }
    fs::write(&path, serde_json::to_vec(&sheet).unwrap()).unwrap();
    app.picked(Picker::Import, path).unwrap();
    let ctx = Context::default();
    let end = Instant::now() + Duration::from_secs(10);
    while app.job.is_some() && Instant::now() < end {
        app.poll(&ctx).unwrap();
        std::thread::yield_now();
    }
    let run = app.current.as_ref().unwrap().study().unwrap().run();
    assert_eq!(run.model.provider, Provider::Manual);
    assert_eq!(run.plan.settings.pack.as_ref().unwrap().name, "dispatch");
    assert_eq!(run.observations.len(), 2);
    assert!(
        run.observations
            .iter()
            .all(|o| o.original.fraction().is_some())
    );
    assert_eq!(app.history.entries.len(), 1);
    assert!(!app.editor.consent && !app.editor.execute);
}

#[test]
fn window_check_rejects_empty_blank_or_one_sided_frames() {
    use egui::ColorImage;
    let (navigation, page) = (LIGHT.chrome, LIGHT.sheet);
    assert!(!window_visible(&ColorImage::filled([0, 0], page)));
    let mut frame = ColorImage::filled([800, 600], page);
    assert!(!window_visible(&frame));
    frame.pixels_mut()[..800 * 50].fill(navigation);
    assert!(window_visible(&frame));
    frame.pixels_mut().fill(navigation);
    assert!(!window_visible(&frame));
    frame.pixels_mut().fill(egui::Color32::BLACK);
    assert!(!window_visible(&frame));
    let icon =
        eframe::icon_data::from_png_bytes(include_bytes!("../assets/modelshot.png")).unwrap();
    assert_eq!((icon.width, icon.height), (256, 256));
}

#[test]
fn the_first_real_frame_passes_the_window_check_at_every_supported_width() {
    // Paint the welcome screen without a GPU, rebuild the rows of pixels that
    // the startup check samples, and give them to the check itself.
    let w = Workspace::new("window-check");
    let mut app = w.first();
    let ctx = test_context();
    for size in [vec2(880., 600.), WINDOW, vec2(1920., 1080.)] {
        frame_at(&mut app, &ctx, size, vec![]);
        let output = frame_at(&mut app, &ctx, size, vec![]);
        let [width, height] = [size.x as usize, size.y as usize];
        let mut image = egui::ColorImage::filled([width, height], Color32::BLACK);
        for row in [4, height * 3 / 4] {
            let pixels = &mut image.pixels_mut()[row * width..][..width];
            for clipped in &output.shapes {
                let Shape::Rect(r) = &clipped.shape else {
                    continue;
                };
                let area = r.rect.intersect(clipped.clip_rect);
                if r.fill.a() < 255 || !area.y_range().contains(row as f32 + 0.5) {
                    continue;
                }
                for (x, pixel) in pixels.iter_mut().enumerate() {
                    if area.x_range().contains(x as f32 + 0.5) {
                        *pixel = r.fill;
                    }
                }
            }
        }
        assert!(window_visible(&image), "{size:?}");
    }
}

#[test]
fn community_pack_crosses_homes_without_capture_or_consent() {
    let alice = Workspace::new("author");
    let bob = Workspace::new("reader");
    let mut a = alice.app();
    let ctx = Context::default();
    install(&ctx);
    click(&mut a, &ctx, "Question sets");
    click(&mut a, &ctx, "BIG-Bench Extra Hard");
    let path = alice.0.join("exchange.modelshot-pack");
    a.picked(Picker::ExportPack, path.clone()).unwrap();
    // The suggested folder is hidden, so the message leads to it.
    let page = visible(&mut a, &ctx);
    assert!(page.contains("Show in folder"), "{page}");
    a.status = Some(("Another message.".into(), false));
    assert!(!visible(&mut a, &ctx).contains("Show in folder"));
    assert!(a.picked(Picker::ExportPack, path.clone()).is_err());
    let mut b = bob.app();
    b.picked(Picker::ImportPack, path.clone()).unwrap();
    assert!(b.home.library().unwrap().is_empty());
    assert_eq!(a.library.review, b.library.review);
    click(&mut b, &ctx, "Add to library");
    let files = b.home.library().unwrap();
    assert_eq!(files.len(), 1);
    fs::remove_file(path).unwrap();
    assert_eq!(
        modelshot_engine::load_pack(&files[0]).unwrap(),
        *a.library.review.unwrap()
    );
    click(&mut b, &ctx, "Use in a new check");
    assert_eq!(b.page, Page::New);
    assert!(!b.editor.consent && b.job.is_none() && b.history.entries.is_empty());
    let preview = b.editor.preview(None).unwrap().clone();
    assert_eq!(preview, b.editor.plan(None).unwrap().0);
    assert_eq!(preview.tasks.len(), 30);
    assert_eq!(bob.app().home.library().unwrap(), files);
}

#[test]
fn an_entered_key_stays_out_of_saved_defaults_and_with_its_provider() {
    let w = Workspace::new("ephemeral");
    let mut a = w.app();
    a.editor.provider = Provider::Anthropic;
    a.editor.name = "synthetic".into();
    let token = "synthetic-token-for-offline-testing";
    a.connections.enter(Provider::Anthropic, token);
    a.perform(Action::SaveDefaults).unwrap();
    assert!(
        !fs::read_to_string(a.home.preferences_path())
            .unwrap()
            .contains(token)
    );
    // Another start of the application knows nothing of it.
    assert!(
        w.app()
            .connections
            .key(Provider::Anthropic)
            .unwrap()
            .is_none()
    );
    a.editor.name = token.into();
    assert!(a.perform(Action::SaveDefaults).is_err());
    a.perform(Action::Demo).unwrap();
    a.perform(Action::Recheck).unwrap();
    // It is there for the next run with that provider and for no other one.
    assert!(a.connections.key(Provider::Anthropic).unwrap().is_some());
    for other in [Provider::Openai, Provider::Gemini, Provider::Openrouter] {
        assert!(a.connections.key(other).unwrap().is_none());
    }
    // The key of one provider is kept out of the defaults of another one too.
    a.restore_draft();
    a.editor.provider = Provider::Openai;
    assert!(a.perform(Action::SaveDefaults).is_err());
}

fn texts(output: egui::FullOutput) -> Vec<String> {
    output
        .shapes
        .into_iter()
        .filter_map(|s| match s.shape {
            Shape::Text(t) => Some(t.galley.text().to_owned()),
            _ => None,
        })
        .collect()
}

fn visible(app: &mut App, ctx: &Context) -> String {
    frame(app, ctx, vec![]);
    texts(frame(app, ctx, vec![])).join("\n")
}

/// The answers in the list, by the identifier each row shows on its own.
fn listed(app: &mut App, ctx: &Context) -> Vec<String> {
    frame(app, ctx, vec![]);
    let mut rows = texts(frame(app, ctx, vec![]));
    rows.retain(|s| {
        ["replay-", "fresh-"]
            .iter()
            .filter_map(|track| s.strip_prefix(track))
            .any(|n| n.len() == 3 && n.chars().all(|c| c.is_ascii_digit()))
    });
    rows
}

fn test_context() -> Context {
    let ctx = Context::default();
    install(&ctx);
    ctx.all_styles_mut(|s| {
        s.animation_time = 0.;
        s.scroll_animation = egui::style::ScrollAnimation::none();
    });
    // The first frame loads the typeface. Without it a test that clears the
    // memory before it draws would measure other letters.
    let mut first = ctx.run_ui(RawInput::default(), |_| {});
    first.textures_delta.clear();
    ctx
}

#[test]
fn first_run_is_offline_and_advanced_controls_are_optional() {
    let w = Workspace::new("first-run");
    let mut app = w.first();
    let ctx = test_context();
    let home = visible(&mut app, &ctx);
    for text in ["Add a model", "See an example", "Take the tour", "Menu"] {
        assert!(home.contains(text));
    }
    for text in [
        "Replay",
        "Compare",
        "Evidence",
        "API key",
        "Rebuild index",
        "Max requests",
    ] {
        // Sentences may use these words, but no control is named so.
        assert!(home.lines().all(|line| line != text), "{home}");
    }
    click(&mut app, &ctx, "Add a model");
    let form = visible(&mut app, &ctx);
    for text in ["Anthropic", "Ollama", "Choose where your model runs."] {
        assert!(form.contains(text), "{form}");
    }
    for text in [
        "Simulation",
        "Seed",
        "Attempts per task",
        "Difficulty",
        "API key",
        "Temperature",
        "Run Rust",
        "Save defaults",
    ] {
        assert!(!form.contains(text), "{form}");
    }
    // Nothing is chosen for anybody, so there is no way on yet.
    click(&mut app, &ctx, "Continue");
    assert_eq!(app.editor.step, steps::Step::Model);
    click(&mut app, &ctx, "More options");
    click(&mut app, &ctx, "Simulation");
    assert!(visible(&mut app, &ctx).contains("Save defaults"));
    click(&mut app, &ctx, "Continue");
    let questions = visible(&mut app, &ctx);
    for text in [
        "What do you want to ask it?",
        "Right answer",
        "Write at least one question with its right answer.",
    ] {
        assert!(questions.contains(text), "{questions}");
    }
    assert!(!questions.contains("Attempts per task"), "{questions}");
    click(&mut app, &ctx, "More options");
    assert!(visible(&mut app, &ctx).contains("Attempts per task"));
    click(&mut app, &ctx, "Quick");
    let plan = app.editor.preview(None).unwrap().clone();
    click(&mut app, &ctx, "Continue");
    let check = visible(&mut app, &ctx);
    for text in [
        "Ask All correct 12 questions",
        "Scripted answers. Nothing is sent and nothing is billed.",
    ] {
        assert!(check.contains(text), "{check}");
    }
    click(&mut app, &ctx, "Check now");
    let deadline = Instant::now() + Duration::from_secs(8);
    while app.job.is_some() && Instant::now() < deadline {
        app.poll(&ctx).unwrap();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(app.page, Page::Inspect, "{:?}", app.status);
    let current = app.current.as_ref().unwrap();
    assert!(current.entry.simulated);
    assert_eq!(current.study().unwrap().run().plan, plan);
    let summary = visible(&mut app, &ctx);
    assert!(summary.contains("6 of 6 right"), "{summary}");
    assert!(!summary.contains("replay-001"));
    click(&mut app, &ctx, "More");
    click(&mut app, &ctx, "Statistics");
    let summary = visible(&mut app, &ctx);
    assert!(summary.contains("All 12 answers are right"));
    assert!(!summary.contains("replay-001"));
    click(&mut app, &ctx, "View answers");
    assert!(visible(&mut app, &ctx).contains("replay-001"));
}

#[test]
fn review_shows_limits_and_billing_before_authorization_and_back_forgets_the_consent() {
    let w = Workspace::new("review-step");
    let mut app = w.app();
    let ctx = test_context();
    click(&mut app, &ctx, "New check");
    click(&mut app, &ctx, "Anthropic");
    assert_eq!(app.editor.provider, Provider::Anthropic);
    app.editor.name = "offline-fixture".into();
    app.editor.table = false;
    let setup = visible(&mut app, &ctx);
    for label in ["Temperature", "Max requests", "I agree", "Check now"] {
        assert!(!setup.contains(label), "{setup}");
    }
    assert!(setup.contains("API key") && setup.contains("Get a key"));
    let questions = app.editor.preview(None).unwrap().clone();
    to_the_check(&mut app, &ctx);
    let review = visible(&mut app, &ctx);
    for text in ["12\nrequests at most", "cannot show what a check costs"] {
        assert!(review.contains(text), "missing {text:?} in {review}");
    }
    assert!(review.contains("API key") && !app.editor.consent);
    click(&mut app, &ctx, "Check now");
    assert!(app.job.is_none() && app.history.entries.is_empty());
    let fake = "synthetic-key-for-a-render-only-test";
    app.connections.enter(Provider::Anthropic, fake);
    click(
        &mut app,
        &ctx,
        "I agree to send these questions to Anthropic and to pay what it charges for the answers.",
    );
    assert!(app.editor.consent);
    click(&mut app, &ctx, "More options");
    click(&mut app, &ctx, "Full plan");
    frame(&mut app, &ctx, vec![Input::Text("1".into())]);
    let limited = visible(&mut app, &ctx);
    assert!(!limited.contains(fake));
    assert!(
        limited.contains("PARTIAL") && limited.contains("1/12 tasks"),
        "{limited}"
    );
    assert!(!app.editor.consent);
    assert_eq!(app.editor.preview(None).unwrap(), &questions);
    click(&mut app, &ctx, "Back");
    assert_eq!(app.page, Page::New);
    // The key stays for the next look at the review. The consent does not.
    assert!(app.connections.ready(Provider::Anthropic));
    assert!(!app.editor.consent && !app.editor.execute);
    click(&mut app, &ctx, "Back");
    assert_eq!(app.editor.step, steps::Step::Model);
    let form = visible(&mut app, &ctx);
    assert!(
        !form.contains(fake) && form.contains("Remove key"),
        "{form}"
    );
    assert!(app.job.is_none() && app.timer.is_none() && app.history.entries.is_empty());
}

#[test]
fn simulated_comparison_starts_on_changes_and_keeps_all_paired_answers_available() {
    let w = Workspace::new("changes");
    let mut app = w.app();
    let ctx = test_context();
    app.perform(Action::Demo).unwrap();
    statistics(&mut app);
    let summary = visible(&mut app, &ctx);
    assert!(
        summary.contains("8 of 25 questions scored lower than before")
            && summary.contains("Simulated"),
        "{summary}"
    );
    click(&mut app, &ctx, "View 10 changed answers");
    let changed = listed(&mut app, &ctx);
    assert_eq!((changed.len(), &*changed[0]), (10, "replay-001"));
    let first = visible(&mut app, &ctx);
    assert!(!first.contains("Question details") && !first.contains("Aggregate only"));
    click(&mut app, &ctx, "All 25");
    let all = listed(&mut app, &ctx);
    // The rest of the list is further down.
    assert!(all.len() > 10 && all.iter().all(|id| id.starts_with("replay-")));
    click(&mut app, &ctx, "Export report");
    let export = visible(&mut app, &ctx);
    assert!(
        export.contains("Aggregate only") && export.contains("Full reports contain private"),
        "{export}"
    );
    click(&mut app, &ctx, "Aggregate only");
    let safe = visible(&mut app, &ctx);
    assert!(
        app.redact && safe.contains("Only aggregate results will be exported"),
        "{safe}"
    );
    click(&mut app, &ctx, "Export comparison HTML…");
    assert!(matches!(app.picker, Some(Picker::Export)));
}

#[test]
fn lost_grades_are_separate_from_score_losses() {
    let w = Workspace::new("lost-grades");
    let mut app = w.app();
    let (a, _) = modelshot_engine::simulated(13).unwrap();
    let run = Capture {
        model: Model::new(Provider::Mock, "flaky".into()),
        plan: a.run().plan.recheck(14).unwrap(),
        parent_id: Some(a.id().to_owned()),
        answers: None,
    }
    .run(Permissions::default(), |_, _, _| {})
    .unwrap();
    app.perform(Action::Pin(app.home.save(&a, None).unwrap()))
        .unwrap();
    app.perform(Action::CompareWith(app.home.save(&run, None).unwrap()))
        .unwrap();
    let ctx = test_context();
    statistics(&mut app);
    let screen = visible(&mut app, &ctx);
    for text in [
        "All 4 comparable questions kept their score",
        "2 answers lost their grade and are left out.",
        "Partial coverage. Scores and changes use only what both checks have graded. Missing answers may bias them.",
        "6/6 graded before, 4/6 after",
    ] {
        assert!(screen.contains(text), "missing {text:?} in {screen}");
    }
    assert!(!screen.contains("scored lower"), "{screen}");
    click(&mut app, &ctx, "View 2 changed answers");
    let changed = visible(&mut app, &ctx);
    assert_eq!(changed.matches("Newly ungraded").count(), 2, "{changed}");
    // Nothing fell below full credit, so that list is not even offered.
    assert!(!changed.contains("Wrong"), "{changed}");
    click(&mut app, &ctx, "This check");
    let single = visible(&mut app, &ctx);
    assert!(
        single.contains("Ungraded 4") && !single.contains("Wrong"),
        "{single}"
    );
}

#[test]
fn pin_and_recheck_do_not_replace_the_new_snapshot_draft() {
    let w = Workspace::new("keep-draft");
    let mut app = w.app();
    let ctx = test_context();
    app.editor.provider = Provider::Ollama;
    app.editor.name = "my-draft".into();
    app.editor.system = "saved only in this form".into();
    let (a, b) = modelshot_engine::simulated(21).unwrap();
    app.perform(Action::Pin(app.home.save(&a, None).unwrap()))
        .unwrap();
    assert_eq!(app.editor.name, "my-draft");
    app.perform(Action::CompareWith(app.home.save(&b, None).unwrap()))
        .unwrap();
    click(&mut app, &ctx, "Check again");
    to_the_form(&mut app, &ctx);
    assert!(app.editor.paired && app.editor.system.is_empty());
    assert_eq!(app.editor.name, "regressed");
    click(&mut app, &ctx, "Start new instead");
    assert_eq!(app.editor.name, "my-draft");
    assert_eq!(app.editor.system, "saved only in this form");
    assert!(!app.editor.paired && !app.editor.consent && !app.editor.execute);
    click(&mut app, &ctx, "Schedule");
    click(&mut app, &ctx, "Review schedule");
    assert_eq!(app.page, Page::Confirm { schedule: true });
    assert!(app.timer.is_none() && app.job.is_none());
    click(&mut app, &ctx, "Your models");
    assert_eq!(app.editor.name, "my-draft");
    assert!(app.timer.is_none() && app.job.is_none());
}

#[test]
fn comparing_without_a_baseline_keeps_recheck_accessible() {
    let w = Workspace::new("compare-without-base");
    let mut app = w.app();
    let (a, _) = modelshot_engine::simulated(82).unwrap();
    app.perform(Action::Open(app.home.save(&a, None).unwrap()))
        .unwrap();
    let ctx = test_context();
    statistics(&mut app);
    click(&mut app, &ctx, "Compare");
    assert!(visible(&mut app, &ctx).contains("Choose two checks with the same questions"));
    click(&mut app, &ctx, "Check again");
    // Its review opens at once, and still nothing has started.
    assert_eq!(app.page, Page::Confirm { schedule: false });
    assert!(app.editor.paired && app.job.is_none());
}

#[test]
fn dates_and_changes_read_naturally_and_keep_their_sign() {
    assert_eq!(when(0), "1 Jan 1970, 00:00 UTC");
    assert_eq!(when(951_782_400_000), "29 Feb 2000, 00:00 UTC");
    assert_eq!(when(1_797_637_789_070), "18 Dec 2026, 23:49 UTC");
    assert_eq!(when_short(1_797_637_789_070), "18 Dec, 23:49 UTC");
    assert_eq!(exactly(1_797_637_789_070), "18 Dec 2026, 23:49:49 UTC");
    // A date that comes as text, and texts that are none.
    assert_eq!(day("2027-03-01"), "1 Mar 2027");
    assert_eq!(day("2020-01-31T00:00:00Z"), "31 Jan 2020");
    for text in ["2027", "2027-13-01", "2027-03", "soon", "", "1-2-3"] {
        assert_eq!(day(text), text);
    }
    // French counts the first day of a month.
    modelshot_lang::speak_here(modelshot_lang::Language::French);
    assert_eq!(day("2027-03-01"), "1er mars 2027");
    assert_eq!(day("2027-03-02"), "2 mars 2027");
    modelshot_lang::speak_here(modelshot_lang::Language::English);
    let exact = to_the_second("18 Dec, 23:49 UTC", 1_797_637_789_070);
    assert_eq!(exact, "18 Dec, 23:49:49 UTC");
    assert_eq!(points(-0.333), "−33.3 pp");
    assert_eq!(points(0.25), "+25.0 pp");
    assert_eq!(points(0.0001), "0.0 pp");
    assert_eq!(pct(None), "—");
    assert_eq!(provider_name("mock"), "Simulation");
    assert_eq!(provider_name("future-provider"), "future-provider");
}

#[test]
fn counts_and_messages_are_whole_sentences() {
    let count = |graded, format_only, unclear| {
        graded_of(modelshot_core::analysis::Coverage {
            graded,
            total: 3,
            format_only,
            unclear,
        })
    };
    assert_eq!(count(3, 0, 0), "3/3 graded");
    assert_eq!(count(2, 1, 0), "Partial, 2/3 graded, 1 format-only miss");
    assert_eq!(
        count(3, 2, 1),
        "3/3 graded, 2 format-only misses, 1 unclear"
    );
    assert_eq!(count(3, 0, 2), "3/3 graded, 2 unclear");
    assert_eq!(
        sentence("top-p must be a number"),
        "Top-p must be a number."
    );
    assert_eq!(sentence("Already one."), "Already one.");
}

#[test]
fn an_interval_reads_as_people_say_it() {
    for (typed, words) in [
        ("24h", "day"),
        ("1h", "hour"),
        ("90m", "1 h 30 min"),
        ("26h", "1 d 2 h"),
        ("7d", "7 days"),
        ("not one", "not one"),
    ] {
        assert_eq!(
            capture::typed_frequency(typed),
            format!("one every {words}")
        );
    }
}

#[test]
fn columns_fill_their_row_and_cells_complete_their_lines() {
    for (room, count) in [(100., 3), (541., 4), (300., 1)] {
        let widths = shares(room, count, 8.);
        let used: f32 = widths.iter().sum::<f32>() + 8. * (count - 1) as f32;
        assert_eq!((widths.len(), used), (count, room));
        let (low, high) = (widths[count - 1], widths[0]);
        assert!(high - low <= 1., "{widths:?}");
    }
    for (count, most, expected) in [
        (100, 29, 25),
        (1000, 41, 40),
        (25, 29, 25),
        (25, 22, 22),
        (7, 30, 7),
        (0, 5, 1),
    ] {
        assert_eq!(whole_lines(count, most), expected, "{count} in {most}");
    }
}

fn shortcut(app: &mut App, ctx: &Context, key: egui::Key) {
    let modifiers = egui::Modifiers::COMMAND;
    let events = [true, false].map(|pressed| Input::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers,
    });
    for event in events {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1160., 815.))),
            events: vec![event],
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| app.frame(ui));
        output.textures_delta.clear();
    }
}

#[test]
fn keyboard_shortcuts_reach_each_destination_without_granting_permissions() {
    let w = Workspace::new("shortcuts");
    let mut app = w.app();
    let ctx = test_context();
    app.editor.consent = true;
    app.editor.execute = true;
    shortcut(&mut app, &ctx, egui::Key::N);
    assert_eq!(app.page, Page::New);
    assert!(!app.editor.consent && !app.editor.execute);
    for (key, page) in [
        (egui::Key::Num2, Page::Snapshots),
        (egui::Key::Num3, Page::Library),
        (egui::Key::Num4, Page::Schedule),
        (egui::Key::Num5, Page::Marketplace),
        (egui::Key::Num1, Page::Home),
    ] {
        shortcut(&mut app, &ctx, key);
        assert_eq!(app.page, page);
    }
    shortcut(&mut app, &ctx, egui::Key::O);
    assert!(matches!(app.picker, Some(Picker::Open)));
    assert!(app.job.is_none() && app.timer.is_none());
}

#[test]
fn narrow_windows_keep_every_destination_in_the_icon_rail() {
    let w = Workspace::new("rail");
    let mut app = w.app();
    let ctx = test_context();
    let small = vec2(880., 600.);
    frame_at(&mut app, &ctx, small, vec![]);
    let text = texts(frame_at(&mut app, &ctx, small, vec![]));
    // The rail shows icons only. The first-run actions stay in the page.
    assert!(!text.iter().any(|s| s == "Question sets" || s == "Schedule"));
    assert!(text.iter().any(|s| s == "Take the tour"));
    // Icons carry no text on screen, so every one has to report its name.
    let mut press = |y: f32| {
        let pos = Pos2::new(RAIL_WIDTH / 2., y);
        frame_at(&mut app, &ctx, small, vec![Input::PointerMoved(pos)]);
        let mut name = None;
        for pressed in [true, false] {
            let button = Input::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            let output = frame_at(&mut app, &ctx, small, vec![button]);
            for event in output.platform_output.events {
                if let egui::output::OutputEvent::Clicked(info) = event {
                    name = info.label;
                }
            }
        }
        (name.unwrap_or_default(), app.page)
    };
    for (y, name, page) in [
        (191., "All checks", Page::Snapshots),
        (224., "Question sets", Page::Library),
        (257., "Schedule", Page::Schedule),
        (290., "Marketplace", Page::Marketplace),
        (159., "Your models", Page::Home),
        (79., "New check", Page::New),
    ] {
        assert_eq!(press(y), (name.to_owned(), page));
    }
    assert_eq!(press(125.).0, "Search…");
    assert!(app.shell.jump.is_some() && app.job.is_none());
}

#[test]
fn human_review_is_a_dialog_that_escape_closes_without_saving() {
    let w = Workspace::new("review-dialog");
    let mut app = w.app();
    let ctx = test_context();
    app.perform(Action::Demo).unwrap();
    app.page = Page::Inspect;
    app.perform(Action::PrepareReview("replay-001".into(), 1))
        .unwrap();
    let dialog = visible(&mut app, &ctx);
    for text in [
        "Review answer",
        "Did not pass",
        "Passed",
        "Save review",
        "Cancel",
    ] {
        assert!(dialog.contains(text), "{dialog}");
    }
    // The verdict is left to the person, and has to be given.
    let review = app.review.as_mut().unwrap();
    assert!(review.marks.iter().all(|m| m.pass.is_none()));
    review.name = "Reviewer".into();
    click(&mut app, &ctx, "Save review");
    let error = app.review.as_ref().unwrap().error.clone().unwrap();
    assert_eq!(error, "Say whether the answer passed criterion 1.");
    // A key pressed in passing does not discard what was written.
    key(&mut app, &ctx, egui::Key::Escape);
    let error = app.review.as_ref().unwrap().error.clone().unwrap();
    assert!(error.contains("choose Cancel to discard it"), "{error}");
    app.review.as_mut().unwrap().name.clear();
    key(&mut app, &ctx, egui::Key::Escape);
    assert!(app.review.is_none());
    assert!(app.history.entries.is_empty());
}

#[test]
fn comparison_states_reliability_beside_the_observed_change() {
    let w = Workspace::new("reliability");
    let mut app = w.app();
    let ctx = test_context();
    app.perform(Action::Demo).unwrap();
    statistics(&mut app);
    let screen = visible(&mut app, &ctx);
    // The statistical reading sits next to the scores, not behind a menu,
    // and a simulated comparison says so in words.
    for text in [
        "Exact test",
        "Change detected",
        // A p value counts splits at least as uneven, not this one alone.
        "8 answers were right before and are wrong now, 1 the other way. If the model performed the same as before, a difference at least this large would appear in about 4 of 100 comparisons.",
        "p\u{a0}=\u{a0}0.0391",
        "Simulated data",
        "25/25 graded in each check",
        "−18.3 pp",
    ] {
        assert!(screen.contains(text), "missing {text:?} in {screen}");
    }
    assert!(!screen.contains("significant"), "{screen}");
    // The name of the test is one tab away, with everything it covers.
    key(&mut app, &ctx, egui::Key::Num4);
    let analysis = visible(&mut app, &ctx);
    assert!(analysis.contains("McNemar's exact test"), "{analysis}");
}
