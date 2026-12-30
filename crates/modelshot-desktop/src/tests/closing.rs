//! What closing the window would end or lose, and the question about it.
use super::*;
use egui::{Key, ViewportCommand, ViewportEvent, ViewportId};
use modelshot_engine::draft::Pasted;
use std::sync::mpsc::Sender;

/// Ask the window to close, and return what is asked of the window. Nothing
/// is painted, as when the next request comes before the next picture.
fn request(app: &mut App, ctx: &Context) -> Vec<ViewportCommand> {
    let mut input = RawInput::default();
    let window = input.viewports.get_mut(&ViewportId::ROOT).unwrap();
    window.events.push(ViewportEvent::Close);
    ticked(app, ctx, input)
}

/// One step without a request.
fn step(app: &mut App, ctx: &Context) -> Vec<ViewportCommand> {
    ticked(app, ctx, RawInput::default())
}

fn ticked(app: &mut App, ctx: &Context, input: RawInput) -> Vec<ViewportCommand> {
    let mut output = ctx.run_ui(input, |ui| app.tick(ui.ctx()));
    output.textures_delta.clear();
    output.viewport_output[&ViewportId::ROOT].commands.clone()
}

/// The same as a request. True when the window stays open.
fn stays(app: &mut App, ctx: &Context) -> bool {
    let asked = request(app, ctx);
    asked.contains(&ViewportCommand::CancelClose)
}

/// Let the question stand long enough to be read.
fn wait(app: &mut App) {
    let since = Instant::now().checked_sub(shell::READ);
    match &mut app.shell.closing {
        Some(Closing::Asked(seen @ Some(_))) => *seen = since,
        other => panic!("nothing on the screen to read: {other:?}"),
    }
}

fn arm(app: &mut App) {
    let (a, _) = modelshot_engine::simulated(4).unwrap();
    let path = app.home.save(&a, None).unwrap();
    app.perform(Action::Refresh).unwrap();
    app.perform(Action::Pin(path)).unwrap();
    app.edit_recheck(&a);
    app.perform(Action::Arm).unwrap();
}

/// A run whose worker is this test.
fn busy(app: &mut App, scheduled: bool) -> (Sender<Event>, Arc<AtomicBool>) {
    let (sender, events) = mpsc::channel();
    let cancel = Arc::new(AtomicBool::new(false));
    if scheduled && let Some(timer) = &mut app.timer {
        let due = timer.clock.wait(Instant::now()).unwrap();
        assert!(timer.clock.start(Instant::now() + due));
    }
    app.job = Some(Job {
        events,
        cancel: Arc::clone(&cancel),
        scheduled,
        provider: Provider::Mock,
        progress: 1,
        total: 4,
        waiting: None,
        base: None,
    });
    (sender, cancel)
}

/// A file as the window hands it over.
#[derive(Debug)]
struct Fallen(PathBuf);

impl egui::DroppedFile for Fallen {
    fn path(&self) -> &std::path::Path {
        &self.0
    }

    fn bytes(&self) -> std::result::Result<Vec<u8>, String> {
        fs::read(&self.0).map_err(|e| e.to_string())
    }
}

fn write(app: &mut App, ctx: &Context) {
    app.write_benchmark();
    click(app, ctx, "Edit an example");
    app.library.draft.as_mut().unwrap().content.name = "Mine".into();
}

#[test]
fn a_draft_is_never_lost_in_silence() {
    let w = Workspace::new("close-draft");
    let mut app = w.app();
    let ctx = test_context();
    assert!(!stays(&mut app, &ctx));
    write(&mut app, &ctx);
    let draft = app.library.draft.as_mut().unwrap();
    let name = std::mem::replace(&mut draft.content.name, "Everyday questions".into());
    // The example as it came can be had again.
    assert!(!app.library.draft.as_ref().unwrap().changed());
    assert!(!stays(&mut app, &ctx));
    app.library.draft.as_mut().unwrap().content.name = name;
    // The question comes where the person is, and names what it is about.
    click(&mut app, &ctx, "All checks");
    assert!(stays(&mut app, &ctx));
    let page = visible(&mut app, &ctx);
    assert!(page.contains("Close Modelshot?"), "{page}");
    let fact = "Your question set “Mine” is not saved yet.";
    assert!(page.contains(fact), "{page}");
    click(&mut app, &ctx, "Keep it open");
    assert_eq!(app.page, Page::Snapshots);
    assert!(app.library.draft.as_ref().unwrap().changed());
    assert!(stays(&mut app, &ctx));
    frame(&mut app, &ctx, vec![]);
    wait(&mut app);
    assert!(!stays(&mut app, &ctx));
}

/// A Mac ends the program without a word to the window, for example with Cmd+Q.
#[test]
fn a_draft_comes_back_after_an_end_without_a_question() {
    let w = Workspace::new("quit-draft");
    let ctx = test_context();
    let left = || {
        let names = fs::read_dir(&w.0).unwrap().flatten();
        let names = names.map(|e| e.file_name().into_string().unwrap());
        let names = names.filter(|n| n.ends_with("benchmark.json"));
        names.collect::<Vec<_>>()
    };
    let mut app = w.app();
    app.leave_draft();
    write(&mut app, &ctx);
    let draft = app.library.draft.as_mut().unwrap();
    draft.content.questions[0].id = "trains".into();
    draft.content.questions[1].selected = false;
    draft.waits_again(Pasted {
        text: "What is 2 + 2?\t4".into(),
        csv: false,
        finish: false,
        name: "sums.tsv".into(),
    });
    let (content, waits) = (draft.content.clone(), draft.waits());
    assert!(waits.is_some());
    app.leave_draft();
    assert_eq!(left(), ["unsaved-benchmark.json"]);
    drop(app);

    // Neither the check of the window nor a file to open uses it up.
    assert!(
        App::opened(Home(w.0.clone()))
            .unwrap()
            .library
            .draft
            .is_none()
    );
    let file = w.0.join("missing");
    let other = App::from_home(Home(w.0.clone()), Some(file)).unwrap();
    assert!(other.library.draft.is_none());
    let (text, bad) = other.status.unwrap();
    assert!(
        bad && text.ends_with("start Modelshot without a file."),
        "{text}"
    );
    assert_eq!(left().len(), 1);

    // Everything is there, also after a second time.
    let again = w.app();
    again.leave_draft();
    drop(again);
    let mut app = w.app();
    let page = visible(&mut app, &ctx);
    assert!(page.contains("Here it is again."), "{page}");
    let draft = app.library.draft.as_ref().unwrap();
    assert_eq!((&draft.content, draft.waits()), (&content, waits));
    assert_eq!(left(), [""; 0]);
    // It is still not saved, so an ordinary close asks.
    assert!(stays(&mut app, &ctx));
    app.leave_draft();
    assert_eq!(left().len(), 1, "nobody has answered the question");
    drop(app);

    let mut app = w.app();
    assert!(stays(&mut app, &ctx));
    frame(&mut app, &ctx, vec![]);
    wait(&mut app);
    assert!(!stays(&mut app, &ctx));
    app.leave_draft();
    assert_eq!(left(), [""; 0], "its author let it go");
    drop(app);

    // A file that cannot be read says so once.
    fs::write(w.0.join("unsaved-benchmark.json"), "{").unwrap();
    let app = w.app();
    let (text, bad) = app.status.clone().unwrap();
    assert!(bad && text.contains("unreadable-benchmark.json"), "{text}");
    assert_eq!(left(), ["unreadable-benchmark.json"]);
    assert!(w.app().status.is_none());
}

#[test]
fn text_that_was_only_pasted_comes_back_too() {
    let w = Workspace::new("quit-paste");
    let ctx = test_context();
    let mut app = w.app();
    let (a, _) = modelshot_engine::simulated(4).unwrap();
    let path = app.home.save(&a, None).unwrap();
    app.home.pin(Some(a.id())).unwrap();
    app.write_benchmark();
    click(&mut app, &ctx, "Edit an example");
    let pasted = Pasted {
        text: "Capital of Peru?,Lima".into(),
        csv: true,
        finish: true,
        name: String::new(),
    };
    let draft = app.library.draft.as_mut().unwrap();
    draft.waits_again(pasted.clone());
    assert!(!draft.written());
    app.leave_draft();
    drop(app);
    fs::remove_file(path).unwrap();

    // The baseline is gone as well, and that is said only this once.
    let mut app = w.app();
    let (text, bad) = app.status.clone().unwrap();
    assert!(bad && text.starts_with("The check that new ones are compared with is missing"));
    assert!(text.ends_with("Here it is again."), "{text}");
    let draft = app.library.draft.as_ref().unwrap();
    assert_eq!(draft.waits(), Some(pasted));
    assert!(!draft.written() && draft.changed());
    assert!(visible(&mut app, &ctx).contains("Capital of Peru?"));
}

#[test]
fn a_key_in_the_pasted_text_costs_no_question() {
    let w = Workspace::new("quit-key");
    let ctx = test_context();
    let mut app = w.app();
    write(&mut app, &ctx);
    let key = "sk-ant-synthetic-000111222333";
    app.connections.enter(Provider::Anthropic, key);
    let draft = app.library.draft.as_mut().unwrap();
    draft.waits_again(Pasted {
        text: format!("What is 2 + 2?\t{key}"),
        csv: false,
        finish: true,
        name: String::new(),
    });
    app.leave_draft();
    drop(app);
    let file = fs::read_to_string(w.0.join("unsaved-benchmark.json")).unwrap();
    assert!(!file.contains("2 + 2") && !file.contains(key));
    let app = w.app();
    let draft = app.library.draft.as_ref().unwrap();
    assert_eq!(draft.content.name, "Mine");
    assert_eq!(draft.waits(), None);
    let (text, bad) = app.status.clone().unwrap();
    assert!(!bad && text.contains("not kept, because it may hold an API key"));
}

#[test]
fn drafts_of_two_windows_come_back_in_their_order() {
    let w = Workspace::new("quit-two");
    let ctx = test_context();
    let mut windows = [w.app(), w.app()];
    for (app, name) in windows.iter_mut().zip(["First", "Second"]) {
        write(app, &ctx);
        app.library.draft.as_mut().unwrap().content.name = name.into();
        app.leave_draft();
        // Some file systems only tell the times of files apart after a while.
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let more = "There is also an unsaved question set.";
    for (name, another) in [("First", true), ("Second", false)] {
        let app = w.app();
        assert_eq!(app.library.draft.as_ref().unwrap().content.name, name);
        let (text, _) = app.status.clone().unwrap();
        assert_eq!(text.contains(more), another, "{text}");
    }

    // A newer version may have written what this one does not know.
    windows[0].leave_draft();
    let path = w.0.join("unsaved-benchmark.json");
    let text = fs::read_to_string(&path).unwrap();
    fs::write(&path, text.replacen('{', "{\"later\":1,", 1)).unwrap();
    assert!(w.app().library.draft.is_none());
    assert!(w.0.join("unreadable-benchmark.json").exists());
}

#[test]
fn an_open_list_does_not_cover_the_question() {
    let w = Workspace::new("close-over-list");
    let mut app = w.app();
    let ctx = test_context();
    write(&mut app, &ctx);
    let (a, b) = modelshot_engine::simulated(4).unwrap();
    for record in [a, b] {
        app.home.save(&record, None).unwrap();
    }
    app.perform(Action::Refresh).unwrap();
    app.navigate(Page::Compare);
    let list = evidence::places(&mut app, &ctx, "Select a saved check")[0];
    press_at(&mut app, &ctx, WINDOW, list);
    for _ in 0..4 {
        frame(&mut app, &ctx, vec![]);
    }
    assert!(egui::Popup::is_any_open(&ctx));
    let front = ctx.layer_id_at(list + vec2(0., 60.)).unwrap();
    // With a picture: egui closes a list that a frame does not show.
    let mut input = RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, WINDOW)),
        ..Default::default()
    };
    let window = input.viewports.get_mut(&ViewportId::ROOT).unwrap();
    window.events.push(ViewportEvent::Close);
    let mut output = ctx.run_ui(input, |ui| {
        app.tick(ui.ctx());
        app.frame(ui);
    });
    output.textures_delta.clear();
    let answer = place(&mut app, &ctx, "Keep it open");
    assert!(egui::Popup::is_any_open(&ctx));
    let question = ctx.layer_id_at(answer).unwrap();
    assert_ne!(question, front);
    let order: Vec<_> = ctx.memory(|m| m.layer_ids().collect());
    let at = |layer| order.iter().position(|l| *l == layer).unwrap();
    assert!(at(question) > at(front), "{order:?}");
    click(&mut app, &ctx, "Keep it open");
    assert!(app.shell.closing.is_none());
}

#[test]
fn a_double_click_on_the_close_button_is_not_an_answer() {
    let w = Workspace::new("close-double");
    let mut app = w.app();
    let ctx = test_context();
    write(&mut app, &ctx);
    assert!(stays(&mut app, &ctx));
    assert!(stays(&mut app, &ctx), "nobody has seen the question yet");
    frame(&mut app, &ctx, vec![]);
    // Neither are keys that repeat because someone holds them down.
    for _ in 0..3 {
        assert!(stays(&mut app, &ctx), "it was there for a moment only");
        frame(&mut app, &ctx, vec![]);
    }
    wait(&mut app);
    assert!(!stays(&mut app, &ctx));
}

#[test]
fn text_on_the_spreadsheet_page_is_not_lost_either() {
    let w = Workspace::new("close-paste");
    let mut app = w.app();
    let ctx = test_context();
    app.write_benchmark();
    click(&mut app, &ctx, "Paste questions from a spreadsheet");
    frame(&mut app, &ctx, vec![]);
    assert!(!stays(&mut app, &ctx));
    frame(&mut app, &ctx, vec![]);
    let cells = "Capital of France?\tParis\nCapital of Italy?\tRome";
    frame(&mut app, &ctx, vec![Input::Paste(cells.into())]);
    assert!(stays(&mut app, &ctx));
    let page = visible(&mut app, &ctx);
    let fact = "The question set you are writing is not saved yet.";
    assert!(page.contains(fact), "{page}");
    key(&mut app, &ctx, Key::Escape);
    assert!(visible(&mut app, &ctx).contains("2 questions found"));

    // The way back asks as well, on the same page.
    click(&mut app, &ctx, "Back");
    let page = visible(&mut app, &ctx);
    assert!(page.contains("Discard unsaved changes?"), "{page}");
    assert!(page.contains("2 questions found"), "{page}");
    click(&mut app, &ctx, "Keep editing");
    click(&mut app, &ctx, "Add 2 questions");
    // From a benchmark with questions it leads back to them, and the text
    // is there again the next time.
    click(&mut app, &ctx, "Paste from a spreadsheet");
    frame(&mut app, &ctx, vec![]);
    frame(&mut app, &ctx, vec![Input::Paste("One more?\tYes".into())]);
    click(&mut app, &ctx, "Back");
    assert!(visible(&mut app, &ctx).contains("New question set"));
    click(&mut app, &ctx, "Paste from a spreadsheet");
    assert!(visible(&mut app, &ctx).contains("1 question found"));
}

#[test]
fn rows_that_wait_behind_the_form_are_asked_about_and_never_dropped() {
    let w = Workspace::new("close-waiting");
    let mut app = w.app();
    let ctx = test_context();
    app.write_benchmark();
    click(&mut app, &ctx, "Short answers");
    click(&mut app, &ctx, "Paste from a spreadsheet");
    frame(&mut app, &ctx, vec![]);
    let cells = "Capital of France?\tParis\nCapital of Italy?\tRome";
    frame(&mut app, &ctx, vec![Input::Paste(cells.into())]);
    // Back twice, as with a double click, does not lose them.
    click(&mut app, &ctx, "Back");
    let waiting = "2 pasted questions are not added yet.";
    assert!(visible(&mut app, &ctx).contains(waiting));
    click(&mut app, &ctx, "Back");
    assert!(visible(&mut app, &ctx).contains("Discard unsaved changes?"));
    click(&mut app, &ctx, "Keep editing");
    assert!(stays(&mut app, &ctx));
    click(&mut app, &ctx, "Keep it open");

    // Neither does saving what stands in the form.
    let draft = app.library.draft.as_mut().unwrap();
    draft.content.name = "Quiz".into();
    draft.content.questions[0].versions[0].prompt = "Capital of Spain?".into();
    draft.content.questions[0].versions[0].reference = "Madrid".into();
    click(&mut app, &ctx, "Save question set");
    let page = visible(&mut app, &ctx);
    let left = format!("1 problem to fix before saving. {waiting}");
    assert!(page.contains(&left), "{page}");
    assert!(app.home.library().unwrap().is_empty());

    // A file does not take their place.
    let file = w.0.join("more.csv");
    fs::write(&file, "Capital of Peru?;Lima\n").unwrap();
    let error = app.dropped(file).unwrap_err().to_string();
    assert!(error.contains("A file would replace them"), "{error}");
    click(&mut app, &ctx, "Show");
    assert!(visible(&mut app, &ctx).contains("2 questions found"));
    click(&mut app, &ctx, "Choose a CSV file…");
    assert!(app.picker.is_none() && app.status.as_ref().unwrap().1);

    // Either answer lets it go on.
    click(&mut app, &ctx, "Back");
    click(&mut app, &ctx, "Discard");
    assert!(!visible(&mut app, &ctx).contains("not added yet"));
    // What the file was refused for is gone too.
    assert!(app.status.is_none());
    click(&mut app, &ctx, "Save question set");
    assert_eq!(app.home.library().unwrap().len(), 1);
}

#[test]
fn adding_the_rows_answers_the_question_whether_to_leave() {
    let w = Workspace::new("close-added");
    let mut app = w.app();
    let ctx = test_context();
    app.write_benchmark();
    click(&mut app, &ctx, "Paste questions from a spreadsheet");
    frame(&mut app, &ctx, vec![]);
    let cells = "Capital of France?\tParis\nCapital of Italy?\tRome";
    frame(&mut app, &ctx, vec![Input::Paste(cells.into())]);
    click(&mut app, &ctx, "Back");
    assert!(visible(&mut app, &ctx).contains("Discard unsaved changes?"));
    click(&mut app, &ctx, "Add 2 questions");
    assert!(!visible(&mut app, &ctx).contains("Discard unsaved changes?"));
    // Save shows what is missing, also after a way back that was not taken.
    click(&mut app, &ctx, "Back");
    assert!(visible(&mut app, &ctx).contains("Discard unsaved changes?"));
    click(&mut app, &ctx, "Save question set");
    let page = visible(&mut app, &ctx);
    assert!(page.contains("1 problem to fix"), "{page}");
}

#[test]
fn a_key_that_answers_the_question_leaves_the_judgment_below() {
    let w = Workspace::new("close-escape");
    let mut app = w.app();
    let ctx = test_context();
    app.perform(Action::Demo).unwrap();
    app.page = Page::Inspect;
    app.perform(Action::PrepareReview("replay-001".into(), 1))
        .unwrap();
    app.review.as_mut().unwrap().marks[0].evidence = "It forgets the second bus.".into();
    assert!(stays(&mut app, &ctx));
    frame(&mut app, &ctx, vec![]);
    for _ in 0..3 {
        key(&mut app, &ctx, Key::Escape);
    }
    assert!(app.shell.closing.is_none());
    let form = app.review.as_ref().expect("the judgment is kept");
    assert_eq!(form.marks[0].evidence, "It forgets the second bus.");
    assert!(visible(&mut app, &ctx).contains("choose Cancel to discard it"));
}

#[test]
fn a_run_by_hand_that_fails_leaves_the_schedule() {
    let w = Workspace::new("close-manual-fails");
    let mut app = w.app();
    let ctx = test_context();
    arm(&mut app);
    app.page = Page::Snapshots;
    for (scheduled, goes_on) in [(false, true), (true, false)] {
        let (worker, _) = busy(&mut app, scheduled);
        let why = "The disk is full.";
        worker.send(Event::Done(Err(why.into()))).unwrap();
        step(&mut app, &ctx);
        assert!(app.status.as_ref().unwrap().0.contains(why));
        assert_eq!(app.timer.is_some(), goes_on);
    }
}

#[test]
fn a_schedule_ends_only_with_an_answer() {
    let w = Workspace::new("close-schedule");
    let mut app = w.app();
    let ctx = test_context();
    arm(&mut app);
    app.page = Page::Schedule;
    let asked = request(&mut app, &ctx);
    // A minimized window could not show the question.
    for wanted in [
        ViewportCommand::CancelClose,
        ViewportCommand::Minimized(false),
        ViewportCommand::Focus,
    ] {
        assert!(asked.contains(&wanted), "{wanted:?} in {asked:?}");
    }
    let page = visible(&mut app, &ctx);
    assert!(page.contains("Close Modelshot?"), "{page}");
    assert!(
        page.contains("This ends the schedule. 7 checks are left."),
        "{page}"
    );
    // The sign for help stands beside the title, not below it.
    let title = help::find(&mut app, &ctx, WINDOW, "Close Modelshot?");
    let sign = crate::help::targets(&ctx).into_iter().find(|t| {
        t.kind == crate::help::Kind::Sign && t.topic == Topic::Closing && t.rect.left() > 0.
    });
    let sign = sign.unwrap().rect;
    assert!(
        title.y_range().contains(sign.center().y) && sign.left() > title.right(),
        "{sign:?} beside {title:?}"
    );
    key(&mut app, &ctx, Key::Escape);
    assert!(app.timer.is_some() && app.shell.closing.is_none());

    // It asks again the next time, and "Close" is an answer at once.
    assert!(stays(&mut app, &ctx));
    frame(&mut app, &ctx, vec![]);
    click(&mut app, &ctx, "Close");
    assert!(app.timer.is_some(), "the window has not closed yet");
    assert!(!stays(&mut app, &ctx));
    assert!(app.timer.is_none());
}

#[test]
fn a_run_by_hand_is_not_stopped_without_a_question() {
    let w = Workspace::new("close-manual");
    let mut app = w.app();
    let ctx = test_context();
    let (worker, cancel) = busy(&mut app, false);
    let stopped = || cancel.load(Ordering::Acquire);
    assert!(stays(&mut app, &ctx));
    let page = visible(&mut app, &ctx);
    let fact = "This stops the check. The answers that have arrived are saved.";
    assert!(page.contains(fact), "{page}");
    click(&mut app, &ctx, "Keep it open");
    assert!(!stopped() && app.shell.closing.is_none());

    // The yes also covers a schedule. Nobody has to close it again.
    arm(&mut app);
    assert!(stays(&mut app, &ctx));
    let page = visible(&mut app, &ctx);
    let end = "This ends the schedule. 7 checks are left.";
    assert!(page.contains(fact) && page.contains(end), "{page}");
    click(&mut app, &ctx, "Close");
    assert!(stays(&mut app, &ctx) && stopped() && app.timer.is_none());
    let page = visible(&mut app, &ctx);
    assert!(page.contains("Then the window closes by itself."), "{page}");
    let (record, _) = modelshot_engine::simulated(5).unwrap();
    let path = app.home.save(&record, None).unwrap();
    worker.send(Event::Done(Ok(path))).unwrap();
    let commands = step(&mut app, &ctx);
    assert!(commands.contains(&ViewportCommand::Close), "{commands:?}");
    assert!(!stays(&mut app, &ctx));
}

#[test]
fn a_request_that_hangs_does_not_hold_the_window() {
    let w = Workspace::new("close-hang");
    let mut app = w.app();
    let ctx = test_context();
    let (_worker, cancel) = busy(&mut app, false);
    // Stopped already, so there is nothing left to ask.
    app.perform(Action::Stop).unwrap();
    assert!(stays(&mut app, &ctx) && cancel.load(Ordering::Acquire));
    frame(&mut app, &ctx, vec![]);
    // The cross alone is no way out of it, because it may be a double click.
    assert!(stays(&mut app, &ctx));
    frame(&mut app, &ctx, vec![]);
    click(&mut app, &ctx, "Close now");
    assert!(!stays(&mut app, &ctx) && app.job.is_some());
}

#[test]
fn a_yes_during_a_scheduled_run_closes_when_its_answer_is_saved() {
    let w = Workspace::new("close-later");
    let mut app = w.app();
    let ctx = test_context();
    arm(&mut app);
    app.page = Page::Snapshots;
    let (worker, cancel) = busy(&mut app, true);
    assert!(stays(&mut app, &ctx));
    frame(&mut app, &ctx, vec![]);
    click(&mut app, &ctx, "Close");
    assert!(stays(&mut app, &ctx) && cancel.load(Ordering::Acquire));
    let page = visible(&mut app, &ctx);
    assert!(page.contains("Closing Modelshot"), "{page}");
    assert!(
        page.contains("The request in progress ends first"),
        "{page}"
    );
    assert!(!step(&mut app, &ctx).contains(&ViewportCommand::Close));

    let (record, _) = modelshot_engine::simulated(5).unwrap();
    let path = app.home.save(&record, None).unwrap();
    worker.send(Event::Done(Ok(path))).unwrap();
    let commands = step(&mut app, &ctx);
    assert!(commands.contains(&ViewportCommand::Close), "{commands:?}");
    assert!(!stays(&mut app, &ctx));
}

#[test]
fn a_run_that_could_not_be_saved_keeps_the_window_open_to_say_so() {
    let w = Workspace::new("close-failed");
    let mut app = w.app();
    let ctx = test_context();
    arm(&mut app);
    let (worker, _) = busy(&mut app, true);
    app.shell.closing = Some(Closing::Sure);
    assert!(stays(&mut app, &ctx));
    app.page = Page::Snapshots;
    let why = "The disk is full.";
    worker.send(Event::Done(Err(why.into()))).unwrap();
    let commands = step(&mut app, &ctx);
    assert!(!commands.contains(&ViewportCommand::Close), "{commands:?}");
    assert!(visible(&mut app, &ctx).contains(why));
    assert!(app.shell.closing.is_none());
}

#[test]
fn a_judgment_in_progress_is_kept_until_it_is_let_go() {
    let w = Workspace::new("close-review");
    let mut app = w.app();
    let ctx = test_context();
    app.perform(Action::Demo).unwrap();
    app.page = Page::Inspect;
    app.perform(Action::PrepareReview("replay-001".into(), 1))
        .unwrap();
    // An empty form is nothing to lose.
    assert!(!stays(&mut app, &ctx));
    let form = app.review.as_mut().unwrap();
    form.marks[0].evidence = "It forgets the second bus.".into();
    assert!(stays(&mut app, &ctx));
    let page = visible(&mut app, &ctx);
    assert!(
        page.contains("Your judgment of an answer is not saved yet."),
        "{page}"
    );
    assert!(!page.contains("Save review"), "{page}");
    key(&mut app, &ctx, Key::Escape);
    let page = visible(&mut app, &ctx);
    assert!(page.contains("It forgets the second bus."), "{page}");
    assert!(page.contains("Save review"), "{page}");

    // A file that falls on the window does not take its place.
    let file = w.0.join("capitals.csv");
    fs::write(&file, "Capital of Spain?;Madrid\n").unwrap();
    let mut input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, window::OPENING)),
        ..Default::default()
    };
    input.dropped_files.push(Arc::new(Fallen(file)));
    let mut output = ctx.run_ui(input, |ui| app.frame(ui));
    output.textures_delta.clear();
    let page = visible(&mut app, &ctx);
    assert!(page.contains("It forgets the second bus."), "{page}");
    assert!(
        page.contains("Save or cancel the review of the answer, then drop the file again."),
        "{page}"
    );
    assert!(app.library.draft.is_none());
}

#[test]
fn a_publication_that_someone_began_is_not_lost_in_silence() {
    let w = Workspace::new("close-publication");
    let mut app = w.app();
    let ctx = test_context();
    let pack = include_str!("../../../../examples/bbeh-30.modelshot-pack");
    let pack: modelshot_core::bench::Pack = serde_json::from_str(pack).unwrap();
    let mut other = pack.clone();
    other.name = "Another one".into();
    app.publish(pack.clone());
    // Nobody has written anything yet.
    assert!(!stays(&mut app, &ctx));
    let form = app.market.desk.form.as_mut().unwrap();
    form.entitle("My questions");
    // It also counts while the form of another benchmark is open.
    app.publish(other);
    app.page = Page::Snapshots;
    assert!(stays(&mut app, &ctx));
    let page = visible(&mut app, &ctx);
    assert!(page.contains("You have an unsent publication."), "{page}");
    click(&mut app, &ctx, "Keep it open");
    app.publish(pack);
    let form = app.market.desk.form.as_ref().unwrap();
    assert_eq!(form.facts().0, "My questions");
    assert!(stays(&mut app, &ctx));
    frame(&mut app, &ctx, vec![]);
    wait(&mut app);
    assert!(!stays(&mut app, &ctx));
}

#[test]
fn a_draft_and_a_schedule_are_in_the_same_question() {
    let w = Workspace::new("close-both");
    let mut app = w.app();
    let ctx = test_context();
    arm(&mut app);
    write(&mut app, &ctx);
    assert!(stays(&mut app, &ctx));
    let page = visible(&mut app, &ctx);
    assert!(page.contains("“Mine” is not saved yet."), "{page}");
    assert!(page.contains("This ends the schedule."), "{page}");
    wait(&mut app);
    assert!(!stays(&mut app, &ctx) && app.timer.is_none());
}

#[test]
fn nothing_covers_the_question() {
    let w = Workspace::new("close-covered");
    let mut app = w.app();
    let ctx = test_context();
    arm(&mut app);
    let covers: [fn(&mut App); 4] = [
        |app| app.take_tour().unwrap(),
        |app| app.shell.dialog = Some(overlay::Dialog::Keys),
        |app| app.shell.jump = Some(Default::default()),
        |app| app.action = Some(Action::Dialog(Picker::Open)),
    ];
    for (i, cover) in covers.into_iter().enumerate() {
        cover(&mut app);
        frame(&mut app, &ctx, vec![]);
        frame(&mut app, &ctx, vec![]);
        assert!(stays(&mut app, &ctx));
        click(&mut app, &ctx, "Keep it open");
        assert!(app.shell.closing.is_none(), "cover {i}");
        assert!(app.shell.tour.is_none() && app.picker.is_none());
        assert!(!app.shell.covers(), "cover {i}");
        assert!(app.timer.is_some());
    }
}

#[test]
fn whoever_was_writing_goes_on_once_the_question_is_answered() {
    let w = Workspace::new("closing-cursor");
    let mut app = w.app();
    let ctx = test_context();
    app.write_benchmark();
    click(&mut app, &ctx, "Short answers");
    let mut written = String::new();
    let mut go_on = |app: &mut App, letter: &str| {
        for _ in 0..3 {
            frame(app, &ctx, vec![]);
        }
        frame(app, &ctx, vec![Input::Text(letter.into())]);
        written += letter;
        let draft = app.library.draft.as_ref().unwrap();
        assert_eq!(draft.content.name, written);
    };
    go_on(&mut app, "a");
    for (letter, answer) in [("b", "Escape"), ("c", "Keep it open")] {
        assert!(stays(&mut app, &ctx));
        frame(&mut app, &ctx, vec![]);
        frame(&mut app, &ctx, vec![Input::Text("lost".into())]);
        if answer == "Escape" {
            key(&mut app, &ctx, Key::Escape);
        } else {
            click(&mut app, &ctx, answer);
        }
        assert_eq!(app.shell.closing, None);
        go_on(&mut app, letter);
    }
    // The same for a list or a dialog that was opened on the way.
    app.shell.dialog = Some(crate::overlay::Dialog::Keys);
    frame(&mut app, &ctx, vec![]);
    frame(&mut app, &ctx, vec![]);
    key(&mut app, &ctx, Key::Escape);
    assert!(app.shell.dialog.is_none());
    go_on(&mut app, "d");
}

#[test]
fn an_open_form_comes_back_after_the_question() {
    let w = Workspace::new("close-form");
    let mut app = w.app();
    let ctx = test_context();
    write(&mut app, &ctx);
    app.open_shelf(crate::overlay::Dialog::Profiles);
    click(&mut app, &ctx, "New profile");
    frame(&mut app, &ctx, vec![]);
    frame(&mut app, &ctx, vec![Input::Text("Careful".into())]);
    let form = |app: &mut App, name: &str| {
        for _ in 0..3 {
            frame(app, &ctx, vec![]);
        }
        let page = visible(app, &ctx);
        assert!(page.contains("Save profile"), "{page}");
        assert!(page.lines().any(|line| line == name), "{page}");
    };
    assert!(stays(&mut app, &ctx));
    click(&mut app, &ctx, "Keep it open");
    form(&mut app, "Careful");
    frame(&mut app, &ctx, vec![Input::Text("ly".into())]);
    form(&mut app, "Carefully");
    // Escape answers the question, however long it is held.
    let escape = |pressed, repeat| Input::Key {
        key: Key::Escape,
        physical_key: None,
        pressed,
        repeat,
        modifiers: egui::Modifiers::NONE,
    };
    assert!(stays(&mut app, &ctx));
    frame(&mut app, &ctx, vec![]);
    frame(&mut app, &ctx, vec![escape(true, false)]);
    for _ in 0..5 {
        frame(&mut app, &ctx, vec![escape(true, true)]);
    }
    frame(&mut app, &ctx, vec![escape(false, false)]);
    form(&mut app, "Carefully");
    frame(&mut app, &ctx, vec![Input::Text(" done".into())]);
    form(&mut app, "Carefully done");
    // The manual lay over it.
    key(&mut app, &ctx, Key::F1);
    frame(&mut app, &ctx, vec![]);
    assert!(app.shell.book.over && app.floating(&ctx));
    key(&mut app, &ctx, Key::Tab);
    assert!(stays(&mut app, &ctx));
    click(&mut app, &ctx, "Keep it open");
    form(&mut app, "Carefully done");
    frame(&mut app, &ctx, vec![Input::Text(" now".into())]);
    form(&mut app, "Carefully done now");
    // It is closed again before the question comes.
    key(&mut app, &ctx, Key::F1);
    frame(&mut app, &ctx, vec![]);
    key(&mut app, &ctx, Key::Escape);
    form(&mut app, "Carefully done now");
    assert!(stays(&mut app, &ctx));
    click(&mut app, &ctx, "Keep it open");
    form(&mut app, "Carefully done now");
    frame(&mut app, &ctx, vec![Input::Text(" too".into())]);
    form(&mut app, "Carefully done now too");
    // The question can also end by itself, with a schedule that fails.
    arm(&mut app);
    let (worker, _) = busy(&mut app, true);
    assert!(stays(&mut app, &ctx));
    frame(&mut app, &ctx, vec![]);
    let failure = Event::Done(Err("The disk is full.".into()));
    worker.send(failure).unwrap();
    step(&mut app, &ctx);
    assert!(app.shell.closing.is_none());
    form(&mut app, "Carefully done now too");
    frame(&mut app, &ctx, vec![Input::Text(" then".into())]);
    form(&mut app, "Carefully done now too then");
}

#[test]
fn the_key_that_answers_the_question_presses_nothing_else() {
    let w = Workspace::new("closing-held");
    let mut app = w.app();
    let ctx = test_context();
    app.write_benchmark();
    click(&mut app, &ctx, "Short answers");
    frame(&mut app, &ctx, vec![]);
    frame(&mut app, &ctx, vec![Input::Text("a".into())]);
    // The keyboard is on the way back, and Enter would leave the draft.
    let enter = |pressed| Input::Key {
        key: Key::Enter,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    let back = text_place(&frame(&mut app, &ctx, vec![]), "Back").unwrap();
    let control = ctx.viewport(|v| {
        let all = v.prev_pass.widgets.layers().flat_map(|(_, all)| all);
        let at = all.filter(|w| w.sense.is_focusable() && w.rect.contains(back.center()));
        at.last().map(|w| w.id)
    });
    ctx.memory_mut(|m| m.request_focus(control.unwrap()));
    frame(&mut app, &ctx, vec![]);
    assert!(stays(&mut app, &ctx));
    frame(&mut app, &ctx, vec![]);
    frame(&mut app, &ctx, vec![]);
    key(&mut app, &ctx, Key::Tab);
    let mut presses = 0;
    while app.shell.closing.is_some() {
        presses += 1;
        assert!(presses < 5);
        frame(&mut app, &ctx, vec![enter(true)]);
    }
    for _ in 0..5 {
        frame(&mut app, &ctx, vec![enter(true)]);
    }
    assert_eq!(ctx.memory(|m| m.focused()), None);
    frame(&mut app, &ctx, vec![enter(false)]);
    frame(&mut app, &ctx, vec![]);
    assert_eq!(ctx.memory(|m| m.focused()), control);
    let page = visible(&mut app, &ctx);
    assert!(app.library.draft.is_some() && !page.contains("Discard unsaved changes?"));
}

#[test]
fn escape_answers_the_question_and_leaves_the_manual_behind_it_open() {
    let w = Workspace::new("close-manual");
    let mut app = w.app();
    let ctx = test_context();
    let small = vec2(880., 600.);
    let frame = |app: &mut App| frame_at(app, &ctx, small, vec![]);
    let key = |app: &mut App, key: Key| {
        let press = Input::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        frame_at(app, &ctx, small, vec![press]);
        frame(app);
    };
    write(&mut app, &ctx);
    frame(&mut app);
    key(&mut app, Key::F1);
    assert!(app.floating(&ctx), "the manual lies over the page");
    assert!(stays(&mut app, &ctx));
    // The toolkit knows after two pictures which dialog is on top.
    frame(&mut app);
    frame(&mut app);
    key(&mut app, Key::Escape);
    assert!(app.shell.closing.is_none());
    assert!(app.shell.book.is_open());

    // A question about the dialog opens over it and closes first.
    assert!(stays(&mut app, &ctx));
    // The toolkit knows after two pictures which dialog is on top.
    frame(&mut app);
    frame(&mut app);
    key(&mut app, Key::F1);
    let over = egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("manual-over"));
    assert_eq!(ctx.memory(|m| m.top_modal_layer()), Some(over));
    key(&mut app, Key::Escape);
    assert!(app.shell.closing.is_some() && !app.shell.book.is_open());
    key(&mut app, Key::Escape);
    assert!(app.shell.closing.is_none());

    // One that explained another dialog goes with it, so that Escape and F1
    // belong to the question again.
    app.open_shelf(crate::overlay::Dialog::Models);
    frame(&mut app);
    key(&mut app, Key::F1);
    assert!(app.shell.book.over && app.shell.book.is_open());
    assert!(stays(&mut app, &ctx));
    assert!(!app.shell.book.is_open());
    frame(&mut app);
    frame(&mut app);
    key(&mut app, Key::F1);
    assert_eq!(ctx.memory(|m| m.top_modal_layer()), Some(over));
    key(&mut app, Key::Escape);
    key(&mut app, Key::Escape);
    assert!(app.shell.closing.is_none());
}

#[test]
fn a_review_goes_on_where_it_was_once_the_question_is_answered() {
    let w = Workspace::new("closing-review-cursor");
    let mut app = w.app();
    let ctx = test_context();
    let (record, _) = modelshot_engine::simulated(4).unwrap();
    let path = app.home.save(&record, None).unwrap();
    app.perform(Action::Open(path)).unwrap();
    app.perform(Action::PrepareReview("replay-001".into(), 1))
        .unwrap();
    click(&mut app, &ctx, "Your name or initials");
    let mut written = String::new();
    for (letter, answer) in [("a", ""), ("b", "Escape"), ("c", "Keep it open")] {
        if !answer.is_empty() {
            assert!(stays(&mut app, &ctx));
            frame(&mut app, &ctx, vec![]);
            if answer == "Escape" {
                key(&mut app, &ctx, Key::Escape);
            } else {
                click(&mut app, &ctx, answer);
            }
            assert_eq!(app.shell.closing, None);
        }
        for _ in 0..3 {
            frame(&mut app, &ctx, vec![]);
        }
        frame(&mut app, &ctx, vec![Input::Text(letter.into())]);
        written += letter;
        assert_eq!(app.review.as_ref().unwrap().name, written);
    }
}
