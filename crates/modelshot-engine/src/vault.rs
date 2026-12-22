//! The password store of the operating system, for a key that a person asked
//! to keep. Nothing in here runs before that person says so.
//!
//! The store encrypts what it holds while the person is signed out. It does
//! not hide a key from a program that runs with the account of the person, and
//! no page may say that it does. On Linux the store may be any program, and the
//! usual one writes plain text when it has no password. So a made-up value goes
//! first, and a key follows only once a file shows that it was encrypted.
use modelshot_core::study::Provider;
use std::sync::Arc;
use zeroize::Zeroizing;

/// Why the store did not do what was asked.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub enum Trouble {
    /// No store answers on this computer, or it was never set up.
    Missing,
    /// It is locked and the person did not open it.
    Locked,
    /// It would keep the key as readable text.
    Readable,
    /// Nothing shows that it encrypts what it keeps.
    Unproven,
    Refused,
}

/// What the store has for a provider.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub enum Found {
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
pub trait Store: Send + Sync {
    fn keep(&self, provider: Provider, key: &str) -> Result<(), Trouble>;
    /// Never asks for a password unless `unlock` is set.
    fn find(&self, provider: Provider, unlock: bool) -> Result<Found, Trouble>;
    /// Also succeeds when there is nothing to delete.
    fn forget(&self, provider: Provider) -> Result<(), Trouble>;
}

/// The program that holds the passwords on this system.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    WindowsCredentialManager,
    /// The Secret Service of a Linux desktop, such as GNOME Keyring.
    SecretService,
}

impl Place {
    pub fn here() -> Self {
        if cfg!(windows) {
            Self::WindowsCredentialManager
        } else {
            Self::SecretService
        }
    }

    /// In the middle of a sentence.
    pub fn name(self) -> &'static str {
        match self {
            Self::WindowsCredentialManager => "Windows Credential Manager",
            Self::SecretService => "the password store of your system",
        }
    }

    /// What keeping a key there protects from, and what it does not.
    pub fn protection(self) -> &'static str {
        match self {
            Self::WindowsCredentialManager => {
                "It is encrypted with your Windows sign-in. That protects the key if someone gets your disk or a backup, as long as your Windows account has a password. It does not protect it from a program that runs with your account, which can ask for it as Modelshot does."
            }
            Self::SecretService => {
                "It is encrypted with the password of that store, usually the one you sign in with. That protects the key if someone gets your disk or a backup, as well as that password does. It does not protect it from a program that runs with your account, which can ask for it as Modelshot does."
            }
        }
    }
}

/// The store of this system. A Mac lets the build that saved a key read it
/// and asks again for any other build, unless Apple knows the developer.
/// Modelshot is not signed that way, so it offers nothing there.
pub fn system() -> Option<Arc<dyn Store>> {
    #[cfg(any(target_os = "linux", windows))]
    return Some(Arc::new(system::System));
    #[cfg(not(any(target_os = "linux", windows)))]
    None
}

/// How the entry is named where a person can look at their passwords.
#[cfg(any(target_os = "linux", windows))]
fn label(provider: Provider) -> String {
    format!("Modelshot: {} API key", crate::names::provider(provider))
}

#[cfg(target_os = "linux")]
mod system {
    use super::{Found, Store, Trouble, label};
    use modelshot_core::study::Provider;
    use secret_service::{
        EncryptionType, Error, SearchItemsResult,
        blocking::{Item, SecretService},
    };
    use std::{
        collections::{BTreeMap, HashMap},
        path::PathBuf,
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

    /// The entries of a provider. A locked store may hide what it has, so
    /// having none counts only once it is there and open.
    fn search<'a>(
        service: &'a SecretService<'_>,
        provider: Provider,
        unlock: bool,
    ) -> Result<SearchItemsResult<Item<'a>>, Trouble> {
        let found = service.search_items(named(provider.name()))?;
        if !found.unlocked.is_empty() || !found.locked.is_empty() {
            return Ok(found);
        }
        let store = service.get_default_collection()?;
        if !store.is_locked()? {
            return Ok(found);
        }
        if !unlock {
            return Err(Trouble::Locked);
        }
        store.unlock()?;
        Ok(service.search_items(named(provider.name()))?)
    }

    fn read(item: &Item<'_>) -> Result<Found, Trouble> {
        let secret = Zeroizing::new(item.get_secret()?);
        let key = std::str::from_utf8(&secret).map_err(|_| Trouble::Refused)?;
        Ok(Found::Key {
            key: Zeroizing::new(key.to_owned()),
            readable: shown(&files(&folders()), key),
        })
    }

    impl Store for System {
        fn keep(&self, provider: Provider, key: &str) -> Result<(), Trouble> {
            let service = connect()?;
            let store = service.get_default_collection()?;
            let folders = folders();
            if files(&folders).is_empty() {
                return Err(Trouble::Unproven);
            }
            store.ensure_unlocked().or_else(|_| store.unlock())?;
            // Try it with a value that opens nothing.
            let now = SystemTime::now().duration_since(UNIX_EPOCH);
            let trial = format!(
                "modelshot-trial-{}-{}",
                std::process::id(),
                now.unwrap_or_default().as_nanos()
            );
            let before = files(&folders);
            let item = store.create_item(
                "Modelshot: check before saving",
                named("trial"),
                trial.as_bytes(),
                true,
                "text/plain",
            )?;
            let after = files(&folders);
            item.delete()?;
            proof(&before, &after, &trial)?;
            let attributes = named(provider.name());
            let item = store.create_item(
                &label(provider),
                attributes,
                key.as_bytes(),
                true,
                "text/plain",
            )?;
            if shown(&files(&folders), key) {
                item.delete()?;
                return Err(Trouble::Readable);
            }
            Ok(())
        }

        fn find(&self, provider: Provider, unlock: bool) -> Result<Found, Trouble> {
            let service = connect()?;
            let found = match search(&service, provider, unlock) {
                Err(Trouble::Locked) if !unlock => return Ok(Found::Locked),
                found => found?,
            };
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
            let found = search(&service, provider, true)?;
            for item in &found.locked {
                item.unlock()?;
            }
            for item in found.unlocked.iter().chain(&found.locked) {
                item.delete()?;
            }
            Ok(())
        }
    }

    type Files = BTreeMap<PathBuf, Zeroizing<Vec<u8>>>;

    /// Where GNOME Keyring keeps its files, now and before 2010. It may have
    /// been started with another data folder than Modelshot, so both count.
    fn folders() -> Vec<PathBuf> {
        let path = |name| std::env::var_os(name).map(PathBuf::from);
        let data = path("XDG_DATA_HOME").filter(|path| path.is_absolute());
        let home = path("HOME");
        let usual = home.as_ref().map(|home| home.join(".local/share"));
        let old = home.map(|home| home.join(".gnome2"));
        let parents = [data, usual, old].into_iter().flatten();
        parents.map(|parent| parent.join("keyrings")).collect()
    }

    pub(super) fn files(folders: &[PathBuf]) -> Files {
        // Far above any collection of passwords.
        const LIMIT: u64 = 64 << 20;
        let entries = folders.iter().filter_map(|folder| folder.read_dir().ok());
        entries
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                path.metadata()
                    .is_ok_and(|m| m.is_file() && m.len() <= LIMIT)
            })
            .filter_map(|path| {
                let bytes = Zeroizing::new(std::fs::read(&path).ok()?);
                Some((path, bytes))
            })
            .collect()
    }

    pub(super) fn shown(files: &Files, secret: &str) -> bool {
        let secret = secret.as_bytes();
        files.values().any(|bytes| {
            bytes
                .windows(secret.len().max(1))
                .any(|part| part == secret)
        })
    }

    /// Whether the trial value ended up in an encrypted file. GNOME Keyring
    /// starts one with a mark of its own, which it leaves out of the readable
    /// file it writes when it has no password.
    pub(super) fn proof(before: &Files, after: &Files, trial: &str) -> Result<(), Trouble> {
        const MARK: &[u8] = b"GnomeKeyring\n\r\0\n";
        if shown(after, trial) {
            return Err(Trouble::Readable);
        }
        let encrypted = after
            .iter()
            .any(|(path, bytes)| before.get(path) != Some(bytes) && bytes.starts_with(MARK));
        encrypted.then_some(()).ok_or(Trouble::Unproven)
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
fn a_store_has_to_prove_that_it_encrypts() {
    use system::{files, proof, shown};
    let folder = std::env::temp_dir().join(format!("modelshot-vault-{}", std::process::id()));
    std::fs::create_dir(&folder).unwrap();
    let all = || files(&[folder.join("missing"), folder.clone()]);
    let write = |name: &str, bytes: &[u8]| std::fs::write(folder.join(name), bytes).unwrap();
    let nothing = all();
    assert!(nothing.is_empty());
    assert_eq!(proof(&nothing, &nothing, "trial"), Err(Trouble::Unproven));
    // Encrypted, and written while the trial was kept.
    write("login.keyring", b"GnomeKeyring\n\r\0\n\x01");
    let first = all();
    assert_eq!(proof(&nothing, &first, "trial"), Ok(()));
    // The same file as before says nothing about the trial.
    assert_eq!(proof(&first, &first, "trial"), Err(Trouble::Unproven));
    write("login.keyring", b"GnomeKeyring\n\r\0\n\x02");
    assert_eq!(proof(&first, &all(), "trial"), Ok(()));
    // Nor does a file of another kind.
    let second = all();
    write("other.wallet", b"KWALLET\n\r\0\r\n");
    assert_eq!(proof(&second, &all(), "trial"), Err(Trouble::Unproven));
    // Readable text is found, whatever else was written.
    write("blank.keyring", b"[1]\nsecret=trial\n");
    write("login.keyring", b"GnomeKeyring\n\r\0\n\x03");
    assert_eq!(proof(&second, &all(), "trial"), Err(Trouble::Readable));
    assert!(shown(&all(), "trial") && !shown(&all(), "trail"));
    std::fs::remove_dir_all(folder).unwrap();
}
