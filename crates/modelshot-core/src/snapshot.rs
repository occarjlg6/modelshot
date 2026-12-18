use crate::{Error, Evaluation, GRADER, Mock, benchmark, grade};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

const LIMIT: u64 = 1024 * 1024;
const SCHEMA: u32 = 1;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Run {
    pub schema_version: u32,
    pub app_version: String,
    pub created_unix_ns: u128,
    pub parent_id: Option<String>,
    pub simulated: bool,
    pub provider: String,
    pub model: Mock,
    pub seed: u64,
    pub generator: String,
    pub grader: String,
    pub evaluations: [Evaluation; 3],
}

impl Run {
    fn digest(&self) -> Result<String, Error> {
        let bytes = serde_json::to_vec(self)?;
        Ok(format!("{:x}", Sha256::digest(bytes)))
    }

    fn validate(&self) -> Result<(), Error> {
        if self.generator != benchmark::VERSION || self.grader != GRADER {
            return Err(Error::Unsupported);
        }
        let parent_ok = match (self.model, &self.parent_id) {
            (Mock::Baseline, None) => true,
            (Mock::Regressed, Some(id)) => {
                id.len() == 64
                    && id
                        .bytes()
                        .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
            }
            _ => false,
        };
        if !self.simulated || self.provider != "mock" || self.app_version.is_empty() || !parent_ok {
            return Err(Error::Inconsistent);
        }
        for (eval, challenge) in self.evaluations.iter().zip(benchmark::generate(self.seed)) {
            if eval.challenge != challenge
                || eval.score != grade(&challenge.expected, &eval.raw_response)
            {
                return Err(Error::Inconsistent);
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

/// A checked v1 snapshot. Deserialization alone cannot construct this type.
#[derive(Debug)]
pub struct Snapshot(Envelope);

impl Snapshot {
    pub fn id(&self) -> &str {
        &self.0.sha256
    }

    pub fn run(&self) -> &Run {
        &self.0.run
    }

    pub(crate) fn simulate(
        seed: u64,
        model: Mock,
        parent_id: Option<String>,
    ) -> Result<Self, Error> {
        let [small, large, rust] = benchmark::generate(seed).map(|challenge| {
            let raw_response = model.answer(&challenge.id, &challenge.prompt)?;
            let score = grade(&challenge.expected, &raw_response);
            Ok::<_, Error>(Evaluation {
                challenge,
                raw_response,
                score,
            })
        });
        let run = Run {
            schema_version: SCHEMA,
            app_version: env!("CARGO_PKG_VERSION").into(),
            created_unix_ns: SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos(),
            parent_id,
            simulated: true,
            provider: "mock".into(),
            model,
            seed,
            generator: benchmark::VERSION.into(),
            grader: GRADER.into(),
            evaluations: [small?, large?, rust?],
        };
        run.validate()?;
        Ok(Self(Envelope {
            sha256: run.digest()?,
            run,
        }))
    }

    /// Never truncate an existing path, even if another writer races us.
    pub fn save(&self, path: &Path) -> Result<(), Error> {
        let bytes = serde_json::to_vec_pretty(&self.0)?;
        if bytes.len() as u64 > LIMIT {
            return Err(Error::TooLarge);
        }
        let mut options = File::options();
        options.create_new(true).write(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(path)?;
        file.write_all(&bytes)?;
        file.sync_all()?;
        Ok(())
    }

    pub fn load(path: &Path) -> Result<Self, Error> {
        if !path.metadata()?.is_file() {
            return Err(Error::Io(std::io::Error::other("expected a regular file")));
        }
        Self::read(File::open(path)?)
    }

    pub fn read(reader: impl Read) -> Result<Self, Error> {
        let mut bytes = Vec::new();
        reader.take(LIMIT + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > LIMIT {
            return Err(Error::TooLarge);
        }
        let envelope: Envelope = serde_json::from_slice(&bytes)?;
        if envelope.run.schema_version != SCHEMA {
            return Err(Error::Unsupported);
        }
        if envelope.run.digest()? != envelope.sha256 {
            return Err(Error::Integrity);
        }
        envelope.run.validate()?;
        Ok(Self(envelope))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn envelope() -> Envelope {
        Snapshot::simulate(42, Mock::Baseline, None).unwrap().0
    }

    fn read(e: &Envelope) -> Result<Snapshot, Error> {
        Snapshot::read(serde_json::to_vec(e).unwrap().as_slice())
    }

    // Derived independently with Python hashlib over compact UTF-8 JSON.
    // Changing this value requires a compatibility review, even for wording edits.
    #[test]
    fn v1_evidence_and_serialization_are_stable() {
        let mut e = Snapshot::simulate(42, Mock::Regressed, Some("0".repeat(64)))
            .unwrap()
            .0;
        e.run.created_unix_ns = 0;
        e.run.app_version = "0.1.0".into();
        e.sha256 = "1cf0115db962be487728dbf28b3daa6ac7ef7dbe80fb11d3743edaa62a7ab37f".into();
        assert_eq!(read(&e).unwrap().id(), e.sha256);
    }

    #[test]
    fn rejects_broken_files_and_future_schemas() {
        assert!(matches!(Snapshot::read(&b"{bad"[..]), Err(Error::Json(_))));
        assert!(matches!(
            Snapshot::read(std::io::repeat(0)),
            Err(Error::TooLarge)
        ));
        let mut e = envelope();
        e.run.schema_version = 2;
        assert!(matches!(read(&e), Err(Error::Unsupported)));
    }

    #[test]
    fn rejects_tampering_even_if_scores_are_rehashed() {
        let mut e = envelope();
        e.run.evaluations[0].score.awarded = 0;
        assert!(matches!(read(&e), Err(Error::Integrity)));
        e.sha256 = e.run.digest().unwrap();
        assert!(matches!(read(&e), Err(Error::Inconsistent)));
    }

    #[test]
    fn rejects_rehashed_changes_to_challenges_or_simulation_label() {
        for mutate in [
            (|r: &mut Run| r.simulated = false) as fn(&mut Run),
            |r| r.evaluations[1].challenge.prompt.clear(),
            |r| r.evaluations[2].challenge.expected.clear(),
        ] {
            let mut e = envelope();
            mutate(&mut e.run);
            e.sha256 = e.run.digest().unwrap();
            assert!(matches!(read(&e), Err(Error::Inconsistent)));
        }
    }
}
