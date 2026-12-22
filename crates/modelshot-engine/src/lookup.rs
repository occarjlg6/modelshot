//! A snapshot or a benchmark by the name a person gives it, so that nobody
//! has to copy a long path. A file that exists always goes first.
use crate::{Error, library, load_pack, storage::Home};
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
        "the pinned baseline is missing or changed. Choose another with modelshot baseline SNAPSHOT"
    )]
    BaselineGone,
    #[error(
        "there is no file {0:?}, and no snapshot has an ID that starts like that. Run modelshot history to see them"
    )]
    Snapshot(String),
    #[error("{0} snapshots have an ID that starts with {1:?}. Type more of it")]
    Several(usize, String),
    #[error("type at least {SHORTEST} characters of the ID")]
    Short,
    #[error(
        "there is no file {0:?}, and no benchmark of your library has that name. Run modelshot benchmark list to see them"
    )]
    Benchmark(String),
    #[error("{0} has no version {1:?} in your library. It has {2}")]
    Version(String, String, String),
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
                let mut all = history.entries.iter().filter(|e| e.id.starts_with(&start));
                let first = all.next();
                match all.count() {
                    0 => first,
                    more => return Err(Lost::Several(more + 1, name.into()).into()),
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
