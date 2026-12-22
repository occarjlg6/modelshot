//! Saved models, settings profiles, provider signs and report names.
use super::*;
use crate::brands::Mark;
use crate::overlay::Dialog;
use modelshot_core::bench::{Plan, Preset, Settings};
use modelshot_engine::saved::{Profile, SavedModel};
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

#[test]
fn a_key_is_never_kept_as_a_model_or_in_a_profile() {
    let w = Workspace::new("no-key");
    let ctx = test_context();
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
    click(&mut app, &ctx, "Advanced settings");
    turn_wheel(&mut app, &ctx, WINDOW, -900.);
    click(&mut app, &ctx, "Save as profile…");
    fill(&mut app, &ctx, "For example Single request", "Leaky");
    click(&mut app, &ctx, "Include a system prompt");
    click(&mut app, &ctx, "Save profile");
    let refused = visible(&mut app, &ctx);
    assert!(refused.contains("credential"), "{refused}");
    assert!(!app.home.saved_path().exists());
}

#[test]
fn a_profile_from_one_to_twelve_requests_keeps_the_questions_and_the_history() {
    let w = Workspace::new("one-to-twelve");
    let ctx = test_context();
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
    let plan = app.editor.preview(None).unwrap().clone();
    click(&mut app, &ctx, "Advanced settings");
    turn_wheel(&mut app, &ctx, WINDOW, -900.);

    app.editor.consent = true;
    click(&mut app, &ctx, "Default settings");
    click(&mut app, &ctx, "Single");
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
    // The seed was automatic and the questions are still the same ones.
    assert_eq!(app.editor.preview(None).unwrap(), &plan);
    assert_eq!(snapshot_files(&app), before);
    let same = app.current.as_ref().unwrap();
    assert_eq!(same.entry.id, history.entry.id);

    // A prompt that came with one profile leaves with it.
    app.editor.use_profile(app.shelf.data.profile("Instructed"));
    assert!(app.editor.model().unwrap().system_prompt.is_some());
    app.editor.use_profile(app.shelf.data.profile("Twelve"));
    assert!(app.editor.model().unwrap().system_prompt.is_none());
    // One the reader typed stays.
    app.editor.system = "Mine".into();
    app.editor.use_profile(app.shelf.data.profile("Single"));
    assert_eq!(app.editor.system, "Mine");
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

#[test]
fn a_profile_goes_with_the_reader_to_another_model() {
    let w = Workspace::new("profile-and-model");
    let mut app = w.app();
    let deep = Profile {
        name: "Deep".into(),
        reasoning_effort: Some("high".into()),
        max_output_tokens: Some(4096),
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
        assert_eq!(model.max_output_tokens, Some(4096));
        assert!(editor.follows());
    }
    // Changed by hand, so it no longer follows the profile.
    editor.temperature = "0.4".into();
    assert!(!editor.follows());
    editor.temperature = "warm".into();
    assert!(!editor.follows() && !editor.plain());
    // Going back to the defaults drops all of it.
    editor.use_profile(None);
    assert!(editor.plain() && editor.follows());
    // A recheck starts from the settings of its baseline.
    editor.use_profile(Some(&deep));
    let (record, _) = modelshot_engine::example(4).unwrap();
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
    fill(&mut app, &ctx, "Full plan", "5");
    fill(&mut app, &ctx, "0", "3");
    click(&mut app, &ctx, "Save profile");
    let careful = Profile {
        retries: Some(3),
        ..capped("Careful", 5)
    };
    assert_eq!(
        app.home.saved().unwrap().profiles(),
        slice::from_ref(&careful)
    );

    // The only profile opens by itself. Nothing is chosen by looking at it.
    let shown = visible(&mut app, &ctx);
    for text in [
        "Requested from Anthropic",
        "Raises the number of retries from 0 to 3.",
        "Partial: asks at most 5 of the 12 planned questions and attempts.",
        "apart from what the provider reported",
    ] {
        assert!(shown.contains(text), "{text} in {shown}");
    }
    assert!(app.editor.profile.is_none());

    click(&mut app, &ctx, "Duplicate");
    fill(&mut app, &ctx, "5", "many");
    click(&mut app, &ctx, "Save profile");
    let wrong = visible(&mut app, &ctx);
    assert!(wrong.contains("Max requests is not a number"), "{wrong}");
    assert_eq!(app.home.saved().unwrap().profiles().len(), 1);
    fill(&mut app, &ctx, "many", "6");
    click(&mut app, &ctx, "Save profile");
    let copy = Profile {
        max_requests: Some(6),
        name: "Careful copy".into(),
        ..careful.clone()
    };
    assert_eq!(
        app.home.saved().unwrap().profiles(),
        [careful.clone(), copy.clone()]
    );
    click(&mut app, &ctx, "Delete");
    assert_eq!(app.home.saved().unwrap().profiles(), slice::from_ref(&copy));
    click(&mut app, &ctx, "Undo");
    assert_eq!(app.home.saved().unwrap().profiles().len(), 2);
    assert!(!app.editor.consent && app.job.is_none());

    // Where nothing is requested there is nothing to use it for.
    app.editor.provider = Provider::Mock;
    app.editor.name = "perfect".into();
    click(&mut app, &ctx, "Careful copy");
    assert!(visible(&mut app, &ctx).contains("sends no requests"));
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

    // Every tile keeps its name, and the summary shows the sign of the choice.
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
        assert_eq!(count(&shown, sign), 2, "{shown:?}");
        assert_eq!(count(&shown, "An"), 1);
        assert_eq!(count(&shown, name), 1);
    }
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
    let split = at("What came back");
    assert!(at("What was requested") < at("Temperature") && at("Temperature") < split);
    assert!(at("Not set\ntop-p, reasoning effort") < split);
    assert!(split < at("example/model-2026-12-01") && split < at("Not reported"));
    assert!(!page[split..].contains("Temperature"));
}
