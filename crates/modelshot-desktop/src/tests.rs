use super::*;
use egui::{Context, Event as Input, PointerButton, Pos2, RawInput, Rect, Shape, vec2};
use std::fs;

struct Workspace(PathBuf);
impl Workspace {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "modelshot-{name}-{}-{}",
            std::process::id(),
            now_ms().unwrap()
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn app(&self) -> App {
        App::from_home(Home(self.0.clone()), None).unwrap()
    }
}
impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn frame(app: &mut App, ctx: &Context, events: Vec<Input>) -> egui::FullOutput {
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1160., 815.))),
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
    frame(app, ctx, vec![]);
    let output = frame(app, ctx, vec![]);
    let pos = output
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            Shape::Text(t) if t.galley.text() == title => Some(t.visual_bounding_rect().center()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("Cannot find button {title} on {:?}", app.page));
    for pressed in [true, false] {
        frame(
            app,
            ctx,
            vec![
                Input::PointerMoved(pos),
                Input::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
    }
}

#[test]
fn desktop_click_through_demo_review_export_and_recovery() {
    let workspace = Workspace::new("desktop");
    let mut app = workspace.app();
    let ctx = Context::default();
    install(&ctx);
    click(&mut app, &ctx, "Run offline example");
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
    click(&mut app, &ctx, "Evidence");
    assert_eq!(app.page, Page::Inspect);
    app.perform(Action::PrepareReview("replay-001".into(), 1))
        .unwrap();
    app.action = Some(Action::SubmitReview);
    frame(&mut app, &ctx, vec![]);
    let review = app.review.as_mut().unwrap();
    assert!(review.error.as_deref().unwrap().contains("reviewer name"));
    review.name = "Fixture reviewer".into();
    for mark in &mut review.marks {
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
    assert_eq!(app.page, Page::Overview);
    let ctx = Context::default();
    install(&ctx);
    for page in [
        Page::Overview,
        Page::New,
        Page::History,
        Page::Inspect,
        Page::Compare,
        Page::Schedule,
        Page::Library,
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
    click(&mut app, &ctx, "Run offline example");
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
    app.perform(Action::Demo).unwrap();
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
    assert_eq!(press("replay-001 #1", 0), (false, false));
    assert_eq!(press("Response metadata", 0), (true, false));
    assert_eq!(press("Response metadata", 1), (true, true));
    assert_eq!(press("Response metadata", 0), (false, true));
    assert_eq!(press("Response metadata", 1), (false, false));
}

#[test]
fn pins_survive_restart_and_scheduled_results_do_not_steal_focus() {
    let workspace = Workspace::new("pins");
    let mut app = workspace.app();
    let (a, b) = modelshot_engine::example(19).unwrap();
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
        scheduled: true,
        progress: 1,
        total: 1,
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
fn close_during_capture_requests_stop_and_waits_for_the_worker() {
    let workspace = Workspace::new("close-during-capture");
    let mut app = workspace.app();
    let (_sender, events) = mpsc::channel();
    let cancel = Arc::new(AtomicBool::new(false));
    app.job = Some(Job {
        events,
        cancel: Arc::clone(&cancel),
        scheduled: false,
        progress: 1,
        total: 4,
        base: None,
    });
    let mut input = RawInput::default();
    input
        .viewports
        .get_mut(&egui::ViewportId::ROOT)
        .unwrap()
        .events
        .push(egui::ViewportEvent::Close);
    let ctx = Context::default();
    let mut output = ctx.run_ui(input, |ui| app.tick(ui.ctx()));
    output.textures_delta.clear();
    assert!(cancel.load(Ordering::Acquire));
    assert!(app.job.is_some());
    assert!(
        output.viewport_output[&egui::ViewportId::ROOT]
            .commands
            .iter()
            .any(|c| matches!(c, egui::ViewportCommand::CancelClose))
    );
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
    assert!(!window_visible(&ColorImage::filled([0, 0], BG)));
    let mut frame = ColorImage::filled([800, 600], BG);
    assert!(!window_visible(&frame));
    for row in frame.pixels_mut().as_chunks_mut::<800>().0 {
        row[..190].fill(DARK);
    }
    assert!(window_visible(&frame));
    frame.pixels_mut().fill(DARK);
    assert!(!window_visible(&frame));
    let icon =
        eframe::icon_data::from_png_bytes(include_bytes!("../assets/modelshot.png")).unwrap();
    assert_eq!((icon.width, icon.height), (256, 256));
}

#[test]
fn community_pack_crosses_homes_without_capture_or_consent() {
    let alice = Workspace::new("author");
    let bob = Workspace::new("reader");
    let mut a = alice.app();
    let ctx = Context::default();
    install(&ctx);
    click(&mut a, &ctx, "Benchmarks");
    click(&mut a, &ctx, "Review BBEH · Modelshot subset · 30 problems");
    let path = alice.0.join("exchange.modelshot-pack");
    a.picked(Picker::ExportPack, path.clone()).unwrap();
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
        a.library.review.unwrap()
    );
    click(&mut b, &ctx, "Use in new snapshot");
    assert_eq!(b.page, Page::New);
    assert!(!b.editor.consent && b.job.is_none() && b.history.entries.is_empty());
    let preview = b.editor.preview(None).unwrap().clone();
    assert_eq!(preview, b.editor.plan(None).unwrap().0);
    assert_eq!(preview.tasks.len(), 30);
    assert_eq!(bob.app().home.library().unwrap(), files);
}

#[test]
fn temporary_secret_is_excluded_from_saved_defaults_and_provider_changes() {
    let w = Workspace::new("ephemeral");
    let mut a = w.app();
    a.editor.provider = Provider::Anthropic;
    a.editor.name = "synthetic".into();
    let token = "synthetic-token-for-offline-testing";
    a.editor.temporary.push_str(token);
    a.perform(Action::SaveDefaults).unwrap();
    assert!(
        !fs::read_to_string(a.home.preferences_path())
            .unwrap()
            .contains(token)
    );
    assert!(w.app().editor.temporary.is_empty());
    a.editor.name = token.into();
    assert!(a.perform(Action::SaveDefaults).is_err());
    a.perform(Action::Demo).unwrap();
    a.perform(Action::Recheck).unwrap();
    assert!(a.editor.temporary.is_empty());
}
