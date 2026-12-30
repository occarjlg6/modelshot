//! Every page and dialog at every supported size, checked on the shapes egui
//! paints. This needs no display and finds what a compiler cannot: text cut
//! at the edge of the window, labels on top of each other, colors too close
//! to read and a main action that scrolled away.
use super::*;
use egui::{FullOutput, Theme, accesskit::Role, epaint::TextShape};
use modelshot_core::bench::{Plan, Preset, Settings, Task};
use modelshot_engine::interface::Sidebar;
use std::{collections::HashMap, path::Path};
use steps::Step;

mod book;
mod languages;
mod paint;
mod parity;
mod states;
pub use states::press;

pub(super) const LONG_NAME: &str = "example-lab/very-long-model-family-name-with-many-parts-instruct-preview-2026-12-01-quantized-q4-k-m:extended";

const SIZES: [Vec2; 7] = [
    vec2(880., 600.),
    // The narrowest one with the whole sidebar.
    vec2(RAIL_BELOW, 640.),
    WINDOW,
    vec2(1366., 768.),
    vec2(1920., 1080.),
    vec2(2560., 1440.),
    // The least a window keeps at any size of text.
    window::LEAST,
];

/// Saved snapshots in the states that change a page. All of them are
/// simulated or typed in, so nothing here contacts a provider.
struct Fixture {
    empty: Workspace,
    home: Workspace,
    pair: [PathBuf; 2],
    partial: PathBuf,
    large: [PathBuf; 2],
    named: [PathBuf; 2],
    /// The same answers, and then with words around some of them.
    format: [PathBuf; 2],
    first_version: PathBuf,
    rare: states::Rare,
}

impl Fixture {
    fn new(name: &str) -> Self {
        let home = Workspace::new(name);
        let store = home.app().home;
        let save = |record: &Record| store.save(record, None).unwrap();
        let answer = |plan: Plan, model: &str| {
            let capture = Capture {
                model: Model::new(Provider::Mock, model.into()),
                plan,
                parent_id: None,
                answers: None,
            };
            capture.run(Permissions::default(), |_, _, _| {}).unwrap()
        };
        let (a, b) = modelshot_engine::simulated(11).unwrap();
        let again = a.run().plan.recheck(12).unwrap();
        let settings = Settings {
            preset: Preset::Thorough,
            ..Default::default()
        };
        let many = Plan::new(settings, 3, 2).unwrap();
        let more = many.recheck(5).unwrap();
        let quick = Plan::new(Settings::default(), 6, 1).unwrap();
        let listed = |plan: Plan, answers: Vec<Option<String>>| {
            let capture = Capture {
                model: Model::new(Provider::Manual, LONG_NAME.into()),
                answers: Some(answers),
                plan,
                parent_id: None,
            };
            capture.run(Permissions::default(), |_, _, _| {}).unwrap()
        };
        let typed = |plan: Plan, answer: &str| {
            let answers = vec![Some(answer.into()); plan.requests()];
            listed(plan, answers)
        };
        let format = [0, 9].map(|wordy| {
            let tasks = quick.tasks.iter().enumerate();
            let answer = |(i, task): (usize, &Task)| match i < wordy {
                true => format!("Here it is:\n\n{}", task.reference),
                false => task.reference.clone(),
            };
            let answers = tasks.map(|t| Some(answer(t))).collect();
            save(&listed(quick.clone(), answers))
        });
        let first = typed(quick, "A typed answer");
        let second = typed(first.run().plan.recheck(7).unwrap(), "Another answer");
        let first_version = home.0.join("first-version.json");
        modelshot_core::demo(9)
            .unwrap()
            .1
            .save(&first_version)
            .unwrap();
        Self {
            pair: [save(&a), save(&b)],
            partial: save(&answer(again, "flaky")),
            large: [
                save(&answer(many, "perfect")),
                save(&answer(more, "regressed")),
            ],
            named: [save(&first), save(&second)],
            format,
            first_version,
            rare: states::Rare::new(&home.0),
            empty: Workspace::new(&format!("{name}-empty")),
            home,
        }
    }
}

struct Screen {
    name: &'static str,
    /// The control that has to stay in view at every size.
    action: &'static str,
    above: Above,
    prepare: fn(&Fixture, &mut App, &Context),
}

/// What floats above the page, which shows through around it.
#[derive(Clone, Copy, PartialEq)]
enum Above {
    Nothing,
    /// It leaves the page within reach.
    Menu,
    /// It keeps the keyboard until it closes.
    Dialog,
    /// A dialog in a small window and a part of the page in a larger one.
    Perhaps,
}

fn screen(
    name: &'static str,
    action: &'static str,
    prepare: fn(&Fixture, &mut App, &Context),
) -> Screen {
    Screen {
        name,
        action,
        above: Above::Nothing,
        prepare,
    }
}

fn menu(
    name: &'static str,
    action: &'static str,
    prepare: fn(&Fixture, &mut App, &Context),
) -> Screen {
    Screen {
        above: Above::Menu,
        ..screen(name, action, prepare)
    }
}

fn dialog(
    name: &'static str,
    action: &'static str,
    prepare: fn(&Fixture, &mut App, &Context),
) -> Screen {
    Screen {
        above: Above::Dialog,
        ..screen(name, action, prepare)
    }
}

fn tour_at<const STEP: usize>(_: &Fixture, app: &mut App, ctx: &Context) {
    app.take_tour().unwrap();
    app.turn(STEP);
    frame(app, ctx, vec![]);
}

fn compare(app: &mut App, [a, b]: &[PathBuf; 2]) {
    app.perform(Action::Pin(a.clone())).unwrap();
    app.perform(Action::CompareWith(b.clone())).unwrap();
    assert_eq!(app.page, Page::Compare);
    app.reading.tab = results::Tab::Statistics;
}

fn open(app: &mut App, path: &Path) {
    app.perform(Action::Open(path.to_owned())).unwrap();
    app.page = Page::Inspect;
    app.reading.tab = results::Tab::Statistics;
}

fn hosted(app: &mut App) {
    app.editor.chosen = true;
    app.editor.provider = Provider::Openrouter;
    app.editor.name = "example-lab/model".into();
}

/// Five comparable runs, a day apart, made from one saved snapshot. Their
/// scores are apart, close and equal, up to both ends of the chart.
fn week(app: &mut App, path: &Path) {
    const DAY: u64 = 86_400_000;
    let last = Opened::load(path.to_owned()).unwrap().entry;
    assert!(last.series.is_some());
    let scores = [(1., 1.), (0.9, 1.), (0.8, 0.5), (0.5, 0.52), (0., 0.)];
    let days = (0..5).rev().zip(scores);
    app.history.entries = days
        .map(|(days, (replay, fresh))| Entry {
            id: format!("{days:064}"),
            time_ms: last.time_ms - days * DAY,
            replay: Some(replay),
            fresh: Some(fresh),
            ..last.clone()
        })
        .collect();
    app.page = Page::Snapshots;
}

/// A run on screen, without a worker behind it.
fn job(app: &mut App, scheduled: bool) {
    let (sender, events) = mpsc::channel();
    // Keep the channel open, as a worker that is still busy would.
    std::mem::forget(sender);
    app.job = Some(Job {
        events,
        cancel: Arc::new(false.into()),
        provider: Provider::Mock,
        scheduled,
        progress: 4,
        total: 12,
        waiting: None,
        base: None,
    });
}

fn screens() -> Vec<Screen> {
    let mut all = usual();
    all.extend(states::screens());
    all.extend(book::screens());
    all
}

fn usual() -> Vec<Screen> {
    vec![
        screen("welcome", "Add a model", |_, _, _| {}),
        screen("models", "Add a model", |_, _, _| {}),
        screen("models, one", "Add a model", |_, app, _| {
            app.history.entries.truncate(1);
        }),
        screen("models, sidebar", "Add a model", |_, app, _| {
            app.interface.navigation = Navigation::Sidebar;
        }),
        menu("menu", "Settings", |_, app, ctx| {
            click(app, ctx, "Menu");
        }),
        screen("snapshots", "", |f, app, _| {
            app.perform(Action::Pin(f.pair[0].clone())).unwrap();
            app.page = Page::Snapshots;
        }),
        screen("snapshots, score history", "", |f, app, _| {
            week(app, &f.pair[0]);
        }),
        screen("damaged files", "", |_, app, _| {
            app.preferences_issue = true;
            app.page = Page::Snapshots;
            app.status = Some(("A long problem report. ".repeat(12), true));
            let path = |name: &str| app.home.snapshots().join(name);
            app.history.pending = vec![path("interrupted.partial")];
            app.history.invalid = vec![path(&format!("{LONG_NAME}.modelshot"))];
        }),
        screen("new", "Continue", |_, app, _| app.page = Page::New),
        screen("new, hosted", "Continue", |_, app, _| {
            app.page = Page::New;
            hosted(app);
        }),
        screen(
            "new, more options",
            "Which model do you use?",
            |_, app, ctx| {
                app.page = Page::New;
                hosted(app);
                unfold(ctx, Step::Model);
            },
        ),
        screen("new, questions", "Continue", |_, app, _| {
            app.page = Page::New;
            hosted(app);
            app.editor.step = Step::Questions;
        }),
        screen("new, questions typed", "Continue", |_, app, ctx| {
            app.page = Page::New;
            hosted(app);
            app.editor.step = Step::Questions;
            app.editor.sheet.type_for_a_test(&[
                ("How much VAT is in 121 euros at 21%?", "21"),
                ("What is the capital of Portugal?", ""),
                ("How many days does February have in a leap year?", "29"),
            ]);
            click(app, ctx, "Continue");
        }),
        screen("new, questions chosen", "Continue", |_, app, _| {
            app.page = Page::New;
            hosted(app);
            app.editor.step = Step::Questions;
            app.editor
                .use_pack(modelshot_engine::example::pack().unwrap());
        }),
        screen(
            "new, questions, more options",
            "What do you want to ask it?",
            |_, app, ctx| {
                app.page = Page::New;
                hosted(app);
                app.editor.step = Step::Questions;
                app.editor.use_preset(Preset::Standard);
                unfold(ctx, Step::Questions);
            },
        ),
        screen("check", "Check now", |_, app, _| {
            app.editor
                .use_pack(modelshot_engine::example::pack().unwrap());
            app.page = Page::Confirm { schedule: false };
        }),
        screen("check, manual", "Import answers…", |_, app, _| {
            app.editor.provider = Provider::Manual;
            app.editor.name = "typed by hand".into();
            app.page = Page::Confirm { schedule: false };
        }),
        screen("check again", "Check now", |f, app, _| {
            open(app, &f.pair[0]);
            app.perform(Action::Recheck).unwrap();
        }),
        screen("recheck", "Check now", |f, app, _| {
            open(app, &f.pair[0]);
            app.perform(Action::Recheck).unwrap();
            app.page = Page::New;
        }),
        screen("recheck, another model", "Check now", |f, app, _| {
            open(app, &f.pair[0]);
            let current = app.current.clone().unwrap();
            app.another_model(&current);
        }),
        screen("schedule", "Review schedule", |f, app, _| {
            app.perform(Action::Pin(f.pair[0].clone())).unwrap();
            app.page = Page::Schedule;
        }),
        screen("schedule, empty", "Check a model first", |_, app, _| {
            app.history.entries.clear();
            app.baseline = None;
            app.page = Page::Schedule;
        }),
        screen("schedule, choose", "Check to repeat", |_, app, _| {
            app.baseline = None;
            app.page = Page::Schedule;
        }),
        screen("schedule, running", "Stop schedule", |f, app, _| {
            // The state of an armed schedule, built by hand. Nothing polls it.
            let model = Model::new(Provider::Mock, "perfect".into());
            let day = Duration::from_secs(86_400);
            app.timer = Some(Timer {
                clock: Schedule::new(Instant::now(), day, Some(7), &model, false).unwrap(),
                key: None,
                model,
                permissions: Permissions::default(),
                base: Arc::new(Opened::load(f.pair[0].clone()).unwrap()),
            });
            app.page = Page::Schedule;
        }),
        screen("check, hosted", "Check now", |_, app, _| {
            hosted(app);
            app.editor.name = LONG_NAME.into();
            app.editor.settings.code = true;
            app.page = Page::Confirm { schedule: false };
        }),
        screen("review, schedule", "Start schedule", |f, app, _| {
            app.perform(Action::Pin(f.pair[0].clone())).unwrap();
            let base = app.baseline.clone().unwrap();
            app.edit_recheck(base.study().unwrap());
            app.page = Page::Confirm { schedule: true };
        }),
        screen("run", "Stop", |_, app, _| {
            app.editor.name = LONG_NAME.into();
            job(app, false);
        }),
        screen("scheduled run", "", |f, app, _| {
            open(app, &f.pair[0]);
            job(app, true);
        }),
        screen("benchmarks", "New question set", |_, app, _| {
            app.page = Page::Library;
        }),
        screen("benchmark", "Use in a new check", |_, app, ctx| {
            app.page = Page::Library;
            click(app, ctx, "BIG-Bench Extra Hard");
        }),
        screen("marketplace", "Refresh", |_, app, ctx| {
            market::visit(app, ctx);
        }),
        screen("marketplace, benchmark", "Download", |_, app, ctx| {
            market::visit(app, ctx);
            click(app, ctx, "Dates and calendars");
        }),
        screen("new benchmark", "Grading method", |_, app, _| {
            app.write_benchmark();
        }),
        screen("benchmark draft", "Save question set", |_, app, ctx| {
            app.write_benchmark();
            click(app, ctx, "Short answers");
        }),
        screen("result", "Check again", |f, app, _| {
            compare(app, &f.pair);
            app.reading.tab = results::Tab::Result;
        }),
        screen("result, question", "", |f, app, _| {
            compare(app, &f.pair);
            app.reading.tab = results::Tab::Result;
            app.open_first_question();
        }),
        screen("result, first", "Check again", |f, app, _| {
            open(app, &f.pair[0]);
            app.reading.tab = results::Tab::Result;
        }),
        screen("result, partial", "Check again", |f, app, _| {
            open(app, &f.partial);
            app.reading.tab = results::Tab::Result;
        }),
        screen("result, long names", "", |f, app, _| {
            compare(app, &f.named);
            app.reading.tab = results::Tab::Result;
        }),
        screen("result, wrong format", "", |f, app, _| {
            compare(app, &f.format);
            app.reading.tab = results::Tab::Result;
            app.open_first_question();
        }),
        menu("result, more", "Technical details", |f, app, ctx| {
            compare(app, &f.pair);
            app.reading.tab = results::Tab::Result;
            click(app, ctx, "More");
        }),
        screen("comparison", "View 2 changed answers", |f, app, _| {
            compare(app, &f.pair);
        }),
        screen("comparison, answers", "", |f, app, _| {
            compare(app, &f.pair);
            app.reading.open(None, None);
        }),
        screen("comparison, analysis", "", |f, app, _| {
            compare(app, &f.pair);
            app.reading.tab = results::Tab::Details;
        }),
        screen(
            "comparison, partial",
            "View 2 changed answers",
            |f, app, _| {
                compare(app, &[f.pair[0].clone(), f.partial.clone()]);
            },
        ),
        screen("comparison, missing answer", "", |f, app, _| {
            compare(app, &[f.pair[0].clone(), f.partial.clone()]);
            app.reading
                .open(Some(modelshot_engine::view::Filter::Ungraded), None);
        }),
        // The incomplete run as the baseline, whose own page shows another
        // score than the comparison does.
        screen("comparison, partial before", "", |f, app, _| {
            compare(app, &[f.partial.clone(), f.pair[1].clone()]);
        }),
        screen("comparison, 100 questions", "", |f, app, _| {
            compare(app, &f.large);
        }),
        screen("comparison, incompatible", "", |f, app, _| {
            compare(app, &[f.pair[0].clone(), f.named[0].clone()]);
            assert!(app.comparison.is_none());
        }),
        screen("comparison, long names", "", |f, app, _| {
            compare(app, &f.named);
        }),
        screen("comparison, long names, answers", "", |f, app, _| {
            compare(app, &f.named);
            app.reading
                .open(Some(modelshot_engine::view::Filter::All), None);
        }),
        screen("comparison, one snapshot", "", |f, app, _| {
            open(app, &f.named[0]);
            app.page = Page::Compare;
        }),
        screen("snapshot", "", |f, app, _| open(app, &f.named[0])),
        screen("snapshot, answers", "", |f, app, _| {
            open(app, &f.named[0]);
            app.reading.open(None, None);
        }),
        screen("snapshot, details", "", |f, app, _| {
            open(app, &f.named[0]);
            app.reading.tab = results::Tab::Details;
        }),
        screen("snapshot, partial", "", |f, app, _| {
            open(app, &f.partial);
        }),
        screen("snapshot, first version", "", |f, app, _| {
            open(app, &f.first_version);
        }),
        screen("settings", "Restore defaults", |_, app, _| {
            app.page = Page::Settings;
            app.window.problem = Some("The disk is full.".into());
        }),
        screen(
            "settings, sidebar collapsed",
            "Restore defaults",
            |_, app, _| {
                app.interface.navigation = Navigation::Sidebar;
                app.page = Page::Settings;
                app.interface.sidebar = Sidebar::Compact;
            },
        ),
        dialog("jump list", "", |_, app, _| {
            app.shell.jump = Some(Default::default());
        }),
        dialog("tour, headline", "Next", tour_at::<0>),
        dialog("tour, scores", "Next", tour_at::<1>),
        dialog("tour, certainty", "Next", tour_at::<2>),
        dialog("tour, answers", "Next", tour_at::<3>),
        dialog("tour, evidence", "Next", tour_at::<4>),
        dialog("tour, recheck", "Next", tour_at::<5>),
        dialog("tour, more", "Next", tour_at::<6>),
        dialog("tour, form", "Finish", tour_at::<7>),
        dialog("shortcuts", "Keyboard shortcuts", |_, app, _| {
            app.shell.dialog = Some(overlay::Dialog::Keys);
        }),
        dialog("about", "About Modelshot", |_, app, _| {
            app.shell.dialog = Some(overlay::Dialog::About);
        }),
        dialog("share, snapshot", "Copy image", |f, app, _| {
            open(app, &f.partial);
            app.share().unwrap();
        }),
        dialog("share, comparison", "Copy image", |f, app, _| {
            compare(app, &f.pair);
            app.share().unwrap();
        }),
        dialog("human review", "Save review", |f, app, _| {
            open(app, &f.pair[1]);
            app.perform(Action::PrepareReview("replay-001".into(), 1))
                .unwrap();
        }),
    ]
}

/// The type scale. A new size has to earn its place here first.
const SCALE: [f32; 7] = [
    size::DISPLAY,
    size::HEADLINE,
    size::TITLE,
    size::HEADING,
    size::BODY,
    size::SMALL,
    size::TINY,
];

/// Draw a screen until its layout is stable.
fn settle(app: &mut App, ctx: &Context, size: Vec2) -> FullOutput {
    for _ in 0..2 {
        frame_at(app, ctx, size, vec![]);
    }
    frame_at(app, ctx, size, vec![])
}

fn each_screen(fixture: &Fixture, ctx: &Context, mut check: impl FnMut(&Screen, &mut App)) {
    for screen in screens() {
        let home = match screen.name {
            "welcome" => &fixture.empty,
            _ => &fixture.home,
        };
        let mut app = home.first();
        (screen.prepare)(fixture, &mut app, ctx);
        // Confirmations float over the page until they are dismissed.
        app.status = app.status.take().filter(|(_, error)| *error);
        check(&screen, &mut app);
        // Reading the typeface is slow, so the screens share a context. Each
        // one forgets what the last one left behind.
        ctx.memory_mut(|memory| {
            let options = std::mem::take(&mut memory.options);
            *memory = Default::default();
            memory.options = options;
        });
    }
}

/// The text a frame shows, without what a page below a dialog or menu shows.
fn shown<'a>(
    screen: &Screen,
    output: &'a FullOutput,
    size: Vec2,
) -> Vec<(usize, &'a TextShape, Rect)> {
    let window = Rect::from_min_size(Pos2::ZERO, size);
    // Only what floats casts a shadow, and it is painted after the page.
    let raised = output.shapes.iter().rposition(|s| match &s.shape {
        Shape::Vec(parts) => {
            matches!(parts.first(), Some(Shape::Rect(shadow)) if shadow.blur_width > 0.)
        }
        _ => false,
    });
    let from = match screen.above {
        Above::Nothing => 0,
        Above::Perhaps => raised.unwrap_or(0),
        _ => raised.unwrap_or_else(|| panic!("nothing floats on {}", screen.name)),
    };
    let mut found = Vec::new();
    for (i, clipped) in output.shapes.iter().enumerate().skip(from) {
        let Shape::Text(text) = &clipped.shape else {
            continue;
        };
        if text.galley.text().trim().is_empty() {
            continue;
        }
        let rect = text.visual_bounding_rect();
        let part = rect.intersect(clipped.clip_rect).intersect(window);
        if part.height() > 2. {
            found.push((i, text, clipped.clip_rect.intersect(window)));
        }
    }
    found
}

fn check_layout(screen: &Screen, size: Vec2, output: &FullOutput) {
    let found = problems(screen, size, output);
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// What a person would see at once: text that is cut, covered or shortened,
/// and an action out of view.
fn problems(screen: &Screen, size: Vec2, output: &FullOutput) -> Vec<String> {
    let place = format!("{} at {}×{}", screen.name, size.x, size.y);
    let mut found = Vec::new();
    let mut expect = |fine: bool, what: String| {
        if !fine {
            found.push(format!("{place}: {what}"));
        }
    };
    let texts = shown(screen, output, size);
    expect(!texts.is_empty(), "nothing is shown".into());
    let mut parts: Vec<(&str, Rect)> = Vec::new();
    for (_, text, clip) in &texts {
        let content = text.galley.text();
        expect(!content.contains("use of widget ID"), content.into());
        for section in &text.galley.job.sections {
            let points = section.format.font_id.size;
            expect(SCALE.contains(&points), format!("{content:?} at {points}"));
        }
        let rect = text.visual_bounding_rect();
        expect(
            rect.left() >= clip.left() - 1. && rect.right() <= clip.right() + 1.,
            format!("{content:?} is cut, {rect:?} in {clip:?}"),
        );
        // A name can give way to the room there is. Half a time or half a
        // score would read as another one.
        let exact = content.contains(" UTC")
            || content.contains('%')
            || content.starts_with("Search ")
            || languages::is_label(content);
        expect(
            !(exact && text.galley.elided),
            format!("{content:?} is shortened"),
        );
        let part = rect.intersect(*clip);
        for (other, area) in &parts {
            let common = part.intersect(*area);
            expect(
                common.width() < 2. || common.height() < 3.,
                format!("{content:?} covers {other:?} by {:?}", common.size()),
            );
        }
        parts.push((content, part));
    }
    if !screen.action.is_empty() {
        let whole = texts.iter().any(|(_, text, clip)| {
            languages::says(text.galley.text(), screen.action)
                && clip.contains_rect(text.visual_bounding_rect())
        });
        expect(whole, format!("{:?} is out of view", screen.action));
    }
    found
}

#[test]
fn every_page_fits_every_supported_window() {
    let ctx = test_context();
    let mut found = Vec::new();
    each_screen(&Fixture::new("layout"), &ctx, |screen, app| {
        for size in SIZES {
            let output = settle(app, &ctx, size);
            found.extend(problems(screen, size, &output));
            found.extend(book::signs(screen, size, &ctx, &output));
        }
        // Someone may want the sidebar, or its icons alone in a wide window.
        // Then there is no menu.
        if screen.name == "menu" {
            return;
        }
        app.interface.navigation = Navigation::Sidebar;
        for sidebar in [Sidebar::Automatic, Sidebar::Compact] {
            app.interface.sidebar = sidebar;
            found.extend(problems(screen, WINDOW, &settle(app, &ctx, WINDOW)));
        }
    });
    assert!(found.is_empty(), "{}\n{}", found.len(), found.join("\n"));
}

#[test]
fn a_list_of_long_names_stays_in_the_window_with_every_date() {
    let ctx = test_context();
    let fixture = Fixture::new("picker");
    for size in SIZES {
        let mut app = fixture.home.app();
        open(&mut app, &fixture.named[0]);
        app.page = Page::Compare;
        settle(&mut app, &ctx, size);
        let find = |output: &FullOutput, wanted: &str| {
            let found = output.shapes.iter().find_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.text() == wanted => Some(t.visual_bounding_rect()),
                _ => None,
            });
            found.unwrap_or_else(|| panic!("no {wanted:?} at {size}"))
        };
        let closed = settle(&mut app, &ctx, size);
        let picker = find(&closed, "Select a saved check").center();
        let count = |output: &FullOutput| {
            let dates = output.shapes.iter().filter(|s| match &s.shape {
                Shape::Text(t) => {
                    let whole = Rect::from_min_size(Pos2::ZERO, size);
                    t.galley.text().starts_with("·  ")
                        && !t.galley.elided
                        && whole.contains_rect(t.visual_bounding_rect())
                }
                _ => false,
            });
            dates.count()
        };
        let before = count(&closed);
        press_at(&mut app, &ctx, size, picker);
        let open = settle(&mut app, &ctx, size);
        assert_eq!(count(&open), before + app.history.entries.len(), "{size}");
        ctx.memory_mut(|memory| {
            let options = std::mem::take(&mut memory.options);
            *memory = Default::default();
            memory.options = options;
        });
    }
}

#[test]
fn the_list_of_own_benchmarks_has_room_for_what_tells_them_apart() {
    let ctx = test_context();
    let w = Workspace::new("twins");
    let screen = menu("own benchmarks", "Write your own questions", |_, _, _| {});
    let mut pack = states::pack();
    pack.name = "house-rules-for-every-department-of-the-company".into();
    let long = "Somebody with a long name and many credits";
    let mut marks = Vec::new();
    for (author, terms, reason) in [
        ("Someone", "Private", "One."),
        ("Somebody else with a long name", "Private", "One."),
        (long, "CC0-1.0", "One."),
        (long, "CC-BY-4.0", "One."),
        (long, "CC-BY-4.0", "Another explanation."),
    ] {
        let manifest = pack.manifest.as_mut().unwrap();
        (manifest.author, manifest.license) = (author.into(), terms.into());
        pack.families[0].variants[0].rationale = reason.into();
        pack.seal().unwrap();
        w.app().home.add_pack(&pack).unwrap();
        marks.push(format!("file {}", &pack.fingerprint().unwrap()[..6]));
    }
    let apart = [
        "Someone",
        "Somebody else with a long na…",
        "CC0-1.0",
        &marks[3],
        &marks[4],
    ];
    for size in [vec2(window::LEAST.x, WINDOW.y), WINDOW] {
        let mut app = w.app();
        app.page = Page::New;
        app.editor.step = Step::Questions;
        states::press_in(&mut app, &ctx, size, "Other questions…");
        let output = settle(&mut app, &ctx, size);
        check_layout(&screen, size, &output);
        for apart in apart {
            let detail = format!("{apart} · v2 · 4 questions");
            let shown = output.shapes.iter().any(|s| match &s.shape {
                Shape::Text(t) => t.galley.text() == detail && !t.galley.elided,
                _ => false,
            });
            assert!(shown, "{detail} at {size}");
        }
        ctx.memory_mut(|memory| {
            let options = std::mem::take(&mut memory.options);
            *memory = Default::default();
            memory.options = options;
        });
    }
}

fn luminance(color: Color32) -> f32 {
    let linear = |value: u8| {
        let x = f32::from(value) / 255.;
        if x <= 0.04045 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(color.r()) + 0.7152 * linear(color.g()) + 0.0722 * linear(color.b())
}

/// The contrast ratio of WCAG 2.
pub fn contrast(a: Color32, b: Color32) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// The colors the letters of a text are painted in.
pub fn inks(text: &TextShape) -> Vec<Color32> {
    let mut found = Vec::new();
    for row in &text.galley.rows {
        let visuals = &row.visuals;
        for vertex in &visuals.mesh.vertices[visuals.glyph_vertex_range.clone()] {
            let color =
                text.override_text_color
                    .unwrap_or(if vertex.color == Color32::PLACEHOLDER {
                        text.fallback_color
                    } else {
                        vertex.color
                    });
            if !found.contains(&color) {
                found.push(color);
            }
        }
    }
    found
}

/// The texts in an area that are hard to read, with the reason.
fn faint(screen: &Screen, output: &FullOutput, area: Rect) -> Vec<String> {
    let mut found = Vec::new();
    for (index, text, clip) in shown(screen, output, WINDOW) {
        let at = text.visual_bounding_rect().intersect(clip).center();
        if !area.contains(at) {
            continue;
        }
        let mut below = Color32::BLACK;
        for clipped in &output.shapes[..index] {
            // A frame with a shadow paints both as one shape.
            let parts = match &clipped.shape {
                Shape::Vec(parts) => parts.as_slice(),
                shape => std::slice::from_ref(shape),
            };
            for part in parts {
                if let Shape::Rect(r) = part
                    && r.rect.contains(at)
                    && clipped.clip_rect.contains(at)
                {
                    below = below.blend(r.fill);
                }
            }
        }
        for ink in inks(text) {
            // Controls that are off fade on purpose. WCAG exempts them, but
            // their words should still be legible.
            let least = if ink.a() < 255 { 2.5 } else { 4.5 };
            let ratio = contrast(below.blend(ink), below);
            if ratio < least {
                let words = text.galley.text();
                found.push(format!("{words:?} at {ratio:.2} ({ink:?} on {below:?})"));
            }
        }
    }
    found
}

/// The controls in view in the last frame, for a pointer or the keyboard.
fn controls(ctx: &Context) -> Vec<(egui::Id, Rect)> {
    let window = Rect::from_min_size(Pos2::ZERO, WINDOW);
    ctx.viewport(|viewport| {
        let widgets = viewport.prev_pass.widgets.layers().flat_map(|(_, all)| all);
        widgets
            .filter(|w| w.enabled && w.sense.is_focusable() && w.interact_rect.is_positive())
            .map(|w| (w.id, w.interact_rect.intersect(window)))
            .collect()
    })
}

#[test]
fn every_text_is_readable_in_both_themes() {
    let ctx = test_context();
    let fixture = Fixture::new("contrast");
    let window = Rect::from_min_size(Pos2::ZERO, WINDOW);
    let mut bad = Vec::new();
    // The toolkit draws its letters again after every change of theme.
    for theme in [Theme::Light, Theme::Dark] {
        ctx.set_theme(theme);
        let mut tried = Vec::new();
        each_screen(&fixture, &ctx, |screen, app| {
            let still = settle(app, &ctx, WINDOW);
            let found = faint(screen, &still, window);
            if !found.is_empty() {
                bad.push(format!("{} in {theme:?}: {found:?}", screen.name));
            }
            // A control changes its colors under the pointer. The ones that
            // every page shares are tried once.
            for (_, area) in controls(&ctx) {
                if tried.contains(&area) {
                    continue;
                }
                tried.push(area);
                let pointed = frame(app, &ctx, vec![Input::PointerMoved(area.center())]);
                let found = faint(screen, &pointed, area);
                if !found.is_empty() {
                    let place = format!("{} in {theme:?} under the pointer", screen.name);
                    bad.push(format!("{place}: {found:?}"));
                }
            }
            frame(app, &ctx, vec![Input::PointerGone]);
        });
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// What is painted on a control and right around it.
fn painted(output: &FullOutput, control: Rect) -> String {
    let near = control.expand(4.);
    let shapes = output.shapes.iter();
    shapes
        .filter(|s| near.intersects(s.shape.visual_bounding_rect().intersect(s.clip_rect)))
        .map(|s| format!("{:?}", s.shape))
        .collect()
}

#[test]
fn tab_reaches_every_control_and_shows_which_one_it_is_on() {
    check_tab("focus", |screen| !screen.name.starts_with("manual"));
}

/// Apart from the others only to use another processor.
#[test]
fn tab_reaches_every_control_of_the_manual_too() {
    check_tab("focus-manual", |screen| screen.name.starts_with("manual"));
}

fn check_tab(name: &str, wanted: impl Fn(&Screen) -> bool) {
    let ctx = test_context();
    // The cursor of a field blinks, so it cannot be the only sign.
    ctx.all_styles_mut(|s| s.visuals.text_cursor.stroke = egui::Stroke::NONE);
    let area = |id: egui::Id| {
        let found = controls(&ctx).into_iter().find(|(other, _)| *other == id);
        found.map(|(_, area)| area)
    };
    let mut tried = Vec::new();
    let mut bad = Vec::new();
    each_screen(&Fixture::new(name), &ctx, |screen, app| {
        if !wanted(screen) {
            return;
        }
        settle(app, &ctx, WINDOW);
        let offered = controls(&ctx);
        let mut reached = Vec::new();
        // The first control comes round again after the last one.
        loop {
            key(app, &ctx, egui::Key::Tab);
            let Some(id) = ctx.memory(|m| m.focused()) else {
                continue;
            };
            if reached.contains(&id) {
                break;
            }
            reached.push(id);
            // Every page shares the sidebar, so it is tried once.
            if tried.contains(&(id, area(id))) {
                continue;
            }
            // The page may have to scroll to the control first. The manual
            // takes one frame more, to pass over the links above the view.
            frame(app, &ctx, vec![]);
            frame(app, &ctx, vec![]);
            let marked = frame(app, &ctx, vec![]);
            let place = format!("{}, stop {}", screen.name, reached.len());
            let Some(control) = area(id) else {
                bad.push(format!("{place}: the focus is out of view"));
                continue;
            };
            tried.push((id, Some(control)));
            ctx.memory_mut(|m| m.surrender_focus(id));
            let plain = frame(app, &ctx, vec![]);
            // The jump list never lets go of its field, which has a cursor.
            let kept = ctx.memory(|m| m.has_focus(id));
            if !kept && painted(&marked, control) == painted(&plain, control) {
                bad.push(format!("{place}: nothing shows the focus at {control:?}"));
            }
            ctx.memory_mut(|m| m.request_focus(id));
        }
        let missed: Vec<_> = offered
            .iter()
            .filter(|(id, _)| !reached.contains(id))
            .collect();
        if screen.above != Above::Dialog && !missed.is_empty() {
            bad.push(format!("{}: missed {missed:?}", screen.name));
        }
    });
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn marks_outlines_and_notices_stand_out_in_both_themes() {
    for (theme, c) in [("light", &LIGHT), ("dark", &DARK)] {
        let at_least = |least: f32, what: &str, top: Color32, below: Color32| {
            let ratio = contrast(top, below);
            assert!(
                ratio >= least,
                "{theme}: {what} has a contrast of {ratio:.2}"
            );
        };
        // WCAG asks for 3:1 where a shape carries meaning, 4.5:1 for text.
        let surfaces = [c.chrome, c.sheet, c.raised, c.sunken, c.hover, c.pressed];
        for below in surfaces.into_iter().chain([c.accent_soft]) {
            for ink in [c.ink, c.secondary, c.muted, c.accent, c.good, c.bad, c.warn] {
                at_least(4.5, "text", ink, below);
            }
        }
        for below in [c.sheet, c.raised, c.sunken] {
            at_least(3., "the outline of a field", c.control, below);
            at_least(3., "the focus ring", c.accent, below);
            for mark in [c.good_mark, c.bad_mark, c.warn_mark] {
                at_least(3., "a mark", mark, below);
            }
        }
        for mark in [c.good_mark, c.bad_mark, c.warn_mark] {
            at_least(3., "the icon on a mark", c.on_mark, mark);
        }
        for tone in [
            Tone::Neutral,
            Tone::Accent,
            Tone::Good,
            Tone::Warn,
            Tone::Bad,
        ] {
            at_least(4.5, "a tag", tone.ink(c), tone.soft(c));
            at_least(4.5, "a notice", c.ink, tone.soft(c));
        }
        for below in [c.differs, c.differs_words] {
            at_least(4.5, "text that differs", c.ink, below);
        }
    }
}

/// The outline of what a sign paints, without any of its colors.
fn silhouette(shape: &Shape) -> String {
    let points = |points: &[Pos2]| {
        let rounded = points.iter().map(|p| format!("{:.1},{:.1}", p.x, p.y));
        rounded.collect::<Vec<_>>().join(" ")
    };
    match shape {
        Shape::Vec(parts) => parts.iter().map(silhouette).collect(),
        Shape::Rect(r) => format!("rect {:?} {};", r.fill.a() > 0, r.stroke.width > 0.),
        Shape::Circle(r) => format!("circle {:?} {};", r.fill.a() > 0, r.stroke.width > 0.),
        Shape::Path(path) => format!("path {} {};", path.fill.a() > 0, points(&path.points)),
        Shape::LineSegment { points: ends, .. } => format!("line {};", points(ends)),
        other => format!("{other:?};"),
    }
}

#[test]
fn every_sign_can_be_told_apart_without_color() {
    let ctx = test_context();
    let signs = [
        Sign::Lower,
        Sign::Higher,
        Sign::Full,
        Sign::Below,
        Sign::Format,
        Sign::Ungraded,
        Sign::Lost,
        Sign::Gained,
        Sign::Regraded,
    ];
    // The largest and the two smallest sizes of the answer map.
    for side in [24., 11., 8.] {
        let mut seen: Vec<(String, Sign)> = Vec::new();
        for sign in signs {
            let mut output = ctx.run_ui(RawInput::default(), |ui| {
                let rect = Rect::from_min_size(Pos2::new(40., 40.), vec2(side, side));
                sign.paint(ui.painter(), rect, &LIGHT);
            });
            output.textures_delta.clear();
            let drawn: String = output.shapes.iter().map(|s| silhouette(&s.shape)).collect();
            assert!(!drawn.is_empty(), "{sign:?} at {side}");
            for (other, same) in &seen {
                assert!(
                    *other != drawn,
                    "{sign:?} looks like {same:?} at {side}: {drawn}"
                );
            }
            seen.push((drawn, sign));
        }
    }
}

/// Every control of a frame by its id, as a screen reader is told about it.
/// The ones out of view say nothing about themselves.
fn named(ctx: &Context, output: &FullOutput) -> HashMap<egui::Id, (Role, String)> {
    let drawn: Vec<egui::Id> = ctx.viewport(|viewport| {
        let widgets = viewport.prev_pass.widgets.layers().flat_map(|(_, all)| all);
        let controls = widgets.filter(|w| w.sense.is_focusable());
        controls.map(|w| w.id).collect()
    });
    let update = output.platform_output.accesskit_update.as_ref().unwrap();
    let nodes: HashMap<_, _> = update.nodes.iter().map(|(id, node)| (*id, node)).collect();
    let controls = drawn.into_iter().filter_map(|id| {
        let node = nodes.get(&id.accesskit_id())?;
        let name = node.label().or(node.placeholder()).unwrap_or_default();
        // The age of a snapshot follows it, and grows during a slow test.
        let name = name.split("  ·  ").next().unwrap_or_default();
        Some((id, (node.role(), name.to_owned())))
    });
    controls.collect()
}

/// Whoever types looks at the text, not at what appears elsewhere. The next
/// letter must not reach another control.
#[test]
fn a_page_that_changes_never_gives_the_cursor_to_another_control() {
    const TEXT: [Role; 3] = [
        Role::TextInput,
        Role::MultilineTextInput,
        Role::PasswordInput,
    ];
    let ctx = test_context();
    ctx.enable_accesskit();
    let mut typed = 0;
    each_screen(&Fixture::new("cursor"), &ctx, |screen, app| {
        let before = named(&ctx, &settle(app, &ctx, WINDOW));
        for (change, size) in [
            ("narrower", vec2(880., 600.)),
            ("wider", vec2(1920., 1080.)),
            ("smaller than the page", vec2(683., 384.)),
            ("with a problem above it", WINDOW),
            ("with a scheduled run above it", WINDOW),
        ] {
            let status = app.status.clone();
            let running = app.job.is_some();
            if change.contains("problem") {
                app.status = Some(("Something went wrong.".into(), true));
            } else if change.contains("run") && !running {
                job(app, true);
            }
            let after = named(&ctx, &settle(app, &ctx, size));
            let place = format!("{} {change}", screen.name);
            for (id, control) in &before {
                let now = after.get(id);
                if TEXT.contains(&control.0) || control.0 == Role::CheckBox {
                    assert!(now.is_some(), "{place}: {control:?} is another one");
                }
                let same = now.is_none_or(|now| {
                    now == control || now.0 == Role::Unknown || control.0 == Role::Unknown
                });
                assert!(same, "{place}: {control:?} became {now:?}");
            }
            app.status = status;
            if !running {
                app.job = None;
            }
        }
        // What is typed can change the page as well.
        settle(app, &ctx, WINDOW);
        for (id, (role, _)) in before {
            if !TEXT.contains(&role) {
                continue;
            }
            ctx.memory_mut(|m| m.request_focus(id));
            frame(app, &ctx, vec![]);
            if !ctx.memory(|m| m.has_focus(id)) {
                // A dialog covers it.
                assert!(screen.above != Above::Nothing, "{}", screen.name);
                continue;
            }
            for letter in ["1", "2", "3"] {
                frame(app, &ctx, vec![Input::Text(letter.into())]);
                frame(app, &ctx, vec![]);
                let kept = ctx.memory(|m| m.has_focus(id));
                assert!(kept, "{}: gone after {letter}", screen.name);
            }
            typed += 1;
        }
    });
    assert!(typed > 60, "{typed}");
}
