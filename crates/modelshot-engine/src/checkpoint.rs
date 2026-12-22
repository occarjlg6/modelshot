//! Crash recovery for network-backed captures. One synced row per completed
//! answer. Recovery never sends a request or runs a submitted program.
use crate::{Error, ensure_private};
use modelshot_core::{
    bench::Plan,
    study::{MAX_DOCUMENT, Model, Observation, Record, now_ms},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

const VERSION: &str = "modelshot-checkpoint/1";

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
        let file = options.open(path)?;
        let begun = Self::begin(file, path, model, plan, parent);
        if begun.is_err() {
            // Nothing was asked yet, so there is nothing to recover either.
            let _ = fs::remove_file(path);
        }
        begun
    }

    fn begin(
        file: File,
        path: &Path,
        model: &Model,
        plan: &Plan,
        parent: Option<&str>,
    ) -> Result<Self, Error> {
        file.try_lock().map_err(|_| Error::CheckpointBusy)?;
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

    pub fn append(&mut self, data: &impl Serialize) -> Result<(), Error> {
        ensure_private(data)?;
        let bytes = serde_json::to_vec(data)?;
        self.written += bytes.len() as u64 + 66;
        if self.written > MAX_DOCUMENT {
            return Err(modelshot_core::study::Error::TooLarge.into());
        }
        self.previous = checksum(&self.previous, &bytes);
        write!(self.file, "{} ", hex(&self.previous))?;
        self.file.write_all(&bytes)?;
        self.file.write_all(b"\n")?;
        self.file.sync_data()?;
        Ok(())
    }

    pub fn finish(self) -> Result<(), Error> {
        drop(self.file);
        fs::remove_file(self.path)?;
        Ok(())
    }
}

/// Whether a run is still writing this checkpoint, here or in another window.
/// A filesystem without locks cannot tell, and then the answer is no.
pub fn in_use(path: &Path) -> bool {
    File::open(path).is_ok_and(|file| {
        matches!(
            file.try_lock_shared(),
            Err(std::fs::TryLockError::WouldBlock)
        )
    })
}

/// Read only fully committed rows. A torn final line has no newline. An invalid
/// checksum on any complete row is corruption, never a reason to skip a grade.
pub fn recover(path: &Path) -> Result<Record, Error> {
    if !path.metadata()?.is_file() {
        return Err(Error::Checkpoint);
    }
    let file = File::open(path)?;
    file.try_lock_shared().map_err(|_| Error::CheckpointBusy)?;
    let mut data = Vec::new();
    file.take(MAX_DOCUMENT + 1).read_to_end(&mut data)?;
    if data.len() as u64 > MAX_DOCUMENT {
        return Err(modelshot_core::study::Error::TooLarge.into());
    }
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
    use modelshot_core::{bench::Settings, study::Provider};

    #[test]
    fn a_checkpoint_that_cannot_begin_leaves_no_file() {
        let name = format!("modelshot-journal-{}.pending", std::process::id());
        let path = std::env::temp_dir().join(name);
        let model = Model::new(Provider::Ollama, "example".into());
        let plan = Plan::new(Settings::default(), 1, 1).unwrap();
        // More than a record may hold, as if the disk had no room for it.
        let parent = "x".repeat(MAX_DOCUMENT as usize);
        assert!(Journal::start(&path, &model, &plan, Some(&parent)).is_err());
        assert!(!path.exists());

        // The file of another run stays.
        fs::write(&path, "someone else").unwrap();
        assert!(Journal::start(&path, &model, &plan, None).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"someone else");
        fs::remove_file(&path).unwrap();
    }
}
