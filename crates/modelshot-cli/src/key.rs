//! The key of a hosted provider in the terminal. No key is ever an argument
//! of a command, written to a file or printed, not even in part.
use crate::{common::Result, stop::Stopped};
use clap::{Args, Subcommand, ValueEnum};
use modelshot_core::study::Provider;
use modelshot_engine::{
    Error, SessionKey,
    display::counted,
    key_in_environment, key_name, keys,
    model_list::{self, Catalog, Trouble},
    names,
    storage::Home,
    vault::{self, Found, Place, Store, Trouble as Refusal},
};
use std::fs::File;
use std::io::{self, Read, Write};
use zeroize::Zeroizing;

/// Where a run takes the key of a hosted provider from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum)]
pub enum KeyFrom {
    /// The environment variable, such as OPENAI_API_KEY, or else the key you saved
    #[default]
    Auto,
    /// Only the environment variable
    Env,
    /// Only the saved key, unlocking the password store if it asks for it
    Saved,
    /// Type it now. It is not shown or saved
    Ask,
    /// One line of standard input
    Stdin,
}

#[derive(Subcommand)]
pub enum Key {
    /// Say which key a run would use for each provider. Opens and contacts nothing
    List,
    /// Keep the key of a provider in the password store of your system
    ///
    /// Modelshot asks for the key and does not show it. A key you saved before
    /// is replaced. The key goes to GNOME Keyring on Linux and to Windows
    /// Credential Manager on Windows, which encrypt it. Modelshot never writes
    /// it to a file, and it saves nothing if the store would not encrypt it.
    /// macOS has no store that Modelshot can use safely, so nothing is saved
    /// there.
    ///
    /// This protects the key if someone gets your disk or a backup. It does not
    /// protect it from a program that runs with your account, which can ask for
    /// it as Modelshot does. Save no key on an account you share.
    Save(Save),
    /// Ask a provider whether it accepts your key, without asking a question
    ///
    /// The provider gets the key and a request for its list of models. No
    /// question of a benchmark is sent. The providers do not say whether this
    /// request is free of charge.
    Check(Check),
    /// Open the password store and say which saved keys can be read
    ///
    /// Your system can ask for the password of the store in a window of its own.
    Unlock,
    /// Delete the saved key of a provider
    Forget {
        /// anthropic, openai, gemini or openrouter
        #[arg(value_parser = hosted)]
        provider: Provider,
    },
}

#[derive(Args)]
pub struct Save {
    /// anthropic, openai, gemini or openrouter
    #[arg(value_parser = hosted)]
    provider: Provider,
    /// Read the key from standard input instead of asking for it, one line
    #[arg(long)]
    stdin: bool,
    /// Save the key that the environment variable of the provider holds now
    #[arg(long, conflicts_with = "stdin")]
    from_env: bool,
}

#[derive(Args)]
pub struct Check {
    /// anthropic, openai, gemini or openrouter
    #[arg(value_parser = hosted)]
    provider: Provider,
    /// Allow sending the key to this provider. No question goes with it
    #[arg(long)]
    allow_remote: bool,
    /// Where to take the key from
    #[arg(long, value_enum, default_value_t, value_name = "WHERE")]
    key_from: KeyFrom,
}

/// A provider that takes a key.
fn hosted(name: &str) -> std::result::Result<Provider, String> {
    keys::HOSTED
        .into_iter()
        .find(|provider| provider.name() == name)
        .ok_or_else(|| "choose anthropic, openai, gemini or openrouter".into())
}

impl Key {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        let home = Home::discover()?;
        let store = vault::system();
        let store = store.as_deref();
        match self {
            Self::List => list(out, &home, store.is_some()),
            Self::Save(args) => args.run(out, &home, store),
            Self::Check(args) => args.run(out, &home, store),
            Self::Unlock => unlock(out, &home, store),
            Self::Forget { provider } => forget(out, &home, store, provider),
        }
    }
}

fn list(out: &mut impl Write, home: &Home, store: bool) -> Result<()> {
    let kept = home.kept_keys();
    for provider in keys::HOSTED {
        let Some(variable) = key_name(provider) else {
            continue;
        };
        let saved = store && kept.contains(&provider);
        let environment = keys::in_environment(provider);
        let (holds, used) = match &environment {
            Ok(Some(_)) => ("a key in", "a run uses the variable"),
            Ok(None) => (
                if keys::too_short(provider) {
                    "an unusable key in"
                } else {
                    "no key in"
                },
                if saved {
                    "a run uses the saved key"
                } else {
                    "a run has no key yet"
                },
            ),
            Err(_) => (
                "an unusable key in",
                "a run stops until you correct the variable",
            ),
        };
        writeln!(
            out,
            "{} · {holds} {variable} · {} · {used}",
            names::provider(provider),
            if saved { "one saved" } else { "none saved" },
        )?;
        let flaw = environment.as_ref().err().map(ToString::to_string);
        if let Some(why) = flaw.or_else(|| cut_short(provider)) {
            writeln!(out, "  {}", names::sentence(&why))?;
        }
        if matches!(environment, Ok(None)) && !saved {
            writeln!(out, "  Create one at {}", keys::page(provider))?;
        }
    }
    if store {
        writeln!(
            out,
            "\nKeys are saved in {}, which this list does not open. Save one with modelshot key save PROVIDER",
            Place::here().name()
        )?;
    } else {
        writeln!(
            out,
            "\nThis system has no password store that Modelshot can use safely, so no key can be saved."
        )?;
    }
    Ok(())
}

impl Save {
    fn run(self, out: &mut impl Write, home: &Home, store: Option<&dyn Store>) -> Result<()> {
        let provider = self.provider;
        // Before anybody types a key that cannot be kept.
        let store = answers(store, provider)?;
        let key = if self.from_env {
            let variable = key_name(provider).unwrap_or_default();
            keys::in_environment(provider)?.ok_or_else(|| {
                cut_short(provider).unwrap_or_else(|| format!("{variable} holds no key"))
            })?
        } else if self.stdin {
            line(&mut input()?)?
        } else {
            writeln!(
                out,
                "The key goes to {}. Create one at {}",
                Place::here().name(),
                keys::page(provider)
            )?;
            ask(provider, "--stdin")?
        };
        keep(out, home, store, provider, &key)
    }
}

/// The password store, once it answered. Without one a person learns what to
/// do instead.
fn answers(store: Option<&dyn Store>, provider: Provider) -> Result<&dyn Store> {
    let store = store.ok_or_else(|| no_store(provider))?;
    if matches!(store.find(provider, false), Err(Refusal::Missing)) {
        return Err(format!(
            "no password store answers on this computer, so no key can be saved. {}",
            instead(provider)
        )
        .into());
    }
    Ok(store)
}

/// Check a key and put it into the store.
fn keep(
    out: &mut impl Write,
    home: &Home,
    store: &dyn Store,
    provider: Provider,
    key: &str,
) -> Result<()> {
    typed(provider, key)?;
    let before = home.kept_keys().contains(&provider);
    tell_if_locked(out, store, provider)?;
    keys::keep(home, store, provider, key.trim())?;
    let instead = if before {
        ", in place of the earlier one"
    } else {
        ""
    };
    writeln!(
        out,
        "Saved your key for {} in {}{instead}.\n{}",
        names::provider(provider),
        Place::here().name(),
        Place::here().protection()
    )?;
    if let Some(variable) = key_name(provider).filter(|_| key_in_environment(provider)) {
        writeln!(
            out,
            "{variable} is set too, and a run takes that key first. Use the saved one with --key-from saved"
        )?;
    }
    Ok(())
}

impl Check {
    fn run(self, out: &mut impl Write, home: &Home, store: Option<&dyn Store>) -> Result<()> {
        let provider = self.provider;
        if !self.allow_remote {
            return Err(permission(provider).into());
        }
        let key = session(out, home, store, provider, self.key_from)?;
        let answer = model_list::list(provider, None, key.as_ref(), true, || false);
        accepted(out, provider, answer)
    }
}

/// What the answer to a request for the list of models says about the key.
fn accepted(
    out: &mut impl Write,
    provider: Provider,
    answer: std::result::Result<Catalog, Error>,
) -> Result<()> {
    let name = names::provider(provider);
    match answer {
        Ok(catalog) => {
            writeln!(
                out,
                "{name} accepted this key and lists {} for it. This does not show that the account has credit.",
                counted(catalog.models.len(), "model")
            )?;
            Ok(())
        }
        Err(Error::ModelList(Trouble::Forbidden)) => Err(format!(
            "{name} does not let this key list models, so this check cannot say whether it can ask questions"
        )
        .into()),
        Err(Error::ModelList(trouble @ (Trouble::Status(_) | Trouble::Unreadable))) => {
            let what = match trouble {
                Trouble::Status(code) => format!("answered with an error, HTTP {code}"),
                _ => "sent no readable answer".into(),
            };
            Err(format!("{name} {what}. This says nothing about the key. Try again later").into())
        }
        Err(Error::ModelList(trouble)) => Err(trouble.explained(provider, None).into()),
        Err(error) => Err(error.into()),
    }
}

/// Why a request for a list of models waits, and what it would send.
pub fn permission(provider: Provider) -> String {
    format!(
        "this sends your key to {}, which answers with its list of models. No question is sent. Add --allow-remote to allow it",
        names::provider(provider)
    )
}

fn unlock(out: &mut impl Write, home: &Home, store: Option<&dyn Store>) -> Result<()> {
    let kept = home.kept_keys();
    let Some(store) = store.filter(|_| !kept.is_empty()) else {
        writeln!(out, "No key is saved, so there is nothing to unlock.")?;
        return Ok(());
    };
    let mut asked = false;
    let mut unread = 0;
    for provider in keys::HOSTED.into_iter().filter(|p| kept.contains(p)) {
        let mut found = keys::find(home, store, provider, false);
        // One store holds them all, so a person is asked once.
        if matches!(found, Ok(Found::Locked)) && !asked {
            asked = true;
            writeln!(out, "{LOCKED}")?;
            found = keys::find(home, store, provider, true);
        }
        let says = match found {
            Ok(Found::Key { readable, .. }) => {
                format!("your saved key can be used{}", exposed(readable))
            }
            other => {
                unread += 1;
                match other {
                    Ok(Found::Nothing) => "the saved key is gone from the password store".into(),
                    Err(notice) => notice.to_string().trim_end_matches('.').to_owned(),
                    _ => "the password store stayed locked".into(),
                }
            }
        };
        writeln!(out, "{} · {says}", names::provider(provider))?;
    }
    if unread > 0 {
        return Err(format!("{} cannot be used", counted(unread, "saved key")).into());
    }
    Ok(())
}

fn forget(
    out: &mut impl Write,
    home: &Home,
    store: Option<&dyn Store>,
    provider: Provider,
) -> Result<()> {
    let told = match store {
        Some(store) => {
            tell_if_locked(out, store, provider)?;
            forgotten(home, store, provider)?
        }
        None => format!("No key for {} is saved.", names::provider(provider)),
    };
    writeln!(out, "{told}")?;
    if let Some(variable) = key_name(provider).filter(|_| key_in_environment(provider)) {
        writeln!(out, "{variable} is still set, so a run uses that key.")?;
    }
    Ok(())
}

/// Delete a key, and say what happened to it. The store has one for each
/// provider, whichever data folder saved it, so a folder that noted none has
/// to look there first.
fn forgotten(home: &Home, store: &dyn Store, provider: Provider) -> Result<String> {
    let name = names::provider(provider);
    let mut whose = String::new();
    if !home.kept_keys().contains(&provider) {
        match store.find(provider, true) {
            Ok(Found::Nothing) => return Ok(format!("No key for {name} is saved.")),
            Err(Refusal::Missing) => {
                return Ok(format!(
                    "Modelshot has saved no key for {name} from this data folder, and the password store does not answer."
                ));
            }
            Err(Refusal::Locked) => {
                return Err(format!(
                    "the password store stayed locked, so nobody can see whether it holds a key for {name}. Nothing was deleted"
                )
                .into());
            }
            _ => {
                whose = format!(
                    " It was saved from another data folder, which has no key for {name} any more either."
                );
            }
        }
    }
    keys::forget(home, store, provider)?;
    Ok(format!(
        "Deleted the saved key for {name} from {}.{whose} The key itself still works. To end it, delete it at {}",
        Place::here().name(),
        keys::page(provider)
    ))
}

/// The window that asks belongs to the system, and it can stay behind others.
const LOCKED: &str =
    "Your password store is locked, and your system asks for its password now. Ctrl+C stops.";

fn tell_if_locked(out: &mut impl Write, store: &dyn Store, provider: Provider) -> Result<()> {
    if matches!(store.find(provider, false), Ok(Found::Locked)) {
        writeln!(out, "{LOCKED}")?;
    }
    Ok(())
}

fn exposed(readable: bool) -> &'static str {
    if readable {
        ". Your password store no longer has a password, so this key is readable in its file. Delete it with modelshot key forget"
    } else {
        ""
    }
}

fn no_store(provider: Provider) -> String {
    format!(
        "this system has no password store that Modelshot can use safely, so no key is saved. {}",
        instead(provider)
    )
}

/// How to give a key that cannot be saved.
fn instead(provider: Provider) -> String {
    format!(
        "Set {}, or type the key for one run with --key-from ask",
        key_name(provider).unwrap_or_default()
    )
}

/// What to say about a variable that holds only a part of a key.
pub fn cut_short(provider: Provider) -> Option<String> {
    let variable = key_name(provider).filter(|_| keys::too_short(provider))?;
    Some(format!(
        "{variable} is set, but its text is too short to be a key. Copy the whole key again"
    ))
}

/// Refuse a choice of key for a provider that takes none.
pub fn taken(provider: Provider, from: KeyFrom) -> Result<()> {
    if key_name(provider).is_some() || from == KeyFrom::Auto {
        return Ok(());
    }
    Err(format!(
        "--key-from is for hosted providers, and {} takes no key. Leave it out",
        provider.name()
    )
    .into())
}

fn missing(provider: Provider) -> String {
    let first = cut_short(provider).unwrap_or_else(|| {
        format!(
            "there is no key for {}. Set {}",
            names::provider(provider),
            key_name(provider).unwrap_or_default()
        )
    });
    format!(
        "{first}, save one with modelshot key save {}, or type it with --key-from ask. Create one at {}",
        provider.name(),
        keys::page(provider)
    )
}

/// The key of a run, after saying where it comes from. `None` leaves the
/// engine to read the environment, or means that this provider takes none.
pub fn session(
    out: &mut impl Write,
    home: &Home,
    store: Option<&dyn Store>,
    provider: Provider,
    from: KeyFrom,
) -> Result<Option<SessionKey>> {
    taken(provider, from)?;
    let Some(variable) = key_name(provider) else {
        return Ok(None);
    };
    match from {
        KeyFrom::Ask => {
            let key = typed(provider, &ask(provider, "--key-from stdin")?)?;
            writeln!(out, "Key · the one you typed")?;
            return Ok(Some(key));
        }
        KeyFrom::Stdin => {
            let key = typed(provider, &line(&mut input()?)?)?;
            writeln!(out, "Key · from standard input")?;
            return Ok(Some(key));
        }
        // One that cannot be used stops here. Nobody expects another key then.
        KeyFrom::Auto | KeyFrom::Env if keys::in_environment(provider)?.is_some() => {
            writeln!(out, "Key · {variable} from the environment")?;
            return Ok(None);
        }
        KeyFrom::Env => return Err(missing(provider).into()),
        KeyFrom::Auto | KeyFrom::Saved => {}
    }
    saved(out, home, store, provider, from == KeyFrom::Saved)
}

/// The key a person saved. The store may only ask for its password when that
/// key was chosen by name.
fn saved(
    out: &mut impl Write,
    home: &Home,
    store: Option<&dyn Store>,
    provider: Provider,
    chosen: bool,
) -> Result<Option<SessionKey>> {
    let name = names::provider(provider);
    let noted = home.kept_keys().contains(&provider);
    let found = match store {
        Some(store) => {
            if chosen && noted {
                tell_if_locked(out, store, provider)?;
            }
            keys::find(home, store, provider, chosen)?
        }
        None if chosen => return Err(no_store(provider).into()),
        None => Found::Nothing,
    };
    match found {
        Found::Key { key, readable } => {
            writeln!(out, "Key · the one you saved for {name}{}", exposed(readable))?;
            Ok(Some(typed(provider, &key)?))
        }
        Found::Locked => Err(format!(
            "your saved key for {name} is behind a locked password store. Unlock it with modelshot key unlock, or use --key-from saved"
        )
        .into()),
        Found::Nothing if noted => Err(format!(
            "your saved key for {name} is gone from the password store. Save it again with modelshot key save {}",
            provider.name()
        )
        .into()),
        Found::Nothing if chosen => Err(format!(
            "there is no saved key for {name}. Save one with modelshot key save {}",
            provider.name()
        )
        .into()),
        Found::Nothing => Err(missing(provider).into()),
    }
}

/// Without a terminal, `instead` is the option that reads standard input.
fn ask(provider: Provider, instead: &str) -> Result<Zeroizing<String>> {
    let prompt = format!("Key for {} (not shown): ", names::provider(provider));
    match rpassword::prompt_password(prompt) {
        Ok(key) => Ok(Zeroizing::new(key)),
        Err(e) if e.kind() == io::ErrorKind::Interrupted => {
            Err(Stopped("stopped before a key was typed".into()).into())
        }
        Err(_) => Err(format!(
            "there is no terminal to type the key in. Give it on standard input with {instead}"
        )
        .into()),
    }
}

/// Standard input without the buffer that std keeps until the program ends,
/// where a second copy of a key would stay.
fn input() -> io::Result<File> {
    #[cfg(unix)]
    let own = std::os::fd::AsFd::as_fd(&io::stdin()).try_clone_to_owned()?;
    #[cfg(windows)]
    let own = std::os::windows::io::AsHandle::as_handle(&io::stdin()).try_clone_to_owned()?;
    Ok(own.into())
}

/// One line, and no more than a key needs. It is read byte by byte, straight
/// into the text that is wiped.
#[expect(clippy::unbuffered_bytes, reason = "a buffer keeps a second copy")]
fn line(input: &mut impl Read) -> Result<Zeroizing<String>> {
    const LONGEST: usize = 4096;
    // Room for all of it, so that no copy stays behind where it grew.
    let mut text = Zeroizing::new(String::with_capacity(LONGEST));
    // What Windows PowerShell puts in front of a text that it pipes in UTF-8.
    let mut mark = "\u{feff}".bytes().peekable();
    for byte in input.bytes() {
        let byte = byte.map_err(|_| "standard input cannot be read")?;
        if text.is_empty() && mark.next_if_eq(&byte).is_some() {
            continue;
        }
        if byte == b'\n' {
            break;
        }
        if !byte.is_ascii() {
            return Err("the key on standard input has a character that no key has".into());
        }
        if text.len() == LONGEST {
            return Err("the line on standard input is too long to be a key".into());
        }
        text.push(byte.into());
    }
    Ok(text)
}

/// A key as somebody typed or saved it, refused when it is another
/// provider's.
fn typed(provider: Provider, key: &str) -> Result<SessionKey> {
    if key.trim().is_empty() {
        return Err("no key was given".into());
    }
    if let Some(flaw) = keys::flaw(provider, key) {
        return Err(flaw.into());
    }
    Ok(SessionKey::new(provider, key.trim())?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::sync::Mutex;

    /// A password store that only exists in this test.
    #[derive(Default)]
    struct Fake {
        keys: Mutex<HashMap<&'static str, String>>,
        /// It opens when somebody is asked for the password.
        locked: Mutex<bool>,
        readable: bool,
        refuses: Option<Refusal>,
    }

    impl Fake {
        fn check(&self) -> std::result::Result<(), Refusal> {
            self.refuses.map_or(Ok(()), Err)
        }
        fn open(&self) {
            *self.locked.lock().unwrap() = false;
        }
        fn holds(&self, provider: Provider) -> Option<String> {
            self.keys.lock().unwrap().get(provider.name()).cloned()
        }
    }

    impl Store for Fake {
        fn keep(&self, provider: Provider, key: &str) -> std::result::Result<(), Refusal> {
            self.check()?;
            self.open();
            let mut keys = self.keys.lock().unwrap();
            keys.insert(provider.name(), key.to_owned());
            Ok(())
        }
        fn find(&self, provider: Provider, unlock: bool) -> std::result::Result<Found, Refusal> {
            self.check()?;
            if unlock {
                self.open();
            }
            if *self.locked.lock().unwrap() {
                return Ok(Found::Locked);
            }
            Ok(self
                .holds(provider)
                .map_or(Found::Nothing, |key| Found::Key {
                    key: Zeroizing::new(key),
                    readable: self.readable,
                }))
        }
        fn forget(&self, provider: Provider) -> std::result::Result<(), Refusal> {
            self.check()?;
            self.keys.lock().unwrap().remove(provider.name());
            Ok(())
        }
    }

    struct Folder(Home);
    impl Folder {
        fn new(name: &str) -> Self {
            let name = format!("modelshot-key-{name}-{}", std::process::id());
            Self(Home(std::env::temp_dir().join(name)))
        }
    }
    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0.0);
        }
    }

    /// What a command says, or its error. No key may be in either.
    fn said(run: impl FnOnce(&mut Vec<u8>) -> Result<()>) -> (String, Option<String>) {
        let mut out = Vec::new();
        let error = run(&mut out).err().map(|e| e.to_string());
        let text = String::from_utf8(out).unwrap();
        for text in [Some(&text), error.as_ref()].into_iter().flatten() {
            assert!(!text.contains("synthetic"), "{text}");
        }
        (text, error)
    }

    #[test]
    fn a_saved_key_is_found_in_what_a_run_or_a_file_would_hold() {
        let folder = Folder::new("inside");
        let (home, mut store) = (&folder.0, Fake::default());
        let text = format!("Is {KEY} a key?");
        let found = |store: &Fake| match keys::none_kept_in(home, store, &[&text]) {
            Err(e) => {
                let told = e.to_string();
                assert!(told.contains("your password store") && !told.contains(KEY));
                true
            }
            Ok(()) => false,
        };
        // Nobody asks a store that keeps no key of Modelshot.
        store.keep(PROVIDER, KEY).unwrap();
        assert!(!found(&store));
        home.note_key(PROVIDER, true).unwrap();
        assert!(found(&store));
        assert!(keys::none_kept_in(home, &store, &"another text").is_ok());
        // Nor is anybody asked for a password.
        *store.locked.lock().unwrap() = true;
        assert!(!found(&store) && *store.locked.lock().unwrap());
        store.refuses = Some(Refusal::Missing);
        assert!(!found(&store));
        assert_eq!(home.kept_keys(), [PROVIDER]);
    }

    const PROVIDER: Provider = Provider::Openrouter;
    const KEY: &str = "sk-or-synthetic-for-tests";

    #[test]
    fn a_saved_key_is_used_when_it_was_noted_and_the_store_is_open() {
        let folder = Folder::new("use");
        let (home, store) = (&folder.0, Fake::default());
        let find = |chosen| said(|out| saved(out, home, Some(&store), PROVIDER, chosen).map(drop));
        // The store has one that nobody noted here, so it is not even asked.
        store.keep(PROVIDER, KEY).unwrap();
        assert!(
            find(true)
                .1
                .unwrap()
                .contains("modelshot key save openrouter")
        );
        keys::keep(home, &store, PROVIDER, KEY).unwrap();
        assert_eq!(
            find(false),
            ("Key · the one you saved for OpenRouter\n".into(), None)
        );
        // A run never makes the system ask for a password unless it was told to.
        *store.locked.lock().unwrap() = true;
        let told = find(false).1.unwrap();
        assert!(told.contains("modelshot key unlock"), "{told}");
        assert!(*store.locked.lock().unwrap());
        let (text, error) = find(true);
        assert!(text.contains("asks for its password") && error.is_none());
        // Deleted somewhere else, which is said once and then forgotten.
        store.forget(PROVIDER).unwrap();
        assert!(find(false).1.unwrap().contains("gone"));
        assert!(home.kept_keys().is_empty());
        let none = said(|out| saved(out, home, None, PROVIDER, true).map(drop)).1;
        assert!(none.unwrap().contains("no password store"));
    }

    #[test]
    fn a_store_without_a_password_is_mentioned_wherever_its_key_is_read() {
        let folder = Folder::new("readable");
        let store = Fake {
            readable: true,
            ..Fake::default()
        };
        keys::keep(&folder.0, &store, PROVIDER, KEY).unwrap();
        for (text, error) in [
            said(|out| saved(out, &folder.0, Some(&store), PROVIDER, false).map(drop)),
            said(|out| unlock(out, &folder.0, Some(&store))),
        ] {
            assert!(text.contains("readable in its file"), "{text}");
            assert_eq!(error, None);
        }
    }

    #[test]
    fn unlocking_asks_once_and_says_what_can_be_used() {
        let folder = Folder::new("unlock");
        let (home, store) = (&folder.0, Fake::default());
        let run = || said(|out| unlock(out, home, Some(&store)));
        assert!(run().0.contains("nothing to unlock"));
        for provider in [Provider::Gemini, PROVIDER, Provider::Openai] {
            keys::keep(home, &store, provider, KEY).unwrap();
        }
        store.forget(Provider::Openai).unwrap();
        *store.locked.lock().unwrap() = true;
        let (text, error) = run();
        assert_eq!(text.matches("asks for its password").count(), 1, "{text}");
        assert_eq!(text.matches("can be used").count(), 2, "{text}");
        assert!(text.contains("OpenAI · the saved key is gone"), "{text}");
        assert_eq!(error.unwrap(), "1 saved key cannot be used");
    }

    #[test]
    fn a_key_that_stays_in_the_store_stays_on_the_list() {
        let folder = Folder::new("forget");
        let (home, mut store) = (&folder.0, Fake::default());
        let run = |store: &Fake| said(|out| forget(out, home, Some(store), PROVIDER));
        assert!(run(&store).0.contains("No key for OpenRouter is saved"));
        keys::keep(home, &store, PROVIDER, KEY).unwrap();
        store.refuses = Some(Refusal::Locked);
        assert!(run(&store).1.unwrap().contains("could not be deleted"));
        assert_eq!(home.kept_keys(), [PROVIDER]);
        store.refuses = None;
        assert!(run(&store).0.contains("Deleted the saved key"));
        assert!(home.kept_keys().is_empty() && store.holds(PROVIDER).is_none());
    }

    /// The store has one key for each provider, whichever data folder saved it.
    #[test]
    fn a_key_that_another_folder_saved_is_deleted_and_not_denied() {
        let (here, there) = (Folder::new("here"), Folder::new("there"));
        let store = Fake::default();
        keys::keep(&there.0, &store, PROVIDER, KEY).unwrap();
        let run = || said(|out| forget(out, &here.0, Some(&store), PROVIDER));
        *store.locked.lock().unwrap() = true;
        let (text, error) = run();
        assert!(text.contains("asks for its password"), "{text}");
        assert!(text.contains("Deleted the saved key"), "{text}");
        assert!(text.contains("saved from another data folder"), "{text}");
        assert!(error.is_none() && store.holds(PROVIDER).is_none());
        assert!(run().0.contains("No key for OpenRouter is saved."));
    }

    #[test]
    fn a_key_is_checked_before_the_store_gets_it() {
        let folder = Folder::new("keep");
        let (home, mut store) = (&folder.0, Fake::default());
        let run = |store: &Fake, key| said(|out| keep(out, home, store, PROVIDER, key));
        for (key, why) in [
            ("\n", "no key was given"),
            ("synthetic one", "key is incomplete"),
            ("sk-ant-synthetic-012", "for Anthropic"),
        ] {
            let error = run(&store, key).1.unwrap();
            assert!(error.contains(why), "{error}");
            assert!(store.holds(PROVIDER).is_none() && home.kept_keys().is_empty());
        }
        assert!(answers(Some(&store), PROVIDER).is_ok());
        assert!(run(&store, KEY).0.contains("Saved your key for OpenRouter"));
        store.refuses = Some(Refusal::Missing);
        let error = answers(Some(&store), PROVIDER).err().unwrap().to_string();
        assert!(error.contains("Set OPENROUTER_API_KEY, or type"), "{error}");
    }

    #[test]
    fn the_answer_of_a_provider_says_whether_it_takes_the_key() {
        let check = |answer| said(|out| accepted(out, PROVIDER, answer));
        let catalog = Catalog {
            provider: PROVIDER,
            models: Vec::new(),
            complete: true,
        };
        let (text, error) = check(Ok(catalog));
        assert!(
            text.contains("accepted") && text.contains("credit"),
            "{text}"
        );
        assert_eq!(error, None);
        for (trouble, told) in [
            (Trouble::Key, "https://openrouter.ai/keys"),
            (Trouble::Forbidden, "cannot say"),
            (Trouble::Timeout, "Try again"),
            (
                Trouble::Status(500),
                "HTTP 500. This says nothing about the key",
            ),
            (Trouble::Unreadable, "This says nothing about the key"),
        ] {
            let error = check(Err(trouble.into())).1.unwrap();
            assert!(error.contains(told), "{error}");
        }
    }

    #[test]
    fn one_line_of_standard_input_is_a_key_and_a_longer_one_is_not() {
        let read = |text: &str| line(&mut text.as_bytes());
        assert_eq!(*read("abc\r\ndef\n").unwrap(), "abc\r");
        assert!(read(&"x".repeat(4097)).is_err());
        assert!(line(&mut [0xff, b'\n'].as_slice()).is_err());
        // Windows PowerShell puts a mark in front, and only there.
        assert_eq!(*read("\u{feff}key\r\n").unwrap(), "key\r");
        assert!(read("key\u{feff}\n").is_err());
        assert!(typed(PROVIDER, " \n").is_err());
        assert!(typed(PROVIDER, "sk-ant-synthetic-0123").is_err());
        assert!(typed(PROVIDER, &format!(" {KEY}\n")).is_ok());
    }
}
