//! The keys of the hosted providers: which key belongs to whom, and keeping
//! one in the password store of the system for a person who asked for that.
//! No key is ever written to a file or a message.
use crate::{
    Error, SessionKey, names,
    storage::Home,
    vault::{Found, Place, Store, Trouble},
};
use modelshot_core::study::Provider;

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

/// How the keys of each provider start.
const MARKS: [(&str, Provider); 4] = [
    ("sk-ant-", Provider::Anthropic),
    ("sk-or-", Provider::Openrouter),
    ("AIza", Provider::Gemini),
    // Last, because the first two start the same way.
    ("sk-", Provider::Openai),
];

/// Whether a key was put where the name of a model belongs. Snapshots and
/// saved models hold that name, so a key must not get into it.
pub fn is_key(name: &str) -> bool {
    let name = name.trim();
    name.len() >= 16 && MARKS.iter().any(|(mark, _)| name.starts_with(mark))
}

/// Why a key cannot be used as it was typed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Flaw {
    #[error("This looks like a key for {owner}, not for {provider}.")]
    OtherProvider {
        owner: &'static str,
        provider: &'static str,
    },
    #[error("This is not a whole key. Copy it again, without spaces.")]
    Incomplete,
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

/// What the password store could not do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Notice {
    #[error("No password store answers on this computer, so the key was not saved.")]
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
    #[error("Your key is saved, but no password store answers.")]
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

/// Delete a kept key.
pub fn forget(home: &Home, store: &dyn Store, provider: Provider) -> Result<(), Notice> {
    store.forget(provider).map_err(|_| undeleted())?;
    let _ = home.note_key(provider, false);
    Ok(())
}
