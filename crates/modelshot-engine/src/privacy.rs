use crate::Error;
use modelshot_core::study::Provider;
use serde::Serialize;
use zeroize::Zeroizing;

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

/// What the variable of a provider holds. White space around it is no part of
/// it, and HTTP would drop it on the way.
pub(crate) fn environment(provider: Provider) -> Option<Zeroizing<String>> {
    let value = Zeroizing::new(std::env::var(key_name(provider)?).ok()?);
    plausible(&value).then(|| Zeroizing::new(value.trim().to_owned()))
}

/// How the keys of each provider start.
const MARKS: [(&str, Provider); 4] = [
    ("sk-ant-", Provider::Anthropic),
    ("sk-or-", Provider::Openrouter),
    ("AIza", Provider::Gemini),
    // Last, because the first two start the same way.
    ("sk-", Provider::Openai),
];

/// The provider whose keys start like this text.
pub fn key_owner(text: &str) -> Option<Provider> {
    let mut marks = MARKS.iter();
    marks
        .find(|(mark, _)| text.starts_with(mark))
        .map(|(_, owner)| *owner)
}

/// Whether a key was put where a name belongs. Names are saved as they are
/// and shown, so a key must not get into one.
pub fn looks_like_key(name: &str) -> bool {
    let name = name.trim();
    name.len() >= 16 && key_owner(name).is_some()
}

/// The same key, if it can be one of this provider. A value with white space
/// inside is some other text, and one that starts like the key of another
/// provider belongs to that one. Nobody else should receive either.
pub(crate) fn usable(provider: Provider) -> Option<Zeroizing<String>> {
    environment(provider).filter(|value| {
        value.bytes().all(|b| b.is_ascii_graphic())
            && key_owner(value).is_none_or(|owner| owner == provider)
    })
}

/// Whether the variable of a provider holds something that is no key of it.
pub fn unusable_in_environment(provider: Provider) -> bool {
    let value = key_name(provider).and_then(std::env::var_os);
    value.is_some_and(|value| !value.is_empty()) && usable(provider).is_none()
}

/// Whether the environment holds a key that a request would use.
pub fn key_in_environment(provider: Provider) -> bool {
    usable(provider).is_some()
}

/// Whether serialized data repeats a key word for word.
fn repeats(data: &str, key: &str) -> Result<bool, Error> {
    let encoded = Zeroizing::new(serde_json::to_string(key)?);
    Ok(data.contains(&encoded[1..encoded.len() - 1]))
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
        let Some(secret) = environment(provider) else {
            continue;
        };
        let text = match &serialized {
            Some(data) => data,
            None => serialized.insert(serde_json::to_string(data)?),
        };
        if repeats(text, &secret)? {
            return Err(Error::Credential(name));
        }
    }
    Ok(())
}

/// Provider-bound, memory-only override. No serialization or Debug representation.
#[derive(Clone)]
pub struct SessionKey {
    provider: Provider,
    value: std::sync::Arc<Zeroizing<String>>,
}

impl SessionKey {
    pub fn new(provider: Provider, value: &str) -> Result<Self, Error> {
        let name = key_name(provider).ok_or(Error::Options)?;
        if !plausible(value) || !value.bytes().all(|b| b.is_ascii_graphic()) {
            return Err(Error::MissingKey(name));
        }
        Ok(Self {
            provider,
            value: std::sync::Arc::new(Zeroizing::new(value.to_owned())),
        })
    }
    pub(crate) fn for_provider(&self, provider: Provider) -> Result<&str, Error> {
        if self.provider != provider {
            return Err(Error::Options);
        }
        Ok(&self.value)
    }
    pub fn check<T: Serialize>(&self, data: &T) -> Result<(), Error> {
        if repeats(&serde_json::to_string(data)?, &self.value)? {
            return Err(Error::Credential("temporary key"));
        }
        Ok(())
    }
}

/// Only a child of this test has the variable, because changing the one of a
/// running process is not safe.
#[test]
fn white_space_around_a_key_of_the_environment_hides_no_echo() {
    const KEY: &str = "synthetic-key-with-blanks-around";
    if std::env::var_os("MODELSHOT_CHILD").is_some() {
        assert_eq!(environment(Provider::Openai).unwrap().as_str(), KEY);
        assert!(key_in_environment(Provider::Openai));
        assert!(matches!(
            check(&format!("the answer repeats {KEY}.")),
            Err(Error::Credential("OPENAI_API_KEY"))
        ));
        assert!(check(&"the answer repeats nothing").is_ok());
        // It is not sent, and still kept out of every file.
        assert!(environment(Provider::Gemini).is_some());
        assert!(!key_in_environment(Provider::Gemini));
        // Neither is the key of another provider.
        assert!(environment(Provider::Anthropic).is_some());
        assert!(!key_in_environment(Provider::Anthropic));
        return;
    }
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["white_space_around_a_key", "--test-threads=1"])
        .env("MODELSHOT_CHILD", "1")
        .env("OPENAI_API_KEY", format!("  {KEY}\r\n"))
        .env("GEMINI_API_KEY", "not a key at all")
        .env("ANTHROPIC_API_KEY", "sk-or-wrong-place")
        .stdout(std::process::Stdio::null())
        .status()
        .unwrap();
    assert!(status.success());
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
