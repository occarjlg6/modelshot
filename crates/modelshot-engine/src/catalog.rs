//! The marketplace: a public list of benchmarks that people share.
//!
//! It is plain data behind a fixed address. `index.json` describes every
//! listing and `listings/NAME@VERSION.json` holds one. There is no account,
//! no upload from here and no code. Every file is bounded, compared with the
//! digest of the list and validated like any other imported pack. Reading the
//! list or a listing never starts a capture or contacts a model.
use crate::{
    Error, ensure_private, read_file, require_new,
    storage::{Home, private_dir},
};
use modelshot_core::{
    listing::{self, Entry, Listing, MAX_LISTING, SCHEMA, file_name, fold},
    study::{now_ms, read_bounded, write_new},
};
use reqwest::{StatusCode, Url, blocking::Client, redirect::Policy};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The public list. `MODELSHOT_MARKETPLACE` names another address or folder.
pub const OFFICIAL: &str = "https://raw.githubusercontent.com/occarjlg6/modelshot/main/catalog/";
const PROJECT: &str = "https://github.com/occarjlg6/modelshot/issues/new";

const INDEX: &str = "index.json";
const LISTINGS: &str = "listings";
const MAX_INDEX: u64 = 2 * 1024 * 1024;
const MAX_ENTRIES: usize = 2000;
/// How long a saved list is shown before it is read again on its own.
const FRESH_MS: u64 = 24 * 60 * 60 * 1000;

fn rejected(detail: impl Into<String>) -> Error {
    listing::Rejected(detail.into()).into()
}

/// The listing in a file together with the exact bytes that were checked.
pub fn open(path: &Path) -> Result<(Listing, Vec<u8>), Error> {
    let bytes = read_file(path, MAX_LISTING)?;
    Ok((Listing::decode(&bytes)?, bytes))
}

/// The bytes that an author hands in, unless they give away a credential.
pub fn encode(listing: &Listing) -> Result<Vec<u8>, Error> {
    listing.validate()?;
    ensure_private(listing)?;
    if let Some(found) = listing.remarks().into_iter().find(|r| r.secret) {
        return Err(rejected(found.to_string()));
    }
    let mut bytes = serde_json::to_vec(listing)?;
    bytes.push(b'\n');
    if bytes.len() as u64 > MAX_LISTING {
        return Err(rejected("the file is larger than 4 MiB"));
    }
    Ok(bytes)
}

/// Write the file that an author hands in. It never replaces another one.
pub fn save(listing: &Listing, path: &Path) -> Result<(), Error> {
    let bytes = encode(listing)?;
    require_new(path)?;
    write_new(path, &bytes)?;
    Ok(())
}

/// Where a reader can report a benchmark. Opening it sends nothing.
pub fn report_url(entry: &Entry) -> String {
    let title = format!("Report: {} ({} {})", entry.title, entry.name, entry.version);
    let fields = [("template", "benchmark_report.yml"), ("title", &title)];
    Url::parse_with_params(PROJECT, fields).map_or_else(|_| PROJECT.into(), Into::into)
}

/// Where the library keeps this exact benchmark once it is there.
pub fn library_path(home: &Home, entry: &Entry) -> PathBuf {
    home.pack_path(&entry.name, &entry.version, &entry.digest)
}

#[derive(Serialize, Deserialize)]
struct Index {
    schema: u8,
    /// People can sign in here to publish and to rate.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    accounts: bool,
    /// Checked one by one, so that an entry from a newer version of the
    /// marketplace never hides the others.
    entries: Vec<serde_json::Value>,
}

/// The benchmarks on offer, and when the list was read.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Catalog {
    pub entries: Vec<Entry>,
    /// Entries this version cannot show.
    pub skipped: usize,
    pub accounts: bool,
    pub fetched_ms: u64,
    source: String,
}

impl Catalog {
    fn decode(bytes: &[u8], source: String) -> Result<Self, Error> {
        let index: Index = serde_json::from_slice(bytes)
            .map_err(|_| rejected("the list of benchmarks is damaged"))?;
        if index.schema != SCHEMA {
            return Err(rejected("the list needs a newer version of Modelshot"));
        }
        let total = index.entries.len();
        let mut entries: Vec<Entry> = Vec::new();
        for value in index.entries.into_iter().take(MAX_ENTRIES) {
            if let Ok(entry) = serde_json::from_value::<Entry>(value)
                && entry.sane()
                && !entries.iter().any(|e| {
                    e.series() == entry.series() && e.version.eq_ignore_ascii_case(&entry.version)
                })
            {
                entries.push(entry);
            }
        }
        Ok(Self {
            skipped: total - entries.len(),
            accounts: index.accounts,
            entries,
            fetched_ms: now_ms()?,
            source,
        })
    }

    /// The newest version of every benchmark, the latest additions first.
    pub fn latest(&self) -> Vec<&Entry> {
        let mut newest: BTreeMap<String, &Entry> = BTreeMap::new();
        for entry in &self.entries {
            newest
                .entry(entry.series())
                .and_modify(|kept| {
                    if (&entry.added, numbered(&entry.version))
                        > (&kept.added, numbered(&kept.version))
                    {
                        *kept = entry;
                    }
                })
                .or_insert(entry);
        }
        let mut found: Vec<_> = newest.into_values().collect();
        found.sort_by_cached_key(|e| (std::cmp::Reverse(e.added.clone()), fold(&e.title)));
        found
    }

    pub fn find(&self, name: &str, version: Option<&str>) -> Option<&Entry> {
        match version {
            None => self
                .latest()
                .into_iter()
                .find(|e| e.name.eq_ignore_ascii_case(name)),
            Some(version) => self
                .entries
                .iter()
                .find(|e| e.name.eq_ignore_ascii_case(name) && e.version == version),
        }
    }

    pub fn stale(&self) -> bool {
        now_ms().is_ok_and(|now| now.saturating_sub(self.fetched_ms) > FRESH_MS)
    }
}

/// Order "10" after "9" and "1.10" after "1.9".
fn numbered(version: &str) -> Vec<(u64, String)> {
    version
        .split(['.', '-', '_'])
        .map(|part| (part.parse().unwrap_or_default(), part.to_owned()))
        .collect()
}

/// Where the list comes from. Addresses use HTTPS, except on this computer.
#[derive(Clone, Debug)]
pub enum Source {
    Web(Url),
    Folder(PathBuf),
}

impl Source {
    /// The public marketplace, or the one named by `MODELSHOT_MARKETPLACE`.
    pub fn discover() -> Result<Self, Error> {
        match std::env::var("MODELSHOT_MARKETPLACE") {
            Ok(place) if !place.trim().is_empty() => Self::parse(place.trim()),
            _ => Self::parse(OFFICIAL),
        }
    }

    pub fn parse(place: &str) -> Result<Self, Error> {
        if !place.contains("://") {
            return Ok(Self::Folder(place.into()));
        }
        let mut url = Url::parse(place).map_err(|_| Error::MarketplaceSource)?;
        let here = matches!(url.host_str(), Some("127.0.0.1" | "localhost" | "[::1]"));
        if !(url.scheme() == "https" || url.scheme() == "http" && here)
            || !url.username().is_empty()
            || url.password().is_some()
            || url.query().is_some()
            || url.fragment().is_some()
        {
            return Err(Error::MarketplaceSource);
        }
        if !url.path().ends_with('/') {
            url.set_path(&format!("{}/", url.path()));
        }
        Ok(Self::Web(url))
    }

    fn name(&self) -> String {
        match self {
            Self::Web(url) => url.to_string(),
            Self::Folder(path) => path.display().to_string(),
        }
    }

    /// What a reader should know about where the list is.
    pub fn place(&self) -> String {
        match self {
            Self::Web(url) if url.as_str() == OFFICIAL => "GitHub".into(),
            Self::Web(url) => url.host_str().unwrap_or("this address").into(),
            Self::Folder(_) => "a folder on this computer".into(),
        }
    }

    fn read(&self, path: &str, limit: u64) -> Result<Vec<u8>, Error> {
        let base = match self {
            Self::Folder(folder) => {
                return read_file(&folder.join(path), limit);
            }
            Self::Web(url) => url,
        };
        let url = base.join(path).map_err(|_| Error::MarketplaceSource)?;
        let local = url.scheme() == "http";
        let mut builder = Client::builder()
            .redirect(Policy::none())
            .retry(reqwest::retry::never())
            .https_only(!local)
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(60));
        if local {
            builder = builder.no_proxy();
        }
        let client = builder.build().map_err(|_| Error::Transport)?;
        let reply = client.get(url).send().map_err(|e| {
            Error::Marketplace(if e.is_timeout() {
                "It took too long to answer. Try again."
            } else {
                "Check your internet connection and try again."
            })
        })?;
        match reply.status() {
            StatusCode::OK => {}
            StatusCode::NOT_FOUND => {
                return Err(Error::Marketplace(
                    "Nothing is published at its address yet, or this benchmark was removed.",
                ));
            }
            StatusCode::TOO_MANY_REQUESTS => {
                return Err(Error::Marketplace(
                    "It received too many requests. Try again in a few minutes.",
                ));
            }
            _ => return Err(Error::Marketplace("It answered with an error. Try later.")),
        }
        let mut bytes = Vec::new();
        reply
            .take(limit + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| Error::Marketplace("The connection was interrupted. Try again."))?;
        if bytes.len() as u64 > limit {
            return Err(rejected("the file is larger than expected"));
        }
        Ok(bytes)
    }

    /// Read the list and keep a copy for the next time, also without network.
    pub fn list(&self, home: &Home) -> Result<Catalog, Error> {
        let catalog = Catalog::decode(&self.read(INDEX, MAX_INDEX)?, self.name())?;
        // The copy only saves a request. A full disk must not hide the list.
        let _ = keep(home, &catalog);
        Ok(catalog)
    }

    /// The copy of the last list from this same place.
    pub fn cached(&self, home: &Home) -> Option<Catalog> {
        let bytes = read_bounded(&cache(home), 2 * MAX_INDEX).ok()?;
        let catalog: Catalog = serde_json::from_slice(&bytes).ok()?;
        (catalog.source == self.name() && catalog.entries.iter().all(Entry::sane))
            .then_some(catalog)
    }

    /// Fetch one benchmark and check that it is the one the list describes.
    pub fn download(&self, entry: &Entry) -> Result<Listing, Error> {
        if !entry.sane() {
            return Err(rejected("its description is not valid"));
        }
        let path = format!("{LISTINGS}/{}", file_name(&entry.name, &entry.version));
        let bytes = self.read(&path, MAX_LISTING)?;
        if listing::sha256(&bytes) != entry.sha256 {
            return Err(rejected(
                "it differs from the one in the list. Refresh the list and try again",
            ));
        }
        let listing = Listing::decode(&bytes)?;
        let mut described = listing.entry(&bytes, &entry.added)?;
        described.community.clone_from(&entry.community);
        if described != *entry {
            return Err(rejected("its content differs from its description"));
        }
        Ok(listing)
    }
}

fn cache(home: &Home) -> PathBuf {
    home.0.join("marketplace").join(INDEX)
}

fn keep(home: &Home, catalog: &Catalog) -> Result<(), Error> {
    replace(&cache(home), &serde_json::to_vec(catalog)?)
}

/// Swap a derived file in one step. Never used for evidence.
fn replace(path: &Path, bytes: &[u8]) -> Result<(), Error> {
    let folder = path.parent().ok_or(Error::Options)?;
    private_dir(folder)?;
    let temporary = folder.join(format!("{}-{}.tmp", std::process::id(), now_ms()?));
    write_new(&temporary, bytes)?;
    if let Err(e) = std::fs::rename(&temporary, path) {
        let _ = std::fs::remove_file(temporary);
        return Err(e.into());
    }
    Ok(())
}

/// The folder behind the public address, for whoever looks after it.
pub struct Shelf<'a>(pub &'a Path);

impl Shelf<'_> {
    /// Every listing, verified, in the order of the list.
    pub fn listings(&self) -> Result<Vec<(Listing, Vec<u8>)>, Error> {
        let folder = self.0.join(LISTINGS);
        let mut paths = std::fs::read_dir(&folder)
            .map_err(|e| Error::Input(folder.clone(), e.to_string()))?
            .map(|entry| entry.map(|e| e.path()))
            .collect::<Result<Vec<_>, _>>()?;
        paths.sort();
        let mut found: Vec<(Listing, Vec<u8>)> = Vec::new();
        let mut names: Vec<String> = Vec::new();
        for path in paths {
            let fail = |detail: String| Error::Input(path.clone(), detail);
            if !path.symlink_metadata()?.is_file() {
                return Err(fail("expected only regular files".into()));
            }
            let bytes = read_file(&path, MAX_LISTING)?;
            let listing = Listing::decode(&bytes).map_err(|e| fail(e.to_string()))?;
            let name = listing.file_name();
            if path.file_name().and_then(|n| n.to_str()) != Some(&name) {
                return Err(fail(format!("rename it to {name}")));
            }
            // The same name in other capitals is one file on some systems.
            if names.iter().any(|n| n.eq_ignore_ascii_case(&name)) {
                return Err(fail("another listing has this name and version".into()));
            }
            if let Some(remark) = listing.remarks().into_iter().find(|r| r.secret) {
                return Err(fail(remark.to_string()));
            }
            names.push(name);
            found.push((listing, bytes));
        }
        if found.len() > MAX_ENTRIES {
            return Err(rejected("too many listings for one list"));
        }
        Ok(found)
    }

    fn previous(&self) -> Result<Vec<Entry>, Error> {
        let path = self.0.join(INDEX);
        if !path.try_exists()? {
            return Ok(Vec::new());
        }
        let bytes = read_file(&path, MAX_INDEX)?;
        Ok(Catalog::decode(&bytes, String::new())?.entries)
    }

    /// The list that these files should have. A listing keeps its first date.
    fn index(&self, today: &str) -> Result<(Vec<Entry>, Vec<u8>), Error> {
        let previous = self.previous()?;
        let mut entries = Vec::new();
        for (listing, bytes) in self.listings()? {
            let mut entry = listing.entry(&bytes, today)?;
            if let Some(old) = previous
                .iter()
                .find(|e| e.name == entry.name && e.version == entry.version)
            {
                entry.added.clone_from(&old.added);
            }
            if !entry.sane() {
                return Err(rejected(format!("{} cannot be listed", entry.name)));
            }
            entries.push(entry);
        }
        let index = Index {
            schema: SCHEMA,
            accounts: false,
            entries: entries
                .iter()
                .map(serde_json::to_value)
                .collect::<Result<_, _>>()?,
        };
        let mut bytes = serde_json::to_vec_pretty(&index)?;
        bytes.push(b'\n');
        if bytes.len() as u64 > MAX_INDEX {
            return Err(rejected("the list would be larger than 2 MiB"));
        }
        Ok((entries, bytes))
    }

    /// Write the list again from the files. True when it changed.
    pub fn rebuild(&self, today: &str) -> Result<(Vec<Entry>, bool), Error> {
        let (entries, bytes) = self.index(today)?;
        let path = self.0.join(INDEX);
        if path.try_exists()? && read_file(&path, MAX_INDEX)? == bytes {
            return Ok((entries, false));
        }
        replace(&path, &bytes)?;
        #[cfg(unix)]
        {
            // The list is public. Everything else this crate writes is not.
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644))?;
        }
        Ok((entries, true))
    }

    /// Verify every file and that the list matches them.
    pub fn check(&self) -> Result<Vec<Entry>, Error> {
        let (entries, bytes) = self.index("0000-00-00")?;
        if read_file(&self.0.join(INDEX), MAX_INDEX)? != bytes {
            return Err(rejected(
                "index.json does not match the listings. Rebuild it with modelshot marketplace index",
            ));
        }
        Ok(entries)
    }

    /// Why this name, title or content cannot be published here.
    fn conflict(&self, listing: &Listing) -> Result<Option<String>, Error> {
        let author = listing.pack.manifest.as_ref().map(|m| m.author.as_str());
        let digest = listing.pack.fingerprint()?;
        let conflict = |entry: Entry| {
            let known = format!("{} {}", entry.name, entry.version);
            if !entry.name.eq_ignore_ascii_case(&listing.pack.name) {
                (entry.digest == digest || entry.title == listing.title)
                    .then(|| format!("it has the title or the content of {known}"))
            } else if entry.version.eq_ignore_ascii_case(&listing.pack.version) {
                Some(format!(
                    "{known} is already published and never changes, so this needs a new version"
                ))
            } else {
                (Some(entry.author.as_str()) != author)
                    .then(|| format!("the name {} belongs to {}", entry.name, entry.author))
            }
        };
        Ok(self.previous()?.into_iter().find_map(conflict))
    }

    /// Put a listing on the shelf. A published version is final.
    pub fn accept(&self, file: &Path, today: &str) -> Result<Entry, Error> {
        let (listing, bytes) = open(file)?;
        if let Some(remark) = listing.remarks().into_iter().find(|r| r.secret) {
            return Err(rejected(remark.to_string()));
        }
        if let Some(conflict) = self.conflict(&listing)? {
            return Err(rejected(conflict));
        }
        let path = self.0.join(LISTINGS).join(listing.file_name());
        require_new(&path)?;
        write_new(&path, &bytes)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644))?;
        }
        match self.rebuild(today) {
            Ok(_) => Ok(listing.entry(&bytes, today)?),
            Err(e) => {
                let _ = std::fs::remove_file(path);
                Err(e)
            }
        }
    }
}
