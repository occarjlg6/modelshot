use super::{Charge, ChargeSource, Error, Usd};
use serde::{Deserialize, Serialize};

pub const MAX_RESPONSE: usize = 32 * 1024;
/// The output token cap that nobody chose. It holds the reasoning too, and 512
/// cut off up to 15% of the answers of models that reason.
pub const MAX_OUTPUT: u32 = 4096;
/// The longest name or identifier of a response that a record takes.
pub const MAX_IDENTITY: usize = 512;

/// No credentials or arbitrary headers are representable in the saved settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    Mock,
    Manual,
    Ollama,
    Compatible,
    Openai,
    Openrouter,
    Anthropic,
    Gemini,
}

impl Provider {
    pub fn name(self) -> &'static str {
        match self {
            Self::Mock => "mock",
            Self::Manual => "manual",
            Self::Ollama => "ollama",
            Self::Compatible => "compatible",
            Self::Openai => "openai",
            Self::Openrouter => "openrouter",
            Self::Anthropic => "anthropic",
            Self::Gemini => "gemini",
        }
    }

    pub fn remote(self) -> bool {
        matches!(
            self,
            Self::Openai | Self::Openrouter | Self::Anthropic | Self::Gemini
        )
    }

    pub fn local(self) -> bool {
        matches!(self, Self::Ollama | Self::Compatible)
    }

    /// The reasoning efforts that a request to this provider can carry. Which
    /// of them a model takes is up to the model. Ollama and Anthropic have a
    /// switch for `none`. The levels of Anthropic are another setting, and
    /// Gemini has no way to turn reasoning off that works for all its models.
    pub fn efforts(self) -> &'static [&'static str] {
        match self {
            Self::Openai | Self::Compatible | Self::Openrouter => &EFFORTS,
            Self::Ollama | Self::Anthropic => &EFFORTS[..1],
            _ => &[],
        }
    }
}

/// Every reasoning effort that a record takes. The first one asks for an
/// answer without reasoning.
pub const EFFORTS: [&str; 6] = ["none", "minimal", "low", "medium", "high", "xhigh"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Subject {
    Simulation,
    Api,
    Local,
    Consumer,
    Agent,
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Model {
    pub provider: Provider,
    pub requested: String,
    pub subject: Subject,
    /// Only a loopback origin can be configured, never credentials, path or query.
    pub endpoint: Option<String>,
    pub system_prompt: Option<String>,
    pub temperature: Option<f64>,
    pub top_p: Option<f64>,
    pub max_output_tokens: Option<u32>,
    pub reasoning_effort: Option<String>,
    pub tools_enabled: Option<bool>,
    pub timeout_seconds: u32,
    pub retries: u8,
    pub max_requests: Option<u32>,
    pub stop_at_usd: Option<Usd>,
}

impl Model {
    pub fn new(provider: Provider, requested: String) -> Self {
        let subject = match provider {
            Provider::Mock => Subject::Simulation,
            Provider::Manual => Subject::Unknown,
            Provider::Ollama | Provider::Compatible => Subject::Local,
            _ => Subject::Api,
        };
        let request = provider.remote() || provider.local();
        Self {
            provider,
            requested,
            subject,
            endpoint: None,
            system_prompt: None,
            temperature: None,
            top_p: None,
            max_output_tokens: request.then_some(MAX_OUTPUT),
            reasoning_effort: None,
            tools_enabled: request.then_some(false),
            timeout_seconds: 90,
            retries: 0,
            max_requests: None,
            stop_at_usd: None,
        }
    }

    /// A watch records its declining balance on each run. This spending
    /// control has no effect on a completed inference.
    pub fn comparison_settings(&self) -> Self {
        Self {
            stop_at_usd: None,
            ..self.clone()
        }
    }

    pub fn validate(&self) -> Result<(), Error> {
        let p = self.provider;
        let subject_ok = match p {
            Provider::Mock => self.subject == Subject::Simulation,
            Provider::Manual => self.subject != Subject::Simulation,
            Provider::Ollama | Provider::Compatible => self.subject == Subject::Local,
            _ => self.subject == Subject::Api,
        };
        if !subject_ok {
            return Err(Error::Settings("subject does not match the provider"));
        }
        if self.requested.trim().is_empty()
            || self.requested.len() > 256
            || self.requested.chars().any(char::is_control)
        {
            return Err(Error::Settings(
                "model ID must be 1 to 256 bytes without control characters",
            ));
        }
        if p == Provider::Mock
            && !matches!(
                self.requested.as_str(),
                // The last one is the model of the offline example.
                "perfect" | "regressed" | "flaky" | "example"
            )
        {
            return Err(Error::Settings(
                "unknown mock model. Use mock:perfect, mock:regressed or mock:flaky",
            ));
        }
        if self
            .system_prompt
            .as_ref()
            .is_some_and(|s| s.len() > 16 * 1024)
        {
            return Err(Error::Settings("system prompt exceeds 16 KiB"));
        }
        if self.temperature.is_some_and(|t| !(0.0..=2.0).contains(&t)) {
            return Err(Error::Settings("temperature must be between 0 and 2"));
        }
        if self.top_p.is_some_and(|t| !(0.0..=1.0).contains(&t)) {
            return Err(Error::Settings("top p must be between 0 and 1"));
        }
        if self
            .max_output_tokens
            .is_some_and(|n| !(1..=32768).contains(&n))
            || ((p.remote() || p.local()) && self.max_output_tokens.is_none())
        {
            return Err(Error::Settings(
                "the output token limit must be between 1 and 32768",
            ));
        }
        if self.retries > 3 {
            return Err(Error::Settings("retries must be between 0 and 3"));
        }
        if !(1..=900).contains(&self.timeout_seconds) {
            return Err(Error::Settings(
                "the timeout must be between 1 and 900 seconds",
            ));
        }
        if (p.remote() || p.local()) && self.tools_enabled != Some(false) {
            return Err(Error::Settings("tools must be disabled for live models"));
        }
        if let Some(effort) = self.reasoning_effort.as_deref() {
            if p.efforts().is_empty() && p != Provider::Manual {
                return Err(Error::Settings(
                    "reasoning effort is unsupported by this provider",
                ));
            }
            if !EFFORTS.contains(&effort) {
                return Err(Error::Settings(
                    "reasoning effort must be none, minimal, low, medium, high or xhigh",
                ));
            }
            if !p.efforts().contains(&effort) && p != Provider::Manual {
                return Err(Error::Settings(
                    "this provider takes no reasoning effort other than none",
                ));
            }
        }
        if self.endpoint.is_some() && !p.local() {
            return Err(Error::Settings(
                "endpoint is only available for Ollama or compatible local providers",
            ));
        }
        if let Some(origin) = &self.endpoint {
            let port = origin
                .strip_prefix("http://127.0.0.1:")
                .or_else(|| origin.strip_prefix("http://localhost:"))
                .or_else(|| origin.strip_prefix("http://[::1]:"));
            if !port.is_some_and(|s| {
                s.bytes().all(|b| b.is_ascii_digit()) && s.parse::<u16>().is_ok_and(|n| n > 0)
            }) {
                return Err(Error::Endpoint);
            }
        }
        if self.max_requests == Some(0) {
            return Err(Error::Settings("the request limit must be at least 1"));
        }
        if let Some(price) = self.stop_at_usd {
            if price == Usd::ZERO {
                return Err(Error::Settings(
                    "the stop-at amount must be greater than zero USD",
                ));
            }
            if p != Provider::Openrouter {
                return Err(Error::Settings(
                    "a stop-at amount needs the charge of each request, which only OpenRouter reports",
                ));
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Usage {
    pub input: Option<u64>,
    pub output: Option<u64>,
    /// Subset of output where the provider supplies a breakdown.
    pub reasoning: Option<u64>,
    pub charge: Option<Charge>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Complete,
    Missing,
    Timeout,
    RateLimited,
    TransportError,
    ProviderError,
    Refused,
    Truncated,
    BudgetSkipped,
    Cancelled,
    /// Capture stopped before this slot was durably recorded. Billing is unknown.
    Interrupted,
    /// Capture gave up after earlier failures. Nothing sent.
    NotSent,
    CredentialBlocked,
    UnknownFinish,
    InvalidResponse,
}

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Self::Complete => "Complete",
            Self::Missing => "Missing",
            Self::Timeout => "Timeout",
            Self::RateLimited => "Rate limited",
            Self::TransportError => "Transport error",
            Self::ProviderError => "Provider error",
            Self::Refused => "Refused",
            Self::Truncated => "Truncated",
            Self::BudgetSkipped => "Skipped by request or spending limit",
            Self::Cancelled => "Cancelled",
            Self::Interrupted => "Interrupted",
            Self::InvalidResponse => "Invalid response",
            Self::UnknownFinish => "Unknown finish reason (completion unconfirmed)",
            Self::NotSent => "Not sent after earlier failures",
            Self::CredentialBlocked => "Credential echo blocked (response discarded)",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Response {
    pub status: Status,
    pub raw: Option<String>,
    pub request_id: Option<String>,
    pub returned_model: Option<String>,
    pub model_version: Option<String>,
    /// Backend configuration identifier. Not equivalent to model weights.
    pub system_fingerprint: Option<String>,
    pub serving_provider: Option<String>,
    /// For local Ollama only, when both tag lookups agree.
    pub local_digest: Option<String>,
    /// How the weights with that digest are compressed, in the words of Ollama.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantization: Option<String>,
    pub finish_reason: Option<String>,
    pub latency_ms: Option<u64>,
    pub usage: Usage,
    pub prior_failures: Vec<Status>,
}

/// Whether a text can name a kind of compression, such as `Q4_K_M`. It comes
/// from the file of a model, and pictures and reports show it.
pub fn is_quantization(text: &str) -> bool {
    let sign = |b: u8| b.is_ascii_alphanumeric() || b"_-.".contains(&b);
    (1..=32).contains(&text.len()) && text.bytes().all(sign)
}

impl Response {
    pub fn unavailable(status: Status) -> Self {
        Self {
            status,
            raw: None,
            request_id: None,
            returned_model: None,
            model_version: None,
            system_fingerprint: None,
            serving_provider: None,
            local_digest: None,
            quantization: None,
            finish_reason: None,
            latency_ms: None,
            usage: Usage::default(),
            prior_failures: Vec::new(),
        }
    }

    pub fn answer(text: String) -> Self {
        Self {
            raw: Some(text),
            ..Self::unavailable(Status::Complete)
        }
    }

    pub fn validate(&self, model: &Model) -> Result<(), Error> {
        // These slots have no recorded provider response. Accepting a
        // charge or usage on them could manufacture a misleading total.
        if matches!(
            self.status,
            Status::Missing
                | Status::BudgetSkipped
                | Status::Cancelled
                | Status::Interrupted
                | Status::NotSent
        ) && self != &Self::unavailable(self.status)
        {
            return Err(Error::Inconsistent);
        }
        if self.local_digest.as_deref().is_some_and(|id| {
            model.provider != Provider::Ollama
                || !id.strip_prefix("sha256:").is_some_and(|hash| {
                    hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit())
                })
        }) || self
            .quantization
            .as_deref()
            .is_some_and(|level| self.local_digest.is_none() || !is_quantization(level))
        {
            return Err(Error::Inconsistent);
        }
        if self.raw.as_ref().is_some_and(|r| r.len() > MAX_RESPONSE)
            || self.status == Status::Complete && self.raw.is_none()
            || [
                &self.request_id,
                &self.returned_model,
                &self.model_version,
                &self.system_fingerprint,
                &self.serving_provider,
                &self.local_digest,
                &self.finish_reason,
            ]
            .iter()
            .any(|s| s.as_ref().is_some_and(|v| v.len() > MAX_IDENTITY))
            || self.prior_failures.len() > usize::from(model.retries)
            || self.prior_failures.iter().any(|s| {
                !matches!(
                    s,
                    Status::RateLimited
                        | Status::ProviderError
                        | Status::TransportError
                        | Status::Timeout
                )
            })
            || self.usage.charge.is_some_and(|charge| {
                model.provider != Provider::Openrouter
                    || (charge.source == ChargeSource::OpenRouterGenerationTotalCost
                        && self
                            .request_id
                            .as_deref()
                            .is_none_or(|id| id.trim().is_empty()))
            })
        {
            return Err(Error::Inconsistent);
        }
        Ok(())
    }
}
