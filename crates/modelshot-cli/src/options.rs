use crate::{
    common::{Result, not_text},
    key::{self, KeyFrom},
    saved::add_again,
};
use clap::{Args, ValueEnum};
use modelshot_core::{
    bench::{Plan, Preset, Settings},
    listing::unseen,
    study::{Method, Model, Provider, Record, Subject, Usd, now_ms, read_bounded},
};
use modelshot_engine::{
    Error, SessionKey, asking,
    display::{path as shown, typed_option},
    key_name, keys, library, names, numbers,
    saved::{Profile, SavedModel, raised},
    storage::{Home, Preferences},
    vault,
};
use std::fmt::Display;
use std::io::Write;
use std::num::{IntErrorKind, ParseIntError};
use std::path::PathBuf;
use std::str::FromStr;

pub fn provider(name: &str) -> std::result::Result<Provider, String> {
    match name {
        "mock" => Ok(Provider::Mock),
        "manual" => Ok(Provider::Manual),
        "ollama" => Ok(Provider::Ollama),
        "compatible" => Ok(Provider::Compatible),
        "openai" => Ok(Provider::Openai),
        "openrouter" => Ok(Provider::Openrouter),
        "gemini" => Ok(Provider::Gemini),
        "anthropic" => Ok(Provider::Anthropic),
        _ => Err(
            "choose mock, manual, ollama, compatible, openai, openrouter, gemini or anthropic"
                .into(),
        ),
    }
}

pub fn preset(s: &str) -> std::result::Result<Preset, String> {
    match s {
        "quick" => Ok(Preset::Quick),
        "standard" => Ok(Preset::Standard),
        "thorough" => Ok(Preset::Thorough),
        _ => Err("choose quick, standard or thorough".into()),
    }
}

/// A number with a point or a comma, as the window takes it.
pub fn decimal<T: FromStr<Err: Display>>(s: &str) -> std::result::Result<T, String> {
    let number = numbers::decimal(s);
    number.parse().map_err(|e: T::Err| e.to_string())
}

/// A whole number, also one in groups of three such as 1,000.
pub fn count<T: FromStr<Err = ParseIntError>>(s: &str) -> std::result::Result<T, String> {
    let number = numbers::ungrouped(s);
    number.parse().map_err(|e: ParseIntError| match e.kind() {
        IntErrorKind::PosOverflow => "this number is too large".into(),
        _ => "use a whole number, such as 1000".into(),
    })
}

/// How many entries of a list to show.
pub fn some(s: &str) -> std::result::Result<usize, String> {
    let number = count(s).ok().filter(|n| *n > 0);
    number.ok_or_else(|| "use a whole number from 1, such as 5".into())
}

/// A share or a change of a score.
pub fn fraction(s: &str) -> std::result::Result<f64, String> {
    numbers::decimal(s)
        .parse()
        .ok()
        .filter(|n| (0.0..=1.0).contains(n))
        .ok_or_else(|| "use a number from 0 to 1, such as 0.05 for 5 percentage points".into())
}

/// The profile behind `mock:NAME`, the spelling of the help and the guides.
pub fn mock_profile(model: &str) -> Option<&str> {
    if model == "mock" {
        return Some("perfect");
    }
    model.strip_prefix("mock:")
}

pub fn method(s: &str) -> std::result::Result<Method, String> {
    match s {
        "deterministic" => Ok(Method::Deterministic),
        "ai" => Ok(Method::Ai),
        "human" => Ok(Method::Human),
        _ => Err("choose deterministic, ai or human".into()),
    }
}

pub fn subject(s: &str) -> std::result::Result<Subject, String> {
    match s {
        "consumer" => Ok(Subject::Consumer),
        "local" => Ok(Subject::Local),
        "agent" => Ok(Subject::Agent),
        "api" => Ok(Subject::Api),
        "unknown" => Ok(Subject::Unknown),
        _ => Err("choose consumer, local, agent, api or unknown".into()),
    }
}

#[derive(Args, Debug)]
pub struct Suite {
    /// How many built-in questions: quick has 12, standard 50 and thorough 100
    #[arg(long,value_parser=preset, value_name = "SIZE")]
    pub preset: Option<Preset>,
    /// The number that decides the questions, chosen for you if omitted
    #[arg(long, value_parser = count::<u64>, value_name = "NUMBER")]
    pub seed: Option<u64>,
    /// How often to ask each question, 1 to 10
    #[arg(long, value_name = "NUMBER")]
    pub repeats: Option<u8>,
    /// Ask only questions of level 1, 2 or 3 instead of a mix
    #[arg(long, value_name = "LEVEL")]
    pub difficulty: Option<u8>,
    /// Add two Rust programs to write, one Replay and one Fresh
    #[arg(long)]
    pub code: bool,
    /// Leave the Rust programs out, also when your defaults add them
    #[arg(long, conflicts_with = "code")]
    pub no_code: bool,
    /// Add two open questions, which a person or a judge grades
    #[arg(long)]
    pub writing: bool,
    /// Leave the open-ended questions out, also when your defaults add them
    #[arg(long, conflicts_with = "writing")]
    pub no_writing: bool,
    /// Add two tasks that repair and trace a small repository in Rust
    #[arg(long)]
    pub repository: bool,
    /// Leave the repair tasks out, also when your defaults add them
    #[arg(long, conflicts_with = "repository")]
    pub no_repository: bool,
    /// Your own benchmark: a file, a NAME or NAME@VERSION of your library, or example
    #[arg(long,visible_alias="benchmark",value_name="BENCHMARK",conflicts_with_all=["preset","difficulty","code","no_code","writing","no_writing","repository","no_repository"])]
    pub pack: Option<PathBuf>,
}

impl Suite {
    pub fn plan(self, prefs: &Preferences) -> Result<Plan> {
        let settings = if let Some(path) = self.pack {
            let pack = Home::discover()?.benchmark(&path)?;
            Settings {
                pack: Some(pack),
                ..Settings::default()
            }
        } else {
            Settings {
                preset: self.preset.unwrap_or(prefs.preset),
                difficulty: self.difficulty,
                code: self.code || prefs.desktop_code && !self.no_code,
                writing: self.writing || prefs.desktop_writing && !self.no_writing,
                repository: self.repository || prefs.desktop_repository && !self.no_repository,
                pack: None,
            }
        };
        let repeats = self.repeats.unwrap_or(prefs.repeats);
        if !(1..=10).contains(&repeats) {
            return Err("--repeats must be between 1 and 10".into());
        }
        if self.difficulty.is_some_and(|d| !(1..=3).contains(&d)) {
            return Err("--difficulty must be 1, 2 or 3".into());
        }
        Ok(Plan::new(
            settings,
            self.seed.unwrap_or(now_ms()?),
            repeats,
        )?)
    }
}

/// The spelling of the usual address of a local server, as `config` has it.
pub const USUAL: &str = "usual";

#[derive(Args, Debug)]
pub struct Target {
    /// ollama, compatible, openai, openrouter, anthropic, gemini or mock
    ///
    /// On this computer, where nothing else is contacted:
    /// mock: scripted answers that cost nothing, to try Modelshot out
    /// ollama: the Ollama server
    /// compatible: any other server with an OpenAI-compatible interface
    ///
    /// Cloud services, which may charge your account and need --allow-remote:
    /// openai, openrouter, anthropic and gemini
    ///
    /// For answers you collect by hand see prepare and import.
    #[arg(long, value_parser = provider, conflicts_with = "saved_model", verbatim_doc_comment)]
    pub provider: Option<Provider>,
    /// Model ID. Of mock: perfect (all correct), regressed (some incorrect) or flaky (some unavailable)
    #[arg(long, conflicts_with = "saved_model")]
    pub model: Option<String>,
    /// A model you saved, by its name or ID, instead of --provider, --model and --endpoint
    #[arg(long, value_name = "NAME")]
    pub saved_model: Option<String>,
    /// Address of a server on this computer, or usual: port 11434 for ollama, 8080 for compatible
    #[arg(long, value_name = "URL", conflicts_with = "saved_model")]
    pub endpoint: Option<String>,
    /// Take the limits and settings of a profile you saved. An option you type wins over it
    #[arg(long, value_name = "NAME")]
    pub saved_profile: Option<String>,
    /// Take the default limits and settings instead of those of the snapshot or your defaults.
    /// A system prompt and a spending stop stay
    #[arg(long, conflicts_with = "saved_profile")]
    pub default_settings: bool,
    /// The system prompt: a text that is sent before every question. An empty one sends none
    #[arg(long, value_name = "TEXT", conflicts_with = "system_file")]
    pub system: Option<String>,
    /// Read the system prompt from a UTF-8 file of up to 16 KiB
    #[arg(long, value_name = "FILE")]
    pub system_file: Option<PathBuf>,
    /// How freely the model chooses its words, 0 to 2. Not every model takes it
    #[arg(long, value_parser = decimal::<f64>, value_name = "NUMBER")]
    pub temperature: Option<f64>,
    /// Choose only among the likeliest words that add up to this share, 0 to 1
    #[arg(long, value_parser = decimal::<f64>, value_name = "NUMBER")]
    pub top_p: Option<f64>,
    /// How much the model should reason: none, minimal, low, medium, high or xhigh. Ollama and
    /// Anthropic take only none
    #[arg(long, value_name = "LEVEL")]
    pub reasoning_effort: Option<String>,
    /// The most tokens one answer may use, 1 to 32768
    #[arg(long, value_parser = count::<u32>, value_name = "NUMBER")]
    pub max_output_tokens: Option<u32>,
    /// How long to wait for one answer, 1 to 900
    #[arg(long, value_parser = count::<u32>, value_name = "SECONDS")]
    pub timeout_seconds: Option<u32>,
    /// How often to repeat a request that failed for a passing reason, 0 to 3
    #[arg(long, value_name = "NUMBER")]
    pub retries: Option<u8>,
    /// The most requests of one run, retries included
    #[arg(long, value_parser = count::<u32>, value_name = "NUMBER")]
    pub max_requests: Option<u32>,
    /// Stop once OpenRouter has reported this many USD. The last request can go over it
    #[arg(long, value_parser = decimal::<Usd>, value_name = "USD")]
    pub stop_at: Option<Usd>,
    /// A guaranteed limit in USD. No provider offers one, so this is refused and nothing is sent
    #[arg(long, conflicts_with = "stop_at", value_parser = decimal::<Usd>, value_name = "USD")]
    pub budget: Option<Usd>,
    /// Allow sending the questions to a cloud service, which can charge your account
    #[arg(long)]
    pub allow_remote: bool,
    /// Where to take the key of a hosted provider from. A saved key never replaces --allow-remote
    #[arg(long, value_enum, default_value_t, value_name = "WHERE")]
    pub key_from: KeyFrom,
}

/// What a repeated snapshot passes on besides its questions.
#[derive(Args, Debug)]
pub struct Inherited {
    /// Send the system prompt of the snapshot to another provider too
    #[arg(long, conflicts_with_all = ["system", "system_file"])]
    pub keep_system_prompt: bool,
    /// Do without a setting that the snapshot recorded. Repeat this for several
    #[arg(long, value_name = "SETTING", value_enum)]
    pub unset: Vec<Setting>,
}

/// A setting that goes back to what a new snapshot has.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Setting {
    /// Send no system prompt
    System,
    /// The provider decides
    Temperature,
    /// The provider decides
    TopP,
    /// The provider decides
    ReasoningEffort,
    /// Take the number of your defaults
    MaxOutputTokens,
    /// No limit
    MaxRequests,
    /// No stop at an amount of USD
    StopAt,
}

impl Setting {
    /// The name that a profile has for it.
    fn in_profile(self) -> &'static str {
        match self {
            Self::System => "system prompt",
            Self::Temperature => "temperature",
            Self::TopP => "top p",
            Self::ReasoningEffort => "reasoning effort",
            Self::MaxOutputTokens => "output tokens",
            Self::MaxRequests => "request cap",
            Self::StopAt => "spending stop",
        }
    }

    fn clear(self, model: &mut Model, prefs: &Preferences) {
        match self {
            Self::System => model.system_prompt = None,
            Self::Temperature => model.temperature = None,
            Self::TopP => model.top_p = None,
            Self::ReasoningEffort => model.reasoning_effort = None,
            Self::MaxOutputTokens => {
                model.max_output_tokens = model.max_output_tokens.map(|_| prefs.max_output_tokens);
            }
            Self::MaxRequests => model.max_requests = None,
            Self::StopAt => model.stop_at_usd = None,
        }
    }
}

/// Two options that ask for opposite things. Nobody can know which one counts.
pub fn contradiction(one: &str, other: &str) -> String {
    format!("{one} and {other} contradict each other. Leave one of them out")
}

/// Why an option is refused for a simulation, and how to ask a real model.
fn simulated(option: &str) -> String {
    format!(
        "a simulation sends no requests, so settings such as {option} change nothing. Choose a real model with --provider and --model, or with --saved-model NAME"
    )
}

/// How a setting is taken away that `option` gives.
pub fn unset(option: &str) -> String {
    let name = option.trim_start_matches('-').trim_end_matches("-file");
    format!("--unset {name}")
}

/// Refuse a word or a text of the command that holds something written like
/// the key of a provider. It would be sent, saved or shown again. The message
/// never repeats it.
pub fn no_key(what: &str, typed: &str) -> Result<()> {
    let word = !typed.trim().contains(char::is_whitespace);
    if keys::holds_key(typed) || word && keys::is_key(typed) {
        return Err(key_typed(what).into());
    }
    Ok(())
}

fn key_typed(what: &str) -> String {
    format!(
        "{what} holds what looks like an API key, so nothing was sent or saved. Your terminal keeps a list of what you typed, so replace this key at its provider. The new one belongs in modelshot key save or in the environment"
    )
}

/// The same for a text that was read from a file, which is in no such list.
pub fn no_key_inside(what: &str, text: &str) -> Result<()> {
    if keys::holds_key(text) {
        return Err(format!(
            "{what} holds what looks like an API key, so nothing was sent or saved. Take it out. If somebody else can have seen it, replace the key at its provider"
        )
        .into());
    }
    Ok(())
}

/// The model of a run, and what a person should know about its settings.
pub struct Choice {
    pub model: Model,
    pub notes: Vec<String>,
}

/// Whom to ask. The address is the one somebody chose, or nothing.
struct Whom {
    provider: Provider,
    id: String,
    address: Option<String>,
}

impl Target {
    /// Whether a model was chosen here and not taken from the defaults.
    pub fn chosen(&self) -> bool {
        self.saved_model.is_some() || self.provider.is_some() && self.model.is_some()
    }

    /// The model of a new snapshot: your defaults, then a profile, then what
    /// was typed.
    pub fn resolve(&self, prefs: &Preferences) -> Result<Choice> {
        let whom = self.whom(prefs.provider, &prefs.model)?;
        let mut model = Model::new(whom.provider, whom.id);
        model.max_output_tokens = model.max_output_tokens.map(|_| prefs.max_output_tokens);
        model.endpoint = match whom.address {
            None if whom.provider == prefs.provider => prefs.desktop_endpoint.clone(),
            chosen => chosen.filter(|address| address != USUAL),
        };
        self.finish(model, Vec::new(), &[], prefs)
    }

    /// The model of a repeated snapshot: its own one, or another provider with
    /// its limits, then a profile, then what was typed.
    pub fn repeat(
        &self,
        prefs: &Preferences,
        old: &Record,
        inherited: &Inherited,
    ) -> Result<Choice> {
        self.agrees(inherited)?;
        let base = &old.run().model;
        let mut whom = self.whom(base.provider, &base.requested)?;
        if whom.address.is_none()
            && whom.provider == prefs.provider
            && (whom.provider != base.provider || base.endpoint == prefs.desktop_endpoint)
        {
            whom.address.clone_from(&prefs.desktop_endpoint);
        }
        let mut notes = Vec::new();
        let mut model = if whom.provider == base.provider {
            // A snapshot can come from somebody else, so it never decides
            // alone which address of this computer is contacted. The address in
            // the defaults was chosen by the person who types.
            if let (Some(address), None) = (&base.endpoint, &whom.address) {
                return Err(format!(
                    "this snapshot was taken at {address}, which is not the usual address. Add --endpoint {address} to ask there again, or --endpoint usual"
                )
                .into());
            }
            Model {
                requested: whom.id,
                ..base.clone()
            }
        } else {
            let mut moved = asking::instead(base, whom.provider, &whom.id);
            if inherited.keep_system_prompt {
                if base.system_prompt.as_deref().is_some_and(keys::holds_key) {
                    return Err("the system prompt of this snapshot holds what looks like a key of a provider, which is never sent to another one. Leave out --keep-system-prompt".into());
                }
                moved.model.system_prompt.clone_from(&base.system_prompt);
                moved.left_out.retain(|name| *name != "system prompt");
            }
            if let Some(note) = self.left_out(&moved.left_out, base.provider) {
                notes.push(note);
            }
            moved.model
        };
        model.endpoint = whom.address.filter(|address| address != USUAL);
        let choice = self.finish(model, notes, &inherited.unset, prefs)?;
        Ok(self.limits_that_stay(base, choice))
    }

    /// The option that gives this setting a value, when it was typed.
    fn typed(&self, setting: Setting) -> Option<&'static str> {
        let (typed, option) = match setting {
            Setting::System if self.system_file.is_some() => (true, "--system-file"),
            Setting::System => (self.system.is_some(), "--system"),
            Setting::Temperature => (self.temperature.is_some(), "--temperature"),
            Setting::TopP => (self.top_p.is_some(), "--top-p"),
            Setting::ReasoningEffort => (self.reasoning_effort.is_some(), "--reasoning-effort"),
            Setting::MaxOutputTokens => (self.max_output_tokens.is_some(), "--max-output-tokens"),
            Setting::MaxRequests => (self.max_requests.is_some(), "--max-requests"),
            Setting::StopAt => (self.stop_at.is_some(), "--stop-at"),
        };
        typed.then_some(option)
    }

    /// The first setting of a request that was typed. A blank system prompt
    /// and no retries ask for nothing.
    fn any_setting(&self) -> Option<&'static str> {
        let blank = self.system.as_deref().is_some_and(|s| s.trim().is_empty());
        let others = [
            (self.retries.is_some_and(|n| n > 0), "--retries"),
            (self.timeout_seconds.is_some(), "--timeout-seconds"),
        ];
        let others = others.into_iter().filter(|(typed, _)| *typed);
        Setting::value_variants()
            .iter()
            .filter(|setting| !blank || **setting != Setting::System)
            .filter_map(|setting| self.typed(*setting))
            .chain(others.map(|(_, option)| option))
            .next()
    }

    /// Nobody can both take a setting away and give or keep it.
    fn agrees(&self, inherited: &Inherited) -> Result<()> {
        if inherited.keep_system_prompt && inherited.unset.contains(&Setting::System) {
            return Err(contradiction("--unset system", "--keep-system-prompt").into());
        }
        match inherited.unset.iter().find_map(|s| self.typed(*s)) {
            Some(option) => Err(contradiction(&unset(option), option).into()),
            None => Ok(()),
        }
    }

    /// What another provider does not get, unless it was typed again.
    fn left_out(&self, names: &[&str], from: Provider) -> Option<String> {
        let typed = |name: &str| {
            let setting = match name {
                "system prompt" => Setting::System,
                "reasoning effort" => Setting::ReasoningEffort,
                _ => Setting::StopAt,
            };
            self.typed(setting).is_some()
        };
        let names: Vec<_> = names.iter().copied().filter(|name| !typed(name)).collect();
        let hint = if names.contains(&"system prompt") {
            ". Use --keep-system-prompt to send the prompt too"
        } else {
            ""
        };
        (!names.is_empty()).then(|| {
            format!(
                "Not taken over from {} · {}{hint}.",
                names::provider(from),
                names.join(" · ")
            )
        })
    }

    /// Limits of an earlier run cut a new one short, which nobody would see.
    fn limits_that_stay(&self, base: &Model, mut choice: Choice) -> Choice {
        let model = &choice.model;
        let mut limits = Vec::new();
        let mut options = Vec::new();
        // A profile and the defaults put their own limit in its place.
        let replaced = self.saved_profile.is_some() || self.default_settings;
        if let Some(n) = model.max_requests
            && base.max_requests == Some(n)
            && self.max_requests.is_none()
            && !replaced
        {
            limits.push(format!("max requests {n}"));
            options.push("--unset max-requests");
        }
        if let Some(usd) = model.stop_at_usd
            && base.stop_at_usd == Some(usd)
            && self.stop_at.is_none()
        {
            limits.push(format!("stop after USD {usd}"));
            options.push("--unset stop-at");
        }
        if !limits.is_empty() {
            choice.notes.push(format!(
                "Taken over from the snapshot · {}. Remove with {}.",
                limits.join(" · "),
                options.join(" ")
            ));
        }
        choice
    }

    fn whom(&self, provider: Provider, id: &str) -> Result<Whom> {
        for (option, typed) in [
            ("--endpoint", &self.endpoint),
            ("--saved-profile", &self.saved_profile),
            ("--system", &self.system),
            ("--reasoning-effort", &self.reasoning_effort),
        ] {
            no_key(option, typed.as_deref().unwrap_or_default())?;
        }
        if self.budget.is_some() {
            return Err("No supported provider guarantees a per-run hard dollar cap before dispatch. No calls made. Use provider-side limits, --max-requests or OpenRouter --stop-at (post-call).".into());
        }
        let whom = match &self.saved_model {
            Some(name) => saved_model(name)?,
            None => self.named(provider, id)?,
        };
        if whom.provider == Provider::Manual {
            return Err("use prepare and import for manual answers. To ask a model instead, choose it with --provider and --model".into());
        }
        Ok(whom)
    }

    /// The provider and the model as typed, or else those of the defaults or
    /// the repeated snapshot.
    fn named(&self, usual: Provider, name: &str) -> Result<Whom> {
        let mut provider = self.provider.unwrap_or(usual);
        let mut id = name;
        if let Some(typed) = &self.model {
            id = model_id("--model", typed)?;
            // The snapshot that is repeated can have such a name as its ID.
            if id != name {
                exact_id(&Home::discover()?, provider, id)?;
            }
            if self.provider.is_none_or(|p| p == Provider::Mock) {
                if let Some(name) = mock_profile(id) {
                    provider = Provider::Mock;
                    id = name;
                } else if self.provider.is_none()
                    && provider == Provider::Mock
                    && !matches!(id, "perfect" | "regressed" | "flaky")
                {
                    return Err("select --provider explicitly for this model, or use mock:perfect, mock:regressed or mock:flaky".into());
                }
            }
        } else if provider != usual {
            return Err("specify --model when switching providers".into());
        }
        Ok(Whom {
            provider,
            id: id.into(),
            address: self.endpoint.clone(),
        })
    }

    /// Put a profile and the typed options on top, and check the result.
    /// `unset` was typed too, so it goes before the snapshot and the profile.
    fn finish(
        &self,
        mut before: Model,
        mut notes: Vec<String>,
        unset: &[Setting],
        prefs: &Preferences,
    ) -> Result<Choice> {
        let provider = before.provider;
        key::taken(provider, self.key_from)?;
        let clear = |model: &mut Model| unset.iter().for_each(|s| s.clear(model, prefs));
        clear(&mut before);
        let mut model = before.clone();
        if let Some(name) = &self.saved_profile {
            if provider == Provider::Mock {
                return Err(simulated("--saved-profile").into());
            }
            let saved = Home::discover()?.saved()?;
            let profile = saved.find_profile(name)?;
            no_key_inside(
                "the system prompt of this profile",
                profile.system_prompt.as_deref().unwrap_or_default(),
            )?;
            let applied = profile.apply(&model);
            let mut set = profile.settings();
            set.retain(|name| unset.iter().all(|setting| setting.in_profile() != *name));
            notes.push(if set.is_empty() {
                format!(
                    "Profile {:?} sets every setting to its default.",
                    profile.name
                )
            } else {
                format!("Profile {:?} sets {}.", profile.name, set.join(", "))
            });
            if !applied.unsupported.is_empty() {
                notes.push(format!(
                    "{} does not take the {} of this profile, so it is left out.",
                    names::provider(provider),
                    applied.unsupported.join(", ")
                ));
            }
            model = applied.model;
        } else if self.default_settings {
            model = Profile::default().apply(&model).model;
        }
        clear(&mut model);
        self.apply(&mut model)?;
        if self.saved_profile.is_some() || self.default_settings {
            let raised = raised(&before, &model);
            if !raised.is_empty() {
                notes.push(format!(
                    "Limits lifted · {}. A run can cost more.",
                    asking::lifted(&raised)
                ));
            }
        }
        if provider == Provider::Mock
            && let Some(option) = self.any_setting()
        {
            return Err(simulated(option).into());
        }
        if model.stop_at_usd.is_some() && provider != Provider::Openrouter {
            return Err(
                "--stop-at needs request-level billing. Only OpenRouter is supported.".into(),
            );
        }
        model.validate()?;
        modelshot_engine::ensure_private(&model)?;
        Ok(Choice { model, notes })
    }

    /// The options that were typed go before everything else.
    fn apply(&self, m: &mut Model) -> Result<()> {
        if let Some(text) = self.system_text()? {
            // A blank prompt says nothing, and some providers refuse it.
            m.system_prompt = (!text.trim().is_empty()).then_some(text);
        }
        m.temperature = self.temperature.or(m.temperature);
        m.top_p = self.top_p.or(m.top_p);
        m.max_output_tokens = self.max_output_tokens.or(m.max_output_tokens);
        if self.reasoning_effort.is_some() {
            m.reasoning_effort.clone_from(&self.reasoning_effort);
        }
        m.timeout_seconds = self.timeout_seconds.unwrap_or(m.timeout_seconds);
        m.retries = self.retries.unwrap_or(m.retries);
        m.max_requests = self.max_requests.or(m.max_requests);
        m.stop_at_usd = self.stop_at.or(m.stop_at_usd);
        Ok(())
    }

    fn system_text(&self) -> Result<Option<String>> {
        let Some(file) = &self.system_file else {
            return Ok(self.system.clone());
        };
        let bytes = read_bounded(file, 16384).map_err(|_| {
            format!(
                "cannot read --system-file {}. Supply a regular file up to 16 KiB",
                shown(file)
            )
        })?;
        let text = library::exact(bytes).ok_or_else(|| not_text(&shown(file)))?;
        no_key_inside("the text of --system-file", &text)?;
        Ok(Some(text))
    }

    /// The key of a run, once it may be sent. Permission is asked first.
    pub fn key(&self, out: &mut impl Write, model: &Model) -> Result<Option<SessionKey>> {
        let home = Home::discover()?;
        if model.provider.remote() && !self.allow_remote {
            return Err(match self.key_outlook(&home, model.provider) {
                Some(Err(missing)) => {
                    format!("{}. There is no key yet either. {missing}", Error::Consent).into()
                }
                _ => Error::Consent.into(),
            });
        }
        let store = vault::system();
        key::session(out, &home, store.as_deref(), model.provider, self.key_from)
    }

    /// Where the key of a run would come from, or what is missing. It neither
    /// opens the password store nor asks anybody. `None` needs no key.
    pub fn key_outlook(
        &self,
        home: &Home,
        provider: Provider,
    ) -> Option<std::result::Result<String, String>> {
        let variable = key_name(provider)?;
        let name = names::provider(provider);
        let mut short = None;
        if matches!(self.key_from, KeyFrom::Auto | KeyFrom::Env) {
            match keys::in_environment(provider) {
                Err(flaw) => return Some(Err(names::sentence(&flaw.to_string()))),
                Ok(Some(_)) => return Some(Ok(format!("{variable} from the environment"))),
                Ok(None) => short = key::cut_short(provider).map(|why| names::sentence(&why)),
            }
        }
        let kept = matches!(self.key_from, KeyFrom::Auto | KeyFrom::Saved);
        Some(match self.key_from {
            _ if kept && home.kept_keys().contains(&provider) => {
                Ok(format!("the one you saved for {name}"))
            }
            KeyFrom::Ask => Ok("you type it when the run starts".into()),
            KeyFrom::Stdin => Ok("one line of standard input, read when the run starts".into()),
            _ if short.is_some() => Err(short.unwrap_or_default()),
            KeyFrom::Env => Err(format!("Set {variable} in the environment.")),
            KeyFrom::Auto | KeyFrom::Saved => Err(format!(
                "Save one with modelshot key save {}, or set {variable} in the environment.",
                provider.name()
            )),
        })
    }
}

/// The ID of a model as typed. A key pasted here would be sent as the name of
/// the model and saved with the snapshot.
pub fn model_id<'a>(option: &str, typed: &'a str) -> Result<&'a str> {
    if keys::is_key(typed) {
        return Err(key_typed(option).into());
    }
    let id = typed.trim();
    if id.chars().any(unseen) {
        return Err(
            format!("{option} has a character that cannot be seen. Type the ID again").into(),
        );
    }
    Ok(id)
}

/// Refuse the short name of a saved model where an exact ID belongs. The
/// provider would be asked for a model of that name, and the answers would be
/// saved under it. Another provider can have a model with that very ID. The
/// simulation has none, so there every short name is meant as one.
pub fn exact_id(home: &Home, provider: Provider, id: &str) -> Result<()> {
    let simulation = provider == Provider::Mock;
    let simulated =
        mock_profile(id).is_some() || simulation && matches!(id, "perfect" | "regressed" | "flaky");
    let Ok(saved) = home.saved() else {
        return Ok(());
    };
    let here = |m: &&SavedModel| simulation || m.provider == provider;
    let known = simulated || saved.models().iter().filter(here).any(|m| m.id == id);
    let same = |alias: &str| alias.to_lowercase() == id.to_lowercase();
    let mut models = saved.models().iter().filter(here);
    match models.find(|m| m.alias.as_deref().is_some_and(same)) {
        Some(model) if !known => {
            let exact = if simulation {
                String::new()
            } else {
                format!(
                    ". If you mean a model with exactly this ID, save it first with {}",
                    add_again(&SavedModel::new(provider, id))
                )
            };
            Err(format!(
                "{id:?} is the short name of a model you saved, and --model takes the exact ID. Use {} instead of --provider and --model{exact}",
                typed_option("--saved-model", &saved.name_of(model))
            )
            .into())
        }
        _ => Ok(()),
    }
}

fn saved_model(name: &str) -> Result<Whom> {
    let saved = Home::discover()?.saved()?;
    let model = saved.find_model(model_id("--saved-model", name)?)?;
    // The entry says where its server is, also when it is the usual place.
    let address = model.endpoint.clone().unwrap_or_else(|| USUAL.into());
    Ok(Whom {
        provider: model.provider,
        id: model.id.clone(),
        address: Some(address),
    })
}

#[derive(Args, Debug)]
pub struct CaptureOptions {
    /// Save to a new file instead of your snapshots
    #[arg(long, value_name = "FILE")]
    pub out: Option<PathBuf>,
    /// Run the Rust programs of the answers in a closed Docker container
    #[arg(long)]
    pub execute_code: bool,
    /// Show what would be asked and what is still missing, without contacting a model
    #[arg(long)]
    pub dry_run: bool,
    /// List the system prompt and every question as they will be sent. Needs --dry-run
    #[arg(long, requires = "dry_run")]
    pub show_questions: bool,
}
