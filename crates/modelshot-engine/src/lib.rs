//! Local workflows for Modelshot clients. All provider access is opt-in.
//! Inspection, reports, regrading and comparisons have no networking dependency.

mod budget;
pub mod catalog;
pub mod checkpoint;
pub mod display;
pub mod interface;
pub mod manual;
pub mod model_list;
mod privacy;
mod provider;
pub mod report;
pub mod sandbox;
pub mod saved;
pub mod schedule;
pub mod storage;

pub use budget::{Estimate, billing_note, estimate, sendable};
use modelshot_core::{
    bench::{Plan, Rubric, Track},
    study::{
        self, JudgeEvidence, Model, Observation, Provider, Record, Response, Status, judge_prompt,
    },
};
pub use privacy::{
    SessionKey, check as ensure_private, key_in_environment, key_name, key_owner, looks_like_key,
    unusable_in_environment,
};
use provider::ClientSession;
use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("snapshot was saved to {0:?}, but removal of its private checkpoint failed")]
    Cleanup(PathBuf),
    #[error("invalid or damaged capture checkpoint")]
    Checkpoint,
    #[error("checkpoint is busy or this filesystem cannot lock it")]
    CheckpointBusy,
    #[error("incompatible snapshots for a paired report")]
    Incompatible,
    #[error("local storage error: {0}")]
    Io(#[from] std::io::Error),
    #[error("could not save {0}: {1}")]
    Kept(&'static str, std::io::Error),
    #[error("MODELSHOT_HOME must be an absolute path")]
    RelativeHome,
    #[error("could not find a user data folder. Set MODELSHOT_HOME")]
    Home,
    #[error(
        "cannot read preferences.json safely. Check its format and permissions or use modelshot config --reset to put the file aside and restore offline defaults"
    )]
    Preferences,
    #[error(
        "cannot read saved.json safely. Your models and profiles are still in that file, and nothing will be written over it"
    )]
    SavedFile,
    #[error("{0}")]
    Saved(&'static str),
    #[error("could not write new defaults. Previous preferences are preserved at {0:?}")]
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
        "invalid provider model ID. Gemini requires a bare model name using letters, digits, dot, underscore or hyphen without a leading dot"
    )]
    InvalidModel,
    #[error("provider requires a valid {0} in the environment or temporary key field")]
    MissingKey(&'static str),
    #[error("remote access requires explicit --allow-remote")]
    Consent,
    #[error(transparent)]
    ModelList(#[from] model_list::Trouble),
    #[error("could not initialize a verified HTTPS client")]
    Transport,
    #[error("refusing to use or save data containing a provider credential from {0}")]
    Credential(&'static str),
    #[error("output {0:?} already exists. Choose a new filename to preserve the original")]
    Exists(PathBuf),
    #[error(
        "a pending capture exists. Inspect it with modelshot recover {0:?} or choose another output filename"
    )]
    Pending(PathBuf),
    #[error("could not read {0:?}. {1}")]
    Input(PathBuf, String),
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
    #[error("could not read the marketplace. {0}")]
    Marketplace(&'static str),
    #[error(
        "MODELSHOT_MARKETPLACE must be an https address or a folder, without a user, query or fragment"
    )]
    MarketplaceSource,
    #[error("this benchmark cannot be used: {0}")]
    Listing(#[from] modelshot_core::listing::Rejected),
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
                format!("input exceeds the {} MiB limit", limit / (1024 * 1024))
            }
            study::Error::Io(e) => e.to_string(),
            _ => e.to_string(),
        };
        Error::Input(path.into(), detail)
    })
}

/// Errors may include field names, but never arbitrary JSON values or raw text.
fn read_input<T: serde::de::DeserializeOwned>(path: &Path, limit: u64) -> Result<T, Error> {
    let bytes = read_file(path, limit)?;
    serde_json::from_slice(&bytes).map_err(|e| {
        let text = e.to_string();
        let kind = ["unknown field", "missing field", "duplicate field"]
            .into_iter()
            .find(|k| text.starts_with(k));
        let field = text.split('\x60').nth(1).filter(|s| {
            s.len() <= 64
                && s.bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"-_".contains(&c))
                && ensure_private(s).is_ok()
        });
        let detail = match (kind, field) {
            (Some(k), Some(name)) => format!("{k} {name:?}"),
            _ => "invalid JSON or unexpected field type".into(),
        };
        Error::Input(
            path.into(),
            format!("{detail} at line {}, column {}", e.line(), e.column()),
        )
    })
}

pub fn load_pack(path: &Path) -> Result<modelshot_core::bench::Pack, Error> {
    let pack: modelshot_core::bench::Pack = read_input(path, 4 * 1024 * 1024)?;
    pack.validate()
        .map_err(|e| Error::Input(path.into(), e.to_string()))?;
    ensure_private(&pack)?;
    Ok(pack)
}

pub fn require_new(path: &Path) -> Result<(), Error> {
    match path.symlink_metadata() {
        Ok(_) => Err(Error::Exists(path.into())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.into()),
    }
}

fn pending_name(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(".pending");
    name.into()
}

pub struct Capture {
    pub model: Model,
    pub plan: Plan,
    pub parent_id: Option<String>,
    pub answers: Option<Vec<Option<String>>>,
}

/// Whether a request to this model could be sent, before anybody waits for
/// the first one. Contacts nobody.
pub fn ready(model: &Model, allow_remote: bool) -> Result<(), Error> {
    budget::sendable(model)?;
    if model.provider.local() || model.provider.remote() {
        ClientSession::with_key(model, allow_remote, None)?;
    }
    Ok(())
}

impl Capture {
    pub fn run(
        self,
        permissions: Permissions,
        progress: impl FnMut(usize, usize, Status),
    ) -> Result<Record, Error> {
        self.execute(permissions, progress, || false, None, None)
            .map(|(r, _)| r)
    }

    /// The CLI and desktop use this path for durable captures. The in-memory
    /// run() method remains useful to embedded clients and synthetic tests.
    pub fn save(
        self,
        home: &storage::Home,
        custom: Option<&Path>,
        permissions: Permissions,
        progress: impl FnMut(usize, usize, Status),
        cancelled: impl Fn() -> bool,
    ) -> Result<(Record, PathBuf), Error> {
        self.save_with_key(home, custom, permissions, progress, cancelled, None)
    }

    pub fn save_with_key(
        self,
        home: &storage::Home,
        custom: Option<&Path>,
        permissions: Permissions,
        progress: impl FnMut(usize, usize, Status),
        cancelled: impl Fn() -> bool,
        key: Option<&SessionKey>,
    ) -> Result<(Record, PathBuf), Error> {
        if let Some(path) = custom {
            require_new(path)?;
            let pending = pending_name(path);
            match require_new(&pending) {
                Err(Error::Exists(_)) => return Err(Error::Pending(pending)),
                result => result?,
            }
        } else {
            home.init()?;
        }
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
        let (record, journal) =
            self.execute(permissions, progress, cancelled, pending.as_deref(), key)?;
        let path = home.save(&record, custom)?;
        if let Some(log) = journal {
            log.finish().map_err(|_| Error::Cleanup(path.clone()))?;
        }
        Ok((record, path))
    }

    fn execute(
        self,
        permissions: Permissions,
        mut progress: impl FnMut(usize, usize, Status),
        cancelled: impl Fn() -> bool,
        checkpoint: Option<&Path>,
        key: Option<&SessionKey>,
    ) -> Result<(Record, Option<checkpoint::Journal>), Error> {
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
        let mut journal = checkpoint
            .map(|path| checkpoint::Journal::start(path, &model, &plan, parent_id.as_deref()))
            .transpose()?;
        let execute = permissions.execute_code && plan.settings.code;
        let sandbox = sandbox::Sandbox::detect(execute);
        let replay_slots = plan
            .tasks
            .iter()
            .take_while(|t| t.track == Track::Replay)
            .count();
        let mut observations = Vec::with_capacity(n);
        let mut manual = answers.unwrap_or_default().into_iter();
        for (index, task) in plan.tasks.iter().enumerate() {
            for attempt in 1..=plan.repeats {
                let response = match model.provider {
                    _ if cancelled() => Response::unavailable(Status::Cancelled),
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
                            _ => Response::answer(task.reference.clone()),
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
                        .complete(&task.prompt, &cancelled)?,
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
                if let Some(log) = journal.as_mut() {
                    log.append(&observation)?;
                }
                observations.push(observation);
                progress(observations.len(), n, status);
            }
        }
        let record = Record::new(model, plan, parent_id, observations)?;
        ensure_private(record.run())?;
        Ok((record, journal))
    }
}

/// Shared offline onboarding. Save real schema-2 records with mock results.
pub fn example(seed: u64) -> Result<(Record, Record), Error> {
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
    let first = run.observations.iter().map(|o| &o.response).find(sent)?;
    let why = trouble(first, run.model.provider.remote(), false);
    Some(format!("No answer could be graded. {why}"))
}

/// Why a run with some answers was given up before its last question. The
/// request before the first one that was not sent says it. A limit that was
/// reached is no reason, but one that could not be watched any more is.
pub fn ended_early(record: &Record) -> Option<String> {
    if no_completions(record) {
        return None;
    }
    let run = record.run();
    let responses: Vec<_> = run.observations.iter().map(|o| &o.response).collect();
    let unsent = |r: &Response| matches!(r.status, Status::NotSent | Status::BudgetSkipped);
    let end = responses.iter().position(|r| unsent(r))?;
    let last = responses[..end].iter().copied().rev().find(sent)?;
    let left = responses.iter().filter(|r| unsent(r)).count();
    let cause = || trouble(last, run.model.provider.remote(), true);
    let failed = matches!(
        last.status,
        Status::Timeout | Status::RateLimited | Status::TransportError | Status::ProviderError
    );
    let why = if responses[end].status == Status::NotSent {
        cause()
    } else {
        run.model.stop_at_usd?;
        match last.usage.charge {
            None if failed => {
                return Some(format!(
                    "The run ended early. {} {} A request without a known cost ends a run with a limit in USD.",
                    not_sent(left, responses.len()),
                    cause()
                ));
            }
            None => "The last request reported no cost, so the limit in USD could not be watched.",
            Some(charge) if charge.upstream_byok == Some(true) => {
                "This model is billed to your own account at its provider, so the limit in USD could not be watched. Remove that limit and set Max requests instead."
            }
            Some(_) => return None,
        }
        .into()
    };
    Some(format!(
        "The run ended early. {} {why}",
        not_sent(left, responses.len())
    ))
}

fn not_sent(left: usize, of: usize) -> String {
    let verb = if left == 1 { "was" } else { "were" };
    format!("{left} of {of} {verb} not sent.")
}

/// Why an answer of a judge that did not arrive in full gave no verdict.
pub fn unjudged(judge: &JudgeEvidence) -> Option<String> {
    let remote = judge.model.provider.remote();
    (judge.response.status != Status::Complete).then(|| trouble(&judge.response, remote, false))
}

fn sent(response: &&Response) -> bool {
    !matches!(
        response.status,
        Status::NotSent | Status::BudgetSkipped | Status::Cancelled | Status::Missing
    )
}

/// What went wrong with one request, and what to check. If the same model
/// answered other questions of the run, its name and options are right.
fn trouble(response: &Response, remote: bool, answered: bool) -> String {
    // The recorded reason is "HTTP 404" for an answer that was an error.
    let http = response
        .finish_reason
        .as_deref()
        .unwrap_or("no HTTP status");
    match response.status {
        Status::Truncated => {
            "The answers were cut off at the output token cap. Raise it to give the model room."
                .into()
        }
        Status::Refused => "The provider reported a refusal instead of an answer.".into(),
        Status::RateLimited => {
            "The provider turned the request away because of its rate limit. Wait, or check the quota of the account."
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
        Status::ProviderError if provider::KEY_REFUSED.contains(&http) => {
            format!("The provider did not accept the API key ({http}).")
        }
        Status::ProviderError if answered && http == "HTTP 400" => {
            format!(
                "The provider refused this question ({http}). It may be too long for the model."
            )
        }
        Status::ProviderError if !answered && http == "HTTP 404" => {
            format!("The model or the address was not found ({http}). Check the model identifier.")
        }
        // OpenRouter answers a wrong model with this one, and other providers
        // an option that the model does not take.
        Status::ProviderError if http == "HTTP 400" => {
            format!(
                "The provider refused the request ({http}). Check the model identifier, and leave options empty that this model does not take."
            )
        }
        Status::ProviderError if http == "HTTP 402" => {
            format!("The account at the provider has no credit left ({http}).")
        }
        Status::ProviderError => format!("The provider returned an error ({http})."),
        Status::CredentialBlocked => {
            "The reply repeated a credential, so it was discarded.".into()
        }
        Status::UnknownFinish => {
            "The provider did not confirm that its answer was complete.".into()
        }
        _ => "The reply could not be read as an answer. Check the provider and the address.".into(),
    }
}

/// A judge is a separate, explicitly authorized request. Store the exact
/// question, candidate evidence, rubric, settings and structured verdict.
pub fn judge(
    record: &Record,
    task_id: &str,
    attempt: u8,
    model: Model,
    allow_remote: bool,
) -> Result<Record, Error> {
    if !model.provider.remote() && !model.provider.local() {
        return Err(Error::Judge);
    }
    let (task, obs) = record.run().find(task_id, attempt)?;
    if obs.response.status != Status::Complete || !matches!(task.rubric, Rubric::Written { .. }) {
        return Err(Error::Judge);
    }
    ensure_private(record.run())?;
    let prompt = judge_prompt(task, obs.response.raw.as_deref().ok_or(Error::Judge)?);
    let response = ClientSession::new(&model, allow_remote)?.complete(&prompt, &|| false)?;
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
    Ok(reviewed)
}
