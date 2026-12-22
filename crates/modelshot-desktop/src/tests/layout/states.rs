//! States that an ordinary run seldom reaches: every way a request can end,
//! several attempts, reviews by a person and by a model, programs that ran,
//! paid schedules and a benchmark with every kind of grading. The records are
//! made with the constructors that verify them, so each of them could exist.
//! Nothing here is sent, billed or executed.
use super::*;
use modelshot_core::bench::{Example, Family, Manifest, Pack, Rubric, Task, cases};
use modelshot_core::study::{
    Charge, ChargeSource, Execution, ExecutionStatus, JudgeEvidence, Mark, Observation, Response,
    Review, Status, Verdict, case_seed, judge_prompt,
};

use crate::tests::connect::State;
use modelshot_engine::catalog::Trouble;

/// Every way a request can end without a complete answer.
pub const OUTCOMES: [Status; 14] = [
    Status::Timeout,
    Status::RateLimited,
    Status::TransportError,
    Status::ProviderError,
    Status::Refused,
    Status::Truncated,
    Status::UnknownFinish,
    Status::InvalidResponse,
    Status::CredentialBlocked,
    Status::BudgetSkipped,
    Status::Cancelled,
    Status::Interrupted,
    Status::NotSent,
    Status::Missing,
];

/// The saved snapshots behind the screens below.
pub struct Rare {
    /// Every outcome in both runs, so that grades are lost, gained and moved.
    pub mixed: [PathBuf; 2],
    /// Three attempts per question.
    repeated: [PathBuf; 2],
    /// Two runs without a single difference.
    same: [PathBuf; 2],
    /// Programs and written answers.
    pub written: PathBuf,
    /// The same run after a person and a model have reviewed answers.
    pub reviewed: PathBuf,
}

/// A hosted provider with a key that opens nothing.
fn keyed(app: &mut App) {
    hosted(app);
    app.connections.enter(Provider::Openrouter, "synthetic-key");
}

/// The most detailed settings a hosted request can have.
fn hosted_model() -> Model {
    let mut model = Model::new(Provider::Openrouter, "example-lab/model".into());
    model.system_prompt = Some("Answer with the result only, without any comment. ".repeat(6));
    model.temperature = Some(0.2);
    model.top_p = Some(0.95);
    model.reasoning_effort = Some("high".into());
    model.retries = 2;
    model.max_requests = Some(150);
    model.stop_at_usd = Some("2.50".parse().unwrap());
    model
}

/// A complete answer with everything a provider reports about it.
fn answered(text: String, number: usize, model: &Model) -> Response {
    let mut response = Response::answer(text);
    if model.provider != Provider::Openrouter {
        return response;
    }
    response.request_id = Some(format!("gen-{number:08}"));
    response.returned_model = Some("example-lab/model-2026-11-30".into());
    response.serving_provider = Some("Example host".into());
    response.system_fingerprint = Some("fp_0123456789".into());
    response.finish_reason = Some("stop".into());
    response.latency_ms = Some(640 + 35 * number as u64);
    response.usage.input = Some(180);
    response.usage.output = Some(24);
    if number % 5 == 1 {
        response.prior_failures = vec![Status::RateLimited];
    }
    response.usage.charge = Some(Charge {
        usd: "0.00042".parse().unwrap(),
        source: ChargeSource::OpenRouterUsageCost,
        upstream_byok: Some(false),
    });
    response
}

/// Right, wrong, right in the wrong format, and then every other outcome.
fn mixture(task: &Task, turn: usize, model: &Model) -> Response {
    match turn % (OUTCOMES.len() + 3) {
        0 => answered(task.reference.clone(), turn, model),
        1 => answered("I am not sure about this one.".into(), turn, model),
        2 => answered(format!("```\n{}\n```", task.reference), turn, model),
        n => {
            let status = OUTCOMES[n - 3];
            let mut response = Response::unavailable(status);
            if matches!(status, Status::Truncated | Status::Refused) {
                response.raw = Some("The first step is to look at".into());
            }
            response
        }
    }
}

fn answers(plan: &Plan, respond: impl Fn(&Task, usize) -> Response) -> Vec<Observation> {
    let attempts = |task| (1..=plan.repeats).map(move |attempt| (task, attempt));
    let slots = plan.tasks.iter().flat_map(attempts).enumerate();
    slots
        .map(|(turn, (task, attempt))| {
            Observation::new(task, attempt, respond(task, turn), None).unwrap()
        })
        .collect()
}

/// A program that ran and got one case wrong, one that did not compile, one
/// that took too long and one without a sandbox to run in.
fn executed(plan: &Plan, task: &Task, turn: usize) -> Option<Execution> {
    let Rubric::Rust { problem } = &task.rubric else {
        return None;
    };
    let suite = match task.track {
        modelshot_core::bench::Track::Replay => plan.replay_seed,
        modelshot_core::bench::Track::Fresh => plan.fresh_seed,
    };
    let seed = case_seed(task, suite);
    let cases = cases(problem, seed);
    let status = [
        ExecutionStatus::Ran,
        ExecutionStatus::CompileFailed,
        ExecutionStatus::TimedOut,
        ExecutionStatus::Unavailable,
    ][turn % 4];
    let mut stdout = String::new();
    if status == ExecutionStatus::Ran {
        for (i, case) in cases.iter().enumerate() {
            let value = case.expected + i64::from(i == 4);
            stdout.push_str(&format!("{value}\n"));
        }
    }
    let compiler = "error[E0308]: mismatched types\n --> src/main.rs:4:5";
    Some(Execution {
        backend: "docker/verified-limits".into(),
        status,
        diagnostics: match status {
            ExecutionStatus::CompileFailed => compiler.into(),
            _ => String::new(),
        },
        stdout,
        elapsed_ms: Some(812),
        seed,
        cases,
        reductions: None,
    })
}

impl Rare {
    pub fn new(folder: &Path) -> Self {
        let save = |name: &str, record: &Record| {
            let path = folder.join(format!("{name}.modelshot"));
            record.save(&path).unwrap();
            path
        };
        let pair = |name: &str, model: Model, plan: Plan, turns: [&dyn Fn(usize) -> usize; 2]| {
            let next = plan.recheck(31).unwrap();
            let first = answers(&plan, |task, i| mixture(task, turns[0](i), &model));
            let first = Record::new(model.clone(), plan, None, first).unwrap();
            let second = answers(&next, |task, i| mixture(task, turns[1](i), &model));
            let parent = Some(first.id().to_owned());
            let second = Record::new(model, next, parent, second).unwrap();
            [
                save(&format!("{name}-before"), &first),
                save(&format!("{name}-after"), &second),
            ]
        };
        let standard = Settings {
            preset: Preset::Standard,
            ..Default::default()
        };
        // The second run is one step ahead, and ends with right answers.
        let mixed = pair(
            "mixed",
            hosted_model(),
            Plan::new(standard, 21, 1).unwrap(),
            [&|i| i, &|i| if i < 17 { i + 1 } else { 0 }],
        );
        let repeated = pair(
            "repeated",
            Model::new(Provider::Compatible, "local-model".into()),
            Plan::new(Settings::default(), 22, 3).unwrap(),
            [&|i| usize::from(i % 7 == 0), &|i| usize::from(i % 3 == 0)],
        );
        let same = pair(
            "same",
            Model::new(Provider::Mock, "perfect".into()),
            Plan::new(Settings::default(), 23, 1).unwrap(),
            [&|_| 0, &|_| 0],
        );
        let settings = Settings {
            code: true,
            writing: true,
            repository: true,
            ..Default::default()
        };
        let plan = Plan::new(settings, 24, 1).unwrap();
        let model = hosted_model();
        let mut programs = 0;
        let made = plan.tasks.iter().enumerate().map(|(i, task)| {
            let execution = executed(&plan, task, programs);
            programs += usize::from(execution.is_some());
            let text = match &task.rubric {
                Rubric::Rust { .. } => "fn main() {\n    println!(\"{}\", 42);\n}".into(),
                Rubric::Written { .. } => "A short essay with one clear claim. ".repeat(12),
                _ => task.reference.clone(),
            };
            Observation::new(task, 1, answered(text, i, &model), execution).unwrap()
        });
        let made = made.collect();
        let record = Record::new(model, plan, None, made).unwrap();
        let written = save("written", &record);
        Self {
            mixed,
            repeated,
            same,
            written,
            reviewed: save("reviewed", &reviewed(&record)),
        }
    }
}

/// A person judges the first program. A model judges both written answers,
/// and its reply to the second one cannot be used.
fn reviewed(record: &Record) -> Record {
    let tasks = |wanted: fn(&Rubric) -> bool| {
        let rows = record.run().rows();
        let ids = rows.filter(move |(task, _)| wanted(&task.rubric));
        ids.map(|(task, _)| task.id.clone()).collect::<Vec<_>>()
    };
    let program = &tasks(|rubric| matches!(rubric, Rubric::Rust { .. }))[0];
    let essays = tasks(|rubric| matches!(rubric, Rubric::Written { .. }));
    let marks = |n: usize| {
        let mark = |i| Mark {
            pass: i != 1,
            evidence: "The second paragraph states it in plain words.".into(),
        };
        (0..n).map(mark).collect::<Vec<_>>()
    };
    let review = Review {
        reviewer: "A. Reviewer".into(),
        recorded_ms: now_ms().unwrap(),
        verdict: Verdict { marks: marks(1) },
        judge: None,
    };
    let mut record = record.review(program, 1, review).unwrap();
    for (id, usable) in essays.iter().zip([true, false]) {
        let (task, observation) = record.run().find(id, 1).unwrap();
        let text = observation.response.raw.as_deref().unwrap();
        let count = modelshot_core::study::review_criteria(task).len();
        let verdict = serde_json::to_string(&Verdict {
            marks: marks(count),
        });
        let reply = if usable {
            verdict.unwrap()
        } else {
            "I would rather not say.".into()
        };
        let judge = JudgeEvidence {
            model: Model::new(Provider::Compatible, "local-judge".into()),
            prompt: judge_prompt(task, text),
            response: Response::answer(reply),
        };
        record = record.record_judgment(id, 1, judge).unwrap();
    }
    record
}

/// As long as the name of a benchmark can be.
const LONG_NAME_LABEL: &str = "house-rules-for-every-department-of-the-company-and-its-partners";

/// One question for each kind of grading that a benchmark file may hold.
fn pack() -> Pack {
    let family = |skill: &str, rubric: Rubric, reference: &str| Family {
        category: "house-rules".into(),
        skill: skill.into(),
        difficulty: 2,
        rubric,
        variants: (1..=3)
            .map(|n| Example {
                prompt: format!("Question {n} about {skill}. {}", "More context. ".repeat(9)),
                reference: reference.into(),
                rationale: "The rule book says so on its first page.".into(),
            })
            .collect(),
    };
    let criteria = [
        "States the rule in its own words",
        "Gives one example that the rule covers",
    ];
    let criteria = criteria.map(String::from).to_vec();
    let families = vec![
        family("exact-wording", Rubric::Exact, "Yes"),
        family("fields", Rubric::JsonFields, r#"{"allowed":true}"#),
        family("final-answer", Rubric::BbehV1, "(B)"),
        family(
            "explanation",
            Rubric::Written { criteria },
            "Any clear text",
        ),
    ];
    let mut pack = Pack {
        name: "House-rules".into(),
        version: "2".into(),
        manifest: Some(Manifest {
            schema: 1,
            author: "Example author".into(),
            source: "Written for this test".into(),
            license: "CC0-1.0".into(),
            selection: "All questions".into(),
            ids: families.iter().map(|f| f.skill.clone()).collect(),
            ..Default::default()
        }),
        families,
    };
    pack.seal().unwrap();
    pack
}

/// Press what shows this text, in a window tall enough to show all of a page.
fn press(app: &mut App, ctx: &Context, wanted: &str) {
    const TALL: Vec2 = vec2(1160., 9000.);
    let output = settle(app, ctx, TALL);
    let found = output.shapes.iter().rev().find_map(|s| match &s.shape {
        Shape::Text(t) if t.galley.text() == wanted => Some(t.visual_bounding_rect()),
        _ => None,
    });
    let found = found.unwrap_or_else(|| panic!("no {wanted:?} on {:?}", app.page));
    press_at(app, ctx, TALL, found.center());
    frame_at(app, ctx, TALL, vec![Input::PointerGone]);
}

fn local(app: &mut App) {
    app.editor.provider = Provider::Compatible;
    app.editor.name = "local-model".into();
}

/// The answer to the first question graded in this way.
fn evidence(app: &mut App, path: &Path, wanted: fn(&Rubric) -> bool, skip: usize) {
    open(app, path);
    let current = app.current.clone().unwrap();
    let rows = current.study().unwrap().run().rows();
    let mut found = rows.filter(|(task, _)| wanted(&task.rubric)).skip(skip);
    let (task, observation) = found.next().unwrap();
    let chosen = (task.id.clone(), observation.attempt);
    app.reading.open(Some(view::Filter::All), Some(chosen));
}

fn program(rubric: &Rubric) -> bool {
    matches!(rubric, Rubric::Rust { .. })
}

fn essay(rubric: &Rubric) -> bool {
    matches!(rubric, Rubric::Written { .. })
}

/// A schedule that repeats a run which was not simulated.
fn paid_schedule(f: &Fixture, app: &mut App) {
    app.perform(Action::Pin(f.rare.mixed[0].clone())).unwrap();
    let base = app.baseline.clone().unwrap();
    app.edit_recheck(base.study().unwrap());
}

pub fn screens() -> Vec<Screen> {
    let mut all = answers_and_results();
    all.extend(forms_and_plans());
    all.extend(lists_and_menus());
    all
}

fn answers_and_results() -> Vec<Screen> {
    vec![
        screen("every outcome", "", |f, app, _| {
            compare(app, &f.rare.mixed);
        }),
        screen("every outcome, answers", "", |f, app, _| {
            compare(app, &f.rare.mixed);
            app.reading.open(Some(view::Filter::All), None);
        }),
        screen("every outcome, analysis", "", |f, app, _| {
            compare(app, &f.rare.mixed);
            app.reading.tab = results::Tab::Details;
        }),
        screen("every outcome, one snapshot", "", |f, app, _| {
            open(app, &f.rare.mixed[0]);
        }),
        screen("every outcome, everything recorded", "", |f, app, _| {
            open(app, &f.rare.mixed[0]);
            app.reading.tab = results::Tab::Details;
        }),
        screen("higher scores", "Read 2 changed answers", |f, app, _| {
            let [a, b] = f.pair.clone();
            compare(app, &[b, a]);
        }),
        screen("no difference", "", |f, app, _| {
            compare(app, &f.rare.same);
        }),
        screen("no difference, changed answers", "", |f, app, _| {
            compare(app, &f.rare.same);
            app.reading.open(Some(view::Filter::Changed), None);
        }),
        screen("100 questions, analysis", "", |f, app, _| {
            compare(app, &f.large);
            app.reading.tab = results::Tab::Details;
        }),
        screen("three attempts", "", |f, app, _| {
            compare(app, &f.rare.repeated);
        }),
        screen("three attempts, answers", "", |f, app, _| {
            compare(app, &f.rare.repeated);
            app.reading.open(Some(view::Filter::All), None);
        }),
        screen("three attempts, details", "", |f, app, _| {
            open(app, &f.rare.repeated[1]);
            app.reading.tab = results::Tab::Details;
        }),
        screen("program that ran", "", |f, app, _| {
            evidence(app, &f.rare.written, program, 0);
        }),
        screen("program that did not compile", "", |f, app, _| {
            evidence(app, &f.rare.written, program, 1);
        }),
        screen("answer waiting for a review", "", |f, app, _| {
            evidence(app, &f.rare.written, essay, 0);
        }),
        screen("answer judged by a person", "", |f, app, _| {
            evidence(app, &f.rare.reviewed, program, 0);
        }),
        screen("answer judged by a model", "", |f, app, _| {
            evidence(app, &f.rare.reviewed, essay, 0);
        }),
        screen("answer with a judge that failed", "", |f, app, _| {
            evidence(app, &f.rare.reviewed, essay, 1);
        }),
        screen("reviewed snapshot, details", "", |f, app, _| {
            open(app, &f.rare.reviewed);
            app.reading.tab = results::Tab::Details;
        }),
    ]
}

fn forms_and_plans() -> Vec<Screen> {
    vec![
        screen(
            "new, local server, advanced",
            "Review snapshot",
            |_, app, ctx| {
                app.page = Page::New;
                local(app);
                press(app, ctx, "Advanced settings");
            },
        ),
        screen("new, hosted, advanced", "Review snapshot", |_, app, ctx| {
            app.page = Page::New;
            hosted(app);
            press(app, ctx, "Advanced settings");
        }),
        menu("new, list of models", "example-one", |_, app, ctx| {
            app.page = Page::New;
            keyed(app);
            settle(app, ctx, WINDOW);
            let list = connect::catalog(Provider::Openrouter);
            app.connections.answer(Provider::Openrouter, Ok(list));
        }),
        menu(
            "new, no model matches",
            "No model in the list matches. What you typed is sent as it is.",
            |_, app, ctx| {
                app.page = Page::New;
                keyed(app);
                settle(app, ctx, WINDOW);
                let list = connect::catalog(Provider::Openrouter);
                app.connections.answer(Provider::Openrouter, Ok(list));
                settle(app, ctx, WINDOW);
                frame(app, ctx, vec![Input::Text("nothing like it".into())]);
            },
        ),
        screen("new, model that retires", "Review snapshot", |_, app, _| {
            app.page = Page::New;
            keyed(app);
            app.editor.name = "example-old".into();
            let list = connect::catalog(Provider::Openrouter);
            app.connections.answer(Provider::Openrouter, Ok(list));
        }),
        screen("new, refused key", "Review snapshot", |_, app, _| {
            app.page = Page::New;
            keyed(app);
            let answer = Err(Trouble::Key.into());
            app.connections.answer(Provider::Openrouter, answer);
        }),
        screen(
            "new, key of another provider",
            "Review snapshot",
            |_, app, _| {
                app.page = Page::New;
                hosted(app);
                app.connections
                    .enter(Provider::Openrouter, "sk-ant-synthetic");
            },
        ),
        screen("new, no list", "Review snapshot", |_, app, _| {
            app.page = Page::New;
            keyed(app);
            let answer = Err(Trouble::Forbidden.into());
            app.connections.answer(Provider::Openrouter, answer);
        }),
        screen("new, saving a key", "Review snapshot", |_, app, _| {
            app.page = Page::New;
            keyed(app);
            app.connections.keep(Provider::Openrouter, State::Saving);
        }),
        screen("new, saved key", "Review snapshot", |_, app, _| {
            app.page = Page::New;
            keyed(app);
            app.connections.keep(Provider::Openrouter, State::Saved);
        }),
        screen(
            "new, saved key in plain text",
            "Review snapshot",
            |_, app, _| {
                app.page = Page::New;
                keyed(app);
                app.connections.keep(Provider::Openrouter, State::Readable);
            },
        ),
        screen("new, earlier saved key", "Review snapshot", |_, app, _| {
            app.page = Page::New;
            keyed(app);
            app.connections.keep(Provider::Openrouter, State::Earlier);
        }),
        screen("new, locked store", "Review snapshot", |_, app, _| {
            app.page = Page::New;
            hosted(app);
            app.connections.keep(Provider::Openrouter, State::Locked);
        }),
        screen(
            "new, store without a password",
            "Review snapshot",
            |_, app, _| {
                app.page = Page::New;
                keyed(app);
                app.connections.keep(Provider::Openrouter, State::Refused);
            },
        ),
        screen("new, no password store", "Review snapshot", |_, app, _| {
            app.page = Page::New;
            keyed(app);
            app.connections.store = None;
        }),
        screen("review, saved key", "Capture snapshot", |_, app, _| {
            keyed(app);
            app.page = Page::Confirm { schedule: false };
            app.connections.keep(Provider::Openrouter, State::Readable);
        }),
        screen("review, locked store", "Capture snapshot", |_, app, _| {
            hosted(app);
            app.page = Page::Confirm { schedule: false };
            app.connections.keep(Provider::Openrouter, State::Locked);
        }),
        screen("review, refused key", "Capture snapshot", |_, app, _| {
            keyed(app);
            app.page = Page::Confirm { schedule: false };
            let answer = Err(Trouble::Key.into());
            app.connections.answer(Provider::Openrouter, answer);
        }),
        screen("new, wrong settings", "Review snapshot", |_, app, ctx| {
            app.page = Page::New;
            local(app);
            app.editor.endpoint = "https://example.com".into();
            app.editor.temperature = "hot".into();
            app.editor.top_p = "3".into();
            press(app, ctx, "Advanced settings");
        }),
        screen("new, wrong seed", "Capture snapshot", |_, app, ctx| {
            app.page = Page::New;
            app.editor.seed = "tomorrow".into();
            press(app, ctx, "Advanced settings");
        }),
        screen("new, own benchmark", "Capture snapshot", |_, app, ctx| {
            app.page = Page::New;
            app.editor.use_pack(pack());
            press(app, ctx, "Review questions");
        }),
        screen("new, questions", "Capture snapshot", |_, app, ctx| {
            app.page = Page::New;
            app.editor.settings.code = true;
            press(app, ctx, "Review questions");
        }),
        screen("review, questions", "Capture snapshot", |_, app, ctx| {
            hosted(app);
            app.editor.system = "Answer briefly.".into();
            app.page = Page::Confirm { schedule: false };
            press(app, ctx, "System prompt included");
            press(app, ctx, "Request details and questions");
            press(app, ctx, "Review questions");
        }),
        screen("review, local server", "Capture snapshot", |_, app, _| {
            local(app);
            app.page = Page::Confirm { schedule: false };
        }),
        screen("review, paid schedule", "Start schedule", |f, app, _| {
            paid_schedule(f, app);
            app.page = Page::Confirm { schedule: true };
        }),
        screen("schedule, paid", "Review schedule", |f, app, ctx| {
            paid_schedule(f, app);
            app.page = Page::Schedule;
            press(app, ctx, "Change model");
        }),
        screen(
            "schedule, wrong interval",
            "Review schedule",
            |f, app, _| {
                app.perform(Action::Pin(f.pair[0].clone())).unwrap();
                app.page = Page::Schedule;
                app.every = "daily".into();
            },
        ),
        screen(
            "schedule, mixed with a simulation",
            "Review schedule",
            |f, app, ctx| {
                app.perform(Action::Pin(f.pair[0].clone())).unwrap();
                app.page = Page::Schedule;
                settle(app, ctx, WINDOW);
                local(app);
            },
        ),
        screen("schedule, spending stop", "Stop schedule", |f, app, _| {
            let model = hosted_model();
            let day = Duration::from_secs(86_400);
            app.timer = Some(Timer {
                clock: Schedule::new(Instant::now(), day, Some(7), &model, false).unwrap(),
                key: None,
                model,
                permissions: Permissions::default(),
                previous: Arc::new(Opened::load(f.rare.mixed[0].clone()).unwrap()),
            });
            app.page = Page::Schedule;
        }),
        screen("run, 100 answers", "Stop after request", |_, app, _| {
            job(app, false);
            let job = app.job.as_mut().unwrap();
            (job.progress, job.total) = (37, 100);
        }),
        screen("run, 1000 answers", "Stop after request", |_, app, _| {
            job(app, false);
            let job = app.job.as_mut().unwrap();
            (job.progress, job.total) = (612, 1000);
        }),
    ]
}

fn lists_and_menus() -> Vec<Screen> {
    vec![
        screen("snapshots, nothing found", "", |_, app, _| {
            app.page = Page::Snapshots;
            app.search = "no such model".into();
        }),
        screen("snapshots, index trouble", "", |f, app, ctx| {
            app.page = Page::Snapshots;
            app.history.cache_available = false;
            app.history.duplicates = f.pair.to_vec();
            press(app, ctx, "Duplicate files counted once (2)");
        }),
        screen(
            "every kind of grading",
            "Use in new snapshot",
            |_, app, ctx| {
                app.page = Page::Library;
                app.library.review = Some(pack());
                for name in ["Source and verification", "Share a copy"] {
                    press(app, ctx, name);
                }
                for name in ["Exact text", "Judged by a person"] {
                    press(app, ctx, name);
                }
            },
        ),
        screen(
            "draft, every kind of grading",
            "Save new version",
            |_, app, ctx| {
                app.page = Page::Library;
                app.library.review = Some(pack());
                press(app, ctx, "Edit");
                press(app, ctx, "More options");
                for name in ["Exact text", "JSON fields", "Short answer", "I judge it"] {
                    press(app, ctx, name);
                }
                press(app, ctx, "Topic, level and ID");
            },
        ),
        screen("draft, much is missing", "Take me there", |_, app, ctx| {
            app.write_benchmark();
            press(app, ctx, "I will judge the answers myself");
            press(app, ctx, "Add another point");
            press(app, ctx, "Add question");
            press(app, ctx, "Save benchmark");
        }),
        screen("draft, an answer tried", "Save benchmark", |_, app, ctx| {
            app.write_benchmark();
            press(app, ctx, "Change a finished example");
            let draft = app.library.draft.as_mut().unwrap();
            draft.content.name = "Preguntas de cada día, para el año que viene".into();
            draft.content.questions[0].trial = "It takes 90 minutes".into();
        }),
        screen("draft, leaving", "Keep editing", |_, app, ctx| {
            app.write_benchmark();
            press(app, ctx, "Change a finished example");
            app.library.draft.as_mut().unwrap().content.name.push('!');
            press(app, ctx, "Back");
        }),
        screen("pasting", "Paste questions", |_, app, ctx| {
            app.write_benchmark();
            press(app, ctx, "Paste questions from a spreadsheet");
        }),
        screen("pasted", "Add 50 questions", |_, app, ctx| {
            app.write_benchmark();
            press(app, ctx, "Paste questions from a spreadsheet");
            let many = (0..60).map(|n| format!("A long question number {n}. {LONG_NAME}\t{n}\n"));
            let text = many.chain(["No answer\t\n".into()]).collect();
            app.library.draft.as_mut().unwrap().pasted("", text);
        }),
        screen("benchmarks, saved ones", "New benchmark", |_, app, _| {
            let mut pack = pack();
            for name in ["Second", LONG_NAME_LABEL] {
                pack.name = name.into();
                pack.seal().unwrap();
                app.home.add_pack(&pack).unwrap();
            }
            let broken = app.home.library().unwrap()[0].with_file_name("damaged.modelshot-pack");
            std::fs::write(broken, "{}").unwrap();
            app.page = Page::Library;
        }),
        menu("tools", "About Modelshot", |_, app, ctx| {
            press(app, ctx, "Tools");
        }),
        menu(
            "export, both snapshots",
            "Export comparison HTML…",
            |f, app, ctx| {
                compare(app, &f.pair);
                press(app, ctx, "Export report");
                press(app, ctx, "Selected snapshots");
            },
        ),
        menu("other snapshots to compare", "Baseline", |f, app, ctx| {
            compare(app, &f.named);
            settle(app, ctx, WINDOW);
            // The name in the header opens the two pickers.
            press_at(app, ctx, WINDOW, Pos2::new(300., 34.));
        }),
    ]
}

#[test]
fn a_program_that_never_ran_leads_with_the_first_reasons() {
    let fixture = Fixture::new("never-ran");
    let mut app = fixture.home.app();
    let ctx = test_context();
    evidence(&mut app, &fixture.rare.written, program, 1);
    let shown = |app: &mut App| {
        let output = settle(app, &ctx, vec2(1160., 9000.));
        texts(output).join("\n")
    };
    let page = shown(&mut app);
    assert_eq!(page.matches("0/1  ").count(), 3, "{page}");
    assert!(page.contains("0/1  Execution and output shape"), "{page}");
    press(&mut app, &ctx, "28 more criteria lost points");
    let page = shown(&mut app);
    assert_eq!(page.matches("0/1  ").count(), 31, "{page}");
}
