//! States that an ordinary run seldom reaches: every way a request can end,
//! several attempts, reviews by a person and by a model, programs that ran,
//! paid schedules and a benchmark with every kind of grading. The records are
//! made with the constructors that verify them, so each of them could exist.
//! Nothing here is sent, billed or executed.
use super::*;
use crate::community::View;
use modelshot_core::bench::{Example, Family, Manifest, Pack, Rubric, Task, cases};
use modelshot_core::study::{
    Charge, ChargeSource, Execution, ExecutionStatus, JudgeEvidence, Mark, Observation, Response,
    Review, Status, Verdict, case_seed, judge_prompt,
};
use modelshot_engine::account::Opinions;
use modelshot_engine::catalog::Source;
use modelshot_engine::saved::{Profile, SavedModel};

use crate::tests::connect::State;
use modelshot_engine::model_list::Trouble;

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
    /// Another model answered with less reasoning, and no score moved.
    clued: [PathBuf; 2],
    /// Programs and written answers.
    pub written: PathBuf,
    /// The same run after a person and a model have reviewed answers.
    pub reviewed: PathBuf,
    /// Written answers alone, which no one has judged yet.
    pub essays: PathBuf,
    /// Answers to a benchmark that somebody wrote.
    quiz: PathBuf,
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

/// Right, unclear, right in the wrong format, and then every other outcome.
fn mixture(task: &Task, turn: usize, model: &Model) -> Response {
    let kinds = OUTCOMES.len() + 3;
    let right = &task.reference;
    let first = turn < kinds;
    match turn % kinds {
        0 => answered(right.clone(), turn, model),
        1 if first => answered("I am not sure about this one.".into(), turn, model),
        1 => answered(format!("{right} or 1000"), turn, model),
        2 if first => answered(format!("```\n{right}\n```"), turn, model),
        2 => {
            let text = format!("I worked it out step by step.\n\nThe answer is:\n\n{right}");
            answered(text, turn, model)
        }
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
            clued: clued().map(|(name, record)| save(name, &record)),
            written,
            reviewed: save("reviewed", &reviewed(&record)),
            essays: save("essays", &essays()),
            quiz: save("quiz", &quiz()),
        }
    }
}

/// Two runs of one request in which the server names four models before and
/// another four after, and the model reasons less.
fn clued() -> [(&'static str, Record); 2] {
    let model = Model::new(Provider::Compatible, "local-model".into());
    let plan = Plan::new(Settings::default(), 26, 1).unwrap();
    let next = plan.recheck(31).unwrap();
    [("clued-before", plan, 12_345), ("clued-after", next, 6_789)].map(|(name, plan, tokens)| {
        let made = answers(&plan, |task, i| {
            let mut answer = Response::answer(task.reference.clone());
            answer.returned_model = Some(format!("example-lab/{name}-{}-2026-11-30", i % 4));
            answer.usage.reasoning = Some(tokens);
            answer
        });
        (name, Record::new(model.clone(), plan, None, made).unwrap())
    })
}

/// A benchmark that a person has to judge, with a long name.
fn essays() -> Record {
    let mut pack = pack();
    pack.name = LONG_NAME_LABEL.into();
    pack.families.retain(|f| essay(&f.rubric));
    pack.manifest.as_mut().unwrap().ids = vec![pack.families[0].skill.clone()];
    pack.seal().unwrap();
    let settings = Settings {
        pack: Some(pack),
        ..Default::default()
    };
    let plan = Plan::new(settings, 25, 1).unwrap();
    let model = Model::new(Provider::Manual, LONG_NAME.into());
    let made = answers(&plan, |_, _| {
        Response::answer("A short essay with one clear claim. ".repeat(12))
    });
    Record::new(model, plan, None, made).unwrap()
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
fn quiz() -> Record {
    let settings = Settings {
        pack: Some(modelshot_engine::draft::Draft::example().pack().unwrap()),
        ..Default::default()
    };
    let plan = Plan::new(settings, 25, 1).unwrap();
    let model = Model::new(Provider::Ollama, LONG_NAME.into());
    let made = answers(&plan, |task, _| mixture(task, 0, &model));
    Record::new(model, plan, None, made).unwrap()
}

pub fn pack() -> Pack {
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
        family("final-answer", Rubric::ShortV1, "(B)"),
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
pub fn press(app: &mut App, ctx: &Context, wanted: &str) {
    const TALL: Vec2 = vec2(1160., 9000.);
    press_in(app, ctx, TALL, wanted);
}

pub fn press_in(app: &mut App, ctx: &Context, size: Vec2, wanted: &str) {
    let output = settle(app, ctx, size);
    let found = output.shapes.iter().rev().find_map(|s| match &s.shape {
        Shape::Text(t) if t.galley.text() == wanted => Some(t.visual_bounding_rect()),
        _ => None,
    });
    let found = found.unwrap_or_else(|| panic!("no {wanted:?} on {:?}", app.page));
    press_at(app, ctx, size, found.center());
    frame_at(app, ctx, size, vec![Input::PointerGone]);
}

fn local(app: &mut App) {
    app.editor.chosen = true;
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
    app.reading
        .open(Some(modelshot_engine::view::Filter::All), Some(chosen));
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
    all.extend(saved_things());
    all.extend(searches());
    all
}

/// Go to a setting, as the search does.
fn led(app: &mut App, ctx: &Context, name: &str) {
    let mut places = crate::find::PLACES.iter();
    let place = places.find(|place| place.name == name).unwrap();
    app.go_to(ctx, place);
}

fn searches() -> Vec<Screen> {
    vec![
        dialog("search, answers", "", |f, app, _| {
            open(app, &f.large[0]);
            app.shell.jump = Some(overlay::Jump::new("the"));
        }),
        dialog("search, settings and saved entries", "", |f, app, _| {
            open(app, &f.rare.written);
            keep(app);
            app.shell.jump = Some(overlay::Jump::new("e"));
        }),
        dialog("search, one long name", "", |f, app, _| {
            open(app, &f.named[0]);
            keep(app);
            app.shell.jump = Some(overlay::Jump::new("very-long"));
        }),
        screen("found, a setting", "Continue", |_, app, ctx| {
            hosted(app);
            led(app, ctx, "Reasoning effort");
        }),
        screen(
            "found, what is missing",
            "Which model do you use?",
            |_, app, ctx| {
                led(app, ctx, "Temperature");
            },
        ),
        screen(
            "found, a schedule without a baseline",
            "Check to repeat",
            |_, app, ctx| {
                led(app, ctx, "First check");
            },
        ),
        screen("found, on the review page", "Check now", |_, app, ctx| {
            hosted(app);
            app.editor
                .use_pack(modelshot_engine::example::pack().unwrap());
            led(app, ctx, "Max requests");
        }),
        screen("found, a benchmark", "New question set", |_, app, ctx| {
            app.go_to_entry(ctx, None, "Thorough");
        }),
        dialog("found, a saved model", "Saved models", |_, app, ctx| {
            app.go_to_entry(ctx, Some(overlay::Dialog::Models), "Main model");
            keep(app);
        }),
        dialog("found, a profile", "New profile", |_, app, ctx| {
            app.go_to_entry(ctx, Some(overlay::Dialog::Profiles), "Everything");
            keep(app);
        }),
        screen("found, words in an answer", "", |f, app, ctx| {
            compare(app, &f.rare.mixed);
            let needle = modelshot_engine::search::Needle::new("not sure").unwrap();
            let (hits, _) = app.search_answers(&needle);
            app.go_to_answer(ctx, &hits[0]);
        }),
        screen("found, an answer by its name", "", |f, app, ctx| {
            open(app, &f.large[0]);
            let needle = modelshot_engine::search::Needle::new("replay-030").unwrap();
            let (hits, _) = app.search_answers(&needle);
            app.go_to_answer(ctx, &hits[0]);
        }),
    ]
}

/// Models and profiles with the longest names and every setting there is.
fn keep(app: &mut App) {
    let shelf = &mut app.shelf.data;
    for (provider, id, alias) in [
        (Provider::Anthropic, "example-large", Some("Main model")),
        (Provider::Openrouter, "example-lab/model", None),
        (Provider::Openrouter, LONG_NAME, Some(LONG_NAME)),
        (Provider::Compatible, "local-model", None),
    ] {
        let mut model = SavedModel::new(provider, id);
        model.alias = alias.map(|name| name.chars().take(60).collect());
        model.endpoint = provider.local().then(|| "http://127.0.0.1:8080".into());
        shelf.keep_model(model);
    }
    shelf.add_profile(Profile {
        name: "One request".into(),
        max_requests: Some(1),
        ..Default::default()
    });
    shelf.add_profile(Profile::of(&LONG_NAME[..60], &hosted_model()));
    shelf.add_profile(Profile {
        name: "Everything".into(),
        max_output_tokens: Some(32_768),
        max_requests: Some(6),
        temperature: Some(0.2),
        top_p: Some(0.95),
        timeout_seconds: Some(900),
        retries: Some(3),
        reasoning_effort: Some("minimal".into()),
        system_prompt: Some("Answer with the result only. ".repeat(12)),
    });
}

/// The dialog of saved entries, filled without a file.
fn shelf(app: &mut App, dialog: overlay::Dialog) {
    app.page = Page::New;
    hosted(app);
    app.open_shelf(dialog);
    keep(app);
}

fn follow(app: &mut App, name: &str) {
    keep(app);
    let profile = app.shelf.data.profile(name).cloned();
    app.editor.use_profile(profile.as_ref());
    assert!(app.editor.profile.is_some());
}

fn saved_things() -> Vec<Screen> {
    use overlay::Dialog;
    vec![
        screen("new, saved model", "Continue", |_, app, _| {
            app.page = Page::New;
            keep(app);
            hosted(app);
        }),
        menu(
            "new, choice of saved models",
            "Main model  ·  example-large",
            |_, app, ctx| {
                app.page = Page::New;
                keep(app);
                press_in(app, ctx, WINDOW, "Choose a saved model");
            },
        ),
        screen(
            "new, profile that is left out in part",
            "Which model do you use?",
            |_, app, ctx| {
                app.page = Page::New;
                app.editor.chosen = true;
                app.editor.provider = Provider::Anthropic;
                app.editor.name = "example-large".into();
                follow(app, "Everything");
                unfold(ctx, Step::Model);
            },
        ),
        screen(
            "new, prompt for another provider",
            "Continue",
            |_, app, ctx| {
                app.page = Page::New;
                app.editor.chosen = true;
                app.editor.provider = Provider::Openai;
                app.editor.system = "Answer with the result only.".into();
                press(app, ctx, "OpenRouter");
                app.editor.name = "example-lab/model".into();
            },
        ),
        screen(
            "new, changed profile",
            "Which model do you use?",
            |_, app, ctx| {
                app.page = Page::New;
                hosted(app);
                follow(app, &LONG_NAME[..60]);
                app.editor.temperature = "1.5".into();
                unfold(ctx, Step::Model);
            },
        ),
        screen("schedule, profile", "Review schedule", |f, app, ctx| {
            paid_schedule(f, app);
            app.page = Page::Schedule;
            settle(app, ctx, WINDOW);
            follow(app, "Everything");
            press(app, ctx, "Advanced settings");
        }),
        screen("review, profile", "Check now", |_, app, ctx| {
            hosted(app);
            follow(app, "Everything");
            app.page = Page::Confirm { schedule: false };
            press(app, ctx, "More options");
            press(app, ctx, "Request details and questions");
        }),
        screen(
            "new, saved entries that cannot be read",
            "Continue",
            |_, app, _| {
                app.page = Page::New;
                app.shelf.problem = Some("The file is damaged.".into());
            },
        ),
        dialog("saved models", "Saved models", |_, app, _| {
            shelf(app, Dialog::Models);
        }),
        dialog("saved models, none", "Saved models", |_, app, _| {
            app.open_shelf(Dialog::Models);
        }),
        dialog(
            "saved models, one being edited",
            "Save changes",
            |_, app, ctx| {
                shelf(app, Dialog::Models);
                press_in(app, ctx, WINDOW, "Edit");
            },
        ),
        dialog(
            "saved models, unreadable",
            "Keep old file and start over",
            |f, app, _| {
                app.open_shelf(Dialog::Models);
                let path = f.home.app().home.saved_path();
                app.shelf.problem = Some(format!("{} is damaged. {LONG_NAME}", path.display()));
            },
        ),
        dialog("profiles", "New profile", |_, app, _| {
            shelf(app, Dialog::Profiles);
        }),
        dialog("profiles, none", "New profile", |_, app, _| {
            app.open_shelf(Dialog::Profiles);
        }),
        dialog(
            "profiles, one of them open",
            "New profile",
            |_, app, ctx| {
                shelf(app, Dialog::Profiles);
                app.editor.provider = Provider::Anthropic;
                press_in(app, ctx, WINDOW, "Everything");
            },
        ),
        dialog("profile with a problem", "Save profile", |_, app, ctx| {
            shelf(app, Dialog::Profiles);
            press_in(app, ctx, WINDOW, "New profile");
            press_in(app, ctx, WINDOW, "Save profile");
        }),
    ]
}

fn answers_and_results() -> Vec<Screen> {
    vec![
        screen("every outcome", "", |f, app, _| {
            compare(app, &f.rare.mixed);
        }),
        screen("every outcome, answers", "", |f, app, _| {
            compare(app, &f.rare.mixed);
            app.reading
                .open(Some(modelshot_engine::view::Filter::All), None);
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
        dialog("share, own benchmark", "Copy image", |f, app, _| {
            open(app, &f.rare.quiz);
            app.share().unwrap();
        }),
        dialog("share, every outcome", "Copy image", |f, app, _| {
            compare(app, &f.rare.mixed);
            app.share().unwrap();
        }),
        dialog("share, no clipboard", "Copy image", |f, app, ctx| {
            compare(app, &f.rare.repeated);
            app.share().unwrap();
            crate::tests::share::fail_to_copy(app, ctx);
        }),
        screen("higher scores", "View 2 changed answers", |f, app, _| {
            let [a, b] = f.pair.clone();
            compare(app, &[b, a]);
        }),
        screen("no difference", "", |f, app, _| {
            compare(app, &f.rare.same);
        }),
        screen("no difference, changed answers", "", |f, app, _| {
            compare(app, &f.rare.same);
            app.reading
                .open(Some(modelshot_engine::view::Filter::Changed), None);
        }),
        screen("another model that reasons less", "", |f, app, _| {
            compare(app, &f.rare.clued);
            app.reading.tab = results::Tab::Result;
        }),
        screen("another model, statistics", "", |f, app, _| {
            compare(app, &f.rare.clued);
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
            app.reading
                .open(Some(modelshot_engine::view::Filter::All), None);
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
        screen("answers to judge", "Judge this answer", |f, app, _| {
            evidence(app, &f.rare.essays, essay, 0);
        }),
        screen("answers to judge, overview", "", |f, app, _| {
            open(app, &f.rare.essays);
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
            "Which model do you use?",
            |_, app, ctx| {
                app.page = Page::New;
                local(app);
                unfold(ctx, Step::Model);
            },
        ),
        screen(
            "new, hosted, advanced",
            "Which model do you use?",
            |_, app, ctx| {
                app.page = Page::New;
                hosted(app);
                unfold(ctx, Step::Model);
            },
        ),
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
        screen("new, model that retires", "Continue", |_, app, _| {
            app.page = Page::New;
            keyed(app);
            app.editor.name = "example-old".into();
            let list = connect::catalog(Provider::Openrouter);
            app.connections.answer(Provider::Openrouter, Ok(list));
        }),
        screen("new, refused key", "Continue", |_, app, _| {
            app.page = Page::New;
            keyed(app);
            let answer = Err(Trouble::Key.into());
            app.connections.answer(Provider::Openrouter, answer);
        }),
        screen("new, key of another provider", "Continue", |_, app, _| {
            app.page = Page::New;
            hosted(app);
            app.connections
                .enter(Provider::Openrouter, "sk-ant-synthetic");
        }),
        screen("new, no list", "Continue", |_, app, _| {
            app.page = Page::New;
            keyed(app);
            let answer = Err(Trouble::Forbidden.into());
            app.connections.answer(Provider::Openrouter, answer);
        }),
        screen("new, saving a key", "Continue", |_, app, _| {
            app.page = Page::New;
            keyed(app);
            app.connections.keep(Provider::Openrouter, State::Saving);
        }),
        screen("new, saved key", "Continue", |_, app, _| {
            app.page = Page::New;
            keyed(app);
            app.connections.keep(Provider::Openrouter, State::Saved);
        }),
        screen("new, saved key in plain text", "Continue", |_, app, _| {
            app.page = Page::New;
            keyed(app);
            app.connections.keep(Provider::Openrouter, State::Readable);
        }),
        screen("new, earlier saved key", "Continue", |_, app, _| {
            app.page = Page::New;
            keyed(app);
            app.connections.keep(Provider::Openrouter, State::Earlier);
        }),
        screen("new, saved key not in use", "Continue", |_, app, _| {
            app.page = Page::New;
            hosted(app);
            app.connections.keep(Provider::Openrouter, State::Undeleted);
        }),
        screen("review, saved key not deleted", "Check now", |_, app, _| {
            keyed(app);
            app.page = Page::Confirm { schedule: false };
            app.connections.keep(Provider::Openrouter, State::Undeleted);
        }),
        screen("new, locked store", "Continue", |_, app, _| {
            app.page = Page::New;
            hosted(app);
            app.connections.keep(Provider::Openrouter, State::Locked);
        }),
        screen("new, store without a password", "Continue", |_, app, _| {
            app.page = Page::New;
            keyed(app);
            app.connections.keep(Provider::Openrouter, State::Refused);
        }),
        screen("new, no password store", "Continue", |_, app, _| {
            app.page = Page::New;
            keyed(app);
            app.connections.store = None;
        }),
        screen("review, saved key", "Check now", |_, app, _| {
            keyed(app);
            app.page = Page::Confirm { schedule: false };
            app.connections.keep(Provider::Openrouter, State::Readable);
        }),
        screen("new, keys of the environment", "Continue", |_, app, _| {
            app.page = Page::New;
            hosted(app);
            app.connections.environment = vec![
                Provider::Anthropic,
                Provider::Openai,
                Provider::Gemini,
                Provider::Openrouter,
            ];
        }),
        screen(
            "review, key of the environment",
            "Check now",
            |_, app, _| {
                hosted(app);
                app.page = Page::Confirm { schedule: false };
                app.connections.environment = vec![Provider::Openrouter];
            },
        ),
        screen("review, locked store", "Check now", |_, app, _| {
            hosted(app);
            app.page = Page::Confirm { schedule: false };
            app.connections.keep(Provider::Openrouter, State::Locked);
        }),
        screen("review, refused key", "Check now", |_, app, _| {
            keyed(app);
            app.page = Page::Confirm { schedule: false };
            let answer = Err(Trouble::Key.into());
            app.connections.answer(Provider::Openrouter, answer);
        }),
        screen("review, key of a schedule", "Check now", |f, app, _| {
            keyed(app);
            let model = hosted_model();
            let day = Duration::from_secs(86_400);
            app.timer = Some(Timer {
                clock: Schedule::new(Instant::now(), day, Some(7), &model, false).unwrap(),
                key: app.connections.key(Provider::Openrouter).unwrap(),
                model,
                permissions: Permissions::default(),
                base: Arc::new(Opened::load(f.rare.mixed[0].clone()).unwrap()),
            });
            app.page = Page::Confirm { schedule: false };
        }),
        screen(
            "new, wrong settings",
            "Which model do you use?",
            |_, app, ctx| {
                app.page = Page::New;
                local(app);
                app.editor.endpoint = "https://example.com".into();
                app.editor.temperature = "hot".into();
                app.editor.top_p = "3".into();
                unfold(ctx, Step::Model);
            },
        ),
        screen(
            "new, wrong seed",
            "What do you want to ask it?",
            |_, app, ctx| {
                app.page = Page::New;
                hosted(app);
                app.editor.step = Step::Questions;
                app.editor.use_preset(Preset::Quick);
                app.editor.seed = "tomorrow".into();
                unfold(ctx, Step::Questions);
            },
        ),
        screen("new, own benchmark", "Continue", |_, app, ctx| {
            app.page = Page::New;
            hosted(app);
            app.editor.step = Step::Questions;
            app.editor.use_pack(pack());
            press(app, ctx, "Review questions");
        }),
        screen("new, built-in questions", "Continue", |_, app, ctx| {
            app.page = Page::New;
            hosted(app);
            app.editor.step = Step::Questions;
            app.editor.use_preset(Preset::Quick);
            app.editor.settings.code = true;
            press(app, ctx, "Review questions");
        }),
        screen("review, questions", "Check now", |_, app, ctx| {
            hosted(app);
            app.editor.system = "Answer briefly.".into();
            app.page = Page::Confirm { schedule: false };
            press(app, ctx, "More options");
            press(app, ctx, "System prompt included");
            press(app, ctx, "Request details and questions");
            press(app, ctx, "Review questions");
        }),
        screen("review, local server", "Check now", |_, app, _| {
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
        screen(
            "schedule, choose another",
            "Keep the current one",
            |f, app, ctx| {
                app.perform(Action::Pin(f.pair[0].clone())).unwrap();
                app.page = Page::Schedule;
                settle(app, ctx, WINDOW);
                app.shell.choosing = true;
            },
        ),
        screen("schedule, spending stop", "Stop schedule", |f, app, _| {
            let model = hosted_model();
            let day = Duration::from_secs(86_400);
            app.timer = Some(Timer {
                clock: Schedule::new(Instant::now(), day, Some(7), &model, false).unwrap(),
                key: modelshot_engine::SessionKey::new(model.provider, "synthetic-key").ok(),
                model,
                permissions: Permissions::default(),
                base: Arc::new(Opened::load(f.rare.mixed[0].clone()).unwrap()),
            });
            app.page = Page::Schedule;
        }),
        screen("schedule, run in progress", "Stop schedule", |f, app, _| {
            let model = Model::new(Provider::Mock, "perfect".into());
            let day = Duration::from_secs(86_400);
            app.timer = Some(Timer {
                clock: Schedule::new(Instant::now(), day, Some(7), &model, false).unwrap(),
                key: None,
                model,
                permissions: Permissions::default(),
                base: Arc::new(Opened::load(f.pair[0].clone()).unwrap()),
            });
            job(app, true);
            app.page = Page::Schedule;
        }),
        screen(
            "schedule, provider limits requests",
            "Stop schedule",
            |f, app, _| {
                let model = Model::new(Provider::Mock, "perfect".into());
                let day = Duration::from_secs(86_400);
                let now = Instant::now();
                let mut clock = Schedule::new(now, day, Some(7), &model, true).unwrap();
                assert!(clock.start(now));
                app.timer = Some(Timer {
                    clock,
                    key: None,
                    model,
                    permissions: Permissions::default(),
                    base: Arc::new(Opened::load(f.pair[0].clone()).unwrap()),
                });
                job(app, true);
                limited(app);
                app.page = Page::Schedule;
            },
        ),
        screen("schedule, ended early", "Review schedule", |f, app, _| {
            app.perform(Action::Pin(f.pair[0].clone())).unwrap();
            let why = || "The schedule stopped. A long reason. ".repeat(6);
            app.end_schedule(Box::new(why), true);
            app.page = Page::Schedule;
        }),
        screen(
            "schedule, first version pinned",
            "Check to repeat",
            |f, app, _| {
                app.perform(Action::Pin(f.first_version.clone())).unwrap();
                app.page = Page::Schedule;
            },
        ),
        screen("run, provider limits requests", "Stop", |_, app, _| {
            job(app, false);
            limited(app);
        }),
        screen("run, 100 answers", "Stop", |_, app, _| {
            job(app, false);
            let job = app.job.as_mut().unwrap();
            (job.progress, job.total) = (37, 100);
        }),
        screen("run, 1000 answers", "Stop", |_, app, _| {
            job(app, false);
            let job = app.job.as_mut().unwrap();
            (job.progress, job.total) = (612, 1000);
        }),
    ]
}

/// The longest wait of a run that is on screen.
fn limited(app: &mut App) {
    let long = Duration::from_secs(5 * 60);
    app.job.as_mut().unwrap().waiting = Some(Instant::now() + long);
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
            "Use in a new check",
            |_, app, ctx| {
                app.page = Page::Library;
                app.library.preview(pack(), crate::library::Origin::File);
                for name in ["Source and verification", "Share a copy"] {
                    press(app, ctx, name);
                }
                for name in ["Exact text", "Written answer"] {
                    press(app, ctx, name);
                }
            },
        ),
        screen(
            "draft, every kind of grading",
            "Save new version",
            |_, app, ctx| {
                app.page = Page::Library;
                app.library.preview(pack(), crate::library::Origin::File);
                press(app, ctx, "Edit");
                press(app, ctx, "More options");
                for name in [
                    "Exact text",
                    "JSON fields",
                    "Short answer",
                    "Written answer",
                ] {
                    press(app, ctx, name);
                }
                press(app, ctx, "Topic, level and ID");
            },
        ),
        screen("draft, much is missing", "Go to problem", |_, app, ctx| {
            app.write_benchmark();
            press(app, ctx, "Written answers");
            press(app, ctx, "Add criterion");
            press(app, ctx, "Add question");
            press(app, ctx, "Save question set");
        }),
        screen(
            "draft, an answer tried",
            "Save question set",
            |_, app, ctx| {
                app.write_benchmark();
                press(app, ctx, "Edit an example");
                let draft = app.library.draft.as_mut().unwrap();
                draft.content.name = "Preguntas de cada día, para el año que viene".into();
                draft.content.questions[0].trial = "It takes 90 minutes".into();
            },
        ),
        screen("draft, leaving", "Keep editing", |_, app, ctx| {
            app.write_benchmark();
            press(app, ctx, "Edit an example");
            app.library.draft.as_mut().unwrap().content.name.push('!');
            press(app, ctx, "Back");
        }),
        screen("pasting", "Add questions", |_, app, ctx| {
            app.write_benchmark();
            press(app, ctx, "Paste questions from a spreadsheet");
        }),
        screen("pasted", "Add 50 questions", |_, app, ctx| {
            app.write_benchmark();
            press(app, ctx, "Paste questions from a spreadsheet");
            let many = (0..60).map(|n| format!("A long question number {n}. {LONG_NAME}\t{n}\n"));
            let text = many.chain(["No answer\t\n".into()]).collect();
            app.library.draft.as_mut().unwrap().pasted("", false, text);
        }),
        screen("pasted, leaving", "Add 1 question", |_, app, ctx| {
            app.write_benchmark();
            press(app, ctx, "Paste questions from a spreadsheet");
            settle(app, ctx, WINDOW);
            frame(
                app,
                ctx,
                vec![Input::Paste("Capital of France?\tParis".into())],
            );
            press(app, ctx, "Back");
        }),
        screen("draft, rows waiting", "Discard", |_, app, ctx| {
            app.write_benchmark();
            press(app, ctx, "Edit an example");
            app.library.draft.as_mut().unwrap().pasting(false);
            settle(app, ctx, WINDOW);
            let row = Input::Paste("Capital of France?\tParis".into());
            frame(app, ctx, vec![row]);
            press(app, ctx, "Back");
            press(app, ctx, "Save question set");
        }),
        screen("draft, long topics", "Save new version", |_, app, ctx| {
            let mut pack = pack();
            for (i, family) in pack.families.iter_mut().enumerate() {
                family.skill = format!("{i}-{LONG_NAME_LABEL}");
                family.skill.truncate(64);
                family.category = LONG_NAME_LABEL.into();
            }
            let ids = pack.families.iter().map(|f| f.skill.clone()).collect();
            pack.manifest.as_mut().unwrap().ids = ids;
            pack.seal().unwrap();
            app.page = Page::Library;
            app.library.review = Some(pack.into());
            press(app, ctx, "Edit");
        }),
        screen("benchmarks, saved ones", "New question set", |_, app, _| {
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
        screen("marketplace, not available", "Marketplace", |_, app, _| {
            app.page = Page::Marketplace;
            app.market.problem = Some("Could not read the marketplace. ".repeat(3));
        }),
        screen("marketplace, crowded", "Refresh", |_, app, ctx| {
            market::visit(app, ctx);
            market::crowded(app);
            app.market.problem = Some("Could not read the marketplace.".into());
        }),
        screen("marketplace, first day", "Refresh", |_, app, ctx| {
            market::visit(app, ctx);
            market::counted(app, false);
        }),
        screen("marketplace, three months", "Refresh", |_, app, ctx| {
            market::visit(app, ctx);
            market::counted(app, true);
        }),
        screen("benchmark, first day", "Download", |_, app, ctx| {
            market::visit(app, ctx);
            market::counted(app, false);
            app.market.open = Some(app.market.first());
            app.market.source = None;
        }),
        screen("benchmark, few ratings", "Download", |_, app, ctx| {
            market::visit(app, ctx);
            market::counted(app, true);
            let few = |e: &modelshot_core::listing::Entry| {
                e.community.as_ref().is_some_and(|c| c.ratings == 4)
            };
            app.market.open = app.market.offered().into_iter().find(few);
            app.market.source = None;
        }),
        screen("benchmark, three months", "Download", |_, app, ctx| {
            market::visit(app, ctx);
            market::counted(app, true);
            let nobody = Source::parse("http://127.0.0.1:9/v1").unwrap();
            let home = app.home.clone();
            app.market.desk.connect(nobody.service(), &home);
            let entry = app.market.named("comprension-lectora");
            let rating = |login: &str, stars: u8, text: &str| {
                serde_json::from_value(serde_json::json!({
                    "login": login, "stars": stars, "text": text, "written_ms": 1_805_600_000_000_u64,
                }))
                .unwrap()
            };
            let found = Opinions {
                counts: Some([2, 3, 12, 44, 151]),
                ratings: vec![
                    rating(
                        "hannes-w",
                        4,
                        "Las preguntas sobre lo que no se puede saber separan a los modelos.",
                    ),
                    rating(
                        "priya-nair",
                        5,
                        "Encontré los mismos fallos que veía al resumir correos.",
                    ),
                    rating("tkowalski", 3, "Los textos son cortos."),
                ],
            };
            app.market.desk.ratings = Some((entry.name.clone(), found));
            app.market.open = Some(entry);
            // The command names no folder, like the one of the public list.
            app.market.source = None;
        }),
        screen(
            "marketplace, nothing found",
            "Clear the filters",
            |_, app, ctx| {
                market::visit(app, ctx);
                app.market.search("no such benchmark");
            },
        ),
        screen(
            "marketplace, crowded benchmark",
            "Download",
            |_, app, ctx| {
                market::visit(app, ctx);
                market::crowded(app);
                app.market.open = Some(app.market.first());
                press(app, ctx, "Name and verification");
            },
        ),
        screen("sign in", "Continue with GitHub", |_, app, _| {
            community::crowded(app, View::SignIn);
        }),
        screen(
            "sign in, account deleted",
            "Continue with GitHub",
            |_, app, _| {
                community::crowded(app, View::SignIn);
                app.market.desk.gone = true;
            },
        ),
        screen("account", "Publish a question set", |_, app, ctx| {
            community::crowded(app, View::Account);
            press(app, ctx, "Delete your account");
            press(app, ctx, "Delete my account…");
        }),
        screen("account, one to delete", "Sign out", |_, app, ctx| {
            community::crowded(app, View::Account);
            press(app, ctx, "Delete comment…");
        }),
        screen("account, not available", "Try again", |_, app, _| {
            community::crowded(app, View::Account);
            app.market.desk.profile = None;
            let why = "Check your internet connection and try again. ".repeat(3);
            app.market.desk.problem = Some(modelshot_engine::account::refused("", &why));
        }),
        screen(
            "publish, nothing to choose",
            "Go to Question sets",
            |_, app, _| {
                community::crowded(app, View::Publish);
                // Other screens have saved some.
                app.home.0.push("nothing-yet");
                app.library.reread();
            },
        ),
        screen("publish, every problem", "Publish", |_, app, ctx| {
            community::crowded(app, View::Publish);
            app.market.desk.form = Some(crate::community::Form::new(pack(), None, ""));
            press(app, ctx, "Publish");
        }),
        screen("moderation", "Refresh", |_, app, ctx| {
            community::crowded(app, View::Moderation);
            press(app, ctx, "Reject…");
            press(app, ctx, "Close the account…");
        }),
        screen("marketplace, crowded ratings", "Download", |_, app, ctx| {
            community::crowded(app, View::Account);
            let mut entry = app.market.first();
            // Nobody rates a benchmark of their own.
            entry.community.as_mut().unwrap().publisher = "someone".into();
            let rating = |account: u64, stars: u8| {
                serde_json::from_value(serde_json::json!({
                    "account": account, "login": "a-login-with-thirty-nine-characters-xyz", "stars": stars,
                    "text": "Longwordswithoutspaces and others ".repeat(14), "written_ms": 1,
                }))
                .unwrap()
            };
            let desk = &mut app.market.desk;
            desk.view = None;
            let found = Opinions {
                counts: Some([1, 0, 12, 1_234, 1_234_567]),
                ratings: vec![rating(1, 5), rating(2, 1)],
            };
            desk.ratings = Some((entry.name.clone(), found));
            let own = serde_json::json!({
                "name": entry.name, "stars": 2, "hidden": false, "note": "",
                "text": "Longwordswithoutspaces and others ".repeat(14),
            });
            let profile = desk.profile.as_mut().unwrap();
            profile.ratings.push(serde_json::from_value(own).unwrap());
            app.market.open = Some(entry);
            press(app, ctx, "Report a problem");
            press(app, ctx, "Hide…");
            press(app, ctx, "Delete…");
        }),
        screen("marketplace with an account", "Refresh", |_, app, _| {
            community::crowded(app, View::Account);
            app.market.desk.view = None;
        }),
        screen("marketplace without a session", "Sign in", |_, app, _| {
            community::crowded(app, View::Account);
            app.market.desk.view = None;
            app.market.desk.session = None;
        }),
        screen("benchmark without a session", "Download", |_, app, ctx| {
            community::crowded(app, View::Account);
            app.market.desk.view = None;
            app.market.desk.session = None;
            app.market.open = Some(app.market.first());
            // Nobody answers, which moves what stands below the ratings.
            market::wait(app, ctx);
        }),
        dialog("delete a model", "Keep it", |f, app, _| {
            app.perform(Action::Pin(f.named[0].clone())).unwrap();
            let entry = app.baseline.clone().unwrap().entry.clone();
            app.perform(Action::AskToDelete(entry.id)).unwrap();
        }),
        dialog("closing", "Keep it open", |f, app, _| {
            open(app, &f.pair[1]);
            app.perform(Action::PrepareReview("replay-001".into(), 1))
                .unwrap();
            app.review.as_mut().unwrap().marks[0].pass = Some(true);
            let mut form = crate::community::Form::new(pack(), None, "");
            form.entitle("Not sent");
            app.market.desk.form = Some(form);
            app.library.draft = Some(modelshot_engine::draft::Draft::example().into());
            app.library.draft.as_mut().unwrap().content.name = LONG_NAME.into();
            app.shell.closing = Some(Closing::Asked(None));
        }),
        dialog("closing after a request", "Keep it open", |f, app, _| {
            week(app, &f.pair[0]);
            job(app, true);
            app.shell.closing = Some(Closing::Sure);
        }),
        menu("tools", "About Modelshot", |_, app, ctx| {
            app.interface.navigation = Navigation::Sidebar;
            press(app, ctx, "Tools");
        }),
        menu(
            "export, both snapshots",
            "Export comparison HTML…",
            |f, app, ctx| {
                compare(app, &f.pair);
                press(app, ctx, "Export report");
                press(app, ctx, "Selected checks");
            },
        ),
        menu("other snapshots to compare", "Before", |f, app, ctx| {
            compare(app, &f.named);
            settle(app, ctx, WINDOW);
            // The name in the header opens the two pickers.
            let output = settle(app, ctx, WINDOW);
            let title = output.shapes.iter().find_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.text().contains(" → ") => {
                    Some(t.visual_bounding_rect().center())
                }
                _ => None,
            });
            press_at(app, ctx, WINDOW, title.unwrap());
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
