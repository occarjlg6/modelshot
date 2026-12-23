//! The keys of the hosted providers: which key belongs to whom, and keeping
//! one in the password store of the system for a person who asked for that.
//! No key is ever written to a file or a message.
use crate::{
    Error, SessionKey, key_name, names, privacy,
    storage::Home,
    vault::{self, Found, Place, Store, Trouble},
};
use modelshot_core::study::Provider;
use zeroize::Zeroizing;

/// Every provider that takes a key, in the order the clients show them.
pub const HOSTED: [Provider; 4] = [
    Provider::Anthropic,
    Provider::Openai,
    Provider::Gemini,
    Provider::Openrouter,
];

/// Where an account creates its keys.
pub fn page(provider: Provider) -> &'static str {
    match provider {
        Provider::Openai => "https://platform.openai.com/api-keys",
        Provider::Gemini => "https://aistudio.google.com/apikey",
        Provider::Openrouter => "https://openrouter.ai/keys",
        _ => "https://platform.claude.com/keys/api-keys",
    }
}

/// Why a key cannot be used as it was typed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Flaw {
    #[error("This looks like a key for {owner}, not for {provider}.")]
    OtherProvider {
        owner: &'static str,
        provider: &'static str,
    },
    #[error("The key is incomplete or contains spaces. Copy it again.")]
    Incomplete,
}

/// How the keys of each provider start.
const MARKS: [(&str, Provider); 4] = [
    ("sk-ant-", Provider::Anthropic),
    ("sk-or-", Provider::Openrouter),
    ("AIza", Provider::Gemini),
    // Last, because the first two start the same way.
    ("sk-", Provider::Openai),
];

/// Whether this is a key and not the name of a model, which would be sent and
/// saved with every snapshot. The short mark of OpenAI needs a long tail, so
/// that a model may start like that.
pub fn is_key(text: &str) -> bool {
    let text = text.trim();
    MARKS.iter().any(|(mark, provider)| {
        let tail = text.strip_prefix(mark);
        tail.is_some_and(|tail| *provider != Provider::Openai || tail.len() >= 20)
    })
}

/// Whether a longer text, such as a system prompt, has a key in it. A text may
/// speak about keys, so the mark alone is not enough.
pub fn holds_key(text: &str) -> bool {
    let written = |c: char| c.is_ascii_alphanumeric() || "-_".contains(c);
    text.split(|c| !written(c)).any(|word| {
        MARKS.iter().any(|(mark, _)| {
            let enough = if mark.len() > 4 { 8 } else { 20 };
            word.strip_prefix(mark)
                .is_some_and(|tail| tail.len() >= enough)
        })
    })
}

/// Refuse texts that somebody wrote with a key in them. They would be sent or
/// saved. The message never repeats it.
pub fn none_in<'a>(texts: impl IntoIterator<Item = &'a str>) -> Result<(), Error> {
    if texts.into_iter().any(holds_key) {
        return Err(Error::KeyInside);
    }
    Ok(())
}

/// What speaks against a key. One that names another provider is never sent
/// to this one. Nothing typed is no flaw.
pub fn flaw(provider: Provider, typed: &str) -> Option<Flaw> {
    if typed.is_empty() {
        return None;
    }
    let typed = typed.trim();
    let owner = MARKS.iter().find(|(mark, _)| typed.starts_with(mark));
    if let Some((_, owner)) = owner.filter(|(_, owner)| *owner != provider) {
        return Some(Flaw::OtherProvider {
            owner: names::provider(*owner),
            provider: names::provider(provider),
        });
    }
    SessionKey::new(provider, typed)
        .is_err()
        .then_some(Flaw::Incomplete)
}

/// Whether there is a key and nothing speaks against it.
pub fn usable(provider: Provider, typed: &str) -> bool {
    !typed.is_empty() && flaw(provider, typed).is_none()
}

/// The key of a provider in the environment, or why a request cannot use what
/// is there. A placeholder too short to be a key counts as none.
pub fn in_environment(provider: Provider) -> Result<Option<Zeroizing<String>>, Error> {
    let Some((name, key)) = key_name(provider).zip(privacy::environment(provider)) else {
        return Ok(None);
    };
    match flaw(provider, &key) {
        Some(flaw) => Err(Error::KeyFlaw(name, flaw)),
        None => Ok(Some(key)),
    }
}

/// Whether the environment holds something that is too short to be a key, such
/// as one that was cut off while it was copied. It counts as none, and whoever
/// looks for the key has to learn why.
pub fn too_short(provider: Provider) -> bool {
    let value = key_name(provider).and_then(|name| std::env::var(name).ok());
    value.is_some_and(|value| {
        let value = Zeroizing::new(value);
        !value.trim().is_empty() && !privacy::plausible(&value)
    })
}

/// Whether the variable of a provider holds something that is no key of it.
pub fn unusable(provider: Provider) -> bool {
    let value = key_name(provider).and_then(std::env::var_os);
    value.is_some_and(|value| !value.is_empty())
        && !in_environment(provider).is_ok_and(|key| key.is_some())
}

/// What the password store could not do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Notice {
    #[error("No password store is available on this computer, so the key was not saved.")]
    NoStore,
    #[error("The password store stayed locked, so the key was not saved.")]
    NotUnlocked,
    #[error(
        "Your password store has no password, so it would keep the key as readable text. The key was not saved."
    )]
    ReadableStore,
    #[error(
        "Nothing shows that your password store would encrypt the key, so it was not saved. Modelshot can only check GNOME Keyring."
    )]
    UnprovenStore,
    #[error("The password store did not accept the key. It was not saved.")]
    Refused,
    #[error("The data folder cannot be written, so the key was not saved.")]
    NotNoted,
    #[error("Your key is saved, but the password store is not available.")]
    StoreGone,
    #[error("The password store stayed locked.")]
    StayedLocked,
    #[error("Your saved key could not be read.")]
    Unread,
    #[error(
        "The saved copy could not be deleted. Look for Modelshot in Windows Credential Manager to delete it."
    )]
    NotDeletedWindows,
    #[error(
        "The saved copy could not be deleted. Look for Modelshot in the password settings of your system to delete it."
    )]
    NotDeleted,
    #[error("Another program saved a newer key, so nothing was deleted.")]
    Replaced,
}

/// Why a key was not kept.
pub fn unkept(trouble: Trouble) -> Notice {
    match trouble {
        Trouble::Missing => Notice::NoStore,
        Trouble::Locked => Notice::NotUnlocked,
        Trouble::Readable => Notice::ReadableStore,
        Trouble::Unproven => Notice::UnprovenStore,
        Trouble::Refused => Notice::Refused,
    }
}

/// Why a kept key could not be read.
pub fn unread(trouble: Trouble) -> Notice {
    match trouble {
        Trouble::Missing => Notice::StoreGone,
        Trouble::Locked => Notice::StayedLocked,
        _ => Notice::Unread,
    }
}

/// The saved copy is still there.
pub fn undeleted() -> Notice {
    match Place::here() {
        Place::WindowsCredentialManager => Notice::NotDeletedWindows,
        Place::SecretService => Notice::NotDeleted,
    }
}

impl Home {
    /// Write down whether the store has a key of this provider, so that it is
    /// only ever opened for a person who asked for that.
    pub fn note_key(&self, provider: Provider, kept: bool) -> Result<(), Error> {
        let _lock = self.lock()?;
        let mut all = self.kept_keys();
        if all.contains(&provider) == kept {
            return Ok(());
        }
        all.retain(|other| *other != provider);
        if kept {
            all.push(provider);
        }
        self.save_kept_keys(&all)
    }
}

/// Keep a key. It is noted first, so that a key can never be left behind in
/// the store without Modelshot knowing. This can wait for a password.
pub fn keep(home: &Home, store: &dyn Store, provider: Provider, key: &str) -> Result<(), Notice> {
    let before = home.kept_keys().contains(&provider);
    home.note_key(provider, true)
        .map_err(|_| Notice::NotNoted)?;
    store.keep(provider, key).map_err(|trouble| {
        if !before {
            let _ = home.note_key(provider, false);
        }
        unkept(trouble)
    })
}

/// Read a kept key. The store is only asked when a key was noted, and it only
/// asks for a password if `unlock` is set.
pub fn find(
    home: &Home,
    store: &dyn Store,
    provider: Provider,
    unlock: bool,
) -> Result<Found, Notice> {
    if !home.kept_keys().contains(&provider) {
        return Ok(Found::Nothing);
    }
    let found = store.find(provider, unlock).map_err(unread)?;
    if matches!(found, Found::Nothing) {
        let _ = home.note_key(provider, false);
    }
    Ok(found)
}

/// Refuse data that repeats a kept key. A store that is locked or gone cannot
/// tell, and nobody is asked for its password only for this.
pub fn none_kept_in<T: serde::Serialize>(
    home: &Home,
    store: &dyn Store,
    data: &T,
) -> Result<(), Error> {
    let kept = home.kept_keys();
    if kept.is_empty() {
        return Ok(());
    }
    let text = serde_json::to_string(data)?;
    for provider in kept {
        if let Ok(Found::Key { key, .. }) = find(home, store, provider, false)
            && privacy::plausible(&key)
            && privacy::repeats(&text, key.trim())?
        {
            return Err(Error::Credential("your password store"));
        }
    }
    Ok(())
}

/// The same with the data folder and the password store of this person. The
/// window compares with the keys that it holds, and a command holds none.
pub fn none_saved_in<T: serde::Serialize>(data: &T) -> Result<(), Error> {
    match vault::system() {
        Some(store) => none_kept_in(&Home::discover()?, &*store, data),
        None => Ok(()),
    }
}

/// Tells whether two keys are the same without keeping a copy of either.
pub fn mark(key: &str) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    Sha256::digest(key.trim()).into()
}

/// Delete a kept key.
pub fn forget(home: &Home, store: &dyn Store, provider: Provider) -> Result<(), Notice> {
    store.forget(provider).map_err(|_| undeleted())?;
    let _ = home.note_key(provider, false);
    Ok(())
}

#[test]
fn a_key_is_told_from_the_name_of_a_model() {
    let long = format!("sk-{}", "a1".repeat(12));
    for key in [
        "sk-ant-synthetic",
        " sk-or-synthetic",
        "AIzaSynthetic",
        &long,
    ] {
        assert!(is_key(key), "{key}");
    }
    for model in [
        "claude-x",
        "gpt-x",
        "sk-small",
        "vendor/sk-or-x",
        "llama3:8b",
        "",
    ] {
        assert!(!is_key(model), "{model}");
    }
}

/// Only a child of this test has the variable, because changing the one of a
/// running process is not safe.
#[test]
fn a_key_of_another_provider_in_the_environment_is_never_sent() {
    let provider = Provider::Openai;
    if std::env::var_os("MODELSHOT_CHILD").is_some() {
        let told = in_environment(provider).unwrap_err().to_string();
        assert!(told.contains("OPENAI_API_KEY") && told.contains("Anthropic"));
        assert!(!told.contains("synthetic"), "{told}");
        assert!(matches!(
            crate::provider::credential(provider, None),
            Err(Error::KeyFlaw(..))
        ));
        assert!(in_environment(Provider::Gemini).unwrap().is_none());
        assert!(too_short(Provider::Gemini) && !too_short(provider));
        return;
    }
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["a_key_of_another_provider_in", "--test-threads=1"])
        .env("MODELSHOT_CHILD", "1")
        .env("OPENAI_API_KEY", "sk-ant-synthetic-0123456789")
        // A placeholder, which counts as no key.
        .env("GEMINI_API_KEY", "none")
        .stdout(std::process::Stdio::null())
        .status()
        .unwrap();
    assert!(status.success());
}
