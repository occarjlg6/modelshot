//! Local workflows for Modelshot clients. All provider access is opt-in.
//! Inspection, reports, regrading and comparisons have no networking dependency.

mod budget;
pub mod manual;
mod privacy;
mod provider;
pub mod report;
pub mod sandbox;
pub mod schedule;
pub mod storage;

pub use budget::{Estimate, billing_note, estimate};
use modelshot_core::{
    bench::{Plan, Rubric, Track},
    study::{
        self, JudgeEvidence, Model, Observation, Provider, Record, Response, Review, Status,
        judge_prompt, now_ms,
    },
};
pub use privacy::check as ensure_private;
use provider::ClientSession;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("incompatible snapshots for a paired report")]
    Incompatible,
    #[error("local storage error: {0}")]
    Io(#[from] std::io::Error),
    #[error("could not find a user data folder. Set MODELSHOT_HOME")]
    Home,
    #[error("invalid interval or run limits. Remote schedules need a finite run count.")]
    Schedule,
    #[error(transparent)]
    Legacy(#[from] modelshot_core::Error),
    #[error(transparent)]
    Core(#[from] study::Error),
    #[error(transparent)]
    Bench(#[from] modelshot_core::bench::Error),
    #[error("invalid provider model identifier")]
    InvalidModel,
    #[error("provider requires {0} in the local environment")]
    MissingKey(&'static str),
    #[error("remote access requires explicit --allow-remote")]
    Consent,
    #[error("could not initialize a verified HTTPS client")]
    Transport,
    #[error("refusing to use or save data containing a provider credential")]
    Credential,
    #[error("invalid JSON document")]
    Json(#[from] serde_json::Error),
    #[error("manual responses do not match the saved plan or exceed the response size limit")]
    Manual,
    #[error("the judge must use a supported API or local model and return a valid rubric verdict")]
    Judge,
    #[error("judge unavailable: {0:?}")]
    JudgeUnavailable(Status),
    #[error("invalid simulation or provider settings")]
    Options,
}

/// Ephemeral permissions are never read from imported files.
#[derive(Clone, Copy, Default)]
pub struct Permissions {
    pub allow_remote: bool,
    pub execute_code: bool,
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
        self.run_cancellable(permissions, progress, || false)
    }

    /// Stop at request boundaries. Already collected evidence remains available.
    pub fn run_cancellable(
        self,
        permissions: Permissions,
        mut progress: impl FnMut(usize, usize, Status),
        cancelled: impl Fn() -> bool,
    ) -> Result<Record, Error> {
        let Self {
            model,
            plan,
            parent_id,
            answers,
        } = self;
        model.validate()?;
        plan.validate()?;
        ensure_private(&(&model, &plan, &answers))?;
        let n = plan.requests();
        if (model.provider == Provider::Manual) != answers.is_some()
            || answers.as_ref().is_some_and(|s| s.len() != n)
        {
            return Err(Error::Manual);
        }
        let mut http = if model.provider.local() || model.provider.remote() {
            Some(ClientSession::new(&model, permissions.allow_remote)?)
        } else {
            None
        };
        let execute = permissions.execute_code && plan.settings.code;
        let sandbox = sandbox::Sandbox::detect(execute);
        let mut observations = Vec::with_capacity(n);
        let mut manual = answers.unwrap_or_default().into_iter();
        for (index, task) in plan.tasks.iter().enumerate() {
            for attempt in 1..=plan.repeats {
                let response = match model.provider {
                    _ if cancelled() => Response::unavailable(Status::Cancelled),
                    Provider::Mock => {
                        // Deterministic fixtures are local simulations. No candidate API
                        // ever receives a reference, case list or seed.
                        let mut response = match (model.requested.as_str(), index % 6) {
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
                        .complete(&task.prompt)?,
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
                observations.push(Observation::new(task, attempt, response, execution)?);
                progress(observations.len(), n, status);
            }
        }
        let record = Record::new(model, plan, parent_id, observations)?;
        ensure_private(record.run())?;
        Ok(record)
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
    let (task, obs) = record.run().find(task_id, attempt)?;
    if obs.response.status != Status::Complete || !matches!(task.rubric, Rubric::Written { .. }) {
        return Err(Error::Judge);
    }
    let prompt = judge_prompt(task, obs.response.raw.as_deref().ok_or(Error::Judge)?);
    let response = ClientSession::new(&model, allow_remote)?.complete(&prompt)?;
    if response.status != Status::Complete {
        return Err(Error::JudgeUnavailable(response.status));
    }
    let verdict = serde_json::from_str(response.raw.as_deref().ok_or(Error::Judge)?)
        .map_err(|_| Error::Judge)?;
    let reviewed = record.review(
        task_id,
        attempt,
        Review {
            reviewer: model.requested.clone(),
            recorded_ms: now_ms()?,
            verdict,
            judge: Some(JudgeEvidence {
                model,
                prompt,
                response,
            }),
        },
    )?;
    ensure_private(reviewed.run())?;
    Ok(reviewed)
}
