//! Writing a benchmark, as someone does it who never saw the file format.
use super::*;

fn type_in(app: &mut App, ctx: &Context, text: &str) {
    frame(app, ctx, vec![Input::Text(text.into())]);
}

fn draft(app: &App) -> &draft::Draft {
    app.library.draft.as_ref().unwrap()
}

#[test]
fn a_benchmark_is_written_saved_and_used_without_leaving_the_way() {
    let w = Workspace::new("write-benchmark");
    let mut app = w.app();
    let ctx = test_context();
    click(&mut app, &ctx, "Benchmarks");
    click(&mut app, &ctx, "New benchmark");
    click(&mut app, &ctx, "Each question has one short answer");
    // Nothing is marked as wrong before it was tried.
    let page = visible(&mut app, &ctx);
    assert!(!page.contains("left before it can be saved"), "{page}");

    // Saving leads from one gap to the next with the keyboard in it.
    click(&mut app, &ctx, "Save benchmark");
    let page = visible(&mut app, &ctx);
    assert!(
        page.contains("3 things left before it can be saved. Name:"),
        "{page}"
    );
    assert!(page.contains("Give the benchmark a name."), "{page}");
    type_in(&mut app, &ctx, "Historia de España");
    assert!(visible(&mut app, &ctx).contains("Its file will be named Historia-de-Espana."));
    for text in ["¿Quién pintó Las meninas?", "Velázquez"] {
        click(&mut app, &ctx, "Take me there");
        frame(&mut app, &ctx, vec![]);
        type_in(&mut app, &ctx, text);
    }
    assert!(!visible(&mut app, &ctx).contains("left before it can be saved"));

    // A new question opens ready to be typed.
    click(&mut app, &ctx, "Add question");
    frame(&mut app, &ctx, vec![]);
    type_in(&mut app, &ctx, "¿En qué año acabó la guerra civil?");
    assert_eq!(draft(&app).content.questions.len(), 2);
    let asked = &draft(&app).content.questions[1].versions[0].prompt;
    assert_eq!(asked, "¿En qué año acabó la guerra civil?");
    click(&mut app, &ctx, "Save benchmark");
    frame(&mut app, &ctx, vec![]);
    type_in(&mut app, &ctx, "1939");

    click(&mut app, &ctx, "Save benchmark");
    assert!(app.library.draft.is_none());
    let page = visible(&mut app, &ctx);
    assert!(page.contains("Saved to your library."), "{page}");
    assert!(page.contains("v1 · 2 questions"), "{page}");
    // It is in the library now, so nothing offers to add it again.
    assert!(!page.contains("Add to library"), "{page}");
    assert_eq!(app.home.library().unwrap().len(), 1);

    // Editing it makes a second version and leaves the first.
    click(&mut app, &ctx, "Edit");
    assert_eq!(draft(&app).content.version, "2");
    click(&mut app, &ctx, "Save new version");
    assert_eq!(app.home.library().unwrap().len(), 2);
    click(&mut app, &ctx, "Back");
    let list = visible(&mut app, &ctx);
    assert!(list.contains("v1 · 2 questions") && list.contains("v2 · 2 questions"));

    // The form of a new snapshot offers it by name.
    click(&mut app, &ctx, "New snapshot");
    click(&mut app, &ctx, "Your own");
    click(&mut app, &ctx, "Historia-de-Espana");
    let pack = app.editor.settings.pack.as_ref().unwrap();
    assert_eq!(pack.families.len(), 2);
    assert!(app.job.is_none() && !app.editor.consent);
}

#[test]
fn leaving_a_draft_asks_only_when_something_would_be_lost() {
    let w = Workspace::new("discard-draft");
    let mut app = w.app();
    let ctx = test_context();
    app.write_benchmark();
    click(&mut app, &ctx, "I will judge the answers myself");
    click(&mut app, &ctx, "Back");
    // One step back: how to begin.
    let page = visible(&mut app, &ctx);
    assert!(
        page.contains("How can you tell") && app.library.draft.is_none(),
        "{page}"
    );

    click(&mut app, &ctx, "Change a finished example");
    app.library.draft.as_mut().unwrap().content.name = "Mine".into();
    click(&mut app, &ctx, "Back");
    assert!(visible(&mut app, &ctx).contains("Leave without saving?"));
    click(&mut app, &ctx, "Keep editing");
    let kept = visible(&mut app, &ctx);
    assert!(
        kept.contains("Mine\nQuestions") && !kept.contains("Leave without saving?"),
        "{kept}"
    );
    click(&mut app, &ctx, "Back");
    click(&mut app, &ctx, "Discard draft");
    assert!(visible(&mut app, &ctx).contains("Your library"));
    assert!(app.home.library().unwrap().is_empty());
}

/// Ask the window to close. True when it stays open.
fn close(app: &mut App, ctx: &Context) -> bool {
    let mut input = RawInput::default();
    let window = input.viewports.get_mut(&egui::ViewportId::ROOT).unwrap();
    window.events.push(egui::ViewportEvent::Close);
    let mut output = ctx.run_ui(input, |ui| app.tick(ui.ctx()));
    output.textures_delta.clear();
    output.viewport_output[&egui::ViewportId::ROOT]
        .commands
        .iter()
        .any(|c| matches!(c, egui::ViewportCommand::CancelClose))
}

#[test]
fn closing_the_window_does_not_lose_a_draft_in_silence() {
    let w = Workspace::new("close-draft");
    let mut app = w.app();
    let ctx = test_context();
    assert!(!close(&mut app, &ctx));
    app.write_benchmark();
    click(&mut app, &ctx, "Change a finished example");
    // The example as it came can be had again.
    assert!(!close(&mut app, &ctx));
    app.library.draft.as_mut().unwrap().content.name = "Mine".into();
    click(&mut app, &ctx, "Snapshots");
    assert!(close(&mut app, &ctx));
    assert!(visible(&mut app, &ctx).contains("Leave without saving?"));
    // Out of sight the question does not count as answered.
    click(&mut app, &ctx, "Snapshots");
    assert!(close(&mut app, &ctx));
    assert_eq!(app.page, Page::Library);
    assert!(!close(&mut app, &ctx));
}

#[test]
fn a_removed_question_comes_back_where_it_was() {
    let w = Workspace::new("undo-question");
    let mut app = w.app();
    let ctx = test_context();
    app.write_benchmark();
    click(&mut app, &ctx, "Change a finished example");
    let before = draft(&app).content.clone();
    app.library.draft.as_mut().unwrap().remove(1);
    let page = visible(&mut app, &ctx);
    assert!(
        page.contains("Removed “Which of these is a mammal?"),
        "{page}"
    );
    click(&mut app, &ctx, "Undo");
    assert_eq!(draft(&app).content, before);
}

#[test]
fn a_spreadsheet_becomes_questions_by_paste_file_or_drop() {
    let w = Workspace::new("spreadsheet");
    let mut app = w.app();
    let ctx = test_context();
    app.write_benchmark();
    click(&mut app, &ctx, "Paste questions from a spreadsheet");
    frame(&mut app, &ctx, vec![]);
    let cells = "Question\tAnswer\nCapital of France?\tParis\nCapital of Italy?\tRome\nCapital?\t";
    frame(&mut app, &ctx, vec![Input::Paste(cells.into())]);
    let page = visible(&mut app, &ctx);
    assert!(page.contains("2 questions found"), "{page}");
    assert!(
        page.contains("1 line without a question or an answer."),
        "{page}"
    );
    click(&mut app, &ctx, "Add 2 questions");
    assert_eq!(draft(&app).content.questions.len(), 2);
    app.library.draft = None;

    let file = w.0.join("capitals.csv");
    fs::write(&file, "question;answer\nCapital of Spain?;Madrid\n").unwrap();
    app.dropped(file.clone()).unwrap();
    assert_eq!(app.page, Page::Library);
    assert!(visible(&mut app, &ctx).contains("1 question found"));
    // Nothing is added before it was seen.
    assert!(!draft(&app).changed());
    click(&mut app, &ctx, "Add 1 question");
    assert_eq!(
        draft(&app).content.questions[0].versions[0].reference,
        "Madrid"
    );

    let sheet = w.0.join("capitals.xlsx");
    assert_eq!(draft(&app).content.name, "capitals");
    let error = app.dropped(sheet).unwrap_err().to_string();
    assert!(error.starts_with("Save the spreadsheet as CSV"), "{error}");
}

#[test]
fn an_unfinished_draft_survives_the_edit_of_another_benchmark() {
    let w = Workspace::new("draft-and-edit");
    let mut app = w.app();
    let ctx = test_context();
    app.write_benchmark();
    click(&mut app, &ctx, "Change a finished example");
    click(&mut app, &ctx, "Save benchmark");
    let saved = app.home.library().unwrap().remove(0);
    app.write_benchmark();
    click(&mut app, &ctx, "Each question has one short answer");
    app.library.draft.as_mut().unwrap().content.name = "Mine".into();
    // The jump list and a dropped file both lead here.
    app.dropped(saved.clone()).unwrap();
    click(&mut app, &ctx, "Edit");
    assert_eq!(draft(&app).content.name, "Mine");
    assert!(visible(&mut app, &ctx).contains("Leave without saving?"));
    click(&mut app, &ctx, "Discard draft");
    app.dropped(saved).unwrap();
    click(&mut app, &ctx, "Edit");
    assert_eq!(draft(&app).content.name, "Everyday-questions");
}

#[test]
fn a_correction_reaches_the_form_that_used_the_benchmark() {
    let w = Workspace::new("corrected");
    let mut app = w.app();
    let ctx = test_context();
    app.write_benchmark();
    click(&mut app, &ctx, "Change a finished example");
    click(&mut app, &ctx, "Save benchmark");
    click(&mut app, &ctx, "Use in new snapshot");
    let used = |app: &App| app.editor.settings.pack.as_ref().unwrap().version.clone();
    assert_eq!(used(&app), "1");
    let saved = app.home.library().unwrap().remove(0);
    app.import_benchmark(&saved).unwrap();
    click(&mut app, &ctx, "Edit");
    // Leaving questions out is said before it is done.
    app.library.draft.as_mut().unwrap().content.questions[0].selected = false;
    let page = visible(&mut app, &ctx);
    assert!(
        page.contains("The new version leaves out 1 question."),
        "{page}"
    );
    click(&mut app, &ctx, "Select all");
    click(&mut app, &ctx, "Save new version");
    assert!(visible(&mut app, &ctx).contains("New snapshot uses this version now."));
    assert_eq!(used(&app), "2");
}

#[test]
fn files_are_known_by_their_name_whatever_its_letters() {
    let w = Workspace::new("file-kinds");
    let mut app = w.app();
    let folder = app.home.exports().unwrap();
    let path = folder.join("QUIZ.CSV");
    fs::write(&path, "2 + 2?,4\n").unwrap();
    app.dropped(path).unwrap();
    assert!(app.library.draft.is_some());
    let sheet = folder.join("quiz.XLS");
    fs::write(&sheet, [0; 8]).unwrap();
    let advice = app.dropped(sheet).unwrap_err().to_string();
    assert!(advice.contains("Save the spreadsheet as CSV"), "{advice}");
    let large = folder.join("large.csv");
    fs::write(&large, vec![b'a'; 1024 * 1024 + 1]).unwrap();
    let advice = app.dropped(large).unwrap_err().to_string();
    assert!(advice.contains("larger than 1 MiB"), "{advice}");
}

#[test]
fn a_schedule_survives_a_window_that_stays_open() {
    let w = Workspace::new("held-schedule");
    let mut app = w.app();
    let ctx = test_context();
    let (a, _) = modelshot_engine::example(4).unwrap();
    let path = app.home.save(&a, None).unwrap();
    app.perform(Action::Refresh).unwrap();
    app.perform(Action::Pin(path)).unwrap();
    app.edit_recheck(&a);
    app.perform(Action::Arm).unwrap();
    app.write_benchmark();
    click(&mut app, &ctx, "Change a finished example");
    app.library.draft.as_mut().unwrap().content.name = "Mine".into();
    assert!(close(&mut app, &ctx));
    assert!(app.timer.is_some());
    assert!(!close(&mut app, &ctx));
    assert!(app.timer.is_none());
}
