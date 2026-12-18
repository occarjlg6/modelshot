//! The index is an expendable cache. The portable files are authoritative.
use crate::{Error, ensure_private};
use directories::ProjectDirs;
use modelshot_core::{
    Snapshot,
    analysis::summarize,
    bench::{Preset, Track},
    study::{Kind, MAX_DOCUMENT, Model, Provider, Record, digest, now_ms, read_bounded, write_new},
};
use rusqlite::{Connection, ErrorCode, OpenFlags, params};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub enum Document {
    Demo(Box<Snapshot>),
    Study(Box<Record>),
}

impl Document {
    pub fn load(path: &Path) -> Result<Self, Error> {
        #[derive(Deserialize)]
        struct Header {
            run: Version,
        }
        #[derive(Deserialize)]
        struct Version {
            schema_version: u32,
        }
        let bytes = read_bounded(path, MAX_DOCUMENT)?;
        let header: Header = serde_json::from_slice(&bytes)?;
        match header.run.schema_version {
            1 => {
                let snapshot = Snapshot::read(bytes.as_slice())?;
                ensure_private(snapshot.run())?;
                Ok(Self::Demo(Box::new(snapshot)))
            }
            2 => {
                let record = Record::decode(&bytes)?;
                ensure_private(record.run())?;
                Ok(Self::Study(Box::new(record)))
            }
            _ => Err(modelshot_core::study::Error::Version.into()),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Preferences {
    pub provider: Provider,
    pub model: String,
    pub preset: Preset,
    pub repeats: u8,
    pub max_output_tokens: u32,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            provider: Provider::Mock,
            model: "perfect".into(),
            preset: Preset::Quick,
            repeats: 1,
            max_output_tokens: 512,
        }
    }
}
impl Preferences {
    fn validate(&self) -> Result<(), Error> {
        if !(1..=10).contains(&self.repeats) || !(1..=32768).contains(&self.max_output_tokens) {
            return Err(Error::Options);
        }
        Model::new(self.provider, self.model.clone()).validate()?;
        ensure_private(self)
    }
}

#[derive(Debug, Clone)]
pub struct Home(pub PathBuf);

fn private_directory(recursive: bool) -> fs::DirBuilder {
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.recursive(recursive);
    builder
}

fn private_dir(path: &Path) -> std::io::Result<()> {
    private_directory(true).create(path)
}

impl Home {
    pub fn discover() -> Result<Self, Error> {
        if let Some(path) = std::env::var_os("MODELSHOT_HOME").filter(|p| !p.is_empty()) {
            return Ok(Self(PathBuf::from(path)));
        }
        let dirs = ProjectDirs::from("io.github.occarjlg6", "", "Modelshot").ok_or(Error::Home)?;
        let home = Self(dirs.data_local_dir().to_owned());
        // Honor an existing pre-release directory instead of silently abandoning
        // a user's history after removing the duplicate organization component.
        if !home.0.exists()
            && let Some(previous) = ProjectDirs::from("io", "Modelshot", "Modelshot")
        {
            let old = Self(previous.data_local_dir().to_owned());
            if old.snapshots().is_dir() || old.preferences_path().is_file() {
                return Ok(old);
            }
        }
        Ok(home)
    }
    pub fn snapshots(&self) -> PathBuf {
        self.0.join("snapshots")
    }
    pub fn preferences_path(&self) -> PathBuf {
        self.0.join("preferences.json")
    }
    pub fn index_path(&self) -> PathBuf {
        self.0.join("history.sqlite3")
    }

    pub fn settings(&self) -> Result<Preferences, Error> {
        let path = self.preferences_path();
        match path.symlink_metadata() {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Preferences::default()),
            Ok(meta) if meta.is_file() => {}
            _ => return Err(Error::Preferences),
        }
        let bytes = read_bounded(&path, 64 * 1024).map_err(|_| Error::Preferences)?;
        let prefs: Preferences = serde_json::from_slice(&bytes).map_err(|_| Error::Preferences)?;
        prefs.validate().map_err(|e| match e {
            Error::Credential => e,
            _ => Error::Preferences,
        })?;
        Ok(prefs)
    }

    /// Initialize only the storage layout. Bad settings must not prevent
    /// inspection of valid evidence or overwrite a user's existing file.
    pub fn init(&self) -> Result<(), Error> {
        private_dir(&self.snapshots())?;
        let path = self.preferences_path();
        if let Err(e) = path.symlink_metadata() {
            if e.kind() != std::io::ErrorKind::NotFound {
                return Err(e.into());
            }
            // Another client can win the race to initialize this directory.
            match self.create_defaults() {
                Err(Error::Core(modelshot_core::study::Error::Io(io)))
                    if io.kind() == std::io::ErrorKind::AlreadyExists => {}
                result => result?,
            }
        }
        let _ = self.open_index();
        Ok(())
    }

    fn create_defaults(&self) -> Result<(), Error> {
        let prefs = Preferences::default();
        prefs.validate()?;
        write_new(
            &self.preferences_path(),
            &serde_json::to_vec_pretty(&prefs)?,
        )?;
        Ok(())
    }

    /// Explicit recovery. Move the original into a fresh private directory
    /// without parsing or copying its contents. Never follow a link or
    /// overwrite a concurrently created preferences file.
    pub fn reset_settings(&self) -> Result<Option<PathBuf>, Error> {
        private_dir(&self.0)?;
        let path = self.preferences_path();
        let backup = match path.symlink_metadata() {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Ok(meta) if meta.is_file() => {
                let folder = self.0.join(format!(
                    "preferences-before-reset-{}-{}",
                    now_ms()?,
                    std::process::id()
                ));
                private_directory(false).create(&folder)?;
                let saved = folder.join("preferences.json");
                fs::rename(path, &saved)?;
                Some(saved)
            }
            _ => return Err(Error::Preferences),
        };
        if let Err(e) = self.create_defaults() {
            return Err(match backup {
                Some(saved) => Error::Reset(saved),
                None => e,
            });
        }
        Ok(backup)
    }

    pub fn save_settings(&self, prefs: &Preferences) -> Result<(), Error> {
        prefs.validate()?;
        // Never silently replace unreadable settings after a fallback.
        self.settings()?;
        private_dir(&self.0)?;
        let path = self.preferences_path();
        let temp = self
            .0
            .join(format!("prefs-{}-{}.tmp", std::process::id(), now_ms()?));
        write_new(&temp, &serde_json::to_vec_pretty(prefs)?)?;
        fs::rename(temp, path)?;
        Ok(())
    }

    pub fn save(&self, record: &Record, custom: Option<&Path>) -> Result<PathBuf, Error> {
        ensure_private(record.run())?;
        let target = match custom {
            Some(path) => path.to_owned(),
            None => {
                private_dir(&self.snapshots())?;
                self.snapshots().join(format!(
                    "{}-{}.modelshot",
                    record.run().created_ms,
                    &record.id()[..16]
                ))
            }
        };
        record.save(&target)?;
        Ok(target)
    }

    fn open_index(&self) -> rusqlite::Result<Connection> {
        let path = self.index_path();
        // Pre-create with restricted mode even under an existing shared parent.
        let mut options = fs::File::options();
        options.create_new(true).write(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        if let Err(e) = options.open(&path)
            && e.kind() != std::io::ErrorKind::AlreadyExists
        {
            return Err(rusqlite::Error::InvalidPath(path));
        }
        let db = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NOFOLLOW,
        )?;
        db.execute_batch("PRAGMA trusted_schema = OFF;
            CREATE TABLE IF NOT EXISTS snapshots(
                name TEXT PRIMARY KEY, size INTEGER NOT NULL, modified TEXT NOT NULL, summary TEXT NOT NULL
            );")?;
        Ok(db)
    }

    /// Cache hits accelerate listings only. Opening, comparing, reviewing and
    /// exporting always revalidate the file regardless of its cached summary.
    pub fn history(&self, rebuild: bool) -> Result<History, Error> {
        private_dir(&self.snapshots())?;
        let mut history = History::default();
        let opened = self.open_index();
        let corrupt = opened.as_ref().is_err_and(|e| {
            matches!(
                e.sqlite_error_code(),
                Some(ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase)
            )
        });
        let mut db = opened.ok();
        if rebuild && corrupt && self.index_path().is_file() {
            // Preserve a damaged index. No snapshot or preference is moved.
            let backup = self
                .0
                .join(format!("history-damaged-{}.sqlite3", now_ms()?));
            if !backup.try_exists()? && fs::rename(self.index_path(), backup).is_ok() {
                db = self.open_index().ok();
            }
        }
        let tx = db.as_mut().and_then(|db| db.transaction().ok());
        history.cache_available = tx.is_some();
        if let Some(tx) = &tx {
            let _ = tx.execute_batch("CREATE TEMP TABLE live (name TEXT PRIMARY KEY);");
        }
        for file in fs::read_dir(self.snapshots())? {
            let entry = file?;
            let path = entry.path();
            if !entry.file_type()?.is_file() {
                continue;
            }
            if path.extension().is_some_and(|e| e == "pending") {
                history.pending.push(path);
                continue;
            }
            if path.extension().is_none_or(|e| e != "modelshot") {
                continue;
            }
            let metadata = entry.metadata()?;
            if metadata.len() > MAX_DOCUMENT {
                history.invalid.push(path);
                continue;
            }
            // The input bound fits comfortably in SQLite's signed INTEGER.
            let size = metadata.len() as i64;
            // Lossy conversion can collapse distinct non-UTF-8 paths into
            // the same cache entry. Read those directly without indexing.
            let name = entry.file_name().into_string().ok();
            let stamp = metadata
                .modified()
                .ok()
                .and_then(|v| v.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|v| v.as_nanos().to_string())
                .unwrap_or_default();
            if let (Some(tx), Some(name)) = (&tx, &name) {
                let _ = tx.execute("INSERT OR IGNORE INTO live(name) VALUES (?1)", [name]);
                if !rebuild
                    && !stamp.is_empty()
                    && let Ok(json) = tx.query_row::<String, _, _>(
                        "SELECT summary FROM snapshots WHERE name=?1 AND size=?2 AND modified=?3
                         AND length(summary)<65536",
                        params![name, size, stamp],
                        |row| row.get(0),
                    )
                    && let Ok(mut summary) = serde_json::from_str::<Entry>(&json)
                    && summary.sane()
                    && ensure_private(&summary).is_ok()
                {
                    summary.path = path;
                    history.entries.push(summary);
                    continue;
                }
            }
            match Document::load(&path).and_then(|d| Entry::from_document(&d, path.clone())) {
                Ok(summary) => {
                    if let (Some(tx), Some(name)) = (&tx, &name) {
                        let json = serde_json::to_string(&summary)?;
                        if tx
                            .execute(
                                "INSERT OR REPLACE INTO snapshots VALUES (?1,?2,?3,?4)",
                                params![name, size, stamp, json],
                            )
                            .is_err()
                        {
                            history.cache_available = false;
                        }
                    }
                    history.entries.push(summary);
                }
                Err(_) => {
                    history.invalid.push(path);
                    if let (Some(tx), Some(name)) = (&tx, &name) {
                        let _ = tx.execute("DELETE FROM snapshots WHERE name=?1", [name]);
                    }
                }
            }
        }
        if let Some(tx) = tx {
            history.cache_available &= tx
                .execute(
                    "DELETE FROM snapshots WHERE name NOT IN (SELECT name FROM live)",
                    [],
                )
                .is_ok()
                && tx.commit().is_ok();
        }
        history
            .entries
            .sort_by(|a, b| (a.time_ms, &a.path).cmp(&(b.time_ms, &b.path)));
        // Copies of a record represent the same observations, even if the
        // JSON was reformatted. Preserve every file and count the ID once.
        let mut ids = std::collections::BTreeSet::new();
        history.entries.retain(|entry| {
            if ids.insert(entry.id.clone()) {
                return true;
            }
            history.duplicates.push(entry.path.clone());
            false
        });
        Ok(history)
    }
}

#[derive(Default)]
pub struct History {
    pub entries: Vec<Entry>,
    pub invalid: Vec<PathBuf>,
    pub duplicates: Vec<PathBuf>,
    pub pending: Vec<PathBuf>,
    pub cache_available: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Entry {
    #[serde(skip)]
    pub path: PathBuf,
    pub id: String,
    pub time_ms: u64,
    pub provider: String,
    pub model: String,
    pub simulated: bool,
    pub kind: String,
    pub replay: Option<f64>,
    pub fresh: Option<f64>,
    pub series: Option<String>,
}

impl Entry {
    fn sane(&self) -> bool {
        let hash = |s: &str| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit());
        hash(&self.id)
            && self.series.as_deref().is_none_or(hash)
            && [&self.provider, &self.model, &self.kind]
                .iter()
                .all(|v| !v.is_empty() && v.len() <= 256 && !v.chars().any(char::is_control))
            && [self.replay, self.fresh]
                .into_iter()
                .flatten()
                .all(|s| (0.0..=1.0).contains(&s))
    }

    pub fn from_document(doc: &Document, path: PathBuf) -> Result<Self, Error> {
        Ok(match doc {
            Document::Demo(s) => Self {
                path,
                id: s.id().into(),
                time_ms: (s.run().created_unix_ns / 1_000_000)
                    .try_into()
                    .unwrap_or_default(),
                provider: "mock".into(),
                model: format!("{:?}", s.run().model),
                simulated: true,
                kind: "Demo".into(),
                replay: None,
                fresh: None,
                series: None,
            },
            Document::Study(s) => Self::from_record(s, path)?,
        })
    }

    pub fn from_record(s: &Record, path: PathBuf) -> Result<Self, Error> {
        let run = s.run();
        let summary = summarize(s, None);
        Ok(Self {
            path,
            id: s.id().into(),
            time_ms: run.created_ms,
            provider: run.model.provider.name().into(),
            model: run.model.requested.clone(),
            simulated: run.simulated,
            kind: format!("{:?}", run.kind),
            replay: summary.track(Track::Replay).and_then(|g| g.mean),
            fresh: summary.track(Track::Fresh).and_then(|g| g.mean),
            series: if matches!(run.kind, Kind::Baseline | Kind::Recheck) {
                Some(digest(&(
                    &run.model,
                    &run.plan.settings,
                    run.plan.replay_seed,
                    run.plan.repeats,
                    &run.plan.generator,
                    &run.grader,
                ))?)
            } else {
                None
            },
        })
    }
}

pub fn utc(ms: u64) -> String {
    time::OffsetDateTime::from_unix_timestamp_nanos(i128::from(ms) * 1_000_000)
        .ok()
        .and_then(|d| {
            d.format(&time::format_description::well_known::Rfc3339)
                .ok()
        })
        .unwrap_or_else(|| format!("{ms} ms since Unix epoch"))
}
