use crate::Error;
use modelshot_core::study::Provider;
use serde::Serialize;

pub(crate) fn key_name(provider: Provider) -> Option<&'static str> {
    match provider {
        Provider::Openai => Some("OPENAI_API_KEY"),
        Provider::Openrouter => Some("OPENROUTER_API_KEY"),
        Provider::Anthropic => Some("ANTHROPIC_API_KEY"),
        Provider::Gemini => Some("GEMINI_API_KEY"),
        _ => None,
    }
}

/// Catch accidental verbatim echoes of bound provider credentials before I/O.
/// Values remain transient. Error text never includes the matching field or value.
pub fn check<T: Serialize>(data: &T) -> Result<(), Error> {
    let mut serialized = None;
    for provider in [
        Provider::Openai,
        Provider::Openrouter,
        Provider::Gemini,
        Provider::Anthropic,
    ] {
        let Some(secret) = key_name(provider)
            .and_then(|k| std::env::var(k).ok())
            .filter(|s| !s.is_empty())
        else {
            continue;
        };
        let text = match &serialized {
            Some(data) => data,
            None => serialized.insert(serde_json::to_string(data)?),
        };
        let encoded = serde_json::to_string(&secret)?;
        if text.contains(&encoded[1..encoded.len() - 1]) {
            return Err(Error::Credential);
        }
    }
    Ok(())
}
