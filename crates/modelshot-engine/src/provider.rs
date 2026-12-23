//! Network adapters. Only public text enters this module; rubric, plan and
//! evaluation seeds are deliberately absent from the provider interface.

use crate::{
    Error, asking,
    budget::{Budget, from_generation, from_usage},
    keys, privacy,
};
use modelshot_core::study::{MAX_IDENTITY, MAX_RESPONSE, Model, Provider, Response, Status, Usage};
use reqwest::{
    blocking::{Client, RequestBuilder},
    header::HeaderValue,
    redirect::Policy,
};
use serde_json::{Value, json};
use std::io::Read;
use std::time::{Duration, Instant};

const MAX_HTTP: u64 = 2 * 1024 * 1024;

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
        })
    }

    fn request(&self, prompt: &str) -> RequestBuilder {
        let req = self
            .client
            .post(&self.url)
            .json(&request_body(self.model, prompt));
        signed(self.model.provider, req, self.secret.as_ref())
    }

    fn local_weights(&self) -> Option<Weights> {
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
            .get(format!("{origin}/api/tags"))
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
        let tags = serde_json::from_slice::<Value>(&bytes).ok()?;
        find_weights(&tags, &self.model.requested)
    }

    fn generation_charge(&self, id: &str) -> Option<modelshot_core::study::Charge> {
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
        from_generation(&bytes, id)
    }

    /// Wait until the provider takes requests again. False when the run was
    /// stopped meanwhile, so nothing more may be sent.
    fn wait_for_provider(&mut self, cancelled: &dyn Fn() -> bool) -> bool {
        let deadline = self.resume_at.take().unwrap_or_else(Instant::now);
        loop {
            if cancelled() {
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
    pub fn complete(
        &mut self,
        prompt: &str,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Response, Error> {
        privacy::check(&prompt)?;

        if self.failures.stopped {
            return Ok(Response::unavailable(Status::NotSent));
        }
        if !self.budget.reserve() {
            return Ok(Response::unavailable(Status::BudgetSkipped));
        }
        if !self.wait_for_provider(cancelled) {
            return Ok(Response::unavailable(Status::Cancelled));
        }
        let before = self.local_weights();
        // The server takes up to two seconds for that, and a stop can come
        // meanwhile. The question itself was not sent yet.
        if cancelled() {
            return Ok(Response::unavailable(Status::Cancelled));
        }
        let start = Instant::now();
        let mut failures = Vec::new();
        loop {
            let (mut output, retry, delay) = receive(self.model, self.request(prompt));
            if privacy::check(&output).is_err()
                || self
                    .temporary
                    .is_some_and(|key| key.check(&output).is_err())
            {
                output = Response::unavailable(Status::CredentialBlocked);
            }
            self.failures.observe(&output);
            if let Some(wait) = delay {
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
                output.usage.charge = self.generation_charge(id);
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
                if self.wait_for_provider(cancelled) {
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

/// What Ollama says about the files behind the name of a model. A name can get
/// other files later.
#[derive(PartialEq, Debug)]
struct Weights {
    digest: String,
    quantization: Option<String>,
}

fn find_weights(tags: &Value, requested: &str) -> Option<Weights> {
    let latest = format!("{requested}:latest");
    let model = tags["models"]
        .as_array()?
        .iter()
        .find(|row| row["name"] == requested || row["name"] == latest)?;
    let id = model["digest"]
        .as_str()?
        .strip_prefix("sha256:")
        .unwrap_or(model["digest"].as_str()?);
    // Ollama says "unknown" for a kind that it has no name for.
    let level = model["details"]["quantization_level"].as_str();
    let level = level.filter(|level| {
        let sign = |b: u8| b.is_ascii_alphanumeric() || b"_-.".contains(&b);
        (1..=32).contains(&level.len()) && level.bytes().all(sign) && *level != "unknown"
    });
    (id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit())).then(|| Weights {
        digest: format!("sha256:{id}"),
        quantization: level.map(str::to_owned),
    })
}

/// How the finish reasons of a request with a refused key read.
pub(crate) const KEY_REFUSED: [&str; 3] = ["HTTP 401", "HTTP 403", "HTTP 400 API_KEY_INVALID"];

/// Google answers a wrong key with HTTP 400 and a fixed reason code. That
/// code is the only part of an error body that is looked at.
pub(crate) fn names_a_wrong_key(body: &[u8]) -> bool {
    serde_json::from_slice::<Value>(body).is_ok_and(|v| {
        v["error"]["details"]
            .as_array()
            .is_some_and(|all| all.iter().any(|d| d["reason"] == "API_KEY_INVALID"))
    })
}

/// Count actual attempts, including retries, across adjacent prompts.
#[derive(Default)]
struct FailureLimit {
    last: Option<(Status, Option<String>)>,
    consecutive: u8,
    stopped: bool,
}

impl FailureLimit {
    fn observe(&mut self, response: &Response) {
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
        if !matches!(
            response.status,
            Status::TransportError | Status::ProviderError | Status::Timeout | Status::RateLimited
        ) {
            self.last = None;
            self.consecutive = 0;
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

fn retry_after(value: &str, now: time::OffsetDateTime) -> Option<Duration> {
    let value = value.trim();
    if !value.is_empty() && value.bytes().all(|c| c.is_ascii_digit()) {
        return Some(Duration::from_secs(value.parse().unwrap_or(u64::MAX)));
    }
    let at =
        time::OffsetDateTime::parse(value, &time::format_description::well_known::Rfc2822).ok()?;
    Some((at - now).try_into().unwrap_or(Duration::ZERO))
}

fn receive(model: &Model, request: RequestBuilder) -> (Response, bool, Option<Duration>) {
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
        let delay = resp
            .headers()
            .get(reqwest::header::RETRY_AFTER)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| retry_after(v, time::OffsetDateTime::now_utc()));
        if model.provider == Provider::Gemini && status.as_u16() == 400 {
            let mut body = Vec::new();
            // Without a readable body the number has to do.
            let _ = resp.take(64 * 1024).read_to_end(&mut body);
            if names_a_wrong_key(&body) {
                failure.finish_reason = Some("HTTP 400 API_KEY_INVALID".into());
            }
        }
        return (
            failure,
            status.is_server_error() || matches!(status.as_u16(), 408 | 429),
            delay,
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
        return (Response::unavailable(status), true, None);
    }
    let invalid = || Response::unavailable(Status::InvalidResponse);
    if bytes.len() as u64 > MAX_HTTP {
        return (invalid(), false, None);
    }
    let Some(value) = serde_json::from_slice::<Value>(&bytes).ok() else {
        return (invalid(), false, None);
    };
    let mut result = parse_response(model, &value);
    if model.provider == Provider::Openrouter {
        result.usage.charge = from_usage(&bytes);
    }
    if result.validate(model).is_err() {
        return (invalid(), false, None);
    }
    (result, false, None)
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

fn request_body(m: &Model, prompt: &str) -> Value {
    let mut messages = vec![];
    if let Some(text) = &m.system_prompt {
        messages.push(json!({"role":"system","content":text}));
    }
    messages.push(json!({"role":"user","content":prompt}));
    let mut data = json!({"model":m.requested,"messages":messages});
    match m.provider {
        Provider::Ollama => {
            data["stream"] = json!(false);
            data["options"] = json!({"num_predict":m.max_output_tokens});
            sampling(&mut data["options"], m, "top_p");
        }
        Provider::Anthropic => {
            data["messages"] = json!([{"role":"user","content":prompt}]);
            if let Some(system) = &m.system_prompt {
                data["system"] = json!(system);
            }
            data["max_tokens"] = json!(m.max_output_tokens);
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
            (text_blocks(&v["content"]), v["stop_reason"].as_str())
        }
        Provider::Gemini => {
            let u = &v["usageMetadata"];
            usage.input = u["promptTokenCount"].as_u64();
            usage.reasoning = u["thoughtsTokenCount"].as_u64();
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
        Some("length" | "max_tokens" | "MAX_TOKENS" | "model_context_window_exceeded") => {
            Status::Truncated
        }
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
            let req = client.request("offline").build().unwrap();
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
            let (response, again, _) = receive(&model, client.post(origin));
            worker.join().unwrap();
            assert_eq!(response.status, Status::ProviderError);
            assert_eq!(response.finish_reason.as_deref(), Some(reason));
            assert!(!again && response.validate(&model).is_ok());
            let mut limit = FailureLimit::default();
            limit.observe(&response);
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
        let (origin, worker) =
            crate::model_list::tests::serve(vec![("200 OK", r#"{"models":[]}"#.into())]);
        let mut model = Model::new(Provider::Ollama, "local".into());
        model.endpoint = Some(origin);
        let mut session = ClientSession::with_key(&model, false, None).unwrap();
        // The stop comes after the look that precedes each question.
        let looks = std::cell::Cell::new(0);
        let stopped = || looks.replace(looks.get() + 1) > 0;
        let response = session.complete("Question", &stopped).unwrap();
        assert_eq!(response, Response::unavailable(Status::Cancelled));
        let asked = worker.join().unwrap();
        assert_eq!(asked.len(), 1);
        assert!(asked[0].to_lowercase().starts_with("get /api/tags"));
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
            let body = request_body(&m, "USER PROMPT");
            let serialized = body.to_string();
            for s in ["context", "USER PROMPT", "0.25", "512"] {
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
                json!({"model":"actual","content":[{"type":"text","text":"1"}],"stop_reason":"end_turn","usage":{"input_tokens":10,"output_tokens":8}}),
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
            assert_eq!(r.usage.charge, None);
            assert_eq!(r.status, Status::Complete);
        }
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
            let replies = vec![tags("a"), ("200 OK", reply.to_string()), tags(after)];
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
