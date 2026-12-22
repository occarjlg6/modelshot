//! The same choices make the same run in the window and in the terminal. Both
//! clients start from the file below, and a test of each compares what it
//! would send with the runs written there.
use super::*;
use modelshot_core::study::{Model, Observation, Response, Status, digest};
use modelshot_engine::{asking, storage::Preferences};
use serde_json::{Value, json};

const CHOICES: &str = include_str!("../../../modelshot-engine/tests/fixtures/same-run.json");

#[test]
fn the_window_asks_what_the_terminal_asks() {
    let choices: Value = serde_json::from_str(CHOICES).unwrap();
    let preferences: Preferences = serde_json::from_value(choices["preferences"].clone()).unwrap();
    let w = Workspace::new("same-run");
    let home = Home(w.0.clone());
    fs::write(home.saved_path(), choices["saved"].to_string()).unwrap();
    let saved = home.saved().unwrap();
    let (second, careful) = (&saved.models()[0], &saved.profiles()[0]);

    let mut runs = json!({});
    let mut keep = |name: &str, editor: &mut Editor, old: Option<&Record>| {
        let (plan, _) = editor.plan(old).unwrap();
        let model = editor.model().unwrap();
        runs[name] = json!({"model": model, "plan": digest(&plan).unwrap()});
        (model, plan)
    };
    let mut new = Editor::from(preferences);
    new.seed = "42".into();
    keep("saved defaults", &mut new, None);
    new.use_profile(Some(careful));
    let (model, plan) = keep("with a profile", &mut new, None);
    let slots = plan
        .tasks
        .iter()
        .flat_map(|t| (1..=plan.repeats).map(move |n| (t, n)));
    let silent = || Response::unavailable(Status::Timeout);
    let answers = slots.map(|(t, n)| Observation::new(t, n, silent(), None).unwrap());
    let answers = answers.collect();
    let old = Record::new(model, plan, None, answers).unwrap();

    let again = || {
        let mut editor = Editor::from(Preferences::default());
        editor.load_baseline(&old);
        editor.seed = "43".into();
        editor
    };
    keep("asked again", &mut again(), Some(&old));
    let mut other = again();
    other.use_model(second);
    keep("another model", &mut other, Some(&old));
    other.use_profile(None);
    keep("another model without the profile", &mut other, Some(&old));
    assert_eq!(
        runs, choices["runs"],
        "the window makes other runs than those in same-run.json: {runs:#}"
    );
}

/// The terminal takes this rule from the engine, and the form applies it to
/// its own fields.
#[test]
fn another_provider_gets_the_same_settings_in_both_clients() {
    let all = [
        Provider::Mock,
        Provider::Ollama,
        Provider::Compatible,
        Provider::Openai,
        Provider::Openrouter,
        Provider::Anthropic,
        Provider::Gemini,
    ];
    for from in all.into_iter().filter(|p| *p != Provider::Mock) {
        let mut model = Model::new(from, "one".into());
        model.max_output_tokens = Some(900);
        model.max_requests = Some(70);
        model.temperature = Some(0.5);
        model.top_p = Some(0.9);
        model.timeout_seconds = 30;
        model.retries = 1;
        model.system_prompt = Some("Answer in one line.".into());
        if from.reasoning_effort() {
            model.reasoning_effort = Some("low".into());
        }
        if from == Provider::Openrouter {
            model.stop_at_usd = Some("0.5".parse().unwrap());
        }
        let plan = modelshot_core::bench::Plan::new(Default::default(), 1, 1).unwrap();
        let answers = plan.tasks.iter();
        let answers =
            answers.map(|t| Observation::new(t, 1, Response::answer("x".into()), None).unwrap());
        let answers = answers.collect();
        let old = Record::new(model.clone(), plan, None, answers).unwrap();
        for to in all.into_iter().filter(|p| *p != from) {
            let mut editor = Editor::from(Default::default());
            editor.load_baseline(&old);
            editor.use_model(&modelshot_engine::saved::SavedModel::new(to, "perfect"));
            assert_eq!(
                editor.request(),
                asking::instead(&model, to, "perfect").model,
                "{from:?} to {to:?}"
            );
        }
    }
}
