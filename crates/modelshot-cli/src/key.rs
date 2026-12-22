//! The key of a hosted provider in the terminal. No key is ever an argument
//! of a command, written to a file or printed, not even in part.
use crate::common::Result;
use clap::{Subcommand, ValueEnum};
use modelshot_core::study::Provider;
use modelshot_engine::{
    Error, SessionKey, key_in_environment, key_name, keys, names,
    storage::Home,
    vault::{Found, Store},
};
use std::io::{self, BufRead, Read, Write};
use zeroize::Zeroizing;

/// Where a run takes the key of a hosted provider from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum)]
pub enum KeyFrom {
    /// The environment variable, or else the key you saved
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
    /// Say where the key of each provider would come from
    List,
}

impl Key {
    pub fn run(self, _out: &mut impl Write) -> Result<()> {
        match self {
            Self::List => Err("not there yet".into()),
        }
    }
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
    let Some(variable) = key_name(provider) else {
        return Ok(None);
    };
    let name = names::provider(provider);
    let environment = key_in_environment(provider);
    let missing = || -> Result<Option<SessionKey>> { Err(Error::MissingKey(variable).into()) };
    match from {
        KeyFrom::Auto | KeyFrom::Env if environment => {
            writeln!(out, "Key · {variable} from the environment")?;
            Ok(None)
        }
        KeyFrom::Env => missing(),
        KeyFrom::Auto | KeyFrom::Saved => {
            let unlock = from == KeyFrom::Saved;
            let found = match store {
                Some(store) => keys::find(home, store, provider, unlock)?,
                None => Found::Nothing,
            };
            match found {
                Found::Key { key, .. } => {
                    writeln!(out, "Key · the one you saved for {name}")?;
                    Ok(Some(typed(provider, &key)?))
                }
                Found::Locked => Err(format!(
                    "your saved key for {name} is behind a locked password store. Unlock it with modelshot key unlock, or use --key-from saved"
                )
                .into()),
                Found::Nothing if unlock => {
                    Err(format!("there is no saved key for {name}. Save one with modelshot key save").into())
                }
                Found::Nothing => missing(),
            }
        }
        KeyFrom::Ask => {
            let key = Zeroizing::new(
                rpassword::prompt_password(format!("Key for {name} (not shown): ")).map_err(
                    |_| "there is no terminal to type the key in. Use --key-from stdin, env or saved",
                )?,
            );
            Ok(Some(typed(provider, &key)?))
        }
        KeyFrom::Stdin => Ok(Some(typed(provider, &line(&mut io::stdin().lock())?)?)),
    }
}

/// One line, and no more than a key needs.
pub fn line(input: &mut impl BufRead) -> Result<Zeroizing<String>> {
    let mut text = Zeroizing::new(String::new());
    input
        .take(4096)
        .read_line(&mut text)
        .map_err(|_| "the key on standard input is not text")?;
    Ok(text)
}

/// A key as somebody typed or saved it, refused when it is another
/// provider's.
pub fn typed(provider: Provider, key: &str) -> Result<SessionKey> {
    if let Some(flaw) = keys::flaw(provider, key) {
        return Err(flaw.into());
    }
    Ok(SessionKey::new(provider, key.trim())?)
}
