//! What starting, stopping and leaving a run changes, and what it leaves alone.
use super::*;

const TALL: Vec2 = vec2(1160., 2400.);

/// The offline example, saved in the history of this workspace.
fn pair(app: &mut App) -> [PathBuf; 2] {
    let (a, b) = modelshot_engine::simulated(17).unwrap();
    let saved = [&a, &b].map(|record| app.home.save(record, None).unwrap());
    app.perform(Action::Refresh).unwrap();
    saved
}

fn baseline(app: &App) -> Option<&str> {
    app.baseline.as_ref().map(|b| b.entry.id.as_str())
}

/// Run the background work until the job is over.
pub(super) fn wait(app: &mut App) {
    let ctx = Context::default();
    let limit = Instant::now() + Duration::from_secs(60);
    while app.job.is_some() {
        app.tick(&ctx);
        assert!(Instant::now() < limit, "the run did not end");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A run without a worker, and the end of it that the test sends.
pub(super) fn pretend(app: &mut App, scheduled: bool) -> mpsc::Sender<Event> {
    let (sender, events) = mpsc::channel();
    if scheduled && let Some(timer) = &mut app.timer {
        let due = timer.clock.wait(Instant::now()).unwrap();
        assert!(timer.clock.start(Instant::now() + due));
    }
    app.job = Some(Job {
        events,
        cancel: Arc::new(false.into()),
        provider: Provider::Mock,
        scheduled,
        progress: 0,
        total: 12,
        waiting: None,
        base: None,
    });
    sender
}

fn arm(app: &mut App, path: PathBuf) {
    app.perform(Action::Pin(path)).unwrap();
    app.navigate(Page::Schedule);
    let ctx = test_context();
    visible(app, &ctx);
    app.perform(Action::Arm).unwrap();
}

#[test]
fn a_recheck_that_is_left_brings_the_earlier_baseline_back() {
    let w = Workspace::new("left-recheck");
    let mut app = w.app();
    let ctx = test_context();
    let [first, second] = pair(&mut app);
    app.perform(Action::Pin(first)).unwrap();
    let pinned = baseline(&app).unwrap().to_owned();
    for leave in ["Start new instead", "All checks", "Schedule"] {
        app.perform(Action::Open(second.clone())).unwrap();
        app.perform(Action::Recheck).unwrap();
        // Pressed twice, it still returns to what was there first.
        app.perform(Action::Recheck).unwrap();
        assert_ne!(baseline(&app), Some(pinned.as_str()));
        to_the_form(&mut app, &ctx);
        click(&mut app, &ctx, leave);
        assert_eq!(baseline(&app), Some(pinned.as_str()), "after {leave}");
        assert_eq!(w.app().baseline.unwrap().entry.id, pinned);
    }
    // The open snapshot is compared with the pin again, not with itself.
    let moved = |c: &Comparison| c.paired.iter().any(|p| p.before != p.after);
    assert!(app.comparison.as_ref().is_some_and(moved));

    // Without a pin there is none to come back to.
    app.perform(Action::Unpin).unwrap();
    app.perform(Action::Recheck).unwrap();
    to_the_form(&mut app, &ctx);
    click(&mut app, &ctx, "Start new instead");
    assert!(app.baseline.is_none() && app.comparison.is_none());
}

#[test]
fn a_recheck_that_runs_is_remembered_and_the_example_replaces_nothing() {
    let w = Workspace::new("recheck-baseline");
    let mut app = w.app();
    let [first, second] = pair(&mut app);
    app.perform(Action::Pin(first)).unwrap();
    app.perform(Action::Open(second)).unwrap();
    app.perform(Action::Recheck).unwrap();
    let chosen = baseline(&app).unwrap().to_owned();
    app.perform(Action::Capture).unwrap();
    wait(&mut app);
    assert_eq!(app.page, Page::Compare);
    assert_eq!(baseline(&app), Some(chosen.as_str()));
    app.navigate(Page::Snapshots);
    assert_eq!(baseline(&app), Some(chosen.as_str()));
    let again = w.app();
    assert_eq!(baseline(&again), Some(chosen.as_str()));
    // Nothing else comes back with it: no consent, no recheck form, no run.
    assert!(!again.editor.consent && !again.editor.execute && !again.editor.paired);
    assert!(again.job.is_none() && again.timer.is_none());

    // The example lives in a folder of its own. Rechecking it is for now.
    app.perform(Action::Demo).unwrap();
    app.perform(Action::Recheck).unwrap();
    app.perform(Action::Capture).unwrap();
    wait(&mut app);
    assert_ne!(baseline(&app), Some(chosen.as_str()));
    assert_eq!(baseline(&w.app()), Some(chosen.as_str()));
}

#[test]
fn a_run_made_by_hand_neither_stops_nor_fails_the_schedule() {
    let w = Workspace::new("schedule-survives");
    let mut app = w.app();
    let ctx = test_context();
    let [first, second] = pair(&mut app);
    arm(&mut app, first);

    let end = pretend(&mut app, false);
    click(&mut app, &ctx, "Stop");
    let page = visible(&mut app, &ctx);
    assert!(page.contains("Stopping…"), "{page}");
    // A simulation sends nothing, so nothing is in flight or billed.
    assert!(
        !page.contains("charge") && !page.contains("in flight"),
        "{page}"
    );
    end.send(Event::Done(Ok(second.clone()))).unwrap();
    app.tick(&ctx);
    assert!(app.job.is_none() && app.timer.is_some());
    let (text, error) = app.status.clone().unwrap();
    assert!(
        text.starts_with("Stopped. The answers that arrived"),
        "{text}"
    );
    assert!(!error);

    let end = pretend(&mut app, false);
    end.send(Event::Done(Err("No API key.".into()))).unwrap();
    app.tick(&ctx);
    assert_eq!(app.status, Some(("No API key.".into(), true)));
    assert!(app.timer.is_some());

    // Its own failure does end it, and the message says so.
    let end = pretend(&mut app, true);
    end.send(Event::Done(Err("No API key.".into()))).unwrap();
    app.tick(&ctx);
    assert!(app.timer.is_none());
    let stopped = "The schedule stopped. No API key.";
    assert_eq!(app.status, Some((stopped.into(), true)));

    arm(&mut app, second);
    app.navigate(Page::Schedule);
    click(&mut app, &ctx, "Stop schedule");
    assert!(app.timer.is_none());
    assert_eq!(app.status, Some(("Schedule stopped.".into(), false)));
}

#[test]
fn the_last_run_of_a_stopped_schedule_does_not_seem_to_stop_the_next_one() {
    let w = Workspace::new("next-schedule");
    let mut app = w.app();
    let ctx = test_context();
    let [first, second] = pair(&mut app);
    for next in [false, true] {
        arm(&mut app, first.clone());
        let end = pretend(&mut app, true);
        app.perform(Action::Stop).unwrap();
        if next {
            arm(&mut app, first.clone());
        }
        end.send(Event::Done(Ok(second.clone()))).unwrap();
        app.tick(&ctx);
        let (text, error) = app.status.clone().unwrap();
        assert_eq!(text.starts_with("Schedule stopped."), !next, "{text}");
        assert!(!error && app.timer.is_some() == next);
    }
}

#[test]
fn a_program_that_was_not_run_says_whether_it_was_allowed() {
    let w = Workspace::new("not-allowed");
    let mut app = w.app();
    let ctx = test_context();
    app.navigate(Page::New);
    app.editor.settings.code = true;
    app.perform(Action::Capture).unwrap();
    wait(&mut app);
    app.reading
        .open(Some(modelshot_engine::view::Filter::Ungraded), None);
    // High enough to paint the reason below a long program.
    frame_at(&mut app, &ctx, TALL, vec![]);
    let page = texts(frame_at(&mut app, &ctx, TALL, vec![])).join("\n");
    assert!(
        page.contains("Running code was not allowed for this check"),
        "{page}"
    );
    assert!(!page.contains("backend"), "{page}");
}

#[test]
fn an_answer_sheet_can_be_imported_with_permission_to_run_its_code() {
    let w = Workspace::new("sheet-code");
    let mut app = w.app();
    let ctx = test_context();
    app.navigate(Page::New);
    app.editor.provider = Provider::Manual;
    app.editor.name = "by hand".into();
    to_the_check(&mut app, &ctx);
    assert!(!app.editor.settings.code);
    let page = visible(&mut app, &ctx);
    assert!(
        page.contains("An answer sheet can include Rust submissions."),
        "{page}"
    );
    assert!(!app.editor.execute);
    click(
        &mut app,
        &ctx,
        "Run Rust submissions only with verified Docker limits",
    );
    assert!(app.editor.execute);
}

#[test]
fn a_recheck_with_a_simulation_and_a_real_model_promises_no_comparison() {
    let w = Workspace::new("mixed-recheck");
    let mut app = w.app();
    let ctx = test_context();
    let [first, _] = pair(&mut app);
    app.perform(Action::Open(first)).unwrap();
    app.perform(Action::Recheck).unwrap();
    to_the_form(&mut app, &ctx);
    app.editor.name = "flaky".into();
    let page = visible(&mut app, &ctx);
    assert!(
        page.contains("The result will compare two models."),
        "{page}"
    );
    app.editor.provider = Provider::Ollama;
    app.editor.name = "llama".into();
    let page = visible(&mut app, &ctx);
    assert!(
        page.contains("A simulation cannot be compared with a real check."),
        "{page}"
    );
    assert!(!page.contains("will compare"), "{page}");
}

/// Ask the window to close. True when it stays open.
fn close(app: &mut App, ctx: &Context) -> bool {
    let mut input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, WINDOW)),
        ..Default::default()
    };
    let window = input.viewports.get_mut(&egui::ViewportId::ROOT).unwrap();
    window.events.push(egui::ViewportEvent::Close);
    let mut output = ctx.run_ui(input, |ui| {
        app.tick(ui.ctx());
        app.frame(ui);
    });
    output.textures_delta.clear();
    let commands = &output.viewport_output[&egui::ViewportId::ROOT].commands;
    commands.contains(&egui::ViewportCommand::CancelClose)
}

#[derive(Debug)]
struct Dropped(PathBuf);

impl egui::DroppedFile for Dropped {
    fn path(&self) -> &std::path::Path {
        &self.0
    }
    fn bytes(&self) -> std::result::Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|e| e.to_string())
    }
}

fn drop_file(app: &mut App, ctx: &Context, path: &std::path::Path) {
    let mut input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, WINDOW)),
        ..Default::default()
    };
    input.dropped_files.push(Arc::new(Dropped(path.to_owned())));
    let mut output = ctx.run_ui(input, |ui| app.frame(ui));
    output.textures_delta.clear();
}

#[test]
fn closing_the_window_asks_before_it_loses_a_review() {
    let w = Workspace::new("close-unsaved");
    let mut app = w.app();
    let ctx = test_context();
    let [first, _] = pair(&mut app);
    assert!(!close(&mut app, &ctx));
    app.perform(Action::Open(first)).unwrap();
    let review = Action::PrepareReview("replay-001".into(), 1);
    app.perform(review).unwrap();
    // Nothing was entered, so nothing can be lost.
    assert!(!close(&mut app, &ctx));
    app.review.as_mut().unwrap().name = "Ana".into();
    assert!(close(&mut app, &ctx));
    let page = visible(&mut app, &ctx);
    assert!(
        page.contains("Your judgment of an answer is not saved yet."),
        "{page}"
    );
}

#[test]
fn escape_and_a_dropped_file_leave_a_written_review_alone() {
    let w = Workspace::new("keep-review");
    let mut app = w.app();
    let ctx = test_context();
    let [first, second] = pair(&mut app);
    app.perform(Action::Open(first)).unwrap();
    let open = app.current.as_ref().unwrap().entry.id.clone();
    let review = Action::PrepareReview("replay-001".into(), 1);
    app.perform(review).unwrap();
    app.review.as_mut().unwrap().name = "Ana".into();
    key(&mut app, &ctx, egui::Key::Escape);
    assert_eq!(app.review.as_ref().unwrap().name, "Ana");
    drop_file(&mut app, &ctx, &second);
    let form = app.review.as_ref().unwrap();
    assert_eq!(form.name, "Ana");
    assert!(form.error.as_ref().unwrap().contains("drop the file again"));
    assert_eq!(app.current.as_ref().unwrap().entry.id, open);
    click(&mut app, &ctx, "Cancel");
    assert!(app.review.is_none());
    drop_file(&mut app, &ctx, &second);
    assert_ne!(app.current.as_ref().unwrap().entry.id, open);
}

#[test]
fn the_example_gives_the_pinned_baseline_back() {
    let w = Workspace::new("example-pin");
    let mut app = w.app();
    let ctx = test_context();
    let [first, _] = pair(&mut app);
    app.perform(Action::Pin(first)).unwrap();
    let pinned = baseline(&app).unwrap().to_owned();
    app.action = Some(Action::Demo);
    frame(&mut app, &ctx, vec![]);
    statistics(&mut app);
    let page = visible(&mut app, &ctx);
    // The example keeps its own baseline while it is read.
    assert!(page.contains("Was 91.7%"), "{page}");
    assert_ne!(baseline(&app), Some(pinned.as_str()));
    click(&mut app, &ctx, "This check");
    click(&mut app, &ctx, "Compare");
    assert_ne!(baseline(&app), Some(pinned.as_str()));
    click(&mut app, &ctx, "All checks");
    assert_eq!(baseline(&app), Some(pinned.as_str()));

    // Without a pin of your own, that of the example does not stay behind.
    let w = Workspace::new("example-no-pin");
    let mut app = w.app();
    for _ in 0..2 {
        app.action = Some(Action::Demo);
        visible(&mut app, &ctx);
        assert!(app.comparison.is_some() && baseline(&app).is_some());
    }
    click(&mut app, &ctx, "All checks");
    assert_eq!(baseline(&app), None);
}

#[test]
fn a_click_on_the_open_baseline_does_not_compare_it_with_itself() {
    let w = Workspace::new("recent-baseline");
    let mut app = w.app();
    let ctx = test_context();
    let [first, _] = pair(&mut app);
    app.perform(Action::Pin(first.clone())).unwrap();
    app.perform(Action::Open(first)).unwrap();
    // The second snapshot is below it in the list, so this is the open one.
    for _ in 0..2 {
        frame(&mut app, &ctx, vec![]);
        click(&mut app, &ctx, "All correct");
        assert_eq!(app.page, Page::Inspect);
    }
}

#[test]
fn the_keyboard_scrolls_a_page_and_stays_in_the_file_dialog() {
    let w = Workspace::new("keyboard");
    let mut app = w.app();
    let ctx = test_context();
    built_in_pair(&mut app);
    key(&mut app, &ctx, egui::Key::Num4);
    let place = |app: &mut App| {
        frame(app, &ctx, vec![]);
        let output = frame(app, &ctx, vec![]);
        let found = output.shapes.iter().find_map(|s| match &s.shape {
            Shape::Text(t) if t.galley.text() == "Exact test" => Some(t.pos.y),
            _ => None,
        });
        found.unwrap_or(f32::MIN)
    };
    let top = place(&mut app);
    key(&mut app, &ctx, egui::Key::PageDown);
    assert!(place(&mut app) < top - 100.);
    key(&mut app, &ctx, egui::Key::Home);
    assert_eq!(place(&mut app), top);

    // Tab stays in the dialog, so Space cannot press what lies behind it.
    app.navigate(Page::New);
    for _ in 0..60 {
        // One of its buttons closes it.
        if app.picker.is_none() {
            app.perform(Action::Dialog(Picker::Open)).unwrap();
            frame(&mut app, &ctx, vec![]);
        }
        key(&mut app, &ctx, egui::Key::Tab);
        key(&mut app, &ctx, egui::Key::Space);
        assert!(app.job.is_none() && app.page == Page::New);
    }
}

#[test]
fn one_escape_closes_the_file_dialog_except_in_a_text_field() {
    let w = Workspace::new("dialog-escape");
    let mut app = w.app();
    let ctx = test_context();
    // How many buttons stand before the search depends on the disks and the
    // folders of the computer.
    let mut open = |stop: &dyn Fn(usize) -> bool| {
        app.perform(Action::Dialog(Picker::Open)).unwrap();
        frame(&mut app, &ctx, vec![]);
        let mut tabs = 0;
        while !stop(tabs) {
            key(&mut app, &ctx, egui::Key::Tab);
            tabs += 1;
            assert!(tabs < 300, "no text field in the dialog");
        }
        frame(&mut app, &ctx, vec![]);
        let writing = ctx.text_edit_focused();
        key(&mut app, &ctx, egui::Key::Escape);
        assert_eq!(app.picker.is_some(), writing, "after {tabs} times Tab");
        if writing {
            key(&mut app, &ctx, egui::Key::Escape);
            assert!(app.picker.is_none());
        }
        frame(&mut app, &ctx, vec![]);
        writing
    };
    let fields = (0..12).filter(|wanted| open(&|tabs| tabs == *wanted));
    assert!(fields.count() < 10, "hardly any button was tried");
    assert!(open(&|_| ctx.text_edit_focused()));
}

#[test]
fn a_refused_start_keeps_the_questions_that_were_reviewed() {
    let w = Workspace::new("refused-start");
    let mut app = w.app();
    app.editor.provider = Provider::Anthropic;
    app.editor.name = "any-model".into();
    let reviewed = app.editor.preview(None).unwrap().clone();
    // Without consent nothing starts, whatever keys the environment has.
    assert!(app.perform(Action::Capture).is_err());
    assert!(app.job.is_none());
    assert_eq!(app.editor.preview(None).unwrap(), &reviewed);

    // Neither does one that ends before anything was sent.
    app.editor.provider = Provider::Mock;
    app.editor.name = "perfect".into();
    let ctx = test_context();
    app.page = Page::Confirm { schedule: false };
    let events = pretend(&mut app, false);
    events
        .send(Event::Done(Err("Read-only file system".into())))
        .unwrap();
    visible(&mut app, &ctx);
    assert!(app.job.is_none());
    assert_eq!(app.editor.preview(None).unwrap(), &reviewed);

    // A run that leaves a snapshot uses them up.
    app.perform(Action::Capture).unwrap();
    wait(&mut app);
    assert_ne!(app.editor.preview(None).unwrap(), &reviewed);
}

#[test]
fn a_run_that_cannot_be_saved_leads_to_the_answers_it_kept() {
    let w = Workspace::new("unsaved-run");
    let mut app = w.app();
    let ctx = test_context();
    app.home.init().unwrap();
    app.page = Page::Confirm { schedule: false };
    let events = pretend(&mut app, false);
    let kept = app.home.snapshots().join("capture-1-1.pending");
    fs::write(&kept, "the first row").unwrap();
    events
        .send(Event::Done(Err("No space left on device".into())))
        .unwrap();
    let page = visible(&mut app, &ctx);
    assert_eq!(app.page, Page::Snapshots);
    assert_eq!(app.history.pending, [kept.as_path()]);
    for text in [
        "No space left on device. The answers were not saved",
        "A check was interrupted",
        "Recover offline",
    ] {
        assert!(page.contains(text), "{text} in {page}");
    }

    // Another failure without anything to recover stays where it happened.
    app.page = Page::Confirm { schedule: false };
    let events = pretend(&mut app, false);
    events
        .send(Event::Done(Err("the local server refused".into())))
        .unwrap();
    visible(&mut app, &ctx);
    assert_eq!(app.page, Page::Confirm { schedule: false });
    let (message, failed) = app.status.clone().unwrap();
    assert_eq!(
        (message.as_str(), failed),
        ("The local server refused.", true)
    );

    // Another window took care of the checkpoint.
    fs::remove_file(&kept).unwrap();
    app.navigate(Page::Snapshots);
    app.perform(Action::Recover(kept)).unwrap();
    let page = visible(&mut app, &ctx);
    assert!(page.contains("This check is no longer waiting."), "{page}");
    assert!(!page.contains("A check was interrupted"), "{page}");
}

#[test]
fn the_request_limit_takes_every_digit_while_its_notice_appears() {
    let w = Workspace::new("limit-digits");
    let mut app = w.app();
    let ctx = test_context();
    app.editor.provider = Provider::Compatible;
    app.editor.name = "local-model".into();
    app.page = Page::Confirm { schedule: false };
    click(&mut app, &ctx, "More options");
    click(&mut app, &ctx, "Full plan");
    for digit in ["1", "0"] {
        frame(&mut app, &ctx, vec![Input::Text(digit.into())]);
        frame(&mut app, &ctx, vec![]);
    }
    let page = visible(&mut app, &ctx);
    assert!(page.contains("PARTIAL"), "{page}");
    assert!(ctx.text_edit_focused());
    assert!(page.lines().any(|line| line == "10"), "{page}");
    for _ in 0..2 {
        key(&mut app, &ctx, egui::Key::Backspace);
    }
    assert!(!visible(&mut app, &ctx).contains("PARTIAL"));
    assert!(ctx.text_edit_focused());
}

#[test]
fn a_double_click_on_the_way_to_the_review_starts_nothing() {
    let w = Workspace::new("double-click");
    let mut app = w.app();
    let ctx = test_context();
    app.editor.name = "perfect".into();
    app.page = Page::Confirm { schedule: false };
    frame(&mut app, &ctx, vec![]);
    let output = frame(&mut app, &ctx, vec![]);
    let start = output
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            Shape::Text(t) if t.galley.text() == "Check now" => {
                Some(t.visual_bounding_rect().center())
            }
            _ => None,
        })
        .unwrap();
    app.page = Page::Schedule;
    frame(&mut app, &ctx, vec![]);
    // The first click opens the review and the second lands on its button.
    press_at(&mut app, &ctx, WINDOW, start);
    app.page = Page::Confirm { schedule: false };
    press_again(&mut app, &ctx, WINDOW, start);
    visible(&mut app, &ctx);
    assert!(app.job.is_none());
    // A click of its own starts the run.
    for _ in 0..60 {
        frame(&mut app, &ctx, vec![]);
    }
    press_at(&mut app, &ctx, WINDOW, start);
    visible(&mut app, &ctx);
    assert!(app.job.is_some() || app.current.is_some());
    wait(&mut app);
}

#[test]
fn a_built_in_size_brings_its_extra_tasks_and_seed_back() {
    let w = Workspace::new("built-in-again");
    let mut app = w.app();
    let editor = &mut app.editor;
    editor.settings.writing = true;
    editor.settings.difficulty = Some(3);
    editor.seed = "42".into();
    let before = editor.settings.clone();
    let pack = serde_json::from_str::<modelshot_core::bench::Pack>(include_str!(
        "../../../../examples/bbeh-30.modelshot-pack"
    ))
    .unwrap();
    // Another benchmark in between changes nothing about that.
    editor.use_pack(pack.clone());
    editor.use_pack(pack);
    assert!(!editor.settings.writing && editor.seed.is_empty());
    editor.use_preset(before.preset);
    assert_eq!((&editor.settings, editor.seed.as_str()), (&before, "42"));
}

#[test]
fn a_run_says_how_long_the_provider_makes_it_wait() {
    let w = Workspace::new("limited-run");
    let mut app = w.app();
    let ctx = test_context();
    let (sender, events) = mpsc::channel();
    app.job = Some(Job {
        events,
        cancel: Arc::new(false.into()),
        provider: Provider::Openrouter,
        scheduled: false,
        progress: 20,
        total: 50,
        waiting: None,
        base: None,
    });
    let link = Link {
        cancel: app.job.as_ref().unwrap().cancel.clone(),
        events: sender.clone(),
    };
    let shown = |app: &mut App| {
        app.poll(&ctx).unwrap();
        visible(app, &ctx)
    };
    let waits = "The provider limits requests. Resuming in ";
    assert!(!shown(&mut app).contains(waits));
    link.waits(Duration::from_secs(90));
    let page = shown(&mut app);
    assert!(page.contains(&format!("{waits}1:")), "{page}");
    assert!(page.contains("Answer 21 of 50"), "{page}");
    // A wait that is over says nothing, and neither does one that was stopped.
    link.waits(Duration::ZERO);
    assert!(shown(&mut app).contains(" elapsed"));
    link.waits(Duration::from_secs(90));
    assert!(shown(&mut app).contains(waits));
    sender.send(Event::Progress(21, 50)).unwrap();
    assert!(!shown(&mut app).contains(waits));
    link.waits(Duration::from_secs(90));
    link.cancel.store(true, Ordering::Release);
    assert!(link.stopped() && !shown(&mut app).contains(waits));
}

#[test]
fn answers_that_a_stop_leaves_out_are_not_counted() {
    let w = Workspace::new("stopped-count");
    let mut app = w.app();
    app.navigate(Page::New);
    app.editor.settings.preset = modelshot_core::bench::Preset::Thorough;
    app.editor.repeats = 10;
    app.perform(Action::Capture).unwrap();
    let job = app.job.take().unwrap();
    job.cancel.store(true, Ordering::Release);
    let (mut arrived, mut path) = (0, None);
    while path.is_none() {
        match job.events.recv().unwrap() {
            Event::Progress(i, _) => arrived = i,
            Event::Waits(_) => {}
            Event::Done(result) => path = Some(result.unwrap()),
        }
    }
    let record = Opened::load(path.unwrap()).unwrap();
    let run = record.study().unwrap().run().clone();
    let answers = run.observations.iter().map(|o| o.response.status);
    let cancelled = answers.filter(|s| *s == modelshot_core::study::Status::Cancelled);
    assert_eq!(arrived + cancelled.count(), run.observations.len());
    assert!(arrived < run.observations.len());
}

#[test]
fn one_escape_leaves_a_save_dialog_that_was_only_opened() {
    let w = Workspace::new("save-escape");
    let mut app = w.app();
    let ctx = test_context();
    let open = |app: &mut App| {
        app.perform(Action::Dialog(Picker::Prepare)).unwrap();
        for _ in 0..3 {
            frame(app, &ctx, vec![]);
        }
        assert!(ctx.text_edit_focused());
    };
    open(&mut app);
    key(&mut app, &ctx, egui::Key::Escape);
    assert!(app.picker.is_none());
    // What was typed is worth a second one.
    let composed = egui::ImeEvent::Commit("名前".into());
    for typed in [Input::Text("my".into()), Input::Ime(composed)] {
        open(&mut app);
        frame(&mut app, &ctx, vec![typed]);
        key(&mut app, &ctx, egui::Key::Escape);
        assert!(app.picker.is_some());
        key(&mut app, &ctx, egui::Key::Escape);
        assert!(app.picker.is_none());
    }
}
