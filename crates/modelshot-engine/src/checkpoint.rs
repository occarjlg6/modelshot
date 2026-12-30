//! Crash recovery for network-backed captures. One synced row per completed
//! answer. Recovery never sends a request or runs a submitted program.
use crate::{
    Error, ensure_private,
    storage::{Document, folder_of},
};
use modelshot_core::{
    bench::Plan,
    study::{MAX_DOCUMENT, Model, Observation, Record, now_ms},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, File, TryLockError};
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

const VERSION: &str = "modelshot-checkpoint/1";
/// More than the longest answer takes with its grade and its execution, when
/// every byte of them needs an escape.
const FULL_ROW: u64 = 1024 * 1024;
/// More than a question takes that was not asked.
const EMPTY_ROW: u64 = 1024;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Header {
    format: String,
    started_ms: u64,
    model: Model,
    plan: Plan,
    parent_id: Option<String>,
}

pub(crate) struct Journal {
    file: File,
    path: PathBuf,
    previous: [u8; 32],
    written: u64,
}

fn checksum(previous: &[u8; 32], line: &[u8]) -> [u8; 32] {
    Sha256::new()
        .chain_update(previous)
        .chain_update(line)
        .finalize()
        .into()
}

fn hex(hash: &[u8; 32]) -> String {
    use std::fmt::Write as _;
    let mut result = String::with_capacity(64);
    for byte in hash {
        let _ = write!(result, "{byte:02x}");
    }
    result
}

impl Journal {
    pub fn start(
        path: &Path,
        model: &Model,
        plan: &Plan,
        parent: Option<&str>,
    ) -> Result<Self, Error> {
        let mut options = File::options();
        options.create_new(true).write(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let file = options.open(path).map_err(|e| match e.kind() {
            ErrorKind::AlreadyExists => Error::Pending(path.into()),
            _ => Error::Folder(folder_of(path), e),
        })?;
        let begun = Self::begin(file, path, model, plan, parent);
        // Nothing was asked yet, so nobody needs a file that failed.
        begun.inspect_err(|_| {
            let _ = fs::remove_file(path);
        })
    }

    fn begin(
        file: File,
        path: &Path,
        model: &Model,
        plan: &Plan,
        parent: Option<&str>,
    ) -> Result<Self, Error> {
        file.try_lock().map_err(locked)?;
        let mut journal = Self {
            file,
            path: path.into(),
            previous: [0; 32],
            written: 0,
        };
        let header = serde_json::json!({
            "format": VERSION, "started_ms": now_ms()?, "model": model,
            "plan": plan, "parent_id": parent
        });
        journal.append(&header)?;
        Ok(journal)
    }

    /// Whether there is room for one more answer and then for the snapshot,
    /// which also names every question of the `left` ones that nobody asked.
    /// An answer without that room could be neither saved nor recovered.
    pub fn room(&self, left: usize) -> Result<(), Error> {
        match self.written + FULL_ROW + left as u64 * EMPTY_ROW <= MAX_DOCUMENT {
            true => Ok(()),
            false => Err(Error::Full),
        }
    }

    pub fn append(&mut self, data: &impl Serialize) -> Result<(), Error> {
        ensure_private(data)?;
        let bytes = serde_json::to_vec(data)?;
        self.written += bytes.len() as u64 + 66;
        if self.written > MAX_DOCUMENT {
            return Err(modelshot_core::study::Error::TooLarge.into());
        }
        self.previous = checksum(&self.previous, &bytes);
        let mut row = hex(&self.previous).into_bytes();
        row.push(b' ');
        row.extend(bytes);
        row.push(b'\n');
        self.file
            .write_all(&row)
            .and_then(|()| self.file.sync_data())
            .map_err(|e| Error::Folder(folder_of(&self.path), e))
    }

    /// Remove the file. Somebody can have removed its folder already.
    pub fn finish(self) -> Result<(), Error> {
        drop(self.file);
        match fs::remove_file(self.path) {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(e.into()),
            _ => Ok(()),
        }
    }
}

/// Whether a run is still writing this checkpoint, here or in another window.
/// A filesystem without locks cannot tell, and then the answer is no.
pub fn in_use(path: &Path) -> bool {
    File::open(path).is_ok_and(|file| {
        beginning(&file) || matches!(file.try_lock_shared(), Err(TryLockError::WouldBlock))
    })
}

/// A run locks its file right after it made it, and only then writes to it. A
/// question for the lock between the two would take it away from that run.
fn beginning(file: &File) -> bool {
    let Ok(metadata) = file.metadata() else {
        return false;
    };
    let age = metadata.modified().ok().and_then(|t| t.elapsed().ok());
    metadata.len() == 0 && age.is_some_and(|age| age < Duration::from_secs(10))
}

fn locked(why: TryLockError) -> Error {
    match why {
        TryLockError::WouldBlock => Error::CheckpointBusy,
        TryLockError::Error(_) => Error::NoLock,
    }
}

/// Read only fully committed rows. A torn final line has no newline. An invalid
/// checksum on any complete row is corruption, never a reason to skip a grade.
pub fn recover(path: &Path) -> Result<Record, Error> {
    if !path.metadata()?.is_file() {
        return Err(Error::Checkpoint);
    }
    let file = File::open(path)?;
    file.try_lock_shared().map_err(locked)?;
    let mut data = Vec::new();
    file.take(MAX_DOCUMENT + 1).read_to_end(&mut data)?;
    if data.len() as u64 > MAX_DOCUMENT {
        return Err(modelshot_core::study::Error::TooLarge.into());
    }
    read(&data).map_err(|e| match e {
        Error::Credential(_) => e,
        _ if Document::decode(&data).is_ok() => Error::Finished(path.into()),
        _ => Error::Checkpoint,
    })
}

fn read(data: &[u8]) -> Result<Record, Error> {
    let mut previous = [0; 32];
    let mut lines = data
        .split_inclusive(|v| *v == b'\n')
        .filter_map(|line| line.strip_suffix(b"\n"))
        .map(|line| {
            let Some((hash, tail)) = line.split_at_checked(64) else {
                return Err(Error::Checkpoint);
            };
            let body = tail.strip_prefix(b" ").ok_or(Error::Checkpoint)?;
            previous = checksum(&previous, body);
            if hex(&previous).as_bytes() != hash {
                return Err(Error::Checkpoint);
            }
            Ok(body)
        });
    let header: Header = serde_json::from_slice(lines.next().ok_or(Error::Checkpoint)??)?;
    if header.format != VERSION
        || !(header.model.provider.local() || header.model.provider.remote())
    {
        return Err(Error::Checkpoint);
    }
    header.model.validate()?;
    header.plan.validate()?;
    let mut completed = Vec::new();
    for line in lines {
        if completed.len() == header.plan.requests() {
            return Err(Error::Checkpoint);
        }
        completed.push(serde_json::from_slice::<Observation>(line?)?);
    }
    let record = Record::recover(
        header.model,
        header.plan,
        header.parent_id,
        header.started_ms,
        completed,
    )?;
    ensure_private(record.run())?;
    Ok(record)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Capture, Permissions,
        draft::{Draft, Grading},
    };
    use modelshot_core::{
        bench::{Rubric, Settings, reductions},
        study::{Diagnostics, ExecutionStatus, MAX_RESPONSE, Provider, Response, Status},
    };

    #[test]
    fn nothing_is_asked_that_the_snapshot_could_not_hold() {
        let folder = std::env::temp_dir().join(format!("modelshot-room-{}", std::process::id()));
        fs::create_dir(&folder).unwrap();
        let path = folder.join("run.pending");
        let plan = Plan::new(Default::default(), 7, 1).unwrap();
        let n = plan.requests();
        let model = Model::new(Provider::Manual, "m".into());
        let journal = Journal::start(&path, &model, &plan, None).unwrap();
        // As long as a file that has room for just one more answer.
        let journal = Journal {
            written: MAX_DOCUMENT - FULL_ROW - n as u64 * EMPTY_ROW,
            ..journal
        };
        let job = Capture {
            answers: Some(vec![Some("x".repeat(1200)); n]),
            model,
            plan,
            parent_id: None,
        };
        let start = |_: &Model, _: &Plan, _: Option<&str>| Ok(Some(journal));
        let done = job.execute(Permissions::default(), |_, _, _| {}, &|| false, start, None);
        let mut done = done.unwrap();
        assert!(matches!(done.broken, Some(Error::Full)));
        assert_eq!(done.kept, 1);
        let answers = done.record.run().observations.iter();
        let mut status = answers.map(|o| o.response.status);
        assert_eq!(status.next(), Some(Status::Complete));
        assert!(status.all(|s| s == Status::Cancelled));
        assert!(done.ended().is_some());
        done.journal.unwrap().finish().unwrap();
        fs::remove_dir(folder).unwrap();
    }

    #[test]
    fn no_row_is_longer_than_the_room_that_is_kept_for_it() {
        let settings = Settings {
            code: true,
            writing: true,
            ..Default::default()
        };
        let plan = Plan::new(settings, 7, 1).unwrap();
        let size = |row: &Observation| serde_json::to_vec(row).unwrap().len() as u64 + 66;
        for task in &plan.tasks {
            for status in [Status::Cancelled, Status::Interrupted] {
                let row = Observation::new(task, 10, Response::unavailable(status), None);
                let size = size(&row.unwrap());
                assert!(size < EMPTY_ROW, "{} {status:?}: {size}", task.id);
            }
        }
        // Control characters are the longest ones in JSON.
        let long = |n: usize| "\u{1}".repeat(n);
        let sandbox = crate::sandbox::Sandbox::detect(false);
        for task in &plan.tasks {
            let answer = long(MAX_RESPONSE);
            let execution = match &task.rubric {
                Rubric::Rust { problem } => {
                    let mut ran = sandbox.evaluate(task, problem, 7, &answer, false);
                    let line = long(16_384 / ran.cases.len() - 1);
                    let output = vec![line; ran.cases.len()].join("\n");
                    ran.status = ExecutionStatus::Ran;
                    ran.stdout = output.clone();
                    ran.diagnostics = long(16_384);
                    ran.reductions = Some(Diagnostics {
                        status: ran.status,
                        stdout: output,
                        diagnostics: long(16_384),
                        elapsed_ms: 1,
                        cases: reductions(problem, ran.seed),
                    });
                    Some(ran)
                }
                _ => None,
            };
            let row = Observation::new(task, 10, Response::answer(answer), execution).unwrap();
            assert!(size(&row) < FULL_ROW, "{}: {}", task.id, size(&row));
        }
    }

    #[test]
    fn an_answer_that_the_checkpoint_does_not_take_is_the_last_one_and_not_lost() {
        let folder = std::env::temp_dir().join(format!("modelshot-full-{}", std::process::id()));
        fs::create_dir(&folder).unwrap();
        let path = folder.join("run.pending");
        let plan = Plan::new(Default::default(), 7, 1).unwrap();
        let model = Model::new(Provider::Manual, "m".into());
        let journal = Journal::start(&path, &model, &plan, None).unwrap();
        // Another run that wants the same name finds it taken.
        let second = Journal::start(&path, &model, &plan, None);
        assert!(matches!(second, Err(Error::Pending(p)) if p == path));
        assert!(path.exists());

        // A file that can only be read stands for a full disk.
        let full = Journal {
            file: File::open(&path).unwrap(),
            ..journal
        };
        let job = Capture {
            answers: Some(vec![Some("x".into()); plan.requests()]),
            model,
            plan,
            parent_id: None,
        };
        let start = |_: &Model, _: &Plan, _: Option<&str>| Ok(Some(full));
        let permissions = Permissions::default();
        let done = job.execute(permissions, |_, _, _| {}, &|| false, start, None);
        let mut done = done.unwrap();
        assert!(matches!(done.broken, Some(Error::Folder(..))));
        let answers = done.record.run().observations.iter();
        let mut status = answers.map(|o| o.response.status);
        assert_eq!(status.next(), Some(Status::Complete));
        assert!(status.all(|s| s == Status::Cancelled));
        assert!(done.ended().is_some());
        done.journal.unwrap().finish().unwrap();

        // Nothing was left out when it was the only question.
        let mut draft = Draft::new(Grading::Final);
        draft.vary(false);
        draft.content.name = "One".into();
        let question = &mut draft.content.questions[0].versions[0];
        question.prompt = "Return 1".into();
        question.reference = "1".into();
        let settings = Settings {
            pack: Some(draft.pack().unwrap()),
            ..Settings::default()
        };
        let plan = Plan::new(settings, 7, 1).unwrap();
        let model = Model::new(Provider::Manual, "m".into());
        let journal = Journal::start(&path, &model, &plan, None).unwrap();
        let full = Journal {
            file: File::open(&path).unwrap(),
            ..journal
        };
        let job = Capture {
            answers: Some(vec![Some("1".into())]),
            model,
            plan,
            parent_id: None,
        };
        let start = |_: &Model, _: &Plan, _: Option<&str>| Ok(Some(full));
        let done = job.execute(permissions, |_, _, _| {}, &|| false, start, None);
        let mut done = done.unwrap();
        assert!(done.broken.is_some() && done.ended().is_none());
        done.journal.unwrap().finish().unwrap();
        fs::remove_dir(folder).unwrap();
    }
}
