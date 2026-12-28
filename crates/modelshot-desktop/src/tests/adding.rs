//! Adding a model in three steps, and the questions that a person types on
//! the way.
use super::keyboard::control;
use super::start::{check, plan};
use super::*;
use crate::steps::Step;
use egui::Key;
use modelshot_core::bench::Plan;

/// The questions step of a new check of the simulation.
fn questions(name: &str) -> (Workspace, App, Context) {
    let w = Workspace::new(name);
    let mut app = w.first();
    let ctx = test_context();
    app.navigate(Page::New);
    app.editor.chosen = true;
    click(&mut app, &ctx, "Continue");
    assert!(app.page == Page::New && app.editor.step == Step::Questions);
    (w, app, ctx)
}

fn write(app: &mut App, ctx: &Context, text: &str) {
    frame(app, ctx, vec![Input::Text(text.into())]);
}

/// The questions and answers in the table.
fn typed(app: &App) -> Vec<(String, String)> {
    let (draft, _) = app.editor.sheet.draft(&[]);
    let read = |q: &modelshot_engine::draft::Question| {
        (
            q.versions[0].prompt.clone(),
            q.versions[0].reference.clone(),
        )
    };
    draft.content.questions.iter().map(read).collect()
}

fn pair(question: &str, answer: &str) -> (String, String) {
    (question.into(), answer.into())
}

/// Let the check in the background end.
fn finish(app: &mut App, ctx: &Context) {
    let expiry = Instant::now() + Duration::from_secs(20);
    while app.job.is_some() && Instant::now() < expiry {
        frame(app, ctx, vec![]);
        std::thread::yield_now();
    }
    assert!(app.job.is_none(), "{:?}", app.status);
}

/// The first field of the table.
fn first_field(app: &mut App, ctx: &Context) {
    let pos = place(app, ctx, "How much VAT is in 121 euros at 21%?");
    press_at(app, ctx, WINDOW, pos);
}

#[test]
fn a_model_is_checked_and_checked_again_with_typed_questions() {
    let w = Workspace::new("three-steps");
    let mut app = w.first();
    let ctx = test_context();
    click(&mut app, &ctx, "Add a model");
    let page = visible(&mut app, &ctx);
    assert!(page.contains("Which model do you use?"), "{page}");
    assert!(page.contains("Choose where your model runs."), "{page}");
    // Nothing is chosen for a person, and nothing goes on without a choice.
    assert!(!app.editor.chosen);
    click(&mut app, &ctx, "Continue");
    assert!(app.editor.step == Step::Model);
    click(&mut app, &ctx, "More options");
    click(&mut app, &ctx, "Simulation");
    turn_wheel(&mut app, &ctx, WINDOW, -900.);
    click(&mut app, &ctx, "Continue");

    // Enter in an answer goes on with the next question, as in a spreadsheet.
    first_field(&mut app, &ctx);
    write(&mut app, &ctx, "What is 2 + 2?");
    key(&mut app, &ctx, Key::Tab);
    write(&mut app, &ctx, "4");
    key(&mut app, &ctx, Key::Enter);
    write(&mut app, &ctx, "What is 3 + 3?");
    key(&mut app, &ctx, Key::Tab);
    write(&mut app, &ctx, "6");
    let wanted = [pair("What is 2 + 2?", "4"), pair("What is 3 + 3?", "6")];
    assert_eq!(typed(&app), wanted);
    let page = visible(&mut app, &ctx);
    let note = "2 questions. With fewer than 6, any change can be chance.";
    assert!(page.contains(note), "{page}");

    // They are only kept once they are asked.
    click(&mut app, &ctx, "Continue");
    assert_eq!(app.page, Page::Confirm { schedule: false });
    assert!(app.home.library().unwrap().is_empty() && app.job.is_none());
    click(&mut app, &ctx, "Check now");
    finish(&mut app, &ctx);
    let page = visible(&mut app, &ctx);
    assert!(page.contains("2 of 2 right"), "{:?} {page}", app.status);
    let kept = "Your questions are saved in Question sets as “My-questions”.";
    assert!(page.contains(kept), "{page}");
    assert_eq!(app.history.entries.len(), 1);
    let saved = app.home.library().unwrap();
    assert_eq!(saved.len(), 1);
    let saved = modelshot_engine::load_pack(&saved[0]).unwrap();
    assert_eq!((&saved.name[..], saved.families.len()), ("My-questions", 2));

    // Again is one click and one look at the last step.
    click(&mut app, &ctx, "Check again");
    assert_eq!(app.page, Page::Confirm { schedule: false });
    assert!(app.job.is_none());
    click(&mut app, &ctx, "Check now");
    finish(&mut app, &ctx);
    assert_eq!(app.page, Page::Compare, "{:?}", app.status);
    let page = visible(&mut app, &ctx);
    assert!(page.contains("No clear change"), "{page}");
    assert_eq!(app.history.entries.len(), 2);
    assert_eq!(app.home.library().unwrap().len(), 1);

    // Another model begins with the first step again.
    click(&mut app, &ctx, "Your models");
    click(&mut app, &ctx, "Add a model");
    let page = visible(&mut app, &ctx);
    assert!(page.contains("Which model do you use?"), "{page}");
}

#[test]
fn copied_cells_fill_the_lines_and_other_text_stays_in_its_field() {
    let (_w, mut app, ctx) = questions("paste-cells");
    first_field(&mut app, &ctx);
    let cells = "What is 2 + 2?\t4\nNo answer here\t\nWhat is 3 + 3?\t6\nWhat is 4 + 4?\t8\nWhat is 5 + 5?\t10\n";
    frame(&mut app, &ctx, vec![Input::Paste(cells.into())]);
    let known = typed(&app);
    assert_eq!(known.len(), 4, "{known:?}");
    assert_eq!(known[0], pair("What is 2 + 2?", "4"));
    assert_eq!(known[3], pair("What is 5 + 5?", "10"));
    let page = visible(&mut app, &ctx);
    let note = "1 line had no question or no answer and was left out.";
    assert!(page.contains(note), "{page}");

    // More than fit are named and not dropped in silence.
    click(&mut app, &ctx, "Add another");
    let many: String = (0..60)
        .map(|n| format!("What is {n} + 1?\t{}\n", n + 1))
        .collect();
    frame(&mut app, &ctx, vec![Input::Paste(many)]);
    assert_eq!(typed(&app).len(), 50);
    let page = visible(&mut app, &ctx);
    let note = "There is room for 50 questions, so 14 were left out.";
    assert!(page.contains(note), "{page}");
    click(&mut app, &ctx, "Continue");
    assert_eq!(app.page, Page::Confirm { schedule: false });

    // A sentence without cells is only text.
    let (_w, mut app, ctx) = questions("paste-text");
    first_field(&mut app, &ctx);
    let text = "What is the capital of France?";
    frame(&mut app, &ctx, vec![Input::Paste(text.into())]);
    assert_eq!(typed(&app), [pair(text, "")]);
}

#[test]
fn a_question_without_its_answer_is_named_and_holds_the_check() {
    let (_w, mut app, ctx) = questions("no-answer");
    app.editor
        .sheet
        .type_for_a_test(&[("What is 2 + 2?", "4"), ("What is 3 + 3?", "")]);
    let missing = "Add the correct answer.";
    // Whoever is still typing is not interrupted.
    let page = visible(&mut app, &ctx);
    assert!(!page.contains(missing), "{page}");
    click(&mut app, &ctx, "Continue");
    assert!(app.page == Page::New && app.job.is_none());
    let page = visible(&mut app, &ctx);
    assert!(page.contains(missing), "{page}");
    assert_eq!(typed(&app).len(), 2);
    assert!(app.home.library().unwrap().is_empty());
}

#[test]
fn a_double_click_goes_one_step_and_never_makes_a_check() {
    let w = Workspace::new("double-continue");
    let mut app = w.first();
    let ctx = test_context();
    app.navigate(Page::New);
    app.editor.chosen = true;
    let example = modelshot_engine::example::pack().unwrap();
    app.editor.use_pack(example);
    let pos = place(&mut app, &ctx, "Continue");
    press_at(&mut app, &ctx, WINDOW, pos);
    press_again(&mut app, &ctx, WINDOW, pos);
    press_again(&mut app, &ctx, WINDOW, pos);
    assert!(app.page == Page::New && app.editor.step == Step::Questions);
    let pos = place(&mut app, &ctx, "Continue");
    press_at(&mut app, &ctx, WINDOW, pos);
    assert_eq!(app.page, Page::Confirm { schedule: false });
    // Whatever stands there on the last step, a double click does not press it.
    press_again(&mut app, &ctx, WINDOW, pos);
    press_again(&mut app, &ctx, WINDOW, pos);
    assert_eq!(app.page, Page::Confirm { schedule: false });
    assert!(app.job.is_none() && app.history.entries.is_empty());
    let check = place(&mut app, &ctx, "Check now");
    press_at(&mut app, &ctx, WINDOW, check);
    assert!(app.job.is_some());
    finish(&mut app, &ctx);
    // Nor does it make two checks.
    assert_eq!(app.history.entries.len(), 1);
}

#[test]
fn every_visit_to_the_last_step_asks_for_the_permission_again() {
    const AGREE: &str =
        "I agree to send these questions to Anthropic and to pay what it charges for the answers.";
    let (_w, mut app, ctx) = questions("permission");
    app.editor.provider = Provider::Anthropic;
    app.editor.name = "offline-fixture".into();
    let fake = "synthetic-key-that-is-never-sent";
    app.connections.enter(Provider::Anthropic, fake);
    app.editor.sheet.type_for_a_test(&[("What is 2 + 2?", "4")]);
    for way_back in ["Back", "Questions"] {
        click(&mut app, &ctx, "Continue");
        assert_eq!(app.page, Page::Confirm { schedule: false });
        assert!(!app.editor.consent, "nobody agreed yet");
        let page = visible(&mut app, &ctx);
        assert!(page.contains(AGREE), "{page}");
        click(&mut app, &ctx, "Check now");
        assert!(app.job.is_none() && app.page == Page::Confirm { schedule: false });
        click(&mut app, &ctx, AGREE);
        assert!(app.editor.consent);
        click(&mut app, &ctx, way_back);
        assert!(app.page == Page::New && !app.editor.consent, "{way_back}");
        assert_eq!(typed(&app), [pair("What is 2 + 2?", "4")]);
    }
    // Neither do the arrows beside the name bring it back.
    click(&mut app, &ctx, "Continue");
    click(&mut app, &ctx, AGREE);
    app.navigate(Page::Home);
    frame(&mut app, &ctx, vec![]);
    app.go(&ctx, crate::visits::Way::Back);
    frame(&mut app, &ctx, vec![]);
    assert!(!app.editor.consent && app.job.is_none());
    assert!(app.connections.ready(Provider::Anthropic));
}

#[test]
fn a_key_typed_as_a_question_is_neither_asked_nor_saved() {
    let (_w, mut app, ctx) = questions("key-in-question");
    let fake = "synthetic-key-that-is-never-sent";
    app.connections.enter(Provider::Anthropic, fake);
    app.editor.sheet.type_for_a_test(&[(fake, "4")]);
    click(&mut app, &ctx, "Continue");
    assert_eq!(app.page, Page::New);
    assert!(app.status.as_ref().is_some_and(|(_, bad)| *bad));
    assert!(app.home.library().unwrap().is_empty());
}

#[test]
fn questions_that_were_changed_begin_a_new_series_and_the_same_ones_do_not() {
    let w = Workspace::new("change-questions");
    let (mut app, ctx) = (w.first(), test_context());
    let asked = plan(&mut app, 6);
    app.keep_questions().unwrap();
    let record = check(&mut app, &asked, "example", 6, 0);
    let path = app.history.entries[0].path.clone();
    app.perform(Action::Result(path)).unwrap();
    let preview = |app: &mut App| -> Plan { app.editor.preview(None).unwrap().clone() };
    let set = |plan: &Plan| plan.settings.pack.clone().unwrap();
    click(&mut app, &ctx, "More");
    click(&mut app, &ctx, "Change the questions");
    assert_eq!(typed(&app).len(), 6);
    // Only looking at them changes nothing.
    app.go_to_check();
    assert_eq!(set(&preview(&mut app)), set(&record.run().plan));
    app.page = Page::New;
    frame(&mut app, &ctx, vec![]);
    let (_, last) = control(&mut app, &ctx, WINDOW, "Remove question 6").unwrap();
    press_at(&mut app, &ctx, WINDOW, last.center());
    assert_eq!(typed(&app).len(), 5);
    app.go_to_check();
    let next = preview(&mut app);
    assert_eq!(next.requests(), 5);
    assert_ne!(set(&next), set(&record.run().plan));
    // The set that the earlier check used stays as it is.
    app.keep_questions().unwrap();
    let saved = app.home.library().unwrap();
    let version = |path: &PathBuf| modelshot_engine::load_pack(path).unwrap().version;
    let versions: Vec<_> = saved.iter().map(version).collect();
    assert_eq!(saved.len(), 2, "{versions:?}");
    assert!(versions.contains(&"1".into()) && versions.contains(&"2".into()));
}

#[test]
fn questions_that_were_only_typed_are_not_lost_with_the_window() {
    let (_w, mut app, _) = questions("typed-and-closed");
    assert!(app.ends_with_window().is_empty());
    app.editor.sheet.type_for_a_test(&[("What is 2 + 2?", "")]);
    let lost = "The questions that you typed are not saved yet.";
    assert_eq!(app.ends_with_window(), [lost]);
    // A look at another page keeps them.
    app.navigate(Page::Home);
    app.navigate(Page::New);
    assert_eq!(typed(&app), [pair("What is 2 + 2?", "")]);
    // A Mac can end the program without that question. They come back as a set
    // that is being written.
    app.leave_draft();
    let again = App::from_home(app.home.clone(), None).unwrap();
    let draft = again.library.draft.as_ref().unwrap();
    assert_eq!(
        draft.content.questions[0].versions[0].prompt,
        "What is 2 + 2?"
    );
}
