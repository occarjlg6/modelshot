//! Local workflows for Modelshot clients. All provider access is opt-in.
//! Inspection, reports, regrading and comparisons have no networking dependency.

pub mod account;
pub mod asking;
mod budget;
pub mod catalog;
pub mod checkpoint;
pub mod clipboard;
pub mod diff;
pub mod display;
pub mod draft;
pub mod example;
pub mod interface;
pub mod keys;
pub mod library;
pub mod lookup;
pub mod manual;
pub mod model_list;
pub mod names;
pub mod numbers;
mod privacy;
mod provider;
pub mod report;
pub mod rows;
pub mod sandbox;
pub mod saved;
pub mod schedule;
pub mod search;
pub mod share;
pub mod sheet;
pub mod storage;
pub mod told;
pub mod vault;
pub mod view;
pub mod watch;

pub use budget::{Estimate, billing_note, estimate, sendable};
pub use modelshot_card as card;
use modelshot_core::{
    bench::{Plan, Rubric, Track},
    study::{
        self, JudgeEvidence, Model, Observation, Provider, Record, Response, Status, judge_prompt,
    },
};
pub use privacy::{SessionKey, check as ensure_private, key_in_environment, key_name};
use provider::ClientSession;
use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the snapshot is saved in {path}, but the file with the answers of its run could not be moved away. You can delete that file, which ends in .pending", path = display::path(.0))]
    Cleanup(PathBuf),
    #[error(
        "the answers in this file cannot be read. It is damaged, or a newer version of Modelshot made it. Update Modelshot, or move the file away"
    )]
    Checkpoint,
    /// A person took a snapshot for the file of an interrupted run.
    #[error("this is a finished snapshot, so there is nothing to recover. Run modelshot inspect {} to read it", display::typed_path(.0))]
    Finished(PathBuf),
    #[error("this run is still going on. Wait until it ends, or stop it")]
    CheckpointBusy,
    #[error(
        "files on this disk cannot be locked, so two programs could change one at the same time. Use a folder on a disk of this computer, not on a network disk"
    )]
    NoLock,
    #[error("incompatible snapshots for a paired report")]
    Incompatible,
    #[error("local storage error: {0}")]
    Io(#[from] std::io::Error),
    #[error("could not save {0}: {1}")]
    Kept(&'static str, std::io::Error),
    #[error("cannot delete the file {path}. {1}. Close the programs that use it and check its permissions, then try again", path = display::path(.0))]
    Undeleted(PathBuf, std::io::Error),
    /// No file can be made in this folder.
    #[error("cannot save a file in the folder {path}. {1}. Check its permissions and the free space, or choose another folder", path = display::path(.0))]
    Folder(PathBuf, std::io::Error),
    /// Only Windows refuses names that others take.
    #[error("Windows cannot give a file the name {name}. Choose another one, for example with only letters and digits", name = display::path(.0))]
    Name(PathBuf),
    /// A run or a judge that ended before its first request.
    #[error("{0}. Nothing was sent")]
    Unsent(Box<Self>),
    #[error("MODELSHOT_HOME must be an absolute path")]
    RelativeHome,
    #[error("could not find a user data folder. Set MODELSHOT_HOME")]
    Home,
    #[error(
        "cannot read preferences.json safely. Check its format and permissions or use modelshot config --reset to put the file aside and restore offline defaults"
    )]
    Preferences,
    #[error(
        "cannot read saved.json safely. Your models and profiles are still in that file, and nothing will be written over it. Correct the file, or use modelshot saved reset to put it aside and start with an empty list"
    )]
    SavedFile,
    #[error("{0}")]
    Saved(&'static str),
    #[error("could not write new defaults. Previous preferences are preserved at {path}", path = display::path(.0))]
    Reset(PathBuf),
    #[error("a schedule needs at least one run, and a finite number of runs for a hosted provider")]
    Schedule,
    #[error(
        "invalid interval. Use a whole number and a unit, such as 30m, 6h or 1d, from 1s to 365d. The units are s, m, h, d and w"
    )]
    Interval,
    #[error(
        "this file uses the first snapshot format. It has one grading method and compares only with files of the same format"
    )]
    FirstFormat,
    #[error(transparent)]
    Legacy(#[from] modelshot_core::Error),
    #[error(transparent)]
    Core(#[from] study::Error),
    #[error(transparent)]
    Bench(#[from] modelshot_core::bench::Error),
    #[error(
        "invalid provider model ID. Gemini requires a bare model name using letters, digits, dot, underscore or hyphen without a leading dot. Write it without \"models/\" in front"
    )]
    InvalidModel,
    #[error("this provider needs a key. Enter or save one, or set {0} in the environment")]
    MissingKey(&'static str),
    #[error("the key in {0} cannot be used. {1}")]
    KeyFlaw(&'static str, keys::Flaw),
    #[error("remote access requires explicit --allow-remote")]
    Consent,
    #[error(transparent)]
    ModelList(#[from] model_list::Trouble),
    #[error("could not initialize a verified HTTPS client")]
    Transport,
    #[error("refusing to use or save data containing a provider credential from {0}")]
    Credential(&'static str),
    /// Something that a person wrote looks like a key, whoever it belongs to.
    #[error("this holds what looks like an API key, which is never kept here. Take it out")]
    KeyInside,
    #[error("output {path} already exists. Choose a new filename to preserve the original", path = display::path(.0))]
    Exists(PathBuf),
    #[error(
        "this name is taken by {path}, which holds the answers of a run that was interrupted or is still going on. Save them with modelshot recover {file} and then delete that file, or choose another name for --out",
        path = display::path(.0),
        file = display::typed_path(.0)
    )]
    Pending(PathBuf),
    /// The run was not saved as a snapshot. This checkpoint holds its answers.
    #[error("{1}")]
    Unsaved(PathBuf, Box<Self>),
    /// Neither the checkpoint nor a snapshot took it. The answers before it
    /// are in the checkpoint.
    #[error(
        "{0}. The last answer is lost, because the file for the answers did not take it either"
    )]
    LastLost(Box<Self>),
    #[error(
        "{0}. The file for the answers failed too, so no answer of this run is kept. Its requests can still have cost money"
    )]
    AllLost(Box<Self>),
    /// What was paid for is in the history, because its own place failed.
    #[error("the snapshot could not be saved in the file you named, so it is in your history, at {path}. {why}", path = display::path(.0), why = names::capital(&.1.to_string()))]
    Elsewhere(PathBuf, Box<Self>),
    #[error("the snapshot could not be saved, neither in the file you named nor in your history. {one}. {other}", one = names::capital(&.0.to_string()), other = names::capital(&.1.to_string()))]
    Nowhere(Box<Self>, Box<Self>),
    #[error(
        "a snapshot holds up to 64 MiB, and this one has no room for another answer. Use fewer questions or attempts"
    )]
    Full,
    /// The checkpoint took no more answers, so nothing else was asked. What
    /// had arrived is in this snapshot.
    #[error("the run ended early, because the file for its answers took no more. {why}. The answers that had arrived are saved in {path}", path = display::path(.0), why = names::capital(&.1.to_string()))]
    Ended(PathBuf, Box<Self>),
    #[error("could not read {path}. {why}", why = names::capital(.1), path = display::path(.0))]
    Input(PathBuf, String),
    #[error(
        "the sheet {path} and the private file beside it do not belong together. Use the two files that were saved together",
        path = display::path(.0)
    )]
    SheetPair(PathBuf),
    #[error(
        "the sheet {path} has {1} entries instead of {2}. Put back the entries that were removed, or take out those that were added",
        path = display::path(.0)
    )]
    SheetEntries(PathBuf, usize, usize),
    #[error(
        "manual sheet entry {0} ({1}) has a mismatched task, prompt or attempt, or an answer over 32 KiB"
    )]
    ManualEntry(usize, String),
    #[error("invalid JSON document")]
    Json(#[from] serde_json::Error),
    #[error("manual responses do not match the saved plan or exceed the response size limit")]
    Manual,
    #[error("the judge must use a supported API or local model and return a valid rubric verdict")]
    Judge,
    #[error("invalid simulation or provider settings")]
    Options,
    #[error(
        "Save the spreadsheet as CSV and choose that file, or copy its two columns and paste them in a new benchmark."
    )]
    Spreadsheet,
    #[error(
        "This file is larger than 1 MiB. A benchmark holds up to 50 questions, so keep only their rows."
    )]
    ManyRows,
    #[error("This file is not plain text. Save the spreadsheet as CSV in UTF-8.")]
    NotText,
    #[error("your library cannot be read. Check that {path} is a folder that you can open", path = display::path(.0))]
    Library(PathBuf),
    #[error(
        "{path} holds rows of questions, not a finished benchmark. Make one with modelshot benchmark new --from FILE",
        path = display::path(.0)
    )]
    Rows(PathBuf),
    #[error(
        "{path} is a benchmark that is still being written. Save it with modelshot benchmark save FILE, then use its name",
        path = display::path(.0)
    )]
    Unfinished(PathBuf),
    #[error(
        "{path} is a file for a marketplace. Publish it with modelshot marketplace publish FILE, or add it to a folder with modelshot marketplace accept FILE --catalog FOLDER",
        path = display::path(.0)
    )]
    Listed(PathBuf),
    #[error("{path} has the ending of another kind of file. Use a name such as quiz.json", path = display::path(.0))]
    SheetName(PathBuf),
    #[error(transparent)]
    Lost(#[from] lookup::Lost),
    #[error("could not read the marketplace. {0}")]
    Marketplace(&'static str),
    #[error(
        "a marketplace is a folder or an address that starts with https:// and holds no user name, ? or #. An address that starts with http:// works only on this computer, such as http://127.0.0.1:8000"
    )]
    MarketplaceSource,
    /// What a marketplace with accounts has refused.
    #[error("{0}")]
    Service(account::Refusal),
    #[error("sign in to the marketplace again")]
    SignedOut,
    #[error(
        "MODELSHOT_MARKETPLACE must be a folder, an https address or an http address on this computer, without a user name, ? or #"
    )]
    MarketplaceVariable,
    #[error("this benchmark cannot be used: {0}")]
    Listing(#[from] modelshot_core::listing::Rejected),
    #[error(
        "this benchmark cannot be used: it differs from the one in the list. Refresh the list and try again"
    )]
    Differs,
}

/// Ephemeral permissions are never read from imported files.
#[derive(Clone, Copy, Default)]
pub struct Permissions {
    pub allow_remote: bool,
    pub execute_code: bool,
}

fn read_file(path: &Path, limit: u64) -> Result<Vec<u8>, Error> {
    study::read_bounded(path, limit).map_err(|e| {
        let detail = match e {
            study::Error::TooLarge => {
                format!(
                    "It is larger than the limit of {} MiB",
                    limit / (1024 * 1024)
                )
            }
            study::Error::Io(e) if e.kind() == std::io::ErrorKind::NotFound => {
                "There is no file with this name. Check the name and the folder".into()
            }
            study::Error::Io(e) => e.to_string(),
            _ => e.to_string(),
        };
        Error::Input(path.into(), detail)
    })
}

/// What to do with a file in the letters of one country.
pub const NOT_TEXT: &str = "It is not UTF-8 text. Save it as UTF-8 in your editor";

/// Errors may include field names, but never arbitrary JSON values or raw text.
fn read_input<T: serde::de::DeserializeOwned>(path: &Path, limit: u64) -> Result<T, Error> {
    let bytes = read_file(path, limit)?;
    // Some editors put a mark in front of the text, or write UTF-16.
    let text = library::exact(bytes).ok_or_else(|| Error::Input(path.into(), NOT_TEXT.into()))?;
    serde_json::from_str(&text).map_err(|e| {
        let text = e.to_string();
        // The value of a rule or a provider comes from a fixed list, which a
        // newer version can make longer.
        let kinds = [
            ("unknown field", "unknown field", ""),
            ("missing field", "missing field", ""),
            ("duplicate field", "duplicate field", ""),
            (
                "unknown variant",
                "unknown value",
                ". Check its spelling, or update Modelshot",
            ),
        ];
        let kind = kinds.into_iter().find(|(k, ..)| text.starts_with(k));
        let field = text.split('\x60').nth(1).filter(|s| {
            s.len() <= 64
                && s.bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"-_".contains(&c))
                && ensure_private(s).is_ok()
        });
        let (detail, help) = match (kind, field) {
            (Some((_, k, help)), Some(name)) => (format!("{k} {name:?}"), help),
            _ => ("invalid JSON or unexpected field type".into(), ""),
        };
        let place = format!("line {}, column {}", e.line(), e.column());
        Error::Input(path.into(), format!("{detail} at {place}{help}"))
    })
}

pub fn load_pack(path: &Path) -> Result<modelshot_core::bench::Pack, Error> {
    let pack: modelshot_core::bench::Pack =
        read_input(path, 4 * 1024 * 1024).map_err(|e| library::not_yet(path).unwrap_or(e))?;
    pack.validate()
        .map_err(|e| Error::Input(path.into(), e.to_string()))?;
    ensure_private(&pack)?;
    Ok(pack)
}

pub fn require_new(path: &Path) -> Result<(), Error> {
    study::fit_name(path).map_err(|e| storage::unwritable(path, e.into()))?;
    match path.symlink_metadata() {
        Ok(_) => Err(Error::Exists(path.into())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(Error::Folder(storage::folder_of(path), e)),
    }
}

/// The same for the name of a snapshot. The checkpoint of an earlier run
/// under this name holds answers that somebody can still want.
pub fn require_free(path: &Path) -> Result<(), Error> {
    require_new(path)?;
    let pending = pending_name(path);
    match require_new(&pending) {
        Err(Error::Exists(_)) => Err(Error::Pending(pending)),
        result => result,
    }
}

/// Where a run keeps its answers until this snapshot is saved.
pub fn pending_name(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(".pending");
    name.into()
}

/// What a client tells a run and hears from it. A function that says whether
/// to stop is enough.
pub trait Control {
    /// Whether the next request has to stay unsent.
    fn stopped(&self) -> bool;
    /// This file exists from now on and gets every answer. Nothing was sent
    /// before.
    fn started(&self, _checkpoint: &Path) {}
    /// The provider limits requests and refused this one. The same question is
    /// asked again after this time, unless a stop comes first.
    fn waits(&self, _time: Duration) {}
}

impl<F: Fn() -> bool> Control for F {
    fn stopped(&self) -> bool {
        self()
    }
}

/// The answers of a run.
struct Answered {
    record: Record,
    journal: Option<checkpoint::Journal>,
    /// Why the last answer is not in the checkpoint, only here. Nothing was
    /// asked after it.
    broken: Option<Error>,
    /// How many observations the checkpoint took.
    kept: usize,
}

impl Answered {
    /// Why the run ended before its last question, if it did. The very last
    /// answer is in the snapshot like the others.
    fn ended(&mut self) -> Option<Error> {
        let all = &self.record.run().observations;
        let cut = all.iter().any(|o| o.response.status == Status::Cancelled);
        self.broken.take().filter(|_| cut)
    }

    /// The error of a run that could not be saved, and what it lost with that.
    /// `file` is its checkpoint, if there still is one.
    fn unsaved(self, why: Error, file: Option<PathBuf>) -> Error {
        let answer = |o: &Observation| o.response.raw.is_some();
        let all = &self.record.run().observations;
        let some = all[..self.kept].iter().any(answer);
        let lost = self.broken.is_some() && all.get(self.kept).is_some_and(answer);
        match file {
            Some(file) if lost && some => Error::Unsaved(file, Error::LastLost(why.into()).into()),
            Some(file) if !lost => Error::Unsaved(file, why.into()),
            _ => {
                // It has no answer and only keeps the name from the next run.
                if let Some(log) = self.journal {
                    let _ = log.finish();
                }
                Error::AllLost(why.into())
            }
        }
    }
}

pub struct Capture {
    pub model: Model,
    pub plan: Plan,
    pub parent_id: Option<String>,
    pub answers: Option<Vec<Option<String>>>,
}

impl Capture {
    pub fn run(
        self,
        permissions: Permissions,
        progress: impl FnMut(usize, usize, Status),
    ) -> Result<Record, Error> {
        let start = |_: &Model, _: &Plan, _: Option<&str>| Ok(None);
        self.execute(permissions, progress, &|| false, start, None)
            .map(|done| done.record)
    }

    /// The CLI and desktop use this path for durable captures. The in-memory
    /// run() method remains useful to embedded clients and synthetic tests.
    pub fn save(
        self,
        home: &storage::Home,
        custom: Option<&Path>,
        permissions: Permissions,
        progress: impl FnMut(usize, usize, Status),
        control: impl Control,
    ) -> Result<(Record, PathBuf), Error> {
        self.save_with_key(home, custom, permissions, progress, control, None)
    }

    pub fn save_with_key(
        self,
        home: &storage::Home,
        custom: Option<&Path>,
        permissions: Permissions,
        progress: impl FnMut(usize, usize, Status),
        control: impl Control,
        key: Option<&SessionKey>,
    ) -> Result<(Record, PathBuf), Error> {
        let unsent = |e| Error::Unsent(Box::new(e));
        match custom {
            Some(path) => require_free(path),
            None => home.init(),
        }
        .map_err(unsent)?;
        let pending = if self.model.provider.local() || self.model.provider.remote() {
            Some(if let Some(p) = custom {
                pending_name(p)
            } else {
                home.snapshots().join(format!(
                    "capture-{}-{}.pending",
                    study::now_ms()?,
                    std::process::id()
                ))
            })
        } else {
            None
        };
        // Another run can have made a file of that name a moment ago.
        let own = Cell::new(false);
        let start = |model: &Model, plan: &Plan, parent: Option<&str>| {
            let Some(file) = &pending else {
                return Ok(None);
            };
            let journal = checkpoint::Journal::start(file, model, plan, parent).map_err(unsent)?;
            own.set(true);
            control.started(file);
            Ok(Some(journal))
        };
        let kept = || {
            let there = |file: &&PathBuf| file.metadata().is_ok_and(|m| m.len() > 0);
            pending.as_ref().filter(|_| own.get()).filter(there)
        };
        // Whoever reads the error has to learn that answers are waiting.
        let unsaved = |e: Error| match kept() {
            Some(file) => Error::Unsaved(file.clone(), Box::new(e)),
            None => e,
        };
        let mut done = self
            .execute(permissions, progress, &control, start, key)
            .map_err(unsaved)?;
        // Only a checkpoint with every answer is as good as a snapshot.
        let only_here = own.get() && (done.broken.is_some() || kept().is_none());
        let saved = if only_here {
            home.keep(&done.record, custom)
        } else {
            home.save(&done.record, custom)
        };
        let path = match saved {
            Err(Error::Elsewhere(path, why)) => {
                let ended = done.ended();
                if let Some(log) = done.journal {
                    let _ = log.finish();
                }
                return Err(match ended {
                    Some(why) => Error::Ended(path, Box::new(why)),
                    None => Error::Elsewhere(path, why),
                });
            }
            Err(why) if own.get() => return Err(done.unsaved(why, kept().cloned())),
            result => result?,
        };
        let ended = done.ended();
        if let Some(log) = done.journal {
            log.finish().map_err(|_| Error::Cleanup(path.clone()))?;
        }
        match ended {
            Some(why) => Err(Error::Ended(path, Box::new(why))),
            None => Ok((done.record, path)),
        }
    }

    fn execute(
        self,
        permissions: Permissions,
        mut progress: impl FnMut(usize, usize, Status),
        control: &dyn Control,
        start: impl FnOnce(&Model, &Plan, Option<&str>) -> Result<Option<checkpoint::Journal>, Error>,
        key: Option<&SessionKey>,
    ) -> Result<Answered, Error> {
        let Self {
            model,
            plan,
            parent_id,
            answers,
        } = self;
        model.validate()?;
        plan.validate()?;
        ensure_private(&(&model, &plan, &answers))?;
        if let Some(secret) = key {
            secret.for_provider(model.provider)?;
            secret.check(&(&model, &plan, &answers, &parent_id))?;
        }
        let n = plan.requests();
        if (model.provider == Provider::Manual) != answers.is_some()
            || answers.as_ref().is_some_and(|s| s.len() != n)
        {
            return Err(Error::Manual);
        }
        let mut http = if model.provider.local() || model.provider.remote() {
            Some(ClientSession::with_key(
                &model,
                permissions.allow_remote,
                key,
            )?)
        } else {
            None
        };
        let mut journal = start(&model, &plan, parent_id.as_deref())?;
        let mut broken = None;
        let mut kept = 0;
        let execute = permissions.execute_code && plan.settings.code;
        let sandbox = sandbox::Sandbox::detect(execute);
        let replay_slots = plan
            .tasks
            .iter()
            .take_while(|t| t.track == Track::Replay)
            .count();
        let mut observations = Vec::with_capacity(n);
        let mut manual = answers.unwrap_or_default().into_iter();
        let scripted = if model.provider == Provider::Mock && model.requested == example::MODEL {
            example::replies(parent_id.is_some())?
        } else {
            Default::default()
        };
        for (index, task) in plan.tasks.iter().enumerate() {
            for attempt in 1..=plan.repeats {
                if let Some(log) = &journal
                    && broken.is_none()
                    && !control.stopped()
                {
                    broken = log.room(n - observations.len()).err();
                }
                let response = match model.provider {
                    _ if broken.is_some() || control.stopped() => {
                        Response::unavailable(Status::Cancelled)
                    }
                    Provider::Mock => {
                        // Deterministic fixtures are local simulations. No candidate API
                        // ever receives a reference, case list or seed.
                        let profile_index = if model.requested == "regressed" {
                            index % replay_slots
                        } else {
                            index
                        };
                        let mut response = match (model.requested.as_str(), profile_index % 6) {
                            ("flaky", 0) => Response::unavailable(Status::Timeout),
                            ("flaky", 1) => Response::unavailable(Status::RateLimited),
                            ("regressed", 0 | 2) => {
                                Response::answer("incorrect (simulated)".into())
                            }
                            _ => {
                                let reply = scripted.get(&task.prompt);
                                Response::answer(reply.unwrap_or(&task.reference).clone())
                            }
                        };
                        response.returned_model = Some(model.requested.clone());
                        response
                    }
                    Provider::Manual => manual
                        .next()
                        .ok_or(Error::Manual)?
                        .map(Response::answer)
                        .unwrap_or_else(|| Response::unavailable(Status::Missing)),
                    _ => http
                        .as_mut()
                        .ok_or(Error::InvalidModel)?
                        .complete(&task.prompt, control)?,
                };
                response.validate(&model)?;
                let execution = match (&task.rubric, response.status, &response.raw) {
                    (Rubric::Rust { problem }, Status::Complete, Some(raw)) => {
                        let seed = if task.track == Track::Replay {
                            plan.replay_seed
                        } else {
                            plan.fresh_seed
                        };
                        Some(sandbox.evaluate(task, problem, seed, raw, execute))
                    }
                    _ => None,
                };
                let status = response.status;
                let observation = Observation::new(task, attempt, response, execution)?;
                if let Some(log) = journal.as_mut()
                    && broken.is_none()
                {
                    broken = log.append(&observation).err();
                    kept += usize::from(broken.is_none());
                }
                observations.push(observation);
                progress(observations.len(), n, status);
            }
        }
        let record = Record::new(model, plan, parent_id, observations)?;
        ensure_private(record.run())?;
        Ok(Answered {
            record,
            journal,
            broken,
            kept,
        })
    }
}

/// A simulated pair on the built-in benchmark, with Replay and Fresh questions.
/// The tests of both clients use it.
#[doc(hidden)]
pub fn simulated(seed: u64) -> Result<(Record, Record), Error> {
    let capture = |name: &str, plan, parent_id| {
        Capture {
            model: Model::new(Provider::Mock, name.into()),
            plan,
            parent_id,
            answers: None,
        }
        .run(Permissions::default(), |_, _, _| {})
    };
    let a = capture("perfect", Plan::new(Default::default(), seed, 1)?, None)?;
    if a.run().plan != Plan::new(Default::default(), seed, 1)? {
        return Err(modelshot_core::bench::Error::Mismatch.into());
    }
    let b = capture(
        "regressed",
        a.run().plan.recheck(seed.wrapping_add(1))?,
        Some(a.id().to_owned()),
    )?;
    Ok((a, b))
}

/// Zero completions is an operational failure for a network capture. The
/// caller must save the evidence before reporting that failure.
pub fn no_completions(record: &Record) -> bool {
    let p = record.run().model.provider;
    (p.local() || p.remote())
        && !record
            .run()
            .observations
            .iter()
            .any(|o| o.response.status == Status::Complete)
}

/// Whether the provider said that the key itself is wrong. HTTP 403 can also
/// mean that a good key may not use this model.
pub fn key_refused(record: &Record) -> bool {
    let run = record.run();
    run.model.provider.remote()
        && run.observations.iter().any(|o| {
            let reason = o.response.finish_reason.as_deref().unwrap_or_default();
            o.response.status == Status::ProviderError
                && reason != "HTTP 403"
                && provider::KEY_REFUSED.contains(&reason)
        })
}

/// What stopped a capture that has no completed answer, and what to check.
/// The first request that failed says it. Those after it were often not sent.
pub fn failure(record: &Record) -> Option<String> {
    if !no_completions(record) {
        return None;
    }
    let run = record.run();
    let sent = |r: &&Response| {
        !matches!(
            r.status,
            Status::NotSent | Status::BudgetSkipped | Status::Cancelled | Status::Missing
        )
    };
    let first = run.observations.iter().map(|o| &o.response).find(sent)?;
    let why = unanswered(&run.model, first, false);
    Some(format!("No answer could be graded. {why}"))
}

/// Why a run left questions out, and what to check, or nothing when it asked
/// them all or came to the limit that somebody set. The last request that was
/// sent says it.
pub fn gave_up(record: &Record) -> Option<String> {
    let run = record.run();
    let limited = |o: &Observation| o.response.status == Status::BudgetSkipped;
    let unsent = |o: &Observation| o.response.status == Status::NotSent || limited(o);
    let first = run.observations.iter().position(unsent)?;
    let last = &run.observations[..first].last()?.response;
    let failed = matches!(
        last.status,
        Status::Timeout
            | Status::RateLimited
            | Status::TransportError
            | Status::ProviderError
            | Status::InvalidResponse
            | Status::UnknownFinish
    );
    // A stop at an amount of money needs to know the cost of every request.
    let money = run.model.stop_at_usd.is_some();
    let charge = last.usage.charge;
    let linked = charge.is_some_and(|charge| charge.upstream_byok == Some(true));
    let unknown = linked || charge.is_none();
    let cause = unanswered(&run.model, last, !no_completions(record));
    let (why, help) = if !limited(&run.observations[first]) {
        ("The run stopped after earlier failures", cause)
    } else if money && unknown && failed {
        (
            "The last request failed and its cost is not known, which ends a run with a spending stop",
            cause,
        )
    } else if money && linked {
        (
            "This model is billed to your own account at its provider. Its cost is not known here, which ends a run with a spending stop",
            "Leave the spending stop out and limit the requests instead.".into(),
        )
    } else if money && unknown {
        (
            "The provider did not report the whole cost of the last request, which ends a run with a spending stop",
            "Look at your account for the cost. If this happens again, only a run without a spending stop gets to its end.".into(),
        )
    } else if failed && !money {
        (
            "The last request failed and the request limit is used up",
            format!("{cause} Allow more requests too."),
        )
    } else {
        return None;
    };
    let left = run.observations.iter().filter(|o| unsent(o)).count();
    Some(format!(
        "{why}, so {left} of {} {} not sent. {help}",
        display::counted(run.observations.len(), "request"),
        if left == 1 { "was" } else { "were" },
    ))
}

/// Whether an answer ended because no room was left, and not at the output
/// token cap. A local server gives one reason for both.
fn context_was_full(model: &Model, cut: &Response) -> bool {
    cut.finish_reason.as_deref() == Some(provider::CONTEXT_FULL)
        || model.provider.local() && provider::ended_below_the_cap(model, cut)
}

/// Why one request brought no complete answer, and what to check. If the same
/// model answered other questions of the run, its name and options are right.
pub fn unanswered(model: &Model, first: &Response, answered: bool) -> String {
    let provider = model.provider;
    let remote = provider.remote();
    let longer = match provider {
        Provider::Compatible => "Start the local server with a longer context",
        _ => "Choose a model with a longer context",
    };
    // The recorded reason is "HTTP 404" for an answer that was an error.
    let http = first.finish_reason.as_deref().unwrap_or("no HTTP status");
    match first.status {
        Status::Truncated if context_was_full(model, first) => format!(
            "The answers were cut off because the context of the model was full. {longer}."
        ),
        Status::Truncated => {
            "The answers were cut off at the output token cap. Raise it to give the model room."
                .into()
        }
        Status::Refused => "The provider reported a refusal instead of an answer.".into(),
        Status::RateLimited => {
            "The provider’s rate limit rejected the request. Wait, or check the quota of the account."
                .into()
        }
        Status::Timeout => {
            "The model did not answer in time. Check the server, or allow a longer timeout.".into()
        }
        Status::TransportError if remote => {
            "The provider could not be reached. Check the connection.".into()
        }
        Status::TransportError => {
            "The local server did not answer. Check that it is running and its address.".into()
        }
        Status::ProviderError if http == provider::TOO_LONG => {
            // Ollama only looks at the question.
            let less = match provider {
                Provider::Ollama => "",
                _ => ", or lower the output token cap",
            };
            format!("The question and its answer do not fit in the context of the model. {longer}{less}.")
        }
        Status::ProviderError if remote && provider::KEY_REFUSED.contains(&http) => {
            format!(
                "The provider did not accept the API key ({http}). Check the key, or create a new one at {} instead.",
                keys::page(provider)
            )
        }
        Status::ProviderError if matches!(http, "HTTP 401" | "HTTP 403") => {
            format!("The local server asks for a password or a key ({http}). Modelshot sends none to a server on this computer, so turn that off there.")
        }
        Status::ProviderError if answered && http == "HTTP 400" => {
            format!(
                "The provider refused this question ({http}). It may be too long for the model."
            )
        }
        Status::ProviderError if !answered && http == "HTTP 404" => {
            format!("The model or the address was not found ({http}). Check the model identifier.")
        }
        Status::ProviderError if http == "HTTP 402" => {
            format!("The provider requires payment ({http}). Check the credit of the account.")
        }
        Status::ProviderError => format!(
            "The provider returned an error ({http}). {}",
            match http.strip_prefix("HTTP 5") {
                Some(_) if remote => "Try again later.",
                Some(_) => "Check the output of the local server.",
                // OpenRouter answers a wrong model with this one.
                None if http == "HTTP 400" => {
                    "Check the model identifier, and leave out the settings that this model does not take."
                }
                None => "Check the settings, because not every model takes all of them.",
            }
        ),
        Status::CredentialBlocked => {
            "The reply repeated a credential, so it was discarded.".into()
        }
        Status::UnknownFinish => {
            "The provider did not confirm that its answer was complete.".into()
        }
        Status::Cancelled => "It was stopped before the request was sent.".into(),
        _ => "The reply could not be read as an answer, or it was longer than 32 KiB. Check the provider, the address and the output token cap.".into(),
    }
}

/// A judge is a separate, explicitly authorized request. Store the exact
/// question, candidate evidence, rubric, settings and structured verdict. A
/// stop takes effect before the request and before it is repeated.
pub fn judge(
    record: &Record,
    task_id: &str,
    attempt: u8,
    model: Model,
    allow_remote: bool,
    key: Option<&SessionKey>,
    control: &dyn Control,
) -> Result<Record, Error> {
    if !model.provider.remote() && !model.provider.local() {
        return Err(Error::Judge);
    }
    sendable(&model)?;
    let (task, obs) = record.run().find(task_id, attempt)?;
    if obs.response.status != Status::Complete || !matches!(task.rubric, Rubric::Written { .. }) {
        return Err(Error::Judge);
    }
    ensure_private(record.run())?;
    if let Some(secret) = key {
        secret.check(&(record.run(), &model))?;
    }
    let prompt = judge_prompt(task, obs.response.raw.as_deref().ok_or(Error::Judge)?);
    let response =
        ClientSession::with_key(&model, allow_remote, key)?.complete(&prompt, control)?;
    let reviewed = record.record_judgment(
        task_id,
        attempt,
        JudgeEvidence {
            model,
            prompt,
            response,
        },
    )?;
    ensure_private(reviewed.run())?;
    if let Some(secret) = key {
        secret.check(reviewed.run())?;
    }
    Ok(reviewed)
}
