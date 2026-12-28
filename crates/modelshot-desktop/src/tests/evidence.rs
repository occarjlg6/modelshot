//! What the result screens say, and that each control opens what it names.
use super::*;
use modelshot_core::bench::{Plan, Preset, Settings, Track};
use modelshot_engine::view::{Filter, Row, View};
use results::Tab;

/// Every place a text is painted beside the rail, from the top.
pub(super) fn places(app: &mut App, ctx: &Context, text: &str) -> Vec<Pos2> {
    frame(app, ctx, vec![]);
    let output = frame(app, ctx, vec![]);
    let mut found: Vec<Pos2> = output
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            Shape::Text(t) if t.galley.text() == text => Some(t.visual_bounding_rect().center()),
            _ => None,
        })
        .collect();
    found.retain(|at| at.x > 260.);
    found.sort_by(|a, b| a.y.total_cmp(&b.y));
    found
}

fn selected(app: &App) -> &str {
    app.reading.selected.as_ref().map_or("", |(id, _)| id)
}

/// A manual answer sheet, so a test decides what each response says.
fn sheet(plan: &Plan, name: &str, answer: impl Fn(usize) -> String) -> Record {
    Capture {
        model: Model::new(Provider::Manual, name.into()),
        plan: plan.clone(),
        parent_id: None,
        answers: Some((0..plan.requests()).map(|n| Some(answer(n))).collect()),
    }
    .run(Permissions::default(), |_, _, _| {})
    .unwrap()
}

fn quick() -> Plan {
    let settings = Settings {
        preset: Preset::Quick,
        ..Default::default()
    };
    Plan::new(settings, 5, 1).unwrap()
}

pub fn open_pair(app: &mut App, before: &Record, after: &Record) {
    let [a, b] = [before, after].map(|r| app.home.save(r, None).unwrap());
    app.perform(Action::Refresh).unwrap();
    app.perform(Action::Pin(a)).unwrap();
    app.perform(Action::CompareWith(b)).unwrap();
    assert!(app.comparison.is_some());
    statistics(app);
}

/// Marks for a review that gives, or takes away, every point.
fn review(app: &mut App, task: &str, pass: bool) {
    app.perform(Action::PrepareReview(task.into(), 1)).unwrap();
    let form = app.review.as_mut().unwrap();
    form.name = "Reviewer".into();
    for mark in &mut form.marks {
        mark.pass = Some(pass);
        mark.evidence = "Read against the question.".into();
    }
    app.perform(Action::SubmitReview).unwrap();
}

#[test]
fn both_lists_under_the_title_open_and_choose_a_snapshot() {
    let w = Workspace::new("title-lists");
    let mut app = w.app();
    let ctx = test_context();
    let (a, b) = modelshot_engine::simulated(17).unwrap();
    open_pair(&mut app, &a, &b);
    let (first, last) = (a.id().to_owned(), b.id().to_owned());

    click(&mut app, &ctx, "All correct → Some incorrect");
    let panel = visible(&mut app, &ctx);
    assert!(
        ["Before", "Now"]
            .iter()
            .all(|role| panel.lines().any(|line| line == *role)),
        "{panel}"
    );
    // The list opens and the panel stays behind it.
    let press = |app: &mut App, name: &str, nth: usize| {
        let at = places(app, &ctx, name)[nth];
        press_at(app, &ctx, WINDOW, at);
    };
    press(&mut app, "All correct  ·  Quick", 0);
    let named = places(&mut app, &ctx, "Some incorrect  ·  Quick");
    assert_eq!(named.len(), 2, "one in the panel and one in the list");
    assert!(app.reading.choosing);

    // A click beside the list closes only the list. The next one closes all.
    let beside = Pos2::new(1100., 760.);
    press_at(&mut app, &ctx, WINDOW, beside);
    visible(&mut app, &ctx);
    assert!(app.reading.choosing);
    press_at(&mut app, &ctx, WINDOW, beside);
    visible(&mut app, &ctx);
    assert!(!app.reading.choosing);

    // The newest snapshot is the first one in the list.
    click(&mut app, &ctx, "All correct → Some incorrect");
    press(&mut app, "All correct  ·  Quick", 0);
    press(&mut app, "Some incorrect  ·  Quick", 0);
    assert_eq!(app.baseline.as_ref().unwrap().entry.id, last);
    assert!(!app.reading.choosing);
    assert_eq!(app.current.as_ref().unwrap().entry.id, last);
    assert_ne!(first, last);
}

#[test]
fn a_list_under_the_title_is_in_front_of_its_panel_every_time() {
    let w = Workspace::new("title-front");
    let mut app = w.app();
    let ctx = test_context();
    let (a, b) = modelshot_engine::simulated(17).unwrap();
    open_pair(&mut app, &a, &b);
    click(&mut app, &ctx, "All correct → Some incorrect");
    // Both events of a quick click arrive in one frame, which brings the panel
    // and its list to the front together.
    let tap = |app: &mut App, at: Pos2| {
        ctx.input_mut(|i| i.time += 0.6);
        let button = |pressed| Input::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let events = vec![Input::PointerMoved(at), button(true), button(false)];
        frame(app, &ctx, events);
    };
    let opener = places(&mut app, &ctx, "All correct  ·  Quick")[0];
    let panel = ctx.layer_id_at(opener).unwrap();
    for time in 0..3 {
        tap(&mut app, opener);
        let entry = places(&mut app, &ctx, "Some incorrect  ·  Quick")[0];
        let front = ctx.layer_id_at(entry).unwrap();
        assert!(egui::Popup::is_any_open(&ctx) && front != panel, "{time}");
        tap(&mut app, opener);
        frame(&mut app, &ctx, vec![]);
        assert!(!egui::Popup::is_any_open(&ctx) && app.reading.choosing);
    }
    // A press that becomes no click brings the panel to the front, too.
    tap(&mut app, opener);
    let entry = places(&mut app, &ctx, "Some incorrect  ·  Quick")[0];
    let title = place(&mut app, &ctx, "Before");
    assert_eq!(ctx.layer_id_at(title), Some(panel));
    button_at(&mut app, &ctx, WINDOW, title, true);
    for step in 1..5 {
        let to = title + vec2(9. * step as f32, 0.);
        frame(&mut app, &ctx, vec![Input::PointerMoved(to)]);
    }
    button_at(&mut app, &ctx, WINDOW, title + vec2(36., 0.), false);
    frame(&mut app, &ctx, vec![]);
    assert!(egui::Popup::is_any_open(&ctx));
    assert_ne!(ctx.layer_id_at(entry), Some(panel));
}

#[test]
fn a_search_never_hides_the_answer_that_a_sign_or_button_names() {
    let w = Workspace::new("left-search");
    let mut app = w.app();
    let ctx = test_context();
    built_in_pair(&mut app);
    app.reading.tab = Tab::Answers;
    app.filter = "zzz".into();
    assert!(visible(&mut app, &ctx).contains("No matching answers"));
    app.reading.tab = Tab::Statistics;
    click(&mut app, &ctx, "View 2 changed answers");
    assert_eq!(listed(&mut app, &ctx), ["replay-001", "replay-003"]);

    app.filter = "zzz".into();
    app.read(Some(Filter::All), Some(("replay-004".into(), 1)));
    visible(&mut app, &ctx);
    assert_eq!(selected(&app), "replay-004");
}

#[test]
fn a_search_finds_the_names_that_the_list_shows() {
    let w = Workspace::new("search-names");
    let mut app = w.app();
    let ctx = test_context();
    let path = {
        let (record, _) = modelshot_engine::simulated(17).unwrap();
        app.home.save(&record, None).unwrap()
    };
    app.perform(Action::Open(path)).unwrap();
    app.read(Some(Filter::All), None);
    let view = app.view().unwrap();
    let mut spaced = 0;
    for row in &view.rows {
        for name in [&row.skill, &row.category] {
            let shown = style::readable(name);
            spaced += usize::from(shown.contains(' '));
            app.filter = shown.clone();
            let found = view.listed(Filter::All, &app.filter);
            assert!(found.iter().any(|r| r.id == row.id), "{shown}");
            // The benchmark's own spelling keeps working.
            assert!(!view.listed(Filter::All, name).is_empty(), "{name}");
        }
    }
    assert!(spaced > 0, "no name has two words");
    visible(&mut app, &ctx);
}

#[test]
fn a_review_that_changes_a_grade_is_named_in_the_comparison() {
    let w = Workspace::new("graded-another-way");
    let mut app = w.app();
    let ctx = test_context();
    let (record, _) = modelshot_engine::simulated(17).unwrap();
    let path = app.home.save(&record, None).unwrap();
    app.perform(Action::Refresh).unwrap();
    app.perform(Action::Open(path.clone())).unwrap();
    review(&mut app, "replay-001", false);
    let reviewed = app.current.as_ref().unwrap().entry.path.clone();
    app.perform(Action::Pin(path)).unwrap();
    app.perform(Action::CompareWith(reviewed)).unwrap();
    statistics(&mut app);
    let page = visible(&mut app, &ctx);
    assert!(
        page.contains("1 answer was graded in another way and is left out."),
        "{page}"
    );
    assert!(page.contains("kept their score"), "{page}");
    // The map agrees, because no answer got worse.
    assert!(page.contains("1 graded in another way"), "{page}");
    assert!(!page.contains("1 scored lower"), "{page}");
    // Nor did the model do anything between the two. The last of the caveats
    // stands at the end of the page.
    let size = vec2(WINDOW.x, 1100.);
    frame_at(&mut app, &ctx, size, vec![]);
    let page = texts(frame_at(&mut app, &ctx, size, vec![])).join("\n");
    for told in [
        "The same answers, graded again",
        "so a test would say nothing about the model.",
        "A change of the score says nothing about the model.",
    ] {
        assert!(page.contains(told), "{told}: {page}");
    }
}

#[test]
fn saving_a_review_says_so_and_goes_on_with_the_next_answer() {
    let w = Workspace::new("next-review");
    let mut app = w.app();
    let ctx = test_context();
    let settings = Settings {
        preset: Preset::Quick,
        writing: true,
        ..Default::default()
    };
    let plan = Plan::new(settings, 5, 1).unwrap();
    let record = sheet(&plan, "by-hand", |_| "A written answer.".into());
    let path = app.home.save(&record, None).unwrap();
    app.perform(Action::Open(path)).unwrap();
    app.read(Some(Filter::Ungraded), None);
    let waiting = listed(&mut app, &ctx);
    assert_eq!(waiting.len(), 2, "{waiting:?}");

    review(&mut app, &waiting[0], true);
    let page = visible(&mut app, &ctx);
    assert!(page.contains("Review saved in a new check."), "{page}");
    assert_eq!(app.reading.tab, Tab::Answers);
    // The reviewed answer has a grade now, so the next one is on screen.
    assert_eq!(selected(&app), waiting[1]);
    assert_eq!(listed(&mut app, &ctx), waiting[1..]);

    // In the whole list the reviewed answer stays open.
    app.reading.filter = Some(Filter::All);
    let last = waiting.last().unwrap();
    review(&mut app, last, true);
    visible(&mut app, &ctx);
    assert_eq!(selected(&app), last);
}

#[test]
fn pinning_the_open_snapshot_keeps_the_answer_on_screen() {
    let w = Workspace::new("pin-in-place");
    let mut app = w.app();
    let ctx = test_context();
    let (_, record) = modelshot_engine::simulated(17).unwrap();
    let path = app.home.save(&record, None).unwrap();
    app.perform(Action::Refresh).unwrap();
    app.perform(Action::Open(path.clone())).unwrap();
    app.read(Some(Filter::All), Some(("fresh-004".into(), 1)));
    visible(&mut app, &ctx);
    app.perform(Action::Pin(path)).unwrap();
    visible(&mut app, &ctx);
    assert_eq!(selected(&app), "fresh-004");
    assert_eq!(app.reading.filter, Some(Filter::All));
}

#[test]
fn a_difference_without_a_tint_is_explained() {
    let w = Workspace::new("line-ends");
    let mut app = w.app();
    let ctx = test_context();
    let plan = quick();
    let lines = |end: &str| {
        (0..60)
            .map(|n| format!("line {n}{end}"))
            .collect::<String>()
    };
    let long = lines("\n");
    let a = sheet(&plan, "a", |n| {
        if n == 0 { long.clone() } else { "same".into() }
    });
    let b = sheet(&plan, "b", |n| match n {
        0 => long.replace("line 50\n", "another line\n"),
        1 => "same\n".into(),
        _ => "same".into(),
    });
    open_pair(&mut app, &a, &b);
    app.page = Page::Compare;
    let tinted = "Tinted text differs between the two responses.";

    app.read(Some(Filter::All), Some(("replay-002".into(), 1)));
    let page = visible(&mut app, &ctx);
    assert!(page.contains("Only line breaks differ"), "{page}");
    assert!(!page.contains(tinted), "{page}");

    app.read(Some(Filter::All), Some(("replay-001".into(), 1)));
    let tall = vec2(1160., 2400.);
    frame_at(&mut app, &ctx, tall, vec![]);
    let page = texts(frame_at(&mut app, &ctx, tall, vec![])).join("\n");
    assert!(
        page.contains("Show all 60 lines  ·  more differences below"),
        "{page}"
    );
}

#[test]
fn history_is_offered_only_when_there_is_some() {
    let w = Workspace::new("history-offer");
    let mut app = w.app();
    let ctx = test_context();
    let (a, b) = modelshot_engine::simulated(17).unwrap();
    let path = app.home.save(&a, None).unwrap();
    app.perform(Action::Refresh).unwrap();
    app.perform(Action::Open(path)).unwrap();
    statistics(&mut app);
    click(&mut app, &ctx, "Export report");
    let page = visible(&mut app, &ctx);
    assert!(page.contains("There is no history to add yet."), "{page}");
    click(&mut app, &ctx, "Include history");
    assert!(!app.include_history);
    drop(b);
}

#[test]
fn a_pair_without_a_common_grade_explains_the_missing_test() {
    let w = Workspace::new("no-common-grade");
    let mut app = w.app();
    let ctx = test_context();
    let plan = quick();
    let a = sheet(&plan, "a", |_| "same".into());
    let b = Capture {
        model: Model::new(Provider::Manual, "b".into()),
        answers: Some(vec![None; plan.requests()]),
        plan,
        parent_id: None,
    }
    .run(Permissions::default(), |_, _, _| {})
    .unwrap();
    open_pair(&mut app, &a, &b);
    app.page = Page::Compare;
    let page = visible(&mut app, &ctx);
    assert!(page.contains("No comparable Replay scores"), "{page}");
    assert!(
        page.contains("No question was graded the same way in both checks."),
        "{page}"
    );
}

/// A plan with one written answer per track, which a person has to judge.
fn essays() -> Plan {
    let settings = Settings {
        preset: Preset::Quick,
        writing: true,
        ..Default::default()
    };
    Plan::new(settings, 5, 1).unwrap()
}

fn row(view: &View, test: impl Fn(&Row) -> bool) -> &Row {
    view.rows.iter().find(|row| test(row)).unwrap()
}

#[test]
fn a_review_goes_on_under_the_filter_that_the_list_opened_with() {
    let w = Workspace::new("review-opening");
    let mut app = w.app();
    let ctx = test_context();
    let (_, record) = modelshot_engine::simulated(17).unwrap();
    let path = app.home.save(&record, None).unwrap();
    app.perform(Action::Open(path)).unwrap();
    app.reading.tab = Tab::Answers;
    // Nobody chose a filter. The list opened with the answers below full credit.
    let below = listed(&mut app, &ctx);
    assert_eq!(app.reading.filter, None);
    assert!(below.len() > 1, "{below:?}");
    review(&mut app, &below[0], true);
    assert_eq!(listed(&mut app, &ctx), below[1..]);
    assert_eq!(app.reading.filter, Some(Filter::Below));
    assert_eq!(selected(&app), below[1]);
}

#[test]
fn a_recheck_with_written_answers_offers_to_judge_them() {
    let w = Workspace::new("judge-recheck");
    let mut app = w.app();
    let ctx = test_context();
    let plan = essays();
    let sheets = ["before", "after"].map(|name| sheet(&plan, name, |_| format!("Text {name}.")));
    let first = app.home.save(&sheets[0], None).unwrap();
    app.perform(Action::Open(first)).unwrap();
    let view = app.view().unwrap();
    let essay = row(&view, |row| row.waiting && row.track == Track::Replay)
        .id
        .clone();
    review(&mut app, &essay, true);
    let judged = app.current.as_ref().unwrap().entry.path.clone();
    let second = app.home.save(&sheets[1], None).unwrap();
    app.perform(Action::Pin(judged)).unwrap();
    app.perform(Action::CompareWith(second)).unwrap();
    statistics(&mut app);
    let page = visible(&mut app, &ctx);
    let sentence = "1 answer waits for your judgment and is left out.";
    assert!(page.contains(sentence), "{page}");
    assert!(!page.contains("lost its grade"), "{page}");
    // The analysis, the report and the terminal say the same.
    let told = app.comparison.as_ref().unwrap().warnings.join("\n");
    let same = "PARTIAL. 1 replay answer that had a grade waits for a judgment now.";
    assert!(told.contains(same), "{told}");
    assert!(!told.contains("now ungraded"), "{told}");
    app.read(Some(Filter::Changed), Some((essay.clone(), 1)));
    let page = visible(&mut app, &ctx);
    assert!(
        page.contains("To judge") && !page.contains("Newly ungraded"),
        "{page}"
    );
    click(&mut app, &ctx, "Judge this answer");
    assert_eq!(app.review.as_ref().unwrap().task, essay);
    // The other one that waits comes next, not a program or a lost answer.
    review(&mut app, &essay, true);
    visible(&mut app, &ctx);
    let view = app.view().unwrap();
    assert!(row(&view, |row| row.id == selected(&app)).waiting);
}

#[test]
fn a_long_answer_scrolls_with_the_keyboard() {
    let w = Workspace::new("answer-keys");
    let mut app = w.app();
    let ctx = test_context();
    let record = sheet(&quick(), "long", |_| "a line of the answer\n".repeat(20));
    let path = app.home.save(&record, None).unwrap();
    app.perform(Action::Open(path)).unwrap();
    app.read(Some(Filter::All), None);
    let title = "Model response";
    let height = |app: &mut App| {
        // The page glides to its place.
        (0..40).for_each(|_| drop(frame(app, &ctx, vec![])));
        text_place(&frame(app, &ctx, vec![]), title).map(|r| r.top())
    };
    let top = height(&mut app).unwrap();
    let chosen = selected(&app).to_owned();
    key(&mut app, &ctx, egui::Key::PageDown);
    let moved = height(&mut app);
    assert!(
        moved.is_none_or(|moved| moved < top - 40.),
        "{moved:?} after {top}"
    );
    assert_eq!(selected(&app), chosen);
    key(&mut app, &ctx, egui::Key::Home);
    assert_eq!(height(&mut app), Some(top));
}

#[test]
fn a_filter_that_hides_the_search_says_so() {
    let w = Workspace::new("hidden-match");
    let mut app = w.app();
    let ctx = test_context();
    let (_, record) = modelshot_engine::simulated(17).unwrap();
    let path = app.home.save(&record, None).unwrap();
    app.perform(Action::Open(path)).unwrap();
    app.read(Some(Filter::Below), None);
    let view = app.view().unwrap();
    let right = row(&view, |row| !row.below && !row.ungraded).id.clone();
    app.filter = right.clone();
    let page = visible(&mut app, &ctx);
    assert!(
        page.contains("The filter hides 1 answer that matches."),
        "{page}"
    );
    click(&mut app, &ctx, "Search all answers");
    assert!(visible(&mut app, &ctx).contains("Expected answer"));
    assert_eq!((app.filter.as_str(), selected(&app)), (&*right, &*right));
}

#[test]
fn a_second_click_in_recent_stays_on_the_snapshot() {
    let w = Workspace::new("recent-twice");
    let mut app = w.app();
    let ctx = test_context();
    let (a, b) = modelshot_engine::simulated(17).unwrap();
    let [first, _] = [&a, &b].map(|r| app.home.save(r, None).unwrap());
    app.perform(Action::Refresh).unwrap();
    app.perform(Action::Pin(first)).unwrap();
    app.navigate(Page::Snapshots);
    let name = crate::model_name(app.history.entries.last().unwrap()).to_owned();
    for _ in 0..2 {
        frame(&mut app, &ctx, vec![]);
        let output = frame(&mut app, &ctx, vec![]);
        let recent = output.shapes.iter().find_map(|s| match &s.shape {
            Shape::Text(t) if t.galley.text() == name && t.pos.x < 150. => {
                Some(t.visual_bounding_rect().center())
            }
            _ => None,
        });
        press_at(&mut app, &ctx, WINDOW, recent.unwrap());
        frame(&mut app, &ctx, vec![]);
        assert!(app.comparison.is_some());
        assert_eq!(app.page, Page::Inspect);
    }
}

#[test]
fn a_cut_line_says_whether_the_difference_is_further_down() {
    let ctx = test_context();
    let offer = "Show the whole text";
    let below = "Show the whole text  ·  more differences below";
    let words = "the same words again ".repeat(200);
    // One long word has word ranges, and many words have too many for them.
    for long in [words, format!("again {}", "a".repeat(4000))] {
        let last = [format!("{long}first"), format!("{long}second")];
        let first = [format!("first {long}"), format!("second {long}")];
        // Only the other answer has something here that this one lacks.
        let lacks = [long.clone(), format!("more {long}")];
        for ([text, other], wanted) in [(last, below), (first, offer), (lacks, offer)] {
            let difference = modelshot_engine::diff::compare(&text, &other);
            let mut output = ctx.run_ui(RawInput::default(), |ui| {
                reader::code(ui, egui::Id::unique("cut"), &text, Some(&difference.before));
            });
            output.textures_delta.clear();
            let shown = texts(output);
            assert!(shown.iter().any(|s| s == wanted), "{wanted}: {shown:?}");
        }
    }
}

#[test]
fn enter_on_an_export_button_leaves_the_choice_of_the_name() {
    let w = Workspace::new("export-enter");
    let mut app = w.app();
    let ctx = test_context();
    let (a, _) = modelshot_engine::simulated(17).unwrap();
    let path = app.home.save(&a, None).unwrap();
    app.perform(Action::Open(path)).unwrap();
    statistics(&mut app);
    let folder = app.home.exports().unwrap();
    click(&mut app, &ctx, "Export report");
    let button = place(&mut app, &ctx, "Export check HTML…");
    // Tab until the keyboard is on the button.
    for _ in 0..60 {
        key(&mut app, &ctx, egui::Key::Tab);
        frame(&mut app, &ctx, vec![]);
        let focused = ctx.memory(|m| m.focused());
        let rect = focused.and_then(|id| ctx.viewport(|v| Some(v.prev_pass.widgets.get(id)?.rect)));
        if rect.is_some_and(|rect| rect.contains(button)) {
            break;
        }
    }
    key(&mut app, &ctx, egui::Key::Enter);
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![]);
    }
    assert!(app.picker.is_some(), "{:?}", app.status);
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 0);
}

#[test]
fn the_smallest_list_keeps_the_attempt_and_shortens_the_id() {
    use modelshot_core::study::{Observation, Response, Status};
    let w = Workspace::new("small-list");
    let mut app = w.app();
    let ctx = test_context();
    let settings = Settings {
        preset: Preset::Quick,
        ..Default::default()
    };
    let plan = Plan::new(settings, 5, 3).unwrap();
    let slots = plan
        .tasks
        .iter()
        .flat_map(|task| [1, 2, 3].map(|n| (task, n)));
    let rows = slots.map(|(task, attempt)| {
        let response = Response::unavailable(Status::InvalidResponse);
        Observation::new(task, attempt, response, None).unwrap()
    });
    let rows = rows.collect();
    let model = Model::new(Provider::Manual, "external".into());
    let record = Record::new(model, plan, None, rows).unwrap();
    let path = app.home.save(&record, None).unwrap();
    app.perform(Action::Open(path)).unwrap();
    app.reading.tab = Tab::Answers;
    let size = vec2(774., 600.);
    frame_at(&mut app, &ctx, size, vec![]);
    let output = frame_at(&mut app, &ctx, size, vec![]);
    let rect = |wanted: &str| text_place(&output, wanted).unwrap_or_else(|| panic!("{wanted}"));
    let note = rect("Invalid response");
    for attempt in ["1/3", "2/3", "3/3"] {
        let shown = rect(&format!(" · {attempt}"));
        assert!(shown.right() < note.left(), "{attempt}: {shown:?} {note:?}");
    }
}

#[test]
fn the_open_snapshot_returns_as_it_was_left() {
    let w = Workspace::new("recent-view");
    let mut app = w.app();
    let ctx = test_context();
    let (a, b) = modelshot_engine::simulated(17).unwrap();
    open_pair(&mut app, &a, &b);
    let name = crate::model_name(&app.current.as_ref().unwrap().entry).to_owned();
    for (view, tab) in [(Page::Compare, "Compare"), (Page::Inspect, "This check")] {
        click(&mut app, &ctx, tab);
        assert_eq!(app.page, view);
        frame(&mut app, &ctx, vec![]);
        app.navigate(Page::Library);
        frame(&mut app, &ctx, vec![]);
        let output = frame(&mut app, &ctx, vec![]);
        let recent = output.shapes.iter().find_map(|s| match &s.shape {
            Shape::Text(t) if t.galley.text() == name && t.pos.x < 150. => {
                Some(t.visual_bounding_rect().center())
            }
            _ => None,
        });
        press_at(&mut app, &ctx, WINDOW, recent.unwrap());
        assert_eq!(app.page, view);
    }
    // The example of the tour is a comparison, which was not left open.
    app.take_tour().unwrap();
    frame(&mut app, &ctx, vec![]);
    assert_eq!(app.page, Page::Compare);
    frame(&mut app, &ctx, vec![]);
    app.end_tour(&ctx, true);
    assert!(app.shell.alone);
}

#[test]
fn the_review_of_another_answer_starts_at_its_first_line() {
    let w = Workspace::new("review-scroll");
    let mut app = w.app();
    let ctx = test_context();
    let record = sheet(&quick(), "long", |_| "a line of the answer\n".repeat(60));
    let path = app.home.save(&record, None).unwrap();
    app.perform(Action::Open(path)).unwrap();
    let title = "Model response";
    let height = |app: &mut App| {
        (0..40).for_each(|_| drop(frame(app, &ctx, vec![])));
        text_place(&frame(app, &ctx, vec![]), title).map(|r| r.top())
    };
    app.perform(Action::PrepareReview("replay-001".into(), 1))
        .unwrap();
    let top = height(&mut app).unwrap();
    // The answer to be judged moves with the keyboard, and the form stays.
    key(&mut app, &ctx, egui::Key::PageDown);
    assert!(height(&mut app).is_none_or(|moved| moved < top - 40.));
    assert!(visible(&mut app, &ctx).contains("Reviewer name"));
    app.perform(Action::PrepareReview("replay-002".into(), 1))
        .unwrap();
    let again = height(&mut app).unwrap();
    assert!((again - top).abs() < 60., "{again} after {top}");
    // So does the answer to the same question in another snapshot, while the
    // manual beside it stands still.
    key(&mut app, &ctx, egui::Key::PageDown);
    assert!(height(&mut app).is_none_or(|moved| moved < top - 40.));
    app.review = None;
    let next = sheet(&quick(), "next", |_| "a line of the answer\n".repeat(60));
    let path = app.home.save(&next, None).unwrap();
    app.perform(Action::Open(path)).unwrap();
    app.shell.book.read(modelshot_guide::Place::default());
    app.perform(Action::PrepareReview("replay-002".into(), 1))
        .unwrap();
    let again = height(&mut app).unwrap();
    assert!((again - top).abs() < 60., "{again} after {top}");
    assert!(app.shell.book.is_open());
    let first = |app: &mut App| {
        let heading = "Get started";
        text_place(&frame(app, &ctx, vec![]), heading).map(|r| r.top())
    };
    let stands = first(&mut app);
    assert!(stands.is_some(), "{}", visible(&mut app, &ctx));
    key(&mut app, &ctx, egui::Key::PageDown);
    assert!(height(&mut app).is_none_or(|moved| moved < top - 40.));
    assert_eq!(first(&mut app), stands);
}

#[test]
fn both_models_of_a_comparison_are_in_its_title_and_its_tooltip() {
    let w = Workspace::new("both-names");
    let mut app = w.app();
    let ctx = test_context();
    let plan = quick();
    let names = [
        "sample-lab/assistant-3.1-instruct-2026-10",
        "sample-lab/assistant-4.2-instruct-2026-12",
    ];
    let [a, b] = names.map(|name| sheet(&plan, name, |_| "no".into()));
    open_pair(&mut app, &a, &b);
    let size = vec2(880., 600.);
    frame_at(&mut app, &ctx, size, vec![]);
    let output = frame_at(&mut app, &ctx, size, vec![]);
    // A text that the toolkit cuts off still has all its letters here.
    let title = output.shapes.iter().find_map(|s| match &s.shape {
        Shape::Text(t) if t.galley.text().contains(" → ") => {
            assert!(!t.galley.elided, "{}", t.galley.text());
            Some(t.galley.text().to_owned())
        }
        _ => None,
    });
    let title = title.expect("a title with both names");
    let (first, second) = title.split_once(" → ").unwrap();
    for (shown, end) in [(first, "10"), (second, "12")] {
        assert!(shown.starts_with("sam") && shown.ends_with(end), "{title}");
    }
    let output = frame_at(&mut app, &ctx, size, vec![]);
    let at = text_place(&output, &title).unwrap().center();
    frame_at(&mut app, &ctx, size, vec![Input::PointerMoved(at)]);
    for time in 1..4 {
        let time = Some(ctx.input(|i| i.time) + f64::from(time));
        frame_when(&mut app, &ctx, size, time, vec![]);
    }
    let page = texts(frame_at(&mut app, &ctx, size, vec![])).join("\n");
    assert!(names.iter().all(|name| page.contains(name)), "{page}");
}

#[test]
fn names_that_differ_in_the_middle_are_told_apart_in_a_comparison() {
    let w = Workspace::new("middle-names");
    let mut app = w.app();
    let ctx = test_context();
    let plan = quick();
    let names = ["3.1", "3.3"].map(|v| format!("meta-llama/llama-{v}-70b-instruct-preview"));
    let [a, b] = names
        .each_ref()
        .map(|name| sheet(&plan, name, |_| "no".into()));
    open_pair(&mut app, &a, &b);
    app.perform(Action::Refresh).unwrap();
    for size in [WINDOW, vec2(880., 600.)] {
        frame_at(&mut app, &ctx, size, vec![]);
        let page = texts(frame_at(&mut app, &ctx, size, vec![]));
        let title = page.iter().find(|line| line.contains(" → ")).unwrap();
        let (first, second) = title.split_once(" → ").unwrap();
        assert!(first.contains("3.1") && second.contains("3.3"), "{title}");
    }
    // The two closed lists below the title.
    app.reading.choosing = true;
    ctx.enable_accesskit();
    let size = vec2(733., 500.);
    frame_at(&mut app, &ctx, size, vec![]);
    let output = frame_at(&mut app, &ctx, size, vec![]);
    let heard = output.platform_output.accesskit_update.clone().unwrap();
    let page = texts(output);
    let chosen = page.iter().filter(|line| line.contains("  ·  Quick"));
    let chosen: Vec<_> = chosen.collect();
    assert_eq!(chosen.len(), 2, "{page:?}");
    for (version, line, whole) in [("3.1", chosen[0], &names[0]), ("3.3", chosen[1], &names[1])] {
        assert!(line.contains("…") && line.contains(version), "{line}");
        let value = |node: &egui::accesskit::Node| node.value().is_some_and(|v| v.contains(whole));
        assert!(heard.nodes.iter().any(|(_, node)| value(node)), "{whole}");
    }
}

#[test]
fn long_names_are_told_apart_in_the_lists_of_snapshots() {
    let w = Workspace::new("list-names");
    let mut app = w.app();
    let ctx = test_context();
    let plan = quick();
    let names = ["opus-5.6", "haiku-5.5"]
        .map(|v| format!("sample-laboratory/assistant-{v}-large-instruct-preview"));
    for name in &names {
        let sheet = sheet(&plan, name, |_| "no".into());
        app.home.save(&sheet, None).unwrap();
    }
    app.perform(Action::Refresh).unwrap();
    app.navigate(Page::Snapshots);
    // The list of recent ones in the sidebar, which has little room.
    let recent = visible(&mut app, &ctx);
    let cut = |word: &str| {
        let mut lines = recent.lines();
        lines.any(|line| line.contains('…') && line.contains(word))
    };
    assert!(cut("opus-5.6") && cut("haiku-5.5"), "{recent}");
    let size = vec2(880., 600.);
    frame_at(&mut app, &ctx, size, vec![]);
    let output = frame_at(&mut app, &ctx, size, vec![]);
    let page = texts(output.clone());
    let shown: Vec<_> = page.iter().filter(|t| t.starts_with("sample")).collect();
    assert!(shown.iter().all(|name| name.contains('…')), "{shown:?}");
    let told = shown[0].contains("assistant-haik") && shown[1].contains("assistant-opus");
    assert!(told, "{shown:?}");
    // The whole name is one hover away.
    let at = text_place(&output, shown[0]).unwrap().center();
    frame_at(&mut app, &ctx, size, vec![Input::PointerMoved(at)]);
    for time in 1..4 {
        let time = Some(ctx.input(|i| i.time) + f64::from(time));
        frame_when(&mut app, &ctx, size, time, vec![]);
    }
    let page = texts(frame_at(&mut app, &ctx, size, vec![]));
    assert!(page.contains(&names[1]), "{page:?}");
}

#[test]
fn without_room_for_the_chart_nothing_covers_the_exact_tests() {
    use modelshot_lang::{Language, speak_here};
    let w = Workspace::new("german-chart");
    let mut app = w.app();
    let ctx = test_context();
    let (a, b) = modelshot_engine::simulated(17).unwrap();
    open_pair(&mut app, &a, &b);
    app.reading.tab = Tab::Details;
    speak_here(Language::German);
    // The window at 880 by 600 with text at 120 percent.
    let size = vec2(733., 2000.);
    frame_at(&mut app, &ctx, size, vec![]);
    let output = frame_at(&mut app, &ctx, size, vec![]);
    speak_here(Language::English);
    let tests: Vec<Rect> = output
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            Shape::Text(t) if t.galley.text().starts_with("p = ") => {
                Some(t.visual_bounding_rect().intersect(s.clip_rect))
            }
            _ => None,
        })
        .filter(|rect| rect.is_positive())
        .collect();
    assert!(!tests.is_empty());
    for shape in &output.shapes {
        if let Shape::Circle(mark) = &shape.shape {
            let around = mark.visual_bounding_rect();
            let covered = tests.iter().find(|rect| rect.intersects(around));
            assert_eq!(covered, None, "{mark:?}");
        }
    }
}

#[test]
fn an_answer_without_a_grade_says_whether_its_question_is_repeated() {
    use modelshot_core::study::{Observation, Response, Status};
    use modelshot_lang::{Language, speak_here};
    let w = Workspace::new("ungraded-ids");
    let mut app = w.app();
    let ctx = test_context();
    let plan = quick();
    let rows = plan.tasks.iter().map(|task| {
        let response = Response::unavailable(Status::BudgetSkipped);
        Observation::new(task, 1, response, None).unwrap()
    });
    let rows = rows.collect();
    let model = Model::new(Provider::Manual, "external".into());
    let record = Record::new(model, plan, None, rows).unwrap();
    let path = app.home.save(&record, None).unwrap();
    app.perform(Action::Open(path)).unwrap();
    app.read(Some(Filter::Ungraded), None);
    for language in Language::ALL {
        speak_here(language);
        // The usual window, with text at 120 percent.
        let size = vec2(967., 679.);
        frame_at(&mut app, &ctx, size, vec![]);
        // The list only. The open answer has room for the whole name.
        let shown = frame_at(&mut app, &ctx, size, vec![]).shapes;
        let list = shown.iter().filter_map(|s| match &s.shape {
            Shape::Text(t) if t.pos.x < 560. => Some(t.galley.text()),
            _ => None,
        });
        let list: Vec<_> = list.collect();
        for start in ["r", "f"] {
            let named = |t: &&str| t.starts_with(start) && t.ends_with("004");
            assert!(list.iter().any(named), "{language:?} {start} in {list:?}");
        }
    }
    speak_here(Language::English);
}

#[test]
fn a_long_model_name_leaves_its_benchmark_in_the_choice() {
    let w = Workspace::new("choice-benchmark");
    let mut app = w.app();
    let ctx = test_context();
    let plan = quick();
    let names = ["a", "b"].map(|end| "sample-lab/assistant-with-a-very-long-name-".repeat(2) + end);
    let [a, b] = names.map(|name| sheet(&plan, &name, |_| "no".into()));
    open_pair(&mut app, &a, &b);
    app.perform(Action::Refresh).unwrap();
    app.comparison = None;
    app.baseline = None;
    app.page = Page::Compare;
    let page = visible(&mut app, &ctx);
    let chosen = page
        .lines()
        .find(|line| line.contains("…") && line.contains("  ·  "));
    let chosen = chosen.unwrap_or_else(|| panic!("{page}"));
    assert!(chosen.contains("  ·  Quick"), "{chosen}");
}
