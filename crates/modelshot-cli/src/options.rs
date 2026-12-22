use crate::{
    common::Result,
    key::{self, KeyFrom},
};
use clap::Args;
use modelshot_core::{
    bench::{Plan, Preset, Settings},
    study::{Method, Model, Provider, Record, Subject, Usd, now_ms, read_bounded},
};
use modelshot_engine::{
    SessionKey,
    storage::{Home, Preferences},
    vault,
};
use std::io::Write;
use std::path::PathBuf;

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

/// A share or a change of a score.
pub fn fraction(s: &str) -> std::result::Result<f64, String> {
    s.parse()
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
    /// quick (6+6), standard (25+25) or thorough (50+50)
    #[arg(long,value_parser=preset)]
    pub preset: Option<Preset>,
    /// Reproducible baseline seed, generated if omitted
    #[arg(long)]
    pub seed: Option<u64>,
    /// Attempts per challenge, 1–10
    #[arg(long)]
    pub repeats: Option<u8>,
    /// Fix level to 1, 2 or 3 instead of cycling within families
    #[arg(long)]
    pub difficulty: Option<u8>,
    /// Add one Rust program per track
    #[arg(long)]
    pub code: bool,
    /// Add one open-ended question per track for a human or AI review
    #[arg(long)]
    pub writing: bool,
    /// Add a synthetic, multi-file Rust repair and trace task per track
    #[arg(long)]
    pub repository: bool,
    /// Your own benchmark: a file, a NAME or NAME@VERSION of your library, or example
    #[arg(long,value_name="BENCHMARK",conflicts_with_all=["preset","difficulty","code","writing","repository"])]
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
                code: self.code,
                writing: self.writing,
                repository: self.repository,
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

#[derive(Args, Debug)]
pub struct Target {
    /// ollama, compatible, openai, openrouter, anthropic, gemini or mock (captures only)
    #[arg(long,value_parser=provider)]
    pub provider: Option<Provider>,
    /// Model ID. Mock profiles are perfect, regressed and flaky
    #[arg(long)]
    pub model: Option<String>,
    /// Local origin only, e.g. http://127.0.0.1:8080
    #[arg(long)]
    pub endpoint: Option<String>,
    /// Read the exact system prompt from a UTF-8 file
    #[arg(long)]
    pub system_file: Option<PathBuf>,
    /// How freely the model chooses its words, 0 to 2. Not every model takes it
    #[arg(long)]
    pub temperature: Option<f64>,
    /// Choose only among the likeliest words that add up to this share, 0 to 1
    #[arg(long)]
    pub top_p: Option<f64>,
    /// How much the model should reason, in the words of its provider, such as low or high
    #[arg(long)]
    pub reasoning_effort: Option<String>,
    /// The most tokens one answer may use
    #[arg(long)]
    pub max_output_tokens: Option<u32>,
    /// How long to wait for one answer
    #[arg(long)]
    pub timeout_seconds: Option<u32>,
    /// Additional attempts after transient errors, 0–3
    #[arg(long)]
    pub retries: Option<u8>,
    /// Hard count of inference requests including retries, per snapshot
    #[arg(long)]
    pub max_requests: Option<u32>,
    /// OpenRouter post-call USD stop threshold. Final call can exceed it
    #[arg(long)]
    pub stop_at: Option<Usd>,
    /// Require a guaranteed hard USD cap. Refused before any call if unsupported
    #[arg(long, conflicts_with = "stop_at")]
    pub budget: Option<Usd>,
    /// Authorize sending prompts to a hosted provider, which can charge your account
    #[arg(long)]
    pub allow_remote: bool,
    /// Where to take the key of a hosted provider from. A saved key never replaces --allow-remote
    #[arg(long, value_enum, default_value_t)]
    pub key_from: KeyFrom,
}

impl Target {
    /// The key of a run, once it may be sent. Permission is asked first.
    pub fn key(&self, out: &mut impl Write, model: &Model) -> Result<Option<SessionKey>> {
        if model.provider.remote() && !self.allow_remote {
            return Err(modelshot_engine::Error::Consent.into());
        }
        let store = vault::system();
        let home = Home::discover()?;
        key::session(out, &home, store.as_deref(), model.provider, self.key_from)
    }

    pub fn resolve(&self, prefs: &Preferences, prior: Option<&Record>) -> Result<Model> {
        if self.budget.is_some() {
            return Err("No supported provider guarantees a per-run hard dollar cap before dispatch. No calls made. Use provider-side limits, --max-requests or OpenRouter --stop-at (post-call).".into());
        }
        let base = prior.map(|s| &s.run().model);
        let mut provider = self
            .provider
            .unwrap_or_else(|| base.map_or(prefs.provider, |m| m.provider));
        let mut id = self
            .model
            .as_deref()
            .unwrap_or_else(|| base.map_or(prefs.model.as_str(), |m| m.requested.as_str()));
        if self.model.is_some() && self.provider.is_none_or(|p| p == Provider::Mock) {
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
        if provider == Provider::Manual {
            return Err("use prepare and import for manual answers".into());
        }
        if self.model.is_none()
            && self.provider.is_some()
            && provider != base.map_or(prefs.provider, |m| m.provider)
        {
            return Err("specify --model when switching providers".into());
        }
        let mut m = match base.filter(|p| p.provider == provider) {
            Some(original) => original.clone(),
            None => {
                let mut m = Model::new(provider, id.into());
                if m.max_output_tokens.is_some() {
                    m.max_output_tokens = Some(prefs.max_output_tokens);
                }
                m
            }
        };
        if provider.local() && m.endpoint.is_some() && self.endpoint.is_none() {
            return Err("specify --endpoint explicitly to re-use a custom local endpoint".into());
        }
        m.requested = id.into();
        if let Some(file) = &self.system_file {
            m.system_prompt = Some(
                String::from_utf8(read_bounded(file, 16384).map_err(|_| {
                    format!(
                        "cannot read --system-file {file:?}. Supply a regular file up to 16 KiB"
                    )
                })?)
                .map_err(|_| "system prompt is not UTF-8")?,
            );
        }
        m.endpoint.clone_from(&self.endpoint);
        m.temperature = self.temperature.or(m.temperature);
        m.top_p = self.top_p.or(m.top_p);
        m.max_output_tokens = self.max_output_tokens.or(m.max_output_tokens);
        m.reasoning_effort = self.reasoning_effort.clone().or(m.reasoning_effort);
        m.timeout_seconds = self.timeout_seconds.unwrap_or(m.timeout_seconds);
        m.retries = self.retries.unwrap_or(m.retries);
        m.max_requests = self.max_requests.or(m.max_requests);
        m.stop_at_usd = self.stop_at.or(m.stop_at_usd);
        if m.stop_at_usd.is_some() && provider != Provider::Openrouter {
            return Err(
                "--stop-at needs request-level billing. Only OpenRouter is supported.".into(),
            );
        }
        m.validate()?;
        if provider == Provider::Mock
            && (m.max_requests.is_some()
                || m.system_prompt.is_some()
                || m.temperature.is_some()
                || m.max_output_tokens.is_some()
                || m.top_p.is_some()
                || m.retries != 0)
        {
            return Err("mock profiles do not support request or sampling parameters".into());
        }
        modelshot_engine::ensure_private(&m)?;
        Ok(m)
    }
}

#[derive(Args, Debug)]
pub struct CaptureOptions {
    /// Save to a new file instead of the personal history directory
    #[arg(long)]
    pub out: Option<PathBuf>,
    /// Compile and run Rust submissions only with verified Docker limits
    #[arg(long)]
    pub execute_code: bool,
    /// Show request counts and token bounds without contacting a model
    #[arg(long)]
    pub dry_run: bool,
}
