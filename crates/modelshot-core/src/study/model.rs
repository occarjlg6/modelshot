use super::{Charge, ChargeSource, Error, Usd};
use serde::{Deserialize, Serialize};

pub const MAX_RESPONSE: usize = 32 * 1024;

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
}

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
            max_output_tokens: request.then_some(512),
            reasoning_effort: None,
            tools_enabled: request.then_some(false),
            timeout_seconds: 90,
            retries: 0,
            max_requests: None,
            stop_at_usd: None,
        }
    }

    pub fn validate(&self) -> Result<(), Error> {
        let p = self.provider;
        let subject_ok = match p {
            Provider::Mock => {
                self.subject == Subject::Simulation
                    && matches!(self.requested.as_str(), "perfect" | "regressed" | "flaky")
            }
            Provider::Manual => self.subject != Subject::Simulation,
            Provider::Ollama | Provider::Compatible => self.subject == Subject::Local,
            _ => self.subject == Subject::Api,
        };
        if !subject_ok
            || self.requested.trim().is_empty()
            || self.requested.len() > 256
            || self.requested.chars().any(char::is_control)
            || self
                .system_prompt
                .as_ref()
                .is_some_and(|s| s.len() > 16 * 1024)
            || self.temperature.is_some_and(|t| !(0.0..=2.0).contains(&t))
            || self.top_p.is_some_and(|t| !(0.0..=1.0).contains(&t))
            || self
                .max_output_tokens
                .is_some_and(|n| !(1..=32768).contains(&n))
            || self.retries > 3
            || !(1..=900).contains(&self.timeout_seconds)
            || (p.remote() || p.local())
                && (self.max_output_tokens.is_none() || self.tools_enabled != Some(false))
            || self.reasoning_effort.as_deref().is_some_and(|s| {
                !matches!(s, "minimal" | "low" | "medium" | "high" | "xhigh")
                    || !matches!(
                        p,
                        Provider::Openai
                            | Provider::Compatible
                            | Provider::Openrouter
                            | Provider::Manual
                    )
            })
            || (self.endpoint.is_some() && !p.local())
        {
            return Err(Error::Settings);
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
        if self.max_requests == Some(0)
            || self
                .stop_at_usd
                .is_some_and(|price| price == Usd::ZERO || p != Provider::Openrouter)
        {
            return Err(Error::Settings);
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
    InvalidResponse,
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
    pub finish_reason: Option<String>,
    pub latency_ms: Option<u64>,
    pub usage: Usage,
    pub prior_failures: Vec<Status>,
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
            Status::Missing | Status::BudgetSkipped | Status::Cancelled | Status::Interrupted
        ) && self != &Self::unavailable(self.status)
        {
            return Err(Error::Inconsistent);
        }
        if self.local_digest.as_deref().is_some_and(|id| {
            model.provider != Provider::Ollama
                || !id.strip_prefix("sha256:").is_some_and(|hash| {
                    hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit())
                })
        }) {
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
            .any(|s| s.as_ref().is_some_and(|v| v.len() > 512))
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
