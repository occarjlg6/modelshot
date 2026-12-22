//! Ask one provider which models it offers.
//!
//! A list is a separate, deliberate request. It carries the key of that
//! provider and nothing else: no prompt, no benchmark and no snapshot. The
//! answer is untrusted text that stays in memory until the caller drops it.

use crate::{Error, privacy, provider};
use modelshot_core::study::{Model, Provider};
use reqwest::{blocking::Client, header::HeaderValue};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashSet;
use std::io::Read;
use std::time::Duration;

/// Several hundred models with long descriptions fit in one page.
const MAX_PAGE: u64 = 8 * 1024 * 1024;
const MAX_PAGES: usize = 20;
const MAX_MODELS: usize = 5000;
const PAGE: u32 = 1000;

/// Why a provider gave no list. Its own words are never repeated.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Trouble {
    #[error("the provider did not accept this key")]
    Key,
    #[error("the provider does not let this key list models")]
    Forbidden,
    #[error("the provider is limiting requests. Wait before trying again")]
    Limited,
    #[error("the provider did not answer in time")]
    Timeout,
    #[error("could not connect to the provider")]
    Unreachable,
    #[error("the provider answered with HTTP {0}")]
    Status(u16),
    #[error("the answer of the provider is not a model list")]
    Unreadable,
    #[error("the request for the model list was cancelled")]
    Cancelled,
}

/// One model, in the words of its provider. Unknown stays unknown.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Listed {
    /// Exactly what a request has to name.
    pub id: String,
    pub name: Option<String>,
    /// Dates are written YYYY-MM-DD.
    pub released: Option<String>,
    pub retires: Option<String>,
    pub deprecated: bool,
    pub context: Option<u64>,
    /// It answers in something other than text, or its name says so. OpenAI
    /// lists embeddings, audio and images without telling them apart.
    pub other: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Catalog {
    pub provider: Provider,
    /// Newest first where the provider gives dates, other uses last.
    pub models: Vec<Listed>,
    /// False when the list was longer than Modelshot reads.
    pub complete: bool,
}

/// List the models of a provider. Hosted ones need the same explicit
/// permission as a run. `cancelled` is asked before every page.
pub fn list(
    provider: Provider,
    endpoint: Option<&str>,
    key: Option<&privacy::SessionKey>,
    allow_remote: bool,
    cancelled: impl Fn() -> bool,
) -> Result<Catalog, Error> {
    if provider.remote() && !allow_remote {
        return Err(Error::Consent);
    }
    if !provider.remote() && !provider.local() {
        return Err(Error::Options);
    }
    let mut model = Model::new(provider, "list".into());
    model.endpoint = endpoint.map(str::to_owned);
    model.validate()?;
    let origin = match provider {
        Provider::Openai => "https://api.openai.com",
        Provider::Anthropic => "https://api.anthropic.com",
        Provider::Gemini => "https://generativelanguage.googleapis.com",
        Provider::Openrouter => "https://openrouter.ai",
        Provider::Ollama => endpoint.unwrap_or("http://127.0.0.1:11434"),
        _ => endpoint.unwrap_or("http://127.0.0.1:8080"),
    };
    let wait = Duration::from_secs(if provider.local() { 5 } else { 20 });
    let source = Source {
        provider,
        origin,
        client: provider::client(provider.local(), wait)?,
        secret: provider::credential(provider, key)?,
    };
    let catalog = source.read(cancelled)?;
    privacy::check(&catalog.models)?;
    if let Some(key) = key {
        key.check(&catalog.models)?;
    }
    Ok(catalog)
}

struct Source<'a> {
    provider: Provider,
    origin: &'a str,
    client: Client,
    secret: Option<HeaderValue>,
}

/// What follows a page.
enum Next {
    End,
    Page(String),
    /// The provider says there is more and does not say where.
    Lost,
}

impl Source<'_> {
    fn read(&self, cancelled: impl Fn() -> bool) -> Result<Catalog, Error> {
        let mut models: Vec<Listed> = Vec::new();
        let mut known = HashSet::new();
        let mut seen = 0;
        let mut cursor = None;
        let mut complete = false;
        for _ in 0..MAX_PAGES {
            if cancelled() {
                return Err(Trouble::Cancelled.into());
            }
            let answer = self.page(cursor.as_deref())?;
            let rows = answer[match self.provider {
                Provider::Gemini | Provider::Ollama => "models",
                _ => "data",
            }]
            .as_array()
            .ok_or(Trouble::Unreadable)?;
            for row in rows {
                if let Some(model) = listed(self.provider, row)
                    && known.insert(model.id.clone())
                {
                    models.push(model);
                }
            }
            seen += rows.len();
            match self.following(&answer, seen) {
                // A cursor that does not move asks for the same page forever.
                Next::Page(next) if cursor.as_ref() != Some(&next) => cursor = Some(next),
                Next::End => {
                    complete = models.len() <= MAX_MODELS;
                    break;
                }
                _ => break,
            }
            if models.len() > MAX_MODELS {
                break;
            }
        }
        // Stable, so an order without dates stays that of the provider.
        models.sort_by(|a, b| (a.other, &b.released).cmp(&(b.other, &a.released)));
        models.truncate(MAX_MODELS);
        Ok(Catalog {
            provider: self.provider,
            models,
            complete,
        })
    }

    fn page(&self, cursor: Option<&str>) -> Result<Value, Trouble> {
        let path = match self.provider {
            Provider::Gemini => "/v1beta/models",
            Provider::Ollama => "/api/tags",
            // The public list answers without a key. This one holds what the
            // account may use, and it needs the key to be valid.
            Provider::Openrouter => "/api/v1/models/user",
            _ => "/v1/models",
        };
        let mut request = self.client.get(format!("{}{path}", self.origin));
        let names = match self.provider {
            Provider::Anthropic => Some(("limit", "after_id")),
            Provider::Gemini => Some(("pageSize", "pageToken")),
            Provider::Openrouter => Some(("limit", "offset")),
            _ => None,
        };
        // Built from a cursor. An address in the answer is never followed.
        if let Some((size, after)) = names {
            request = request.query(&[(size, PAGE)]);
            if let Some(cursor) = cursor {
                request = request.query(&[(after, cursor)]);
            }
        }
        let answer = provider::signed(self.provider, request, self.secret.as_ref())
            .send()
            .map_err(|e| {
                if e.is_timeout() {
                    Trouble::Timeout
                } else {
                    Trouble::Unreachable
                }
            })?;
        let status = answer.status();
        let mut bytes = Vec::new();
        let read = answer.take(MAX_PAGE + 1).read_to_end(&mut bytes);
        if !status.is_success() {
            return Err(refusal(self.provider, status.as_u16(), &bytes));
        }
        read.map_err(|_| Trouble::Unreachable)?;
        if bytes.len() as u64 > MAX_PAGE {
            return Err(Trouble::Unreadable);
        }
        serde_json::from_slice(&bytes).map_err(|_| Trouble::Unreadable)
    }

    fn following(&self, answer: &Value, seen: usize) -> Next {
        let cursor = match self.provider {
            Provider::Anthropic if answer["has_more"] == true => answer["last_id"].as_str(),
            Provider::Gemini if !answer["nextPageToken"].is_null() => {
                answer["nextPageToken"].as_str()
            }
            // Counted here. The answer only tells that another page exists.
            Provider::Openrouter if !answer["links"]["next"].is_null() => {
                return Next::Page(seen.to_string());
            }
            _ => return Next::End,
        };
        match cursor {
            Some("") if self.provider == Provider::Gemini => Next::End,
            Some(text) if !text.is_empty() && text.len() <= 4096 => Next::Page(text.to_owned()),
            _ => Next::Lost,
        }
    }
}

/// Google answers a wrong key with HTTP 400 and a fixed reason code. That
/// code is the only part of an error body that is looked at.
fn refusal(provider: Provider, status: u16, body: &[u8]) -> Trouble {
    match status {
        401 => Trouble::Key,
        400 if provider == Provider::Gemini
            && serde_json::from_slice::<Value>(body).is_ok_and(|v| {
                v["error"]["details"]
                    .as_array()
                    .is_some_and(|all| all.iter().any(|d| d["reason"] == "API_KEY_INVALID"))
            }) =>
        {
            Trouble::Key
        }
        403 => Trouble::Forbidden,
        429 => Trouble::Limited,
        408 | 504 => Trouble::Timeout,
        other => Trouble::Status(other),
    }
}

/// One row of a list, or nothing when Modelshot could not ask that model.
fn listed(provider: Provider, row: &Value) -> Option<Listed> {
    let text = |key: &str| row[key].as_str();
    let id = match provider {
        Provider::Gemini => text("name")?.strip_prefix("models/")?,
        Provider::Ollama => text("name")?,
        _ => text("id")?,
    };
    // Checked like a typed one. Invisible characters would make two
    // different models look the same.
    let model = Model::new(provider, id.to_owned());
    if id.chars().any(invisible) || model.validate().is_err() || provider::endpoint(&model).is_err()
    {
        return None;
    }
    if provider == Provider::Gemini
        && !row["supportedGenerationMethods"]
            .as_array()?
            .iter()
            .any(|method| method == "generateContent")
    {
        return None;
    }
    let (name, released, retires, context) = match provider {
        Provider::Anthropic => (
            text("display_name"),
            text("created_at").and_then(day),
            text("retires_at").and_then(day),
            row["max_input_tokens"].as_u64(),
        ),
        Provider::Gemini => (
            text("displayName"),
            None,
            None,
            row["inputTokenLimit"].as_u64(),
        ),
        Provider::Openrouter => (
            text("name"),
            row["created"].as_i64().and_then(day_of),
            text("expiration_date").and_then(day),
            row["context_length"].as_u64(),
        ),
        Provider::Openai => (
            None,
            row["created"].as_i64().and_then(day_of),
            text("shutdown_date").and_then(day),
            None,
        ),
        _ => (None, None, None, None),
    };
    let other = match provider {
        Provider::Openrouter => row["architecture"]["output_modalities"]
            .as_array()
            .is_some_and(|all| !all.iter().any(|kind| kind == "text")),
        Provider::Anthropic => false,
        _ => named_for_another_use(id),
    };
    Some(Listed {
        id: id.to_owned(),
        name: name.map(readable).filter(|s| !s.is_empty() && s != id),
        released,
        retires,
        deprecated: row["lifecycle"] == "deprecated",
        context: context.filter(|n| *n > 0),
        other,
    })
}

/// Whether a name says that the model makes embeddings, sound or pictures.
/// This only sorts a list. Every model can still be chosen.
fn named_for_another_use(id: &str) -> bool {
    const USES: [&str; 17] = [
        "embed",
        "embedding",
        "embeddings",
        "whisper",
        "tts",
        "audio",
        "realtime",
        "transcribe",
        "translate",
        "dall",
        "image",
        "sora",
        "moderation",
        "babbage",
        "davinci",
        "live",
        "instruct",
    ];
    // Everything after the base of a fine-tuned model was named by its owner.
    let base = match id.strip_prefix("ft:") {
        Some(tuned) => tuned.split(':').next().unwrap_or(tuned),
        None => id,
    };
    // Local models often call their ordinary chat variant "instruct".
    let old = base.starts_with("gpt-3.5");
    base.split(|c: char| !c.is_ascii_alphanumeric())
        .any(|part| USES.contains(&part) && (part != "instruct" || old))
}

fn invisible(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{ad}' | '\u{61c}' | '\u{180e}' | '\u{feff}')
        || ('\u{200b}'..='\u{200f}').contains(&c)
        || ('\u{2028}'..='\u{202e}').contains(&c)
        || ('\u{2060}'..='\u{206f}').contains(&c)
}

/// A display name on one line, without characters that hide or reorder text.
fn readable(text: &str) -> String {
    let shown: String = text.chars().filter(|c| !invisible(*c)).take(120).collect();
    shown.trim().to_owned()
}

/// The day of an ISO 8601 date. Anthropic writes 1970 for an unknown one.
fn day(text: &str) -> Option<String> {
    let date = text.get(..10)?;
    let shaped = date.bytes().enumerate().all(|(i, b)| match i {
        4 | 7 => b == b'-',
        _ => b.is_ascii_digit(),
    });
    let number = |part: &str| part.parse::<u16>().unwrap_or_default();
    let real = shaped
        && number(&date[..4]) >= 2000
        && (1..=12).contains(&number(&date[5..7]))
        && (1..=31).contains(&number(&date[8..]));
    real.then(|| date.to_owned())
}

fn day_of(seconds: i64) -> Option<String> {
    let at = time::OffsetDateTime::from_unix_timestamp(seconds).ok()?;
    day(&format!(
        "{:04}-{:02}-{:02}",
        at.year(),
        u8::from(at.month()),
        at.day()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::thread::JoinHandle;

    const KEY: &str = "synthetic-key-for-a-loopback-test";

    /// Answer one request after another and return what was asked, in lower
    /// case and one line per header.
    fn serve(replies: Vec<(&str, String)>) -> (String, JoinHandle<Vec<String>>) {
        let socket = TcpListener::bind("127.0.0.1:0").unwrap();
        let origin = format!("http://{}", socket.local_addr().unwrap());
        let replies: Vec<_> = replies
            .into_iter()
            .map(|(status, body)| (status.to_owned(), body))
            .collect();
        let worker = std::thread::spawn(move || {
            let mut asked = Vec::new();
            for (status, body) in replies {
                let (stream, _) = socket.accept().unwrap();
                let wait = Some(Duration::from_secs(5));
                stream.set_read_timeout(wait).unwrap();
                let mut head = String::new();
                let mut reader = BufReader::new(&stream);
                while !head.ends_with("\r\n\r\n") {
                    assert!(reader.read_line(&mut head).unwrap() > 0);
                }
                asked.push(head);
                let length = body.len();
                // The client may stop reading a body that is too long.
                let _ = write!(
                    &stream,
                    "HTTP/1.1 {status}\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n{body}"
                );
            }
            asked
        });
        (origin, worker)
    }

    fn source(provider: Provider, origin: &str) -> Source<'_> {
        let key = privacy::SessionKey::new(provider, KEY).ok();
        Source {
            provider,
            origin,
            client: provider::client(true, Duration::from_secs(5)).unwrap(),
            secret: key.and_then(|key| provider::credential(provider, Some(&key)).unwrap()),
        }
    }

    fn read(
        provider: Provider,
        replies: Vec<(&str, Value)>,
    ) -> (Result<Catalog, Error>, Vec<String>) {
        let replies = replies
            .into_iter()
            .map(|(s, v)| (s, v.to_string()))
            .collect();
        let (origin, worker) = serve(replies);
        let result = source(provider, &origin).read(|| false);
        (result, worker.join().unwrap())
    }

    fn ids(catalog: &Catalog) -> Vec<&str> {
        catalog.models.iter().map(|m| m.id.as_str()).collect()
    }

    #[test]
    fn every_page_is_read_with_the_key_in_a_header_only() {
        let anthropic = |id: &str, more: bool| {
            json!({"data":[{"type":"model","id":id,"display_name":format!("Name of {id}"),
                "created_at":"2026-09-21T00:00:00Z","lifecycle":"deprecated","retires_at":"2027-03-01T00:00:00Z",
                "max_input_tokens":200000}],"has_more":more,"first_id":id,"last_id":id})
        };
        let gemini = |id: &str, next: Option<&str>| {
            json!({"models":[{"name":format!("models/{id}"),"displayName":"Shown","inputTokenLimit":1000,
                "supportedGenerationMethods":["generateContent"]}],"nextPageToken":next})
        };
        let router = |id: &str, next: Option<&str>| {
            json!({"data":[{"id":id,"name":"Shown","created":1790000000,"context_length":8192,
                "architecture":{"output_modalities":["text"]},"expiration_date":"2027-01-31"}],
                "total_count":2,"links":{"next":next}})
        };
        for (provider, pages, first, second, header) in [
            (
                Provider::Anthropic,
                [anthropic("model-a", true), anthropic("model-b", false)],
                "GET /v1/models?limit=1000 ",
                "GET /v1/models?limit=1000&after_id=model-a ",
                format!("x-api-key: {KEY}\r\n"),
            ),
            (
                Provider::Gemini,
                [gemini("model-a", Some("go on")), gemini("model-b", None)],
                "GET /v1beta/models?pageSize=1000 ",
                "GET /v1beta/models?pageSize=1000&pageToken=go+on ",
                format!("x-goog-api-key: {KEY}\r\n"),
            ),
            (
                Provider::Openrouter,
                [
                    // An address on another host must not be followed.
                    router("lab/model-a", Some("https://example.com/steal")),
                    router("lab/model-b", None),
                ],
                "GET /api/v1/models/user?limit=1000 ",
                "GET /api/v1/models/user?limit=1000&offset=1 ",
                format!("authorization: Bearer {KEY}\r\n"),
            ),
        ] {
            let pages = pages.into_iter().map(|page| ("200 OK", page)).collect();
            let (result, asked) = read(provider, pages);
            let catalog = result.unwrap();
            assert_eq!(catalog.models.len(), 2, "{provider:?}");
            assert!(catalog.complete);
            assert!(catalog.models[1].id.ends_with("model-b"));
            assert!(asked[0].starts_with(first), "{}", asked[0]);
            assert!(asked[1].starts_with(second), "{}", asked[1]);
            for head in &asked {
                assert!(head.contains(&header), "{head}");
                assert_eq!(head.matches(KEY).count(), 1, "{head}");
            }
            let model = &catalog.models[0];
            match provider {
                Provider::Anthropic => {
                    assert_eq!(model.name.as_deref(), Some("Name of model-a"));
                    assert_eq!(model.released.as_deref(), Some("2026-09-21"));
                    assert_eq!(model.retires.as_deref(), Some("2027-03-01"));
                    assert!(model.deprecated && model.context == Some(200_000));
                    assert!(asked[0].contains("anthropic-version: 2023-06-01\r\n"));
                }
                Provider::Gemini => assert_eq!(model.id, "model-a"),
                _ => {
                    assert_eq!(model.retires.as_deref(), Some("2027-01-31"));
                    assert_eq!(model.context, Some(8192));
                }
            }
        }
    }

    #[test]
    fn openai_is_newest_first_with_other_uses_last_but_present() {
        let row = |id: &str, created: i64| json!({"id":id,"object":"model","created":created,"owned_by":"x","shutdown_date":null});
        let rows = json!({"object":"list","data":[
            row("text-embedding-3-small", 1_790_000_000), row("gpt-old", 1_700_000_000), row("gpt-new", 1_780_000_000),
            row("gpt-4o-audio-preview", 1_795_000_000), row("ft:gpt-4o:me:image-captions:a1", 1_600_000_000),
            row("gpt-new", 1_780_000_000), {"id":"gpt-going","created":0,"shutdown_date":"2027-02-01"},
        ]});
        let (result, asked) = read(Provider::Openai, vec![("200 OK", rows)]);
        let catalog = result.unwrap();
        assert_eq!(
            ids(&catalog),
            [
                "gpt-new",
                "gpt-old",
                "ft:gpt-4o:me:image-captions:a1",
                "gpt-going",
                "gpt-4o-audio-preview",
                "text-embedding-3-small"
            ]
        );
        assert_eq!(catalog.models[3].retires.as_deref(), Some("2027-02-01"));
        // 1970 stands for an unknown date.
        assert_eq!(catalog.models[3].released, None);
        assert_eq!(catalog.models.iter().filter(|m| m.other).count(), 2);
        assert!(asked[0].starts_with("GET /v1/models HTTP"));
    }

    #[test]
    fn local_servers_are_asked_without_any_key() {
        for (provider, answer, line) in [
            (
                Provider::Ollama,
                json!({"models":[{"name":"qwen:latest"},{"name":"nomic-embed-text:v1"},{"name":"llama3.1:8b-instruct"}]}),
                "GET /api/tags ",
            ),
            (
                Provider::Compatible,
                json!({"object":"list","data":[{"id":"qwen:latest"},{"id":"llama3.1:8b-instruct"},{"id":"nomic-embed-text:v1"}]}),
                "GET /v1/models ",
            ),
        ] {
            let (origin, worker) = serve(vec![("200 OK", answer.to_string())]);
            // The public way in, with an address on this computer.
            let catalog = list(provider, Some(&origin), None, false, || false).unwrap();
            assert_eq!(
                ids(&catalog),
                ["qwen:latest", "llama3.1:8b-instruct", "nomic-embed-text:v1"]
            );
            let asked = worker.join().unwrap().remove(0);
            assert!(asked.starts_with(line), "{asked}");
            for header in ["authorization", "x-api-key", "x-goog-api-key"] {
                assert!(!asked.to_lowercase().contains(header), "{asked}");
            }
        }
        let away = list(
            Provider::Ollama,
            Some("http://example.com:80"),
            None,
            false,
            || false,
        );
        assert!(matches!(away, Err(Error::Core(_))));
    }

    #[test]
    fn a_hosted_list_needs_permission_and_a_key_of_that_provider() {
        let key = privacy::SessionKey::new(Provider::Openai, KEY).unwrap();
        let ask = |provider, allowed| list(provider, None, Some(&key), allowed, || true);
        assert!(matches!(ask(Provider::Openai, false), Err(Error::Consent)));
        assert!(matches!(
            ask(Provider::Anthropic, true),
            Err(Error::Options)
        ));
        assert!(matches!(ask(Provider::Mock, true), Err(Error::Options)));
        // Cancelled before the first request, so nothing leaves this test.
        assert!(matches!(
            ask(Provider::Openai, true),
            Err(Error::Catalog(Trouble::Cancelled))
        ));
    }

    #[test]
    fn refusals_name_the_reason_and_never_repeat_the_provider() {
        let google = |reason: &str| json!({"error":{"code":400,"message":"secret detail","details":[{"reason":reason}]}});
        for (provider, status, body, expected) in [
            (
                Provider::Anthropic,
                "401 No",
                json!({"error":{"message":"secret detail"}}),
                Trouble::Key,
            ),
            (
                Provider::Gemini,
                "400 Bad",
                google("API_KEY_INVALID"),
                Trouble::Key,
            ),
            (
                Provider::Gemini,
                "400 Bad",
                google("OTHER"),
                Trouble::Status(400),
            ),
            (
                Provider::Openai,
                "400 Bad",
                google("API_KEY_INVALID"),
                Trouble::Status(400),
            ),
            (
                Provider::Openai,
                "403 No",
                json!("secret detail"),
                Trouble::Forbidden,
            ),
            (
                Provider::Openrouter,
                "429 Slow",
                json!({}),
                Trouble::Limited,
            ),
            (Provider::Openai, "504 Late", json!({}), Trouble::Timeout),
            (
                Provider::Openai,
                "500 Oops",
                json!({}),
                Trouble::Status(500),
            ),
            // Never followed, so the key stays with the provider.
            (
                Provider::Openai,
                "302 Found\r\nLocation: http://127.0.0.1:9/",
                json!({}),
                Trouble::Status(302),
            ),
            (
                Provider::Openai,
                "200 OK",
                json!({"models":[]}),
                Trouble::Unreadable,
            ),
            (
                Provider::Openai,
                "200 OK",
                json!("<html>"),
                Trouble::Unreadable,
            ),
        ] {
            let error = read(provider, vec![(status, body)]).0.unwrap_err();
            assert!(!error.to_string().contains("secret"), "{error}");
            assert!(
                matches!(error, Error::Catalog(found) if found == expected),
                "{status}: {error}"
            );
        }
        // Nothing listens on the discard port of this computer.
        let closed = source(Provider::Openai, "http://127.0.0.1:9").read(|| false);
        assert!(matches!(closed, Err(Error::Catalog(Trouble::Unreachable))));
    }

    #[test]
    fn a_list_that_never_ends_or_is_too_long_stops() {
        // The cursor does not move.
        let stuck = json!({"data":[{"id":"model-a"}],"has_more":true,"last_id":"model-a"});
        let pages = vec![("200 OK", stuck.clone()), ("200 OK", stuck)];
        let (result, asked) = read(Provider::Anthropic, pages);
        let catalog = result.unwrap();
        assert_eq!(asked.len(), 2);
        assert!(!catalog.complete && catalog.models.len() == 1);
        // There is more, and no way to ask for it.
        let lost = json!({"data":[{"id":"model-a"}],"has_more":true,"last_id":null});
        let catalog = read(Provider::Anthropic, vec![("200 OK", lost)]).0.unwrap();
        assert!(!catalog.complete);
        // One page over the limit is refused, not cut.
        let long = "x".repeat(MAX_PAGE as usize + 10);
        let (origin, worker) = serve(vec![("200 OK", long)]);
        let result = source(Provider::Openai, &origin).read(|| false);
        assert!(matches!(result, Err(Error::Catalog(Trouble::Unreadable))));
        worker.join().unwrap();
    }

    #[test]
    fn names_that_mislead_or_cannot_be_asked_are_left_out() {
        let long = "m".repeat(257);
        let rows = json!({"data":[{"id":"good"},{"id":"go\u{200b}od"},{"id":"bad\nline"},{"id":"\u{202e}doog"},
            {"id":""},{"id":long},{"id":7},{"name":"no id"},null]});
        let catalog = read(Provider::Openai, vec![("200 OK", rows)]).0.unwrap();
        assert_eq!(ids(&catalog), ["good"]);
        let rows = json!({"models":[
            {"name":"models/chat","displayName":" Two\u{202e} \nlines ","supportedGenerationMethods":["generateContent"]},
            {"name":"models/embedding","supportedGenerationMethods":["embedContent"]},
            {"name":"models/../escape","supportedGenerationMethods":["generateContent"]},
            {"name":"tunedModels/other","supportedGenerationMethods":["generateContent"]},
            {"name":"models/unknown"}]});
        let catalog = read(Provider::Gemini, vec![("200 OK", rows)]).0.unwrap();
        assert_eq!(ids(&catalog), ["chat"]);
        assert_eq!(catalog.models[0].name.as_deref(), Some("Two lines"));
    }

    #[test]
    fn an_answer_that_repeats_the_key_is_dropped() {
        let answer =
            json!({"data":[{"id":"model","display_name":format!("for {KEY}")}],"has_more":false});
        let catalog = read(Provider::Anthropic, vec![("200 OK", answer)])
            .0
            .unwrap();
        let key = privacy::SessionKey::new(Provider::Anthropic, KEY).unwrap();
        assert!(matches!(
            key.check(&catalog.models),
            Err(Error::Credential(_))
        ));
    }

    #[test]
    fn dates_are_real_days_or_unknown() {
        for (text, expected) in [
            ("2026-10-23", Some("2026-10-23")),
            ("2026-10-23T18:11:19.117Z", Some("2026-10-23")),
            ("1970-01-01T00:00:00Z", None),
            ("2026-13-01", None),
            ("2026-1-010", None),
            ("tomorrow, maybe", None),
            ("20261023", None),
            ("ñññññññññññ", None),
        ] {
            assert_eq!(day(text).as_deref(), expected, "{text}");
        }
        assert_eq!(day_of(1_790_000_000).as_deref(), Some("2026-09-21"));
        assert_eq!(day_of(i64::MAX), None);
    }
}
