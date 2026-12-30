//! Network adapters. Only public text enters this module; rubric, plan and
//! evaluation seeds are deliberately absent from the provider interface.

use crate::{
    Control, Error, asking,
    budget::{Budget, from_generation, from_usage, tokens},
    keys, privacy,
};
use modelshot_core::study::{
    MAX_IDENTITY, MAX_RESPONSE, Model, Provider, Response, Status, Usage, is_quantization,
};
use reqwest::{
    blocking::{Client, RequestBuilder},
    header::{HeaderName, HeaderValue},
    redirect::Policy,
};
use serde_json::{Value, json};
use std::io::Read;
use std::time::{Duration, Instant};

const MAX_HTTP: u64 = 2 * 1024 * 1024;

/// The context that every version of Ollama gives a model. A question that
/// fits in it needs no word about it.
const USUAL_CONTEXT: u64 = 2048;

/// The longest that one question waits for a provider that limits requests. A
/// limit for each minute ends well within it, and one for a day does not.
const PATIENCE: Duration = Duration::from_secs(5 * 60);

/// The seconds between two tries where the provider does not name a time.
const PAUSES: [u64; 5] = [5, 10, 20, 40, 60];

/// The key of a hosted provider as a header value that is never logged. A key
/// given for this operation goes before the environment. Local servers have
/// none, so no key can reach them.
pub(crate) fn credential(
    provider: Provider,
    temporary: Option<&privacy::SessionKey>,
) -> Result<Option<HeaderValue>, Error> {
    let Some(name) = privacy::key_name(provider) else {
        return Ok(None);
    };
    let environment;
    let value = if let Some(secret) = temporary {
        secret.for_provider(provider)?
    } else {
        environment = keys::in_environment(provider)?.ok_or(Error::MissingKey(name))?;
        &environment
    };
    let mut auth = match provider {
        Provider::Openai | Provider::Openrouter => {
            HeaderValue::from_str(&format!("Bearer {value}"))
        }
        _ => HeaderValue::from_str(value),
    }
    .map_err(|_| Error::MissingKey(name))?;
    auth.set_sensitive(true);
    Ok(Some(auth))
}

/// Add the key in the header each provider expects.
pub(crate) fn signed(
    provider: Provider,
    request: RequestBuilder,
    secret: Option<&HeaderValue>,
) -> RequestBuilder {
    let Some(value) = secret.cloned() else {
        return request;
    };
    match provider {
        Provider::Anthropic => request
            .header("x-api-key", value)
            .header("anthropic-version", "2023-06-01"),
        Provider::Gemini => request.header("x-goog-api-key", value),
        _ => request.header("Authorization", value),
    }
}

/// No redirects and no hidden retries. Local servers never go through a proxy.
pub(crate) fn client(local: bool, wait: Duration) -> Result<Client, Error> {
    let mut builder = Client::builder()
        .redirect(Policy::none())
        .retry(reqwest::retry::never())
        .timeout(wait);
    if local {
        builder = builder.no_proxy();
    }
    builder.build().map_err(|_| Error::Transport)
}

pub struct ClientSession<'a> {
    model: &'a Model,
    client: Client,
    secret: Option<HeaderValue>,
    temporary: Option<&'a privacy::SessionKey>,
    url: String,
    budget: Budget,
    failures: FailureLimit,
    resume_at: Option<Instant>,
    /// The context that Ollama has the model loaded with, as far as is known.
    /// Every request names it, because each change loads the model again.
    context: Option<u64>,
    /// The most that Ollama gives this model, once a request for more got less.
    most: Option<u64>,
}

impl<'a> ClientSession<'a> {
    pub fn with_key(
        model: &'a Model,
        allow_remote: bool,
        temporary: Option<&'a privacy::SessionKey>,
    ) -> Result<Self, Error> {
        model.validate()?;
        privacy::check(model)?;
        if model.provider.remote() && !allow_remote {
            return Err(Error::Consent);
        }
        let url = endpoint(model)?;
        let secret = credential(model.provider, temporary)?;
        let wait = Duration::from_secs(model.timeout_seconds.into());
        let client = client(model.provider.local(), wait)?;
        Ok(Self {
            model,
            client,
            secret,
            temporary,
            url,
            budget: Budget::new(model),
            failures: FailureLimit::default(),
            resume_at: None,
            context: None,
            most: None,
        })
    }

    fn request(&self, prompt: &str, context: Option<u64>) -> RequestBuilder {
        let req = self
            .client
            .post(&self.url)
            .json(&request_body(self.model, prompt, context));
        signed(self.model.provider, req, self.secret.as_ref())
    }

    fn local_weights(&self) -> Option<Weights> {
        find_weights(&self.ollama("tags")?, &self.model.requested)
    }

    /// The context to ask Ollama for. It gives a model a small one, often 4096
    /// tokens. Nothing means that the server decides.
    fn room(&mut self, prompt: &str) -> Option<u64> {
        if self.model.provider != Provider::Ollama {
            return None;
        }
        if self.context.is_none() {
            self.context = self.loaded_context();
        }
        let need = context_for(self.model, prompt);
        let most = self.most.unwrap_or(u64::MAX);
        if need.min(most) <= self.context.unwrap_or(USUAL_CONTEXT) {
            return self.context;
        }
        // In steps, so that a run seldom has to load the model again.
        Some(need.next_multiple_of(4096).min(most))
    }

    /// The context for another try, when a question did not fit in `asked`, or
    /// its answer ended there. The estimate is too low for some languages and for
    /// texts that are not made of words. Ollama refuses a question that is too
    /// long, but cuts an answer without a word.
    fn more_room(&mut self, prompt: &str, asked: Option<u64>, reply: &Response) -> Option<u64> {
        if self.model.provider != Provider::Ollama {
            return None;
        }
        let enough = if reply.finish_reason.as_deref() == Some(TOO_LONG) {
            // No model makes more tokens of a text than it has bytes.
            let system = self.model.system_prompt.as_deref().unwrap_or_default();
            (system.len() + prompt.len()) as u64
        } else if reply.status == Status::Truncated && ended_below_the_cap(self.model, reply) {
            reply.usage.input?
        } else {
            return None;
        };
        let enough = (enough + room_for_answer(self.model)).next_multiple_of(4096);
        let loaded = self.loaded_context();
        // A server that unloads the model after each answer names none.
        let given = loaded.or(asked).unwrap_or(USUAL_CONTEXT);
        self.context = Some(given);
        if asked.is_some_and(|asked| asked > given) {
            self.most = Some(given);
        }
        if self.most.is_some_and(|most| most <= given) {
            return None;
        }
        (given < enough).then(|| match reply.status {
            Status::Truncated => enough,
            _ => enough.min(given * 2),
        })
    }

    fn loaded_context(&self) -> Option<u64> {
        listed(&self.ollama("ps")?, &self.model.requested)?["context_length"].as_u64()
    }

    /// What Ollama tells about its models, or nothing from any other server.
    fn ollama(&self, what: &str) -> Option<Value> {
        if self.model.provider != Provider::Ollama {
            return None;
        }
        let origin = self
            .model
            .endpoint
            .as_deref()
            .unwrap_or("http://127.0.0.1:11434");
        let response = self
            .client
            .get(format!("{origin}/api/{what}"))
            .timeout(Duration::from_secs(2))
            .send()
            .ok()?;
        if !response.status().is_success() {
            return None;
        }
        let mut bytes = Vec::new();
        response.take(MAX_HTTP + 1).read_to_end(&mut bytes).ok()?;
        if bytes.len() as u64 > MAX_HTTP {
            return None;
        }
        serde_json::from_slice(&bytes).ok()
    }

    fn generation_charge(
        &self,
        id: &str,
        linked: Option<bool>,
    ) -> Option<modelshot_core::study::Charge> {
        if self.model.provider != Provider::Openrouter || id.is_empty() || id.len() > 256 {
            return None;
        }
        let response = self
            .client
            .get("https://openrouter.ai/api/v1/generation")
            .query(&[("id", id)])
            .header("Authorization", self.secret.as_ref()?.clone())
            .timeout(Duration::from_secs(8))
            .send()
            .ok()?;
        if !response.status().is_success() {
            return None;
        }
        let mut bytes = Vec::new();
        response.take(MAX_HTTP + 1).read_to_end(&mut bytes).ok()?;
        if bytes.len() as u64 > MAX_HTTP {
            return None;
        }
        from_generation(&bytes, id, linked)
    }

    /// Wait until the provider takes requests again. False when the run was
    /// stopped meanwhile, so nothing more may be sent.
    fn wait_for_provider(&mut self, control: &dyn Control) -> bool {
        let deadline = self.resume_at.take().unwrap_or_else(Instant::now);
        loop {
            if control.stopped() {
                return false;
            }
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return true;
            }
            std::thread::sleep(left.min(Duration::from_millis(100)));
        }
    }

    /// Ask one question. A stop takes effect before the next request, also
    /// while waiting for the provider and between retries.
    ///
    /// A request that the provider refused because it limits requests was not
    /// answered, so asking again is no retry and takes nothing from the budget.
    pub fn complete(&mut self, prompt: &str, control: &dyn Control) -> Result<Response, Error> {
        privacy::check(&prompt)?;

        if self.failures.stopped {
            return Ok(Response::unavailable(Status::NotSent));
        }
        if !self.budget.reserve() {
            return Ok(Response::unavailable(Status::BudgetSkipped));
        }
        if !self.wait_for_provider(control) {
            return Ok(Response::unavailable(Status::Cancelled));
        }
        let mut context = self.room(prompt);
        let before = self.local_weights();
        // The server takes up to two seconds for that, and a stop can come
        // meanwhile. The question itself was not sent yet.
        if control.stopped() {
            return Ok(Response::unavailable(Status::Cancelled));
        }
        let mut start = Instant::now();
        let mut failures = Vec::new();
        let mut patience = Patience::default();
        loop {
            let (mut output, retry, delay, linked) =
                receive(self.model, self.request(prompt, context));
            if let Some(more) = self.more_room(prompt, context, &output) {
                // A refusal produced nothing. A truncated answer still belongs
                // in the snapshot if a stop prevents the next request.
                let written = !failed(output.status);
                if control.stopped() {
                    if !written {
                        return Ok(Response::unavailable(Status::Cancelled));
                    }
                } else if !written || self.budget.reserve() {
                    if written {
                        self.failures.observe(&output, false);
                    }
                    context = Some(more);
                    continue;
                }
            }
            let limited = output.status == Status::RateLimited;
            if limited && let Some(wait) = patience.next(delay) {
                control.waits(wait);
                self.resume_at = Instant::now().checked_add(wait);
                if self.wait_for_provider(control) {
                    // An answer took as long as the request that brought it.
                    start = Instant::now();
                    continue;
                }
            }
            if privacy::check(&output).is_err()
                || self
                    .temporary
                    .is_some_and(|key| key.check(&output).is_err())
            {
                output = Response::unavailable(Status::CredentialBlocked);
            }
            // A computer can lack the memory for a long question and still answer
            // the short ones, so only an answer makes a larger context stay.
            let raised = context > self.context;
            self.failures.observe(&output, raised);
            if raised && !failed(output.status) {
                self.context = context;
            }
            if limited {
                // The next question would meet the same limit.
                self.failures.stopped = true;
            } else if let Some(wait) = delay {
                // A server cannot force an unbounded sleep. Stop this capture
                // instead of dispatching another prompt before its deadline.
                if wait > Duration::from_secs(u64::from(self.model.timeout_seconds.min(30))) {
                    self.failures.stopped = true;
                } else {
                    self.resume_at = Instant::now().checked_add(wait);
                }
            }
            let elapsed = start.elapsed().as_millis() as u64;
            if output.usage.charge.is_none()
                && let Some(id) = &output.request_id
            {
                output.usage.charge = self.generation_charge(id, linked);
            }
            self.budget.reconcile(&output);
            if retry
                && !self.failures.stopped
                && failures.len() < usize::from(asking::retries(self.model))
                && self.budget.reserve()
            {
                let pause = Duration::from_millis(500 << failures.len());
                let ready = Instant::now() + pause;
                self.resume_at = Some(self.resume_at.map_or(ready, |t| t.max(ready)));
                if self.wait_for_provider(control) {
                    failures.push(output.status);
                    continue;
                }
            }
            output.prior_failures = failures;
            output.latency_ms = Some(elapsed);
            if output.status == Status::Complete
                && let Some(first) = before
                && Some(&first) == self.local_weights().as_ref()
            {
                output.local_digest = Some(first.digest);
                output.quantization = first.quantization;
            }
            return Ok(output);
        }
    }
}

/// The context that a question and its answer need. Ollama does not count the
/// tokens of a text beforehand, so this is an estimate, a tenth on the safe
/// side.
fn context_for(model: &Model, prompt: &str) -> u64 {
    let system = model.system_prompt.as_deref().unwrap_or_default();
    (tokens(system) + tokens(prompt)) * 11 / 10 + room_for_answer(model)
}

/// The answer, and some room for the marks between the messages.
fn room_for_answer(model: &Model) -> u64 {
    u64::from(model.max_output_tokens.unwrap_or_default()) + 256
}

/// A model in one of the lists of Ollama.
fn listed<'v>(models: &'v Value, requested: &str) -> Option<&'v Value> {
    let latest = format!("{requested}:latest");
    let mut rows = models["models"].as_array()?.iter();
    rows.find(|row| row["name"] == requested || row["name"] == latest)
}

/// What Ollama says about the files behind the name of a model. A name can get
/// other files later.
#[derive(PartialEq, Debug)]
struct Weights {
    digest: String,
    quantization: Option<String>,
}

fn find_weights(tags: &Value, requested: &str) -> Option<Weights> {
    let model = listed(tags, requested)?;
    let id = model["digest"]
        .as_str()?
        .strip_prefix("sha256:")
        .unwrap_or(model["digest"].as_str()?);
    // Ollama says "unknown" for a kind that it has no name for.
    let level = model["details"]["quantization_level"].as_str();
    let level = level.filter(|level| is_quantization(level) && *level != "unknown");
    (id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit())).then(|| Weights {
        digest: format!("sha256:{id}"),
        quantization: level.map(str::to_owned),
    })
}

/// How the finish reasons of a request with a refused key read.
pub(crate) const KEY_REFUSED: [&str; 3] = ["HTTP 401", "HTTP 403", "HTTP 400 API_KEY_INVALID"];

/// The finish reason of a question that does not fit in the context.
pub(crate) const TOO_LONG: &str = "HTTP 400 context_length_exceeded";

/// The finish reason of Anthropic for an answer that filled the context.
pub(crate) const CONTEXT_FULL: &str = "model_context_window_exceeded";

/// Whether an error says that the question is too long. There is no common
/// code for it, so this looks for the words that providers and local servers
/// use. Nothing of the text is kept.
fn names_a_long_question(body: &[u8]) -> bool {
    let Ok(body) = serde_json::from_slice::<Value>(body) else {
        return false;
    };
    let why = &body["error"];
    [
        why,
        &why["code"],
        &why["type"],
        &why["message"],
        // What the provider behind OpenRouter said.
        &why["metadata"]["raw"],
        &body["message"],
    ]
    .iter()
    .filter_map(|part| part.as_str())
    .map(|part| part.to_lowercase().replace('_', " "))
    // Some name the context where only the output token cap is too large.
    .filter(|part| !part.contains("max tokens` must be"))
    .any(|part| {
        [
            "context length",
            "context limit",
            "context size",
            "context window",
            "prompt is too long",
            "maximum number of tokens allowed",
        ]
        .iter()
        .any(|words| part.contains(words))
    })
}

/// Google answers a wrong key with HTTP 400 and a fixed reason code.
pub(crate) fn names_a_wrong_key(body: &[u8]) -> bool {
    serde_json::from_slice::<Value>(body).is_ok_and(|v| {
        v["error"]["details"]
            .as_array()
            .is_some_and(|all| all.iter().any(|d| d["reason"] == "API_KEY_INVALID"))
    })
}

/// Whether an answer ended before the output token cap, so only because the
/// context was full. A local server gives the same reason for both.
pub(crate) fn ended_below_the_cap(model: &Model, cut: &Response) -> bool {
    let below = |n: u64| model.max_output_tokens.is_none_or(|cap| n < cap.into());
    cut.usage.output.is_some_and(below)
}

fn failed(status: Status) -> bool {
    matches!(
        status,
        Status::TransportError | Status::ProviderError | Status::Timeout | Status::RateLimited
    )
}

/// How long a question has waited for a provider that limits requests.
#[derive(Default)]
struct Patience {
    refusals: usize,
    waited: Duration,
}

impl Patience {
    /// How long to wait after one more refusal, or nothing when that is no use.
    /// `named` is the time that the provider named.
    fn next(&mut self, named: Option<Duration>) -> Option<Duration> {
        let own = |n: usize| Duration::from_secs(PAUSES[n.min(PAUSES.len() - 1)]);
        let wait = match (named, self.refusals) {
            (None, n) => own(n),
            (Some(time), 0) => time.max(Duration::from_secs(1)),
            // The time that it named was too short.
            (Some(time), n) => time.max(own(n - 1)),
        };
        let waited = self.waited.checked_add(wait);
        self.waited = waited.filter(|time| *time <= PATIENCE)?;
        self.refusals += 1;
        Some(wait)
    }
}

/// Count actual attempts, including retries, across adjacent prompts.
#[derive(Default)]
struct FailureLimit {
    last: Option<(Status, Option<String>)>,
    consecutive: u8,
    answered: bool,
    stopped: bool,
}

impl FailureLimit {
    /// `raised` says that the request asked for more context than those before.
    fn observe(&mut self, response: &Response, raised: bool) {
        if response.status == Status::CredentialBlocked
            || response.status == Status::ProviderError
                && response
                    .finish_reason
                    .as_deref()
                    .is_some_and(|reason| KEY_REFUSED.contains(&reason))
        {
            self.stopped = true;
            return;
        }
        if !failed(response.status) {
            self.last = None;
            self.consecutive = 0;
            self.answered = true;
            return;
        }
        // The next question can be a short one.
        let reason = response.finish_reason.as_deref().unwrap_or_default();
        if self.answered && (reason == TOO_LONG || raised && reason.starts_with("HTTP 5")) {
            return;
        }
        let failure = (response.status, response.finish_reason.clone());
        if self.last.as_ref() != Some(&failure) {
            self.last = Some(failure);
            self.consecutive = 0;
        }
        self.consecutive += 1;
        self.stopped = self.consecutive >= 3;
    }
}

fn http_date(value: &str) -> Option<time::OffsetDateTime> {
    let format = &time::format_description::well_known::Rfc2822;
    time::OffsetDateTime::parse(value.trim(), format).ok()
}

fn retry_after(value: &str, now: time::OffsetDateTime) -> Option<Duration> {
    let value = value.trim();
    if !value.is_empty() && value.bytes().all(|c| c.is_ascii_digit()) {
        return Some(Duration::from_secs(value.parse().unwrap_or(u64::MAX)));
    }
    Some(until(http_date(value)?, now))
}

fn until(at: time::OffsetDateTime, now: time::OffsetDateTime) -> Duration {
    (at - now).try_into().unwrap_or(Duration::ZERO)
}

/// When the free models of OpenRouter take requests again. It names the moment
/// in milliseconds of Unix time, and no `Retry-After` beside it.
fn router_reset(value: &str, now: time::OffsetDateTime) -> Option<Duration> {
    let moment = value.trim().parse::<i64>().ok()?;
    let at = time::OffsetDateTime::from_unix_timestamp(moment / 1000).ok()?;
    // Seconds would be a moment in January 1970, which says nothing.
    (moment > 1_000_000_000_000).then(|| until(at + Duration::from_secs(1), now))
}

/// The time that Google names in the body of a refusal, such as `34.07s`.
fn google_delay(refusal: &Value) -> Option<Duration> {
    let mut details = refusal["details"].as_array()?.iter();
    let named = details.find_map(|detail| detail["retryDelay"].as_str())?;
    let seconds = named.strip_suffix('s')?.parse().ok()?;
    Duration::try_from_secs_f64(seconds).ok()
}

/// Whether a refusal comes from a quota or an amount of money that is used up.
/// Providers send the same HTTP 429 for it, some with a time of a second.
fn used_up(refusal: &Value) -> bool {
    let codes = [
        &refusal["type"],
        &refusal["code"],
        &refusal["details"]["error_code"],
        // What the provider behind OpenRouter said.
        &refusal["metadata"]["provider_code"],
        &refusal["metadata"]["provider_error_code"],
    ];
    let mut codes = codes.iter().filter_map(|code| code.as_str());
    let words = [
        "insufficient_quota",
        "credit_balance",
        "spend_limit",
        "usage_limit",
    ];
    let of_a_day = |violation: &Value| {
        let id = violation["quotaId"].as_str();
        id.is_some_and(|id| id.contains("PerDay"))
    };
    let mut google = refusal["details"].as_array().into_iter().flatten();
    codes.any(|code| words.iter().any(|word| code.contains(word)))
        || google.any(|detail| {
            let violations = detail["violations"].as_array();
            violations.is_some_and(|all| all.iter().any(of_a_day))
        })
}

fn receive(
    model: &Model,
    request: RequestBuilder,
) -> (Response, bool, Option<Duration>, Option<bool>) {
    let resp = match request.send() {
        Ok(resp) => resp,
        Err(e) => {
            return (
                Response::unavailable(if e.is_timeout() {
                    Status::Timeout
                } else {
                    Status::TransportError
                }),
                true,
                None,
                None,
            );
        }
    };
    let status = resp.status();
    if !status.is_success() {
        let code = match status.as_u16() {
            429 => Status::RateLimited,
            408 | 504 => Status::Timeout,
            _ => Status::ProviderError,
        };
        let mut failure = Response::unavailable(code);
        failure.finish_reason = Some(format!("HTTP {}", status.as_u16()));
        let header = |name| resp.headers().get(name).and_then(|v| v.to_str().ok());
        // The clock of this computer can be wrong.
        let now = header(reqwest::header::DATE).and_then(http_date);
        let now = now.unwrap_or_else(time::OffsetDateTime::now_utc);
        let named = header(reqwest::header::RETRY_AFTER);
        let mut delay = named.and_then(|v| retry_after(v, now));
        if code == Status::RateLimited && model.provider == Provider::Openrouter {
            let reset = header(HeaderName::from_static("x-ratelimit-reset"));
            delay = delay.or_else(|| router_reset(reset?, now));
        }
        if matches!(status.as_u16(), 400 | 429) {
            let mut body = Vec::new();
            // Without a readable body the number has to do.
            let _ = resp.take(64 * 1024).read_to_end(&mut body);
            if code == Status::RateLimited {
                let body = serde_json::from_slice::<Value>(&body).unwrap_or_default();
                let refusal = &body["error"];
                delay = if used_up(refusal) {
                    Some(Duration::MAX)
                } else {
                    delay.or_else(|| google_delay(refusal))
                };
            } else if model.provider == Provider::Gemini && names_a_wrong_key(&body) {
                failure.finish_reason = Some("HTTP 400 API_KEY_INVALID".into());
            } else if names_a_long_question(&body) {
                failure.finish_reason = Some(TOO_LONG.into());
            }
        }
        return (
            failure,
            status.is_server_error() || status.as_u16() == 408,
            delay,
            None,
        );
    }
    let mut bytes = Vec::new();
    if let Err(e) = resp.take(MAX_HTTP + 1).read_to_end(&mut bytes) {
        // The deadline also covers an answer that stops halfway.
        let late = e.kind() == std::io::ErrorKind::TimedOut
            || e.get_ref()
                .and_then(|e| e.downcast_ref::<reqwest::Error>())
                .is_some_and(reqwest::Error::is_timeout);
        let status = if late {
            Status::Timeout
        } else {
            Status::TransportError
        };
        return (Response::unavailable(status), true, None, None);
    }
    let invalid = || Response::unavailable(Status::InvalidResponse);
    if bytes.len() as u64 > MAX_HTTP {
        return (invalid(), false, None, None);
    }
    let Some(value) = serde_json::from_slice::<Value>(&bytes).ok() else {
        return (invalid(), false, None, None);
    };
    let mut result = parse_response(model, &value);
    let mut linked = None;
    if model.provider == Provider::Openrouter {
        result.usage.charge = from_usage(&bytes);
        linked = value["usage"]["is_byok"].as_bool();
    }
    if result.validate(model).is_err() {
        return (invalid(), false, None, None);
    }
    (result, false, None, linked)
}

pub(crate) fn endpoint(model: &Model) -> Result<String, Error> {
    let origin = model.endpoint.as_deref();
    Ok(match model.provider {
        Provider::Openai => "https://api.openai.com/v1/chat/completions".into(),
        Provider::Openrouter => "https://openrouter.ai/api/v1/chat/completions".into(),
        Provider::Anthropic => "https://api.anthropic.com/v1/messages".into(),
        Provider::Gemini => {
            if !model
                .requested
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
                || model.requested.starts_with('.')
            {
                return Err(Error::InvalidModel);
            }
            format!(
                "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent",
                model.requested
            )
        }
        Provider::Ollama => format!("{}/api/chat", origin.unwrap_or("http://127.0.0.1:11434")),
        Provider::Compatible => format!(
            "{}/v1/chat/completions",
            origin.unwrap_or("http://127.0.0.1:8080")
        ),
        _ => return Err(Error::InvalidModel),
    })
}

fn sampling(options: &mut Value, model: &Model, top_p: &str) {
    if let Some(n) = model.temperature {
        options["temperature"] = json!(n);
    }
    if let Some(n) = model.top_p {
        options[top_p] = json!(n);
    }
}

/// The only reasoning effort that a record takes for Ollama and Anthropic is
/// `none`, so there its presence is enough.
fn request_body(m: &Model, prompt: &str, context: Option<u64>) -> Value {
    let mut messages = vec![];
    if let Some(text) = &m.system_prompt {
        messages.push(json!({"role":"system","content":text}));
    }
    messages.push(json!({"role":"user","content":prompt}));
    let mut data = json!({"model":m.requested,"messages":messages});
    match m.provider {
        Provider::Ollama => {
            data["stream"] = json!(false);
            // A question that does not fit is refused, and not shortened.
            data["truncate"] = json!(false);
            data["shift"] = json!(false);
            if m.reasoning_effort.is_some() {
                data["think"] = json!(false);
            }
            data["options"] = json!({"num_predict":m.max_output_tokens});
            if let Some(context) = context {
                data["options"]["num_ctx"] = json!(context);
            }
            sampling(&mut data["options"], m, "top_p");
        }
        Provider::Anthropic => {
            data["messages"] = json!([{"role":"user","content":prompt}]);
            if let Some(system) = &m.system_prompt {
                data["system"] = json!(system);
            }
            data["max_tokens"] = json!(m.max_output_tokens);
            if m.reasoning_effort.is_some() {
                data["thinking"] = json!({"type":"disabled"});
            }
            sampling(&mut data, m, "top_p");
        }
        Provider::Gemini => {
            data = json!({"contents":[{"role":"user","parts":[{"text":prompt}]}],"generationConfig":{"maxOutputTokens":m.max_output_tokens}});
            if let Some(system) = &m.system_prompt {
                data["systemInstruction"] = json!({"parts":[{"text":system}]});
            }
            sampling(&mut data["generationConfig"], m, "topP");
        }
        _ => {
            data[if m.provider == Provider::Openai {
                "max_completion_tokens"
            } else {
                "max_tokens"
            }] = json!(m.max_output_tokens);
            if let Some(effort) = &m.reasoning_effort {
                if m.provider == Provider::Openrouter {
                    data["reasoning"] = json!({"effort":effort});
                } else {
                    data["reasoning_effort"] = json!(effort);
                }
            }
            sampling(&mut data, m, "top_p");
        }
    }
    data
}

fn text_blocks(v: &Value) -> Option<String> {
    let mut output = None;
    for block in v.as_array()? {
        if block["thought"] == true || block["type"] == "thinking" {
            continue;
        }
        if let Some(text) = block["text"].as_str() {
            output.get_or_insert_with(String::new).push_str(text);
        }
    }
    output
}

/// Gemini leaves the count of its thoughts out, and without thoughts that is a
/// zero. The total holds them, so it shows whether the count is only missing.
fn no_thoughts(usage: &Value) -> Option<u64> {
    let count = |name| usage[name].as_u64();
    let answer = count("candidatesTokenCount")?;
    let tools = count("toolUsePromptTokenCount").unwrap_or_default();
    let known = count("promptTokenCount")?
        .checked_add(answer)?
        .checked_add(tools)?;
    (count("totalTokenCount") == Some(known)).then_some(0)
}

fn parse_response(model: &Model, v: &Value) -> Response {
    let mut usage = Usage::default();
    let mut returned = v["model"].as_str();
    let mut version = v["model_version"].as_str();
    let (answer, reason) = match model.provider {
        Provider::Ollama => {
            usage.input = v["prompt_eval_count"].as_u64();
            usage.output = v["eval_count"].as_u64();
            (
                v["message"]["content"].as_str().map(str::to_owned),
                v["done_reason"]
                    .as_str()
                    .or_else(|| (v["done"] == true).then_some("stop")),
            )
        }
        Provider::Anthropic => {
            usage.input = v["usage"]["input_tokens"].as_u64();
            usage.output = v["usage"]["output_tokens"].as_u64();
            usage.reasoning = v["usage"]["output_tokens_details"]["thinking_tokens"].as_u64();
            (text_blocks(&v["content"]), v["stop_reason"].as_str())
        }
        Provider::Gemini => {
            let u = &v["usageMetadata"];
            usage.input = u["promptTokenCount"].as_u64();
            usage.reasoning = u["thoughtsTokenCount"].as_u64().or_else(|| no_thoughts(u));
            usage.output = u["candidatesTokenCount"]
                .as_u64()
                .and_then(|n| n.checked_add(usage.reasoning.unwrap_or_default()));
            version = v["modelVersion"].as_str();
            returned = version;
            let c = &v["candidates"][0];
            (
                text_blocks(&c["content"]["parts"]),
                c["finishReason"]
                    .as_str()
                    .or_else(|| v["promptFeedback"]["blockReason"].as_str()),
            )
        }
        _ => {
            let u = &v["usage"];
            usage.input = u["prompt_tokens"].as_u64();
            usage.output = u["completion_tokens"].as_u64();
            usage.reasoning = u["completion_tokens_details"]["reasoning_tokens"].as_u64();
            let c = &v["choices"][0];
            let refusal = c["message"]["refusal"].as_str();
            // Some servers write an empty text where nothing was refused.
            if let Some(refusal) = refusal.filter(|text| !text.trim().is_empty()) {
                (Some(refusal.into()), Some("refusal"))
            } else {
                (
                    c["message"]["content"].as_str().map(str::to_owned),
                    c["finish_reason"].as_str(),
                )
            }
        }
    };
    let status = match reason {
        Some("length" | "max_tokens" | "MAX_TOKENS" | CONTEXT_FULL) => Status::Truncated,
        Some(
            "refusal" | "content_filter" | "SAFETY" | "BLOCKLIST" | "PROHIBITED_CONTENT"
            | "RECITATION" | "SPII",
        ) => Status::Refused,
        Some("stop" | "STOP" | "end_turn" | "stop_sequence") if answer.is_some() => {
            Status::Complete
        }
        Some("eos" | "eos_token") if model.provider.local() && answer.is_some() => Status::Complete,
        _ if model.provider.local() && answer.is_some() => Status::UnknownFinish,
        _ => Status::InvalidResponse,
    };

    // Oversized content is discarded, but retain identity and billing evidence.
    let (answer, status) = if answer.as_ref().is_some_and(|s| s.len() > MAX_RESPONSE) {
        (None, Status::InvalidResponse)
    } else {
        (answer, status)
    };
    // One name that is too long for a record costs neither the answer nor what
    // is known about its price.
    let short = |name: Option<&str>| {
        name.filter(|name| name.len() <= MAX_IDENTITY)
            .map(str::to_owned)
    };
    Response {
        status,
        raw: answer,
        request_id: short(
            v[if model.provider == Provider::Gemini {
                "responseId"
            } else {
                "id"
            }]
            .as_str(),
        ),
        returned_model: short(returned),
        model_version: short(version),
        system_fingerprint: short(v["system_fingerprint"].as_str()),
        serving_provider: short(v["provider"].as_str()),
        local_digest: None,
        quantization: None,
        finish_reason: short(reason),
        usage,
        latency_ms: None,
        prior_failures: vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn temporary_keys_require_consent_and_only_enter_sensitive_headers() {
        for (provider, header) in [
            (Provider::Anthropic, "x-api-key"),
            (Provider::Gemini, "x-goog-api-key"),
            (Provider::Openai, "authorization"),
            (Provider::Openrouter, "authorization"),
        ] {
            let model = Model::new(provider, "synthetic".into());
            let token = "transient-offline-placeholder";
            let key = privacy::SessionKey::new(provider, token).unwrap();
            assert!(matches!(
                ClientSession::with_key(&model, false, Some(&key)),
                Err(Error::Consent)
            ));
            let client = ClientSession::with_key(&model, true, Some(&key)).unwrap();
            let req = client.request("offline", None).build().unwrap();
            assert!(req.headers()[header].is_sensitive());
            assert!(req.headers()[header].to_str().unwrap().ends_with(token));
            assert!(!format!("{req:?}").contains(token));
            assert!(
                !std::str::from_utf8(req.body().unwrap().as_bytes().unwrap())
                    .unwrap()
                    .contains(token)
            );
        }
    }

    #[test]
    fn a_wrong_key_at_google_ends_the_run_and_says_so() {
        for (code, reason, stopped) in [
            ("API_KEY_INVALID", "HTTP 400 API_KEY_INVALID", true),
            ("BAD_TEMPERATURE", "HTTP 400", false),
        ] {
            let body = json!({"error":{"code":400,"message":"detail","details":[{"reason":code}]}});
            let replies = vec![("400 Bad Request", body.to_string())];
            let (origin, worker) = crate::model_list::tests::serve(replies);
            let model = Model::new(Provider::Gemini, "synthetic".into());
            let client = client(true, Duration::from_secs(5)).unwrap();
            let (response, again, ..) = receive(&model, client.post(origin));
            worker.join().unwrap();
            assert_eq!(response.status, Status::ProviderError);
            assert_eq!(response.finish_reason.as_deref(), Some(reason));
            assert!(!again && response.validate(&model).is_ok());
            let mut limit = FailureLimit::default();
            limit.observe(&response, false);
            assert_eq!(limit.stopped, stopped);
        }
    }

    #[test]
    fn server_backoff_handles_http_date_seconds_and_overflow() {
        let now = time::OffsetDateTime::UNIX_EPOCH;
        assert_eq!(retry_after("123", now), Some(Duration::from_secs(123)));
        assert_eq!(
            retry_after("Thu, 01 Jan 1970 00:01:00 GMT", now),
            Some(Duration::from_secs(60))
        );
        assert_eq!(retry_after("-3", now), None);
        assert!(retry_after("18446744073709551616", now).unwrap() > Duration::from_secs(30));
    }

    #[test]
    fn a_question_waits_five_minutes_at_most() {
        let waits = |named: Option<u64>| {
            let mut patience = Patience::default();
            let mut next = || patience.next(named.map(Duration::from_secs));
            Vec::from_iter(std::iter::from_fn(|| next().map(|wait| wait.as_secs())))
        };
        assert_eq!(waits(None), [5, 10, 20, 40, 60, 60, 60]);
        // A named time counts, and one that was too short only once.
        assert_eq!(waits(Some(0)), [1, 5, 10, 20, 40, 60, 60, 60]);
        assert_eq!(waits(Some(30)), [30, 30, 30, 30, 40, 60, 60]);
        assert_eq!(waits(Some(300)), [300]);
        for long in [301, 86_400, u64::MAX] {
            assert!(waits(Some(long)).is_empty());
        }
    }

    #[test]
    fn a_limit_says_how_long_it_lasts_in_the_way_of_its_provider() {
        let date = "Date: Wed, 30 Dec 2026 13:25:32 GMT";
        let reset = format!("{date}\r\nX-RateLimit-Reset: 1798637160000");
        let google = |quota: &str, delay: &str| {
            json!({"error":{"code":429,"status":"RESOURCE_EXHAUSTED","details":[
                {"violations":[{"quotaId":format!("GenerateRequests{quota}PerModel-FreeTier")}]},
                {"retryDelay":delay}]}})
        };
        let code = |code: &str| json!({"error":{"type":"requests","code":code}});
        let endless = Some(Duration::MAX);
        let seconds = |n| Some(Duration::from_secs(n));
        for (provider, headers, body, expected) in [
            (Provider::Compatible, "", Value::Null, None),
            (
                Provider::Compatible,
                "Retry-After: 7",
                Value::Null,
                seconds(7),
            ),
            // The clock of the provider counts, not the one of this computer.
            (Provider::Openrouter, &*reset, code("429"), seconds(29)),
            (
                Provider::Openrouter,
                &format!("{reset}\r\nRetry-After: 1"),
                code("429"),
                seconds(1),
            ),
            (
                Provider::Openrouter,
                "X-RateLimit-Reset: 60",
                Value::Null,
                None,
            ),
            // Only OpenRouter names the moment in this way.
            (Provider::Openai, &*reset, code("rate_limit_exceeded"), None),
            (
                Provider::Gemini,
                "",
                google("PerMinute", "34.5s"),
                Some(Duration::from_millis(34_500)),
            ),
            (Provider::Gemini, "", google("PerMinute", "soon"), None),
            // Google names a second here too.
            (Provider::Gemini, "", google("PerDay", "1s"), endless),
            (
                Provider::Openai,
                "Retry-After: 1",
                json!({"error":{"type":"insufficient_quota"}}),
                endless,
            ),
            (
                Provider::Openai,
                "",
                code("project_spend_limit_exceeded"),
                endless,
            ),
            (
                Provider::Anthropic,
                "",
                json!({"error":{"type":"rate_limit_error",
                "details":{"error_code":"enforced_spend_limit_reached"}}}),
                endless,
            ),
            (
                Provider::Anthropic,
                "Retry-After: 12",
                json!({"error":{"type":"rate_limit_error",
                "details":{"error_code":"ramp_limit_exceeded"}}}),
                seconds(12),
            ),
        ] {
            let status = format!("429 Too Many Requests\r\n{headers}");
            let replies = vec![(status.trim_end(), body.to_string())];
            let (origin, worker) = crate::model_list::tests::serve(replies);
            let model = Model::new(provider, "synthetic".into());
            let client = client(true, Duration::from_secs(5)).unwrap();
            let (response, again, delay, _) = receive(&model, client.post(origin));
            worker.join().unwrap();
            assert_eq!(response.status, Status::RateLimited);
            assert_eq!(response.finish_reason.as_deref(), Some("HTTP 429"));
            assert_eq!(delay, expected, "{provider:?} {headers} {body}");
            assert!(!again);
        }
    }

    #[test]
    fn local_eos_is_complete_but_unknown_finish_retains_ungraded_evidence() {
        let model = Model::new(Provider::Compatible, "local".into());
        for (finish, expected) in [
            (json!("eos"), Status::Complete),
            (json!(null), Status::UnknownFinish),
            (json!("nonstandard"), Status::UnknownFinish),
        ] {
            let r = parse_response(
                &model,
                &json!({"choices":[{"message":{"content":"fragment"},"finish_reason":finish}]}),
            );
            assert_eq!(r.raw.as_deref(), Some("fragment"));
            assert_eq!(r.status, expected);
        }
    }

    #[test]
    fn an_empty_refusal_hides_no_answer() {
        for provider in [Provider::Compatible, Provider::Openai, Provider::Openrouter] {
            let model = Model::new(provider, "request".into());
            let told = |refusal: Value| {
                let reply = json!({"choices":[{"message":{"content":"42","refusal":refusal},
                    "finish_reason":"stop"}]});
                let response = parse_response(&model, &reply);
                (response.status, response.raw, response.finish_reason)
            };
            let answered = (Status::Complete, Some("42".into()), Some("stop".into()));
            for nothing in [json!(null), json!(""), json!(" \n")] {
                assert_eq!(told(nothing), answered);
            }
            let reason = "I cannot help with that.";
            let refused = (Status::Refused, Some(reason.into()), Some("refusal".into()));
            assert_eq!(told(json!(reason)), refused);
        }
    }

    #[test]
    fn a_generation_lookup_preserves_linked_billing_from_the_reply() {
        let mut model = Model::new(Provider::Openrouter, "synthetic".into());
        model.stop_at_usd = Some("1".parse().unwrap());
        for (usage, generation) in [(true, None), (true, Some(false)), (false, Some(true))] {
            let reply = json!({"id":"g1", "usage":{"is_byok":usage},
                "choices":[{"message":{"content":"1"},"finish_reason":"stop"}]});
            let (origin, worker) =
                crate::model_list::tests::serve(vec![("200 OK", reply.to_string())]);
            let client = client(true, Duration::from_secs(5)).unwrap();
            let (mut output, _, _, linked) = receive(&model, client.post(origin));
            worker.join().unwrap();
            assert!(output.usage.charge.is_none());
            let lookup = json!({"data":{"id":"g1","total_cost":0.1,"is_byok":generation}});
            output.usage.charge = from_generation(
                lookup.to_string().as_bytes(),
                output.request_id.as_deref().unwrap(),
                linked,
            );
            let mut budget = Budget::new(&model);
            assert!(budget.reserve());
            budget.reconcile(&output);
            assert!(!budget.reserve());
            assert_eq!(output.usage.charge.unwrap().upstream_byok, Some(true));
        }
    }

    #[test]
    fn a_name_that_is_too_long_costs_neither_the_answer_nor_its_price() {
        let long = "x".repeat(MAX_IDENTITY + 1);
        let model = Model::new(Provider::Openrouter, "request".into());
        let reply = |field: &str| {
            let mut reply = json!({"id":"gen-1","model":"a/b","system_fingerprint":"fp",
                "provider":"Host","choices":[{"message":{"content":"42"},"finish_reason":"stop"}],
                "usage":{"prompt_tokens":10,"completion_tokens":2,"cost":0.25,"is_byok":false}});
            reply[field] = json!(long);
            reply.to_string()
        };
        for field in ["id", "model", "system_fingerprint", "provider"] {
            let (origin, worker) = crate::model_list::tests::serve(vec![("200 OK", reply(field))]);
            let client = client(true, Duration::from_secs(5)).unwrap();
            let (response, ..) = receive(&model, client.post(origin));
            worker.join().unwrap();
            assert_eq!(response.status, Status::Complete, "{field}");
            assert_eq!(response.raw.as_deref(), Some("42"));
            assert_eq!(response.usage.input, Some(10));
            assert!(response.usage.charge.is_some(), "{field}");
            let kept = [
                &response.request_id,
                &response.returned_model,
                &response.system_fingerprint,
                &response.serving_provider,
            ];
            assert_eq!(kept.iter().filter(|name| name.is_none()).count(), 1);
        }
    }

    #[test]
    fn a_stop_while_the_server_names_its_models_sends_no_question() {
        let nothing = ("200 OK", r#"{"models":[]}"#.to_owned());
        let (origin, worker) = crate::model_list::tests::serve(vec![nothing.clone(), nothing]);
        let mut model = Model::new(Provider::Ollama, "local".into());
        model.endpoint = Some(origin);
        let mut session = ClientSession::with_key(&model, false, None).unwrap();
        // The stop comes after the look that precedes each question.
        let looks = std::cell::Cell::new(0);
        let stopped = || looks.replace(looks.get() + 1) > 0;
        let response = session.complete("Question", &stopped).unwrap();
        assert_eq!(response, Response::unavailable(Status::Cancelled));
        let asked = worker.join().unwrap();
        assert!(asked[0].to_lowercase().starts_with("get /api/ps"));
        assert!(asked[1].to_lowercase().starts_with("get /api/tags"));
    }

    /// The status and the finish reason of an answer.
    type Ended = (Status, Option<String>);

    /// What a stand-in for Ollama has of one model.
    #[derive(Clone, Copy)]
    struct Loaded {
        context: Option<u64>,
        /// The context that the model was made for.
        trained: u64,
        /// The most that the computer has the memory for.
        memory: u64,
        /// The tokens that each answer needs.
        answer: u64,
        /// Whether the model stays loaded after its answer.
        stays: bool,
    }

    const FREE: Loaded = Loaded {
        context: None,
        trained: 131_072,
        memory: u64::MAX,
        answer: 1,
        stays: true,
    };

    /// Ask a stand-in for Ollama these questions. Each letter of a prompt is a
    /// token there. Returns the context of each question that was sent, and the
    /// status and the finish reason of each answer.
    fn ollama(
        model: &mut Model,
        mut loaded: Loaded,
        prompts: &[&str],
    ) -> (Vec<Option<u64>>, Vec<Ended>) {
        let socket = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let origin = format!("http://{}", socket.local_addr().unwrap());
        let worker = std::thread::spawn(move || {
            let mut contexts = Vec::new();
            loop {
                let (stream, _) = socket.accept().unwrap();
                let (head, body) = crate::model_list::tests::request(&stream);
                let body: Value = serde_json::from_slice(&body).unwrap_or_default();
                let mut status = "200 OK";
                let reply = match head.split(' ').nth(1).unwrap() {
                    "/api/ps" => json!({"models": Vec::from_iter(loaded.context.map(
                        |n| json!({"name":"local:latest","context_length":n})))}),
                    "/api/tags" => json!({"models":[]}),
                    "/api/chat" => {
                        assert_eq!(body["truncate"], false);
                        assert_eq!(body["shift"], false);
                        let asked = body["options"].get("num_ctx").and_then(Value::as_u64);
                        contexts.push(asked);
                        let context = asked.unwrap_or(4096).min(loaded.trained);
                        let prompt = body["messages"][0]["content"].as_str().unwrap();
                        if context > loaded.memory {
                            status = "500 Internal Server Error";
                            loaded.context = None;
                            json!({"error":"model requires more system memory"})
                        } else {
                            loaded.context = loaded.stays.then_some(context);
                            let tokens = prompt.bytes().filter(|b| *b != b' ').count() as u64;
                            if tokens >= context {
                                status = "400 Bad Request";
                                json!({"error":"the prompt is longer than the context length"})
                            } else {
                                let most = body["options"]["num_predict"].as_u64().unwrap();
                                let written = loaded.answer.min(most).min(context - tokens);
                                let why = if written < loaded.answer { "length" } else { "stop" };
                                json!({"model":"local","message":{"content":"1"},"done":true,
                                    "done_reason":why,"prompt_eval_count":tokens,"eval_count":written})
                            }
                        }
                    }
                    _ => return contexts,
                }
                .to_string();
                write!(
                    &stream,
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}",
                    reply.len()
                )
                .unwrap();
            }
        });
        model.endpoint = Some(origin.clone());
        let mut session = ClientSession::with_key(model, false, None).unwrap();
        let answers = prompts.iter().map(|prompt| {
            let reply = session.complete(prompt, &|| false).unwrap();
            (reply.status, reply.finish_reason)
        });
        let answers = answers.collect();
        let end = client(true, Duration::from_secs(5)).unwrap();
        let _ = end.get(format!("{origin}/end")).send();
        (worker.join().unwrap(), answers)
    }

    /// The sizes of the questions below fit an answer of up to 512 tokens.
    fn short_answers() -> Model {
        let mut model = Model::new(Provider::Ollama, "local".into());
        model.max_output_tokens = Some(512);
        model
    }

    fn all_complete(answers: &[Ended]) -> bool {
        answers
            .iter()
            .all(|(status, _)| *status == Status::Complete)
    }

    #[test]
    fn ollama_gets_room_for_a_long_question_and_shortens_none() {
        let (long, longer) = ("1 ".repeat(4000), "1 ".repeat(12000));
        let prompts = ["Say 1.", &long, "Say 1.", &longer, &long];
        let run = |context: Option<u64>| {
            let mut model = short_answers();
            let (contexts, answers) = ollama(&mut model, Loaded { context, ..FREE }, &prompts);
            assert!(all_complete(&answers));
            contexts
        };
        // One change for each longer question, and none back.
        let steps = [None, Some(8192), Some(8192), Some(16384), Some(16384)];
        assert_eq!(run(None), steps);
        let steps = [4096, 8192, 8192, 16384, 16384].map(Some);
        assert_eq!(run(Some(4096)), steps);
        // A model that has enough is not loaded again with less, also not for
        // a short question.
        assert_eq!(run(Some(32768)), [Some(32768); 5]);
    }

    #[test]
    fn a_question_that_needs_more_than_expected_is_asked_with_more_room() {
        // A token for each letter is far more than what words take.
        let codes = "letters ".repeat(1500);
        let mut model = short_answers();
        let (contexts, answers) = ollama(&mut model, FREE, &[&codes, "Say 1.", &codes]);
        assert_eq!(contexts, [4096, 8192, 16384, 16384, 16384].map(Some));
        assert!(all_complete(&answers));

        // No more than the model was made for, and the next one is not tried.
        let small = Loaded {
            trained: 8192,
            ..FREE
        };
        let (contexts, answers) = ollama(&mut model, small, &["Say 1.", &codes, "Say 1.", &codes]);
        let steps = [
            None,
            Some(4096),
            Some(8192),
            Some(16384),
            Some(8192),
            Some(8192),
        ];
        assert_eq!(contexts, steps);
        assert_eq!(answers[1].1.as_deref(), Some(TOO_LONG));
        assert_eq!(answers[2].0, Status::Complete);
        assert_eq!(answers[3].1.as_deref(), Some(TOO_LONG));
    }

    #[test]
    fn an_answer_that_found_the_context_full_is_asked_for_again() {
        // It is expected to take 2,740 tokens with its answer, and takes 4,020.
        let long = "letters ".repeat(560);
        let room = |loaded: Loaded, requests: Option<u32>| {
            let mut model = short_answers();
            model.max_requests = requests;
            let (contexts, answers) = ollama(&mut model, loaded, &["Say 1.", &long]);
            (contexts, answers[1].0)
        };
        let needs = Loaded {
            answer: 300,
            ..FREE
        };
        let (contexts, status) = room(needs, None);
        assert_eq!(contexts, [None, Some(4096), Some(8192)]);
        assert_eq!(status, Status::Complete);
        // The answer that was cut has cost a request.
        assert_eq!(room(needs, Some(2)).1, Status::Truncated);
        assert_eq!(room(needs, Some(3)).1, Status::Complete);
        // The model takes no more, so it is not asked a third time.
        let small = Loaded {
            trained: 4096,
            ..needs
        };
        let (contexts, status) = room(small, None);
        assert_eq!(contexts, [None, Some(4096), Some(8192)]);
        assert_eq!(status, Status::Truncated);
        // At the output token cap, more context does not help.
        let talks = Loaded {
            context: Some(16384),
            answer: 9000,
            ..FREE
        };
        assert_eq!(room(talks, None), (vec![Some(16384); 2], Status::Truncated));
    }

    #[test]
    fn a_server_that_keeps_no_model_loaded_is_asked_with_more_room_too() {
        let codes = "letters ".repeat(1500);
        let unloads = Loaded {
            stays: false,
            ..FREE
        };
        let mut model = short_answers();
        let (contexts, answers) = ollama(&mut model, unloads, &[&codes, &codes]);
        assert_eq!(contexts, [4096, 8192, 16384, 16384].map(Some));
        assert!(all_complete(&answers));
        // It names no context, so the length of the question ends the tries.
        let small = Loaded {
            trained: 4096,
            ..unloads
        };
        let (contexts, answers) = ollama(&mut model, small, &[&codes]);
        assert_eq!(contexts, [4096, 8192, 16384].map(Some));
        assert_eq!(answers[0].1.as_deref(), Some(TOO_LONG));
    }

    #[test]
    fn a_stop_before_asking_for_more_room_keeps_a_truncated_answer() {
        let loaded = json!({"models":[{"name":"local:latest","context_length":4096}]});
        let cut = json!({"message":{"content":"partial"},"done_reason":"length",
            "prompt_eval_count":3920, "eval_count":176});
        let (origin, worker) = crate::model_list::tests::serve(vec![
            ("200 OK", loaded.to_string()),
            ("200 OK", r#"{"models":[]}"#.to_owned()),
            ("200 OK", cut.to_string()),
            ("200 OK", loaded.to_string()),
        ]);
        let mut model = short_answers();
        model.endpoint = Some(origin);
        let mut session = ClientSession::with_key(&model, false, None).unwrap();
        let looks = std::cell::Cell::new(0);
        let stopped = || looks.replace(looks.get() + 1) > 1;
        let response = session.complete(&"letters ".repeat(560), &stopped).unwrap();
        worker.join().unwrap();
        assert_eq!(response.status, Status::Truncated);
        assert_eq!(response.raw.as_deref(), Some("partial"));
        assert_eq!(response.usage.output, Some(176));
    }

    #[test]
    fn a_stop_after_a_refusal_does_not_call_the_question_too_long() {
        let loaded = json!({"models":[{"name":"local:latest","context_length":4096}]});
        let refusal = json!({"error":"the prompt is longer than the context length"});
        let (origin, worker) = crate::model_list::tests::serve(vec![
            ("200 OK", loaded.to_string()),
            ("200 OK", r#"{"models":[]}"#.to_owned()),
            ("400 Bad Request", refusal.to_string()),
            ("200 OK", loaded.to_string()),
        ]);
        let mut model = short_answers();
        model.endpoint = Some(origin);
        let mut session = ClientSession::with_key(&model, false, None).unwrap();
        let looks = std::cell::Cell::new(0);
        let stopped = || looks.replace(looks.get() + 1) > 1;
        let long = "letters ".repeat(1500);
        let response = session.complete(&long, &stopped).unwrap();
        assert_eq!(response, Response::unavailable(Status::Cancelled));
        worker.join().unwrap();
    }

    #[test]
    fn a_question_that_needs_too_much_memory_costs_no_other() {
        let long = "1 ".repeat(9000);
        let prompts = ["Say 1.", &long, &long, &long, &long, "Say 1."];
        let little = Loaded {
            memory: 8192,
            ..FREE
        };
        let mut model = short_answers();
        let (contexts, answers) = ollama(&mut model, little, &prompts);
        let steps = [4096, 12288, 12288, 12288, 12288, 4096].map(Some);
        assert_eq!(contexts[1..], steps[1..]);
        assert_eq!(answers[4].1.as_deref(), Some("HTTP 500"));
        assert_eq!(answers[5].0, Status::Complete);
        // Without any answer the fault can be another, so the run ends.
        let (_, answers) = ollama(&mut model, little, &prompts[1..]);
        assert_eq!(answers[3].0, Status::NotSent);
    }

    #[test]
    fn the_room_for_a_question_counts_its_answer_and_the_system_prompt() {
        let mut model = short_answers();
        let short = context_for(&model, "Say 1.");
        assert!(short < USUAL_CONTEXT);
        model.max_output_tokens = Some(8192);
        assert_eq!(context_for(&model, "Say 1."), short + 8192 - 512);
        model.system_prompt = Some("ñ".repeat(4000));
        assert!(context_for(&model, "Say 1.") > short + 8192 + 4000);
    }

    #[test]
    fn a_question_that_is_too_long_says_so_and_does_not_end_the_run() {
        let bodies = [
            json!({"error":{"message":"This model's maximum context length is 8192 tokens.",
                "type":"invalid_request_error","code":"context_length_exceeded"}}),
            json!({"type":"error","error":{"type":"invalid_request_error",
                "message":"prompt is too long: 208310 tokens > 200000 maximum"}}),
            json!({"error":{"code":400,"status":"INVALID_ARGUMENT","message":
                "The input token count (9) exceeds the maximum number of tokens allowed (8)."}}),
            json!({"error":{"code":400,"type":"exceed_context_size_error","message":
                "request (9000 tokens) exceeds the available context size (4096 tokens)"}}),
            json!({"error":"the prompt is longer than the context length currently available"}),
            json!({"type":"error","error":{"type":"invalid_request_error","message":
                "input length and `max_tokens` exceed context limit: 188240 + 21333 > 200000"}}),
        ];
        for body in bodies {
            assert!(names_a_long_question(body.to_string().as_bytes()), "{body}");
        }
        for other in [
            json!({"error":{"message":"Unknown model","code":"model_not_found"}}).to_string(),
            json!({"error":{"message":"max_tokens is too large"}}).to_string(),
            json!({"error":{"message":"`max_tokens` must be less than or equal to `8192`, the \
                maximum value for `max_tokens` is less than the `context_window` for this model"}})
            .to_string(),
            "context length".into(),
        ] {
            assert!(!names_a_long_question(other.as_bytes()), "{other}");
        }

        let body = json!({"error":"exceeds the available context size"}).to_string();
        let (origin, worker) = crate::model_list::tests::serve(vec![("400 Bad Request", body)]);
        let model = Model::new(Provider::Compatible, "local".into());
        let client = client(true, Duration::from_secs(5)).unwrap();
        let (response, again, ..) = receive(&model, client.post(origin));
        worker.join().unwrap();
        assert_eq!(response.status, Status::ProviderError);
        assert_eq!(response.finish_reason.as_deref(), Some(TOO_LONG));
        assert!(!again);

        // The other questions can be shorter, once one was answered.
        let mut answer = Response::unavailable(Status::Complete);
        answer.raw = Some("1".into());
        let mut limit = FailureLimit::default();
        limit.observe(&answer, false);
        (0..9).for_each(|_| limit.observe(&response, false));
        assert!(!limit.stopped);
        let mut limit = FailureLimit::default();
        (0..3).for_each(|_| limit.observe(&response, false));
        assert!(limit.stopped);
    }

    #[test]
    fn public_message_formats() {
        for p in [
            Provider::Openai,
            Provider::Compatible,
            Provider::Openrouter,
            Provider::Ollama,
            Provider::Gemini,
            Provider::Anthropic,
        ] {
            let mut m = Model::new(p, "candidate".into());
            m.system_prompt = Some("context".into());
            m.temperature = Some(0.25);
            let body = request_body(&m, "USER PROMPT", None);
            let serialized = body.to_string();
            for s in ["context", "USER PROMPT", "0.25", "4096"] {
                assert!(serialized.contains(s));
            }
            for s in ["reference", "seed", "key", "rubric"] {
                assert!(!serialized.contains(s));
            }
            match p {
                Provider::Gemini => {
                    assert_eq!(body["contents"][0]["parts"][0]["text"], "USER PROMPT")
                }
                Provider::Anthropic => assert_eq!(body["system"], "context"),
                _ => assert_eq!(body["messages"][1]["content"], "USER PROMPT"),
            }
        }
    }

    /// Each provider has its own words for an answer without reasoning.
    #[test]
    fn reasoning_is_turned_off_in_the_words_of_each_provider() {
        let body = |model: &Model| {
            model.validate().unwrap();
            request_body(model, "1", None)
        };
        for (provider, key, value) in [
            (Provider::Openai, "reasoning_effort", json!("none")),
            (Provider::Compatible, "reasoning_effort", json!("none")),
            (Provider::Openrouter, "reasoning", json!({"effort":"none"})),
            (Provider::Ollama, "think", json!(false)),
            (Provider::Anthropic, "thinking", json!({"type":"disabled"})),
        ] {
            let mut model = Model::new(provider, "m".into());
            assert_eq!(body(&model).get(key), None, "{provider:?}");
            model.reasoning_effort = Some("none".into());
            assert_eq!(body(&model)[key], value, "{provider:?}");
            // The levels are not sent to a provider that has only the switch.
            model.reasoning_effort = Some("low".into());
            let levels = !matches!(provider, Provider::Ollama | Provider::Anthropic);
            assert_eq!(model.validate().is_ok(), levels, "{provider:?}");
        }
        let mut model = Model::new(Provider::Gemini, "m".into());
        model.reasoning_effort = Some("none".into());
        assert!(model.validate().is_err());
    }

    #[test]
    fn metering_and_provider_dialects() {
        let open = json!({"model":"actual","choices":[{"message":{"content":"1"},"finish_reason":"stop"}],
            "usage":{"prompt_tokens":10,"completion_tokens":8,"completion_tokens_details":{"reasoning_tokens":2}}});
        for (p, reply) in [
            (Provider::Openai, open.clone()),
            (Provider::Openrouter, open.clone()),
            (Provider::Compatible, open),
            (
                Provider::Gemini,
                json!({"modelVersion":"actual","responseId":"gemini-reply","candidates":[{"content":{"parts":[{"thought":true,"text":"not public"},{"text":"1"}]},"finishReason":"STOP"}],"usageMetadata":{"promptTokenCount":10,"candidatesTokenCount":6,"thoughtsTokenCount":2}}),
            ),
            (
                Provider::Anthropic,
                json!({"model":"actual","content":[{"type":"text","text":"1"}],"stop_reason":"end_turn","usage":{"input_tokens":10,"output_tokens":8,"output_tokens_details":{"thinking_tokens":2}}}),
            ),
            (
                Provider::Ollama,
                json!({"model":"actual","message":{"content":"1"},"done":true,"prompt_eval_count":10,"eval_count":8}),
            ),
        ] {
            let m = Model::new(p, "request".into());
            let r = parse_response(&m, &reply);
            assert_eq!(r.returned_model.as_deref(), Some("actual"));
            if p == Provider::Gemini {
                assert_eq!(r.request_id.as_deref(), Some("gemini-reply"));
                assert_eq!(r.model_version.as_deref(), Some("actual"));
            }
            assert_eq!(r.raw.as_deref(), Some("1"));
            assert_eq!(r.usage.input, Some(10));
            assert_eq!(r.usage.output, Some(8));
            // Ollama does not tell the reasoning apart.
            let reasoning = (p != Provider::Ollama).then_some(2);
            assert_eq!(r.usage.reasoning, reasoning, "{p:?}");
            assert_eq!(r.usage.charge, None);
            assert_eq!(r.status, Status::Complete);
        }
    }

    /// A count that is absent is unknown, and only a total can make it zero.
    #[test]
    fn reasoning_that_a_provider_does_not_count_is_unknown() {
        let reasoning = |provider, reply: Value| {
            let model = Model::new(provider, "m".into());
            parse_response(&model, &reply).usage
        };
        let claude = |details: Value| {
            let usage = json!({"output_tokens":8,"output_tokens_details":details});
            reasoning(Provider::Anthropic, json!({ "usage": usage })).reasoning
        };
        assert_eq!(claude(json!({"thinking_tokens":0})), Some(0));
        assert_eq!(claude(Value::Null), None);
        let gemini = |usage: Value| {
            let usage = reasoning(Provider::Gemini, json!({ "usageMetadata": usage }));
            (usage.reasoning, usage.output)
        };
        for (usage, counted) in [
            (json!({"totalTokenCount":16}), Some(0)),
            (
                json!({"totalTokenCount":20,"toolUsePromptTokenCount":4}),
                Some(0),
            ),
            // Four tokens that no other count holds.
            (json!({"totalTokenCount":20}), None),
            (json!({}), None),
        ] {
            let mut all = json!({"promptTokenCount":10,"candidatesTokenCount":6});
            let more = usage.as_object().unwrap().clone();
            all.as_object_mut().unwrap().extend(more);
            assert_eq!(gemini(all), (counted, Some(6)), "{usage}");
        }
        assert_eq!(
            gemini(json!({"totalTokenCount":10,"promptTokenCount":10})),
            (None, None)
        );
    }

    #[test]
    fn unknown_and_non_answer_results() {
        let model = Model::new(Provider::Openai, "request".into());
        for (reason, status) in [
            ("length", Status::Truncated),
            ("content_filter", Status::Refused),
            ("other", Status::InvalidResponse),
        ] {
            let result = parse_response(
                &model,
                &json!({"choices":[{"message":{"content":"fragment"},"finish_reason":reason}]}),
            );
            assert_eq!(result.status, status);
            assert_eq!(result.usage.input, None);
        }
        assert!(matches!(
            ClientSession::with_key(&model, false, None),
            Err(Error::Consent)
        ));
    }
}

#[cfg(test)]
mod identity_tests {
    use super::*;
    #[test]
    fn exact_identity_is_not_inferred_from_alias() {
        let m = Model::new(Provider::Openrouter, "alias".into());
        let reply = json!({"model":"echo","system_fingerprint":"fp_12","provider":"host","choices":[{"message":{"content":"hi"},"finish_reason":"stop"}]});
        let r = parse_response(&m, &reply);
        assert!(r.model_version.is_none());
        assert_eq!(r.system_fingerprint.as_deref(), Some("fp_12"));
        assert_eq!(r.serving_provider.as_deref(), Some("host"));
        let tags = json!({"models":[{"name":"abc:latest","digest":"a".repeat(64)}]});
        let found = find_weights(&tags, "abc").unwrap();
        assert_eq!(found.digest, format!("sha256:{}", "a".repeat(64)));
        assert!(found.quantization.is_none());
        assert!(find_weights(&tags, "def").is_none());
    }

    #[test]
    fn ollama_says_how_the_weights_are_compressed() {
        let level = |details: Value| {
            let row = json!({"name":"abc:latest","digest":"a".repeat(64),"details":details});
            find_weights(&json!({"models":[row]}), "abc")
                .unwrap()
                .quantization
        };
        for known in ["Q4_K_M", "MXFP4", "F16"] {
            let found = level(json!({"quantization_level":known}));
            assert_eq!(found.as_deref(), Some(known));
        }
        // It is typed by whoever made the file, and shown to others.
        let long = "Q".repeat(33);
        for no in ["", "unknown", "two words", "Q4\n", long.as_str()] {
            assert!(level(json!({"quantization_level":no})).is_none(), "{no}");
        }
        assert!(level(json!({"quantization_level":4})).is_none());
        assert!(level(Value::Null).is_none());
    }

    #[test]
    fn an_answer_has_the_weights_that_stood_there_before_and_after_it() {
        let tags = |digit: &str| {
            let row = json!({"name":"local:20b","digest":digit.repeat(64),"details":{"quantization_level":"MXFP4"}});
            ("200 OK", json!({"models":[row]}).to_string())
        };
        let reply = json!({"model":"local:20b","message":{"content":"42"},"done":true,"done_reason":"stop"});
        for (after, known) in [("a", true), ("b", false)] {
            let loaded = ("200 OK", json!({"models":[]}).to_string());
            let answer = ("200 OK", reply.to_string());
            let replies = vec![loaded, tags("a"), answer, tags(after)];
            let (origin, worker) = crate::model_list::tests::serve(replies);
            let mut model = Model::new(Provider::Ollama, "local:20b".into());
            model.endpoint = Some(origin);
            let mut session = ClientSession::with_key(&model, false, None).unwrap();
            let response = session.complete("Question", &|| false).unwrap();
            worker.join().unwrap();
            assert_eq!(response.status, Status::Complete);
            assert_eq!(response.local_digest.is_some(), known);
            assert_eq!(response.quantization.as_deref(), known.then_some("MXFP4"));
            response.validate(&model).unwrap();
        }
    }
}
