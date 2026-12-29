//! The marketplace: a public list of benchmarks that people share.
//!
//! It is plain data behind a fixed address. `index.json` describes every
//! listing and `listings/NAME@VERSION.json` holds one. Reading needs no
//! account, and nothing here is code. `account` has what does need one. Every
//! file is bounded, compared with the digest of the list and validated like any
//! other imported pack. Reading the list or a listing never starts a capture or
//! contacts a model.
use crate::{
    Error, ensure_private, load_pack, read_file, require_new,
    storage::{Home, lock, private_dir, replace, unwritable},
};
use modelshot_core::{
    bench::Pack,
    listing::{self, Community, Entry, Listing, MAX_LISTING, RECENT, SCHEMA, file_name, fold},
    study::{now_ms, read_bounded, write_new},
};
use reqwest::{StatusCode, Url, blocking::Client, redirect::Policy};
use serde::{Deserialize, Serialize, de::IgnoredAny};
use std::borrow::Cow;
use std::collections::{BTreeMap, HashSet};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The marketplace of this project, which has accounts. Installed copies
/// remember it, so it does not change. `MODELSHOT_MARKETPLACE` names another
/// address or folder.
pub const OFFICIAL: &str = "https://api.modelshot.dev/v1/";

const INDEX: &str = "index.json";
const LISTINGS: &str = "listings";
const MAX_INDEX: u64 = 8 * 1024 * 1024;
const MAX_ENTRIES: usize = 2000;
/// How long a saved list is shown before it is read again on its own.
const FRESH_MS: u64 = 24 * 60 * 60 * 1000;
/// The longest that one file can take, however slowly it arrives.
const PATIENCE: Duration = Duration::from_secs(120);
/// What systems leave in a folder that someone has looked at.
const LITTER: [&str; 3] = [".DS_Store", "Thumbs.db", "desktop.ini"];

fn rejected(detail: impl Into<String>) -> Error {
    listing::Rejected(detail.into()).into()
}

/// Whether a file is of another kind than the one with this field. That is a
/// better reason than the first place where it differs. A damaged file, which
/// starts like the right one, keeps that place. Only the first value counts,
/// because question sets are often one object per line.
fn unlike(bytes: &[u8], field: &str) -> bool {
    // Some editors of Windows put this mark before the text.
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    let mut first = serde_json::Deserializer::from_slice(bytes);
    match BTreeMap::<String, IgnoredAny>::deserialize(&mut first) {
        Ok(fields) => !fields.contains_key(field),
        Err(_) => !bytes.trim_ascii_start().starts_with(b"{"),
    }
}

/// The bytes of a listing without the mark that some editors put in front of
/// the text. It is no part of what an author published.
fn unmarked(mut bytes: Vec<u8>) -> Vec<u8> {
    if bytes.starts_with(b"\xef\xbb\xbf") {
        bytes.drain(..3);
    }
    bytes
}

/// The listing in a file together with the exact bytes that were checked.
pub fn open(path: &Path) -> Result<(Listing, Vec<u8>), Error> {
    let bytes = unmarked(read_file(path, MAX_LISTING)?);
    if unlike(&bytes, "pack") && listing::readable(&bytes).is_ok() {
        let detail = "Expected a prepared file. Make one from your benchmark with modelshot marketplace prepare";
        return Err(Error::Input(path.into(), detail.into()));
    }
    Ok((Listing::decode(&bytes)?, bytes))
}

/// The benchmark that an author wants to prepare.
pub fn unprepared(path: &Path) -> Result<Pack, Error> {
    load_pack(path).map_err(|e| match e {
        Error::Input(..)
            if read_file(path, MAX_LISTING).is_ok_and(|bytes| unlike(&bytes, "families")) =>
        {
            let detail = "Expected a benchmark file. Export one from the application, or download one with modelshot marketplace get NAME --out FILE";
            Error::Input(path.into(), detail.into())
        }
        e => e,
    })
}

/// The bytes that an author hands in, unless they give away a credential.
pub fn encode(listing: &Listing) -> Result<Vec<u8>, Error> {
    listing.validate()?;
    ensure_private(listing)?;
    if let Some(found) = listing.remarks().into_iter().find(|r| r.secret) {
        return Err(rejected(found.to_string()));
    }
    // One line without an end, so that Git never changes its line endings.
    let bytes = serde_json::to_vec(listing)?;
    if bytes.len() as u64 > MAX_LISTING {
        return Err(rejected("the file is larger than 4 MiB"));
    }
    Ok(bytes)
}

/// Write the file that an author hands in. It never replaces another one.
pub fn save(listing: &Listing, path: &Path) -> Result<(), Error> {
    let bytes = encode(listing)?;
    require_new(path)?;
    write_new(path, &bytes).map_err(|e| unwritable(path, e))
}

/// Where the library keeps this exact benchmark once it is there.
pub fn library_path(home: &Home, entry: &Entry) -> PathBuf {
    home.pack_path(&entry.name, &entry.version, &entry.digest)
}

/// Whether the library has a file for this exact benchmark. The file can
/// still be damaged.
pub fn owned(home: &Home, entry: &Entry) -> bool {
    library_path(home, entry).is_file()
}

/// What the marketplace of this project offered when its list was last read,
/// also while another one is in use.
pub fn public(home: &Home) -> Option<Catalog> {
    Source::parse(OFFICIAL).ok()?.cached(home)
}

/// The downloads of the last 30 days, ready to be drawn. The window and the
/// terminal draw the same picture.
#[derive(Clone, Copy, Debug)]
pub struct Recent<'a> {
    /// The oldest first. A benchmark that is younger has fewer.
    pub days: &'a [u64],
    until: time::Date,
}

impl<'a> Recent<'a> {
    /// Nothing where a marketplace only knows the total.
    pub fn of(community: &'a Community) -> Option<Self> {
        let (days, until) = community.recent()?;
        let mut parts = until.splitn(3, '-').map(|p| p.parse::<u16>().ok());
        let (year, month, day) = (parts.next()??, parts.next()??, parts.next()??);
        let month = time::Month::try_from(u8::try_from(month).ok()?).ok()?;
        let day = u8::try_from(day).ok()?;
        let until = time::Date::from_calendar_date(year.into(), month, day).ok()?;
        Some(Self { days, until })
    }

    /// How many of the 30 days passed before the benchmark was public.
    pub fn before(&self) -> usize {
        RECENT - self.days.len()
    }

    /// The date of one of the 30 days, also of one before it was public.
    pub fn date(&self, place: usize) -> String {
        let back = (RECENT - 1).saturating_sub(place) as i64;
        let day = self.until.saturating_sub(time::Duration::days(back));
        let month = u8::from(day.month());
        format!("{:04}-{month:02}-{:02}", day.year(), day.day())
    }

    /// The downloads of one of the 30 days, or None before it was public.
    pub fn on(&self, place: usize) -> Option<u64> {
        let place = place.checked_sub(self.before())?;
        self.days.get(place).copied()
    }

    pub fn peak(&self) -> u64 {
        self.days.iter().max().copied().unwrap_or(0)
    }

    /// How many downloads the highest bar of a chart stands for, when the
    /// chart stands alone.
    pub fn scale(&self) -> u64 {
        round(self.peak())
    }

    /// One scale for the charts of a whole list, so that they can be compared.
    /// The usual day of the most downloaded ones sets it. The first day of one
    /// can be far above that, and would flatten all others.
    pub fn common(all: &[Self]) -> u64 {
        let known = all.iter().filter(|r| r.days.len() >= 7);
        let mut usual: Vec<u64> = known
            .map(|recent| {
                let mut days = recent.days.to_vec();
                days.sort_unstable();
                days[days.len() / 2]
            })
            .collect();
        usual.sort_unstable();
        // Nor does one benchmark that is far more popular than ten others.
        let place = (usual.len().saturating_sub(1) * 9).div_ceil(10);
        round(match usual.get(place) {
            Some(usual) => usual.saturating_add(usual / 2),
            None => all.iter().map(Self::peak).max().unwrap_or(0),
        })
    }
}

/// The end of a scale: 20, 50, 100, 200 and so on. It never ends below 20.
/// Otherwise the first download would be a bar of full height.
fn round(value: u64) -> u64 {
    let mut unit = 10_u64;
    loop {
        for step in [2, 5, 10] {
            let end = unit.saturating_mul(step);
            if end >= value {
                return end;
            }
        }
        unit = unit.saturating_mul(10);
    }
}

/// What somebody looks for in the list. Every part has to match.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Filter {
    /// Words of the description.
    pub query: String,
    /// The code of a language.
    pub language: Option<String>,
    pub topics: Vec<String>,
}

impl Filter {
    pub fn keeps(&self, entry: &Entry) -> bool {
        self.language.as_ref().is_none_or(|l| *l == entry.language)
            && self.topics.iter().all(|t| entry.tags.contains(t))
            && entry.matches(&self.query)
    }
}

/// Languages or topics with how many benchmarks have each, common ones first.
pub fn tally<'a>(values: impl Iterator<Item = &'a String>) -> Vec<(&'a str, usize)> {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for value in values {
        *counts.entry(value).or_default() += 1;
    }
    let mut found: Vec<_> = counts.into_iter().collect();
    found.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    found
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

/// The last list as it arrived, so that a later version of Modelshot can read
/// more of it.
#[derive(Serialize, Deserialize)]
struct Saved<'a> {
    fetched_ms: u64,
    index: Cow<'a, str>,
}

/// The benchmarks on offer, and when the list was read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Catalog {
    pub entries: Vec<Entry>,
    /// Entries this version cannot show.
    pub skipped: usize,
    pub accounts: bool,
    pub fetched_ms: u64,
}

impl Catalog {
    fn decode(bytes: &[u8], fetched_ms: u64) -> Result<Self, Error> {
        listing::readable(bytes)
            .map_err(|_| Error::Marketplace("Its list needs a newer version of Modelshot."))?;
        let index: Index = serde_json::from_slice(bytes)
            .map_err(|_| Error::Marketplace("Its list is damaged. Try again later."))?;
        let total = index.entries.len();
        let mut entries: Vec<Entry> = Vec::new();
        let mut known = HashSet::new();
        for value in index.entries.into_iter().take(MAX_ENTRIES) {
            if let Ok(mut entry) = serde_json::from_value::<Entry>(value)
                && entry.sane()
                && known.insert((entry.series(), entry.version.to_lowercase()))
            {
                // Without accounts nobody has verified a publisher or a rating.
                entry.community.take_if(|_| !index.accounts);
                entries.push(entry);
            }
        }
        Ok(Self {
            skipped: total - entries.len(),
            accounts: index.accounts,
            entries,
            fetched_ms,
        })
    }

    /// The newest version of every benchmark, the latest additions first.
    pub fn latest(&self) -> Vec<&Entry> {
        let mut newest: BTreeMap<String, &Entry> = BTreeMap::new();
        for entry in &self.entries {
            newest
                .entry(entry.series())
                .and_modify(|kept| {
                    if (numbered(&entry.version), &entry.added)
                        > (numbered(&kept.version), &kept.added)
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

    /// The day when the first version of a benchmark became public. Only a
    /// marketplace with accounts says it, but every list has the versions.
    pub fn since<'a>(&'a self, entry: &'a Entry) -> &'a str {
        let told = entry.community.as_ref().and_then(|c| c.since.as_deref());
        let same = |e: &&Entry| e.name.eq_ignore_ascii_case(&entry.name);
        let listed = self.entries.iter().filter(same).map(|e| e.added.as_str());
        let earlier = listed.chain(told).min();
        earlier.map_or(&entry.added, |day| day.min(&entry.added))
    }

    /// The versions of a benchmark on offer, the newest first.
    pub fn versions(&self, name: &str) -> Vec<&str> {
        let mut found: Vec<_> = self
            .entries
            .iter()
            .filter(|e| e.name.eq_ignore_ascii_case(name))
            .map(|e| e.version.as_str())
            .collect();
        found.sort_by_cached_key(|v| std::cmp::Reverse(numbered(v)));
        found
    }
}

/// Whether a list read then is old by now, or from the future of a clock that
/// has been put right since.
pub fn stale(fetched_ms: u64) -> bool {
    now_ms().is_ok_and(|now| now.checked_sub(fetched_ms).is_none_or(|age| age > FRESH_MS))
}

/// A part of a version. The order of the variants puts 2.0-beta before 2.0,
/// and 2.0 before 2.0.1.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Piece {
    Text(String),
    End,
    Number(usize, String),
}

/// Order 10 after 9, 1.10 after 1.9 and v10 after v9.
pub(crate) fn numbered(version: &str) -> Vec<Piece> {
    let mut pieces = Vec::new();
    let mut rest = version;
    while let Some(first) = rest.chars().next() {
        let digits = first.is_ascii_digit();
        let end = rest
            .find(|c: char| c.is_ascii_digit() != digits || !c.is_ascii_alphanumeric())
            .unwrap_or(rest.len());
        let (piece, more) = rest.split_at(end.max(1));
        if digits {
            // A version can have 64 digits. Compare by significant length
            // and then digit by digit, so 01 and 1 still have the same rank.
            let number = piece.trim_start_matches('0');
            pieces.push(Piece::Number(number.len(), number.to_owned()));
        } else if first.is_ascii_alphabetic() {
            pieces.push(Piece::Text(piece.to_lowercase()));
        }
        rest = more;
    }
    pieces.push(Piece::End);
    pieces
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
        match std::env::var_os("MODELSHOT_MARKETPLACE") {
            None => Self::parse(OFFICIAL),
            Some(place) => match place.to_str().map(str::trim) {
                Some("") => Self::parse(OFFICIAL),
                Some(place) => Self::parse(place).map_err(|_| Error::MarketplaceVariable),
                // Only a folder can have a name that is not text.
                None => Ok(Self::Folder(std::path::absolute(place)?)),
            },
        }
    }

    pub fn parse(place: &str) -> Result<Self, Error> {
        if !place.contains("://") {
            // Only an empty name has no absolute path.
            let folder = std::path::absolute(place).map_err(|_| Error::MarketplaceSource)?;
            return Ok(Self::Folder(folder));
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

    /// The address or the path itself.
    pub fn name(&self) -> String {
        match self {
            Self::Web(url) => url.to_string(),
            Self::Folder(path) => path.display().to_string(),
        }
    }

    /// What a reader should know about where the list is.
    pub fn place(&self) -> String {
        match self {
            Self::Web(url) => url.host_str().unwrap_or("this address").into(),
            Self::Folder(_) => "a folder on this computer".into(),
        }
    }

    fn read(&self, path: &str, limit: u64) -> Result<Vec<u8>, Error> {
        let base = match self {
            Self::Folder(folder) => {
                let file = folder.join(path);
                if path == INDEX && !file.exists() {
                    let detail = "It holds no index.json, so it is not a marketplace. An address starts with https://";
                    return Err(Error::Input(folder.clone(), detail.into()));
                }
                return read_file(&file, limit);
            }
            Self::Web(url) => url,
        };
        let url = base.join(path).map_err(|_| Error::MarketplaceSource)?;
        let reply = client(&url)?.get(url).send().map_err(|e| {
            Error::Marketplace(if e.is_timeout() {
                "It took too long to answer. Try again."
            } else {
                "Check your internet connection and try again."
            })
        })?;
        match reply.status() {
            StatusCode::OK => {}
            // Without its list, the whole marketplace is missing.
            StatusCode::NOT_FOUND if path != INDEX => {
                return Err(Error::Marketplace(
                    "This benchmark is not published or was removed.",
                ));
            }
            StatusCode::TOO_MANY_REQUESTS => {
                return Err(Error::Marketplace(
                    "It received too many requests. Try again in a few minutes.",
                ));
            }
            _ => {
                return Err(Error::Marketplace(
                    "The marketplace returned an error. Try again later.",
                ));
            }
        }
        limited(reply, limit)
    }

    /// Read the list and keep a copy for the next time, also without network.
    pub fn list(&self, home: &Home) -> Result<Catalog, Error> {
        let bytes = self.read(INDEX, MAX_INDEX)?;
        let catalog = Catalog::decode(&bytes, now_ms()?)?;
        // The copy only saves a request. A full disk must not hide the list.
        let _ = self.keep(home, &bytes, catalog.fetched_ms);
        Ok(catalog)
    }

    /// The list, or else its last copy with the reason why it is not a new one.
    pub fn list_or_copy(&self, home: &Home) -> Result<(Catalog, Option<Error>), Error> {
        match self.list(home) {
            Ok(catalog) => Ok((catalog, None)),
            Err(e) => match self.cached(home) {
                Some(copy) => Ok((copy, Some(e))),
                None => Err(e),
            },
        }
    }

    /// Each place has its own copy, so that one never hides another.
    fn copy(&self, home: &Home) -> PathBuf {
        let place = listing::sha256(self.name().as_bytes());
        let file = format!("list-{}.json", &place[..16]);
        home.0.join("marketplace").join(file)
    }

    fn keep(&self, home: &Home, bytes: &[u8], fetched_ms: u64) -> Result<(), Error> {
        let index = String::from_utf8_lossy(bytes);
        let saved = serde_json::to_vec(&Saved { fetched_ms, index })?;
        let copy = self.copy(home);
        private_dir(copy.parent().ok_or(Error::Options)?)?;
        replace(&copy, &saved)
    }

    /// The copy of the last list from this same place.
    pub fn cached(&self, home: &Home) -> Option<Catalog> {
        // Quotes take twice their room inside a text.
        let bytes = read_bounded(&self.copy(home), 2 * MAX_INDEX + 1024).ok()?;
        let saved: Saved = serde_json::from_slice(&bytes).ok()?;
        Catalog::decode(saved.index.as_bytes(), saved.fetched_ms).ok()
    }

    /// Fetch one benchmark and check that it is the one the list describes.
    pub fn download(&self, entry: &Entry) -> Result<Listing, Error> {
        if !entry.sane() {
            return Err(rejected("its description is not valid"));
        }
        let path = format!("{LISTINGS}/{}", file_name(&entry.name, &entry.version));
        let bytes = unmarked(self.read(&path, MAX_LISTING)?);
        if listing::sha256(&bytes) != entry.sha256 {
            return Err(Error::Differs);
        }
        let listing = Listing::decode(&bytes)?;
        let mut described = listing.entry(&bytes, &entry.added)?;
        described.community.clone_from(&entry.community);
        // An older list does not say this.
        if entry.earlier_author.is_none() && entry.earlier_terms.is_none() {
            (described.earlier_author, described.earlier_terms) = (None, None);
        }
        if described != *entry {
            return Err(rejected("its content differs from its description"));
        }
        Ok(listing)
    }
}

/// A connection that says nothing about the person or the program. Redirects
/// are refused, because they could lead anywhere.
pub(crate) fn client(url: &Url) -> Result<Client, Error> {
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
    builder.build().map_err(|_| Error::Transport)
}

pub(crate) fn limited(reply: impl Read, limit: u64) -> Result<Vec<u8>, Error> {
    body(reply, limit, Instant::now() + PATIENCE)
}

/// The body of an answer, unless it is too long or takes too much time. The
/// timeout of the client starts again with every piece.
fn body(mut reply: impl Read, limit: u64, expiry: Instant) -> Result<Vec<u8>, Error> {
    let mut bytes = Vec::new();
    let mut piece = [0; 16 * 1024];
    loop {
        let read = reply
            .read(&mut piece)
            .map_err(|_| Error::Marketplace("The connection was interrupted. Try again."))?;
        if read == 0 {
            return Ok(bytes);
        }
        bytes.extend_from_slice(&piece[..read]);
        if bytes.len() as u64 > limit {
            return Err(rejected("the file is larger than expected"));
        }
        if Instant::now() > expiry {
            return Err(Error::Marketplace("It took too long to answer. Try again."));
        }
    }
}

/// Why a listing cannot stand beside the others: its name, its title or its
/// questions belong to one of them.
fn conflict<'a>(
    listing: &Listing,
    others: impl Iterator<Item = &'a Listing>,
) -> Result<Option<String>, Error> {
    let author = |l: &Listing| l.pack.manifest.as_ref().map(|m| m.author.clone());
    let content = listing.content()?;
    for other in others {
        let known = format!("{} {}", other.pack.name, other.pack.version);
        if !other.pack.name.eq_ignore_ascii_case(&listing.pack.name) {
            if other.content()? == content {
                return Ok(Some(format!("it has the same questions as {known}")));
            }
            if fold(&other.title) == fold(&listing.title) {
                return Ok(Some(format!("{known} already has this title")));
            }
        } else if other
            .pack
            .version
            .eq_ignore_ascii_case(&listing.pack.version)
        {
            return Ok(Some(format!(
                "{known} is already published and never changes, so this needs a new version"
            )));
        } else if author(other) != author(listing) {
            return Ok(Some(format!(
                "the name {} belongs to {}",
                other.pack.name,
                author(other).unwrap_or_default()
            )));
        }
    }
    Ok(None)
}

/// The folder behind the public address, for whoever looks after it.
pub struct Shelf<'a>(pub &'a Path);

impl Shelf<'_> {
    /// Refuse a folder that does not exist, which is named and never made, and
    /// the folder listings of a marketplace, which looks like a marketplace
    /// that is still empty.
    fn outside(&self) -> Result<(), Error> {
        if !self.0.is_dir() {
            let detail = "Create this folder first, or choose another one";
            return Err(Error::Input(self.0.into(), detail.into()));
        }
        let real = self.0.canonicalize().unwrap_or_default();
        if real.ends_with(LISTINGS) && real.with_file_name(INDEX).is_file() {
            let detail =
                "It is the folder with the files of a marketplace. Use the folder above this one";
            return Err(Error::Input(self.0.into(), detail.into()));
        }
        Ok(())
    }

    /// The folder with the files, before anything is read or written.
    fn folder(&self) -> Result<PathBuf, Error> {
        self.outside()?;
        let folder = self.0.join(LISTINGS);
        if folder.is_dir() {
            return Ok(folder);
        }
        let detail = "It holds no folder with the name listings, so it is not a marketplace. Accepting a first benchmark creates it";
        Err(Error::Input(self.0.into(), detail.into()))
    }

    /// Every listing, verified, in the order of the list.
    pub fn listings(&self) -> Result<Vec<(Listing, Vec<u8>)>, Error> {
        let folder = self.folder()?;
        let mut paths = std::fs::read_dir(&folder)
            .map_err(|e| Error::Input(folder.clone(), e.to_string()))?
            .map(|entry| entry.map(|e| e.path()))
            .collect::<Result<Vec<_>, _>>()?;
        paths.sort();
        let mut found: Vec<(Listing, Vec<u8>)> = Vec::new();
        let mut names: Vec<String> = Vec::new();
        for path in paths {
            let name = path.file_name().and_then(|n| n.to_str());
            if name.is_some_and(|n| LITTER.contains(&n)) {
                continue;
            }
            let fail = |detail: String| Error::Input(path.clone(), detail);
            if !path.symlink_metadata()?.is_file() {
                return Err(fail(
                    "Move it to another place, because the folder listings holds only the files of benchmarks"
                        .into(),
                ));
            }
            let bytes = unmarked(read_file(&path, MAX_LISTING)?);
            // A damaged listing still has the name of one, and is worth repairing.
            let named = name.is_some_and(|n| n.contains('@') && n.ends_with(".json"));
            let listing = Listing::decode(&bytes).map_err(|e| {
                fail(if named {
                    e.to_string()
                } else {
                    "Remove this file, it does not belong here".into()
                })
            })?;
            let name = listing.file_name();
            if path.file_name().and_then(|n| n.to_str()) != Some(&name) {
                return Err(fail(format!("Rename it to {name}")));
            }
            // The same name in other capitals is one file on some systems.
            if names.iter().any(|n| n.eq_ignore_ascii_case(&name)) {
                return Err(fail("Another file has this name and version".into()));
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
        let damaged = |_| {
            Error::Input(
                path.clone(),
                "Restore an earlier copy of it, which keeps the dates, or delete it".into(),
            )
        };
        Ok(Catalog::decode(&bytes, 0).map_err(damaged)?.entries)
    }

    /// The list that these files should have. A listing keeps its first date.
    fn index(&self, today: &str) -> Result<(Vec<Entry>, Vec<u8>), Error> {
        let previous = self.previous()?;
        let listings = self.listings()?;
        let mut entries = Vec::new();
        for (i, (listing, bytes)) in listings.iter().enumerate() {
            let mut entry = listing.entry(bytes, today)?;
            let name = format!("{} {}", entry.name, entry.version);
            if let Some(old) = previous
                .iter()
                .find(|e| e.name == entry.name && e.version == entry.version)
            {
                if old.sha256 != entry.sha256 {
                    return Err(rejected(format!(
                        "{name} has changed and a published version never does. Give it a new version. If nobody can have it yet, delete its entry in {INDEX}"
                    )));
                }
                entry.added.clone_from(&old.added);
            }
            if let Some(conflict) = conflict(listing, listings[..i].iter().map(|(l, _)| l))? {
                return Err(rejected(format!("{name}: {conflict}")));
            }
            if !entry.sane() {
                return Err(rejected(format!("{name} cannot be listed")));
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
            return Err(rejected("the list would be larger than 8 MiB"));
        }
        Ok((entries, bytes))
    }

    /// One change at a time. The system releases the lock with the file.
    fn lock(&self) -> Result<std::fs::File, Error> {
        lock(&self.0.join(".lock"))
    }

    /// Write the list again from the files. True when it changed.
    pub fn rebuild(&self, today: &str) -> Result<(Vec<Entry>, bool), Error> {
        // A wrong folder stays as it is, without a lock.
        self.folder()?;
        let _lock = self.lock()?;
        self.write(today)
    }

    fn write(&self, today: &str) -> Result<(Vec<Entry>, bool), Error> {
        let (entries, bytes) = self.index(today)?;
        let path = self.0.join(INDEX);
        if path.try_exists()? && self.same(&bytes)? {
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

    /// Whether the list has these lines, however Git has ended them.
    fn same(&self, bytes: &[u8]) -> Result<bool, Error> {
        let kept = read_file(&self.0.join(INDEX), MAX_INDEX)?;
        Ok(kept.iter().filter(|b| **b != b'\r').eq(bytes))
    }

    /// Verify every file and that the list matches them.
    pub fn check(&self) -> Result<Vec<Entry>, Error> {
        let (entries, bytes) = self.index("0000-00-00")?;
        if !self.same(&bytes)? {
            return Err(rejected(
                "index.json does not match the listings. Rebuild it with modelshot marketplace index",
            ));
        }
        Ok(entries)
    }

    /// Put a listing on the shelf. A published version is final.
    pub fn accept(&self, file: &Path, today: &str) -> Result<Entry, Error> {
        let (listing, bytes) = open(file)?;
        if let Some(remark) = listing.remarks().into_iter().find(|r| r.secret) {
            return Err(rejected(remark.to_string()));
        }
        self.outside()?;
        let folder = self.0.join(LISTINGS);
        let _lock = self.lock()?;
        if !folder.try_exists()? {
            std::fs::create_dir(&folder)?;
        }
        let kept = self.listings()?;
        if let Some(conflict) = conflict(&listing, kept.iter().map(|(l, _)| l))? {
            return Err(rejected(conflict));
        }
        let path = folder.join(listing.file_name());
        require_new(&path)?;
        write_new(&path, &bytes).map_err(|e| unwritable(&path, e))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644))?;
        }
        match self.write(today) {
            Ok(_) => Ok(listing.entry(&bytes, today)?),
            Err(e) => {
                let _ = std::fs::remove_file(path);
                Err(e)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One byte at a time, for ever.
    struct Drip;

    impl Read for Drip {
        fn read(&mut self, into: &mut [u8]) -> std::io::Result<usize> {
            into[0] = b' ';
            Ok(1)
        }
    }

    #[test]
    fn an_answer_ends_in_time_and_in_size() {
        let late = body(Drip, u64::MAX, Instant::now() + Duration::from_millis(20));
        assert!(late.unwrap_err().to_string().contains("too long"));
        let later = Instant::now() + Duration::from_secs(60);
        assert!(body(Drip, 1000, later).is_err());
        assert_eq!(body(&b"1234"[..], 4, later).unwrap(), b"1234");
    }

    fn community(until: &str, days: &[u64]) -> Community {
        serde_json::from_value(serde_json::json!({
            "publisher": "ada", "downloads": 9, "ratings": 0, "stars": 0,
            "since": "2026-12-01", "until": until, "days": days,
        }))
        .unwrap()
    }

    #[test]
    fn a_day_before_the_benchmark_is_not_a_day_without_downloads() {
        let young = community("2027-01-02", &[4, 0, 1]);
        let recent = Recent::of(&young).unwrap();
        assert_eq!(recent.before(), 27);
        assert_eq!(
            [26, 27, 28, 29].map(|i| recent.on(i)),
            [None, Some(4), Some(0), Some(1)]
        );
        assert_eq!(recent.date(0), "2026-12-04");
        assert_eq!(recent.date(27), "2026-12-31");
        assert_eq!(recent.date(29), "2027-01-02");

        // More than 30 days are more than the chart shows.
        let days: Vec<u64> = (0..40).collect();
        let old = community("2027-03-01", &days);
        let recent = Recent::of(&old).unwrap();
        assert_eq!(
            (recent.before(), recent.on(0), recent.on(29)),
            (0, Some(10), Some(39))
        );
        assert_eq!(old.lately(), Some((10..40).sum()));

        // Without the days there is nothing to draw.
        assert!(Recent::of(&community("2027-01-02", &[])).is_none());
        assert!(Recent::of(&community("2027-02-30", &[1])).is_none());
    }

    #[test]
    fn a_scale_never_makes_a_few_downloads_look_like_many() {
        assert_eq!(
            [0, 1, 20, 21, 50, 51, 170, 999].map(round),
            [20, 20, 20, 50, 50, 100, 200, 1000]
        );
        assert!(round(u64::MAX) >= u64::MAX / 2);

        let scale = |all: &[Vec<u64>]| {
            let all: Vec<_> = all
                .iter()
                .map(|days| community("2027-01-30", days))
                .collect();
            let all: Vec<_> = all.iter().filter_map(Recent::of).collect();
            Recent::common(&all)
        };
        // On the first day the highest one sets it.
        assert_eq!(scale(&[vec![5], vec![1]]), 20);
        assert_eq!(scale(&[vec![64], vec![1]]), 100);
        // Later it is a usual day, so neither one first day nor one benchmark
        // that is far above ten others flattens the rest.
        let mut all = vec![vec![10; 30]; 10];
        all.push([vec![5000], vec![12; 9]].concat());
        assert_eq!(scale(&all), 20);
        all.push(vec![900; 30]);
        assert_eq!(scale(&all), 20);
        // In a short list the usual day of the highest one counts.
        assert_eq!(scale(&[vec![45; 30], vec![9; 30]]), 100);
        let mut few = vec![vec![9; 30]; 7];
        few.push(vec![45; 30]);
        assert_eq!(scale(&few), 100);
    }
}
