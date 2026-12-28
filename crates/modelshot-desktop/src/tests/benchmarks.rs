//! Writing a benchmark, as someone does it who never saw the file format.
use super::*;
use modelshot_engine::draft::Grading;

fn type_in(app: &mut App, ctx: &Context, text: &str) {
    frame(app, ctx, vec![Input::Text(text.into())]);
}

fn draft(app: &App) -> &crate::writer::Writing {
    app.library.draft.as_ref().unwrap()
}

#[test]
fn a_benchmark_is_written_saved_and_used_without_leaving_the_way() {
    let w = Workspace::new("write-benchmark");
    let mut app = w.app();
    let ctx = test_context();
    click(&mut app, &ctx, "Question sets");
    click(&mut app, &ctx, "New question set");
    click(&mut app, &ctx, "Short answers");
    // Nothing is marked as wrong before it was tried.
    let page = visible(&mut app, &ctx);
    assert!(!page.contains("to fix before saving"), "{page}");

    // Saving leads from one gap to the next with the keyboard in it.
    click(&mut app, &ctx, "Save question set");
    let page = visible(&mut app, &ctx);
    assert!(
        page.contains("3 problems to fix before saving. Name:"),
        "{page}"
    );
    assert!(page.contains("Give the question set a name."), "{page}");
    type_in(&mut app, &ctx, "Historia de España");
    assert!(visible(&mut app, &ctx).contains("It will be shown as “Historia-de-Espana”."));
    for text in ["¿Quién pintó Las meninas?", "Velázquez"] {
        click(&mut app, &ctx, "Go to problem");
        frame(&mut app, &ctx, vec![]);
        type_in(&mut app, &ctx, text);
    }
    assert!(!visible(&mut app, &ctx).contains("to fix before saving"));
    click(&mut app, &ctx, "Hide");

    // A new question opens ready to be typed.
    click(&mut app, &ctx, "Add question");
    frame(&mut app, &ctx, vec![]);
    type_in(&mut app, &ctx, "¿En qué año acabó la guerra civil?");
    assert_eq!(draft(&app).content.questions.len(), 2);
    let asked = &draft(&app).content.questions[1].versions[0].prompt;
    assert_eq!(asked, "¿En qué año acabó la guerra civil?");
    click(&mut app, &ctx, "Save question set");
    frame(&mut app, &ctx, vec![]);
    type_in(&mut app, &ctx, "1939");

    click(&mut app, &ctx, "Save question set");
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

    // The terminal can take the version while the draft is open.
    let saved = app.library.review.clone().unwrap();
    click(&mut app, &ctx, "Edit");
    assert_eq!(draft(&app).content.version, "3");
    let mut other = modelshot_engine::draft::Draft::edit((*saved).clone());
    other.content.version = "3".into();
    other.content.questions.pop();
    app.home.add_pack(&other.pack().unwrap()).unwrap();
    click(&mut app, &ctx, "Save new version");
    let page = visible(&mut app, &ctx);
    assert!(
        page.contains("Your library already has this version."),
        "{page}"
    );
    assert_eq!(app.home.library().unwrap().len(), 3);
    click(&mut app, &ctx, "Back");
    let list = visible(&mut app, &ctx);
    assert!(list.contains("v1 · 2 questions") && list.contains("v2 · 2 questions"));

    // The form of a new snapshot offers it by name.
    click(&mut app, &ctx, "New check");
    click(&mut app, &ctx, "Continue");
    click(&mut app, &ctx, "Other questions…");
    click(&mut app, &ctx, "Historia-de-Espana");
    // The newest one comes first, also when the terminal added it.
    let pack = app.editor.settings.pack.as_ref().unwrap();
    assert_eq!((pack.version.as_str(), pack.families.len()), ("3", 1));
    assert!(app.job.is_none() && !app.editor.consent);
}

#[test]
fn leaving_a_draft_asks_only_when_something_would_be_lost() {
    let w = Workspace::new("discard-draft");
    let mut app = w.app();
    let ctx = test_context();
    app.write_benchmark();
    click(&mut app, &ctx, "Written answers");
    click(&mut app, &ctx, "Back");
    // One step back: how to begin.
    let page = visible(&mut app, &ctx);
    assert!(
        page.contains("Grading method") && app.library.draft.is_none(),
        "{page}"
    );

    click(&mut app, &ctx, "Edit an example");
    app.library.draft.as_mut().unwrap().content.name = "Mine".into();
    click(&mut app, &ctx, "Back");
    assert!(visible(&mut app, &ctx).contains("Discard unsaved changes?"));
    click(&mut app, &ctx, "Keep editing");
    let kept = visible(&mut app, &ctx);
    assert!(
        kept.contains("Mine\nQuestions") && !kept.contains("Discard unsaved changes?"),
        "{kept}"
    );
    click(&mut app, &ctx, "Back");
    click(&mut app, &ctx, "Discard draft");
    assert!(visible(&mut app, &ctx).contains("Your library"));
    assert!(app.home.library().unwrap().is_empty());
}

#[test]
fn a_removed_question_comes_back_where_it_was() {
    let w = Workspace::new("undo-question");
    let mut app = w.app();
    let ctx = test_context();
    app.write_benchmark();
    click(&mut app, &ctx, "Edit an example");
    let before = draft(&app).content.clone();
    app.library.draft.as_mut().unwrap().remove(1);
    let tall = vec2(WINDOW.x, 1600.);
    frame_at(&mut app, &ctx, tall, vec![]);
    let page = texts(frame_at(&mut app, &ctx, tall, vec![])).join("\n");
    assert!(
        page.contains("Removed “Which of these is a mammal?"),
        "{page}"
    );
    let undo = |app: &mut App| {
        frame_at(app, &ctx, tall, vec![]);
        let output = frame_at(app, &ctx, tall, vec![]);
        let found = output.shapes.iter().find_map(|s| match &s.shape {
            Shape::Text(t) if t.galley.text() == "Undo" => Some(t.visual_bounding_rect().center()),
            _ => None,
        });
        press_at(app, &ctx, tall, found.unwrap());
    };
    undo(&mut app);
    assert_eq!(draft(&app).content, before);
    // Every one that was removed comes back, the last one first.
    for i in [0, 1, 0] {
        app.library.draft.as_mut().unwrap().remove(i);
    }
    for _ in 0..3 {
        undo(&mut app);
    }
    assert_eq!(draft(&app).content, before);
    assert!(!visible(&mut app, &ctx).contains("Undo"));
}

#[test]
fn a_double_click_on_remove_takes_one_question() {
    let w = Workspace::new("double-remove");
    let mut app = w.app();
    let ctx = test_context();
    app.write_benchmark();
    click(&mut app, &ctx, "Edit an example");
    let count = draft(&app).content.questions.len();
    // Any row will do, so take the last one before the button to add more.
    let prompt = draft(&app).content.questions[1].versions[0].prompt.clone();
    let row = at(&mut app, &ctx, prompt.lines().next().unwrap());
    let remove = last_in_line(&ctx, row);
    press_at(&mut app, &ctx, WINDOW, remove);
    press_again(&mut app, &ctx, WINDOW, remove);
    assert_eq!(draft(&app).content.questions.len(), count - 1);
}

#[test]
fn a_question_removed_with_the_keyboard_comes_back_with_it() {
    let w = Workspace::new("keyboard-remove");
    let mut app = w.app();
    let ctx = test_context();
    app.write_benchmark();
    click(&mut app, &ctx, "Edit an example");
    let before = draft(&app).content.clone();
    let prompt = before.questions[1].versions[0].prompt.clone();
    // The page scrolls along with the cursor.
    let on_it = |app: &mut App| {
        let row = at(app, &ctx, prompt.lines().next().unwrap());
        let last = last_in_line(&ctx, row);
        let id = ctx.memory(|m| m.focused());
        // The row itself, which opens the question, lies below the button.
        let on = id.and_then(|id| ctx.read_response(id));
        on.is_some_and(|control| control.interact_rect.center() == last)
    };
    for _ in 0..60 {
        if on_it(&mut app) {
            break;
        }
        key(&mut app, &ctx, egui::Key::Tab);
    }
    assert!(on_it(&mut app));
    key(&mut app, &ctx, egui::Key::Enter);
    assert_eq!(
        draft(&app).content.questions.len(),
        before.questions.len() - 1
    );
    frame(&mut app, &ctx, vec![]);
    let undo = place(&mut app, &ctx, "Undo");
    assert!(forms::cursor_at(&ctx, undo));
    // Pressed twice, it does not reach the button that takes its place.
    key(&mut app, &ctx, egui::Key::Enter);
    key(&mut app, &ctx, egui::Key::Enter);
    assert_eq!(draft(&app).content, before);
    assert!(!visible(&mut app, &ctx).contains("Import from a spreadsheet"));
    // The button is gone, and Tab goes on beside it, not at the top.
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![]);
    }
    key(&mut app, &ctx, egui::Key::Tab);
    frame(&mut app, &ctx, vec![]);
    let id = ctx.memory(|m| m.focused()).unwrap();
    let next = ctx.read_response(id).unwrap().rect.center();
    assert!((next.y - undo.y).abs() < 120., "{next} {undo}");
}

#[test]
fn the_cursor_stays_near_a_question_or_a_version_that_was_removed() {
    let w = Workspace::new("keyboard-cut");
    let mut app = w.app();
    let ctx = test_context();
    app.write_benchmark();
    click(&mut app, &ctx, "Written answers");
    // The only question takes the whole list with it.
    let press = |app: &mut App, spot: Pos2| {
        // The button and not the row below it.
        let on_it = || {
            let control = ctx
                .memory(|m| m.focused())
                .and_then(|id| ctx.read_response(id));
            control.is_some_and(|c| c.interact_rect.contains(spot) && c.rect.width() < 160.)
        };
        for _ in 0..60 {
            if on_it() {
                break;
            }
            key(app, &ctx, egui::Key::Tab);
        }
        assert!(on_it());
        key(app, &ctx, egui::Key::Enter);
        for _ in 0..3 {
            frame(app, &ctx, vec![]);
        }
    };
    let row = at(&mut app, &ctx, "New question");
    let remove = last_in_line(&ctx, row);
    press(&mut app, remove);
    assert!(draft(&app).content.questions.is_empty());
    let undo = place(&mut app, &ctx, "Undo");
    assert!(forms::cursor_at(&ctx, undo));
    key(&mut app, &ctx, egui::Key::Enter);

    let content = &mut app.library.draft.as_mut().unwrap().content;
    content.rotating = true;
    while content.questions[0].versions.len() < 4 {
        content.questions[0].add_version();
    }
    for (i, version) in content.questions[0].versions.iter_mut().enumerate() {
        version.prompt = format!("V{i}");
    }
    let remove = place(&mut app, &ctx, "Remove version");
    press(&mut app, remove);
    frame(&mut app, &ctx, vec![Input::Text("!".into())]);
    let left = draft(&app).content.questions[0].versions.iter();
    let left: Vec<_> = left.map(|version| version.prompt.as_str()).collect();
    assert_eq!(left, ["V1!", "V2", "V3"]);
}

/// The control at the end of the line that a text is in.
fn last_in_line(ctx: &Context, text: Pos2) -> Pos2 {
    let ends = ctx.viewport(|viewport| {
        let widgets = viewport.prev_pass.widgets.layers().flat_map(|(_, all)| all);
        let line = widgets.filter(|w| {
            // Not the bar at the side of the page.
            w.sense.senses_click()
                && w.interact_rect.height() < 60.
                && w.interact_rect.y_range().contains(text.y)
        });
        line.map(|w| w.interact_rect).collect::<Vec<_>>()
    });
    let last = ends.iter().max_by(|a, b| a.left().total_cmp(&b.left()));
    last.unwrap().center()
}

fn at(app: &mut App, ctx: &Context, text: &str) -> Pos2 {
    let output = frame(app, ctx, vec![]);
    let found = output.shapes.iter().find_map(|s| match &s.shape {
        Shape::Text(t) if t.galley.text() == text => Some(t.visual_bounding_rect().center()),
        _ => None,
    });
    found.unwrap_or_else(|| panic!("no {text:?}"))
}

#[test]
fn undo_in_a_text_never_brings_back_another_text() {
    let w = Workspace::new("undo-text");
    let mut app = w.app();
    let ctx = test_context();
    app.write_benchmark();
    click(&mut app, &ctx, "Written answers");
    click(&mut app, &ctx, "Add criterion");
    app.library.draft.as_mut().unwrap().content.questions[0].criteria =
        vec!["First point".into(), "Second point".into()];
    // Write into the first one, so it has a history.
    let first = at(&mut app, &ctx, "First point");
    press_at(&mut app, &ctx, WINDOW, first);
    frame(&mut app, &ctx, vec![Input::Text("X".into())]);
    let points = |app: &App| draft(app).content.questions[0].criteria.clone();
    assert!(points(&app)[0].contains('X'));
    // The second one moves up into its place.
    let remove = last_in_line(&ctx, first);
    press_at(&mut app, &ctx, WINDOW, remove);
    assert_eq!(points(&app), ["Second point"]);
    let moved = at(&mut app, &ctx, "Second point");
    press_at(&mut app, &ctx, WINDOW, moved);
    for _ in 0..3 {
        let undo = Input::Key {
            key: egui::Key::Z,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND,
        };
        frame(&mut app, &ctx, vec![undo]);
    }
    assert_eq!(points(&app), ["Second point"]);
}

#[test]
fn files_get_the_ending_of_what_they_are() {
    let w = Workspace::new("endings");
    let mut app = w.app();
    let ctx = test_context();
    let source =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/bbeh-30.modelshot-pack");
    // Every way to open a file knows a benchmark.
    app.picked(Picker::Open, source.clone()).unwrap();
    assert_eq!(app.page, Page::Library);
    let opened = App::from_home(app.home.clone(), Some(source)).unwrap();
    assert_eq!(opened.page, Page::Library);
    let folder = app.home.exports().unwrap();
    app.picked(Picker::ExportPack, folder.join("mine")).unwrap();
    app.picked(Picker::ExportPack, folder.join("other.modelshot-pack"))
        .unwrap();
    assert!(folder.join("mine.modelshot-pack").is_file());
    assert!(folder.join("other.modelshot-pack").is_file());
    app.picked(Picker::Open, folder.join("mine.modelshot-pack"))
        .unwrap();
    assert!(visible(&mut app, &ctx).contains("Add to library"));
    app.perform(Action::Demo).unwrap();
    app.picked(Picker::Export, folder.join("v0.3 report"))
        .unwrap();
    assert!(folder.join("v0.3 report.html").is_file());
    let again = app.picked(Picker::Export, folder.join("v0.3 report"));
    assert!(again.unwrap_err().to_string().contains("already exists"));
}

#[test]
fn a_list_names_the_benchmark_of_each_snapshot_and_finds_it() {
    let w = Workspace::new("benchmark-names");
    let mut app = w.app();
    let ctx = test_context();
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/dispatch.json");
    app.picked(Picker::SelectPack, source).unwrap();
    let name = app.editor.settings.pack.as_ref().unwrap().name.clone();
    let plan = app.editor.plan(None).unwrap().0;
    let count = plan.requests();
    let capture = Capture {
        model: Model::new(Provider::Manual, "by hand".into()),
        plan,
        parent_id: None,
        answers: Some(vec![Some("{}".into()); count]),
    };
    let record = capture.run(Permissions::default(), |_, _, _| {}).unwrap();
    app.home.save(&record, None).unwrap();
    let (a, _) = modelshot_engine::simulated(3).unwrap();
    app.home.save(&a, None).unwrap();
    // Read again from the files, and once more from the index beside them.
    for _ in 0..2 {
        app = w.app();
        app.page = Page::Snapshots;
        let page = visible(&mut app, &ctx);
        assert!(
            page.contains(&format!("{name}  ·  Manual import")),
            "{page}"
        );
        assert!(page.contains("Quick  ·  Simulation"), "{page}");
        app.search = name.to_lowercase();
        let page = visible(&mut app, &ctx);
        assert!(
            page.contains(&format!("{name}  ·  Manual import")),
            "{page}"
        );
        assert!(!page.contains("Quick  ·  Simulation"), "{page}");
    }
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
        page.contains("1 line without a question or an answer is left out: “Capital?”."),
        "{page}"
    );
    click(&mut app, &ctx, "Add 2 questions");
    assert_eq!(draft(&app).content.questions.len(), 2);
    app.library.draft = None;

    // Choices beside the answer are not asked, so that is said.
    app.write_benchmark();
    click(&mut app, &ctx, "Paste questions from a spreadsheet");
    frame(&mut app, &ctx, vec![]);
    let cells = "My quiz\t\t\nQuestion\tAnswer\tOptions\nCapital of France?\tParis\tParis or Rome";
    frame(&mut app, &ctx, vec![Input::Paste(cells.into())]);
    let page = visible(&mut app, &ctx);
    for told in [
        "1 question found",
        "The column “Options” is read as the reason and not sent to the model.",
        "1 line without a question or an answer is left out: “My quiz”.",
    ] {
        assert!(page.contains(told), "{told}: {page}");
    }
    app.library.draft = None;

    let file = w.0.join("capitals.csv");
    fs::write(&file, "question;answer\nCapital of Spain?;Madrid\n").unwrap();
    app.dropped(file.clone()).unwrap();
    assert_eq!(app.page, Page::Library);
    assert!(visible(&mut app, &ctx).contains("1 question found"));
    // Nothing is added before it was seen, and the file keeps its text.
    assert!(!draft(&app).written() && !draft(&app).changed());
    click(&mut app, &ctx, "Add 1 question");
    assert_eq!(
        draft(&app).content.questions[0].versions[0].reference,
        "Madrid"
    );

    let sheet = w.0.join("capitals.xlsx");
    assert_eq!(draft(&app).content.name, "capitals");
    // One column of answers cannot fill several versions of a question.
    app.library.draft.as_mut().unwrap().vary(true);
    let error = app.dropped(file).unwrap_err().to_string();
    assert!(error.contains("Write several versions"), "{error}");
    assert!(!visible(&mut app, &ctx).contains("1 question found"));
    let error = app.dropped(sheet).unwrap_err().to_string();
    assert!(error.starts_with("Save the spreadsheet as CSV"), "{error}");
}

/// The terminal reads the same files in the same way.
#[test]
fn a_file_is_read_by_its_kind_and_a_column_of_numbers_is_left_out_in_sight() {
    let w = Workspace::new("csv-kinds");
    let mut app = w.app();
    let ctx = test_context();
    let mut shown = |rows: &str| {
        let file = w.0.join("rows.csv");
        fs::write(&file, rows).unwrap();
        app.dropped(file).unwrap();
        visible(&mut app, &ctx)
    };
    // A tab in a sentence does not split a file with commas.
    let page = shown("What is a\tb?, ab\nWhat is c\td?, cd\nOne?, 1\n");
    assert!(page.contains("3 questions found") && !page.contains("left out"));
    let page = shown("No,Question,Answer\n1,Capital of Italy?,Rome\n");
    for text in ["1 question found", "The first column, “No”, is left out."] {
        assert!(page.contains(text), "{page}");
    }
}

#[test]
fn an_unfinished_draft_survives_the_edit_of_another_benchmark() {
    let w = Workspace::new("draft-and-edit");
    let mut app = w.app();
    let ctx = test_context();
    app.write_benchmark();
    click(&mut app, &ctx, "Edit an example");
    click(&mut app, &ctx, "Save question set");
    let saved = app.home.library().unwrap().remove(0);
    app.write_benchmark();
    click(&mut app, &ctx, "Short answers");
    app.library.draft.as_mut().unwrap().content.name = "Mine".into();
    // The jump list and a dropped file both lead here.
    app.dropped(saved.clone()).unwrap();
    click(&mut app, &ctx, "Edit");
    assert_eq!(draft(&app).content.name, "Mine");
    assert!(visible(&mut app, &ctx).contains("Discard unsaved changes?"));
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
    click(&mut app, &ctx, "Edit an example");
    click(&mut app, &ctx, "Save question set");
    click(&mut app, &ctx, "Use in a new check");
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
    assert!(visible(&mut app, &ctx).contains("New check uses this version now."));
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
fn a_notice_that_comes_or_goes_does_not_take_the_cursor_away() {
    let w = Workspace::new("notice-focus");
    let mut app = w.app();
    let ctx = test_context();
    app.write_benchmark();
    click(&mut app, &ctx, "Short answers");
    let content = &mut app.library.draft.as_mut().unwrap().content;
    content.questions[0].versions[0].prompt = "Capital of France?".into();
    content.questions[0].versions[0].reference = "Paris".into();
    // Only the name is missing, so its first letter ends the notice.
    click(&mut app, &ctx, "Save question set");
    frame(&mut app, &ctx, vec![]);
    assert!(visible(&mut app, &ctx).contains("1 problem to fix before saving"));
    for letter in ["C", "a", "p"] {
        type_in(&mut app, &ctx, letter);
    }
    assert!(!visible(&mut app, &ctx).contains("to fix before saving"));
    assert_eq!(draft(&app).content.name, "Cap");
    for _ in 0..3 {
        key(&mut app, &ctx, egui::Key::Backspace);
    }
    assert!(visible(&mut app, &ctx).contains("1 problem to fix before saving"));
    type_in(&mut app, &ctx, "Capitals");
    assert_eq!(draft(&app).content.name, "Capitals");
}

#[test]
fn a_save_that_fails_forgets_nothing() {
    let w = Workspace::new("save-fails");
    let mut app = w.app();
    let ctx = test_context();
    app.write_benchmark();
    click(&mut app, &ctx, "Edit an example");
    click(&mut app, &ctx, "Save question set");
    click(&mut app, &ctx, "Use in a new check");
    app.write_benchmark();
    click(&mut app, &ctx, "Back");
    click(&mut app, &ctx, "Everyday-questions");
    click(&mut app, &ctx, "Edit");
    let folder = w.0.join("benchmarks");
    let aside = w.0.join("aside");
    fs::rename(&folder, &aside).unwrap();
    fs::write(&folder, "a file in its place").unwrap();
    click(&mut app, &ctx, "Save new version");
    assert!(app.library.draft.is_some());
    fs::remove_file(&folder).unwrap();
    fs::rename(&aside, &folder).unwrap();
    click(&mut app, &ctx, "Save new version");
    let page = visible(&mut app, &ctx);
    assert!(page.contains("New check uses this version now."), "{page}");
    let used = app.editor.settings.pack.as_ref().unwrap();
    assert_eq!(used.version, "2");
}

#[test]
fn a_double_click_never_takes_two_versions_or_two_points() {
    let w = Workspace::new("double-cut");
    let mut app = w.app();
    let ctx = test_context();
    app.write_benchmark();
    click(&mut app, &ctx, "Written answers");
    let points = |app: &App| draft(app).content.questions[0].criteria.clone();
    let names = |n: usize| (1..=n).map(|i| format!("P{i}")).collect::<Vec<_>>();
    app.library.draft.as_mut().unwrap().content.questions[0].criteria = names(5);
    let line = at(&mut app, &ctx, "P2");
    let cross = last_in_line(&ctx, line);
    press_at(&mut app, &ctx, WINDOW, cross);
    frame(&mut app, &ctx, vec![]);
    press_again(&mut app, &ctx, WINDOW, cross);
    assert_eq!(points(&app), ["P1", "P3", "P4", "P5"]);

    let content = &mut app.library.draft.as_mut().unwrap().content;
    content.questions[0].criteria = names(1);
    content.rotating = true;
    while content.questions[0].versions.len() < 6 {
        content.questions[0].add_version();
    }
    for (i, version) in content.questions[0].versions.iter_mut().enumerate() {
        version.prompt = format!("V{i}");
    }
    let remove = place(&mut app, &ctx, "Remove version");
    press_at(&mut app, &ctx, WINDOW, remove);
    frame(&mut app, &ctx, vec![]);
    press_again(&mut app, &ctx, WINDOW, remove);
    assert_eq!(draft(&app).content.questions[0].versions.len(), 5);
}

#[test]
fn a_double_click_on_save_stays_on_the_page_of_the_benchmark() {
    let w = Workspace::new("double-save");
    let mut app = w.app();
    let ctx = test_context();
    app.write_benchmark();
    click(&mut app, &ctx, "Edit an example");
    let save = place(&mut app, &ctx, "Save question set");
    press_at(&mut app, &ctx, WINDOW, save);
    frame(&mut app, &ctx, vec![]);
    press_again(&mut app, &ctx, WINDOW, save);
    assert_eq!(app.page, Page::Library);
    assert!(app.library.review.is_some() && app.library.draft.is_none());

    // From a file, the button to keep it gives its place to another one.
    let file = app.home.library().unwrap().remove(0);
    let shared = w.0.join("shared.modelshot-pack");
    fs::rename(&file, &shared).unwrap();
    app.library.reread();
    app.import_benchmark(&shared).unwrap();
    let keep = place(&mut app, &ctx, "Add to library") + vec2(20., 0.);
    press_at(&mut app, &ctx, WINDOW, keep);
    frame(&mut app, &ctx, vec![]);
    press_again(&mut app, &ctx, WINDOW, keep);
    assert_eq!(app.home.library().unwrap().len(), 1);
    assert!(app.library.review.is_some() && app.library.draft.is_none());
}

#[test]
fn two_benchmarks_with_one_name_and_version_can_be_told_apart() {
    let w = Workspace::new("twins");
    let mut app = w.app();
    let ctx = test_context();
    app.write_benchmark();
    click(&mut app, &ctx, "Edit an example");
    // Another one with this name arrives while the draft is open.
    let mut other = draft(&app).pack().unwrap();
    other.families.pop();
    other.manifest.as_mut().unwrap().ids.pop();
    other.seal().unwrap();
    // Its list was read before that, as with a second window.
    app.saved_benchmarks();
    app.home.add_pack(&other).unwrap();
    click(&mut app, &ctx, "Save question set");
    let page = visible(&mut app, &ctx);
    let taken = "Your library already has this version. Write another one.";
    assert!(page.contains(taken), "{page}");
    assert_eq!(app.home.library().unwrap().len(), 1);

    // A file from outside is kept as it is, and both rows say which one.
    other.families[0].variants[0].rationale = "Another explanation.".into();
    other.seal().unwrap();
    app.home.add_pack(&other).unwrap();
    app.library.reread();
    let rows: Vec<_> = app.saved_benchmarks().iter().map(library::detail).collect();
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|row| row.contains("file ")), "{rows:?}");
    // The preview shows the whole of what the row starts.
    let sum = other.fingerprint().unwrap();
    let start = &sum[..6];
    assert!(rows.iter().any(|row| row.contains(start)), "{rows:?}");
}

#[test]
fn an_error_of_the_library_leaves_with_the_next_try() {
    let w = Workspace::new("library-error");
    let mut app = w.app();
    let ctx = test_context();
    app.write_benchmark();
    click(&mut app, &ctx, "Edit an example");
    click(&mut app, &ctx, "Save question set");
    click(&mut app, &ctx, "Back");
    let file = app.home.library().unwrap().remove(0);
    let away = file.with_extension("away");
    fs::rename(&file, &away).unwrap();
    click(&mut app, &ctx, "Everyday-questions");
    assert!(app.status.as_ref().is_some_and(|(_, error)| *error));
    fs::rename(&away, &file).unwrap();
    click(&mut app, &ctx, "Refresh");
    frame(&mut app, &ctx, vec![]);
    assert_eq!(app.status, None);
    // The other ways out of the list do not take it with them either.
    for (way, found) in [
        ("Everyday-questions", true),
        (library::EXAMPLE, true),
        ("New question set", false),
    ] {
        fs::rename(&file, &away).unwrap();
        click(&mut app, &ctx, "Everyday-questions");
        assert!(app.status.is_some(), "{way}");
        fs::rename(&away, &file).unwrap();
        click(&mut app, &ctx, way);
        assert_eq!(app.status, None, "{way}");
        assert_eq!(app.library.review.is_some(), found, "{way}");
        click(&mut app, &ctx, "Back");
    }
}

#[test]
fn questions_of_a_file_wait_like_pasted_ones_and_another_file_may_replace_them() {
    let w = Workspace::new("file-waits");
    let mut app = w.app();
    let ctx = test_context();
    app.write_benchmark();
    click(&mut app, &ctx, "Edit an example");
    let file = |name: &str, text: &str| {
        let path = w.0.join(name);
        fs::write(&path, text).unwrap();
        path
    };
    app.dropped(file(
        "one.csv",
        "Capital of Peru?;Lima\nCapital of Chile?;Santiago",
    ))
    .unwrap();
    click(&mut app, &ctx, "Back");
    let waiting = "2 questions of the file are not added yet.";
    assert!(visible(&mut app, &ctx).contains(waiting));
    // Other lines in the place of those are in no file.
    click(&mut app, &ctx, "Show");
    let whole = "Capital of Peru?;Lima\nCapital of Chile?;Santiago";
    click(&mut app, &ctx, whole);
    shortcut(&mut app, &ctx, egui::Key::A);
    frame(
        &mut app,
        &ctx,
        vec![Input::Paste("Capital of Peru?\tLima".into())],
    );
    click(&mut app, &ctx, "Back");
    let pasted = "1 pasted question is not added yet.";
    assert!(visible(&mut app, &ctx).contains(pasted));
    click(&mut app, &ctx, "Discard");
    app.dropped(w.0.join("one.csv")).unwrap();
    click(&mut app, &ctx, "Back");
    assert!(visible(&mut app, &ctx).contains(waiting));
    click(&mut app, &ctx, "Save question set");
    assert!(app.home.library().unwrap().is_empty());
    app.dropped(file("two.csv", "Capital of Cuba?;Havana"))
        .unwrap();
    assert!(visible(&mut app, &ctx).contains("1 question found"));
    click(&mut app, &ctx, "Back");
    click(&mut app, &ctx, "Discard");
    click(&mut app, &ctx, "Save question set");
    assert_eq!(app.home.library().unwrap().len(), 1);
}

#[test]
fn the_list_stays_where_it_is_while_its_marks_change() {
    let w = Workspace::new("marks");
    let mut app = w.app();
    let ctx = test_context();
    app.write_benchmark();
    click(&mut app, &ctx, "Edit an example");
    click(&mut app, &ctx, "Save question set");
    click(&mut app, &ctx, "Edit");
    let first = draft(&app).content.questions[0].versions[0].prompt.clone();
    let first = first.lines().next().unwrap().to_owned();
    let before = at(&mut app, &ctx, &first);
    for selected in [[false; 3], [true, false, false], [true; 3]] {
        let content = &mut app.library.draft.as_mut().unwrap().content;
        for (question, selected) in content.questions.iter_mut().zip(selected) {
            question.selected = selected;
        }
        assert_eq!(at(&mut app, &ctx, &first), before, "{selected:?}");
    }
}

#[test]
fn a_note_below_one_label_leaves_the_others_in_line() {
    let w = Workspace::new("labels-in-line");
    let mut app = w.app();
    let ctx = test_context();
    app.write_benchmark();
    click(&mut app, &ctx, "Written answers");
    click(&mut app, &ctx, "Topic, level and ID");
    let names = ["Topic", "Skill", "ID", "Level"];
    let places = |app: &mut App| names.map(|name| at(app, &ctx, name));
    let before = places(&mut app);
    app.library.draft.as_mut().unwrap().content.questions[0].topic = "Historia Antigua".into();
    assert!(visible(&mut app, &ctx).contains("Saved as Historia-Antigua."));
    assert_eq!(places(&mut app), before);
}

#[test]
fn a_double_click_on_back_leaves_only_the_page_with_the_rows() {
    let w = Workspace::new("double-back");
    let mut app = w.app();
    let ctx = test_context();
    app.write_benchmark();
    click(&mut app, &ctx, "Short answers");
    let questions = &mut app.library.draft.as_mut().unwrap().content.questions;
    questions[0].versions[0].prompt = "Capital of Spain?".into();
    click(&mut app, &ctx, "Paste from a spreadsheet");
    let back = place(&mut app, &ctx, "Back");
    press_at(&mut app, &ctx, WINDOW, back);
    frame(&mut app, &ctx, vec![]);
    press_again(&mut app, &ctx, WINDOW, back);
    let page = visible(&mut app, &ctx);
    assert!(page.contains("Paste from a spreadsheet"), "{page}");
    assert!(!page.contains("Discard unsaved changes?"), "{page}");
    // A second one, meant for this page, asks.
    click(&mut app, &ctx, "Back");
    assert!(visible(&mut app, &ctx).contains("Discard unsaved changes?"));
}

#[test]
fn the_page_stays_in_its_place_when_nothing_is_missing_any_more() {
    let w = Workspace::new("nothing-missing");
    let mut app = w.app();
    let ctx = test_context();
    click(&mut app, &ctx, "Question sets");
    click(&mut app, &ctx, library::EXAMPLE);
    click(&mut app, &ctx, "Edit");
    click(&mut app, &ctx, "Clear selection");
    app.status = Some(("Saved to your library.".into(), false));
    click(&mut app, &ctx, "Save new version");
    let page = visible(&mut app, &ctx);
    assert!(page.contains("Select at least one question."), "{page}");
    // What was saved before is no answer to that.
    assert!(app.status.is_none());
    let before = place(&mut app, &ctx, "Clear selection");
    let questions = &mut app.library.draft.as_mut().unwrap().content.questions;
    questions[0].selected = true;
    let page = visible(&mut app, &ctx);
    let ready = "Nothing is missing now. Choose Save new version to keep it.";
    assert!(page.contains(ready), "{page}");
    // The line above it only got one digit wider.
    assert_eq!(place(&mut app, &ctx, "Clear selection").y, before.y);
    click(&mut app, &ctx, "Hide");
    assert!(!visible(&mut app, &ctx).contains(ready));
}

#[test]
fn a_new_version_of_an_old_benchmark_says_that_its_rule_changes() {
    let w = Workspace::new("newer-rule");
    let mut app = w.app();
    let ctx = test_context();
    let note = "The new version grades its short answers by the present rule.";
    app.navigate(Page::Library);
    click(&mut app, &ctx, "BIG-Bench Extra Hard");
    click(&mut app, &ctx, "Edit");
    assert!(visible(&mut app, &ctx).contains(note));
    // The next version has nothing to change.
    click(&mut app, &ctx, "Save new version");
    click(&mut app, &ctx, "Edit");
    let page = visible(&mut app, &ctx);
    assert!(
        page.contains("The new version keeps the questions with a mark.") && !page.contains(note),
        "{page}"
    );
}

#[test]
fn an_answer_that_can_mean_thousands_is_explained() {
    let w = Workspace::new("thousands");
    let mut app = w.app();
    let ctx = test_context();
    app.write_benchmark();
    click(&mut app, &ctx, "Short answers");
    let note = "This is read as a decimal number.";
    for (answer, grading, explained) in [
        ("1.234", Grading::Final, true),
        ("1234", Grading::Final, false),
        ("1.234", Grading::Exact, false),
    ] {
        let question = &mut app.library.draft.as_mut().unwrap().content.questions[0];
        question.grading = grading;
        question.versions[0].reference = answer.into();
        let page = visible(&mut app, &ctx);
        assert_eq!(page.contains(note), explained, "{answer}: {page}");
    }
}

#[test]
fn a_pasted_reply_of_several_lines_is_graded_as_it_came() {
    let w = Workspace::new("pasted-reply");
    let mut app = w.app();
    let ctx = test_context();
    app.write_benchmark();
    click(&mut app, &ctx, "Short answers");
    let question = &mut app.library.draft.as_mut().unwrap().content.questions[0];
    question.versions[0].prompt = "Which city lies on the Seine?".into();
    question.versions[0].reference = "Paris".into();
    click(&mut app, &ctx, "Example of a model’s answer");
    let reply = "The Seine crosses three large cities.\n\nParis";
    frame(&mut app, &ctx, vec![Input::Paste(reply.into())]);
    let page = visible(&mut app, &ctx);
    assert!(page.contains("Correct. Every point."), "{page}");
    let question = &app.library.draft.as_ref().unwrap().content.questions[0];
    assert_eq!(question.trial, reply);
}

#[test]
fn a_new_question_comes_into_view_from_the_end_of_the_page() {
    let w = Workspace::new("question-in-view");
    let mut app = w.app();
    // The other questions fold away in steps, as they do on a screen.
    let ctx = Context::default();
    install(&ctx);
    app.navigate(Page::Library);
    click(&mut app, &ctx, "New question set");
    click(&mut app, &ctx, "Short answers");
    click(&mut app, &ctx, "More options");
    let size = vec2(1160., 600.);
    for _ in 0..3 {
        turn_wheel(&mut app, &ctx, size, -900.);
        let output = frame_at(&mut app, &ctx, size, vec![]);
        let add = text_place(&output, "Add question")
            .expect("Add question")
            .center();
        press_at(&mut app, &ctx, size, add);
        for _ in 0..60 {
            frame_at(&mut app, &ctx, size, vec![]);
        }
        let field = ctx.memory(|m| m.focused()).expect("the new question");
        let rect = ctx.read_response(field).unwrap().rect;
        assert!(rect.top() > 60. && rect.bottom() < size.y, "{rect:?}");
    }
}
