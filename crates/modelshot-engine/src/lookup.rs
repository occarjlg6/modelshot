//! A snapshot or a benchmark by the name a person gives it, so that nobody
//! has to copy a long path. A file that exists always goes first.
use crate::{
    Error, display, library, load_pack, names,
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
    #[error("{0} is a folder. Name one snapshot in it")]
    Folder(String),
    #[error(
        "there is no file {0:?}, and no benchmark of your library has that name. Run modelshot benchmark list to see them"
    )]
    Benchmark(String),
    #[error("{0} has no version {1:?} in your library. It has {2}")]
    Version(String, String, String),
    #[error(
        "{0:?} means {1} different benchmarks of your library. Give the file instead of the name:\n  {2}"
    )]
    SeveralBenchmarks(String, usize, String),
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
    let folder = || Lost::Folder(display::path(name)).into();
    if file(name, "modelshot") {
        return if name.is_dir() {
            Err(folder())
        } else {
            Ok(name.to_owned())
        };
    }
    // A folder called latest or like an ID does not hide the snapshot.
    let found = Home::discover()?.snapshot(&name.to_string_lossy());
    found.map_err(|error| match error {
        Error::Lost(Lost::Snapshot(_) | Lost::Short) if name.is_dir() => folder(),
        error => error,
    })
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
    /// version it is the highest one. A name that different benchmarks share
    /// is an error with the files of all of them.
    pub fn benchmark(&self, name: &Path) -> Result<Pack, Error> {
        match self.benchmark_file(name)? {
            Some(path) => load_pack(&path),
            None => library::example(),
        }
    }

    /// Where that benchmark is. The public example has no file.
    pub fn benchmark_file(&self, name: &Path) -> Result<Option<PathBuf>, Error> {
        // A name of the library can end like a file.
        if name.is_file() || name.components().count() > 1 {
            return Ok(Some(name.to_owned()));
        }
        let typed = name.to_string_lossy();
        // It always means the public one, so that a benchmark of the library
        // never changes what a script asks. That one answers to its version.
        if typed == library::PUBLIC {
            return Ok(None);
        }
        let saved = self.benchmarks()?;
        match library::named(&saved, &typed)[..] {
            [] => {}
            [one] => return Ok(Some(one.path.clone())),
            ref several => {
                let files: Vec<_> = several.iter().map(|s| display::typed(&s.path)).collect();
                let files = files.join("\n  ");
                return Err(
                    Lost::SeveralBenchmarks(typed.into_owned(), several.len(), files).into(),
                );
            }
        }
        let (wanted, version) = library::parts(&typed);
        let usable = || saved.iter().filter(|s| s.questions.is_some());
        let same = || usable().filter(|s| s.name.eq_ignore_ascii_case(wanted));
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
        Err(Lost::Benchmark(typed.into_owned()).into())
    }
}

/// The same model as if it had no short name.
fn unnamed(model: &SavedModel) -> SavedModel {
    SavedModel {
        alias: None,
        ..model.clone()
    }
}

/// The names of a saved model, from the shortest to the one that says it all.
fn names_of(model: &SavedModel) -> [String; 3] {
    let name = model.name().to_owned();
    let provider = format!("{}:{name}", model.provider.name());
    let usual = names::usual_address(model.provider);
    let address = format!("{provider}@{}", model.endpoint.as_deref().unwrap_or(usual));
    [name, provider, address]
}

impl Saved {
    /// A model by its alias or its ID, in any case. `PROVIDER:NAME` tells
    /// two of different providers apart, and `PROVIDER:NAME@ADDRESS` two at
    /// different addresses of this computer. With the provider in front, an
    /// exact ID goes before the short name of another model.
    pub fn find_model(&self, typed: &str) -> Result<&SavedModel, Error> {
        let typed = typed.trim();
        match self.called(typed)[..] {
            [] => Err(Lost::Model(typed.into()).into()),
            [one] => Ok(one),
            ref several => {
                let names: Vec<_> = several.iter().map(|m| self.name_of(m)).collect();
                Err(Lost::SeveralModels(typed.into(), names.join(", ")).into())
            }
        }
    }

    /// The shortest name that leads to this model and to no other.
    pub fn name_of(&self, model: &SavedModel) -> String {
        let own = names_of(model);
        let alone = |name: &String| self.called(name)[..] == [model];
        let by_id = names_of(&unnamed(model));
        let mut names = own.iter().chain(&by_id).cloned();
        let [.., address] = &own;
        names.find(alone).unwrap_or_else(|| address.clone())
    }

    /// Everything this name can mean. The first way to read it that finds
    /// something counts.
    fn called(&self, typed: &str) -> Vec<&SavedModel> {
        let same = |a: &str| a.to_lowercase() == typed.to_lowercase();
        let tests: [&dyn Fn(&SavedModel) -> bool; 5] = [
            &|m| m.alias.as_deref().is_some_and(same),
            &|m| m.id == typed,
            &|m| same(&m.id),
            &|m| names_of(&unnamed(m)).iter().any(|name| same(name)),
            &|m| names_of(m).iter().any(|name| same(name)),
        ];
        tests
            .into_iter()
            .map(|test| self.models().iter().filter(|m| test(m)).collect::<Vec<_>>())
            .find(|found| !found.is_empty())
            .unwrap_or_default()
    }

    /// A profile by its name, in any case.
    pub fn find_profile(&self, typed: &str) -> Result<&Profile, Error> {
        self.profile(typed)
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
        saved.keep_model(SavedModel {
            endpoint: Some("http://127.0.0.1:9000".into()),
            ..named(Provider::Compatible, "gpt-x", None)
        });
        // Every name that is offered leads back to its model.
        for model in saved.models() {
            assert_eq!(saved.find_model(&saved.name_of(model)).unwrap(), model);
        }
        for (typed, told) in [
            ("fast", "ollama:Fast, openai:fast"),
            (
                "gpt-x",
                "openai:fast, compatible:gpt-x@http://127.0.0.1:8080, compatible:gpt-x@http://127.0.0.1:9000",
            ),
            ("other", "no saved model"),
        ] {
            let error = saved.find_model(typed).unwrap_err().to_string();
            assert!(error.contains(told), "{typed}: {error}");
        }
        // The ID of one can be the short name of others.
        for (provider, id) in [(Provider::Openai, "fast"), (Provider::Ollama, "FAST")] {
            saved.keep_model(named(provider, id, None));
        }
        assert_eq!(saved.find_model("openai:fast").unwrap().id, "fast");
        for model in saved.models() {
            assert_eq!(saved.find_model(&saved.name_of(model)).unwrap(), model);
        }
    }
}
