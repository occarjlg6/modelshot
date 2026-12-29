//! Choosing whom to ask, and what a person should know about it before
//! anything is sent.
use crate::{display::counted, names, saved::Raised};
use modelshot_core::{
    bench::{Plan, Rubric},
    study::{Model, Provider, Record},
};

/// A request that now goes to another provider.
#[derive(Clone, Debug, PartialEq)]
pub struct Moved {
    pub model: Model,
    /// Settings that did not come along.
    pub left_out: Vec<&'static str>,
}

/// Ask another provider with the settings of `model`. The limits and the
/// sampling stay. What belonged to the last provider goes: its address, the
/// system prompt, which is private, and whatever the new one does not take.
pub fn instead(model: &Model, provider: Provider, id: &str) -> Moved {
    let mut new = Model::new(provider, id.into());
    if !provider.remote() && !provider.local() {
        return Moved {
            model: new,
            left_out: Vec::new(),
        };
    }
    new.max_output_tokens = model.max_output_tokens.or(new.max_output_tokens);
    new.max_requests = model.max_requests;
    new.temperature = model.temperature;
    new.top_p = model.top_p;
    new.timeout_seconds = model.timeout_seconds;
    new.retries = model.retries;
    let effort = model.reasoning_effort.as_deref();
    let taken = |effort: &&str| provider.efforts().contains(effort);
    new.reasoning_effort = effort.filter(taken).map(str::to_owned);
    if provider == Provider::Openrouter {
        new.stop_at_usd = model.stop_at_usd;
    }
    let left_out = [
        ("system prompt", model.system_prompt.is_some()),
        (
            "reasoning effort",
            model.reasoning_effort != new.reasoning_effort,
        ),
        ("spending stop", model.stop_at_usd != new.stop_at_usd),
    ];
    Moved {
        model: new,
        left_out: left_out
            .into_iter()
            .filter_map(|(name, lost)| lost.then_some(name))
            .collect(),
    }
}

/// Whether a simulation and a real run would meet in one comparison.
pub fn mixed(base: &Record, model: &Model) -> bool {
    base.run().simulated != (model.provider == Provider::Mock)
}

/// Whether the model of a snapshot is asked again. `name` is what the reader
/// calls that snapshot, such as "the baseline".
pub fn likeness(base: &Record, model: &Model, name: &str) -> String {
    let old = &base.run().model;
    let same = (old.provider, &old.requested) == (model.provider, &model.requested);
    let bare = old.system_prompt.is_some() && model.system_prompt.is_none();
    match (same, bare) {
        _ if mixed(base, model) => {
            format!("Not the model of {name}. A simulated and a real snapshot cannot be compared.")
        }
        (true, true) => format!("The same model as {name}, without its system prompt."),
        (true, false) => format!("The same model as {name}."),
        (false, true) => format!(
            "Not the model of {name}, and without its system prompt. The result will compare two models."
        ),
        (false, false) => {
            format!("Not the model of {name}. The result will compare two models.")
        }
    }
}

/// How often a failed request is repeated. With a spending stop never, so that
/// its charge is known before anything else is sent.
pub fn retries(m: &Model) -> u8 {
    if m.stop_at_usd.is_some() {
        0
    } else {
        m.retries
    }
}

/// Ollama can generate a second answer if the first filled the context.
/// A refusal before generation costs no inference request.
pub fn requests_per_attempt(m: &Model) -> u32 {
    1 + u32::from(retries(m)) + u32::from(m.provider == Provider::Ollama)
}

/// Which questions a run asks and how many.
pub fn benchmark(plan: &Plan) -> String {
    let settings = &plan.settings;
    let kind = match &settings.pack {
        Some(pack) if pack.fixed() => " · fixed".into(),
        Some(_) => " · rotating".into(),
        None => {
            let extras: Vec<_> = [
                (settings.code, "Rust programs"),
                (settings.writing, "open questions"),
                (settings.repository, "a small repository"),
            ]
            .into_iter()
            .filter_map(|(added, name)| added.then_some(name))
            .collect();
            match extras.split_last() {
                None => String::new(),
                Some((last, [])) => format!(" with {last}"),
                Some((last, rest)) => format!(" with {} and {last}", rest.join(", ")),
            }
        }
    };
    let attempts = match plan.repeats {
        1 => String::new(),
        n => format!(", {n} attempts each"),
    };
    format!(
        "{}{kind} · {}{attempts}",
        names::benchmark(plan),
        counted(plan.tasks.len(), "question")
    )
}

/// Where the questions go.
pub fn destination(model: &Model) -> String {
    let provider = model.provider;
    match provider {
        Provider::Mock => "Stays on this computer. The answers are scripted.".into(),
        Provider::Manual => "Modelshot sends nothing. You collect the answers.".into(),
        // Only this computer is ever contacted. What the server does next is
        // out of sight.
        _ if provider.local() => format!(
            "Goes to a server on this computer, {}. It could pass the questions on, so use one you trust.",
            model
                .endpoint
                .as_deref()
                .unwrap_or(names::usual_address(provider))
        ),
        _ => format!(
            "Goes to {}, a cloud service that may charge your account.",
            names::provider(provider)
        ),
    }
}

/// The settings of every request in one line. What nobody set is left to the
/// provider, so it is named too.
pub fn settings(m: &Model) -> String {
    let mut set = vec![
        format!(
            "at most {} per answer",
            counted(m.max_output_tokens.unwrap_or_default() as usize, "token")
        ),
        format!("timeout {} s", m.timeout_seconds),
        format!("retries {}", retries(m)),
    ];
    let mut unset = Vec::new();
    let numbers = [("temperature", m.temperature), ("top-p", m.top_p)];
    for (name, value) in numbers {
        match value {
            Some(value) => set.push(format!("{name} {value}")),
            None => unset.push(name),
        }
    }
    match &m.reasoning_effort {
        Some(effort) => set.push(format!("reasoning effort {effort}")),
        None if !m.provider.efforts().is_empty() => unset.push("reasoning effort"),
        None => {}
    }
    set.push("no tools".into());
    if !unset.is_empty() {
        set.push(format!("left to the provider: {}", unset.join(", ")));
    }
    set.join(" · ")
}

/// The limits a choice of settings lifted, in one line. A higher one can cost
/// more.
pub fn lifted(raised: &[Raised]) -> String {
    let number = |n: Option<u32>| n.map_or_else(|| "none".into(), |n| n.to_string());
    let one = |r: &Raised| {
        let name = r.limit.to_lowercase();
        format!("{name} {} → {}", number(r.from), number(r.to))
    };
    raised.iter().map(one).collect::<Vec<_>>().join(" · ")
}

/// Answers of a plan that are programs. They have no grade unless they run,
/// and a saved one cannot run later.
pub fn programs(plan: &Plan) -> usize {
    let rust = |rubric: &Rubric| matches!(rubric, Rubric::Rust { .. });
    plan.tasks.iter().filter(|t| rust(&t.rubric)).count() * usize::from(plan.repeats)
}

#[cfg(test)]
mod tests {
    use super::*;
    use modelshot_core::bench::Settings;

    #[test]
    fn another_provider_keeps_the_limits_and_never_the_private_prompt() {
        let mut old = Model::new(Provider::Openrouter, "vendor/one".into());
        old.max_output_tokens = Some(900);
        old.max_requests = Some(7);
        old.temperature = Some(0.3);
        old.timeout_seconds = 30;
        old.retries = 2;
        old.reasoning_effort = Some("high".into());
        old.stop_at_usd = Some("0.5".parse().unwrap());
        old.system_prompt = Some("private".into());

        let moved = instead(&old, Provider::Anthropic, "two");
        assert_eq!(
            moved.left_out,
            ["system prompt", "reasoning effort", "spending stop"]
        );
        assert_eq!(
            moved.model,
            Model {
                max_output_tokens: Some(900),
                max_requests: Some(7),
                temperature: Some(0.3),
                timeout_seconds: 30,
                retries: 2,
                ..Model::new(Provider::Anthropic, "two".into())
            }
        );
        assert!(moved.model.validate().is_ok());

        // Without reasoning is the one effort that both take.
        old.reasoning_effort = Some("none".into());
        let moved = instead(&old, Provider::Anthropic, "two");
        assert_eq!(moved.left_out, ["system prompt", "spending stop"]);
        assert_eq!(moved.model.reasoning_effort.as_deref(), Some("none"));
        assert!(moved.model.validate().is_ok());
        let moved = instead(&old, Provider::Gemini, "two");
        assert_eq!(moved.model.reasoning_effort, None);

        old.reasoning_effort = Some("high".into());
        old.stop_at_usd = None;
        old.system_prompt = None;
        old.provider = Provider::Openai;
        let moved = instead(&old, Provider::Compatible, "two");
        assert!(moved.left_out.is_empty());
        assert_eq!(moved.model.reasoning_effort.as_deref(), Some("high"));
        // A simulation takes no settings at all.
        let simulated = instead(&old, Provider::Mock, "perfect").model;
        assert_eq!(simulated, Model::new(Provider::Mock, "perfect".into()));
    }

    #[test]
    fn the_questions_and_the_settings_fit_in_a_line_each() {
        let mut settings_of = Settings {
            code: true,
            ..Settings::default()
        };
        let plan = Plan::new(settings_of.clone(), 1, 2).unwrap();
        assert_eq!(
            benchmark(&plan),
            "Quick with Rust programs · 14 questions, 2 attempts each"
        );
        assert_eq!(programs(&plan), 4);
        settings_of.writing = true;
        settings_of.repository = true;
        let plan = Plan::new(settings_of, 1, 1).unwrap();
        assert_eq!(
            benchmark(&plan),
            "Quick with Rust programs, open questions and a small repository · 18 questions"
        );

        let mut model = Model::new(Provider::Openai, "m".into());
        model.temperature = Some(0.5);
        assert_eq!(
            settings(&model),
            "at most 4096 tokens per answer · timeout 90 s · retries 0 · temperature 0.5 · no tools · left to the provider: top-p, reasoning effort"
        );
        model.retries = 3;
        assert!(settings(&model).contains("retries 3"));
        model.stop_at_usd = Some("1".parse().unwrap());
        assert!(settings(&model).contains("retries 0"));
        assert!(crate::display::settings(&model)[1].contains("retries 0"));
    }
}
