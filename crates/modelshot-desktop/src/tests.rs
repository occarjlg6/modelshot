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
    assert_eq!(app.history.entries.len(), 2);
    let latest = app.current.as_ref().unwrap().entry.path.clone();
    let before = fs::read(&latest).unwrap();
    app.picked(Picker::Open, latest.clone()).unwrap();
    assert_eq!(app.page, Page::Compare);
    let path = workspace.0.join("report.html");
    app.picked(Picker::Export, path.clone()).unwrap();
    assert!(fs::read_to_string(&path).unwrap().contains("replay-001"));
    assert!(app.picked(Picker::Export, path).is_err());
    click(&mut app, &ctx, "Evidence");
    assert_eq!(app.page, Page::Inspect);
    app.perform(Action::PrepareReview("replay-001".into(), 1))
        .unwrap();
    let review = app.review.as_mut().unwrap();
    review.name = "Fixture reviewer".into();
    for mark in &mut review.marks {
        mark.evidence = "The simulated answer differs from the reference.".into();
    }
    app.perform(Action::SubmitReview).unwrap();
    assert_eq!(app.history.entries.len(), 3);
    assert_eq!(fs::read(&latest).unwrap(), before);
    fs::remove_file(app.home.index_path()).unwrap();
    let restored = App::from_home(app.home.clone(), Some(latest)).unwrap();
    assert_eq!(restored.history.entries.len(), 3);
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
    assert_eq!(restarted.history.entries.len(), 2);
}
