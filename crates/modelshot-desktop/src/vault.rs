//! The password store of the operating system, for a key that a person asked
//! to keep. Nothing in here runs before the box beside the key is ticked.
//!
//! The store encrypts what it holds while the person is signed out. It does
//! not hide a key from a program that runs with the account of the person, and
//! no page may say that it does. Linux has a case in which a store writes
//! plain text, so a made-up value goes first and the files are searched for it.
use modelshot_core::study::Provider;
use std::sync::Arc;
use zeroize::Zeroizing;

/// Why the store did not do what was asked.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(super) enum Trouble {
    /// No store answers on this computer, or it was never set up.
    Missing,
    /// It is locked and the person did not open it.
    Locked,
    /// It would keep the key as readable text.
    Readable,
    Refused,
}

/// What the store has for a provider.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(super) enum Found {
    Nothing,
    /// Reading it takes the password of the store.
    Locked,
    Key {
        key: Zeroizing<String>,
        /// Its file shows the key to anyone who opens it.
        readable: bool,
    },
}

/// Every call can wait for the person to unlock the store, so none of them
/// belongs on the thread that draws.
pub(super) trait Store: Send + Sync {
    fn keep(&self, provider: Provider, key: &str) -> Result<(), Trouble>;
    /// Never asks for a password unless `unlock` is set.
    fn find(&self, provider: Provider, unlock: bool) -> Result<Found, Trouble>;
    /// Also succeeds when there is nothing to delete.
    fn forget(&self, provider: Provider) -> Result<(), Trouble>;
}

/// The store of this system. A Mac lets the build that saved a key read it
/// and asks again for any other build, unless Apple knows the developer.
/// Modelshot is not signed that way, so it offers nothing there.
pub(super) fn system() -> Option<Arc<dyn Store>> {
    #[cfg(any(target_os = "linux", windows))]
    return Some(Arc::new(system::System));
    #[cfg(not(any(target_os = "linux", windows)))]
    None
}

/// How the entry is named where a person can look at their passwords.
#[cfg(any(target_os = "linux", windows))]
fn label(provider: Provider) -> String {
    let name = super::editor::provider_label(provider);
    format!("Modelshot: {name} API key")
}

#[cfg(target_os = "linux")]
mod system {
    use super::{Found, Store, Trouble, label};
    use modelshot_core::study::Provider;
    use secret_service::{
        EncryptionType, Error,
        blocking::{Item, SecretService},
    };
    use std::{
        collections::HashMap,
        path::{Path, PathBuf},
        time::{SystemTime, UNIX_EPOCH},
    };
    use zeroize::Zeroizing;

    /// The Secret Service of the desktop session, such as GNOME Keyring.
    pub struct System;

    impl From<Error> for Trouble {
        fn from(error: Error) -> Self {
            match error {
                Error::Locked | Error::Prompt | Error::PromptDisconnected => Self::Locked,
                Error::Unavailable | Error::NoResult | Error::Zbus(_) => Self::Missing,
                _ => Self::Refused,
            }
        }
    }

    fn connect() -> Result<SecretService<'static>, Trouble> {
        // The key crosses the session bus encrypted as well.
        Ok(SecretService::connect(EncryptionType::Dh)?)
    }

    fn named(what: &str) -> HashMap<&str, &str> {
        HashMap::from([("application", "Modelshot"), ("key", what)])
    }

    fn read(item: &Item<'_>) -> Result<Found, Trouble> {
        let secret = Zeroizing::new(item.get_secret()?);
        let key = std::str::from_utf8(&secret).map_err(|_| Trouble::Refused)?;
        Ok(Found::Key {
            key: Zeroizing::new(key.to_owned()),
            readable: in_plain_text(&folders(), key),
        })
    }

    impl Store for System {
        fn keep(&self, provider: Provider, key: &str) -> Result<(), Trouble> {
            let service = connect()?;
            let store = service.get_default_collection()?;
            store.ensure_unlocked().or_else(|_| store.unlock())?;
            // GNOME Keyring writes plain text when it has no password, and
            // does not say so. Try it with a value that opens nothing.
            let now = SystemTime::now().duration_since(UNIX_EPOCH);
            let trial = format!(
                "modelshot-trial-{}-{}",
                std::process::id(),
                now.unwrap_or_default().as_nanos()
            );
            let item = store.create_item(
                "Modelshot: check before saving",
                named("trial"),
                trial.as_bytes(),
                true,
                "text/plain",
            )?;
            let readable = in_plain_text(&folders(), &trial);
            item.delete()?;
            if readable {
                return Err(Trouble::Readable);
            }
            let attributes = named(provider.name());
            store.create_item(
                &label(provider),
                attributes,
                key.as_bytes(),
                true,
                "text/plain",
            )?;
            Ok(())
        }

        fn find(&self, provider: Provider, unlock: bool) -> Result<Found, Trouble> {
            let service = connect()?;
            let found = service.search_items(named(provider.name()))?;
            if let Some(item) = found.unlocked.first() {
                return read(item);
            }
            match found.locked.first() {
                Some(item) if unlock => {
                    item.unlock()?;
                    read(item)
                }
                Some(_) => Ok(Found::Locked),
                None => Ok(Found::Nothing),
            }
        }

        fn forget(&self, provider: Provider) -> Result<(), Trouble> {
            let service = connect()?;
            let found = service.search_items(named(provider.name()))?;
            for item in &found.locked {
                item.unlock()?;
            }
            for item in found.unlocked.iter().chain(&found.locked) {
                item.delete()?;
            }
            Ok(())
        }
    }

    /// Where GNOME Keyring keeps its files, now and before 2010.
    fn folders() -> Vec<PathBuf> {
        let home = std::env::var_os("HOME").map(PathBuf::from);
        let data = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .or_else(|| home.as_ref().map(|home| home.join(".local/share")));
        let old = home.map(|home| home.join(".gnome2"));
        let parents = data.into_iter().chain(old);
        parents.map(|parent| parent.join("keyrings")).collect()
    }

    pub(super) fn in_plain_text(folders: &[PathBuf], secret: &str) -> bool {
        let holds = |path: &Path| {
            // Far above any collection of passwords.
            const LIMIT: u64 = 64 << 20;
            let small = path
                .metadata()
                .is_ok_and(|m| m.is_file() && m.len() <= LIMIT);
            let bytes = small.then(|| std::fs::read(path).ok()).flatten();
            let bytes = Zeroizing::new(bytes.unwrap_or_default());
            bytes
                .windows(secret.len().max(1))
                .any(|part| part == secret.as_bytes())
        };
        folders
            .iter()
            .filter_map(|folder| std::fs::read_dir(folder).ok())
            .flatten()
            .flatten()
            .any(|entry| holds(&entry.path()))
    }
}

#[cfg(windows)]
mod system {
    use super::{Found, Store, Trouble, label};
    use keyring_core::{Entry, Error, api::CredentialStoreApi};
    use modelshot_core::study::Provider;
    use std::collections::HashMap;
    use zeroize::Zeroizing;

    /// Credential Manager, which encrypts with the Windows sign-in.
    pub struct System;

    impl From<Error> for Trouble {
        fn from(error: Error) -> Self {
            match error {
                Error::NoStorageAccess(_) => Self::Locked,
                _ => Self::Refused,
            }
        }
    }

    fn entry(provider: Provider) -> Result<Entry, Trouble> {
        let store = windows_native_keyring_store::Store::new()?;
        let target = label(provider);
        // "Local" stays on this computer. The default travels with the
        // account to the other computers of a company.
        let place = HashMap::from([("target", target.as_str()), ("persistence", "Local")]);
        Ok(store.build("Modelshot", provider.name(), Some(&place))?)
    }

    impl Store for System {
        fn keep(&self, provider: Provider, key: &str) -> Result<(), Trouble> {
            Ok(entry(provider)?.set_password(key)?)
        }

        fn find(&self, provider: Provider, _unlock: bool) -> Result<Found, Trouble> {
            match entry(provider)?.get_password() {
                Ok(key) => Ok(Found::Key {
                    key: Zeroizing::new(key),
                    readable: false,
                }),
                Err(Error::NoEntry) => Ok(Found::Nothing),
                Err(error) => Err(error.into()),
            }
        }

        fn forget(&self, provider: Provider) -> Result<(), Trouble> {
            match entry(provider)?.delete_credential() {
                Ok(()) | Err(Error::NoEntry) => Ok(()),
                Err(error) => Err(error.into()),
            }
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
#[test]
fn a_key_is_found_in_a_file_that_shows_it() {
    let folder = std::env::temp_dir().join(format!("modelshot-vault-{}", std::process::id()));
    std::fs::create_dir(&folder).unwrap();
    let folders = [folder.join("missing"), folder.clone()];
    let shows = |secret| system::in_plain_text(&folders, secret);
    std::fs::write(
        folder.join("login.keyring"),
        b"GnomeKeyring\n\r\0\n\xff\x00",
    )
    .unwrap();
    assert!(!shows("synthetic-key"));
    std::fs::write(folder.join("blank.keyring"), "[1]\nsecret=synthetic-key\n").unwrap();
    assert!(shows("synthetic-key") && !shows("synthetic-kez"));
    std::fs::remove_dir_all(folder).unwrap();
}
