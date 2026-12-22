use crate::Error;
use modelshot_core::study::Provider;
use serde::Serialize;

/// The environment variable that may hold the key of a hosted provider.
pub fn key_name(provider: Provider) -> Option<&'static str> {
    match provider {
        Provider::Openai => Some("OPENAI_API_KEY"),
        Provider::Openrouter => Some("OPENROUTER_API_KEY"),
        Provider::Anthropic => Some("ANTHROPIC_API_KEY"),
        Provider::Gemini => Some("GEMINI_API_KEY"),
        _ => None,
    }
}

/// Short placeholders such as "1", "mock" or "ollama" occur naturally
/// in evidence. Never allow them to authenticate a remote request either.
pub(crate) fn plausible(value: &str) -> bool {
    value.trim().len() >= 8
}

/// Whether the environment holds a key that a request would use.
pub fn key_in_environment(provider: Provider) -> bool {
    key_name(provider).is_some_and(|name| std::env::var(name).is_ok_and(|v| plausible(&v)))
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
        let Some(name) = key_name(provider) else {
            continue;
        };
        let Some(secret) = std::env::var(name).ok().filter(|s| plausible(s)) else {
            continue;
        };
        let text = match &serialized {
            Some(data) => data,
            None => serialized.insert(serde_json::to_string(data)?),
        };
        let encoded = serde_json::to_string(&secret)?;
        if text.contains(&encoded[1..encoded.len() - 1]) {
            return Err(Error::Credential(name));
        }
    }
    Ok(())
}

/// Provider-bound, memory-only override. No serialization or Debug representation.
#[derive(Clone)]
pub struct SessionKey {
    provider: Provider,
    value: std::sync::Arc<zeroize::Zeroizing<String>>,
}

impl SessionKey {
    pub fn new(provider: Provider, value: &str) -> Result<Self, Error> {
        let name = key_name(provider).ok_or(Error::Options)?;
        if !plausible(value) || !value.bytes().all(|b| b.is_ascii_graphic()) {
            return Err(Error::MissingKey(name));
        }
        Ok(Self {
            provider,
            value: std::sync::Arc::new(zeroize::Zeroizing::new(value.to_owned())),
        })
    }
    pub(crate) fn for_provider(&self, provider: Provider) -> Result<&str, Error> {
        if self.provider != provider {
            return Err(Error::Options);
        }
        Ok(&self.value)
    }
    pub fn check<T: Serialize>(&self, data: &T) -> Result<(), Error> {
        let encoded = serde_json::to_string(self.value.as_str())?;
        if serde_json::to_string(data)?.contains(&encoded[1..encoded.len() - 1]) {
            return Err(Error::Credential("temporary key"));
        }
        Ok(())
    }
}

#[test]
fn transient_keys_are_provider_bound_and_checked_before_dispatch() {
    use crate::{Capture, Permissions, storage::Home};
    use modelshot_core::{bench::Plan, study::Model};
    let text = "synthetic-key-for-tests-only";
    let key = SessionKey::new(Provider::Openai, text).unwrap();
    assert!(key.for_provider(Provider::Anthropic).is_err());
    assert!(SessionKey::new(Provider::Compatible, text).is_err());
    assert!(key.check(&format!("echo {text}")).is_err());
    let mut model = Model::new(Provider::Openai, "synthetic".into());
    model.system_prompt = Some(format!("leaked {text}"));
    let job = Capture {
        model,
        plan: Plan::new(Default::default(), 7, 1).unwrap(),
        parent_id: None,
        answers: None,
    };
    let dir =
        Home(std::env::temp_dir().join(format!("modelshot-key-check-{}", std::process::id())));
    let result = job.save_with_key(
        &dir,
        Some(&dir.0.join("private.modelshot")),
        Permissions::default(),
        |_, _, _| {},
        || false,
        Some(&key),
    );
    assert!(matches!(result, Err(Error::Credential(_))));
    assert!(!dir.0.exists());
}
