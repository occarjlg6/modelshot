//! Finding and reading answers: the map, the list beside the evidence, the
//! keyboard, the jump list and the words used for what is missing.
use super::*;
use egui::{Id, Key};
use modelshot_core::bench::{Plan, Preset, Rubric, Settings};
use modelshot_engine::draft;
use modelshot_lang::{Language, speak_here};
use results::Tab;

fn selected(app: &App) -> &str {
    app.reading.selected.as_ref().map_or("", |(id, _)| id)
}

fn mock(plan: Plan, model: &str) -> Record {
    let capture = Capture {
        model: Model::new(Provider::Mock, model.into()),
        plan,
        parent_id: None,
        answers: None,
    };
    capture.run(Permissions::default(), |_, _, _| {}).unwrap()
}

#[test]
fn the_answer_map_opens_the_answer_behind_a_sign() {
    let w = Workspace::new("map");
    let mut app = w.app();
    let ctx = test_context();
    built_in_pair(&mut app);
    let output = frame(&mut app, &ctx, vec![]);
    // With the pointer, on the second solid sign.
    let changed: Vec<Rect> = output
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            Shape::Rect(r) if r.fill == LIGHT.bad_mark && r.rect.width() > 18. => Some(r.rect),
            _ => None,
        })
        .collect();
    assert_eq!(changed.len(), 2, "{changed:?}");
    press_at(&mut app, &ctx, WINDOW, changed[1].center());
    assert_eq!(
        (app.reading.tab, selected(&app)),
        (Tab::Answers, "replay-003")
    );

    // With the keyboard, starting on the first change.
    key(&mut app, &ctx, Key::Num2);
    assert_eq!(app.reading.tab, Tab::Statistics);
    let view = app.view().unwrap();
    let map = Id::unique(("answer-map", &view.key));
    ctx.memory_mut(|m| m.request_focus(map));
    frame(&mut app, &ctx, vec![]);
    key(&mut app, &ctx, Key::Enter);
    assert_eq!(
        (app.reading.tab, selected(&app)),
        (Tab::Answers, "replay-001")
    );

    // A Fresh answer has no counterpart, so it opens on its own.
    key(&mut app, &ctx, Key::Num2);
    ctx.memory_mut(|m| m.request_focus(map));
    frame(&mut app, &ctx, vec![]);
    key(&mut app, &ctx, Key::ArrowRight);
    key(&mut app, &ctx, Key::Enter);
    assert_eq!(app.page, Page::Inspect);
    assert!(selected(&app).starts_with("fresh-"), "{}", selected(&app));
}

#[test]
fn a_built_in_size_has_its_name_in_every_language_and_width() {
    let w = Workspace::new("size-name");
    let mut app = w.app();
    let ctx = test_context();
    let settings = Settings {
        preset: Preset::Thorough,
        ..Default::default()
    };
    let record = mock(Plan::new(settings, 3, 1).unwrap(), "perfect");
    app.home.save(&record, None).unwrap();
    app.history = app.home.history(false).unwrap();
    app.page = Page::Snapshots;
    for language in Language::ALL {
        app.interface.language = Some(language.code().into());
        speak_here(language);
        let name = t!("Thorough");
        for width in [774., 900., 1160.] {
            let size = vec2(width, 600.);
            frame_at(&mut app, &ctx, size, vec![]);
            let shown = texts(frame_at(&mut app, &ctx, size, vec![])).join("\n");
            let begins = shown.lines().any(|line| {
                let (first, _) = line.split_once("  ·  ").unwrap_or_default();
                let first = first.trim_end_matches('…');
                first.chars().count() > 4 && name.starts_with(first)
            });
            assert!(begins, "{name} at {width}: {shown}");
        }
    }
}

#[test]
fn five_hundred_signs_stay_in_view_under_the_keyboard_in_the_smallest_window() {
    let w = Workspace::new("many-signs");
    let mut app = w.app();
    let ctx = test_context();
    let settings = Settings {
        preset: Preset::Thorough,
        ..Default::default()
    };
    let record = mock(Plan::new(settings, 3, 5).unwrap(), "perfect");
    let path = app.home.save(&record, None).unwrap();
    app.perform(Action::Open(path)).unwrap();
    statistics(&mut app);
    let small = vec2(880., 600.);
    frame_at(&mut app, &ctx, small, vec![]);
    let view = app.view().unwrap();
    assert_eq!(view.rows.len(), 500);
    ctx.memory_mut(|m| m.request_focus(Id::unique(("answer-map", &view.key))));
    // The page scrolls to the map once, and then stays where it is.
    frame_at(&mut app, &ctx, small, vec![]);
    frame_at(&mut app, &ctx, small, vec![]);
    for _ in 0..30 {
        let down = Input::Key {
            key: Key::ArrowDown,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        frame_at(&mut app, &ctx, small, vec![down]);
        let output = frame_at(&mut app, &ctx, small, vec![]);
        let ring = output.shapes.iter().find_map(|s| match &s.shape {
            Shape::Rect(r) if r.stroke.width == 2. && r.rect.width() < 40. => {
                Some((r.rect, s.clip_rect))
            }
            _ => None,
        });
        let (ring, clip) = ring.expect("the sign with the focus is not drawn");
        assert!(clip.contains_rect(ring), "{ring:?} in {clip:?}");
    }
}

#[test]
fn the_list_and_the_tabs_follow_the_keyboard_unless_someone_is_typing() {
    let w = Workspace::new("keys");
    let mut app = w.app();
    let ctx = test_context();
    built_in_pair(&mut app);
    app.reading
        .open(Some(modelshot_engine::view::Filter::All), None);
    visible(&mut app, &ctx);
    for (pressed, expected) in [
        (Key::ArrowDown, "replay-002"),
        (Key::J, "replay-003"),
        (Key::K, "replay-002"),
        (Key::ArrowUp, "replay-001"),
        (Key::ArrowUp, "replay-001"),
    ] {
        key(&mut app, &ctx, pressed);
        assert_eq!(selected(&app), expected);
    }

    // Letters and digits belong to the search field while it has the focus.
    click(&mut app, &ctx, "Search answers");
    assert!(ctx.text_edit_focused());
    for pressed in [Key::J, Key::Num1, Key::Num4] {
        key(&mut app, &ctx, pressed);
        assert_eq!(
            (app.reading.tab, selected(&app)),
            (Tab::Answers, "replay-001")
        );
    }
    frame(&mut app, &ctx, vec![Input::Text("precedence".into())]);
    assert_eq!(listed(&mut app, &ctx), ["replay-003"]);
    assert_eq!(selected(&app), "replay-003");
    app.filter = "nothing like this".into();
    assert!(visible(&mut app, &ctx).contains("No matching answers"));
    app.filter.clear();

    key(&mut app, &ctx, Key::Escape);
    for (pressed, tab) in [
        (Key::Num1, Tab::Result),
        (Key::Num2, Tab::Statistics),
        (Key::Num4, Tab::Details),
        (Key::Num3, Tab::Answers),
    ] {
        key(&mut app, &ctx, pressed);
        assert_eq!(app.reading.tab, tab);
    }
}

#[test]
fn the_list_can_be_widened_from_the_keyboard_without_moving_the_selection() {
    let w = Workspace::new("divide");
    let mut app = w.app();
    let ctx = test_context();
    app.perform(Action::Demo).unwrap();
    app.reading
        .open(Some(modelshot_engine::view::Filter::All), None);
    let handle = Id::unique("answer-divide");
    let edge = |app: &mut App| {
        visible(app, &ctx);
        ctx.viewport(|v| v.prev_pass.widgets.get(handle).unwrap().rect.center().x)
    };
    let first = edge(&mut app);
    ctx.memory_mut(|m| m.request_focus(handle));
    frame(&mut app, &ctx, vec![]);
    key(&mut app, &ctx, Key::ArrowRight);
    key(&mut app, &ctx, Key::ArrowRight);
    assert_eq!(edge(&mut app), first + 32.);
    for _ in 0..40 {
        key(&mut app, &ctx, Key::ArrowLeft);
    }
    let narrow = edge(&mut app);
    assert!(narrow < first && narrow > 210., "{narrow}");
    assert!(ctx.memory(|m| m.has_focus(handle)));
    assert_eq!(selected(&app), "replay-001");
}

#[test]
fn a_page_follows_the_keyboard_and_then_leaves_the_wheel_alone() {
    let w = Workspace::new("follow");
    let mut app = w.app();
    let ctx = test_context();
    app.navigate(Page::Library);
    click(&mut app, &ctx, "BIG-Bench Extra Hard");
    let place = || {
        let id = ctx.memory(|m| m.focused())?;
        ctx.viewport(|v| Some((id, v.prev_pass.widgets.get(id)?.rect)))
    };
    // Tab goes past the last row in view, and the page goes with it.
    let mut lowest = None;
    for _ in 0..40 {
        key(&mut app, &ctx, Key::Tab);
        visible(&mut app, &ctx);
        lowest = place();
        assert!(lowest.is_none_or(|(_, rect)| rect.bottom() < WINDOW.y));
    }
    let (id, before) = lowest.unwrap();
    turn_wheel(&mut app, &ctx, WINDOW, 300.);
    let (still, after) = place().unwrap();
    assert_eq!(id, still);
    assert!(after.top() > before.top() + 100., "{before:?} {after:?}");
}

#[test]
fn the_jump_list_goes_places_and_never_captures_or_authorizes() {
    let w = Workspace::new("jump");
    let mut app = w.app();
    let ctx = test_context();
    let (a, _) = modelshot_engine::simulated(33).unwrap();
    app.home.save(&a, None).unwrap();
    app.perform(Action::Refresh).unwrap();
    app.editor.provider = Provider::Openai;
    app.editor.name = "offline-fixture".into();
    let jump = |app: &mut App, query: &str| {
        shortcut(app, &ctx, Key::K);
        assert!(app.shell.jump.is_some());
        frame(app, &ctx, vec![Input::Text(query.into())]);
        let shown = visible(app, &ctx);
        key(app, &ctx, Key::Enter);
        shown
    };
    for (query, page) in [
        ("sched", Page::Schedule),
        ("bench", Page::Library),
        ("compare", Page::Compare),
        ("new snap", Page::New),
        ("snapshots", Page::Snapshots),
    ] {
        jump(&mut app, query);
        assert_eq!(
            (app.page, app.shell.jump.is_none()),
            (page, true),
            "{query}"
        );
    }
    jump(&mut app, "all correct");
    assert_eq!(app.page, Page::Inspect);
    assert_eq!(app.current.as_ref().unwrap().entry.id, a.id());
    jump(&mut app, "settings");
    assert_eq!(app.page, Page::Settings);
    jump(&mut app, "dark");
    app.adapt(&ctx);
    assert_eq!(ctx.theme(), egui::Theme::Dark);
    // Words of an option lead to the option. Nothing starts.
    let shown = jump(&mut app, "start schedule");
    assert!(shown.contains("First check"), "{shown}");
    assert_eq!(app.page, Page::Schedule);
    assert!(app.job.is_none() && app.timer.is_none());
    for query in ["pay", "authorize", "delete"] {
        let shown = jump(&mut app, query);
        // At most the manual says something about it.
        let (_, found) = shown.split_once(&format!("{query}\n")).unwrap();
        assert!(
            found == "Nothing matches." || found.starts_with("In the manual\n"),
            "{query}: {shown}"
        );
        app.shell.book.close();
        key(&mut app, &ctx, Key::Escape);
        assert!(app.shell.jump.is_none());
    }
    jump(&mut app, "interpreting score");
    assert_eq!(app.page, Page::Schedule);
    let place = app.shell.book.place;
    let read = modelshot_guide::manual().section(place).unwrap();
    assert!(app.shell.book.is_open() && read.title == "Interpreting score changes");
    app.shell.book.close();
    let shown = {
        shortcut(&mut app, &ctx, Key::K);
        frame(&mut app, &ctx, vec![Input::Text("import benchmark".into())]);
        visible(&mut app, &ctx)
    };
    key(&mut app, &ctx, Key::Escape);
    assert!(shown.contains("Import question set…"), "{shown}");
    // Whatever the Tools menu offers is found here under the same name.
    let offered = [
        "Open a check file…",
        "Take the tour",
        "Run offline example",
        "Rebuild index",
        "Keyboard shortcuts",
        "About Modelshot",
    ];
    app.navigate(Page::Library);
    let page = visible(&mut app, &ctx);
    click(&mut app, &ctx, "Tools");
    let menu = visible(&mut app, &ctx);
    key(&mut app, &ctx, Key::Escape);
    for name in offered {
        assert!(menu.contains(name) && !page.contains(name), "{name}");
        shortcut(&mut app, &ctx, Key::K);
        frame(&mut app, &ctx, vec![Input::Text(name.into())]);
        // Once in the search field and once in the list below it, before
        // what the manual says about it.
        let shown = visible(&mut app, &ctx);
        let found = shown.split("In the manual").next().unwrap();
        assert_eq!(found.matches(name).count(), 2, "{name}: {shown}");
        key(&mut app, &ctx, Key::Escape);
    }
    assert!(app.job.is_none() && app.timer.is_none());
    assert!(!app.editor.consent && !app.editor.execute);
}

#[test]
fn one_answer_is_not_written_as_many() {
    let w = Workspace::new("one-answer");
    let mut app = w.app();
    let ctx = test_context();
    let pack = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/dispatch.json");
    app.picked(Picker::SelectPack, pack).unwrap();
    app.editor.name = "answer sheet".into();
    app.editor.provider = Provider::Manual;
    let path = app.home.exports().unwrap().join("answers.json");
    app.picked(Picker::Prepare, path.clone()).unwrap();
    let mut sheet: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    sheet["responses"][0]["answer"] = serde_json::Value::String("{}".into());
    fs::write(&path, serde_json::to_vec(&sheet).unwrap()).unwrap();
    app.picked(Picker::Import, path).unwrap();
    let limit = Instant::now() + Duration::from_secs(10);
    while app.job.is_some() && Instant::now() < limit {
        app.poll(&ctx).unwrap();
        std::thread::yield_now();
    }
    statistics(&mut app);
    let overview = visible(&mut app, &ctx);
    for text in ["The only graded answer is wrong", "1 of 2 has no grade."] {
        assert!(overview.contains(text), "missing {text:?} in {overview}");
    }
}

#[test]
fn missing_answers_are_explained_and_never_called_wrong() {
    let w = Workspace::new("missing");
    let mut app = w.app();
    let ctx = test_context();
    let plan = Plan::new(Settings::default(), 13, 1).unwrap();
    let path = app.home.save(&mock(plan, "flaky"), None).unwrap();
    app.perform(Action::Open(path)).unwrap();
    statistics(&mut app);
    let overview = visible(&mut app, &ctx);
    for text in [
        "All 8 graded answers are right",
        "4 of 12 have no grade. Scores exclude missing and ungraded answers.",
        "Partial",
    ] {
        assert!(overview.contains(text), "missing {text:?} in {overview}");
    }
    click(&mut app, &ctx, "View 4 ungraded answers");
    let answer = visible(&mut app, &ctx);
    assert!(
        answer.contains("Left out of the score. A missing answer does not count as wrong."),
        "{answer}"
    );
    assert!(answer.contains("No response") && answer.contains("No grade"));
    assert!(
        !answer.contains("Wrong") && !answer.contains("0.0%"),
        "{answer}"
    );
}

#[test]
fn long_evidence_says_how_much_there_is_to_open() {
    let ctx = test_context();
    for (text, offer) in [
        ("a line\n".repeat(40), "Show all 40 lines"),
        // One paragraph without a break is as long and has a single line.
        ("some words ".repeat(400), "Show the whole text"),
    ] {
        let mut output = ctx.run_ui(RawInput::default(), |ui| {
            reader::code(ui, Id::unique("long"), &text, None);
        });
        output.textures_delta.clear();
        let shown = texts(output);
        assert!(shown.iter().any(|s| s == offer), "{offer:?} in {shown:?}");
    }
}

#[test]
fn snapshots_that_cannot_be_paired_name_what_differs() {
    let w = Workspace::new("mismatch");
    let mut app = w.app();
    let ctx = test_context();
    let (a, _) = modelshot_engine::simulated(8).unwrap();
    let settings = Settings {
        preset: Preset::Standard,
        ..Default::default()
    };
    let other = mock(Plan::new(settings, 8, 1).unwrap(), "perfect");
    let first = app.home.save(&a, None).unwrap();
    app.perform(Action::Pin(first)).unwrap();
    let second = app.home.save(&other, None).unwrap();
    app.perform(Action::CompareWith(second)).unwrap();
    assert!(app.comparison.is_none());
    let shown = visible(&mut app, &ctx);
    for text in [
        "These checks cannot be paired",
        "Quick, 12 questions",
        "Standard, 50 questions",
        "Differs",
        "Same",
    ] {
        assert!(shown.contains(text), "missing {text:?} in {shown}");
    }
}

#[test]
fn a_comparison_names_the_rules_of_two_versions() {
    let w = Workspace::new("mismatch-rules");
    let mut app = w.app();
    let ctx = test_context();
    let mut pack = modelshot_engine::library::example().unwrap();
    let mut files = Vec::new();
    for rubric in [Rubric::BbehV1, Rubric::ShortV1] {
        for family in &mut pack.families {
            family.rubric = rubric.clone();
        }
        pack.seal().unwrap();
        let settings = Settings {
            pack: Some(pack.clone()),
            ..Default::default()
        };
        let record = mock(Plan::new(settings, 8, 1).unwrap(), "perfect");
        files.push(app.home.save(&record, None).unwrap());
    }
    let second = files.pop().unwrap();
    app.perform(Action::Pin(files.pop().unwrap())).unwrap();
    app.perform(Action::CompareWith(second)).unwrap();
    let shown = visible(&mut app, &ctx);
    for rule in ["Short answer (BBEH v1)", "Short answer"] {
        let text = format!("criteria/1 · {rule}\n");
        assert!(shown.contains(&text), "missing {text:?} in {shown}");
    }
}

#[test]
fn a_search_without_results_offers_the_way_back() {
    let w = Workspace::new("empty-search");
    let mut app = w.app();
    let ctx = test_context();
    let plan = Plan::new(Settings::default(), 14, 1).unwrap();
    let path = app.home.save(&mock(plan, "perfect"), None).unwrap();
    app.perform(Action::Refresh).unwrap();
    app.navigate(Page::Snapshots);
    app.search = "no such model".into();
    assert!(visible(&mut app, &ctx).contains("No matching checks"));
    click(&mut app, &ctx, "Clear search");
    assert!(app.search.is_empty());
    assert!(!visible(&mut app, &ctx).contains("No matching checks"));

    app.picked(Picker::Open, path).unwrap();
    app.reading
        .open(Some(modelshot_engine::view::Filter::All), None);
    app.filter = "no such question".into();
    assert!(visible(&mut app, &ctx).contains("No matching answers"));
    click(&mut app, &ctx, "Clear search");
    assert!(app.filter.is_empty());
    assert!(visible(&mut app, &ctx).contains("Model response"));
}

#[test]
fn a_baseline_kept_elsewhere_is_not_mistaken_for_a_saved_snapshot() {
    let w = Workspace::new("elsewhere");
    let mut app = w.app();
    let ctx = test_context();
    let plan = Plan::new(Settings::default(), 13, 1).unwrap();
    let path = app.home.save(&mock(plan, "perfect"), None).unwrap();
    app.perform(Action::Refresh).unwrap();
    // The example has a folder of its own, so the list does not count it. Its
    // baseline stays only for a person who chooses it.
    app.perform(Action::Demo).unwrap();
    let example = app.baseline.as_ref().unwrap().entry.path.clone();
    app.perform(Action::Pin(example)).unwrap();
    app.navigate(Page::Snapshots);
    visible(&mut app, &ctx);
    let shown = visible(&mut app, &ctx);
    for text in [
        "1 saved on this computer",
        "Later checks are compared with this one, from another folder",
    ] {
        assert!(shown.contains(text), "missing {text:?} in {shown}");
    }
    app.perform(Action::Pin(path)).unwrap();
    app.navigate(Page::Snapshots);
    let shown = visible(&mut app, &ctx);
    let heading = "Later checks are compared with this one";
    assert!(shown.lines().any(|line| line == heading), "{shown}");
}

#[test]
fn a_point_of_the_score_history_shows_both_scores_and_opens_its_run() {
    let w = Workspace::new("history-chart");
    let store = w.app().home;
    let first = mock(Plan::new(Settings::default(), 3, 1).unwrap(), "perfect");
    store.save(&first, None).unwrap();
    for seed in [2, 4] {
        let plan = first.run().plan.recheck(seed).unwrap();
        store.save(&mock(plan, "perfect"), None).unwrap();
    }
    let mut app = w.app();
    app.navigate(Page::Snapshots);
    let ctx = test_context();
    ctx.all_styles_mut(|s| {
        s.interaction.tooltip_delay = 0.;
        s.interaction.show_tooltips_only_when_still = false;
    });
    assert!(visible(&mut app, &ctx).contains("3 comparable checks"));
    let output = frame(&mut app, &ctx, vec![]);
    let text = |wanted: &str| {
        let found = output.shapes.iter().find_map(|s| match &s.shape {
            Shape::Text(t) if t.galley.text() == wanted => Some(t.visual_bounding_rect()),
            _ => None,
        });
        found.unwrap_or_else(|| panic!("no {wanted:?}"))
    };
    let circles: Vec<(Pos2, f32, bool)> = output
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            Shape::Circle(dot) => Some((dot.center, dot.radius, dot.stroke.width > 0.)),
            _ => None,
        })
        .collect();
    // The second of three points sits halfway between the first and the last.
    let level = text("100%").center().y;
    let columns = circles
        .iter()
        .filter(|(center, ..)| (center.y - level).abs() < 1.)
        .map(|(center, ..)| center.x);
    let ends = columns.clone().fold(f32::MAX, f32::min) + columns.fold(0., f32::max);
    let point = Pos2::new(ends / 2., level);
    // Replay and Fresh are equal here. The ring has to go around the dot.
    let widest = |hollow: bool| {
        circles
            .iter()
            .filter(|(center, _, ring)| *ring == hollow && center.distance(point) < 1.)
            .fold(0., |widest: f32, (_, radius, _)| widest.max(*radius))
    };
    assert!(widest(true) > widest(false));

    let second = app.history.entries[1].clone();
    frame(&mut app, &ctx, vec![Input::PointerMoved(point)]);
    let shown = visible(&mut app, &ctx);
    let tip = format!("{}  ·  Click to open", when(second.time_ms));
    assert!(shown.contains(&tip), "no {tip:?} in {shown}");
    press_at(&mut app, &ctx, WINDOW, point);
    assert_eq!(app.page, Page::Inspect);
    assert_eq!(app.current.as_ref().unwrap().entry.id, second.id);
}

#[test]
fn first_version_snapshots_stay_readable() {
    let w = Workspace::new("first-version");
    let mut app = w.app();
    let ctx = test_context();
    let (_, record) = modelshot_core::demo(5).unwrap();
    let path = w.0.join("first-version.json");
    record.save(&path).unwrap();
    app.perform(Action::Open(path)).unwrap();
    let shown = visible(&mut app, &ctx);
    for text in [
        "1 of 3 answers is right",
        "Written by the first version of Modelshot.",
        "Question",
        "Expected answer",
        "Model response",
        "Export report",
    ] {
        assert!(shown.contains(text), "missing {text:?} in {shown}");
    }
    assert!(!shown.contains("Repeated check"), "{shown}");
}

/// Answers by hand to a benchmark with this content.
fn answered(app: &mut App, ctx: &Context, content: draft::Content, answers: &[&str]) {
    app.write_benchmark();
    click(app, ctx, "Written answers");
    app.library.draft.as_mut().unwrap().content = content;
    click(app, ctx, "Save question set");
    click(app, ctx, "Use in a new check");
    app.editor.repeats = 1;
    let plan = app.editor.plan(None).unwrap().0;
    assert_eq!(plan.requests(), answers.len());
    let capture = Capture {
        model: Model::new(Provider::Manual, "by hand".into()),
        plan,
        parent_id: None,
        answers: Some(answers.iter().map(|a| Some((*a).to_owned())).collect()),
    };
    let record = capture.run(Permissions::default(), |_, _, _| {}).unwrap();
    let path = app.home.save(&record, None).unwrap();
    app.perform(Action::Open(path)).unwrap();
    app.page = Page::Inspect;
}

#[test]
fn a_judgment_comes_before_the_answers_that_lost_points() {
    let w = Workspace::new("judge-first");
    let mut app = w.app();
    let ctx = test_context();
    let mut draft = draft::Draft::new(draft::Grading::Final);
    let first = &mut draft.content.questions[0];
    first.versions[0].prompt = "Capital of France?".into();
    first.versions[0].reference = "Paris".into();
    let second = draft.add(draft::Grading::Written);
    second.versions[0].prompt = "Explain the tides.".into();
    second.criteria = vec!["Names the moon".into()];
    draft.content.name = "Mixed".into();
    answered(
        &mut app,
        &ctx,
        draft.content.clone(),
        &["The answer is: Rome", "The moon pulls the sea."],
    );
    statistics(&mut app);
    let page = visible(&mut app, &ctx);
    assert!(page.contains("The only graded answer is wrong"), "{page}");
    let sentence = "1 answer waits for your judgment. Scores leave it out until then.";
    assert!(page.contains(sentence), "{page}");
    click(&mut app, &ctx, "Judge 1 answer");
    let page = visible(&mut app, &ctx);
    assert!(page.contains("Judge this answer"), "{page}");
    assert!(page.contains("The moon pulls the sea."), "{page}");
}

#[test]
fn answers_that_wait_for_a_person_are_offered_to_be_judged() {
    let w = Workspace::new("to-judge");
    let mut app = w.app();
    let ctx = test_context();
    app.write_benchmark();
    click(&mut app, &ctx, "Written answers");
    let content = &mut app.library.draft.as_mut().unwrap().content;
    content.name = "Essays".into();
    content.questions[0].versions[0].prompt = "Explain the tides.".into();
    content.questions[0].criteria = vec!["Names the moon".into()];
    click(&mut app, &ctx, "Save question set");
    click(&mut app, &ctx, "Use in a new check");
    let plan = app.editor.plan(None).unwrap().0;
    let count = plan.requests();
    let capture = Capture {
        model: Model::new(Provider::Manual, "by hand".into()),
        plan,
        parent_id: None,
        answers: Some(vec![Some("The moon pulls the sea.".into()); count]),
    };
    let record = capture.run(Permissions::default(), |_, _, _| {}).unwrap();
    let path = app.home.save(&record, None).unwrap();
    app.perform(Action::Open(path)).unwrap();
    app.page = Page::Inspect;
    let page = visible(&mut app, &ctx);
    assert!(page.contains("waits for your judgment") || page.contains("wait for your judgment"));
    let next = if count == 1 {
        "Judge 1 answer".into()
    } else {
        format!("Judge {count} answers")
    };
    click(&mut app, &ctx, &next);
    assert_eq!(app.reading.tab, Tab::Answers);
    assert!(visible(&mut app, &ctx).contains("To judge"));
    click(&mut app, &ctx, "Judge this answer");
    let form = visible(&mut app, &ctx);
    assert!(form.contains("Names the moon"), "{form}");
    // Nobody has judged anything yet.
    let review = app.review.as_ref().unwrap();
    assert!(review.marks.iter().all(|m| m.pass.is_none()));
}

#[test]
fn a_report_opened_as_a_snapshot_is_not_called_invalid_json() {
    let w = Workspace::new("report-as-snapshot");
    let mut app = w.app();
    let path = w.0.join("report.json");
    fs::write(&path, r#"{"kind": "report", "scores": [1, 2]}"#).unwrap();
    let error = app.perform(Action::Open(path)).unwrap_err().to_string();
    let wanted =
        "Could not open report.json. The file is not a check of Modelshot, or it is damaged.";
    assert_eq!(error, wanted);
}
