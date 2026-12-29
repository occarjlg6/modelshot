//! The index is an expendable cache. The portable files are authoritative.
use crate::{Error, display, ensure_private, names, search};
use directories::ProjectDirs;
use modelshot_core::{
    Snapshot,
    analysis::{Coverage, summarize},
    bench::{Preset, Track},
    study::{
        Kind, MAX_DOCUMENT, MAX_OUTPUT, Model, Provider, Record, digest, now_ms, read_bounded,
        write_new,
    },
};
use rusqlite::{Connection, ErrorCode, OpenFlags, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub enum Document {
    Demo(Box<Snapshot>),
    Study(Box<Record>),
}

impl Document {
    pub fn load(path: &Path) -> Result<Self, Error> {
        Self::decode(&read_bounded(path, MAX_DOCUMENT)?)
    }

    pub(crate) fn decode(bytes: &[u8]) -> Result<Self, Error> {
        #[derive(Deserialize)]
        struct Header {
            run: Version,
        }
        #[derive(Deserialize)]
        struct Version {
            schema_version: u32,
        }
        let header: Header = serde_json::from_slice(bytes)?;
        match header.run.schema_version {
            1 => {
                let snapshot = Snapshot::read(bytes)?;
                ensure_private(snapshot.run())?;
                Ok(Self::Demo(Box::new(snapshot)))
            }
            2 => {
                let record = Record::decode(bytes)?;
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
    // These are form defaults only. They never authorize execution or API calls.
    pub desktop_endpoint: Option<String>,
    pub desktop_code: bool,
    pub desktop_writing: bool,
    pub desktop_repository: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            provider: Provider::Mock,
            model: "perfect".into(),
            preset: Preset::Quick,
            repeats: 1,
            max_output_tokens: MAX_OUTPUT,
            desktop_endpoint: None,
            desktop_code: false,
            desktop_writing: false,
            desktop_repository: false,
        }
    }
}
impl Preferences {
    fn validate(&self) -> Result<(), Error> {
        if !(1..=10).contains(&self.repeats) {
            return Err(modelshot_core::study::Error::Settings(
                "attempts per task must be between 1 and 10",
            )
            .into());
        }
        if !(1..=32768).contains(&self.max_output_tokens) {
            return Err(modelshot_core::study::Error::Settings(
                "the output token limit must be between 1 and 32768",
            )
            .into());
        }
        let mut model = Model::new(self.provider, self.model.clone());
        model.endpoint.clone_from(&self.desktop_endpoint);
        model.validate()?;
        ensure_private(self)
    }
}

#[derive(Debug, Clone)]
pub struct Home(pub PathBuf);

/// Where a browser or a mail program leaves the files that someone wants to
/// open, or else the personal folder.
pub fn downloads() -> Option<PathBuf> {
    let dirs = directories::UserDirs::new()?;
    let usual = dirs.download_dir().filter(|dir| dir.is_dir());
    Some(usual.unwrap_or_else(|| dirs.home_dir()).to_owned())
}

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

/// Atomically reserve a new example folder without merging prior evidence.
pub fn new_private_directory(path: &Path) -> Result<(), Error> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        private_dir(parent)?;
    }
    private_directory(false)
        .create(path)
        .map_err(|e| unwritable(path, e.into()))
}

pub(crate) fn private_dir(path: &Path) -> Result<(), Error> {
    let made = private_directory(true).create(path);
    made.map_err(|e| Error::Folder(path.into(), e))
}

/// The folder of a file, also when only the name of the file was typed.
pub(crate) fn folder_of(file: &Path) -> PathBuf {
    match file.parent().filter(|p| !p.as_os_str().is_empty()) {
        Some(folder) => folder.to_owned(),
        None => std::env::current_dir().unwrap_or_else(|_| ".".into()),
    }
}

/// Why a new file could not be saved.
pub fn unwritable(file: &Path, error: modelshot_core::study::Error) -> Error {
    use modelshot_core::study::Error::Io;
    match error {
        Io(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Error::Exists(file.into()),
        Io(e) if cfg!(windows) && e.kind() == std::io::ErrorKind::InvalidFilename => {
            Error::Name(file.file_name().unwrap_or_default().into())
        }
        Io(e) => Error::Folder(folder_of(file), e),
        e => e.into(),
    }
}

/// Wait until no other program holds this file. A disk without locks, as some
/// shared folders are, works as before.
pub(crate) fn lock(path: &Path) -> Result<fs::File, Error> {
    let mut options = fs::File::options();
    let file = options
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)?;
    match file.lock() {
        Err(e) if e.kind() != std::io::ErrorKind::Unsupported => Err(e.into()),
        _ => Ok(file),
    }
}

/// Swap a file in one step, and leave nothing behind when that fails. Never
/// used for evidence.
pub(crate) fn replace(path: &Path, bytes: &[u8]) -> Result<(), Error> {
    let name = path.file_stem().unwrap_or_default().to_string_lossy();
    let name = format!("{name}-{}-{}.tmp", std::process::id(), now_ms()?);
    let temporary = path.with_file_name(name);
    write_new(&temporary, bytes).map_err(|e| unwritable(&temporary, e))?;
    if let Err(e) = fs::rename(&temporary, path) {
        let _ = fs::remove_file(temporary);
        return Err(e.into());
    }
    Ok(())
}

impl Home {
    pub fn discover() -> Result<Self, Error> {
        if let Some(path) = std::env::var_os("MODELSHOT_HOME").filter(|p| !p.is_empty()) {
            let path = PathBuf::from(path);
            if !path.is_absolute() {
                return Err(Error::RelativeHome);
            }
            return Ok(Self(path));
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
    pub fn exports(&self) -> Result<PathBuf, Error> {
        let path = self.0.join("exports");
        private_dir(&path)?;
        Ok(path)
    }

    /// Save a content ID only. Never resolve an arbitrary path from preferences.
    pub fn pin(&self, id: Option<&str>) -> Result<(), Error> {
        let path = self.pin_path();
        if let Some(id) = id {
            if !valid_id(id) {
                return Err(Error::Options);
            }
            self.replace(&path, id.as_bytes())?;
        } else if let Err(e) = fs::remove_file(path)
            && e.kind() != std::io::ErrorKind::NotFound
        {
            return Err(e.into());
        }
        Ok(())
    }

    pub fn pin_path(&self) -> PathBuf {
        self.0.join("baseline.id")
    }

    pub fn pinned_id(&self) -> Option<String> {
        let path = self.pin_path();
        if !path.symlink_metadata().ok()?.is_file() {
            return None;
        }
        let id = String::from_utf8(read_bounded(&path, 64).ok()?).ok()?;
        valid_id(&id).then_some(id)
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
            Error::Credential(_) => e,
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
                Err(Error::Exists(_)) => {}
                result => result?,
            }
        }
        let _ = self.open_index();
        Ok(())
    }

    fn create_defaults(&self) -> Result<(), Error> {
        let prefs = Preferences::default();
        prefs.validate()?;
        let path = self.preferences_path();
        write_new(&path, &serde_json::to_vec_pretty(&prefs)?).map_err(|e| unwritable(&path, e))
    }

    /// Explicit recovery. Move the original into a fresh private directory
    /// without parsing or copying its contents. Never follow a link or
    /// overwrite a concurrently created preferences file.
    pub fn reset_settings(&self) -> Result<Option<PathBuf>, Error> {
        let backup = self.set_aside(&self.preferences_path(), "preferences")?;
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
        self.replace_own(
            &self.preferences_path(),
            "your defaults",
            &serde_json::to_vec_pretty(prefs)?,
        )
    }

    /// The same as `replace` for what a person asked to keep. An error names
    /// that and not a snapshot.
    pub(crate) fn replace_own(
        &self,
        path: &Path,
        what: &'static str,
        bytes: &[u8],
    ) -> Result<(), Error> {
        self.replace(path, bytes).map_err(|e| match e {
            Error::Io(io) | Error::Folder(_, io) => Error::Kept(what, io),
            e => e,
        })
    }

    /// Hold this while a file of this folder is read, changed and written, so
    /// that two programs never undo what the other one saved. The system
    /// releases it with the file, also when a program ends early.
    pub fn lock(&self) -> Result<fs::File, Error> {
        private_dir(&self.0)?;
        lock(&self.0.join(".lock")).map_err(|e| match e {
            Error::Io(e) => Error::Folder(self.0.clone(), e),
            e => e,
        })
    }

    /// Write a file of this folder in one step, so a reader finds either the
    /// old content or the new one.
    pub(crate) fn replace(&self, path: &Path, bytes: &[u8]) -> Result<(), Error> {
        private_dir(&self.0)?;
        replace(path, bytes)
    }

    /// The providers whose key a person asked to keep in the password store of
    /// the system. Names only, so nobody has to open that store to find out.
    pub fn kept_keys(&self) -> Vec<Provider> {
        let read = read_bounded(&self.kept_keys_path(), 4096).ok();
        read.and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    pub fn kept_keys_path(&self) -> PathBuf {
        self.0.join("kept-keys.json")
    }

    pub fn save_kept_keys(&self, providers: &[Provider]) -> Result<(), Error> {
        self.replace(&self.kept_keys_path(), &serde_json::to_vec(providers)?)
    }

    /// Move a file of this folder into a fresh private directory. A link is
    /// moved itself and never followed.
    pub(crate) fn set_aside(&self, path: &Path, what: &str) -> Result<Option<PathBuf>, Error> {
        private_dir(&self.0)?;
        match path.symlink_metadata() {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Ok(meta) if meta.is_file() || meta.is_symlink() => {
                let folder = self.0.join(format!(
                    "{what}-before-reset-{}-{}",
                    now_ms()?,
                    std::process::id()
                ));
                private_directory(false).create(&folder)?;
                let kept = folder.join(path.file_name().ok_or(Error::Options)?);
                fs::rename(path, &kept)?;
                Ok(Some(kept))
            }
            Ok(_) => {
                let what = format!("{} is not a file", display::path(path));
                Err(std::io::Error::other(what).into())
            }
            Err(e) => Err(e.into()),
        }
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
        if custom.is_none()
            && record.run().kind == Kind::Recovery
            && target.symlink_metadata().is_ok_and(|m| m.is_file())
            && Record::load(&target).is_ok_and(|prior| prior.id() == record.id())
        {
            return Ok(target);
        }
        match record.save(&target) {
            Ok(()) => Ok(target),
            Err(e) => Err(unwritable(&target, e)),
        }
    }

    /// Save what was paid for. It goes to the history when it cannot be saved
    /// where somebody wanted it, and the error says where it is.
    pub fn keep(&self, record: &Record, custom: Option<&Path>) -> Result<PathBuf, Error> {
        let why = match self.save(record, custom) {
            Err(why) if custom.is_some() => Box::new(why),
            result => return result,
        };
        Err(match self.save(record, None) {
            Ok(path) => Error::Elsewhere(path, why),
            Err(also) => Error::Nowhere(why, Box::new(also)),
        })
    }

    /// Make sure that a snapshot of about this many bytes can be saved, before
    /// anything is sent for it. Only a file of that size shows a full disk.
    pub fn writable(&self, custom: Option<&Path>, bytes: usize) -> Result<(), Error> {
        let unsent = |e| Error::Unsent(Box::new(e));
        let folder = match custom {
            Some(path) => folder_of(path),
            None => {
                self.init().map_err(unsent)?;
                self.snapshots()
            }
        };
        let trial = folder.join(format!(
            "modelshot-{}-{}.tmp",
            std::process::id(),
            now_ms()?
        ));
        write_new(&trial, &vec![0; bytes]).map_err(|e| unsent(unwritable(&trial, e)))?;
        let _ = fs::remove_file(trial);
        Ok(())
    }

    /// Called only from the personal history list. Keep the checkpoint in
    /// a fresh private directory after the recovered snapshot is durable.
    pub fn recover_and_archive(&self, file: &Path) -> Result<(PathBuf, PathBuf), Error> {
        if file.parent() != Some(self.snapshots().as_path())
            || file.extension().is_none_or(|ext| ext != "pending")
            || !file.symlink_metadata()?.is_file()
        {
            return Err(Error::Checkpoint);
        }
        let recovered = crate::checkpoint::recover(file)?;
        // First, so that nothing is changed when it cannot be made.
        let folder = self
            .0
            .join("recovered")
            .join(format!("{}-{}", now_ms()?, std::process::id()));
        new_private_directory(&folder)?;
        let archived = folder.join(file.file_name().ok_or(Error::Checkpoint)?);
        let moved = self.save(&recovered, None).and_then(|saved| {
            let moved = fs::rename(file, &archived);
            moved.map_err(|_| Error::Cleanup(saved.clone()))?;
            Ok(saved)
        });
        let saved = moved.inspect_err(|_| {
            let _ = fs::remove_dir(&folder);
        })?;
        Ok((saved, archived))
    }

    fn open_index(&self) -> rusqlite::Result<Connection> {
        // SQLite's Unix NOFOLLOW also rejects aliases in ancestor paths
        // (including /var -> /private/var on macOS). Resolve only the home,
        // never the database itself. Keep user-facing paths unchanged.
        #[cfg(unix)]
        let path = self
            .0
            .canonicalize()
            .map(Self)
            .map_err(|_| rusqlite::Error::InvalidPath(self.index_path()))?
            .index_path();
        #[cfg(not(unix))]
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
            && (e.kind() != std::io::ErrorKind::AlreadyExists
                || !path.symlink_metadata().is_ok_and(|m| m.is_file()))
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
            if !backup.try_exists()? && fs::rename(self.index_path(), &backup).is_ok() {
                db = self.open_index().ok();
                history.damaged = Some(backup);
            }
        }
        // Nothing is held while the files are read. Other windows read the same
        // folder at the same moment, and each would shut the others out.
        let mut find = db.as_ref().and_then(|db| {
            let row = "SELECT summary, modified FROM snapshots WHERE name=?1 AND size=?2
                       AND length(summary)<65536";
            db.prepare(row).ok()
        });
        let (mut live, mut learned) = (BTreeSet::new(), Vec::new());
        for file in fs::read_dir(self.snapshots())? {
            let entry = file?;
            let path = entry.path();
            if !entry.file_type()?.is_file() || beside(&entry.file_name()) {
                continue;
            }
            if path.extension().is_some_and(|e| e == "pending") {
                // A run that ends now takes its file away.
                if !crate::checkpoint::in_use(&path) && path.exists() {
                    history.pending.push(path);
                }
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
            let Ok(bytes) = read_bounded(&path, MAX_DOCUMENT) else {
                history.invalid.push(path);
                continue;
            };
            let size = bytes.len() as i64;
            // Decode the same bytes on a cache miss.
            let source = Sha256::digest(&bytes);
            let name = entry.file_name().into_string().ok();
            if !rebuild
                && let (Some(find), Some(name)) = (&mut find, &name)
                && let Ok((json, kept)) = find
                    .query_row::<(String, String), _, _>(params![name, size], |row| {
                        Ok((row.get(0)?, row.get(1)?))
                    })
                && kept == stamp(&source, &json)
                && let Ok(mut summary) = serde_json::from_str::<Entry>(&json)
                && summary.sane()
                && ensure_private(&summary).is_ok()
            {
                summary.path = path;
                history.entries.push(summary);
                live.insert(name.clone());
                continue;
            }
            match Document::decode(&bytes).and_then(|d| Entry::from_document(&d, path.clone())) {
                Ok(summary) => {
                    if let Some(name) = name {
                        let json = serde_json::to_string(&summary)?;
                        learned.push((name.clone(), size, stamp(&source, &json), json));
                        live.insert(name);
                    }
                    history.entries.push(summary);
                }
                Err(_) => history.invalid.push(path),
            }
        }
        drop(find);
        history.cache_available = db.is_some_and(|mut db| learn(&mut db, &live, &learned).is_ok());
        history.pending.sort();
        history
            .entries
            .sort_by(|a, b| (a.time_ms, &a.path).cmp(&(b.time_ms, &b.path)));
        // Copies of a record represent the same observations, even if the
        // JSON was reformatted. Preserve every file and count the ID once.
        let mut ids = BTreeSet::new();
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

impl Home {
    /// Delete these snapshots from the history for good, with every copy that
    /// lies beside them. Nothing outside of its folder is touched. Only a
    /// person who has just said yes to exactly these may cause this. Returns
    /// whether the baseline was one of them, which is then no longer pinned.
    ///
    /// The folder is read again, so a file that took the name of one of them
    /// since then stays. One that is gone already is no failure. After a file
    /// that cannot be deleted the others still go.
    pub fn delete(&self, ids: &BTreeSet<String>) -> Result<bool, Error> {
        let _held = self.lock()?;
        let history = self.history(false)?;
        // A copy that stays would bring its snapshot back.
        let copies = history.duplicates.into_iter().filter_map(|path| {
            let copy = Document::load(&path).ok()?;
            Entry::from_document(&copy, path).ok()
        });
        let files = copies.chain(history.entries);
        let (mut kept, mut failed) = (BTreeSet::new(), None);
        for Entry { path, id, .. } in files.filter(|entry| ids.contains(&entry.id)) {
            match fs::remove_file(&path) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                    kept.insert(id);
                    failed.get_or_insert(Error::Undeleted(path, e));
                }
                _ => {}
            }
        }
        let pinned = self.pinned_id();
        let unpin = pinned.is_some_and(|id| ids.contains(&id) && !kept.contains(&id));
        if unpin {
            self.pin(None)?;
        }
        failed.map_or(Ok(unpin), Err)
    }
}

/// Take these rows into the index, and out of it what has no `live` file. That
/// is one short step, and whoever meets it waits for a moment.
fn learn(
    db: &mut Connection,
    live: &BTreeSet<String>,
    rows: &[(String, i64, String, String)],
) -> rusqlite::Result<()> {
    let mut gone = Vec::new();
    let mut names = db.prepare("SELECT rowid, name FROM snapshots")?;
    let mut found = names.query([])?;
    while let Some(row) = found.next()? {
        let name = row.get_ref(1)?.as_str();
        if !name.is_ok_and(|name| live.contains(name)) {
            gone.push(row.get::<_, i64>(0)?);
        }
    }
    drop(found);
    drop(names);
    if rows.is_empty() && gone.is_empty() {
        return Ok(());
    }
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    for row in gone {
        tx.execute("DELETE FROM snapshots WHERE rowid=?1", [row])?;
    }
    for (name, size, stamp, json) in rows {
        let row = "INSERT OR REPLACE INTO snapshots VALUES (?1,?2,?3,?4)";
        tx.execute(row, params![name, size, stamp, json])?;
    }
    tx.commit()
}

/// Binds a row of the index to the bytes of its file and to its own summary.
/// A file that was edited and a row that was damaged both miss, and the row is
/// made again from the file. This keeps the 0.2.0 schema usable: the column
/// used to hold the time of the last change. The number rises with every new
/// field of a summary and when a count is found in another way.
fn stamp(source: &[u8], summary: &str) -> String {
    let both = Sha256::new().chain_update(source).chain_update(summary);
    format!("sha256-v12:{:x}", both.finalize())
}

#[derive(Default)]
pub struct History {
    pub entries: Vec<Entry>,
    pub invalid: Vec<PathBuf>,
    pub duplicates: Vec<PathBuf>,
    /// Checkpoints of interrupted runs. A run in progress is not one of them.
    pub pending: Vec<PathBuf>,
    pub cache_available: bool,
    /// Where a rebuild put an index that could not be read.
    pub damaged: Option<PathBuf>,
}

impl History {
    /// The newest run whose scores can be followed. A run with gaps does not
    /// hide the others.
    pub fn newest_run(&self) -> Option<&Entry> {
        self.entries.iter().rev().find(|e| e.series.is_some())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Entry {
    #[serde(skip)]
    pub path: PathBuf,
    pub id: String,
    pub time_ms: u64,
    pub provider: String,
    pub model: String,
    /// What the questions are called: a benchmark, or one of the built-in
    /// sizes. The first records have neither.
    pub benchmark: Option<String>,
    pub simulated: bool,
    pub kind: String,
    pub replay: Option<f64>,
    pub fresh: Option<f64>,
    pub series: Option<String>,
    pub replay_coverage: Coverage,
    pub fresh_coverage: Coverage,
}

fn valid_id(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

impl Entry {
    /// The start of the ID, enough to name the snapshot in a command.
    pub fn short(&self) -> &str {
        self.id.get(..8).unwrap_or(&self.id)
    }

    /// Whether the model, the provider, the benchmark, the kind and the date
    /// together hold every word. Both the recorded names and those that the
    /// clients show count.
    pub fn matches(&self, typed: &str) -> bool {
        let known = serde_json::from_value(self.provider.clone().into());
        let provider = known.map_or(self.provider.as_str(), |p| names::provider(p));
        let date = utc(self.time_ms);
        let kind = names::kind(&self.kind);
        let mut texts = vec![
            &*self.model,
            &self.provider,
            provider,
            &self.kind,
            kind,
            &date,
        ];
        if self.simulated {
            texts.push(names::simulation(&self.model));
        }
        texts.extend(self.benchmark.as_deref());
        typed
            .split_whitespace()
            .all(|word| texts.iter().any(|text| search::contains(text, word)))
    }

    /// Why this snapshot belongs to no series.
    pub fn alone(&self) -> Option<&'static str> {
        if self.series.is_some() {
            return None;
        }
        Some(match self.kind.as_str() {
            "Demo" => "It uses the first snapshot format.",
            "Baseline" | "Recheck" => "Some of its answers are missing or have no grade.",
            "Recovery" => "It was put together again after an interruption.",
            _ => "It holds the answers of an earlier run with other grades.",
        })
    }

    /// The complete snapshots of the same series up to this one.
    pub fn trend<'a>(&self, history: &'a [Self]) -> impl Iterator<Item = &'a Self> {
        // History orders ties by path, but the selected file can be a copy.
        // Only a run outside the history has no position of its own.
        let last = history.iter().position(|h| h.id == self.id);
        last.map_or(history, |i| &history[..=i])
            .iter()
            .filter(|h| h.series.is_some() && h.series == self.series && h.time_ms <= self.time_ms)
    }

    /// Left out of trends: some answers are missing, or the run was put
    /// together again after an interruption.
    pub fn partial(&self) -> bool {
        self.kind == "Recovery" || self.gaps()
    }

    /// Some planned answers are missing or have no grade.
    pub fn gaps(&self) -> bool {
        self.replay_coverage.partial() || self.fresh_coverage.partial()
    }

    fn sane(&self) -> bool {
        valid_id(&self.id)
            && self.series.as_deref().is_none_or(valid_id)
            && (!self.partial() || self.series.is_none())
            && [self.replay_coverage, self.fresh_coverage]
                .iter()
                .all(|c| c.format_only + c.unclear <= c.graded && c.graded <= c.total)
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
                benchmark: None,
                simulated: true,
                kind: "Demo".into(),
                replay: None,
                fresh: None,
                replay_coverage: Coverage::default(),
                fresh_coverage: Coverage::default(),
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
            benchmark: Some(match &run.plan.settings.pack {
                Some(pack) => pack.name.clone(),
                None => format!("{:?}", run.plan.settings.preset),
            }),
            simulated: run.simulated,
            kind: format!("{:?}", run.kind),
            replay: summary.track(Track::Replay).and_then(|g| g.mean),
            fresh: summary.track(Track::Fresh).and_then(|g| g.mean),
            replay_coverage: summary
                .track(Track::Replay)
                .map(|g| g.coverage())
                .unwrap_or_default(),
            fresh_coverage: summary
                .track(Track::Fresh)
                .map(|g| g.coverage())
                .unwrap_or_default(),
            series: if !summary.coverage().partial()
                && matches!(run.kind, Kind::Baseline | Kind::Recheck)
            {
                Some(digest(&(
                    &run.model.comparison_settings(),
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

/// The time that `7d` or `2026-12-01` stands for: an age before `now` of any
/// length, or a date or time as `utc` writes it.
pub fn since(text: &str, now: u64) -> Option<u64> {
    let text = text.trim();
    let units = [
        ('m', 60_000),
        ('h', 3_600_000),
        ('d', 86_400_000),
        ('w', 604_800_000),
        ('s', 1_000),
    ];
    for (unit, ms) in units {
        let number = text.strip_suffix(unit).and_then(|n| n.parse::<u64>().ok());
        if let Some(n) = number.filter(|n| *n > 0) {
            return Some(now.saturating_sub(n.saturating_mul(ms)));
        }
    }
    let format = &time::format_description::well_known::Rfc3339;
    let date = time::OffsetDateTime::parse(text, format)
        .or_else(|_| time::OffsetDateTime::parse(&format!("{text}T00:00:00Z"), format))
        .ok()?;
    (date.unix_timestamp_nanos() / 1_000_000).try_into().ok()
}

/// How long ago that was, in the words of the application. Nothing for a time
/// that has not come yet, as after a clock was set back.
pub fn ago(ms: u64, now: u64) -> Option<String> {
    let minutes = now.checked_sub(ms)? / 60_000;
    Some(match minutes {
        0 => "just now".into(),
        1..=59 => format!("{minutes} min ago"),
        60..=1439 => format!("{} h ago", minutes / 60),
        1440..=2879 => "1 day ago".into(),
        _ => format!("{} days ago", minutes / 1440),
    })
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

/// A name for a report exported at this moment. It sorts by time and is free
/// in `folder`. The time is UTC, written without the colons Windows refuses.
pub fn report_name(folder: &Path, ms: u64) -> Result<String, Error> {
    timed_name(folder, ms, "html")
}

/// The same for a file of another kind.
pub fn timed_name(folder: &Path, ms: u64, ending: &str) -> Result<String, Error> {
    let time = time::OffsetDateTime::from_unix_timestamp_nanos(i128::from(ms) * 1_000_000)
        .map_err(|_| Error::Options)?;
    let stem = format!(
        "modelshot-{:04}-{:02}-{:02}T{:02}-{:02}-{:02}.{:03}Z",
        time.year(),
        u8::from(time.month()),
        time.day(),
        time.hour(),
        time.minute(),
        time.second(),
        time.millisecond()
    );
    Ok(free_name(folder, &stem, ending))
}

/// This name, or the next one with a number that `folder` does not hold yet.
pub fn free_name(folder: &Path, stem: &str, ending: &str) -> String {
    first_name(stem, ending, |name| taken(&folder.join(name)))
}

/// A link without a target takes up its name as well.
pub(crate) fn taken(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
}

pub(crate) fn first_name(stem: &str, ending: &str, taken: impl Fn(&str) -> bool) -> String {
    let mut name = format!("{stem}.{ending}");
    let mut next = 2;
    while taken(&name) {
        name = format!("{stem}-{next}.{ending}");
        next += 1;
    }
    name
}

/// macOS puts `._NAME` beside each file that it copies to a drive of another
/// system. It holds no snapshot or benchmark.
fn beside(name: &std::ffi::OsStr) -> bool {
    name.as_encoded_bytes().starts_with(b"._")
}

impl Home {
    /// Entries are immutable. Reopen through load_pack to revalidate on every use.
    pub fn library(&self) -> Result<Vec<PathBuf>, Error> {
        let dir = self.0.join("benchmarks");
        if !dir.try_exists()? {
            return Ok(Vec::new());
        }
        if !dir.symlink_metadata()?.is_dir() {
            return Err(Error::Options);
        }
        let mut files = Vec::new();
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            if entry.file_type()?.is_file()
                && !beside(&entry.file_name())
                && entry
                    .path()
                    .extension()
                    .is_some_and(|s| s == "modelshot-pack")
            {
                files.push(entry.path());
            }
        }
        files.sort();
        Ok(files)
    }
    /// The digest in the name keeps edits under one version apart.
    pub(crate) fn pack_path(&self, name: &str, version: &str, digest: &str) -> PathBuf {
        self.0.join("benchmarks").join(format!(
            "pack-{name}-{version}-{}.modelshot-pack",
            &digest[..16]
        ))
    }
    pub fn add_pack(&self, pack: &modelshot_core::bench::Pack) -> Result<PathBuf, Error> {
        self.add_pack_with_backup(pack).map(|(path, _)| path)
    }

    /// Also tell the caller where a damaged copy was kept, if there was one.
    pub fn add_pack_with_backup(
        &self,
        pack: &modelshot_core::bench::Pack,
    ) -> Result<(PathBuf, Option<PathBuf>), Error> {
        let dir = self.0.join("benchmarks");
        private_dir(&dir)?;
        if !dir.symlink_metadata()?.is_dir() {
            return Err(Error::Options);
        }
        let path = self.pack_path(&pack.name, &pack.version, &pack.fingerprint()?);
        let mut backup = None;
        if path.try_exists()? {
            match crate::load_pack(&path) {
                Ok(kept) if kept == *pack => return Ok((path, None)),
                // Somebody changed it by hand. It is not ours to replace.
                Ok(_) => return Err(Error::Exists(path)),
                // It cannot be read, and here is the whole of it again.
                Err(_) => {
                    let stem = path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .ok_or(Error::Options)?;
                    let aside = dir.join(free_name(&dir, stem, "damaged"));
                    fs::rename(&path, &aside)?;
                    backup = Some(aside);
                }
            }
        }
        save_pack(&path, pack)?;
        Ok((path, backup))
    }
}

pub fn save_pack(path: &Path, pack: &modelshot_core::bench::Pack) -> Result<(), Error> {
    pack.validate()?;
    ensure_private(pack)?;
    crate::require_new(path)?;
    let bytes = serde_json::to_vec(pack)?;
    if bytes.len() > 4 * 1024 * 1024 {
        return Err(Error::Bench(modelshot_core::bench::Error::Pack(
            "pack exceeds 4 MiB",
        )));
    }
    write_new(path, &bytes).map_err(|e| unwritable(path, e))
}
