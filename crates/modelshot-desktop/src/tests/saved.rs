//! Saved models, settings profiles, provider signs and report names.
use super::*;
use crate::brands::Mark;
use crate::overlay::Dialog;
use modelshot_core::bench::{Plan, Preset, Settings};
use modelshot_engine::saved::{Profile, SavedModel};
use modelshot_lang::{Language, speak_here};
use std::slice;

fn saved(provider: Provider, id: &str, alias: Option<&str>) -> SavedModel {
    SavedModel {
        alias: alias.map(str::to_owned),
        ..SavedModel::new(provider, id)
    }
}

fn keep(app: &mut App, models: &[SavedModel], profiles: &[Profile]) {
    app.shelf.data = app
        .home
        .change_saved(|s| {
            models.iter().cloned().for_each(|m| s.keep_model(m));
            profiles.iter().cloned().for_each(|p| s.add_profile(p));
            Ok(())
        })
        .unwrap();
}

fn capped(name: &str, requests: u32) -> Profile {
    Profile {
        name: name.into(),
        max_requests: Some(requests),
        ..Default::default()
    }
}

/// Write into the field that shows this text, in place of what it holds.
fn fill(app: &mut App, ctx: &Context, shown: &str, text: &str) {
    click(app, ctx, shown);
    let all = Input::Key {
        key: egui::Key::A,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::COMMAND,
    };
    frame(app, ctx, vec![all, Input::Text(text.into())]);
}

#[test]
fn three_saved_models_switch_after_a_restart_and_leave_the_benchmark_alone() {
    let w = Workspace::new("three-models");
    let ctx = test_context();
    unfold(&ctx, steps::Step::Model);
    let mut app = w.app();
    app.page = Page::New;
    // With a key the cursor goes straight to the identifier.
    for provider in [Provider::Anthropic, Provider::Openai] {
        app.connections
            .enter(provider, "synthetic-key-for-tests-only");
    }
    for (provider, id) in [
        ("Anthropic", "example-large"),
        ("OpenAI", "example-mini"),
        ("Ollama", "example:8b"),
    ] {
        click(&mut app, &ctx, provider);
        frame(&mut app, &ctx, vec![Input::Text(id.into())]);
        click(&mut app, &ctx, "Save this model");
        assert!(visible(&mut app, &ctx).contains("Saved on this computer"));
    }
    assert!(!app.editor.consent && app.job.is_none());

    // Another start of the application, with a benchmark of its own.
    let ctx = test_context();
    unfold(&ctx, steps::Step::Model);
    let mut app = w.app();
    app.page = Page::New;
    app.editor.use_preset(Preset::Standard);
    app.editor.seed = "77".into();
    let plan = app.editor.preview(None).unwrap().clone();
    for (id, provider) in [
        ("example-mini", Provider::Openai),
        ("example:8b", Provider::Ollama),
        ("example-large", Provider::Anthropic),
    ] {
        app.editor.consent = true;
        app.editor.execute = true;
        let now = app.editor.as_saved().id;
        let shown = match now.as_str() {
            "perfect" => "Choose a saved model",
            id => id,
        };
        // The list opens on the name it shows, and offers the others by name.
        click(&mut app, &ctx, shown);
        let menu = visible(&mut app, &ctx);
        for name in ["example-large", "example-mini", "example:8b"] {
            assert!(menu.contains(name), "{name} in {menu}");
        }
        click(&mut app, &ctx, id);
        assert_eq!(
            (app.editor.provider, app.editor.name.as_str()),
            (provider, id)
        );
        assert_eq!(app.editor.preview(None).unwrap(), &plan);
        assert!(!app.editor.consent && !app.editor.execute);
        assert!(app.job.is_none());
        ctx.memory_mut(|m| m.data.clear());
    }
    let text = fs::read_to_string(app.home.saved_path()).unwrap();
    assert!(!text.contains("consent") && !text.contains("77"), "{text}");
}

/// Where the column of the form ends, which begins with its title.
fn column_end(output: &egui::FullOutput, size: Vec2) -> f32 {
    let title = text_place(output, "Which model do you use?").unwrap();
    (title.left() + FORM_WIDTH).min(size.x)
}

/// Go to a control with the keyboard, which brings it into view, and return
/// where it stands then.
fn tab_to(app: &mut App, ctx: &Context, name: &str) -> Pos2 {
    for _ in 0..120 {
        let output = frame(app, ctx, vec![]);
        if let Some(spot) = text_place(&output, name).map(|r| r.center())
            && forms::cursor_at(ctx, spot)
        {
            return spot;
        }
        key(app, ctx, egui::Key::Tab);
    }
    panic!("no way to {name:?} with the keyboard");
}

#[test]
fn long_saved_models_stay_in_their_column_and_can_be_told_apart() {
    let w = Workspace::new("saved-long");
    let mut app = w.app();
    let ctx = test_context();
    let names = [
        "sample-lab/assistant-3.1-70b-instruct-2026-12-preview-with-tools",
        "sample-lab/assistant-3.2-70b-instruct-2026-12-preview-with-tools",
    ];
    let models = names.map(|id| saved(Provider::Ollama, id, None));
    keep(&mut app, &models, &[]);
    app.navigate(Page::New);
    app.editor.use_model(&models[0]);
    frame(&mut app, &ctx, vec![]);
    let output = frame(&mut app, &ctx, vec![]);
    let manage = text_place(&output, "Manage…").unwrap();
    let end = column_end(&output, WINDOW);
    assert!(manage.right() < end, "{manage:?} {end}");
    let list = Pos2::new(manage.left() - 120., manage.center().y);
    press_at(&mut app, &ctx, WINDOW, list);
    frame(&mut app, &ctx, vec![]);
    let shown = texts(frame(&mut app, &ctx, vec![]));
    let cut: Vec<_> = shown
        .iter()
        .filter(|t| t.starts_with("sample-lab") && t.contains('…') && t.ends_with("tools"))
        .collect();
    assert_eq!(cut.len(), 2, "{shown:?}");
    assert_ne!(cut[0], cut[1]);
}

#[test]
fn a_saved_model_can_be_named_changed_deleted_and_brought_back() {
    let w = Workspace::new("edit-model");
    let ctx = test_context();
    let mut app = w.app();
    let mini = saved(Provider::Openai, "example-mini", None);
    keep(&mut app, slice::from_ref(&mini), &[]);
    app.open_shelf(Dialog::Models);
    click(&mut app, &ctx, "Edit");
    fill(&mut app, &ctx, "A short name of your own", "Daily");
    fill(&mut app, &ctx, "example-mini", "example-mini-2");
    click(&mut app, &ctx, "Save changes");
    let kept = saved(Provider::Openai, "example-mini-2", Some("Daily"));
    assert_eq!(app.home.saved().unwrap().models(), slice::from_ref(&kept));

    // A name that cannot be kept says why, and nothing is lost.
    click(&mut app, &ctx, "Edit");
    fill(&mut app, &ctx, "example-mini-2", " ");
    click(&mut app, &ctx, "Save changes");
    assert!(visible(&mut app, &ctx).contains("Model ID must be"));
    assert_eq!(app.home.saved().unwrap().models(), slice::from_ref(&kept));
    key(&mut app, &ctx, egui::Key::Escape);
    assert!(app.shell.dialog.is_some(), "Escape leaves the entry first");

    let output = frame(&mut app, &ctx, vec![]);
    let edit = output.shapes.iter().find_map(|s| match &s.shape {
        Shape::Text(t) if t.galley.text() == "Edit" => Some(t.visual_bounding_rect()),
        _ => None,
    });
    let delete = edit.unwrap().right_center() + vec2(30., 0.);
    press_at(&mut app, &ctx, WINDOW, delete);
    assert!(app.home.saved().unwrap().models().is_empty());
    assert!(visible(&mut app, &ctx).contains("Deleted Daily."));
    click(&mut app, &ctx, "Undo");
    assert_eq!(app.home.saved().unwrap().models(), [kept]);
    click(&mut app, &ctx, "Use");
    assert_eq!((app.page, app.shell.dialog.is_none()), (Page::New, true));
    assert_eq!(app.editor.name, "example-mini-2");
    key(&mut app, &ctx, egui::Key::Escape);
}

/// Where the cross beside the first Edit is.
fn cross(app: &mut App, ctx: &Context) -> Pos2 {
    place(app, ctx, "Edit") + vec2(42., 0.)
}

#[test]
fn a_double_click_on_delete_takes_one_saved_model() {
    let w = Workspace::new("double-delete");
    let ctx = test_context();
    let mut app = w.app();
    let all = ["one", "two", "three"].map(|id| saved(Provider::Openai, id, None));
    keep(&mut app, &all, &[]);
    app.open_shelf(Dialog::Models);
    // The second time a line about the first deletion stands above the rows.
    for left in [&all[1..], &all[2..]] {
        let pos = cross(&mut app, &ctx);
        press_at(&mut app, &ctx, WINDOW, pos);
        press_again(&mut app, &ctx, WINDOW, pos);
        assert_eq!(app.home.saved().unwrap().models(), left);
    }
    click(&mut app, &ctx, "Undo");
    assert_eq!(app.home.saved().unwrap().models().len(), 2);
}

#[test]
fn after_a_deletion_with_the_keyboard_the_cursor_is_on_undo() {
    let w = Workspace::new("keyboard-delete");
    let ctx = test_context();
    let mut app = w.app();
    let all = ["one", "two", "three"].map(|id| saved(Provider::Openai, id, None));
    keep(&mut app, &all, &[]);
    app.open_shelf(Dialog::Models);
    let pos = cross(&mut app, &ctx);
    let focused = |ctx: &Context| {
        let id = ctx.memory(|m| m.focused())?;
        Some(ctx.read_response(id)?.interact_rect)
    };
    for _ in 0..20 {
        if focused(&ctx).is_some_and(|rect| rect.contains(pos)) {
            break;
        }
        key(&mut app, &ctx, egui::Key::Tab);
    }
    key(&mut app, &ctx, egui::Key::Enter);
    frame(&mut app, &ctx, vec![]);
    assert_eq!(app.home.saved().unwrap().models(), &all[1..]);
    let undo = place(&mut app, &ctx, "Undo");
    assert!(focused(&ctx).is_some_and(|rect| rect.contains(undo)));
    // Another Enter brings it back and deletes nothing more.
    key(&mut app, &ctx, egui::Key::Enter);
    assert_eq!(app.home.saved().unwrap().models().len(), 3);
}

#[test]
fn a_dialog_opens_at_its_beginning_wherever_the_last_one_was_left() {
    let w = Workspace::new("dialog-scroll");
    let ctx = test_context();
    let mut app = w.app();
    let all: Vec<_> = (0..40)
        .map(|n| saved(Provider::Openai, &format!("model-{n}"), None))
        .collect();
    keep(&mut app, &all, &[]);
    app.shell.dialog = Some(Dialog::Keys);
    let first = "Open a check file";
    let fresh = place(&mut app, &ctx, first);
    app.open_shelf(Dialog::Models);
    let top = place(&mut app, &ctx, "model-0");
    turn_wheel(&mut app, &ctx, WINDOW, -900.);
    let moved = text_place(&frame(&mut app, &ctx, vec![]), "model-0");
    assert!(moved.is_none_or(|rect| rect.center().y < top.y - 100.));
    app.shell.dialog = Some(Dialog::Keys);
    assert_eq!(place(&mut app, &ctx, first), fresh);
}

#[test]
fn a_key_typed_as_a_name_is_refused_in_the_dialogs_too() {
    let w = Workspace::new("key-as-name");
    let ctx = test_context();
    let mut app = w.app();
    let secret = "sk-ant-qa-synthetic-for-tests";
    let mini = saved(Provider::Openai, "example-mini", None);
    keep(&mut app, slice::from_ref(&mini), &[]);
    for shown in ["A short name of your own", "example-mini"] {
        app.open_shelf(Dialog::Models);
        click(&mut app, &ctx, "Edit");
        fill(&mut app, &ctx, shown, secret);
        click(&mut app, &ctx, "Save changes");
        let refused = visible(&mut app, &ctx);
        assert!(refused.contains("looks like an API key"), "{refused}");
        assert_eq!(app.home.saved().unwrap().models(), slice::from_ref(&mini));
    }
    app.open_shelf(Dialog::Profiles);
    click(&mut app, &ctx, "New profile");
    fill(&mut app, &ctx, "For example Single request", secret);
    click(&mut app, &ctx, "Save profile");
    assert!(visible(&mut app, &ctx).contains("looks like an API key"));
    assert!(app.home.saved().unwrap().profiles().is_empty());
    // A number may be written as the app itself writes it.
    fill(&mut app, &ctx, secret, "Long answers");
    fill(&mut app, &ctx, "4,096", "8,192");
    click(&mut app, &ctx, "Save profile");
    let kept = app.home.saved().unwrap();
    let cap = kept.profile("Long answers").unwrap().max_output_tokens;
    assert_eq!(cap, Some(8192));
}

#[test]
fn an_error_goes_away_once_the_same_thing_works() {
    let w = Workspace::new("old-error");
    let ctx = test_context();
    unfold(&ctx, steps::Step::Model);
    let mut app = w.app();
    let path = app.home.saved_path();
    app.page = Page::New;
    app.editor.provider = Provider::Openai;
    app.editor.name = "example-mini".into();
    frame(&mut app, &ctx, vec![]);
    fs::write(&path, "{ not json").unwrap();
    click(&mut app, &ctx, "Save this model");
    assert!(app.status.as_ref().is_some_and(|(_, error)| *error));
    app.open_shelf(Dialog::Models);
    click(&mut app, &ctx, "Keep old file and start over");
    assert_eq!(app.status, None);
    app.shell.dialog = None;
    app.status = Some(("Delete an entry first.".into(), true));
    click(&mut app, &ctx, "Save this model");
    assert_eq!(app.status, None);
    assert_eq!(app.home.saved().unwrap().models().len(), 1);
}

#[test]
fn a_key_is_never_kept_as_a_model_or_in_a_profile() {
    let w = Workspace::new("no-key");
    let ctx = test_context();
    unfold(&ctx, steps::Step::Model);
    let mut app = w.app();
    let secret = "synthetic-key-for-tests-only";
    app.page = Page::New;
    app.editor.provider = Provider::Openai;
    app.editor.name = secret.into();
    app.connections.enter(Provider::Openai, secret);
    click(&mut app, &ctx, "Save this model");
    assert!(app.status.as_ref().is_some_and(|(_, error)| *error));
    assert!(!app.home.saved_path().exists());

    app.editor.name = "example".into();
    app.connections.enter(Provider::Openai, secret);
    app.editor.system = format!("Use {secret}{secret}");
    turn_wheel(&mut app, &ctx, WINDOW, -900.);
    click(&mut app, &ctx, "Save as profile…");
    fill(&mut app, &ctx, "For example Single request", "Leaky");
    click(&mut app, &ctx, "Include a system prompt");
    click(&mut app, &ctx, "Save profile");
    let refused = visible(&mut app, &ctx);
    assert!(refused.contains("credential"), "{refused}");
    assert!(!app.home.saved_path().exists());

    // A running schedule holds a key that no field shows any more.
    app.shell.dialog = None;
    app.navigate(Page::New);
    app.timer = Some(running(secret));
    app.connections.enter(Provider::Openai, "");
    app.editor.system.clear();
    app.editor.name = secret.into();
    app.status = None;
    click(&mut app, &ctx, "Save this model");
    let status = app.status.take().unwrap();
    assert!(status.1 && status.0.contains("credential"), "{status:?}");
    assert!(!app.home.saved_path().exists());
    let before = fs::read(app.home.preferences_path()).ok();
    assert!(app.perform(Action::SaveDefaults).is_err());
    assert_eq!(fs::read(app.home.preferences_path()).ok(), before);
}

/// A schedule that waits for its next run and never gets there.
fn running(key: &str) -> Timer {
    let model = Model::new(Provider::Openai, "example".into());
    let day = Duration::from_secs(86_400);
    let (record, _) = modelshot_engine::simulated(6).unwrap();
    let w = Workspace::new("running");
    let path = w.app().home.save(&record, None).unwrap();
    Timer {
        clock: Schedule::new(Instant::now(), day, Some(2), &model, false).unwrap(),
        key: Some(modelshot_engine::SessionKey::new(Provider::Openai, key).unwrap()),
        model,
        permissions: Permissions::default(),
        base: Arc::new(Opened::load(path).unwrap()),
    }
}

#[test]
fn a_profile_from_one_to_twelve_requests_keeps_the_questions_and_the_history() {
    let w = Workspace::new("one-to-twelve");
    let ctx = test_context();
    unfold(&ctx, steps::Step::Model);
    let mut app = w.app();
    app.perform(Action::Demo).unwrap();
    let before: Vec<_> = snapshot_files(&app);
    let history = app.current.clone().unwrap();
    keep(
        &mut app,
        &[],
        &[capped("Single", 1), capped("Twelve", 12), {
            Profile {
                system_prompt: Some("Answer with the result only.".into()),
                ..capped("Instructed", 12)
            }
        }],
    );
    app.navigate(Page::New);
    app.editor.provider = Provider::Openrouter;
    app.editor.name = "example/model".into();
    app.editor.seed = "77".into();
    let plan = app.editor.preview(None).unwrap().clone();
    turn_wheel(&mut app, &ctx, WINDOW, -900.);

    app.editor.consent = true;
    click(&mut app, &ctx, "Default settings");
    click(&mut app, &ctx, "Single");
    assert_eq!(app.editor.seed, "77");
    assert_eq!(app.editor.model().unwrap().max_requests, Some(1));
    assert!(!app.editor.consent);
    let form = visible(&mut app, &ctx);
    assert!(
        form.contains("Partial: asks at most 1 of the 12 planned"),
        "{form}"
    );
    assert!(!form.contains("Raises"), "{form}");

    app.editor.consent = true;
    click(&mut app, &ctx, "Single");
    click(&mut app, &ctx, "Twelve");
    let model = app.editor.model().unwrap();
    assert_eq!(model.max_requests, Some(12));
    // Settings the profile does not name are not sent.
    assert_eq!((model.temperature, model.top_p), (None, None));
    assert_eq!(model.reasoning_effort, None);
    assert!(!app.editor.consent);
    let form = visible(&mut app, &ctx);
    assert!(
        form.contains("Raises the request cap from 1 to 12."),
        "{form}"
    );
    assert!(!form.contains("Partial:"), "{form}");
    // The seed is the one typed and the questions are still the same ones.
    assert_eq!(app.editor.seed, "77");
    assert_eq!(app.editor.preview(None).unwrap(), &plan);
    click(&mut app, &ctx, "Twelve");
    click(&mut app, &ctx, "Default settings");
    assert_eq!(app.editor.request().max_requests, None);
    assert!(visible(&mut app, &ctx).contains("Removes the request cap of 12."));
    assert_eq!(snapshot_files(&app), before);
    let same = app.current.as_ref().unwrap();
    assert_eq!(same.entry.id, history.entry.id);

    // A prompt that came with one profile leaves with it.
    app.editor.use_profile(app.shelf.data.profile("Instructed"));
    assert!(app.editor.model().unwrap().system_prompt.is_some());
    app.editor.use_profile(app.shelf.data.profile("Twelve"));
    assert!(app.editor.model().unwrap().system_prompt.is_none());
    // One the reader typed stays, also after a look at a profile that brings
    // its own.
    app.editor.system = "Mine".into();
    app.editor.use_profile(app.shelf.data.profile("Single"));
    assert_eq!(app.editor.system, "Mine");
    app.editor.use_profile(app.shelf.data.profile("Instructed"));
    assert_eq!(app.editor.system, "Answer with the result only.");
    // The preview shows the prompt that would be sent, not the one on screen.
    app.open_shelf(Dialog::Profiles);
    click(&mut app, &ctx, "Twelve");
    let preview = visible(&mut app, &ctx);
    assert!(preview.contains("Mine"), "{preview}");
    click(&mut app, &ctx, "Use this profile");
    assert_eq!(app.editor.system, "Mine");
    app.editor.use_profile(app.shelf.data.profile("Instructed"));
    app.editor.use_profile(None);
    assert_eq!(app.editor.system, "Mine");
}

#[test]
fn a_prompt_waits_for_its_provider_and_goes_to_another_only_on_request() {
    let w = Workspace::new("prompt-and-provider");
    let ctx = test_context();
    unfold(&ctx, steps::Step::Model);
    let mut app = w.app();
    keep(
        &mut app,
        &[saved(Provider::Openrouter, "example/model", Some("Routed"))],
        &[],
    );
    app.page = Page::New;
    click(&mut app, &ctx, "OpenAI");
    app.editor.name = "example".into();
    app.editor.system = "Mine".into();
    app.editor.stop_at = "0.5".into();
    app.editor.max_output = 64;
    click(&mut app, &ctx, "Choose a saved model");
    click(&mut app, &ctx, "Routed  ·  example/model");
    let model = app.editor.model().unwrap();
    assert_eq!(
        (&model.system_prompt, model.max_output_tokens),
        (&None, Some(64))
    );
    // A limit on spending never disappears on the way.
    assert_eq!(model.stop_at_usd.unwrap().to_string(), "0.5");
    let form = visible(&mut app, &ctx);
    let told = "The system prompt was for OpenAI. OpenRouter does not get it.";
    assert!(form.contains(told), "{form}");

    // Back at its provider everything typed for it is there again.
    click(&mut app, &ctx, "Google Gemini");
    assert!(app.editor.name.is_empty());
    assert!(visible(&mut app, &ctx).contains("Google Gemini does not get it."));
    click(&mut app, &ctx, "Simulation");
    assert!(!visible(&mut app, &ctx).contains("does not get it"));
    click(&mut app, &ctx, "OpenAI");
    assert_eq!(
        (app.editor.name.as_str(), app.editor.system.as_str()),
        ("example", "Mine")
    );
    assert!(!visible(&mut app, &ctx).contains("does not get it"));

    click(&mut app, &ctx, "Anthropic");
    app.editor.consent = true;
    click(&mut app, &ctx, "Send it here too");
    assert_eq!(app.editor.system, "Mine");
    assert!(!app.editor.consent && app.job.is_none());
    assert!(!visible(&mut app, &ctx).contains("does not get it"));

    // A recheck starts from its baseline and brings nothing of this along.
    let (record, _) = modelshot_engine::simulated(4).unwrap();
    app.editor.load_baseline(&record);
    app.editor
        .use_model(&saved(Provider::Openai, "example", None));
    assert!(app.editor.system.is_empty() && app.editor.left_behind().is_none());
}

#[test]
fn numbers_are_shown_and_read_with_the_decimal_sign_of_the_language() {
    let w = Workspace::new("decimal-sign");
    let mut app = w.app();
    speak_here(Language::Spanish);
    let editor = &mut app.editor;
    editor.use_model(&saved(Provider::Openrouter, "example/model", None));
    (editor.temperature, editor.top_p) = ("0,7".into(), "0.9".into());
    editor.stop_at = "2,5".into();
    let model = editor.model().unwrap();
    assert_eq!((model.temperature, model.top_p), (Some(0.7), Some(0.9)));
    assert_eq!(model.stop_at_usd.unwrap().to_string(), "2.5");

    // The fields of a repeat show the comma, and mean the same.
    let plan = Plan::new(Settings::default(), 5, 1).unwrap();
    let answers = plan.tasks.iter().map(|task| {
        let response = modelshot_core::study::Response::answer(task.reference.clone());
        modelshot_core::study::Observation::new(task, 1, response, None).unwrap()
    });
    let answers = answers.collect();
    editor.load_baseline(&Record::new(model, plan, None, answers).unwrap());
    assert_eq!(editor.temperature, "0,7");
    assert_eq!(editor.stop_at, "2,5");
    assert_eq!(editor.model().unwrap().temperature, Some(0.7));
}

#[test]
fn values_pasted_with_a_blank_or_a_line_break_are_read() {
    let w = Workspace::new("pasted");
    let mut app = w.app();
    let editor = &mut app.editor;
    editor.use_model(&saved(Provider::Compatible, "local", None));
    editor.seed = " 77\n".into();
    editor.temperature = " 0.5".into();
    editor.top_p = "0.9 ".into();
    editor.endpoint = " http://127.0.0.1:9000\n".into();
    let model = editor.model().unwrap();
    assert_eq!((model.temperature, model.top_p), (Some(0.5), Some(0.9)));
    assert_eq!(model.endpoint.as_deref(), Some("http://127.0.0.1:9000"));
    assert_eq!(editor.as_saved().endpoint, model.endpoint);
    assert!(editor.seeded() && editor.refusal().is_none());
    assert_eq!(editor.preview(None).unwrap().replay_seed, 77);
    editor.seed = "1,234".into();
    assert!(editor.seeded());
    assert_eq!(editor.preview(None).unwrap().replay_seed, 1234);
    editor.seed = "7 7".into();
    assert!(!editor.seeded() && editor.preview(None).is_err());
}

fn snapshot_files(app: &App) -> Vec<(PathBuf, Vec<u8>)> {
    let mut folders = vec![app.home.snapshots(), app.home.0.join("examples")];
    let mut found = Vec::new();
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).into_iter().flatten() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else {
                found.push((path.clone(), fs::read(path).unwrap()));
            }
        }
    }
    found.sort();
    found
}

/// Ollama and Anthropic only have a switch for no reasoning, and Gemini has not
/// even that.
#[test]
fn a_form_offers_the_efforts_that_its_provider_takes() {
    let w = Workspace::new("efforts");
    let mut app = w.app();
    let ctx = test_context();
    app.page = Page::New;
    app.editor
        .use_model(&saved(Provider::Openai, "example", None));
    app.editor.use_profile(Some(&Profile {
        reasoning_effort: Some("high".into()),
        ..Default::default()
    }));
    for (provider, label, offered) in [
        (
            Provider::Openrouter,
            "high",
            &["none", "minimal", "xhigh"][..],
        ),
        (Provider::Anthropic, "Default", &["none"]),
        (Provider::Ollama, "Default", &["none"]),
    ] {
        app.editor.provider = provider;
        app.editor.name = "example".into();
        let mut places = crate::find::PLACES.iter();
        let place = places.find(|place| place.name == "Reasoning effort");
        app.go_to(&ctx, place.unwrap());
        let title = super::place(&mut app, &ctx, "Reasoning effort");
        press_at(&mut app, &ctx, WINDOW, title + vec2(0., 26.));
        let shown = visible(&mut app, &ctx);
        let has = |word: &str| shown.lines().any(|line| line == word);
        assert!(has(label), "{provider:?}: {shown}");
        assert!(
            offered.iter().all(|word| has(word)),
            "{provider:?}: {shown}"
        );
        assert_eq!(has("medium"), offered.len() > 1, "{provider:?}: {shown}");
        key(&mut app, &ctx, egui::Key::Escape);
        // The level that this provider does not know is not sent to it.
        let sent = app.editor.model().unwrap().reasoning_effort;
        assert_eq!(sent.is_some(), offered.len() > 1, "{provider:?}");
    }
}

#[test]
fn a_profile_goes_with_the_reader_to_another_model() {
    let w = Workspace::new("profile-and-model");
    let mut app = w.app();
    let deep = Profile {
        name: "Deep".into(),
        reasoning_effort: Some("high".into()),
        max_output_tokens: Some(8192),
        ..Default::default()
    };
    let editor = &mut app.editor;
    editor.use_model(&saved(Provider::Openai, "example", None));
    editor.use_profile(Some(&deep));
    assert!(editor.follows());
    for (provider, effort) in [
        (Provider::Anthropic, None),
        (Provider::Openrouter, Some("high")),
        (Provider::Gemini, None),
        (Provider::Openai, Some("high")),
    ] {
        editor.use_model(&saved(provider, "other", None));
        let model = editor.model().unwrap();
        assert_eq!(model.reasoning_effort.as_deref(), effort, "{provider:?}");
        assert_eq!(model.max_output_tokens, Some(8192));
        assert!(editor.follows());
    }
    // Changed by hand, so it no longer follows the profile. A look at the
    // simulation or at manual answers in between changes nothing about that.
    editor.temperature = "0.4".into();
    assert!(!editor.follows());
    for quiet in [Provider::Mock, Provider::Manual] {
        editor.use_model(&saved(quiet, "perfect", None));
        assert!(!editor.follows());
        editor.use_model(&saved(Provider::Anthropic, "other", None));
        assert_eq!(editor.model().unwrap().temperature, Some(0.4));
        assert!(!editor.follows());
    }
    editor.temperature.clear();
    editor.use_model(&saved(Provider::Mock, "perfect", None));
    editor.use_model(&saved(Provider::Openai, "other", None));
    let model = editor.model().unwrap();
    assert_eq!(model.reasoning_effort.as_deref(), Some("high"));
    assert!(editor.follows());
    editor.temperature = "warm".into();
    assert!(!editor.follows() && !editor.plain());
    // Going back to the defaults drops all of it.
    editor.use_profile(None);
    assert!(editor.plain() && editor.follows());
    // A recheck starts from the settings of its baseline.
    editor.use_profile(Some(&deep));
    let (record, _) = modelshot_engine::simulated(4).unwrap();
    editor.load_baseline(&record);
    assert!(editor.profile.is_none() && editor.raised().is_empty());
}

#[test]
fn the_profiles_dialog_previews_creates_copies_and_deletes() {
    let w = Workspace::new("profiles");
    let ctx = test_context();
    let mut app = w.app();
    app.page = Page::New;
    app.editor.provider = Provider::Anthropic;
    app.editor.name = "example".into();
    app.open_shelf(Dialog::Profiles);
    assert!(visible(&mut app, &ctx).contains("No profiles yet"));
    click(&mut app, &ctx, "New profile");
    fill(&mut app, &ctx, "For example Single request", "Careful");
    fill(&mut app, &ctx, "4,096", "8192");
    fill(&mut app, &ctx, "Full plan", "5");
    fill(&mut app, &ctx, "0", "3");
    fill(&mut app, &ctx, "90", "120");
    // Two fields show the same text. The first one empty is the first of them.
    fill(&mut app, &ctx, "Provider default", "0.25");
    fill(&mut app, &ctx, "Provider default", "0.75");
    click(&mut app, &ctx, "Default");
    click(&mut app, &ctx, "high");
    click(&mut app, &ctx, "Save profile");
    let careful = Profile {
        name: "Careful".into(),
        max_output_tokens: Some(8192),
        max_requests: Some(5),
        retries: Some(3),
        timeout_seconds: Some(120),
        temperature: Some(0.25),
        top_p: Some(0.75),
        reasoning_effort: Some("high".into()),
        system_prompt: None,
    };
    let stored = |app: &App| app.home.saved().unwrap().profiles().to_vec();
    assert_eq!(stored(&app), slice::from_ref(&careful));

    // The only profile opens by itself. Nothing is chosen by looking at it.
    let shown = visible(&mut app, &ctx);
    for text in [
        "Requested from Anthropic",
        "Raises the number of retries from 0 to 3.",
        "Raises the output token cap from 4,096 to 8,192.",
        "Raises the timeout in seconds from 90 to 120.",
        "Anthropic does not take this reasoning effort, so it is left out.",
        "Partial: asks at most 5 of the 12 planned questions and attempts.",
        "apart from what the provider reported",
    ] {
        assert!(shown.contains(text), "{text} in {shown}");
    }
    assert!(app.editor.profile.is_none());

    // An edit changes the entry and adds none.
    click(&mut app, &ctx, "Edit");
    fill(&mut app, &ctx, "5", "4");
    click(&mut app, &ctx, "Save profile");
    let careful = Profile {
        max_requests: Some(4),
        ..careful
    };
    assert_eq!(stored(&app), slice::from_ref(&careful));

    click(&mut app, &ctx, "Duplicate");
    fill(&mut app, &ctx, "4", "many");
    click(&mut app, &ctx, "Save profile");
    let wrong = visible(&mut app, &ctx);
    assert!(wrong.contains("Max requests is not a number"), "{wrong}");
    assert_eq!(stored(&app).len(), 1);
    fill(&mut app, &ctx, "many", "6");
    click(&mut app, &ctx, "Save profile");
    let copy = Profile {
        max_requests: Some(6),
        name: "Careful copy".into(),
        ..careful.clone()
    };
    assert_eq!(stored(&app), [careful.clone(), copy.clone()]);
    click(&mut app, &ctx, "Delete");
    assert_eq!(stored(&app), slice::from_ref(&copy));

    // An entry that cannot come back yet is not lost.
    let other = w.app();
    let taken = Profile {
        name: "careful".into(),
        ..Default::default()
    };
    let add = |s: &mut modelshot_engine::saved::Saved| {
        s.add_profile(taken.clone());
        Ok(())
    };
    other.home.change_saved(add).unwrap();
    click(&mut app, &ctx, "Undo");
    let refused = visible(&mut app, &ctx);
    assert!(
        refused.contains("Another profile has the same name"),
        "{refused}"
    );
    let remove = |s: &mut modelshot_engine::saved::Saved| s.change_profile(&taken, None);
    other.home.change_saved(remove).unwrap();
    click(&mut app, &ctx, "Undo");
    assert_eq!(stored(&app), [copy, careful]);
    assert!(!visible(&mut app, &ctx).contains("Undo"));
    assert!(!app.editor.consent && app.job.is_none());

    // Where nothing is requested there is nothing to use it for.
    app.editor.provider = Provider::Mock;
    app.editor.name = "perfect".into();
    click(&mut app, &ctx, "Careful copy");
    assert!(visible(&mut app, &ctx).contains("sends no requests"));
}

#[test]
fn a_form_goes_along_when_its_profile_is_edited_renamed_or_deleted() {
    let w = Workspace::new("profile-edited");
    let ctx = test_context();
    let mut app = w.app();
    keep(&mut app, &[], &[capped("Daily", 7)]);
    app.page = Page::New;
    app.editor.provider = Provider::Anthropic;
    app.editor.name = "example".into();
    app.editor.use_profile(app.shelf.data.profile("Daily"));
    let edit = |app: &mut App, shown: &str, text: &str| {
        app.open_shelf(Dialog::Profiles);
        click(app, &ctx, "Edit");
        fill(app, &ctx, shown, text);
        click(app, &ctx, "Save profile");
        app.shell.dialog = None;
    };
    edit(&mut app, "7", "20");
    assert_eq!(app.editor.request().max_requests, Some(20));
    assert!(app.editor.follows());
    edit(&mut app, "Daily", "Weekly");
    assert_eq!(app.editor.profile.as_ref().unwrap().name, "Weekly");
    assert_eq!(app.editor.request().max_requests, Some(20));

    // What was changed by hand stays, and the form says that it differs.
    unfold(&ctx, steps::Step::Model);
    app.editor.temperature = "0.4".into();
    edit(&mut app, "20", "30");
    assert_eq!(app.editor.request().max_requests, Some(20));
    turn_wheel(&mut app, &ctx, WINDOW, -900.);
    assert!(visible(&mut app, &ctx).contains("Weekly, changed"));

    // Another window can change it as well.
    app.editor.use_profile(app.shelf.data.profile("Weekly"));
    assert!(!visible(&mut app, &ctx).contains("Weekly, changed"));
    let weekly = capped("Weekly", 30);
    let change = |s: &mut modelshot_engine::saved::Saved| {
        s.change_profile(&weekly, Some(capped("Weekly", 1)))
    };
    w.app().home.change_saved(change).unwrap();
    app.open_shelf(Dialog::Profiles);
    app.shell.dialog = None;
    assert!(visible(&mut app, &ctx).contains("Weekly, changed"));

    // Without the entry the limits stay as they are.
    app.editor.use_profile(app.shelf.data.profile("Weekly"));
    app.open_shelf(Dialog::Profiles);
    click(&mut app, &ctx, "Delete");
    app.shell.dialog = None;
    assert!(app.editor.profile.is_none());
    assert_eq!(app.editor.request().max_requests, Some(1));
    assert!(visible(&mut app, &ctx).contains("Your own settings"));
}

#[test]
fn a_choice_made_over_a_review_goes_into_the_form_that_was_reviewed() {
    let w = Workspace::new("over-a-review");
    let ctx = test_context();
    let mut app = w.app();
    let settings = Settings {
        preset: Preset::Standard,
        ..Default::default()
    };
    let plan = Plan::new(settings, 5, 1).unwrap();
    let rows = plan.tasks.iter().map(|task| {
        let answer = modelshot_core::study::Response::answer(task.reference.clone());
        modelshot_core::study::Observation::new(task, 1, answer, None).unwrap()
    });
    let rows = rows.collect();
    let model = Model::new(Provider::Anthropic, "asked".into());
    let record = Record::new(model, plan, None, rows).unwrap();
    let path = app.home.save(&record, None).unwrap();
    let mini = saved(Provider::Openai, "example-mini", None);
    keep(&mut app, slice::from_ref(&mini), &[capped("Single", 1)]);
    app.perform(Action::Refresh).unwrap();
    app.perform(Action::Open(path.clone())).unwrap();
    // The reader's own form, which none of this may touch.
    app.editor.use_model(&saved(Provider::Ollama, "mine", None));

    for schedule in [false, true] {
        for dialog in [Dialog::Models, Dialog::Profiles] {
            if schedule {
                app.perform(Action::Pin(path.clone())).unwrap();
                app.navigate(Page::Schedule);
            } else {
                app.perform(Action::Open(path.clone())).unwrap();
                app.perform(Action::Recheck).unwrap();
            }
            frame(&mut app, &ctx, vec![]);
            app.editor.top_p = "0.7".into();
            app.page = Page::Confirm { schedule };
            frame(&mut app, &ctx, vec![]);
            app.editor.consent = true;
            app.open_shelf(dialog);
            let button = if dialog == Dialog::Models {
                "Use"
            } else {
                "Use this profile"
            };
            click(&mut app, &ctx, button);
            let case = format!("{schedule} {button}");
            let form = if schedule { Page::Schedule } else { Page::New };
            assert_eq!(app.page, form, "{case}");
            assert!(app.editor.paired && app.draft.is_some(), "{case}");
            assert!(!app.editor.consent, "{case}");
            if dialog == Dialog::Models {
                assert_eq!(app.editor.name, "example-mini", "{case}");
                assert_eq!(app.editor.top_p, "0.7", "{case}");
            } else {
                assert_eq!(app.editor.name, "asked", "{case}");
                assert_eq!(app.editor.request().max_requests, Some(1), "{case}");
                // It is folded away otherwise.
                frame(&mut app, &ctx, vec![]);
                let shown = visible(&mut app, &ctx);
                assert!(
                    shown.contains("Partial: asks at most 1 of the 50"),
                    "{case}: {shown}"
                );
            }
            app.navigate(Page::Snapshots);
            assert_eq!(app.editor.name, "mine", "{case}");
            assert_eq!(app.editor.request().max_requests, None, "{case}");
            // Seen elsewhere, the reader gets a new form the next time.
            frame(&mut app, &ctx, vec![]);
        }
    }

    // A running schedule shows no form, so the choice goes to the reader's.
    app.navigate(Page::Schedule);
    frame(&mut app, &ctx, vec![]);
    app.timer = Some(running("synthetic-key-for-tests-only"));
    frame(&mut app, &ctx, vec![]);
    app.open_shelf(Dialog::Models);
    click(&mut app, &ctx, "Use");
    assert_eq!((app.page, app.editor.paired), (Page::New, false));
    assert_eq!(app.editor.name, "example-mini");
    assert_eq!(app.timer.as_ref().unwrap().model.requested, "example");
}

#[test]
fn an_unreadable_file_is_put_aside_only_on_request() {
    let w = Workspace::new("unreadable");
    let ctx = test_context();
    let path = w.app().home.saved_path();
    fs::write(&path, "{ not json").unwrap();
    let mut app = w.app();
    app.page = Page::New;
    let form = visible(&mut app, &ctx);
    assert!(form.contains("cannot be read"), "{form}");
    click(&mut app, &ctx, "Details");
    assert_eq!(fs::read_to_string(&path).unwrap(), "{ not json");
    click(&mut app, &ctx, "Keep old file and start over");
    assert!(visible(&mut app, &ctx).contains("No saved models yet"));
    assert!(!path.exists());
    let kept = fs::read_dir(&app.home.0)
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.is_dir() && p.to_string_lossy().contains("saved-before-reset"))
        .unwrap();
    assert_eq!(
        fs::read_to_string(kept.join("saved.json")).unwrap(),
        "{ not json"
    );

    // Another window may have started over in the meantime, and saved more.
    fs::write(&path, "{ not json").unwrap();
    app.open_shelf(Dialog::Models);
    let mini = saved(Provider::Openai, "example-mini", None);
    let mut other = w.app();
    other.home.reset_saved().unwrap();
    keep(&mut other, slice::from_ref(&mini), &[]);
    click(&mut app, &ctx, "Keep old file and start over");
    assert!(visible(&mut app, &ctx).contains("example-mini"));
    assert_eq!(app.home.saved().unwrap().models(), [mini]);

    // The next dialog does not inherit the title of a form that was closed.
    click(&mut app, &ctx, "Edit");
    assert!(visible(&mut app, &ctx).contains("Edit saved model"));
    let output = frame(&mut app, &ctx, vec![]);
    let title = output.shapes.iter().find_map(|s| match &s.shape {
        Shape::Text(t) if t.galley.text() == "Edit saved model" => Some(t.visual_bounding_rect()),
        _ => None,
    });
    let close = title.unwrap().left_center() + vec2(640. - 12., 0.);
    press_at(&mut app, &ctx, WINDOW, close);
    assert!(app.shell.dialog.is_none());
    app.shell.dialog = Some(Dialog::Keys);
    let keys = visible(&mut app, &ctx);
    assert!(keys.contains("Keyboard shortcuts") && !keys.contains("Edit saved model"));
    key(&mut app, &ctx, egui::Key::Escape);
    assert!(app.shell.dialog.is_none());
}

#[test]
fn the_sign_names_the_endpoint_and_not_the_maker_of_the_model() {
    let providers = [
        Provider::Anthropic,
        Provider::Openai,
        Provider::Gemini,
        Provider::Openrouter,
        Provider::Ollama,
        Provider::Compatible,
        Provider::Mock,
        Provider::Manual,
    ];
    let marks: Vec<Mark> = providers.iter().map(|p| (*p).into()).collect();
    for (i, mark) in marks.iter().enumerate() {
        assert!(!marks[..i].contains(mark), "{mark:?} stands for two");
        assert_eq!(Mark::recorded(providers[i].name()), *mark);
    }
    assert_eq!(Mark::recorded("later"), Mark::Icon(icons::Icon::Sheet));

    // Every tile keeps its own sign and name, whatever model is chosen.
    let w = Workspace::new("signs");
    let ctx = test_context();
    let mut app = w.app();
    app.page = Page::New;
    let count = |shown: &[String], text: &str| shown.iter().filter(|s| *s == text).count();
    for (name, sign) in [("Google Gemini", "Ge"), ("OpenRouter", "OR")] {
        click(&mut app, &ctx, name);
        app.editor.name = "anthropic/claude-example".into();
        frame(&mut app, &ctx, vec![]);
        let shown = texts(frame(&mut app, &ctx, vec![]));
        assert_eq!(count(&shown, sign), 1, "{shown:?}");
        assert_eq!(count(&shown, "An"), 1);
        assert_eq!(count(&shown, name), 1);
    }
}

#[test]
fn an_exported_benchmark_is_offered_a_name_that_is_free() {
    let w = Workspace::new("pack-names");
    let mut app = w.app();
    let ctx = test_context();
    app.library.review = Some(
        modelshot_engine::draft::Draft::example()
            .pack()
            .unwrap()
            .into(),
    );
    let folder = app.home.exports().unwrap();
    for name in [
        "Everyday-questions-1.modelshot-pack",
        "Everyday-questions-1-2.modelshot-pack",
    ] {
        app.perform(Action::Dialog(Picker::ExportPack)).unwrap();
        let dialog = visible(&mut app, &ctx);
        assert!(dialog.lines().any(|line| line == name), "{dialog}");
        app.picked(Picker::ExportPack, folder.join(name)).unwrap();
    }
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 2);
}

#[test]
fn each_report_gets_a_name_of_its_own_and_none_is_replaced() {
    use modelshot_engine::storage::report_name;
    let w = Workspace::new("report-names");
    let mut app = w.app();
    app.perform(Action::Demo).unwrap();
    let folder = app.home.exports().unwrap();
    let moment = 1_797_627_441_512;
    let first = report_name(&folder, moment).unwrap();
    assert_eq!(first, "modelshot-2026-12-18T20-57-21.512Z.html");
    // Two exports within the same millisecond.
    for name in [
        first.as_str(),
        "modelshot-2026-12-18T20-57-21.512Z-2.html",
        "modelshot-2026-12-18T20-57-21.512Z-3.html",
    ] {
        assert_eq!(report_name(&folder, moment).unwrap(), name);
        app.picked(Picker::Export, folder.join(name)).unwrap();
        assert!(!name.contains([':', '\\', '/', '?', '*', '"', '<', '>', '|']));
    }
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 3);

    // A name typed by hand is protected in the same way.
    let typed = folder.join("mine.html");
    app.picked(Picker::Export, typed.clone()).unwrap();
    let before = fs::read(&typed).unwrap();
    app.redact = true;
    let again = app.picked(Picker::Export, typed.clone()).unwrap_err();
    assert!(again.to_string().contains("already exists"), "{again}");
    assert_eq!(fs::read(&typed).unwrap(), before);

    // The dialog suggests the time in UTC, and the suggestion can be edited.
    let ctx = test_context();
    app.perform(Action::Dialog(Picker::Export)).unwrap();
    let dialog = visible(&mut app, &ctx);
    let name = dialog
        .lines()
        .find(|line| line.starts_with("modelshot-20") && line.ends_with("Z.html"))
        .unwrap_or_else(|| panic!("no suggested name in {dialog}"));
    assert_eq!(name.len(), first.len());
    let today = modelshot_engine::storage::utc(now_ms().unwrap());
    assert!(name.contains(&today[..10]), "{name} on {today}");
}

#[test]
fn a_report_with_a_key_of_this_session_is_not_written() {
    let w = Workspace::new("report-key");
    let mut app = w.app();
    let secret = "synthetic-key-for-tests-only";
    let plan = Plan::new(Settings::default(), 5, 1).unwrap();
    let rows = plan.tasks.iter().map(|task| {
        let answer = modelshot_core::study::Response::answer(format!("My key is {secret}."));
        modelshot_core::study::Observation::new(task, 1, answer, None).unwrap()
    });
    let rows = rows.collect();
    let model = Model::new(Provider::Manual, "example".into());
    let record = Record::new(model, plan, None, rows).unwrap();
    let path = app.home.save(&record, None).unwrap();
    app.perform(Action::Open(path)).unwrap();
    let folder = app.home.exports().unwrap();
    app.picked(Picker::Export, folder.join("before.html"))
        .unwrap();

    app.connections.enter(Provider::Anthropic, secret);
    let refused = folder.join("refused.html");
    let error = app.picked(Picker::Export, refused.clone()).unwrap_err();
    assert!(error.to_string().contains("credential"), "{error}");
    assert!(!error.to_string().contains(secret) && !refused.exists());
    // Without the answers there is nothing to hide.
    app.redact = true;
    app.picked(Picker::Export, refused.clone()).unwrap();
    assert!(!fs::read_to_string(&refused).unwrap().contains(secret));
}

#[test]
fn requested_settings_stand_apart_from_what_came_back() {
    let w = Workspace::new("requested");
    let ctx = test_context();
    let mut app = w.app();
    let plan = Plan::new(Settings::default(), 5, 1).unwrap();
    let mut model = Model::new(Provider::Openrouter, "example/model".into());
    model.temperature = Some(0.2);
    let rows = plan.tasks.iter().map(|task| {
        let mut response = modelshot_core::study::Response::answer(task.reference.clone());
        response.returned_model = Some("example/model-2026-12-01".into());
        modelshot_core::study::Observation::new(task, 1, response, None).unwrap()
    });
    let rows = rows.collect();
    let record = Record::new(model, plan, None, rows).unwrap();
    let path = app.home.save(&record, None).unwrap();
    app.perform(Action::Open(path)).unwrap();
    app.reading.tab = results::Tab::Details;
    let size = vec2(1400., 1800.);
    frame_at(&mut app, &ctx, size, vec![]);
    let page = texts(frame_at(&mut app, &ctx, size, vec![])).join("\n");
    let at = |text: &str| {
        page.find(text)
            .unwrap_or_else(|| panic!("{text} in {page}"))
    };
    let split = at("Returned");
    assert!(at("Requested") < at("Temperature") && at("Temperature") < split);
    assert!(at("Not set\ntop p, reasoning effort") < split);
    assert!(split < at("example/model-2026-12-01") && split < at("Not reported"));
    assert!(!page[split..].contains("Temperature"));
}

#[test]
fn a_long_alias_stays_in_the_column_of_the_form() {
    let w = Workspace::new("saved-alias");
    let mut app = w.app();
    let ctx = test_context();
    // The longest one that is allowed.
    let alias = "Harbor office desk model for the weekly checks of the timetable in the year 2026";
    let model = saved(Provider::Ollama, "assistant:70b", Some(alias));
    keep(&mut app, slice::from_ref(&model), &[]);
    app.navigate(Page::New);
    unfold(&ctx, steps::Step::Model);
    app.editor.use_model(&model);
    for size in [1160., 967., 774.].map(|width| vec2(width, 1500.)) {
        frame_at(&mut app, &ctx, size, vec![]);
        let output = frame_at(&mut app, &ctx, size, vec![]);
        let edit = text_place(&output, "Edit…").unwrap();
        let end = column_end(&output, size);
        assert!(edit.right() < end, "{edit:?} {end}");
        let shown = texts(output);
        let line = shown.iter().find(|t| t.starts_with("Saved as Harbor"));
        assert!(line.is_some_and(|t| t.ends_with("2026")), "{shown:?}");
    }
}

#[test]
fn a_new_profile_waits_for_its_name_and_a_click_beside_it_keeps_the_words() {
    let w = Workspace::new("profile-name");
    let mut app = w.app();
    let ctx = test_context();
    app.page = Page::New;
    app.open_shelf(Dialog::Profiles);
    click(&mut app, &ctx, "New profile");
    frame(&mut app, &ctx, vec![]);
    frame(&mut app, &ctx, vec![Input::Text("Careful".into())]);
    press_at(&mut app, &ctx, WINDOW, Pos2::new(8., 400.));
    let page = visible(&mut app, &ctx);
    assert!(
        page.contains("Careful") && page.contains("Save profile"),
        "{page}"
    );
    // Enter in the name saves the profile. Nothing else is needed for one.
    click(&mut app, &ctx, "Careful");
    key(&mut app, &ctx, egui::Key::Enter);
    let kept = app.home.saved().unwrap().profiles().to_vec();
    assert_eq!(
        kept,
        [Profile {
            name: "Careful".into(),
            ..Default::default()
        }]
    );
    // The name of a copy is longer. The cursor stands behind all of it.
    click(&mut app, &ctx, "Duplicate");
    frame(&mut app, &ctx, vec![]);
    frame(&mut app, &ctx, vec![Input::Text(" two".into())]);
    let page = visible(&mut app, &ctx);
    assert!(page.contains("Careful copy two"), "{page}");
    key(&mut app, &ctx, egui::Key::Enter);
    assert_eq!(app.home.saved().unwrap().profiles().len(), 2);
    // In the list a click beside the dialog still closes it.
    press_at(&mut app, &ctx, WINDOW, Pos2::new(8., 400.));
    assert!(app.shell.dialog.is_none());
}

#[test]
fn a_saved_model_waits_for_its_alias_and_enter_keeps_it() {
    let w = Workspace::new("alias-cursor");
    let mut app = w.app();
    let ctx = test_context();
    keep(
        &mut app,
        &[saved(Provider::Ollama, "llama3", Some("Home"))],
        &[],
    );
    app.open_shelf(Dialog::Models);
    click(&mut app, &ctx, "Edit");
    frame(&mut app, &ctx, vec![]);
    frame(&mut app, &ctx, vec![Input::Text(" server".into())]);
    key(&mut app, &ctx, egui::Key::Enter);
    let kept = app.home.saved().unwrap().models()[0].clone();
    assert_eq!(kept.alias.as_deref(), Some("Home server"));
}

#[test]
fn undo_in_a_form_never_brings_the_words_of_another_entry() {
    let w = Workspace::new("form-undo");
    let mut app = w.app();
    let ctx = test_context();
    let models = [("one", "Home"), ("two", "Office")];
    let models = models.map(|(id, alias)| saved(Provider::Openai, id, Some(alias)));
    keep(&mut app, &models, &[capped("Alpha", 1), capped("Beta", 2)]);
    let undo = Input::Key {
        key: egui::Key::Z,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::COMMAND,
    };
    for (dialog, words) in [
        (Dialog::Models, ["Home", "Office"]),
        (Dialog::Profiles, ["Alpha copy", "Beta copy"]),
    ] {
        for (at, word) in words.into_iter().enumerate() {
            app.open_shelf(dialog);
            frame(&mut app, &ctx, vec![]);
            let mut button = "Edit";
            if let Some(profile) = word.strip_suffix(" copy") {
                // The first one stays open below its name.
                click(&mut app, &ctx, profile);
                button = "Duplicate";
            }
            let open = evidence::places(&mut app, &ctx, button)[at];
            press_at(&mut app, &ctx, WINDOW, open);
            for _ in 0..3 {
                frame(&mut app, &ctx, vec![]);
            }
            for _ in 0..3 {
                frame(&mut app, &ctx, vec![undo.clone()]);
                let page = visible(&mut app, &ctx);
                assert!(page.lines().any(|line| line == word), "{word}: {page}");
            }
            key(&mut app, &ctx, egui::Key::Escape);
            frame(&mut app, &ctx, vec![]);
        }
    }
}

#[test]
fn tab_goes_on_after_a_button_that_its_own_press_replaces() {
    let w = Workspace::new("save-model-tab");
    let mut app = w.app();
    let ctx = test_context();
    unfold(&ctx, steps::Step::Model);
    app.navigate(Page::New);
    app.editor.provider = Provider::Openai;
    app.editor.name = "example-model".into();
    let button = tab_to(&mut app, &ctx, "Save this model");
    key(&mut app, &ctx, egui::Key::Enter);
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![]);
    }
    assert_eq!(app.home.saved().unwrap().models().len(), 1);
    key(&mut app, &ctx, egui::Key::Tab);
    frame(&mut app, &ctx, vec![]);
    let id = ctx.memory(|m| m.focused()).unwrap();
    let next = ctx.read_response(id).unwrap().rect;
    assert!((next.center().y - button.y).abs() < 60., "{next} {button}");
}

/// The same with Shift, and after the manual has covered the button.
#[test]
fn a_replaced_button_keeps_its_place_in_both_directions() {
    let small = vec2(880., 600.);
    let press = |app: &mut App, ctx: &Context, code, shift| {
        let modifiers = egui::Modifiers {
            shift,
            ..Default::default()
        };
        let events = [true, false].map(|pressed| Input::Key {
            key: code,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        });
        let held = vec![Input::ModifiersChanged(modifiers)];
        frame_at(app, ctx, small, [held, events.into()].concat());
        for _ in 0..3 {
            frame_at(
                app,
                ctx,
                small,
                vec![Input::ModifiersChanged(Default::default())],
            );
        }
        ctx.memory(|m| m.focused())
    };
    for (manual, shift) in [(false, true), (true, false), (true, true)] {
        let w = Workspace::new("save-model-back");
        let mut app = w.app();
        let ctx = test_context();
        unfold(&ctx, steps::Step::Model);
        app.navigate(Page::New);
        app.editor.provider = Provider::Openai;
        app.editor.name = "example-model".into();
        let mut walk = Vec::new();
        let button = loop {
            walk.extend(press(&mut app, &ctx, egui::Key::Tab, false));
            // It comes into view when the keyboard gets there.
            let output = frame_at(&mut app, &ctx, small, vec![]);
            if let Some(spot) = text_place(&output, "Save this model")
                && forms::cursor_at(&ctx, spot.center())
            {
                break spot;
            }
            assert!(walk.len() < 80);
        };
        if manual {
            press(&mut app, &ctx, egui::Key::F1, false);
            assert!(app.floating(&ctx));
            press(&mut app, &ctx, egui::Key::Escape, false);
            assert!(forms::cursor_at(&ctx, button.center()));
        }
        press(&mut app, &ctx, egui::Key::Enter, false);
        assert_eq!(app.home.saved().unwrap().models().len(), 1);
        let next = press(&mut app, &ctx, egui::Key::Tab, shift).unwrap();
        if shift {
            assert_eq!(next, walk[walk.len() - 2], "{manual}");
        } else {
            let place = ctx.read_response(next).unwrap().rect;
            assert!((place.center().y - button.center().y).abs() < 60.);
        }
    }
}

#[test]
fn a_held_enter_opens_a_form_and_does_not_send_it() {
    let w = Workspace::new("held-form");
    let mut app = w.app();
    let ctx = test_context();
    keep(&mut app, &[], &[capped("Three requests", 3)]);
    app.open_shelf(Dialog::Profiles);
    let button = place(&mut app, &ctx, "Duplicate");
    forms::tab_until(&mut app, &ctx, button);
    let enter = |pressed, repeat| Input::Key {
        key: egui::Key::Enter,
        physical_key: None,
        pressed,
        repeat,
        modifiers: egui::Modifiers::NONE,
    };
    frame(&mut app, &ctx, vec![enter(true, false)]);
    for _ in 0..5 {
        frame(&mut app, &ctx, vec![enter(true, true)]);
    }
    frame(&mut app, &ctx, vec![enter(false, false)]);
    let page = visible(&mut app, &ctx);
    assert!(page.contains("Save profile"), "{page}");
    assert_eq!(app.home.saved().unwrap().profiles().len(), 1);
    // The next one does.
    frame(&mut app, &ctx, vec![Input::Text(" more".into())]);
    key(&mut app, &ctx, egui::Key::Enter);
    let page = visible(&mut app, &ctx);
    assert!(!page.contains("Save profile"), "{page}");
    assert_eq!(app.home.saved().unwrap().profiles().len(), 2);
}
