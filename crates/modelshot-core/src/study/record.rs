use super::{
    Error, Execution, FailedJudgment, GRADER, Grade, JudgeEvidence, Method, Model, Provider,
    Response, Review, Status, case_seed, grade,
};
use crate::bench::{Plan, Rubric, Task, Track, cases};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub const MAX_DOCUMENT: u64 = 64 * 1024 * 1024;

pub fn now_ms() -> Result<u64, Error> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| Error::Clock)?
        .as_millis()
        .try_into()
        .map_err(|_| Error::Clock)
}

pub fn digest(value: &impl Serialize) -> Result<String, Error> {
    use sha2::{Digest, Sha256};
    let mut sha = Sha256::new();
    serde_json::to_writer(&mut sha, value)?;
    Ok(format!("{:x}", sha.finalize()))
}

/// Whether a snapshot that this version cannot read is still as it was saved.
/// A newer version wrote it then, with a rule, a provider or a field that did
/// not exist yet.
fn intact(bytes: &[u8]) -> bool {
    use sha2::{Digest, Sha256};
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Sealed<'a> {
        sha256: String,
        #[serde(borrow)]
        run: &'a serde_json::value::RawValue,
    }
    let Ok(Sealed { sha256, run }) = serde_json::from_slice(bytes) else {
        return false;
    };
    // The digest leaves out the spaces between the parts, not those in a text.
    let (mut text, mut escaped) = (false, false);
    let mut run = run.get().as_bytes().to_vec();
    run.retain(|c| {
        let ends = *c == b'"' && !escaped;
        escaped = text && *c == b'\\' && !escaped;
        text ^= ends;
        text || !c.is_ascii_whitespace()
    });
    format!("{:x}", Sha256::digest(run)) == sha256
}

pub fn read_bounded(path: &Path, limit: u64) -> Result<Vec<u8>, Error> {
    if !path.metadata()?.is_file() {
        return Err(Error::Io(std::io::Error::other("expected a regular file")));
    }
    let mut bytes = Vec::new();
    File::open(path)?
        .take(limit.saturating_add(1))
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > limit {
        return Err(Error::TooLarge);
    }
    Ok(bytes)
}

/// Whether Windows takes this as the name of a file and shows the file under
/// it. It refuses some signs, reads a colon as the start of a hidden part of
/// the file, drops a period or a space at the end, and keeps a few names for
/// devices.
fn fits_windows(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or_default().trim_end();
    let device = match stem.to_ascii_uppercase().as_str() {
        "CON" | "PRN" | "AUX" | "NUL" => true,
        port => ["COM", "LPT"].iter().any(|kind| {
            let number = port.strip_prefix(kind).unwrap_or_default();
            matches!(number.as_bytes(), [b'1'..=b'9'])
        }),
    };
    let refused = |c: char| c < ' ' || ":?*<>|\"".contains(c);
    !device && !name.contains(refused) && !name.ends_with(['.', ' '])
}

/// The name of a new file, checked before anything is written.
pub fn fit_name(path: &Path) -> std::io::Result<()> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    if !cfg!(windows) || fits_windows(&name) {
        return Ok(());
    }
    Err(std::io::ErrorKind::InvalidFilename.into())
}

/// Always create an exclusive, private file. Never replace historical artifacts.
pub fn write_new(path: &Path, bytes: &[u8]) -> Result<(), Error> {
    fit_name(path)?;
    let mut options = File::options();
    options.create_new(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    let written = file.write_all(bytes).and_then(|()| file.sync_all());
    if let Err(e) = written {
        // This call created the file, so what a full disk cut off can go. It
        // would only be reported as a damaged snapshot from then on.
        drop(file);
        let _ = std::fs::remove_file(path);
        return Err(e.into());
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Observation {
    pub id: String,
    pub attempt: u8,
    pub response: Response,
    pub execution: Option<Execution>,
    pub original: Grade,
    pub reviews: Vec<Review>,
    // Omit empty extensions to keep the digest stable for older v2 files.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub failed_judgments: Vec<FailedJudgment>,
}

impl Observation {
    pub fn new(
        task: &Task,
        attempt: u8,
        response: Response,
        execution: Option<Execution>,
    ) -> Result<Self, Error> {
        let original = grade(task, &response, execution.as_ref())?;
        Ok(Self {
            id: task.id.clone(),
            attempt,
            response,
            execution,
            original,
            reviews: Vec::new(),
            failed_judgments: Vec::new(),
        })
    }

    /// The latest review is effective. A filter selects the latest verdict made by that method.
    pub fn effective_review(&self, method: Option<Method>) -> Option<&Review> {
        let made = |review: &&Review| method.is_none_or(|m| m == review.method());
        self.reviews.iter().rev().find(made)
    }

    /// Borrow the recorded grade on the common path. Only an applicable
    /// override needs to materialize a new set of criteria.
    pub fn effective(&self, task: &Task, method: Option<Method>) -> Option<Cow<'_, Grade>> {
        if let Some(review) = self.effective_review(method) {
            return review.evaluate(task, &self.response).ok().map(Cow::Owned);
        }
        method
            .is_none_or(|m| m == self.original.method)
            .then_some(Cow::Borrowed(&self.original))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Baseline,
    Recheck,
    Regrade,
    Review,
    FailedJudgment,
    Recovery,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Run {
    pub schema_version: u8,
    pub app_version: String,
    pub created_ms: u64,
    pub parent_id: Option<String>,
    pub kind: Kind,
    pub simulated: bool,
    pub model: Model,
    pub plan: Plan,
    pub grader: String,
    pub observations: Vec<Observation>,
}

impl Run {
    pub fn rows(&self) -> impl Iterator<Item = (&Task, &Observation)> {
        self.plan
            .tasks
            .iter()
            .flat_map(|t| std::iter::repeat_n(t, usize::from(self.plan.repeats)))
            .zip(&self.observations)
    }

    pub fn find(&self, id: &str, attempt: u8) -> Result<(&Task, &Observation), Error> {
        self.rows()
            .find(|(t, o)| t.id == id && o.attempt == attempt)
            .ok_or(Error::Task)
    }

    pub fn suite_seed(&self, task: &Task) -> u64 {
        match task.track {
            Track::Replay => self.plan.replay_seed,
            Track::Fresh => self.plan.fresh_seed,
        }
    }

    fn validate(&self) -> Result<(), Error> {
        if self.schema_version != 2 || self.grader != GRADER {
            return Err(Error::Version);
        }
        self.model.validate()?;
        self.plan.validate().map_err(|e| match e {
            crate::bench::Error::Version => Error::Version,
            e => e.into(),
        })?;
        if self.simulated != (self.model.provider == Provider::Mock)
            || self.app_version.is_empty()
            || self.app_version.len() > 64
            || self.observations.len() != self.plan.requests()
            || (self.kind != Kind::Recovery
                && (self.kind == Kind::Baseline) != self.parent_id.is_none())
            || self.parent_id.as_ref().is_some_and(|s| {
                s.len() != 64
                    || !s
                        .bytes()
                        .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
            })
        {
            return Err(Error::Inconsistent);
        }
        for (i, (task, obs)) in self.rows().enumerate() {
            if task.id != obs.id
                || usize::from(obs.attempt) != 1 + i % usize::from(self.plan.repeats)
            {
                return Err(Error::Inconsistent);
            }
            obs.response.validate(&self.model)?;
            match (&task.rubric, obs.response.status, &obs.execution) {
                (Rubric::Rust { problem }, Status::Complete, Some(exec)) => {
                    if exec.seed != case_seed(task, self.suite_seed(task))
                        || exec.cases != cases(problem, exec.seed)
                        || exec.backend.is_empty()
                        || exec.backend.len() > 256
                        || exec.diagnostics.len() > 16384
                        || exec.stdout.len() > 16384
                        || exec.reductions.as_ref().is_some_and(|r| {
                            exec.status != super::ExecutionStatus::Ran
                                || r.cases != crate::bench::reductions(problem, exec.seed)
                                || r.stdout.len() > 16384
                                || r.diagnostics.len() > 16384
                        })
                    {
                        return Err(Error::Inconsistent);
                    }
                }
                (Rubric::Rust { .. }, Status::Complete, None) | (_, _, Some(_)) => {
                    return Err(Error::Inconsistent);
                }
                _ => {}
            }
            if obs.original != grade(task, &obs.response, obs.execution.as_ref())? {
                return Err(Error::Inconsistent);
            }
            for verdict in &obs.reviews {
                verdict.evaluate(task, &obs.response)?;
            }
            for attempt in &obs.failed_judgments {
                if !matches!(task.rubric, Rubric::Written { .. })
                    || attempt
                        .judge
                        .verdict(task, &obs.response, attempt.accept_fence)?
                        .is_some()
                {
                    return Err(Error::Review);
                }
            }
        }
        Ok(())
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    sha256: String,
    run: Run,
}

#[derive(Debug)]
pub struct Record(Envelope);

impl Record {
    pub fn new(
        model: Model,
        plan: Plan,
        parent_id: Option<String>,
        observations: Vec<Observation>,
    ) -> Result<Self, Error> {
        Self::seal(Run {
            schema_version: 2,
            app_version: env!("CARGO_PKG_VERSION").into(),
            created_ms: now_ms()?,
            kind: if parent_id.is_some() {
                Kind::Recheck
            } else {
                Kind::Baseline
            },
            parent_id,
            simulated: model.provider == Provider::Mock,
            model,
            plan,
            grader: GRADER.into(),
            observations,
        })
    }

    /// Salvage an interrupted network capture. The first unfinished request
    /// might have reached the provider. Subsequent requests never started.
    pub fn recover(
        model: Model,
        plan: Plan,
        parent_id: Option<String>,
        started_ms: u64,
        mut completed: Vec<Observation>,
    ) -> Result<Self, Error> {
        plan.validate()?;
        if !(model.provider.remote() || model.provider.local()) || completed.len() > plan.requests()
        {
            return Err(Error::Inconsistent);
        }
        let first = completed.len();
        let repeats = usize::from(plan.repeats);
        for i in first..plan.requests() {
            let status = if i == first {
                Status::Interrupted
            } else {
                Status::Cancelled
            };
            completed.push(Observation::new(
                &plan.tasks[i / repeats],
                (i % repeats + 1) as u8,
                Response::unavailable(status),
                None,
            )?);
        }
        Self::seal(Run {
            schema_version: 2,
            app_version: env!("CARGO_PKG_VERSION").into(),
            created_ms: started_ms,
            kind: Kind::Recovery,
            simulated: false,
            model,
            plan,
            parent_id,
            grader: GRADER.into(),
            observations: completed,
        })
    }

    /// The same simulated run with another time, for an example whose snapshots
    /// are days apart. A real run keeps the time when it was made.
    pub fn simulated_at(self, created_ms: u64) -> Result<Self, Error> {
        if !self.run().simulated {
            return Err(Error::Inconsistent);
        }
        Self::seal(Run {
            created_ms,
            ..self.0.run
        })
    }

    fn seal(run: Run) -> Result<Self, Error> {
        run.validate()?;
        Ok(Self(Envelope {
            sha256: digest(&run)?,
            run,
        }))
    }

    pub fn id(&self) -> &str {
        &self.0.sha256
    }
    pub fn run(&self) -> &Run {
        &self.0.run
    }
    pub fn encode(&self) -> Result<Vec<u8>, Error> {
        let mut bytes = serde_json::to_vec_pretty(&self.0)?;
        if bytes.len() as u64 > MAX_DOCUMENT {
            // Large studies can still be portable without pretty-print whitespace.
            bytes = serde_json::to_vec(&self.0)?;
        }
        if bytes.len() as u64 > MAX_DOCUMENT {
            return Err(Error::TooLarge);
        }
        Ok(bytes)
    }
    pub fn save(&self, path: &Path) -> Result<(), Error> {
        write_new(path, &self.encode()?)
    }
    pub fn load(path: &Path) -> Result<Self, Error> {
        Self::decode(&read_bounded(path, MAX_DOCUMENT)?)
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() as u64 > MAX_DOCUMENT {
            return Err(Error::TooLarge);
        }
        let envelope: Envelope = serde_json::from_slice(bytes).map_err(|e| {
            if intact(bytes) {
                Error::Version
            } else {
                e.into()
            }
        })?;
        if envelope.sha256 != digest(&envelope.run)? {
            return Err(Error::Integrity);
        }
        envelope.run.validate()?;
        Ok(Self(envelope))
    }

    fn derive(&self, kind: Kind) -> Result<Run, Error> {
        let mut run = self.run().clone();
        run.created_ms = now_ms()?;
        run.app_version = env!("CARGO_PKG_VERSION").into();
        run.parent_id = Some(self.id().into());
        run.kind = kind;
        Ok(run)
    }

    pub fn regrade(&self) -> Result<Self, Error> {
        let mut run = self.derive(Kind::Regrade)?;
        for ((task, _), obs) in self.run().rows().zip(&mut run.observations) {
            obs.original = grade(task, &obs.response, obs.execution.as_ref())?;
        }
        Self::seal(run)
    }

    /// Store the provider evidence even when its answer does not form a verdict.
    /// A failed judgment cannot replace a prior grade.
    pub fn record_judgment(
        &self,
        id: &str,
        attempt: u8,
        judge: JudgeEvidence,
    ) -> Result<Self, Error> {
        let (task, observation) = self.run().find(id, attempt)?;
        if !matches!(task.rubric, Rubric::Written { .. }) {
            return Err(Error::Review);
        }
        let recorded_ms = now_ms()?;
        if let Some(verdict) = judge.verdict(task, &observation.response, true)? {
            return self.review(
                id,
                attempt,
                Review {
                    reviewer: judge.model.requested.clone(),
                    recorded_ms,
                    verdict,
                    judge: Some(judge),
                },
            );
        }
        let mut run = self.derive(Kind::FailedJudgment)?;
        let obs = run
            .observations
            .iter_mut()
            .find(|o| o.id == id && o.attempt == attempt)
            .ok_or(Error::Task)?;
        obs.failed_judgments.push(FailedJudgment {
            recorded_ms,
            judge,
            accept_fence: true,
        });
        Self::seal(run)
    }

    pub fn review(&self, id: &str, attempt: u8, review: Review) -> Result<Self, Error> {
        let mut run = self.derive(Kind::Review)?;
        let obs = run
            .observations
            .iter_mut()
            .find(|o| o.id == id && o.attempt == attempt)
            .ok_or(Error::Task)?;
        obs.reviews.push(review);
        Self::seal(run)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_that_windows_changes_or_refuses_is_told_from_the_others() {
        for name in [
            "Report 12.30.html",
            "¿Año.html",
            "console.txt",
            "COM10.txt",
            "v1.0",
            ".a",
        ] {
            assert!(fits_windows(name) == !name.contains('?'), "{name}");
        }
        for name in [
            "Report 12:30.html",
            "better?.html",
            "a|b",
            "a\"b",
            "a<b",
            "NUL",
            "con.html",
            "com1.modelshot",
            "end.",
            "end ",
        ] {
            assert!(!fits_windows(name), "{name}");
        }
    }

    /// Windows would write the text into a part of the file that no program
    /// shows, and say that all went well.
    #[test]
    fn a_colon_never_hides_a_report() {
        let folder = std::env::temp_dir().join(format!("modelshot-colon-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("Report 12:30.html");
        assert_eq!(write_new(&path, b"x").is_ok(), !cfg!(windows));
        assert_eq!(
            std::fs::read_dir(&folder).unwrap().count(),
            usize::from(!cfg!(windows))
        );
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
