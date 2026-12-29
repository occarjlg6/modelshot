//! Request limits and post-call stop conditions. Never calculate dollars from tokens.
use super::{Error, asking};
use modelshot_core::{
    bench::Plan,
    study::{Charge, ChargeSource, Model, Provider, Response, Usd},
};
use serde::Deserialize;
use serde_json::value::RawValue;

#[derive(Default, Debug, Clone)]
pub struct Estimate {
    pub max_requests: u64,
    pub estimated_input_tokens: u64,
    pub max_output_tokens: u64,
}

/// Whether requests can be made with these settings. A saved model may hold
/// more than a provider takes, so this is not part of its own validation.
pub fn sendable(m: &Model) -> Result<(), Error> {
    m.validate()?;
    if m.provider.remote() || m.provider.local() {
        super::provider::endpoint(m)?;
    }
    // Other providers take values up to 2. This one answers with an error.
    if m.provider == Provider::Anthropic && m.temperature.is_some_and(|t| t > 1.0) {
        return Err(modelshot_core::study::Error::Settings(
            "Anthropic accepts a temperature between 0 and 1",
        )
        .into());
    }
    Ok(())
}

/// About how many tokens a text is. Each model cuts texts in its own way, and
/// this counts as the more wasteful of the usual ones do: a token for every
/// digit and sign, and one for six letters of a word. Four letters for each
/// token, the usual rule of thumb, gives less than half of what the long
/// questions full of numbers take. Letters that form no word, as in a code,
/// take a token for two.
pub(crate) fn tokens(text: &str) -> u64 {
    #[derive(PartialEq)]
    enum Kind {
        Letter,
        Space,
        Line,
        Sign,
        Other,
    }
    let kind = |byte: &u8| match byte {
        b'a'..=b'z' | b'A'..=b'Z' => Kind::Letter,
        b' ' => Kind::Space,
        b'\n' => Kind::Line,
        0..=0x7f => Kind::Sign,
        _ => Kind::Other,
    };
    // A capital inside a name such as getUser begins another word.
    let same =
        |a: &u8, b: &u8| kind(a) == kind(b) && !(a.is_ascii_lowercase() && b.is_ascii_uppercase());
    let parts = text.as_bytes().chunk_by(same);
    let tenths: u64 = parts
        .map(|part| {
            let length = part.len() as u64;
            match kind(&part[0]) {
                Kind::Letter => 10 * length.div_ceil(if is_word(part) { 6 } else { 2 }),
                // One space belongs to the word behind it.
                Kind::Space => 10 * u64::from(length > 1),
                Kind::Line => 10,
                Kind::Sign => 10 * length,
                // Two or three bytes are one letter of another alphabet.
                Kind::Other => 6 * length,
            }
        })
        .sum();
    tenths.div_ceil(10)
}

/// Whether these letters look like a word, and not like a code, a cipher or a
/// sequence.
fn is_word(letters: &[u8]) -> bool {
    let capitals = letters.iter().filter(|c| c.is_ascii_uppercase()).count();
    let vowel = |c: &u8| b"aeiouy".contains(&c.to_ascii_lowercase());
    capitals < 2 && letters.len() <= 20 && (letters.len() < 4 || letters.iter().any(vowel))
}

pub fn estimate(m: &Model, plan: &Plan) -> Result<Estimate, Error> {
    sendable(m)?;
    let mut result = Estimate::default();
    let times = u64::from(plan.repeats) * (1 + u64::from(asking::retries(m)));
    let system = m.system_prompt.as_deref().map_or(0, tokens);
    for task in &plan.tasks {
        result.estimated_input_tokens += (tokens(&task.prompt) + system) * times;
    }
    result.max_requests = (plan.requests() as u64 * u64::from(asking::requests_per_attempt(m)))
        .min(u64::from(m.max_requests.unwrap_or(u32::MAX)));
    result.max_output_tokens =
        u64::from(m.max_output_tokens.unwrap_or_default()) * result.max_requests;
    Ok(result)
}

pub fn billing_note(provider: Provider) -> &'static str {
    match provider {
        Provider::Mock => "Simulation only. No inference requests or provider billing.",
        Provider::Openrouter => {
            "OpenRouter reports per-request USD via usage.cost or generation data.total_cost. Missing charges stay unknown. Linked provider accounts may bill separately."
        }
        Provider::Anthropic | Provider::Openai => {
            "Exact spending unavailable. Organization billing totals cannot be attributed to individual inference requests."
        }
        Provider::Gemini => {
            "Exact spending unavailable. This Gemini endpoint reports usage without a per-request charge."
        }
        Provider::Manual => {
            "Exact spending unavailable. Manual import has no provider billing endpoint."
        }
        Provider::Compatible | Provider::Ollama => "The local server reports no charge.",
    }
}

pub(crate) struct Budget {
    requests: Option<u32>,
    remaining: Option<Usd>,
}

impl Budget {
    pub fn new(m: &Model) -> Self {
        Self {
            requests: m.max_requests,
            remaining: m.stop_at_usd,
        }
    }
    pub fn reserve(&mut self) -> bool {
        if self.remaining == Some(Usd::ZERO) || self.requests == Some(0) {
            return false;
        }
        if let Some(balance) = &mut self.requests {
            *balance -= 1;
        }
        true
    }
    pub fn reconcile(&mut self, response: &Response) {
        if let Some(limit) = self.remaining {
            // The provider may already have charged us. Stop on unknowns,
            // external billing or an exhausted threshold. Never predict a price.
            self.remaining = Some(match response.usage.charge {
                Some(c) if c.upstream_byok != Some(true) => limit.remaining_after(c.usd),
                _ => Usd::ZERO,
            });
        }
    }
}

#[derive(Deserialize)]
struct RouterCall<'a> {
    #[serde(borrow)]
    usage: Option<RouterUsage<'a>>,
}

#[derive(Deserialize)]
struct RouterUsage<'a> {
    #[serde(borrow)]
    cost: Option<&'a RawValue>,
    is_byok: Option<bool>,
}

#[derive(Deserialize)]
struct RouterLookup<'a> {
    #[serde(borrow)]
    data: Generation<'a>,
}

#[derive(Deserialize)]
struct Generation<'a> {
    id: String,
    #[serde(borrow)]
    total_cost: &'a RawValue,
    is_byok: Option<bool>,
}

pub(crate) fn from_usage(bytes: &[u8]) -> Option<Charge> {
    let u = serde_json::from_slice::<RouterCall>(bytes).ok()?.usage?;
    Some(Charge {
        usd: u.cost?.get().parse().ok()?,
        source: ChargeSource::OpenRouterUsageCost,
        upstream_byok: u.is_byok,
    })
}

pub(crate) fn from_generation(bytes: &[u8], id: &str, linked: Option<bool>) -> Option<Charge> {
    let g = serde_json::from_slice::<RouterLookup>(bytes).ok()?.data;
    if g.id != id {
        return None;
    }
    Some(Charge {
        usd: g.total_cost.get().parse().ok()?,
        source: ChargeSource::OpenRouterGenerationTotalCost,
        // Either source can report separate billing, even if the other disagrees.
        upstream_byok: g.is_byok.max(linked),
    })
}

impl Estimate {
    /// One inference attempt per slot, in plan order, before retries.
    pub fn coverage(&self, plan: &Plan) -> String {
        let calls = (self.max_requests as usize).min(plan.requests());
        let reachable = calls.div_ceil(usize::from(plan.repeats));
        let replay = plan
            .tasks
            .iter()
            .take(reachable)
            .filter(|t| t.track == modelshot_core::bench::Track::Replay)
            .count();
        let marker = if calls < plan.requests() {
            "PARTIAL · "
        } else {
            ""
        };
        format!(
            "{marker}At most {reachable}/{} tasks ({replay} Replay + {} Fresh), {calls}/{} attempts. Retries consume requests. A request cap does not cap cost.",
            plan.tasks.len(),
            reachable - replay,
            plan.requests()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use modelshot_core::study::Status;
    #[test]
    fn exact_quotes_require_evidence() {
        let charge =
            from_usage(br#"{"usage":{"cost":0.000123456789012345,"is_byok":false}}"#).unwrap();
        assert_eq!(charge.usd.to_string(), "0.000123456789012345");
        for bad in [
            r#"{"usage":{"cost":null}}"#,
            r#"{"usage":{"completion_tokens":900}}"#,
            r#"{"usage":{"cost":1e-22}}"#,
        ] {
            assert!(from_usage(bad.as_bytes()).is_none());
        }
        let bytes = br#"{"data":{"id":"g1","total_cost":0.0}}"#;
        assert!(from_generation(bytes, "g2", None).is_none());
        assert_eq!(from_generation(bytes, "g1", None).unwrap().usd, Usd::ZERO);
    }

    #[test]
    fn ollama_preview_counts_a_second_answer_after_a_full_context() {
        let plan = Plan::new(Default::default(), 42, 2).unwrap();
        let mut model = Model::new(Provider::Ollama, "local".into());
        for (retries, limit, expected) in [(0, None, 48), (2, None, 96), (2, Some(7), 7)] {
            model.retries = retries;
            model.max_requests = limit;
            let preview = estimate(&model, &plan).unwrap();
            assert_eq!(preview.max_requests, expected);
            assert_eq!(preview.max_output_tokens, expected * 4096);
        }
        let other = Model::new(Provider::Compatible, "local".into());
        assert_eq!(
            estimate(&other, &plan).unwrap().max_requests,
            plan.requests() as u64
        );
    }

    #[test]
    fn unknown_and_over_threshold_block_further_requests() {
        for value in [None, from_usage(br#"{"usage":{"cost":0.0002}}"#)] {
            let mut b = Budget {
                requests: Some(10),
                remaining: Some("0.0001".parse().unwrap()),
            };
            let mut result = Response::unavailable(Status::Timeout);
            result.usage.charge = value;
            assert!(b.reserve());
            b.reconcile(&result);
            assert!(!b.reserve());
        }
    }
}

#[test]
fn preview_counts_reachable_tasks_separately_from_repeated_attempts() {
    let mut m = Model::new(Provider::Anthropic, "synthetic".into());
    m.max_requests = Some(1);
    let p = Plan::new(Default::default(), 42, 1).unwrap();
    let preview = estimate(&m, &p).unwrap();
    assert!(
        preview
            .coverage(&p)
            .contains("PARTIAL · At most 1/12 tasks (1 Replay + 0 Fresh), 1/12 attempts")
    );
    let p = Plan::new(Default::default(), 42, 2).unwrap();
    m.max_requests = Some(13);
    m.retries = 2;
    assert!(
        estimate(&m, &p)
            .unwrap()
            .coverage(&p)
            .contains("7/12 tasks (6 Replay + 1 Fresh), 13/24 attempts")
    );
}

/// The numbers beside each text are what real models reported or their own
/// programs counted.
#[test]
fn the_estimate_of_tokens_is_near_the_real_number() {
    assert_eq!(tokens(""), 0);
    assert_eq!(tokens("The answer is 1234."), 3 + 4 + 1);
    assert_eq!(tokens("a  b\n\nñ"), 1 + 1 + 1 + 1 + 2);
    assert_eq!(tokens("getUserName"), 3);
    // Between 0.4 and 0.6 for each letter with the models tried.
    assert_eq!(tokens(&"GATTACA".repeat(100)), 350);
    assert_eq!(tokens(&"gattaca".repeat(100)), 350);
    assert_eq!(tokens("XKQZW bcdfg"), 3 + 3);
    let m = Model::new(Provider::Anthropic, "synthetic".into());
    // 12,636 to 14,345 with models of three providers.
    let quick = Plan::new(Default::default(), 42, 1).unwrap();
    let quick = estimate(&m, &quick).unwrap().estimated_input_tokens;
    assert!((13_000..15_000).contains(&quick), "{quick}");
}

#[test]
fn anthropic_refuses_a_temperature_that_its_interface_does_not_take() {
    let mut m = Model::new(Provider::Anthropic, "synthetic".into());
    m.temperature = Some(1.0);
    assert!(sendable(&m).is_ok());
    m.temperature = Some(1.5);
    let refused = sendable(&m).unwrap_err().to_string();
    assert!(refused.contains("between 0 and 1"), "{refused}");
    // A saved record keeps the value it was made with.
    assert!(m.validate().is_ok());
    m.provider = Provider::Openai;
    assert!(sendable(&m).is_ok());
}
