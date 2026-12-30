//! The list of snapshots, the pinned baseline and what a schedule leaves
//! behind.
use super::*;
use modelshot_core::{
    bench::{Plan, Preset, Settings, Task},
    study::{Observation, Response},
};

fn quick(seed: u64) -> Plan {
    let settings = Settings {
        preset: Preset::Quick,
        ..Default::default()
    };
    Plan::new(settings, seed, 1).unwrap()
}

/// A saved simulation. Equal seeds ask the same questions.
fn save(app: &App, seed: u64, parent: Option<&Record>) -> (Record, PathBuf) {
    let record = Capture {
        model: Model::new(Provider::Mock, "perfect".into()),
        plan: parent.map_or_else(|| quick(seed), |p| p.run().plan.recheck(seed).unwrap()),
        parent_id: parent.map(|p| p.id().to_owned()),
        answers: None,
    }
    .run(Permissions::default(), |_, _, _| {})
    .unwrap();
    let path = app.home.save(&record, None).unwrap();
    (record, path)
}

fn focus(ctx: &Context) -> Option<egui::Id> {
    ctx.memory(|m| m.focused())
}

#[test]
fn tab_walks_through_a_list_longer_than_the_window() {
    let w = Workspace::new("long-list");
    let mut app = w.app();
    let ctx = test_context();
    for seed in 0..30 {
        save(&app, seed, None);
    }
    app.perform(Action::Refresh).unwrap();
    app.navigate(Page::Snapshots);
    visible(&mut app, &ctx);
    let rows: Vec<_> = app
        .history
        .entries
        .iter()
        .rev()
        .map(|e| egui::Id::unique(("history-row", &e.id)))
        .collect();
    assert_eq!(rows.len(), 30);
    ctx.memory_mut(|m| m.request_focus(rows[0]));
    visible(&mut app, &ctx);
    let mut reached = vec![rows[0]];
    for _ in 0..rows.len() * 2 {
        key(&mut app, &ctx, egui::Key::Tab);
        visible(&mut app, &ctx);
        reached.extend(focus(&ctx).filter(|id| rows.contains(id)));
    }
    assert_eq!(reached, rows, "a row was skipped");
}

#[test]
fn the_name_of_the_baseline_is_told_from_the_ones_below() {
    let w = Workspace::new("baseline-name");
    let mut app = w.app();
    let ctx = test_context();
    let (_, path) = save(&app, 1, None);
    save(&app, 2, None);
    app.perform(Action::Refresh).unwrap();
    app.perform(Action::Pin(path)).unwrap();
    app.navigate(Page::Snapshots);
    let name = |n: usize| format!("sample-laboratory/assistant-{n}.5-large-instruct-preview");
    let pinned = &mut Arc::get_mut(app.baseline.as_mut().unwrap()).unwrap().entry;
    (pinned.provider, pinned.model) = ("ollama".into(), name(3));
    for (i, entry) in app.history.entries.iter_mut().enumerate() {
        (entry.provider, entry.model) = ("ollama".into(), name(3 + i));
    }
    let size = vec2(1160., 815.);
    let page = texts(frame_at(&mut app, &ctx, size, vec![]));
    let cut = page
        .iter()
        .filter(|text| text.contains('…') && text.contains("instr"));
    let cut: std::collections::BTreeSet<_> = cut.collect();
    for n in ["3.5", "4.5"] {
        assert!(cut.iter().any(|text| text.contains(n)), "{cut:?}");
    }
    assert!(cut.iter().all(|text| text.contains(".5")), "{cut:?}");
}

#[test]
fn a_double_click_on_a_pin_pins_only_that_row() {
    let w = Workspace::new("double-pin");
    let mut app = w.app();
    let ctx = test_context();
    for seed in 0..6 {
        save(&app, seed, None);
    }
    app.perform(Action::Refresh).unwrap();
    app.navigate(Page::Snapshots);
    visible(&mut app, &ctx);
    let chosen = &app.history.entries[4];
    let (id, slot) = (
        chosen.id.clone(),
        egui::Id::unique(("history-row", &chosen.id)),
    );
    let row = ctx.viewport(|v| v.prev_pass.widgets.get(slot).unwrap().rect);
    let pin = Pos2::new(row.right() - 24., row.center().y);
    press_at(&mut app, &ctx, WINDOW, pin);
    // Nor do more clicks in a row, although the pinned run moves to the top.
    for click in 2..=4 {
        let time = ctx.input(|i| i.time) + 0.2;
        frame_when(&mut app, &ctx, WINDOW, Some(time), vec![]);
        press_again(&mut app, &ctx, WINDOW, pin);
        assert_eq!(app.baseline.as_ref().unwrap().entry.id, id, "click {click}");
    }
}

#[test]
fn a_scheduled_run_moves_nothing_on_the_page() {
    let w = Workspace::new("still-page");
    let mut app = w.app();
    let ctx = test_context();
    let (_, path) = save(&app, 1, None);
    app.perform(Action::Refresh).unwrap();
    app.perform(Action::Open(path)).unwrap();
    let place = |app: &mut App, text: &str| {
        frame(app, &ctx, vec![]);
        let output = frame(app, &ctx, vec![]);
        output.shapes.iter().find_map(|s| match &s.shape {
            Shape::Text(t) if t.galley.text() == text => Some(t.pos),
            _ => None,
        })
    };
    let quiet = place(&mut app, "Check again").unwrap();
    let (sender, events) = mpsc::channel();
    app.job = Some(Job {
        events,
        cancel: Arc::new(false.into()),
        provider: Provider::Ollama,
        scheduled: true,
        progress: 3,
        total: 12,
        waiting: None,
        base: None,
    });
    assert_eq!(place(&mut app, "Check again"), Some(quiet));
    assert!(place(&mut app, "3/12").is_some(), "no sign of the run");
    app.perform(Action::Stop).unwrap();
    assert!(place(&mut app, "Stopping").is_some());
    drop(sender);
}

#[test]
fn the_end_of_a_schedule_stays_on_its_page() {
    let w = Workspace::new("schedule-end");
    let mut app = w.app();
    let ctx = test_context();
    let (_, path) = save(&app, 1, None);
    app.perform(Action::Refresh).unwrap();
    app.perform(Action::Pin(path)).unwrap();
    app.navigate(Page::Schedule);
    visible(&mut app, &ctx);
    (app.count, app.start_now) = (1, true);
    app.perform(Action::Arm).unwrap();
    app.navigate(Page::Snapshots);
    let limit = Instant::now() + Duration::from_secs(60);
    while app.timer.is_some() {
        frame(&mut app, &ctx, vec![]);
        assert!(Instant::now() < limit, "the schedule did not end");
        std::thread::sleep(Duration::from_millis(5));
    }
    // Reaching the planned number of runs is no failure.
    let text = "The schedule is complete. Its check is saved in All checks.";
    assert_eq!(app.status, Some((text.to_owned(), false)));
    app.navigate(Page::Library);
    app.navigate(Page::Schedule);
    assert!(app.status.is_none());
    assert!(visible(&mut app, &ctx).contains(text));

    // The next one starts without it.
    (app.count, app.start_now) = (2, false);
    app.perform(Action::Arm).unwrap();
    assert!(app.schedule_end.is_none());
}

#[test]
fn every_run_of_a_schedule_repeats_the_baseline_and_not_the_run_before() {
    let w = Workspace::new("schedule-base");
    let mut app = w.app();
    let ctx = test_context();
    let (base, path) = save(&app, 1, None);
    app.perform(Action::Refresh).unwrap();
    app.perform(Action::Pin(path)).unwrap();
    app.navigate(Page::Schedule);
    visible(&mut app, &ctx);
    (app.count, app.start_now) = (2, true);
    app.every = "1s".into();
    app.perform(Action::Arm).unwrap();
    let limit = Instant::now() + Duration::from_secs(60);
    while app.timer.is_some() {
        frame(&mut app, &ctx, vec![]);
        assert!(Instant::now() < limit, "the schedule did not end");
        std::thread::sleep(Duration::from_millis(5));
    }
    app.perform(Action::Refresh).unwrap();
    let runs = app.history.entries.iter().filter(|e| e.id != base.id());
    let parents: Vec<_> = runs
        .map(|e| Opened::load(e.path.clone()).unwrap())
        .map(|run| run.study().unwrap().run().parent_id.clone())
        .collect();
    assert_eq!(parents, vec![Some(base.id().to_owned()); 2]);
}

#[test]
fn questions_that_are_too_easy_are_named_where_it_matters() {
    let w = Workspace::new("too-easy");
    let mut app = w.app();
    let ctx = test_context();
    let plan = quick(7);
    let right = |t: &Task| Response::answer(t.reference.clone());
    let answers = plan.tasks.iter();
    let answers = answers.map(|t| Observation::new(t, 1, right(t), None).unwrap());
    let answers = answers.collect();
    let mut model = Model::new(Provider::Openai, "one".into());
    model.reasoning_effort = Some("low".into());
    let record = Record::new(model, plan, None, answers).unwrap();
    let path = app.home.save(&record, None).unwrap();
    app.perform(Action::Refresh).unwrap();
    app.perform(Action::Open(path.clone())).unwrap();
    statistics(&mut app);
    let warning = "More than 85% of the answers are right, whatever their format.";
    assert!(visible(&mut app, &ctx).contains(warning));
    app.perform(Action::Pin(path)).unwrap();
    app.navigate(Page::Schedule);
    assert!(visible(&mut app, &ctx).contains(warning));

    // A simulation is perfect on purpose.
    let (_, path) = save(&app, 1, None);
    app.perform(Action::Refresh).unwrap();
    app.perform(Action::Open(path)).unwrap();
    statistics(&mut app);
    assert!(!visible(&mut app, &ctx).contains(warning));
}

#[test]
fn a_schedule_that_ends_on_its_own_page_says_so_once() {
    let w = Workspace::new("schedule-once");
    let mut app = w.app();
    let ctx = test_context();
    let (_, path) = save(&app, 1, None);
    app.perform(Action::Refresh).unwrap();
    app.perform(Action::Pin(path)).unwrap();
    app.navigate(Page::Schedule);
    visible(&mut app, &ctx);
    (app.count, app.start_now) = (1, true);
    app.every = " 90m ".into();
    click(&mut app, &ctx, "Review schedule");
    let review = visible(&mut app, &ctx);
    assert!(
        review.contains("one every 1 h 30 min, starting now"),
        "{review}"
    );
    app.perform(Action::Arm).unwrap();
    let limit = Instant::now() + Duration::from_secs(60);
    while app.timer.is_some() {
        frame(&mut app, &ctx, vec![]);
        assert!(Instant::now() < limit, "the schedule did not end");
        std::thread::sleep(Duration::from_millis(5));
    }
    let page = visible(&mut app, &ctx);
    assert_eq!(
        page.matches("The schedule is complete.").count(),
        1,
        "{page}"
    );
}

#[test]
fn a_partial_run_does_not_take_the_chart_away() {
    let w = Workspace::new("chart-stays");
    let mut app = w.app();
    let ctx = test_context();
    let (first, _) = save(&app, 1, None);
    save(&app, 2, Some(&first));
    std::thread::sleep(Duration::from_millis(3));
    let cut = Capture {
        model: Model::new(Provider::Mock, "flaky".into()),
        plan: quick(9),
        parent_id: None,
        answers: None,
    }
    .run(Permissions::default(), |_, _, _| {})
    .unwrap();
    app.home.save(&cut, None).unwrap();
    app.perform(Action::Refresh).unwrap();
    app.navigate(Page::Snapshots);
    let last = app.history.entries.last().unwrap();
    assert!(last.gaps() && last.series.is_none());
    assert!(visible(&mut app, &ctx).contains("2 comparable checks"));
}

#[test]
fn a_baseline_that_cannot_serve_says_why() {
    let w = Workspace::new("baseline-reasons");
    let mut app = w.app();
    let ctx = test_context();
    let (_, path) = save(&app, 1, None);
    save(&app, 2, None);
    app.perform(Action::Refresh).unwrap();
    app.perform(Action::Pin(path.clone())).unwrap();
    app.navigate(Page::Snapshots);

    // Its file is deleted while the application is open.
    fs::remove_file(&path).unwrap();
    app.perform(Action::Refresh).unwrap();
    let page = visible(&mut app, &ctx);
    assert!(
        page.contains("Later checks are compared with this one, whose file is no longer here"),
        "{page}"
    );
    let refused = app.perform(Action::Open(path)).unwrap_err().to_string();
    assert!(refused.contains("There is no such file."), "{refused}");

    // The next start says it once.
    let mut app = w.app();
    let (told, _) = app.status.clone().unwrap();
    assert!(told.contains("so none is chosen now"), "{told}");
    assert!(app.baseline.is_none());
    assert!(w.app().status.is_none());

    // A file of the first version can be read, not repeated.
    let kept = w.0.join("first-version.json");
    modelshot_core::demo(9).unwrap().1.save(&kept).unwrap();
    app.perform(Action::Pin(kept)).unwrap();
    app.navigate(Page::Schedule);
    let page = visible(&mut app, &ctx);
    assert!(
        page.contains("did not save its questions") && page.contains("Choose a newer one."),
        "{page}"
    );
}

/// A schedule for the example, not due yet.
fn arm(app: &mut App) {
    let (record, _) = modelshot_engine::simulated(4).unwrap();
    let path = app.home.save(&record, None).unwrap();
    app.perform(Action::Refresh).unwrap();
    app.perform(Action::Pin(path)).unwrap();
    app.edit_recheck(&record);
    app.perform(Action::Arm).unwrap();
}

/// A run that the test ends itself.
fn job(app: &mut App, scheduled: bool) -> mpsc::Sender<Event> {
    let (sender, events) = mpsc::channel();
    app.job = Some(Job {
        events,
        cancel: Arc::new(false.into()),
        provider: Provider::Ollama,
        scheduled,
        progress: 3,
        total: 12,
        waiting: None,
        base: None,
    });
    sender
}

/// The snapshot that a stopped run leaves.
fn end(app: &App, sender: &mpsc::Sender<Event>, seed: u64) {
    let (record, _) = modelshot_engine::simulated(seed).unwrap();
    let path = app.home.save(&record, None).unwrap();
    sender.send(Event::Done(Ok(path))).unwrap();
}

#[test]
fn the_last_run_of_a_stopped_schedule_leaves_the_next_one_alone() {
    let w = Workspace::new("stopped-then-armed");
    let mut app = w.app();
    let ctx = test_context();
    arm(&mut app);
    let sender = job(&mut app, true);
    app.perform(Action::Stop).unwrap();
    let base = app.baseline.clone().unwrap();
    app.edit_recheck(base.study().unwrap());
    app.perform(Action::Arm).unwrap();
    let page = visible(&mut app, &ctx);
    assert!(!page.contains("Running now"), "{page}");
    end(&app, &sender, 9);
    app.tick(&ctx);
    let timer = app.timer.as_ref().expect("the new schedule goes on");
    assert_eq!(
        (timer.base.entry.id.as_str(), timer.clock.count()),
        (base.entry.id.as_str(), 0)
    );
    let (text, failed) = app.status.clone().unwrap();
    assert!(text.contains("saved in All checks") && !failed, "{text}");
    // The same when that run could not be saved.
    let sender = job(&mut app, true);
    sender
        .send(Event::Done(Err("no space left on device".into())))
        .unwrap();
    app.tick(&ctx);
    assert!(app.timer.is_some() && app.schedule_end.is_none());
}

#[test]
fn a_long_model_name_leaves_room_for_what_belongs_to_it() {
    let w = Workspace::new("long-names");
    let mut app = w.app();
    let ctx = test_context();
    let name = "hf.co/example/Some-Long-Model-32B-abliterated-Instruct-GGUF:Q4_K_M-0123456789";
    let sheet = |plan: Plan, parent: Option<&Record>| {
        let record = Capture {
            model: Model::new(Provider::Manual, name.into()),
            answers: Some(vec![Some("42".into()); plan.requests()]),
            plan,
            parent_id: parent.map(|p| p.id().to_owned()),
        }
        .run(Permissions::default(), |_, _, _| {})
        .unwrap();
        app.home.save(&record, None).unwrap();
        record
    };
    let first = sheet(quick(1), None);
    sheet(first.run().plan.recheck(2).unwrap(), Some(&first));
    app.perform(Action::Refresh).unwrap();
    for (page, wanted) in [
        (Page::Snapshots, "2 comparable checks"),
        // Two of the same moment show it as a date.
        (Page::Schedule, " UTC"),
    ] {
        app.navigate(page);
        frame(&mut app, &ctx, vec![]);
        let output = frame(&mut app, &ctx, vec![]);
        let shown = output.shapes.iter().any(|s| {
            matches!(&s.shape, Shape::Text(t) if t.galley.text().contains(wanted)
                && !t.galley.elided
                && s.clip_rect.contains_rect(t.visual_bounding_rect()))
        });
        assert!(shown, "{wanted}");
        // Nothing to press lies beyond the edge of the window.
        let beyond = ctx.viewport(|v| {
            let widgets = v.prev_pass.widgets.layers().flat_map(|(_, all)| all);
            widgets.map(|w| w.rect.right()).fold(0., f32::max)
        });
        assert!(beyond <= WINDOW.x, "{page:?}: {beyond}");
    }
}

#[test]
fn the_end_of_a_schedule_is_seen_above_a_form_that_was_scrolled() {
    let w = Workspace::new("schedule-end-seen");
    let mut app = w.app();
    let ctx = test_context();
    let (_, path) = save(&app, 1, None);
    app.perform(Action::Refresh).unwrap();
    app.perform(Action::Pin(path)).unwrap();
    app.navigate(Page::Schedule);
    let low = vec2(1160., 460.);
    let shows = |app: &mut App, text: &str| {
        for _ in 0..3 {
            frame_at(app, &ctx, low, vec![]);
        }
        text_place(&frame_at(app, &ctx, low, vec![]), text)
    };
    let change = shows(&mut app, "Change model").unwrap();
    press_at(&mut app, &ctx, low, change.center());
    turn_wheel(&mut app, &ctx, low, -2000.);
    assert!(shows(&mut app, "Questions to repeat").is_none());
    (app.count, app.start_now) = (2, false);
    app.perform(Action::Arm).unwrap();
    assert!(shows(&mut app, "Questions to repeat").is_none());
    let end = "The schedule stopped. An example.";
    app.end_schedule(Box::new(|| end.into()), true);
    assert!(shows(&mut app, end).is_some());
    // Also when its snapshot was unpinned meanwhile, and there is no form.
    app.perform(Action::Arm).unwrap();
    app.perform(Action::Unpin).unwrap();
    app.navigate(Page::Schedule);
    app.end_schedule(Box::new(|| end.into()), true);
    assert!(shows(&mut app, "Check to repeat").is_some());
    assert!(shows(&mut app, end).is_some());
}

#[test]
fn runs_of_one_model_are_told_apart_by_their_time_in_any_room() {
    let w = Workspace::new("asked-when");
    let app = w.app();
    let ctx = test_context();
    let (_, path) = save(&app, 1, None);
    let mut entry = app.home.history(false).unwrap().entries.remove(0);
    assert_eq!(entry.path, path);
    entry.provider = Provider::Compatible.name().into();
    let mut lines = Vec::new();
    let mut output = ctx.run_ui(RawInput::default(), |ui| {
        for name in [
            None,
            Some("kind-notes"),
            Some("a-benchmark-with-a-long-name"),
        ] {
            entry.benchmark = name.map(str::to_owned);
            for width in [90., 140., 180., 600.] {
                lines.push(crate::pages::asked_when(ui, &entry, "18 min ago", width));
            }
        }
    });
    output.textures_delta.clear();
    for line in &lines {
        assert!(line.ends_with("·  18 min ago"), "{line}");
    }
    let whole = "a-benchmark-with-a-long-name  ·  Local OpenAI-compatible  ·  18 min ago";
    assert_eq!(lines.last().unwrap(), whole);
}
