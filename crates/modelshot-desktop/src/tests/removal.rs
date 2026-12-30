//! Deleting a model with its checks. Nothing goes without a yes, and nothing
//! goes that the question did not name.
use super::start::{check, plan};
use super::*;
use crate::overlay::Dialog;

/// The checks of two models. The first one was asked three times, and later
/// checks are compared with its first.
fn models(name: &str) -> (Workspace, App, Context, [Vec<PathBuf>; 2]) {
    let w = Workspace::new(name);
    let mut app = w.first();
    let plan = plan(&mut app, 10);
    for right in [10, 6, 2] {
        check(&mut app, &plan, "falling", right, 0);
    }
    check(&mut app, &plan, "steady", 9, 0);
    let files = ["falling", "steady"].map(|model| files_of(&app, model));
    app.perform(Action::Pin(files[0][0].clone())).unwrap();
    app.navigate(Page::Home);
    (w, app, test_context(), files)
}

fn files_of(app: &App, model: &str) -> Vec<PathBuf> {
    let entries = app.history.entries.iter();
    let own = entries.filter(|e| e.model == model);
    own.map(|e| e.path.clone()).collect()
}

/// The bin in the row of this model, which has no text to click.
fn bin(app: &mut App, ctx: &Context, model: &str) {
    ctx.enable_accesskit();
    let row = place(app, ctx, model);
    let output = frame(app, ctx, vec![]);
    let tree = output.platform_output.accesskit_update.unwrap();
    let at = tree.nodes.iter().find_map(|(_, node)| {
        let area = node
            .bounds()
            .filter(|_| node.label() == Some("Delete model…"))?;
        let middle = vec2((area.x0 + area.x1) as f32, (area.y0 + area.y1) as f32);
        let middle = (middle / 2. / ctx.pixels_per_point()).to_pos2();
        ((middle.y - row.y).abs() < 30.).then_some(middle)
    });
    press_at(app, ctx, WINDOW, at.expect("a bin in the row"));
    frame(app, ctx, vec![]);
}

fn asked(app: &App) -> bool {
    app.shell.dialog == Some(Dialog::Delete)
}

#[test]
fn a_model_goes_with_its_checks_only_after_a_yes() {
    let (_w, mut app, ctx, [own, other]) = models("delete-model");
    // The same check under another name would bring the model back.
    let copy = own[1].with_file_name("copy.modelshot");
    fs::copy(&own[1], &copy).unwrap();
    app.perform(Action::Refresh).unwrap();
    assert_eq!(app.history.duplicates.len(), 1);
    let kept = fs::read(&other[0]).unwrap();
    let there = || own.iter().chain([&copy]).all(|file| file.is_file());

    bin(&mut app, &ctx, "falling");
    assert!(asked(&app) && there());
    let page = visible(&mut app, &ctx);
    let set = app.history.entries[0].benchmark.clone().unwrap();
    for text in [
        "Delete this model?",
        &format!(
            "falling and its 3 checks with the questions “{set}” will be deleted from this computer."
        ),
        "Later checks are compared with one of them. After this, none is chosen.",
        "This cannot be undone.",
    ] {
        assert!(page.contains(text), "missing {text:?} in {page}");
    }
    // Every way out but one leaves all as it was.
    key(&mut app, &ctx, egui::Key::Escape);
    frame(&mut app, &ctx, vec![]);
    assert!(!asked(&app) && there());
    bin(&mut app, &ctx, "falling");
    click(&mut app, &ctx, "Keep it");
    frame(&mut app, &ctx, vec![]);
    assert!(!asked(&app) && there());
    assert_eq!(app.history.entries.len(), 4);
    assert!(app.baseline.is_some() && app.home.pinned_id().is_some());

    bin(&mut app, &ctx, "falling");
    click(&mut app, &ctx, "Delete model");
    let page = visible(&mut app, &ctx);
    assert!(!asked(&app));
    assert!(own.iter().chain([&copy]).all(|file| !file.exists()));
    assert!(!page.contains("falling"), "{page}");
    assert!(
        page.contains("The model and its checks were deleted."),
        "{page}"
    );
    assert!(app.baseline.is_none() && app.home.pinned_id().is_none());
    assert_eq!(files_of(&app, "steady"), other);
    assert_eq!(fs::read(&other[0]).unwrap(), kept);

    // The last one leaves the page of a new installation.
    bin(&mut app, &ctx, "steady");
    let page = visible(&mut app, &ctx);
    assert!(page.contains("steady and its check with"), "{page}");
    assert!(!page.contains("After this, none is chosen."), "{page}");
    click(&mut app, &ctx, "Delete model");
    assert!(app.history.entries.is_empty());
    let page = visible(&mut app, &ctx);
    assert!(page.contains("See an example"), "{page}");
}

#[test]
fn a_model_is_deleted_from_its_result_and_no_way_leads_back_to_it() {
    let (_w, mut app, ctx, [own, _]) = models("delete-from-result");
    frame(&mut app, &ctx, vec![]);
    for name in ["steady", "falling"] {
        click(&mut app, &ctx, name);
        frame(&mut app, &ctx, vec![]);
        if name == "steady" {
            app.navigate(Page::Home);
            frame(&mut app, &ctx, vec![]);
        }
    }
    assert_eq!(app.page, Page::Compare);
    click(&mut app, &ctx, "More");
    click(&mut app, &ctx, "Delete model…");
    frame(&mut app, &ctx, vec![]);
    assert!(asked(&app) && own.iter().all(|file| file.is_file()));
    click(&mut app, &ctx, "Delete model");
    frame(&mut app, &ctx, vec![]);
    assert_eq!(app.page, Page::Home);
    assert!(app.current.is_none() && app.comparison.is_none());
    assert!(own.iter().all(|file| !file.exists()));
    let mut models = vec![];
    while app.can_go(crate::visits::Way::Back) {
        app.go(&ctx, crate::visits::Way::Back);
        frame(&mut app, &ctx, vec![]);
        let open = app.current.as_ref().filter(|_| app.page != Page::Home);
        models.extend(open.map(|open| open.entry.model.clone()));
        assert!(models.len() < 9, "the way back has no end");
    }
    assert_eq!(models, ["steady"]);
}

#[test]
fn checks_with_other_questions_and_those_saved_meanwhile_stay() {
    let (_w, mut app, ctx, [own, _]) = models("delete-one-row");
    let entry = app.history.entries[0].clone();
    // The same model, asked the built-in questions.
    let other = Capture {
        model: Model::new(Provider::Manual, "falling".into()),
        plan: modelshot_core::bench::Plan::new(Default::default(), 5, 1).unwrap(),
        parent_id: None,
        answers: Some(vec![Some("nothing".into()); 12]),
    };
    let other = other.run(Permissions::default(), |_, _, _| {}).unwrap();
    let other = app.home.save(&other, None).unwrap();
    app.perform(Action::Refresh).unwrap();
    app.perform(Action::AskToDelete(entry.id)).unwrap();
    let page = visible(&mut app, &ctx);
    assert!(
        page.contains("Its checks with other questions stay."),
        "{page}"
    );
    // The terminal saves another check while the question is open.
    let record = Record::load(&own[0]).unwrap();
    let again = Capture {
        model: record.run().model.clone(),
        plan: record.run().plan.clone(),
        parent_id: None,
        answers: Some(vec![Some("The answer is: 7".into()); 10]),
    };
    let again = again.run(Permissions::default(), |_, _, _| {}).unwrap();
    let again = app.home.save(&again, None).unwrap();
    app.perform(Action::Refresh).unwrap();
    click(&mut app, &ctx, "Delete model");
    let mut left = files_of(&app, "falling");
    left.sort();
    let mut wanted = vec![other, again];
    wanted.sort();
    assert_eq!(left, wanted);
    assert!(own.iter().all(|file| !file.exists()));
}

#[test]
fn a_model_that_is_being_checked_cannot_be_deleted() {
    let (_w, mut app, ctx, [own, other]) = models("delete-busy");
    let id = |app: &App, file: &PathBuf| {
        let mut entries = app.history.entries.iter();
        entries.find(|e| e.path == *file).unwrap().id.clone()
    };
    let (falling, steady) = (id(&app, &own[0]), id(&app, &other[0]));
    let model = Model::new(Provider::Mock, "perfect".into());
    let day = Duration::from_secs(86_400);
    app.timer = Some(Timer {
        clock: Schedule::new(Instant::now(), day, Some(2), &model, false).unwrap(),
        key: None,
        model,
        permissions: Permissions::default(),
        base: app.baseline.clone().unwrap(),
    });
    bin(&mut app, &ctx, "falling");
    let page = visible(&mut app, &ctx);
    assert!(!asked(&app));
    assert!(
        page.contains("This model has an active schedule. Stop it first."),
        "{page}"
    );
    // The schedule does not concern the other one.
    app.perform(Action::AskToDelete(steady)).unwrap();
    assert!(asked(&app));
    app.shell.dialog = None;

    // It was stopped, and its last check has not ended.
    app.timer = None;
    app.perform(Action::AskToDelete(falling)).unwrap();
    let (_sender, events) = mpsc::channel();
    app.job = Some(Job {
        events,
        cancel: Arc::new(true.into()),
        provider: Provider::Mock,
        scheduled: true,
        progress: 0,
        total: 10,
        waiting: None,
        base: None,
    });
    let refused = app.perform(Action::Delete).unwrap_err().to_string();
    assert!(refused.contains("still in progress"), "{refused}");
    assert!(own.iter().all(|file| file.is_file()));
}

#[test]
fn the_example_is_no_model_of_the_list() {
    let (_w, mut app, ctx, _) = models("delete-example");
    app.perform(Action::Demo).unwrap();
    click(&mut app, &ctx, "More");
    click(&mut app, &ctx, "Delete model…");
    frame(&mut app, &ctx, vec![]);
    assert!(!asked(&app) && app.status.is_none());
    let id = app.current.as_ref().unwrap().entry.id.clone();
    assert!(app.perform(Action::AskToDelete(id)).is_err());
}
