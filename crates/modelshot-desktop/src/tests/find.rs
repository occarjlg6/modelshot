//! The search: that it reaches every setting, shows what it found and stops
//! pointing at it after a second.
use super::layout::{contrast, inks};
use super::*;
use crate::find::{At, FADE, HOLD, PLACES};
use egui::{Key, Theme};
use modelshot_core::bench::{Plan, Settings};
use modelshot_engine::saved::{Profile, SavedModel};
use modelshot_engine::search::Needle;

/// One frame at an exact time.
fn at(app: &mut App, ctx: &Context, time: f64) -> egui::FullOutput {
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, WINDOW)),
        time: Some(time),
        ..Default::default()
    };
    let mut result = ctx.run_ui(input, |ui| {
        app.tick(ui.ctx());
        app.frame(ui);
    });
    result.textures_delta.clear();
    result
}

/// The highlighted area that is in view, and the texts in it.
fn pointed(output: &egui::FullOutput, c: &Palette) -> Option<(Rect, Vec<String>)> {
    let window = Rect::from_min_size(Pos2::ZERO, WINDOW);
    let area = output.shapes.iter().find_map(|s| match &s.shape {
        Shape::Rect(r) if r.fill == c.found => {
            let view = s.clip_rect.intersect(window);
            view.contains_rect(r.rect.shrink(6.)).then_some(r.rect)
        }
        _ => None,
    })?;
    let texts = output.shapes.iter().filter_map(|s| match &s.shape {
        Shape::Text(t) if area.contains(t.visual_bounding_rect().center()) => {
            Some(t.galley.text().to_owned())
        }
        _ => None,
    });
    Some((area, texts.collect()))
}

/// The words with a highlight of their own, inside recorded text.
fn marked(output: &egui::FullOutput, color: Color32) -> Vec<String> {
    let mut found = Vec::new();
    for s in &output.shapes {
        let Shape::Text(t) = &s.shape else { continue };
        for section in &t.galley.job.sections {
            if section.format.background == color {
                let range = section.byte_range.start.0..section.byte_range.end.0;
                found.push(t.galley.text()[range].to_owned());
            }
        }
    }
    found
}

fn search(app: &mut App, ctx: &Context, query: &str) -> String {
    shortcut(app, ctx, Key::F);
    frame(app, ctx, vec![Input::Text(query.into())]);
    visible(app, ctx)
}

#[test]
fn text_is_found_without_regard_to_case_line_or_language() {
    let find = |query: &str, text: &str| -> Vec<String> {
        let found = Needle::new(query).unwrap().find(text);
        found.into_iter().map(|r| text[r].to_owned()).collect()
    };
    assert_eq!(find("seed", "Seed, SEEDS and proceed"), ["Seed", "SEED"]);
    // A phrase wins over its words, and a new line is a space.
    assert_eq!(
        find("the sum", "The sum. the\nsum. sum"),
        ["The sum", "the\nsum"]
    );
    assert_eq!(find("sum the", "The sum"), ["The", "sum"]);
    assert_eq!(find("ÁRBOL", "un árbol y otro Árbol"), ["árbol", "Árbol"]);
    assert_eq!(find("是不", "这是不是"), ["是不"]);
    assert_eq!(find("aa", "aaaaa"), ["aa", "aa"]);
    // The dot is an accent like any other.
    assert_eq!(find("i̇x", "İX and i̇x"), ["İX", "i̇x"]);
    // Capitals copied from a text find that text.
    assert_eq!(
        find("İSTANBUL", "İstanbul, İSTANBUL"),
        ["İstanbul", "İSTANBUL"]
    );
    assert_eq!(find("ΟΔΟΣ", "ΟΔΟΣ, οδος"), ["ΟΔΟΣ", "οδος"]);
    assert!(find("none", "").is_empty());
    for short in ["", " ", "a", " é "] {
        assert!(Needle::new(short).is_none(), "{short:?}");
    }
}

#[test]
fn both_shortcuts_open_one_search_and_every_answer_leads_to_its_words() {
    let w = Workspace::new("find-answers");
    let ctx = test_context();
    let mut app = w.app();
    let plan = Plan::new(Settings::default(), 41, 1).unwrap();
    let long = format!(
        "{}\nThe needle is HERE.\n",
        "A line before it.\n".repeat(60)
    );
    let rows = plan.tasks.iter().enumerate().map(|(i, task)| {
        let text = if i == 3 {
            long.clone()
        } else {
            task.reference.clone()
        };
        let answer = modelshot_core::study::Response::answer(text);
        modelshot_core::study::Observation::new(task, 1, answer, None).unwrap()
    });
    let rows = rows.collect();
    let id = plan.tasks[3].id.clone();
    let record = Record::new(
        Model::new(Provider::Compatible, "m".into()),
        plan,
        None,
        rows,
    );
    let path = app.home.save(&record.unwrap(), None).unwrap();

    for open in [Key::F, Key::K] {
        shortcut(&mut app, &ctx, open);
        assert!(app.shell.jump.is_some(), "{open:?}");
        let list = visible(&mut app, &ctx);
        assert!(list.contains("New check") && !list.contains("Temperature"));
        // Nothing is open yet, so there are no answers to look in.
        frame(&mut app, &ctx, vec![Input::Text("needle is here".into())]);
        assert!(visible(&mut app, &ctx).contains("Nothing matches."));
        key(&mut app, &ctx, Key::Escape);
        assert!(app.shell.jump.is_none());
    }

    app.perform(Action::Open(path)).unwrap();
    let shown = search(&mut app, &ctx, "Needle is here");
    assert!(shown.contains("Answers in the open check"), "{shown}");
    assert!(
        shown.contains(&id) && shown.contains("Response  ·  …"),
        "{shown}"
    );
    key(&mut app, &ctx, Key::Enter);
    assert_eq!(
        (app.page, app.reading.tab),
        (Page::Inspect, results::Tab::Answers)
    );
    assert_eq!(app.reading.selected, Some((id.clone(), 1)));
    // The text was folded, and the words are far below its first lines.
    let mut time = 100.;
    let mut output = at(&mut app, &ctx, time);
    for _ in 0..4 {
        time += 0.016;
        output = at(&mut app, &ctx, time);
    }
    assert_eq!(marked(&output, LIGHT.found_words), ["needle is HERE"]);
    let line = output.shapes.iter().find_map(|s| match &s.shape {
        Shape::Text(t) if t.galley.text().contains("needle") => {
            let row = t
                .galley
                .rows
                .iter()
                .position(|r| r.text().contains("needle"));
            let top = t.pos.y + t.galley.rows[row.unwrap()].pos.y;
            Some((top, s.clip_rect))
        }
        _ => None,
    });
    let (top, clip) = line.unwrap();
    assert!(clip.y_range().contains(top) && clip.y_range().contains(top + 18.));
    // It fades, and the text keeps its place.
    let output = at(&mut app, &ctx, time + HOLD + FADE + 0.1);
    assert!(marked(&output, LIGHT.found_words).is_empty());

    // A name leads to the name.
    search(&mut app, &ctx, &id);
    key(&mut app, &ctx, Key::Enter);
    frame(&mut app, &ctx, vec![]);
    let output = frame(&mut app, &ctx, vec![]);
    let (_, texts) = pointed(&output, &LIGHT).unwrap();
    assert!(texts.iter().any(|t| t.contains(&id)), "{texts:?}");
}

/// Two saved runs of one benchmark, the later one open beside the first.
fn opened_pair(app: &mut App) -> (Record, Record) {
    let (a, b) = modelshot_engine::simulated(11).unwrap();
    let [first, second] = [&a, &b].map(|record| app.home.save(record, None).unwrap());
    app.perform(Action::Refresh).unwrap();
    app.perform(Action::Pin(first)).unwrap();
    app.perform(Action::CompareWith(second)).unwrap();
    (a, b)
}

#[test]
fn a_comparison_is_searched_on_both_sides() {
    let w = Workspace::new("find-pair");
    let ctx = test_context();
    let mut app = w.app();
    let (a, b) = opened_pair(&mut app);
    let answers = |record: &Record| -> Vec<String> {
        let rows = record.run().rows();
        rows.filter(|(task, _)| task.id.starts_with("replay"))
            .filter_map(|(_, o)| o.response.raw.clone())
            .collect()
    };
    let after = answers(&b);
    let old = answers(&a).into_iter();
    let old = old.filter(|text| text.len() > 2 && !after.iter().any(|x| x.contains(text.as_str())));
    let only_before = { old }.next_back().expect("an answer that changed");
    let needle = Needle::new(&only_before).unwrap();
    app.page = Page::Compare;
    let (hits, _) = app.search_answers(&needle);
    assert!(!hits.is_empty());
    assert!(hits.iter().all(|hit| hit.id.starts_with("replay")));
    app.go_to_answer(&ctx, &hits[0]);
    assert_eq!(app.page, Page::Compare);
    frame(&mut app, &ctx, vec![]);
    let output = frame(&mut app, &ctx, vec![]);
    assert!(!marked(&output, LIGHT.found_words).is_empty());
    // What only the later run asked is read in that run by itself.
    app.page = Page::Compare;
    let (fresh, _) = app.search_answers(&Needle::new("fresh-001").unwrap());
    assert_eq!(fresh[0].id, "fresh-001");
    app.go_to_answer(&ctx, &fresh[0]);
    assert_eq!(app.page, Page::Inspect);
    let (_, texts) = settled(&mut app, &ctx).unwrap();
    assert!(texts.iter().any(|t| t.contains("fresh-001")), "{texts:?}");
    // Elsewhere only the open snapshot counts.
    app.page = Page::New;
    let (alone, _) = app.search_answers(&needle);
    assert!(alone.iter().all(|hit| !hit.quote.starts_with("Before")));
}

#[test]
fn a_name_that_was_typed_comes_before_what_is_only_about_it() {
    let w = Workspace::new("find-named");
    let ctx = test_context();
    let mut app = w.app();
    let shown = search(&mut app, &ctx, "import");
    let at = |text: &str| {
        shown
            .find(text)
            .unwrap_or_else(|| panic!("{text} in {shown}"))
    };
    assert!(at("Import question set…") < at("Provider"), "{shown}");
    key(&mut app, &ctx, Key::Enter);
    frame(&mut app, &ctx, vec![]);
    assert!(
        visible(&mut app, &ctx).contains("Import question set"),
        "the window that chooses a file"
    );
    assert_eq!(app.page, Page::Home);
}

#[test]
fn a_note_about_a_draft_goes_with_the_draft() {
    let w = Workspace::new("find-draft");
    let ctx = test_context();
    let mut app = w.app();
    app.write_benchmark();
    click(&mut app, &ctx, "Short answers");
    app.go_to_entry(&ctx, None, "BIG-Bench Extra Hard");
    let note = library::OPEN_DRAFT;
    assert!(visible(&mut app, &ctx).contains(note));
    click(&mut app, &ctx, "Back");
    assert!(app.library.draft.is_none());
    assert!(!visible(&mut app, &ctx).contains(note));
}

/// Go to a setting and return what is pointed at.
fn go(app: &mut App, ctx: &Context, name: &str) -> (Rect, Vec<String>) {
    let place = PLACES.iter().find(|place| place.name == name).unwrap();
    app.go_to(ctx, place);
    let mut found = None;
    for _ in 0..8 {
        found = pointed(&frame(app, ctx, vec![]), &LIGHT);
    }
    found.unwrap_or_else(|| panic!("{name} is not shown on {:?}: {:?}", app.page, app.status))
}

#[test]
fn every_setting_is_reached_or_says_what_it_is_waiting_for() {
    let w = Workspace::new("find-settings");
    let ctx = test_context();
    let mut app = w.app();
    opened_pair(&mut app);
    let forget = |ctx: &Context| {
        ctx.memory_mut(|memory| {
            let options = std::mem::take(&mut memory.options);
            *memory = Default::default();
            memory.options = options;
        });
    };
    let starts = [
        Page::Snapshots,
        Page::New,
        Page::Schedule,
        Page::Compare,
        Page::Confirm { schedule: false },
        Page::Confirm { schedule: true },
    ];
    for start in starts {
        for provider in [
            Provider::Openrouter,
            Provider::Anthropic,
            Provider::Compatible,
            Provider::Mock,
            Provider::Manual,
        ] {
            // The first two differ most. The others change only the forms.
            if start != Page::New && !matches!(provider, Provider::Openrouter | Provider::Mock) {
                continue;
            }
            let mut reached = 0;
            for place in PLACES {
                forget(&ctx);
                app.navigate(start.form());
                frame(&mut app, &ctx, vec![]);
                app.page = start;
                app.editor.provider = provider;
                app.editor.name = "example".into();
                let request = app.editor.request();
                let before = format!("{:?}", app.editor.prefs());
                let (area, texts) = go(&mut app, &ctx, place.name);
                let case = format!("{} from {start:?} for {provider:?}", place.name);
                assert!(area.height() < WINDOW.y * 0.6, "{case}: {area:?}");
                let waiting = app.status.take();
                match (&waiting, place.label) {
                    (None, "Seed") => assert!(texts.iter().any(|t| t.ends_with("eed")), "{case}"),
                    (None, "Model") => {
                        let names = ["Which model do you use?", "Model to ask"];
                        assert!(names.contains(&&*texts[0]), "{case}: {texts:?}");
                    }
                    (None, "Questions") => {
                        assert_eq!(texts, ["What do you want to ask it?"], "{case}");
                    }
                    (None, "") => {
                        let last = if start == Page::Compare {
                            "Analysis"
                        } else {
                            "Details"
                        };
                        assert_eq!(texts, [last], "{case}");
                    }
                    (None, "Model identifier") => {
                        assert!(texts.iter().any(|t| t.starts_with("Model ")), "{case}");
                    }
                    (None, label) => {
                        assert!(texts.iter().any(|t| t == label), "{case}: {texts:?}");
                    }
                    (Some((reason, error)), _) => {
                        assert!(reason.ends_with('.') && !error, "{case}: {reason}");
                        assert!(!texts.is_empty(), "{case}: {reason}");
                    }
                }
                reached += usize::from(waiting.is_none());
                // It moved and pointed, and that is all.
                assert!(app.job.is_none() && app.timer.is_none(), "{case}");
                if matches!(place.at, At::Model | At::Request) && start.form() == app.page {
                    assert_eq!(app.editor.request(), request, "{case}");
                    assert_eq!(format!("{:?}", app.editor.prefs()), before, "{case}");
                }
            }
            let least = if provider == Provider::Openrouter {
                28
            } else {
                15
            };
            assert!(
                reached >= least,
                "{reached} from {start:?} for {provider:?}"
            );
        }
    }
    // What a recheck cannot change says so, and the recheck stays.
    app.perform(Action::Recheck).unwrap();
    assert!(app.editor.paired);
    let (_, texts) = go(&mut app, &ctx, "Difficulty");
    assert_eq!(texts, ["Questions to repeat"]);
    assert!(app.editor.paired && app.status.as_ref().is_some_and(|(_, e)| !e));
}

#[test]
fn a_search_from_the_keyboard_never_brings_a_permission_along() {
    let w = Workspace::new("find-permissions");
    let ctx = test_context();
    let mut app = w.app();
    opened_pair(&mut app);
    for place in PLACES {
        app.navigate(Page::Snapshots);
        frame(&mut app, &ctx, vec![]);
        app.editor.provider = Provider::Openrouter;
        app.editor.name = "example".into();
        (app.editor.consent, app.editor.execute) = (true, true);
        search(&mut app, &ctx, place.name);
        while !selected(&mut app, &ctx).contains(&place.name.to_owned()) {
            key(&mut app, &ctx, Key::ArrowDown);
        }
        key(&mut app, &ctx, Key::Enter);
        let name = place.name;
        assert!(
            app.shell.jump.is_none() && app.page != Page::Snapshots,
            "{name}"
        );
        assert!(!app.editor.consent && !app.editor.execute, "{name}");
        assert!(app.job.is_none() && app.timer.is_none(), "{name}");
    }
}

#[test]
fn every_setting_is_found_by_the_words_beside_its_control() {
    for place in PLACES {
        // What stands in brackets explains the control and is not its name.
        let label = place.label.split(" (").next().unwrap().to_lowercase();
        for word in label.split_whitespace() {
            assert!(place.matches(word), "{} by {word:?}", place.name);
        }
    }
    // The words of a choice, and of the box below the key.
    for (name, words) in [
        ("Simulated responses", "some unavailable"),
        ("API key", crate::connect::KEEP),
    ] {
        let place = PLACES.iter().find(|place| place.name == name).unwrap();
        for word in words
            .to_lowercase()
            .split_whitespace()
            .filter(|w| w.len() > 3)
        {
            let known = ["this", "macos", "gnome", "windows"].contains(&word);
            assert!(place.matches(word) || known, "{name} by {word:?}");
        }
    }
}

#[test]
fn enter_opens_what_the_letters_before_it_found() {
    let w = Workspace::new("find-fast");
    let ctx = test_context();
    let mut app = w.app();
    let enter = Input::Key {
        key: Key::Enter,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    for (typed, theme) in [("dark", Theme::Dark), ("light", Theme::Light)] {
        shortcut(&mut app, &ctx, Key::K);
        // On a slow computer all of it arrives in one frame.
        frame(
            &mut app,
            &ctx,
            vec![Input::Text(typed.into()), enter.clone()],
        );
        frame(&mut app, &ctx, vec![]);
        assert!(app.shell.jump.is_none(), "{typed}");
        app.adapt(&ctx);
        assert_eq!(ctx.theme(), theme);
    }
}

#[test]
fn nothing_of_a_snapshot_is_offered_before_one_is_open() {
    let w = Workspace::new("find-nothing");
    let ctx = test_context();
    let mut app = w.app();
    let shown = search(&mut app, &ctx, "export");
    let (_, found) = shown.split_once("export\n").unwrap();
    assert!(found.starts_with("In the manual\n"), "{shown}");
    key(&mut app, &ctx, Key::Escape);
    let shown = search(&mut app, &ctx, "schedule count");
    assert!(shown.contains("Choose an earlier check first."), "{shown}");
    key(&mut app, &ctx, Key::Enter);
    assert_eq!(app.page, Page::Schedule);
    for _ in 0..4 {
        frame(&mut app, &ctx, vec![]);
    }
    let output = frame(&mut app, &ctx, vec![]);
    let (_, texts) = pointed(&output, &LIGHT).unwrap();
    assert_eq!(texts, ["Choose a file…"]);
}

#[test]
fn the_highlight_stays_a_second_and_then_fades_in_both_themes() {
    let w = Workspace::new("find-time");
    let ctx = test_context();
    ctx.all_styles_mut(|s| s.animation_time = 0.13);
    let mut app = w.app();
    let mut start = 10.;
    for (theme, c) in [(Theme::Light, &LIGHT), (Theme::Dark, &DARK)] {
        ctx.set_theme(theme);
        app.navigate(Page::Snapshots);
        app.editor.provider = Provider::Openrouter;
        app.editor.name = "example".into();
        at(&mut app, &ctx, start);
        let place = PLACES.iter().find(|place| place.name == "Top p").unwrap();
        app.go_to(&ctx, place);
        let mut now = start;
        // The page opens at its top, so it takes a few frames to get there.
        while pointed(&at(&mut app, &ctx, now), c).is_none() {
            now += 0.016;
            assert!(now < start + 0.2);
        }
        let output = at(&mut app, &ctx, now + 0.9);
        let (area, texts) = pointed(&output, c).unwrap();
        assert!(texts.contains(&"Top p".to_owned()), "{texts:?}");
        for s in &output.shapes {
            if let Shape::Text(t) = &s.shape
                && area.contains(t.visual_bounding_rect().center())
                && t.galley.text() == "Top p"
            {
                for ink in inks(t) {
                    assert!(contrast(ink, c.found) >= 4.5, "{theme:?}");
                }
            }
        }
        // Weaker than before, still there, and then gone.
        let tinted = |output: &egui::FullOutput| {
            output.shapes.iter().find_map(|s| match &s.shape {
                Shape::Rect(r) if (r.rect.min - area.min).length() < 1. && r.fill.a() > 0 => {
                    Some(r.fill.a())
                }
                _ => None,
            })
        };
        let fading = tinted(&at(&mut app, &ctx, now + HOLD + FADE * 0.6)).unwrap();
        assert!((1..200).contains(&fading), "{fading}");
        let after = at(&mut app, &ctx, now + HOLD + FADE + 0.05);
        assert_eq!(tinted(&after), None);
        start = now + 5.;
    }
    // Without animation it goes at once.
    ctx.all_styles_mut(|s| s.animation_time = 0.);
    app.navigate(Page::New);
    at(&mut app, &ctx, start);
    app.go_to(&ctx, &PLACES[0]);
    for i in 1..5 {
        at(&mut app, &ctx, start + 0.02 * f64::from(i));
    }
    assert!(pointed(&at(&mut app, &ctx, start + 1.), &DARK).is_some());
    assert!(pointed(&at(&mut app, &ctx, start + 1.2), &DARK).is_none());
}

#[test]
fn saved_entries_and_benchmarks_are_found_by_name_and_only_shown() {
    let w = Workspace::new("find-entries");
    let ctx = test_context();
    let mut app = w.app();
    app.shelf.data = app
        .home
        .change_saved(|s| {
            for n in 0..30 {
                s.keep_model(SavedModel::new(Provider::Openai, &format!("model-{n:02}")));
                s.add_profile(Profile {
                    name: format!("Profile {n:02}"),
                    max_requests: Some(n + 1),
                    ..Default::default()
                });
            }
            Ok(())
        })
        .unwrap();
    let before = app.editor.as_saved();
    for (query, shown) in [
        ("model-27", "model-27"),
        ("profile 26", "Profile 26"),
        ("thorough", "Thorough"),
        ("big-bench", "BIG-Bench Extra Hard"),
        ("bbeh", "BIG-Bench Extra Hard"),
    ] {
        search(&mut app, &ctx, query);
        // "Question set" is a setting that also answers to the names of sizes.
        while !selected(&mut app, &ctx).contains(&shown.to_owned()) {
            key(&mut app, &ctx, Key::ArrowDown);
        }
        key(&mut app, &ctx, Key::Enter);
        for _ in 0..5 {
            frame(&mut app, &ctx, vec![]);
        }
        let output = frame(&mut app, &ctx, vec![]);
        let (_, texts) = pointed(&output, &LIGHT).unwrap_or_else(|| panic!("{query}"));
        assert!(texts.iter().any(|t| t == shown), "{query}: {texts:?}");
        assert_eq!(app.editor.as_saved(), before);
        assert!(app.editor.profile.is_none() && app.job.is_none());
        app.shell.dialog = None;
    }
}

/// The highlighted place after the page has settled.
fn settled(app: &mut App, ctx: &Context) -> Option<(Rect, Vec<String>)> {
    for _ in 0..6 {
        frame(app, ctx, vec![]);
    }
    pointed(&frame(app, ctx, vec![]), &LIGHT)
}

/// A run in which every question gets the answer that `text` writes.
fn answered(app: &App, plan: Plan, text: impl Fn(usize) -> String) -> PathBuf {
    let slots: Vec<_> = plan
        .tasks
        .iter()
        .flat_map(|task| (1..=plan.repeats).map(move |attempt| (task, attempt)))
        .collect();
    let rows = slots.into_iter().enumerate().map(|(i, (task, attempt))| {
        let answer = modelshot_core::study::Response::answer(text(i));
        modelshot_core::study::Observation::new(task, attempt, answer, None).unwrap()
    });
    let rows = rows.collect();
    let model = Model::new(Provider::Openai, "example".into());
    let record = Record::new(model, plan, None, rows).unwrap();
    app.home.save(&record, None).unwrap()
}

#[test]
fn a_search_over_a_review_stays_with_the_form_under_review() {
    let w = Workspace::new("find-review");
    let ctx = test_context();
    let mut app = w.app();
    let plan = Plan::new(Settings::default(), 21, 1).unwrap();
    let path = answered(&app, plan, |i| format!("Answer {i}"));
    app.perform(Action::Refresh).unwrap();
    app.editor.provider = Provider::Anthropic;
    app.editor.name = "mine".into();
    for schedule in [false, true] {
        for (name, kept) in [
            ("Temperature", true),
            ("Max requests", true),
            ("Stop after reported USD", true),
            // Only the reader's own form has this one.
            ("Questions", false),
        ] {
            app.navigate(Page::Snapshots);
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
            go(&mut app, &ctx, name);
            let case = format!("{name} from the review, schedule {schedule}");
            if kept || !schedule {
                assert_eq!(app.editor.name, "example", "{case}");
                assert_eq!(app.editor.top_p, "0.7", "{case}");
                assert_eq!(app.page.form() == Page::Schedule, schedule, "{case}");
            } else {
                assert_eq!((app.page, app.editor.name.as_str()), (Page::New, "mine"));
            }
        }
    }

    // While a schedule runs, its page has no form to go on from. The review
    // that opens is the one of the reader's own form.
    app.navigate(Page::Schedule);
    frame(&mut app, &ctx, vec![]);
    let model = Model::new(Provider::Mock, "perfect".into());
    let day = Duration::from_secs(86_400);
    app.timer = Some(Timer {
        clock: Schedule::new(Instant::now(), day, Some(2), &model, false).unwrap(),
        key: None,
        model,
        permissions: Permissions::default(),
        base: app.baseline.clone().unwrap(),
    });
    frame(&mut app, &ctx, vec![]);
    go(&mut app, &ctx, "Max requests");
    assert_eq!(app.page, Page::Confirm { schedule: false });
    assert_eq!(
        (app.editor.name.as_str(), app.editor.paired),
        ("mine", false)
    );
}

#[test]
fn what_a_form_lacks_or_refuses_is_explained_and_not_only_left_out() {
    let w = Workspace::new("find-lacking");
    let ctx = test_context();
    let mut app = w.app();
    // A review that the form itself would not open.
    app.editor.provider = Provider::Openrouter;
    app.editor.name = "example".into();
    app.editor.seed = "abc".into();
    let (_, texts) = go(&mut app, &ctx, "Stop after reported USD");
    assert_eq!(texts.first().map(String::as_str), Some("Seed"), "{texts:?}");
    assert_eq!(app.status.take().unwrap().0, "Correct the seed first.");
    assert_eq!(app.page, Page::New);
    app.editor.seed.clear();

    app.shelf.problem = Some("The file is damaged.".into());
    let (_, texts) = go(&mut app, &ctx, "Settings profile");
    assert_eq!(texts, ["Which model do you use?"]);
    assert!(app.status.take().unwrap().0.contains("cannot be read"));
    app.shelf.problem = None;

    // A recheck of fixed questions draws nothing at random.
    let pack = include_str!("../../../../examples/bbeh-30.modelshot-pack");
    let settings = Settings {
        pack: Some(serde_json::from_str(pack).unwrap()),
        ..Default::default()
    };
    let path = answered(&app, Plan::new(settings, 0, 1).unwrap(), |_| "No".into());
    app.perform(Action::Open(path)).unwrap();
    app.perform(Action::Recheck).unwrap();
    let (_, texts) = go(&mut app, &ctx, "Seed");
    assert_eq!(texts, ["Questions to repeat"]);
    assert_eq!(app.status.take().unwrap().0, "Fixed questions use no seed.");
}

#[test]
fn a_saved_entry_is_shown_in_its_dialog_and_not_on_the_page_behind() {
    let w = Workspace::new("find-behind");
    let ctx = test_context();
    let mut app = w.app();
    let plan = Plan::new(Settings::default(), 22, 1).unwrap();
    let again = plan.recheck(23).unwrap();
    for plan in [plan, again] {
        answered(&app, plan, |i| format!("Answer {i}"));
    }
    app.perform(Action::Refresh).unwrap();
    // The page is headed with the name of the model, and so are two entries.
    let ids = [
        (Provider::Openai, None),
        (Provider::Openrouter, None),
        (Provider::Compatible, Some("http://127.0.0.1:8080")),
        (Provider::Compatible, Some("http://127.0.0.1:9000")),
    ];
    let model = |(provider, endpoint): (Provider, Option<&str>)| SavedModel {
        endpoint: endpoint.map(str::to_owned),
        ..SavedModel::new(provider, "example")
    };
    app.shelf.data = app
        .home
        .change_saved(|s| {
            for n in 0..20 {
                s.keep_model(SavedModel::new(Provider::Anthropic, &format!("other-{n}")));
            }
            ids.iter().for_each(|id| s.keep_model(model(*id)));
            Ok(())
        })
        .unwrap();
    for (shown, detail) in [
        ("OpenAI", "OpenAI"),
        ("OpenRouter", "OpenRouter"),
        (
            "Local OpenAI-compatible · http://127.0.0.1:9000",
            "Local OpenAI-compatible  ·  http://127.0.0.1:9000",
        ),
    ] {
        app.navigate(Page::Snapshots);
        search(&mut app, &ctx, "example");
        let mut steps = 0;
        while !selected(&mut app, &ctx).contains(&shown.to_owned()) {
            key(&mut app, &ctx, Key::ArrowDown);
            steps += 1;
            assert!(steps < 60, "{shown} is not in the list");
        }
        key(&mut app, &ctx, Key::Enter);
        let (_, texts) = settled(&mut app, &ctx).unwrap_or_else(|| panic!("{shown}"));
        assert!(texts.iter().any(|t| t == detail), "{shown}: {texts:?}");
        assert!(texts.iter().any(|t| t == "Edit"), "{shown}: {texts:?}");
        app.shell.dialog = None;
    }
}

#[test]
fn whole_phrases_come_first_and_attempts_can_be_told_apart() {
    let w = Workspace::new("find-ranking");
    let ctx = test_context();
    let mut app = w.app();
    let settings = Settings {
        preset: modelshot_core::bench::Preset::Thorough,
        ..Default::default()
    };
    let first = answered(&app, Plan::new(settings, 24, 1).unwrap(), |i| {
        if i == 97 {
            "I am sure the answer is 7 here.".into()
        } else {
            format!("The answer for step {i} is 17.")
        }
    });
    app.perform(Action::Open(first)).unwrap();
    let needle = Needle::new("the answer is 7").unwrap();
    let (hits, more) = app.search_answers(&needle);
    assert!(more && hits.len() == 50, "{}", hits.len());
    assert!(
        hits[0].quote.contains("sure the answer is 7"),
        "{}",
        hits[0].quote
    );

    // Another snapshot opens behind the list, and the list follows.
    let plan = Plan::new(Settings::default(), 25, 3).unwrap();
    let second = answered(&app, plan, |i| format!("İzmir number {i}"));
    let shown = search(&mut app, &ctx, "I am sure");
    assert!(shown.contains("sure the answer is 7"), "{shown}");
    app.set_current(Arc::new(Opened::load(second).unwrap()));
    assert!(!visible(&mut app, &ctx).contains("sure the answer is 7"));
    key(&mut app, &ctx, Key::Escape);

    let shown = search(&mut app, &ctx, "İzmir number");
    for attempt in 1..=3 {
        let name = format!("replay-001  ·  attempt {attempt}");
        assert!(shown.contains(&name), "{name} in {shown}");
    }
}

/// The texts of the entry that Enter would open.
fn selected(app: &mut App, ctx: &Context) -> Vec<String> {
    let output = frame(app, ctx, vec![]);
    let row = output.shapes.iter().rev().find_map(|s| match &s.shape {
        Shape::Rect(r) if r.fill == LIGHT.accent_soft => Some(r.rect),
        _ => None,
    });
    let row = row.expect("a chosen entry");
    let texts = output.shapes.iter().filter_map(|s| match &s.shape {
        Shape::Text(t) if row.contains(t.visual_bounding_rect().center()) => {
            Some(t.galley.text().to_owned())
        }
        _ => None,
    });
    texts.collect()
}

#[test]
fn new_benchmark_and_enter_lead_to_its_page() {
    let w = Workspace::new("find-new-benchmark");
    let mut app = w.app();
    let ctx = test_context();
    shortcut(&mut app, &ctx, egui::Key::K);
    frame(&mut app, &ctx, vec![Input::Text("new question set".into())]);
    key(&mut app, &ctx, egui::Key::Enter);
    assert!(visible(&mut app, &ctx).contains("Grading method"));
    // Its other words still find the setting.
    app.library.leave();
    app.page = Page::Settings;
    shortcut(&mut app, &ctx, egui::Key::K);
    frame(&mut app, &ctx, vec![Input::Text("csv spreadsheet".into())]);
    key(&mut app, &ctx, egui::Key::Enter);
    assert_eq!(app.page, Page::Library);

    // An open draft comes first, and the list says so.
    app.write_benchmark();
    click(&mut app, &ctx, "Edit an example");
    app.page = Page::Settings;
    shortcut(&mut app, &ctx, egui::Key::K);
    frame(&mut app, &ctx, vec![Input::Text("new question set".into())]);
    let first = selected(&mut app, &ctx);
    assert!(first.iter().any(|t| t == library::OPEN_DRAFT), "{first:?}");
    key(&mut app, &ctx, egui::Key::Enter);
    assert!(visible(&mut app, &ctx).contains(library::OPEN_DRAFT));
}

#[test]
fn the_verb_finds_the_page_of_schedules_in_every_language() {
    use modelshot_lang::{Language, speak_here};
    let w = Workspace::new("find-schedule");
    let ctx = test_context();
    let mut app = w.app();
    for (language, verb, page) in [
        (Language::English, "plan", "Schedule"),
        (Language::Spanish, "programar", "Programación"),
        (Language::French, "planifier", "Planification"),
        (Language::German, "planen", "Zeitplan"),
        (Language::Portuguese, "agendar", "Agendamento"),
        (Language::Italian, "pianificare", "Pianificazione"),
    ] {
        speak_here(language);
        app.navigate(Page::Snapshots);
        search(&mut app, &ctx, verb);
        key(&mut app, &ctx, Key::Enter);
        frame(&mut app, &ctx, vec![]);
        assert_eq!(app.page, Page::Schedule, "{verb} for {page}");
    }
    speak_here(Language::English);
}
