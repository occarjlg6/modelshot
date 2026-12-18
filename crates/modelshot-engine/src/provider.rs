//! Network adapters. Only public text enters this module; rubric, plan and
//! evaluation seeds are deliberately absent from the provider interface.

use crate::{
    Error,
    budget::{Budget, reservation},
    privacy,
};
use modelshot_core::study::{MAX_RESPONSE, Model, Provider, Response, Status, Usage};
use reqwest::{
    blocking::{Client, RequestBuilder},
    header::HeaderValue,
    redirect::Policy,
};
use serde_json::{Value, json};
use std::io::Read;
use std::time::{Duration, Instant};

const MAX_HTTP: u64 = 2 * 1024 * 1024;

pub struct ClientSession<'a> {
    model: &'a Model,
    client: Client,
    secret: Option<HeaderValue>,
    url: String,
    budget: Budget,
}

impl<'a> ClientSession<'a> {
    pub fn new(model: &'a Model, allow_remote: bool) -> Result<Self, Error> {
        model.validate()?;
        privacy::check(model)?;
        if model.provider.remote()
            && (!allow_remote || model.prices.is_none() || model.budget_micros.is_none())
        {
            return Err(Error::Consent);
        }
        let url = endpoint(model)?;
        let secret = privacy::key_name(model.provider)
            .map(|name| {
                let value = std::env::var(name)
                    .ok()
                    .filter(|v| !v.trim().is_empty())
                    .ok_or(Error::MissingKey(name))?;
                let mut auth = match model.provider {
                    Provider::Openai | Provider::Openrouter => {
                        HeaderValue::from_str(&format!("Bearer {value}"))
                    }
                    _ => HeaderValue::from_str(&value),
                }
                .map_err(|_| Error::MissingKey(name))?;
                auth.set_sensitive(true);
                Ok::<_, Error>(auth)
            })
            .transpose()?;
        let mut builder = Client::builder()
            .redirect(Policy::none())
            .retry(reqwest::retry::never())
            .timeout(Duration::from_secs(model.timeout_seconds.into()));
        if model.provider.local() {
            builder = builder.no_proxy();
        }
        let client = builder.build().map_err(|_| Error::Transport)?;
        Ok(Self {
            model,
            client,
            secret,
            url,
            budget: Budget::new(model),
        })
    }

    fn request(&self, prompt: &str) -> RequestBuilder {
        let mut req = self
            .client
            .post(&self.url)
            .json(&request_body(self.model, prompt));
        if let Some(value) = &self.secret {
            req = match self.model.provider {
                Provider::Anthropic => req
                    .header("x-api-key", value.clone())
                    .header("anthropic-version", "2023-06-01"),
                Provider::Gemini => req.header("x-goog-api-key", value.clone()),
                _ => req.header("Authorization", value.clone()),
            }
        }
        req
    }

    pub fn complete(&mut self, prompt: &str) -> Result<Response, Error> {
        privacy::check(&prompt)?;
        let amount = reservation(self.model, prompt)?;
        let start = Instant::now();
        let mut failures = Vec::new();
        loop {
            if !self.budget.reserve(amount) {
                let mut skipped = Response::unavailable(Status::BudgetSkipped);
                skipped.prior_failures = failures;
                return Ok(skipped);
            }
            let (mut output, retry) = receive(self.model, self.request(prompt));
            if privacy::check(&output).is_err() {
                output = Response::unavailable(Status::InvalidResponse);
            }
            self.budget.reconcile(amount, &output);
            if retry && failures.len() < usize::from(self.model.retries) {
                failures.push(output.status);
                std::thread::sleep(Duration::from_millis(250 << failures.len()));
                continue;
            }
            output.prior_failures = failures;
            output.latency_ms = Some(start.elapsed().as_millis() as u64);
            return Ok(output);
        }
    }
}

fn receive(model: &Model, request: RequestBuilder) -> (Response, bool) {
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
        return (
            failure,
            status.is_server_error() || matches!(status.as_u16(), 408 | 429),
        );
    }
    let mut bytes = Vec::new();
    if resp.take(MAX_HTTP + 1).read_to_end(&mut bytes).is_err() {
        return (Response::unavailable(Status::TransportError), true);
    }
    let invalid = || Response::unavailable(Status::InvalidResponse);
    if bytes.len() as u64 > MAX_HTTP {
        return (invalid(), false);
    }
    let Some(value) = serde_json::from_slice::<Value>(&bytes).ok() else {
        return (invalid(), false);
    };
    let result = parse_response(model, &value);
    if result.validate(model).is_err() {
        return (invalid(), false);
    }
    (result, false)
}

fn endpoint(model: &Model) -> Result<String, Error> {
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
    let mut version = None;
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
            if let Some(refusal) = c["message"]["refusal"].as_str() {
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
        _ => Status::InvalidResponse,
    };
    usage.estimated_cost_micros = model
        .prices
        .and_then(|p| p.quote(usage.input?, usage.output?));
    if answer.as_ref().is_some_and(|s| s.len() > MAX_RESPONSE) {
        return Response::unavailable(Status::InvalidResponse);
    }
    Response {
        status,
        raw: answer,
        returned_model: returned.map(str::to_owned),
        model_version: version.map(str::to_owned),
        finish_reason: reason.map(str::to_owned),
        usage,
        latency_ms: None,
        prior_failures: vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use modelshot_core::study::Prices;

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
                json!({"modelVersion":"actual","candidates":[{"content":{"parts":[{"thought":true,"text":"not public"},{"text":"1"}]},"finishReason":"STOP"}],"usageMetadata":{"promptTokenCount":10,"candidatesTokenCount":6,"thoughtsTokenCount":2}}),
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
            let mut m = Model::new(p, "request".into());
            m.prices = Some(Prices {
                input_per_million: 1_000_000,
                output_per_million: 2_000_000,
            });
            let r = parse_response(&m, &reply);
            assert_eq!(r.returned_model.as_deref(), Some("actual"));
            assert_eq!(r.raw.as_deref(), Some("1"));
            assert_eq!(r.usage.estimated_cost_micros, Some(26));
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
            ClientSession::new(&model, false),
            Err(Error::Consent)
        ));
    }
}
