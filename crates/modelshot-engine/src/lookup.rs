//! A snapshot or a benchmark by the name a person gives it, so that nobody
//! has to copy a long path. A file that exists always goes first.
use crate::{
    Error, library, load_pack,
    saved::{Profile, Saved, SavedModel},
    storage::{Entry, Home},
};
use modelshot_core::bench::Pack;
use std::path::{Path, PathBuf};

/// A name that leads nowhere.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Lost {
    #[error("there are no snapshots yet. Take one with modelshot snapshot")]
    Empty,
    #[error("no baseline is pinned. Choose one with modelshot baseline SNAPSHOT")]
    NoBaseline,
    #[error(
        "the pinned baseline is missing or changed. Choose another with modelshot baseline SNAPSHOT, or pin nothing with modelshot baseline --clear"
    )]
    BaselineGone,
    #[error(
        "there is no file {0:?}, and no snapshot has an ID that starts like that. Run modelshot history to see them"
    )]
    Snapshot(String),
    #[error("several snapshots have an ID that starts with {0:?}. Type more of one of these: {1}")]
    Several(String, String),
    #[error("type at least {SHORTEST} characters of the ID")]
    Short,
    #[error(
        "there is no file {0:?}, and no benchmark of your library has that name. Run modelshot benchmark list to see them"
    )]
    Benchmark(String),
    #[error("{0} has no version {1:?} in your library. It has {2}")]
    Version(String, String, String),
    #[error("no saved model has the name or ID {0:?}. Run modelshot saved model list to see them")]
    Model(String),
    #[error("several saved models are called {0:?}. Type one of {1}")]
    SeveralModels(String, String),
    #[error("no saved profile is called {0:?}. Run modelshot saved profile list to see them")]
    Profile(String),
}

/// Fewer could name another snapshot tomorrow.
const SHORTEST: usize = 4;

/// Whether somebody meant a file: it is there, or it is written like one.
fn file(name: &Path, ending: &str) -> bool {
    name.is_file() || name.components().count() > 1 || name.extension().is_some_and(|e| e == ending)
}

/// The file of a snapshot: a path, `latest`, `baseline`, or the start of the
/// ID of one in the history. Whoever opens it still verifies it.
pub fn snapshot(name: &Path) -> Result<PathBuf, Error> {
    if file(name, "modelshot") {
        return Ok(name.to_owned());
    }
    Home::discover()?.snapshot(&name.to_string_lossy())
}

impl Home {
    /// The file of a snapshot of the history: `latest`, `baseline`, or the
    /// start of its ID.
    pub fn snapshot(&self, name: &str) -> Result<PathBuf, Error> {
        let history = self.history(false)?;
        let of = |id: &str| history.entries.iter().find(|e| e.id == id);
        let found = match name {
            "latest" => Some(history.entries.last().ok_or(Lost::Empty)?),
            "baseline" => {
                let id = self.pinned_id().ok_or(Lost::NoBaseline)?;
                Some(of(&id).ok_or(Lost::BaselineGone)?)
            }
            _ => {
                let start = name.to_ascii_lowercase();
                if start.is_empty() || !start.bytes().all(|b| b.is_ascii_hexdigit()) {
                    return Err(Lost::Snapshot(name.into()).into());
                }
                if start.len() < SHORTEST {
                    return Err(Lost::Short.into());
                }
                let all = history.entries.iter().filter(|e| e.id.starts_with(&start));
                match all.collect::<Vec<_>>()[..] {
                    [] => None,
                    [one] => Some(one),
                    ref several => {
                        // Enough of each to tell them apart.
                        let longer = |e: &&Entry| e.id.chars().take(start.len() + 8).collect();
                        let ids: Vec<String> = several.iter().map(longer).collect();
                        return Err(Lost::Several(name.into(), ids.join(", ")).into());
                    }
                }
            }
        };
        let entry = found.ok_or_else(|| Lost::Snapshot(name.into()))?;
        Ok(entry.path.clone())
    }

    /// A benchmark: a path, `example` for the public one that comes with
    /// Modelshot, or `NAME` or `NAME@VERSION` of the library. Without a
    /// version it is the one saved last.
    pub fn benchmark(&self, name: &Path) -> Result<Pack, Error> {
        match self.benchmark_file(name)? {
            Some(path) => load_pack(&path),
            None => library::example(),
        }
    }

    /// Where that benchmark is. The public example has no file.
    pub fn benchmark_file(&self, name: &Path) -> Result<Option<PathBuf>, Error> {
        if file(name, "modelshot-pack") {
            return Ok(Some(name.to_owned()));
        }
        let typed = name.to_string_lossy();
        let saved = self.benchmarks()?;
        let usable = || saved.iter().filter(|s| s.questions.is_some());
        // A version can be asked for, and a name may hold no @ of its own.
        let (wanted, version) = match typed.split_once('@') {
            Some((name, version)) => (name, Some(version)),
            None => (&*typed, None),
        };
        let same = || usable().filter(|s| s.name.eq_ignore_ascii_case(wanted));
        if let Some(found) = same().find(|s| version.is_none_or(|v| s.version == v)) {
            return Ok(Some(found.path.clone()));
        }
        if let Some(first) = same().next() {
            let mut versions: Vec<_> = same().map(|s| s.version.as_str()).collect();
            versions.dedup();
            return Err(Lost::Version(
                first.name.clone(),
                version.unwrap_or_default().into(),
                versions.join(", "),
            )
            .into());
        }
        if typed == "example" {
            return Ok(None);
        }
        Err(Lost::Benchmark(typed.into_owned()).into())
    }
}

impl Saved {
    /// A model by its alias or its ID, in any case. `PROVIDER:NAME` tells
    /// two of different providers apart.
    pub fn find_model(&self, typed: &str) -> Result<&SavedModel, Error> {
        let typed = typed.trim();
        let same = |a: &str, b: &str| a.to_lowercase() == b.to_lowercase();
        let of = |model: &SavedModel| format!("{}:{}", model.provider.name(), model.name());
        let tests: [&dyn Fn(&SavedModel) -> bool; 4] = [
            &|m| m.alias.as_deref().is_some_and(|alias| same(alias, typed)),
            &|m| m.id == typed,
            &|m| same(&m.id, typed),
            &|m| same(&of(m), typed) || same(&format!("{}:{}", m.provider.name(), m.id), typed),
        ];
        for test in tests {
            let found: Vec<_> = self.models().iter().filter(|m| test(m)).collect();
            match found[..] {
                [] => {}
                [one] => return Ok(one),
                _ => {
                    let names: Vec<_> = found.iter().map(|m| of(m)).collect();
                    return Err(Lost::SeveralModels(typed.into(), names.join(", ")).into());
                }
            }
        }
        Err(Lost::Model(typed.into()).into())
    }

    /// A profile by its name, in any case.
    pub fn find_profile(&self, typed: &str) -> Result<&Profile, Error> {
        let wanted = typed.trim().to_lowercase();
        let mut all = self.profiles().iter();
        all.find(|p| p.name.to_lowercase() == wanted)
            .ok_or_else(|| Lost::Profile(typed.trim().into()).into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use modelshot_core::study::Provider;

    #[test]
    fn a_saved_model_answers_to_its_alias_its_id_or_both_with_the_provider() {
        let mut saved = Saved::default();
        let named = |provider, id: &str, alias: Option<&str>| SavedModel {
            alias: alias.map(str::to_owned),
            ..SavedModel::new(provider, id)
        };
        saved.keep_model(named(Provider::Ollama, "llama3:8b", Some("Fast")));
        saved.keep_model(named(Provider::Openai, "gpt-x", Some("fast")));
        saved.keep_model(named(Provider::Compatible, "gpt-x", None));
        for (typed, provider) in [
            ("LLAMA3:8B", Provider::Ollama),
            ("ollama:fast", Provider::Ollama),
            ("openai:gpt-x", Provider::Openai),
            ("compatible:gpt-x", Provider::Compatible),
        ] {
            assert_eq!(saved.find_model(typed).unwrap().provider, provider);
        }
        for (typed, told) in [
            ("fast", "ollama:Fast, openai:fast"),
            ("gpt-x", "openai:fast, compatible:gpt-x"),
            ("other", "no saved model"),
        ] {
            let error = saved.find_model(typed).unwrap_err().to_string();
            assert!(error.contains(told), "{typed}: {error}");
        }
    }
}
