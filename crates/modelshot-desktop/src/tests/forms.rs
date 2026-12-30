//! Forms, dialogs and menus: what they offer, what they leave off until it is
//! chosen, and how they look in the theme of the application.
use super::*;
use crate::overlay::Dialog;
use modelshot_core::bench::Preset;

#[test]
fn a_built_in_benchmark_opens_the_form_with_that_choice() {
    let w = Workspace::new("built-in");
    let mut app = w.app();
    let ctx = test_context();
    app.editor.consent = true;
    click(&mut app, &ctx, "Question sets");
    click(&mut app, &ctx, "Standard");
    assert_eq!(app.page, Page::New);
    assert_eq!(app.editor.settings.preset, Preset::Standard);
    assert!(visible(&mut app, &ctx).contains("Built-in questions, Standard\n50 questions"));
    // Choosing questions neither starts a run nor permits one.
    assert!(app.job.is_none() && !app.editor.consent && !app.editor.execute);
}

#[test]
fn choosing_the_open_section_goes_back_to_its_list_and_keeps_a_draft() {
    let w = Workspace::new("section");
    let mut app = w.app();
    let ctx = test_context();
    click(&mut app, &ctx, "Question sets");
    click(&mut app, &ctx, "BIG-Bench Extra Hard");
    assert!(visible(&mut app, &ctx).contains("Use in a new check"));
    // Coming back from elsewhere finds the preview as it was left.
    click(&mut app, &ctx, "Schedule");
    click(&mut app, &ctx, "Question sets");
    assert!(visible(&mut app, &ctx).contains("Use in a new check"));
    click(&mut app, &ctx, "Question sets");
    assert!(visible(&mut app, &ctx).contains("Your library"));

    // Choosing how to begin is not a draft yet.
    click(&mut app, &ctx, "New question set");
    assert!(!visible(&mut app, &ctx).contains("Your library"));
    click(&mut app, &ctx, "Question sets");
    assert!(visible(&mut app, &ctx).contains("Your library"));

    click(&mut app, &ctx, "New question set");
    click(&mut app, &ctx, "Short answers");
    for _ in 0..2 {
        click(&mut app, &ctx, "Question sets");
        let page = visible(&mut app, &ctx);
        assert!(page.contains("Add question") && !page.contains("Your library"));
    }
}

#[test]
fn choosing_a_provider_lets_the_model_be_typed_at_once() {
    let w = Workspace::new("model-name");
    let mut app = w.app();
    let ctx = test_context();
    app.page = Page::New;
    let typed = |app: &mut App, text: &str| {
        frame(app, &ctx, vec![Input::Text(text.into())]);
        app.editor.name.clone()
    };
    // A hosted provider lacks its key first. With one, only the model does.
    click(&mut app, &ctx, "Anthropic");
    if !app.connections.ready(Provider::Anthropic) {
        assert_eq!(typed(&mut app, "synthetic-key"), "");
        assert!(app.connections.ready(Provider::Anthropic));
        click(&mut app, &ctx, "OpenAI");
        click(&mut app, &ctx, "Anthropic");
    }
    assert_eq!(typed(&mut app, "first-try"), "first-try");
    click(&mut app, &ctx, "Ollama");
    assert_eq!(typed(&mut app, "first-try"), "first-try");
    // From the keyboard: back to the tile before the field, and choose it.
    frame(
        &mut app,
        &ctx,
        vec![Input::Key {
            key: egui::Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::SHIFT,
        }],
    );
    frame(&mut app, &ctx, vec![]);
    key(&mut app, &ctx, egui::Key::Enter);
    assert_eq!(app.editor.provider, Provider::Compatible);
    assert_eq!(typed(&mut app, "by-keyboard"), "by-keyboard");
    // A simulation has nothing to type. Its choices come next.
    click(&mut app, &ctx, "More options");
    click(&mut app, &ctx, "Simulation");
    assert_eq!(typed(&mut app, "ignored"), "perfect");
}

#[test]
fn number_fields_move_in_round_steps_and_stop_at_their_limits() {
    let ctx = test_context();
    let area = Rect::from_min_size(Pos2::new(20., 20.), vec2(120., CONTROL));
    let press = |value: &mut u32, x: f32| {
        let pos = Pos2::new(x, area.center().y);
        for pressed in [true, false] {
            let button = Input::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            let input = RawInput {
                events: vec![Input::PointerMoved(pos), button],
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                let builder = egui::UiBuilder::new().max_rect(area);
                ui.scope_builder(builder, |ui| number(ui, value, 1..=1000, 128.));
            });
            output.textures_delta.clear();
        }
    };
    let (less, more) = (area.left() + 14., area.right() - 14.);
    let mut value = 500;
    // The first frame only finds out where the buttons are.
    press(&mut value, 0.);
    for (x, expected) in [
        (more, 512),
        (more, 640),
        (less, 512),
        (less, 384),
        (less, 256),
        (less, 128),
        (less, 1),
        (less, 1),
        (more, 128),
    ] {
        press(&mut value, x);
        assert_eq!(value, expected);
    }
    value = 990;
    press(&mut value, more);
    press(&mut value, more);
    assert_eq!(value, 1000);
}

#[test]
fn human_review_shows_the_answer_beside_the_form() {
    let w = Workspace::new("review-evidence");
    let mut app = w.app();
    let ctx = test_context();
    app.perform(Action::Demo).unwrap();
    app.page = Page::Inspect;
    app.perform(Action::PrepareReview("replay-003".into(), 1))
        .unwrap();
    let dialog = visible(&mut app, &ctx);
    let current = app.current.clone().unwrap();
    let (task, answer) = current
        .study()
        .unwrap()
        .run()
        .find("replay-003", 1)
        .unwrap();
    let response = answer.response.raw.as_deref().unwrap();
    for text in [
        "Model response",
        response.lines().next().unwrap(),
        "Expected answer",
        task.reference.lines().next().unwrap(),
        "Saving creates a new check. The original verdict is preserved.",
    ] {
        assert!(dialog.contains(text), "missing {text:?} in {dialog}");
    }
    assert!(
        app.review
            .as_ref()
            .unwrap()
            .marks
            .iter()
            .all(|m| m.pass.is_none())
    );
}

#[test]
fn code_execution_is_explained_and_stays_off_until_it_is_chosen() {
    let w = Workspace::new("sandbox");
    let mut app = w.app();
    let ctx = test_context();
    const PERMISSION: &str = "Run Rust submissions only with verified Docker limits";
    app.page = Page::New;
    to_the_check(&mut app, &ctx);
    assert!(!visible(&mut app, &ctx).contains(PERMISSION));
    app.editor.settings.code = true;
    let form = visible(&mut app, &ctx);
    assert!(form.contains(PERMISSION) && form.contains("never directly on this computer"));
    assert!(!app.editor.execute);
    // A hosted run asks for it beside the payment consent.
    app.page = Page::New;
    app.editor.provider = Provider::Anthropic;
    app.editor.name = "offline-fixture".into();
    assert!(!visible(&mut app, &ctx).contains(PERMISSION));
    to_the_check(&mut app, &ctx);
    let review = visible(&mut app, &ctx);
    assert!(review.contains(PERMISSION), "{review}");
    assert!(!app.editor.execute && !app.editor.consent);
    click(&mut app, &ctx, PERMISSION);
    assert!(app.editor.execute && !app.editor.consent && app.job.is_none());
}

#[test]
fn the_review_page_names_what_a_paid_run_still_needs() {
    let w = Workspace::new("still-needs");
    let mut app = w.app();
    let ctx = test_context();
    app.editor.provider = Provider::Anthropic;
    app.editor.name = "offline-fixture".into();
    app.page = Page::New;
    to_the_check(&mut app, &ctx);
    let environment = std::env::var_os("ANTHROPIC_API_KEY").is_some_and(|s| !s.is_empty());
    for (typed, consent) in [(false, false), (false, true), (true, false), (true, true)] {
        let key = if typed {
            "synthetic-render-only-key"
        } else {
            ""
        };
        app.connections.enter(Provider::Anthropic, key);
        app.editor.consent = consent;
        let expected = match (typed || environment, consent) {
            (false, false) => Some("Still needs an API key and your authorization."),
            (false, true) => Some("Still needs an API key."),
            (true, false) => Some("Still needs your authorization."),
            (true, true) => None,
        };
        let keyed = app.connections.ready(Provider::Anthropic);
        assert_eq!(app.editor.missing(keyed), expected);
        let page = visible(&mut app, &ctx);
        assert_eq!(page.contains("Still needs"), expected.is_some(), "{page}");
        if let Some(text) = expected {
            assert!(page.contains(text), "{page}");
            // The button is there to be seen, and does nothing yet.
            click(&mut app, &ctx, "Check now");
            frame(&mut app, &ctx, vec![]);
            assert!(app.job.is_none() && app.page == Page::Confirm { schedule: false });
        }
    }
}

#[test]
fn a_wrong_setting_is_named_in_the_form_and_holds_the_next_step() {
    let w = Workspace::new("wrong-setting");
    let mut app = w.app();
    let ctx = test_context();
    app.editor.provider = Provider::Compatible;
    app.editor.name = "local-model".into();
    app.page = Page::New;
    // The engine words it, and the form starts it like a sentence.
    const PROBLEM: &str = "Temperature must be ";
    for wrong in ["hot", "3", "-1"] {
        app.editor.temperature = wrong.into();
        let form = visible(&mut app, &ctx);
        assert!(form.contains(PROBLEM), "{wrong}: {form}");
        // The step stays in sight, and does nothing until this is put right.
        click(&mut app, &ctx, "Continue");
        assert_eq!(app.editor.step, steps::Step::Model, "{wrong}");
    }
    app.editor.temperature = "0.5".into();
    assert!(!visible(&mut app, &ctx).contains(PROBLEM));
    to_the_check(&mut app, &ctx);

    // A limit is typed on this page and corrected on this page. It never
    // holds the form, which does not show it.
    click(&mut app, &ctx, "More options");
    click(&mut app, &ctx, "Full plan");
    frame(&mut app, &ctx, vec![Input::Text("none".into())]);
    assert!(app.editor.model().is_err() && app.editor.refusal().is_none());
    click(&mut app, &ctx, "Back");
    to_the_check(&mut app, &ctx);
    assert!(app.job.is_none());
}

#[test]
fn a_form_opens_at_its_first_question_and_back_returns_to_the_same_place() {
    let w = Workspace::new("first-question");
    let mut app = w.app();
    let ctx = test_context();
    const SMALL: Vec2 = vec2(880., 600.);
    app.editor.provider = Provider::Compatible;
    app.editor.name = "local-model".into();
    // The form is longer than the window with its options open.
    unfold(&ctx, steps::Step::Model);
    // Where the name of the model stands in the window.
    let place = |app: &mut App| {
        frame_at(app, &ctx, SMALL, vec![]);
        let output = frame_at(app, &ctx, SMALL, vec![]);
        let found = output.shapes.iter().find_map(|s| match &s.shape {
            Shape::Text(t) if t.galley.text() == "Model identifier" => Some(t.pos.y),
            _ => None,
        });
        found.unwrap()
    };
    app.navigate(Page::New);
    let top = place(&mut app);
    turn_wheel(&mut app, &ctx, SMALL, -200.);
    let scrolled = place(&mut app);
    assert!(scrolled < top - 50., "{scrolled} from {top}");

    // The review and the way back leave the form where it was.
    app.page = Page::Confirm { schedule: false };
    frame_at(&mut app, &ctx, SMALL, vec![]);
    app.page = Page::New;
    assert_eq!(place(&mut app), scrolled);

    // Coming from anywhere else starts with the choice of a model.
    app.navigate(Page::Snapshots);
    frame_at(&mut app, &ctx, SMALL, vec![]);
    app.navigate(Page::New);
    assert_eq!(place(&mut app), top);
}

#[test]
fn a_simulation_and_a_real_run_never_share_a_schedule() {
    let w = Workspace::new("mixed-schedule");
    let mut app = w.app();
    let ctx = test_context();
    app.perform(Action::Demo).unwrap();
    let base = app.current.clone().unwrap();
    app.perform(Action::Pin(base.entry.path.clone())).unwrap();
    app.edit_recheck(base.study().unwrap());
    app.editor.provider = Provider::Ollama;
    app.editor.name = "local-model".into();
    const MIXED: &str = "A simulation cannot be compared with a real check.";

    app.page = Page::Schedule;
    let form = visible(&mut app, &ctx);
    let advice = "Check Ollama once first, then schedule it.";
    assert!(form.contains(advice), "{form}");
    assert!(form.contains("The earlier check and the model must both be real or both simulated."));
    click(&mut app, &ctx, "Review schedule");
    assert_eq!(app.page, Page::Schedule);
    assert!(app.timer.is_none() && app.job.is_none());

    // A single run is worth something on its own, so it only warns.
    app.page = Page::New;
    assert!(visible(&mut app, &ctx).contains(MIXED));
    click(&mut app, &ctx, "Continue");
    assert_eq!(app.page, Page::Confirm { schedule: false });

    // The way out takes along what was typed, and starts nothing.
    app.navigate(Page::Schedule);
    app.edit_recheck(base.study().unwrap());
    let asked = base.study().unwrap().run().plan.clone();
    app.editor.provider = Provider::Ollama;
    app.editor.name = "my-model".into();
    click(&mut app, &ctx, "Prepare that check");
    assert_eq!(app.page, Page::New);
    assert_eq!(app.editor.provider, Provider::Ollama);
    assert_eq!(app.editor.name, "my-model");
    assert!(!app.editor.paired && !app.editor.consent && !app.editor.execute);
    assert!(app.job.is_none() && app.timer.is_none());
    // The questions are the ones of the baseline, not those of another form.
    assert_eq!(app.editor.settings, asked.settings);
    assert_eq!(app.editor.repeats, asked.repeats);
}

#[test]
fn a_snapshot_to_schedule_asks_the_benchmark_of_the_simulation() {
    let w = Workspace::new("same-benchmark");
    let mut app = w.app();
    let ctx = test_context();
    let mut draft = modelshot_engine::draft::Draft::example();
    draft.content.name = "Mine".into();
    app.editor.use_pack(draft.pack().unwrap());
    app.editor.repeats = 2;
    let plan = app.editor.plan(None).unwrap().0;
    let capture = Capture {
        model: Model::new(Provider::Mock, "perfect".into()),
        plan,
        parent_id: None,
        answers: None,
    };
    let record = capture.run(Permissions::default(), |_, _, _| {}).unwrap();
    let path = app.home.save(&record, None).unwrap();
    app.editor.settings = Default::default();
    app.editor.repeats = 1;
    app.perform(Action::Refresh).unwrap();
    app.perform(Action::Pin(path)).unwrap();
    click(&mut app, &ctx, "Schedule");
    app.editor.provider = Provider::Ollama;
    app.editor.name = "my-model".into();
    click(&mut app, &ctx, "Prepare that check");
    let pack = app.editor.settings.pack.as_ref().unwrap();
    assert_eq!((pack.name.as_str(), app.editor.repeats), ("Mine", 2));
    let form = visible(&mut app, &ctx);
    assert!(form.contains("Mine"), "{form}");
}

#[test]
fn a_local_server_is_never_presented_as_private() {
    let w = Workspace::new("local-server");
    let mut app = w.app();
    let ctx = test_context();
    app.page = Page::New;
    for provider in ["Ollama", "Local server"] {
        app.navigate(Page::Home);
        app.navigate(Page::New);
        app.editor.step = steps::Step::Model;
        click(&mut app, &ctx, provider);
        app.editor.name = "local-model".into();
        app.editor.table = false;
        let form = visible(&mut app, &ctx);
        assert!(!form.contains("Stays on this computer"), "{form}");
        to_the_check(&mut app, &ctx);
        // Modelshot cannot know what a separate program does next.
        let page = visible(&mut app, &ctx);
        assert!(page.contains("can forward prompts"), "{page}");
        assert!(!page.contains("Stays on this computer"), "{page}");
    }
}

#[test]
fn the_tools_menu_switches_the_theme() {
    let w = Workspace::new("appearance");
    let mut app = w.app();
    let ctx = test_context();
    assert_eq!(ctx.theme(), egui::Theme::Light);
    click(&mut app, &ctx, "Tools");
    let menu = visible(&mut app, &ctx);
    for text in [
        "Open a check file…",
        "Rebuild index",
        "Appearance",
        "About Modelshot",
    ] {
        assert!(menu.contains(text), "missing {text:?} in {menu}");
    }
    click(&mut app, &ctx, "Dark");
    app.adapt(&ctx);
    assert_eq!(ctx.theme(), egui::Theme::Dark);
    let page = frame(&mut app, &ctx, vec![]).shapes;
    let filled = |color| {
        page.iter()
            .any(|s| matches!(&s.shape, Shape::Rect(r) if r.fill == color))
    };
    assert!(filled(DARK.sheet) && filled(DARK.chrome) && !filled(LIGHT.sheet));
}

#[test]
fn the_file_dialog_uses_the_colors_of_the_theme() {
    let w = Workspace::new("dialog-colors");
    let mut app = w.app();
    for (theme, c) in [(egui::Theme::Light, &LIGHT), (egui::Theme::Dark, &DARK)] {
        let ctx = test_context();
        ctx.set_theme(theme);
        app.action = Some(Action::Dialog(Picker::Open));
        frame(&mut app, &ctx, vec![]);
        frame(&mut app, &ctx, vec![]);
        let output = frame(&mut app, &ctx, vec![]);
        // The dialog paints its fields on a canvas of its own.
        let canvas = egui::Frame::dark_canvas(&ctx.global_style()).fill;
        let count = |color| {
            let filled = |s: &&egui::epaint::ClippedShape| matches!(&s.shape, Shape::Rect(r) if r.fill == color);
            output.shapes.iter().filter(filled).count()
        };
        assert_eq!(count(canvas), 0, "{theme:?}");
        assert!(count(c.raised) >= 2, "{theme:?}");
        let shown = texts(output);
        assert!(shown.iter().any(|s| s == "Open check"), "{shown:?}");
    }
}

#[test]
fn a_key_arrives_whole_while_a_scheduled_run_comes_and_goes() {
    let w = Workspace::new("key-while-running");
    let ctx = test_context();
    let mut workers = Vec::new();
    for height in (600..=800).step_by(20) {
        let mut app = w.app();
        app.connections.environment.clear();
        app.editor.provider = Provider::Openai;
        app.editor.settings.code = true;
        let size = vec2(1242., height as f32);
        app.navigate(Page::New);
        for _ in 0..3 {
            frame_at(&mut app, &ctx, size, vec![]);
        }
        let output = frame_at(&mut app, &ctx, size, vec![]);
        let field = text_place(&output, "Paste your OpenAI key").unwrap();
        press_at(&mut app, &ctx, size, field.center());
        for (i, letter) in "sk-example".chars().enumerate() {
            match i {
                3 => {
                    let (sender, events) = mpsc::channel();
                    workers.push(sender);
                    app.job = Some(Job {
                        events,
                        cancel: Arc::default(),
                        provider: Provider::Mock,
                        scheduled: true,
                        progress: 1,
                        total: 4,
                        waiting: None,
                        base: None,
                    });
                }
                7 => app.job = None,
                _ => {}
            }
            let typed = Input::Text(letter.to_string());
            frame_at(&mut app, &ctx, size, vec![typed]);
        }
        let key = app.connections.key(Provider::Openai).unwrap().unwrap();
        // A key tells nobody what it is, only whether a text holds it.
        let whole = key.check(&"sk-example").is_err();
        let part = key.check(&"sk-exampl").is_err() || key.check(&"k-example").is_err();
        assert!(whole && !part, "{height} high");
        assert!(!app.editor.consent);
    }
}

#[test]
fn a_number_typed_with_a_separator_is_read_whole() {
    for (typed, plain) in [
        ("4,096", "4096"),
        ("4.096", "4096"),
        (" 32 768 ", "32768"),
        ("1'000'000", "1000000"),
        ("4\u{202f}096", "4096"),
        ("4096", "4096"),
        ("0.5", "0.5"),
        ("4,09", "4,09"),
        ("4,0960", "4,0960"),
        ("1,000.000", "1,000.000"),
        (",096", ",096"),
        ("0,200", "0,200"),
        ("", ""),
    ] {
        assert_eq!(ungrouped(typed), plain, "{typed:?}");
    }
    let w = Workspace::new("grouped-number");
    let mut app = w.app();
    let ctx = test_context();
    app.page = Page::New;
    click(&mut app, &ctx, "Ollama");
    click(&mut app, &ctx, "More options");
    turn_wheel(&mut app, &ctx, WINDOW, -900.);
    click(&mut app, &ctx, "4096");
    // Letter by letter, as a person types.
    for letter in "8,192".chars() {
        frame(&mut app, &ctx, vec![Input::Text(letter.into())]);
    }
    key(&mut app, &ctx, egui::Key::Enter);
    frame(&mut app, &ctx, vec![]);
    assert_eq!(app.editor.max_output, 8192);
    // The start of a text that is no number was chosen by nobody.
    for (typed, wanted) in [
        ("4k", 8192),
        ("12,5", 8192),
        ("40,96", 8192),
        ("2.5", 8192),
        ("inf", 8192),
        ("700", 700),
    ] {
        let shown = app.editor.max_output.to_string();
        click(&mut app, &ctx, &shown);
        for letter in typed.chars() {
            frame(&mut app, &ctx, vec![Input::Text(letter.into())]);
        }
        assert_eq!(app.editor.max_output, wanted, "while typing {typed}");
        key(&mut app, &ctx, egui::Key::Enter);
        frame(&mut app, &ctx, vec![]);
        assert_eq!(app.editor.max_output, wanted, "{typed}");
    }
    // A step with the keyboard counts as chosen, also for what follows it.
    click(&mut app, &ctx, "700");
    key(&mut app, &ctx, egui::Key::ArrowUp);
    let stepped = app.editor.max_output;
    assert!(stepped > 700, "{stepped}");
    frame(&mut app, &ctx, vec![Input::Text("x".into())]);
    key(&mut app, &ctx, egui::Key::Enter);
    frame(&mut app, &ctx, vec![]);
    assert_eq!(app.editor.max_output, stepped);
}

#[test]
fn what_could_be_thousands_is_no_decimal_number_in_any_language() {
    use modelshot_lang::{Language, speak_here};
    let read = |text: &str| typed(text).parse::<f64>().ok();
    for (language, doubtful, plain) in [
        (Language::English, "1,500", "1.125"),
        (Language::Spanish, "1.500", "1,125"),
        (Language::German, "1.500", "1,125"),
        (Language::Portuguese, "1.500", "1,125"),
        (Language::Italian, "1.500", "1,125"),
    ] {
        speak_here(language);
        assert_eq!(read(doubtful), None, "{language:?}");
        assert_eq!(read(plain), Some(1.125), "{language:?}");
        for half in ["0.5", "0,5", " .5"] {
            assert_eq!(read(half), Some(0.5), "{language:?}");
        }
        assert_eq!(read("0.125"), Some(0.125), "{language:?}");
    }
    // French sets thousands apart with a space.
    speak_here(Language::French);
    assert_eq!((read("1.500"), read("1,125")), (Some(1.5), Some(1.125)));
    speak_here(Language::English);
}

#[test]
fn an_interval_takes_the_letter_of_the_day_on_the_screen() {
    use modelshot_lang::{Language, speak_here};
    let days = |text: &str| capture::interval(text).ok().map(|d| d.as_secs() / 86_400);
    for (language, own) in [(Language::French, "7j"), (Language::Italian, "7 g")] {
        assert_eq!(days(own), None);
        speak_here(language);
        assert_eq!((days(own), days("7d")), (Some(7), Some(7)), "{language:?}");
        assert_eq!(capture::interval("30 min").unwrap().as_secs(), 1800);
        speak_here(Language::English);
    }
}

#[test]
fn a_visit_to_other_questions_keeps_the_seed_and_the_extra_tasks() {
    let w = Workspace::new("other-questions");
    let mut app = w.app();
    let ctx = test_context();
    let examples = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let [fixed, several] = ["bbeh-30.modelshot-pack", "dispatch.json"]
        .map(|name| modelshot_engine::load_pack(&examples.join(name)).unwrap());
    assert!(fixed.fixed() && !several.fixed());
    app.navigate(Page::New);
    app.editor.settings.code = true;
    app.editor.settings.writing = true;
    app.editor.seed = "99".into();
    app.editor.use_pack(several.clone());
    click(&mut app, &ctx, "Continue");
    click(&mut app, &ctx, "More options");
    // The sizes say what choosing one of them brings back.
    let page = visible(&mut app, &ctx);
    for questions in ["16 questions", "54 questions", "104 questions"] {
        assert!(page.contains(questions), "{page}");
    }
    app.editor.use_pack(fixed.clone());
    assert_eq!(app.editor.seed, "", "fixed questions use none");
    app.editor.use_pack(several.clone());
    assert_eq!(app.editor.seed, "99");
    app.editor.use_pack(fixed);
    app.editor.use_preset(modelshot_core::bench::Preset::Quick);
    assert_eq!(app.editor.seed, "99");
    assert!(app.editor.settings.code && app.editor.settings.writing);

    // Where the seed is on the page, an empty field is a choice too.
    app.editor.use_pack(several);
    app.editor.seed.clear();
    app.editor.use_preset(modelshot_core::bench::Preset::Quick);
    assert_eq!(app.editor.seed, "");
}

/// Tab until the cursor is on the control with this text, and say where it is.
fn tab_to(app: &mut App, ctx: &Context, title: &str) -> Pos2 {
    let spot = place(app, ctx, title);
    tab_until(app, ctx, spot);
    spot
}

pub fn tab_until(app: &mut App, ctx: &Context, spot: Pos2) {
    for _ in 0..120 {
        if cursor_at(ctx, spot) {
            return;
        }
        key(app, ctx, egui::Key::Tab);
    }
    panic!("no way to {spot:?} with the keyboard");
}

pub fn cursor_at(ctx: &Context, spot: Pos2) -> bool {
    let focused = ctx.memory(|m| m.focused());
    let control = focused.and_then(|id| ctx.read_response(id));
    control.is_some_and(|control| control.interact_rect.contains(spot))
}

#[test]
fn a_dialog_that_opens_again_starts_at_its_first_control() {
    let w = Workspace::new("dialog-again");
    let mut app = w.app();
    let ctx = test_context();
    let mut first = Vec::new();
    for dialog in [Dialog::Profiles, Dialog::About, Dialog::Profiles] {
        // With the mouse, so nothing on the page waits for the cursor.
        app.open_shelf(dialog);
        frame(&mut app, &ctx, vec![]);
        ctx.memory_mut(|m| m.stop_text_input());
        frame(&mut app, &ctx, vec![]);
        key(&mut app, &ctx, egui::Key::Tab);
        frame(&mut app, &ctx, vec![]);
        first.push(ctx.memory(|m| m.focused()).unwrap());
        app.shell.dialog = None;
        frame(&mut app, &ctx, vec![]);
        ctx.memory_mut(|m| m.stop_text_input());
        frame(&mut app, &ctx, vec![]);
    }
    assert!(first.iter().all(|id| *id == first[0]), "{first:?}");
}

#[test]
fn a_choice_with_the_keyboard_closes_its_list_and_returns_to_it() {
    let w = Workspace::new("keyboard-lists");
    let mut app = w.app();
    let ctx = test_context();
    let examples = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let pack = modelshot_engine::load_pack(&examples.join("dispatch.json")).unwrap();
    app.home.add_pack(&pack).unwrap();
    app.navigate(Page::New);
    click(&mut app, &ctx, "Continue");
    click(&mut app, &ctx, "More options");
    let choose = |app: &mut App, list: &str, entry: &str, before: usize| {
        let opener = tab_to(app, &ctx, list);
        choose_with_keys(app, &ctx, entry, before);
        // The next Tab goes on from there and not from the sidebar.
        assert!(cursor_at(&ctx, opener), "{list}");
        assert_eq!(app.page, Page::New);
    };
    // The number of this step is another 2.
    choose(&mut app, "Mixed", "2", 1);
    assert_eq!(app.editor.settings.difficulty, Some(2));
    choose(&mut app, "Other questions…", &pack.name, 0);
    assert!(app.editor.settings.pack.is_some());
}

/// Open the list with the cursor on it, go to an entry and choose it. The
/// same text can stand on the page `before` it.
fn choose_with_keys(app: &mut App, ctx: &Context, entry: &str, before: usize) {
    key(app, ctx, egui::Key::Enter);
    frame(app, ctx, vec![]);
    assert!(egui::Popup::is_any_open(ctx), "{entry}");
    let spot = evidence::places(app, ctx, entry)[before];
    tab_until(app, ctx, spot);
    key(app, ctx, egui::Key::Enter);
    let up = Input::Key {
        key: egui::Key::Enter,
        physical_key: None,
        pressed: false,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    for events in [vec![up], vec![], vec![], vec![]] {
        frame(app, ctx, events);
    }
    assert!(!egui::Popup::is_any_open(ctx), "{entry}");
}

#[test]
fn another_snapshot_to_compare_leaves_the_cursor_on_the_title() {
    let w = Workspace::new("keyboard-pair");
    let mut app = w.app();
    let ctx = test_context();
    let (a, b) = modelshot_engine::simulated(19).unwrap();
    for record in [&a, &b] {
        app.home.save(record, None).unwrap();
    }
    app.perform(Action::Refresh).unwrap();
    // The page without a comparison, and then the lists behind its title.
    app.navigate(Page::Compare);
    statistics(&mut app);
    let title = "All correct → Some incorrect";
    let (first, second) = ("All correct  ·  Quick", "Some incorrect  ·  Quick");
    for (list, entry) in [
        ("Select a saved check", first),
        ("Select a saved check", second),
    ] {
        tab_to(&mut app, &ctx, list);
        choose_with_keys(&mut app, &ctx, entry, 0);
    }
    assert!(app.comparison.is_some());
    let at = place(&mut app, &ctx, title);
    assert!(cursor_at(&ctx, at), "the page before a comparison");
    key(&mut app, &ctx, egui::Key::Enter);
    frame(&mut app, &ctx, vec![]);
    assert!(app.reading.choosing);
    tab_to(&mut app, &ctx, second);
    choose_with_keys(&mut app, &ctx, second, 1);
    assert!(app.comparison.is_some() && !app.reading.choosing);
    let at = place(&mut app, &ctx, title);
    assert!(cursor_at(&ctx, at), "the lists behind the title");

    // Escape closes the lists, wherever the cursor is in them.
    key(&mut app, &ctx, egui::Key::Enter);
    frame(&mut app, &ctx, vec![]);
    assert!(app.reading.choosing);
    tab_to(&mut app, &ctx, second);
    key(&mut app, &ctx, egui::Key::Escape);
    frame(&mut app, &ctx, vec![]);
    assert!(!app.reading.choosing);
    let at = place(&mut app, &ctx, title);
    assert!(cursor_at(&ctx, at), "after Escape");
}

#[test]
fn snapshots_of_the_same_second_are_told_apart_by_their_ids() {
    let w = Workspace::new("same-second");
    let mut app = w.app();
    let ctx = test_context();
    let (a, _) = modelshot_engine::simulated(19).unwrap();
    for record in [&a, &a.regrade().unwrap()] {
        app.home.save(record, None).unwrap();
    }
    app.perform(Action::Refresh).unwrap();
    let ids = [0, 1].map(|i| app.history.entries[i].short().to_owned());
    for (later, named) in [(0, 2), (999, 2), (1_000, 0)] {
        let times = [1_797_637_789_000, 1_797_637_789_000 + later];
        for (entry, ms) in app.history.entries.iter_mut().zip(times) {
            entry.time_ms = ms;
        }
        // The list of a comparison opens, and the one of a schedule is there.
        app.navigate(Page::Compare);
        tab_to(&mut app, &ctx, "Select a saved check");
        key(&mut app, &ctx, egui::Key::Enter);
        let chooser = visible(&mut app, &ctx);
        key(&mut app, &ctx, egui::Key::Escape);
        app.navigate(Page::Schedule);
        for page in [chooser, visible(&mut app, &ctx)] {
            let shown = ids.iter().filter(|id| page.contains(*id)).count();
            assert_eq!(shown, named, "{later} ms: {page}");
        }
    }
}

#[test]
fn a_key_that_is_held_presses_a_button_once() {
    let w = Workspace::new("held-key");
    let mut app = w.app();
    let ctx = test_context();
    let (a, _) = modelshot_engine::simulated(19).unwrap();
    let path = app.home.save(&a, None).unwrap();
    app.perform(Action::Open(path)).unwrap();
    app.page = Page::Inspect;
    statistics(&mut app);
    tab_to(&mut app, &ctx, "Export report");
    let down = || Input::Key {
        key: egui::Key::Enter,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    for repeats in 0..4 {
        frame(&mut app, &ctx, vec![down()]);
        frame(&mut app, &ctx, vec![]);
        assert!(egui::Popup::is_any_open(&ctx), "after {repeats} repeats");
    }
}

#[test]
fn a_number_runs_on_while_the_key_of_its_button_is_held() {
    let w = Workspace::new("held-number");
    let mut app = w.app();
    let ctx = test_context();
    app.navigate(Page::New);
    click(&mut app, &ctx, "Continue");
    click(&mut app, &ctx, "More options");
    let before = app.editor.repeats;
    let label = place(&mut app, &ctx, "Attempts per task");
    let plus = ctx.viewport(|v| {
        let widgets = v.prev_pass.widgets.layers();
        let all = widgets.flat_map(|(_, rects)| rects.iter());
        let near = all.filter(|w| {
            let below = w.rect.center() - label;
            w.sense.senses_click() && (0. ..60.).contains(&below.y) && below.x.abs() < 300.
        });
        let near = near.filter(|w| (w.rect.width() - 22.).abs() < 3.);
        near.max_by(|a, b| a.rect.right().total_cmp(&b.rect.right()))
            .map(|w| w.rect.center())
    });
    tab_until(&mut app, &ctx, plus.expect("a plus button"));
    let down = || Input::Key {
        key: egui::Key::Space,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![down()]);
    }
    assert_eq!(app.editor.repeats, before + 3);

    // At the last value the button keeps the cursor. Tab goes on from there,
    // and not from the start of the window.
    for _ in 0..12 {
        frame(&mut app, &ctx, vec![down()]);
    }
    assert_eq!(app.editor.repeats, 10);
    assert!(cursor_at(&ctx, plus.unwrap()));
    key(&mut app, &ctx, egui::Key::Tab);
    frame(&mut app, &ctx, vec![]);
    assert!(ctx.text_edit_focused(), "the seed comes next");
    // Enter ends the typing, and Tab still goes on to the next control.
    frame(&mut app, &ctx, vec![Input::Text("7".into())]);
    let seed = ctx.memory(|m| m.focused()).unwrap();
    key(&mut app, &ctx, egui::Key::Enter);
    frame(&mut app, &ctx, vec![]);
    assert!(app.editor.seed == "7" && ctx.memory(|m| m.focused()).is_none());
    key(&mut app, &ctx, egui::Key::Tab);
    frame(&mut app, &ctx, vec![]);
    let next = ctx.memory(|m| m.focused()).unwrap();
    let top = |id| ctx.read_response(id).unwrap().rect.top();
    assert!(next != seed && top(next) >= top(seed) - 1.);

    // The field of a number passes the cursor on too, and what is typed next
    // does not end up in it.
    let field = plus.unwrap() - vec2(36., 0.);
    press_at(&mut app, &ctx, WINDOW, field);
    frame(&mut app, &ctx, vec![]);
    let number = ctx.memory(|m| m.focused()).unwrap();
    assert!(ctx.text_edit_focused());
    frame(&mut app, &ctx, vec![Input::Text("4".into())]);
    key(&mut app, &ctx, egui::Key::Enter);
    frame(&mut app, &ctx, vec![]);
    assert!(app.editor.repeats == 4 && ctx.memory(|m| m.focused()).is_none());
    key(&mut app, &ctx, egui::Key::Tab);
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![]);
    }
    let next = ctx.memory(|m| m.focused()).unwrap();
    let minus = ctx.read_response(next).unwrap().rect.center();
    assert!(next != number, "its minus button comes next");
    assert!(minus.x < field.x && (minus.y - field.y).abs() < 4.);
}

#[test]
fn a_name_longer_than_its_field_is_told_whole() {
    let w = Workspace::new("whole-name");
    let mut app = w.app();
    let ctx = test_context();
    app.navigate(Page::New);
    let long = "a-model-with-a-name-that-goes-on-".repeat(4) + "end";
    for (provider, name) in [
        (Provider::Ollama, long.as_str()),
        (Provider::Manual, long.as_str()),
        (Provider::Manual, "short-name"),
    ] {
        (app.editor.provider, app.editor.name) = (provider, name.into());
        frame(&mut app, &ctx, vec![]);
        let field = text_place(&frame(&mut app, &ctx, vec![]), name).unwrap();
        let on = field.left_center() + vec2(30., 0.);
        frame(&mut app, &ctx, vec![Input::PointerMoved(on)]);
        for time in 1..5 {
            let time = Some(ctx.input(|i| i.time) + f64::from(time));
            frame_when(&mut app, &ctx, WINDOW, time, vec![]);
        }
        let shown = texts(frame(&mut app, &ctx, vec![]));
        let times = shown.iter().filter(|text| *text == name).count();
        assert_eq!(times, if name.len() > 40 { 2 } else { 1 }, "{provider:?}");
        frame(&mut app, &ctx, vec![Input::PointerGone]);
    }
}

#[test]
fn a_long_list_follows_the_keyboard() {
    let w = Workspace::new("long-own-list");
    let mut app = w.app();
    let ctx = test_context();
    let examples = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let pack = modelshot_engine::load_pack(&examples.join("dispatch.json")).unwrap();
    for n in 0..14 {
        let mut pack = pack.clone();
        pack.name = format!("own-{n:02}");
        app.home.add_pack(&pack).unwrap();
    }
    app.navigate(Page::New);
    click(&mut app, &ctx, "Continue");
    tab_to(&mut app, &ctx, "Other questions…");
    key(&mut app, &ctx, egui::Key::Enter);
    frame(&mut app, &ctx, vec![]);
    // The newest one comes first.
    assert!(text_place(&frame(&mut app, &ctx, vec![]), "own-00").is_none());
    let mut reached = false;
    for _ in 0..16 {
        key(&mut app, &ctx, egui::Key::Tab);
        // The list glides to its entry.
        for _ in 0..30 {
            frame(&mut app, &ctx, vec![]);
        }
        let spot = text_place(&frame(&mut app, &ctx, vec![]), "own-00");
        reached |= spot.is_some_and(|rect| cursor_at(&ctx, rect.center()));
    }
    assert!(reached, "the last entry was never in view with the cursor");
}

#[test]
fn many_digits_stay_inside_the_field_of_a_number() {
    let w = Workspace::new("many-digits");
    let mut app = w.app();
    let ctx = test_context();
    app.navigate(Page::New);
    click(&mut app, &ctx, "Continue");
    click(&mut app, &ctx, "More options");
    let label = place(&mut app, &ctx, "Attempts per task");
    press_at(&mut app, &ctx, WINDOW, label + vec2(0., 30.));
    frame(&mut app, &ctx, vec![]);
    assert!(ctx.text_edit_focused());
    let digits = "123456789012345678";
    frame(&mut app, &ctx, vec![Input::Text(digits.into())]);
    frame(&mut app, &ctx, vec![]);
    let output = frame(&mut app, &ctx, vec![]);
    let typed = output.shapes.iter().find_map(|s| match &s.shape {
        Shape::Text(t) if t.galley.text().contains(digits) => {
            Some(t.visual_bounding_rect().intersect(s.clip_rect))
        }
        _ => None,
    });
    // The field is 160 wide at most, and has a button at each end.
    let typed = typed.expect("the digits");
    assert!(typed.width() < 120., "{typed:?}");
}
