//! An account in a marketplace that has them: signing in, publishing, rating,
//! reporting and moderating.
//!
//! The server only answers what someone asks for here. Its texts are shown to
//! people, so they are cleaned first, and every benchmark in them is checked
//! like one of the public list. The key of a session is kept in a private file
//! and travels only to the address that gave it.
use crate::{
    Error,
    catalog::{Source, client, encode, limited},
    storage::{Home, private_dir, replace},
};
use modelshot_core::{
    listing::{self, Entry, Listing, file_name, unseen},
    study::read_bounded,
};
use reqwest::{Method, StatusCode, Url};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// Where people enter the code. It is never taken from an answer, which could
/// send them to another page.
pub const DEVICE_PAGE: &str = "https://github.com/login/device";
const MAX_ANSWER: u64 = 8 * 1024 * 1024;

/// The most rows of one kind that an answer can have.
const MAX_ROWS: usize = 1000;
/// How many ratings of a benchmark a marketplace sends.
const MOST_RATINGS: usize = 50;

/// Why something was refused, in words that have been cleaned. The code never
/// changes, and with the parts it is enough to say it in another language.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub code: String,
    pub text: String,
    pub parts: BTreeMap<String, String>,
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text)
    }
}

/// A marketplace with accounts.
#[derive(Clone, Debug)]
pub struct Service(Url);

/// A sign-in that waits for its code to be entered on GitHub.
#[derive(Clone, Deserialize)]
pub struct Login {
    code: String,
    pub user_code: String,
    interval: u64,
    expires_in: u64,
}

/// Someone who has signed in. Its `Debug` never shows the key.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Session {
    pub login: String,
    token: String,
}

impl std::fmt::Debug for Session {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Session({})", self.login)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Waiting,
    Public,
    Hidden,
    Withdrawn,
}

/// One version that the account has published.
#[derive(Clone, Debug, Deserialize)]
pub struct Mine {
    pub name: String,
    pub version: String,
    pub title: String,
    pub state: State,
    /// Why a moderator has hidden it.
    pub note: String,
    /// The terms that were accepted with it.
    #[serde(default)]
    pub terms: String,
}

/// The rating that the account gave to a benchmark.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Given {
    pub name: String,
    pub stars: u8,
    pub text: String,
    /// A moderator has hidden it, and why.
    pub hidden: bool,
    pub note: String,
}

/// A report that the account has sent.
#[derive(Clone, Debug, Deserialize)]
pub struct Sent {
    pub id: u64,
    pub name: String,
    pub version: String,
    pub reason: String,
    pub detail: String,
    /// When a moderator closed it.
    pub closed_ms: Option<u64>,
}

/// Everything that the marketplace keeps about the account.
#[derive(Clone, Debug, Deserialize)]
pub struct Profile {
    /// The number of the account on GitHub, which never changes.
    pub id: u64,
    pub login: String,
    /// When it was created on GitHub.
    pub since: String,
    pub trusted: bool,
    pub banned: bool,
    pub moderator: bool,
    /// The version of the terms that a publication accepts.
    pub terms: String,
    pub listings: Vec<Mine>,
    pub ratings: Vec<Given>,
    pub reports: Vec<Sent>,
    /// On how many computers it is signed in, this one included.
    pub sessions: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Rating {
    /// Only moderators get the number.
    #[serde(default)]
    pub account: Option<u64>,
    pub login: String,
    pub stars: u8,
    pub text: String,
    pub written_ms: u64,
}

/// What people think of a benchmark.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Opinions {
    /// How many gave one star, two and so on. Missing where the marketplace
    /// does not say it and there are more ratings than it sends.
    pub counts: Option<[u32; 5]>,
    /// The latest ones, those with words first.
    pub ratings: Vec<Rating>,
}

/// A first benchmark that waits for a moderator.
#[derive(Clone, Debug, Deserialize)]
pub struct Candidate {
    pub entry: Entry,
    pub account: u64,
    pub login: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Report {
    pub id: u64,
    pub name: String,
    pub version: String,
    pub reason: String,
    pub detail: String,
    /// Missing when the person was not signed in.
    pub login: Option<String>,
    pub state: State,
    pub publisher_id: Option<u64>,
    pub publisher: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Pending {
    pub waiting: Vec<Candidate>,
    pub reports: Vec<Report>,
}

/// What can be wrong in a benchmark, with the words that a person reads.
pub const REASONS: [(&str, &str); 5] = [
    ("wrong", "A question or an answer is wrong"),
    ("copied", "It copies work without permission"),
    ("private", "It contains private or personal data"),
    ("harmful", "It is harmful, misleading or spam"),
    ("other", "Something else"),
];

/// A decision of a moderator. Accounts go by number, because their names on
/// GitHub change hands.
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "action", rename_all = "kebab-case")]
pub enum Decision {
    /// With the digest of the file that was read, which can change until then.
    Approve {
        name: String,
        version: String,
        sha256: String,
    },
    /// Every version when none is named.
    Hide {
        name: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        version: Option<String>,
        note: String,
    },
    HideRating {
        name: String,
        account: u64,
        note: String,
    },
    /// Every report about a version, up to the last one that was read.
    Close {
        name: String,
        version: String,
        report: u64,
    },
    Ban {
        account: u64,
    },
}

/// Text of a stranger without characters that nobody sees, and on so few lines
/// that it does not push away what follows.
fn clean(text: &mut String, most: usize, lines: usize) {
    let (mut breaks, mut run) = (0, 0);
    let mut kept = String::new();
    let seen = text.chars().filter(|c| *c == '\n' || !unseen(*c));
    for c in seen.take(most) {
        if c == '\n' {
            run += 1;
            if run > 2 {
                continue;
            }
            breaks += 1;
        } else if !c.is_whitespace() {
            run = 0;
        }
        kept.push(if c == '\n' && breaks >= lines { ' ' } else { c });
    }
    *text = kept;
}

/// Whether a row can be the name and version of a benchmark.
fn named(name: &str, version: &str) -> bool {
    listing::label(name) && listing::label(version)
}

/// The address of something about a benchmark. A name that someone has typed
/// could lead to another address, such as `../me`, which deletes the account.
fn about(kind: &str, name: &str) -> Result<String, Error> {
    if listing::label(name) {
        return Ok(format!("{kind}/{name}"));
    }
    Err(unknown())
}

fn file(name: &str, version: &str) -> Result<String, Error> {
    if named(name, version) {
        return Ok(format!("listings/{}", file_name(name, version)));
    }
    Err(unknown())
}

fn unknown() -> Error {
    refused(
        "not-found",
        "This benchmark is not published here, or it was removed.",
    )
}

/// The code and the words for a change whose answer was lost, because it may
/// have been made all the same. None for what changes nothing.
fn lost(method: &Method, path: &str, signed: bool) -> Option<(&'static str, &'static str)> {
    Some(match (path, signed) {
        _ if *method == Method::GET => return None,
        // A sign-in only starts again.
        ("login" | "session", false) => return None,
        // Whoever signs in again, as an ended session asks, has a new account.
        ("me", _) => (
            "unanswered-delete",
            "The answer did not arrive, so your account may be deleted already. Look at it before you try again. If your session has ended, the account is gone, and signing in would make a new one.",
        ),
        // The account shows neither of these. A decision counts once, and a
        // second report costs a moderator a moment.
        ("moderation", _) | ("reports", false) => (
            "unanswered-again",
            "The answer did not arrive, so this may have been done. Trying again does no harm.",
        ),
        _ => (
            "unanswered",
            "The answer did not arrive, so this may have been done. Look at your account before you try again.",
        ),
    })
}

impl Source {
    /// Accounts need a server, which a folder does not have.
    pub fn service(&self) -> Option<Service> {
        match self {
            Self::Web(url) => Some(Service(url.clone())),
            Self::Folder(_) => None,
        }
    }
}

impl Service {
    /// The name of the place, for whoever has to trust it.
    pub fn host(&self) -> &str {
        self.0.host_str().unwrap_or("this address")
    }

    /// A page of the marketplace for people, `terms` or `privacy`.
    pub fn page(&self, name: &str) -> String {
        self.0
            .join(&format!("/{name}"))
            .map_or_else(|_| self.0.to_string(), Into::into)
    }

    fn file(&self, home: &Home) -> PathBuf {
        let place = listing::sha256(self.0.as_str().as_bytes());
        let name = format!("session-{}.json", &place[..16]);
        home.0.join("marketplace").join(name)
    }

    /// Whoever signed in here before, on this computer.
    pub fn session(&self, home: &Home) -> Option<Session> {
        let bytes = read_bounded(&self.file(home), 4096).ok()?;
        serde_json::from_slice(&bytes).ok()
    }

    /// Forget this session on this computer. A newer one stays, because the
    /// desktop and the terminal share the file.
    pub fn forget(&self, home: &Home, session: &Session) -> Result<(), Error> {
        if self.session(home).is_some_and(|s| s != *session) {
            return Ok(());
        }
        match std::fs::remove_file(self.file(home)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()),
            _ => Ok(()),
        }
    }

    /// One question and its answer, whatever it says.
    fn exchange(
        &self,
        method: Method,
        path: &str,
        session: Option<&Session>,
        body: Vec<u8>,
    ) -> Result<(StatusCode, Vec<u8>), Error> {
        let url = self.0.join(path).map_err(|_| Error::MarketplaceSource)?;
        let lost = lost(&method, path, session.is_some());
        let unheard = |e| lost.map_or(e, |(code, text)| refused(code, text));
        let mut request = client(&url)?.request(method, url);
        if let Some(session) = session {
            request = request.bearer_auth(&session.token);
        }
        if !body.is_empty() {
            request = request
                .header("content-type", "application/json")
                .body(body);
        }
        let reply = request.send().map_err(|e| {
            let trouble = Error::Marketplace(if e.is_timeout() {
                "It took too long to answer. Try again."
            } else {
                "Check your internet connection and try again."
            });
            // What was never connected has not asked for anything.
            if e.is_connect() {
                trouble
            } else {
                unheard(trouble)
            }
        })?;
        let status = reply.status();
        Ok((status, limited(reply, MAX_ANSWER).map_err(unheard)?))
    }

    /// The answer to a question that the marketplace accepted.
    fn ask(
        &self,
        method: Method,
        path: &str,
        session: Option<&Session>,
        body: Vec<u8>,
    ) -> Result<Vec<u8>, Error> {
        let (status, bytes) = self.exchange(method, path, session, body)?;
        if status.is_success() {
            return Ok(bytes);
        }
        if status == StatusCode::UNAUTHORIZED {
            return Err(Error::SignedOut);
        }
        Err(refusal(&bytes))
    }

    fn read<T: DeserializeOwned>(&self, path: &str, session: Option<&Session>) -> Result<T, Error> {
        parsed(&self.ask(Method::GET, path, session, Vec::new())?)
    }

    fn send(
        &self,
        method: Method,
        path: &str,
        session: Option<&Session>,
        body: &impl Serialize,
    ) -> Result<(), Error> {
        self.ask(method, path, session, serde_json::to_vec(body)?)?;
        Ok(())
    }

    /// Ask GitHub for a code, through the marketplace.
    pub fn start(&self) -> Result<Login, Error> {
        let mut login: Login = parsed(&self.ask(Method::POST, "login", None, Vec::new())?)?;
        clean(&mut login.user_code, 20, 1);
        Ok(login)
    }

    /// Ask until the code has been entered, as often as GitHub allows. None
    /// when `stop` is set first.
    pub fn wait(&self, login: &Login, stop: &AtomicBool) -> Result<Option<Session>, Error> {
        #[derive(Deserialize)]
        struct Later {
            interval: Option<u64>,
        }
        let expiry = Instant::now() + Duration::from_secs(login.expires_in.min(3600));
        let body = serde_json::to_vec(&serde_json::json!({ "code": login.code }))?;
        let mut interval = login.interval;
        while Instant::now() < expiry {
            let next = Instant::now() + Duration::from_secs(interval.clamp(1, 60));
            while Instant::now() < next {
                if stop.load(Ordering::Relaxed) {
                    return Ok(None);
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            // A connection that fails for a moment does not end the sign-in.
            let Ok((status, bytes)) = self.exchange(Method::POST, "session", None, body.clone())
            else {
                continue;
            };
            if status == StatusCode::OK {
                let session: Session = parsed(&bytes)?;
                if listing::login(&session.login) {
                    return Ok(Some(session));
                }
                return Err(DAMAGED);
            }
            if status == StatusCode::ACCEPTED {
                let later = parsed::<Later>(&bytes)?.interval;
                interval = interval.max(later.unwrap_or_default());
            } else if status.is_client_error() && status != StatusCode::TOO_MANY_REQUESTS {
                return Err(refusal(&bytes));
            }
        }
        Err(refused("expired", "The code has expired. Start again."))
    }

    /// Keep a session on this computer until it is signed out.
    pub fn keep(&self, home: &Home, session: &Session) -> Result<(), Error> {
        let file = self.file(home);
        private_dir(file.parent().ok_or(Error::Options)?)?;
        replace(&file, &serde_json::to_vec(session)?)
    }

    /// End the session. It ends on this computer even without a connection,
    /// and then the error says why it did not end in the marketplace.
    pub fn sign_out(&self, home: &Home, session: &Session) -> Result<(), Error> {
        let here = self.forget(home, session);
        let there = self.ask(Method::DELETE, "session", Some(session), Vec::new());
        here.and(there.map(drop))
    }

    /// End all sessions of the account. Without an answer this one stays, or
    /// nobody could try again.
    pub fn sign_out_everywhere(&self, home: &Home, session: &Session) -> Result<(), Error> {
        let path = "session?everywhere=1";
        self.ask(Method::DELETE, path, Some(session), Vec::new())?;
        self.forget(home, session)
    }

    pub fn profile(&self, session: &Session) -> Result<Profile, Error> {
        let mut profile: Profile = self.read("me", Some(session))?;
        if !listing::login(&profile.login) {
            return Err(DAMAGED);
        }
        clean(&mut profile.since, 10, 1);
        clean(&mut profile.terms, 10, 1);
        profile.listings.retain(|m| named(&m.name, &m.version));
        profile.listings.truncate(MAX_ROWS);
        for mine in &mut profile.listings {
            clean(&mut mine.title, 80, 1);
            clean(&mut mine.note, 500, COMMENT);
            clean(&mut mine.terms, 10, 1);
        }
        profile.ratings.retain(|g| listing::label(&g.name));
        profile.ratings.truncate(MAX_ROWS);
        for given in &mut profile.ratings {
            clean(&mut given.text, 500, COMMENT);
            clean(&mut given.note, 500, COMMENT);
        }
        profile.reports.retain(|r| named(&r.name, &r.version));
        profile.reports.truncate(MAX_ROWS);
        for sent in &mut profile.reports {
            clean(&mut sent.detail, 2000, EXPLANATION);
        }
        Ok(profile)
    }

    /// Delete the account and everything it has published.
    pub fn leave(&self, home: &Home, session: &Session) -> Result<(), Error> {
        self.ask(Method::DELETE, "me", Some(session), Vec::new())?;
        self.forget(home, session)
    }

    /// Publish exactly these bytes under these terms. A first one waits.
    pub fn publish(&self, session: &Session, new: &Listing, terms: &str) -> Result<State, Error> {
        #[derive(Deserialize)]
        struct Published {
            state: State,
        }
        let mut url = self
            .0
            .join("listings")
            .map_err(|_| Error::MarketplaceSource)?;
        url.query_pairs_mut().append_pair("terms", terms);
        let bytes = self.ask(Method::POST, url.as_str(), Some(session), encode(new)?)?;
        parsed(&bytes).map(|Published { state }| state)
    }

    pub fn withdraw(&self, session: &Session, name: &str, version: &str) -> Result<(), Error> {
        let path = file(name, version)?;
        self.ask(Method::DELETE, &path, Some(session), Vec::new())?;
        Ok(())
    }

    /// The ratings of a benchmark.
    pub fn ratings(&self, session: Option<&Session>, name: &str) -> Result<Opinions, Error> {
        #[derive(Deserialize)]
        struct Ratings {
            #[serde(default)]
            counts: Option<[u32; 5]>,
            ratings: Vec<Rating>,
        }
        let Ratings {
            mut counts,
            mut ratings,
        } = self.read(&about("ratings", name)?, session)?;
        let complete = ratings.len() < MOST_RATINGS;
        ratings.retain(|r| (1..=5).contains(&r.stars) && listing::login(&r.login));
        for rating in &mut ratings {
            clean(&mut rating.text, 500, COMMENT);
        }
        // Whoever adds them up gets a sum that fits.
        let all = |c: &[u32; 5]| c.iter().map(|n| u64::from(*n)).sum::<u64>();
        counts = counts.filter(|c| all(c) <= u64::from(u32::MAX / 5));
        if counts.is_none() && complete {
            let mut found = [0; 5];
            for rating in &ratings {
                found[usize::from(rating.stars) - 1] += 1;
            }
            counts = Some(found);
        }
        Ok(Opinions { counts, ratings })
    }

    pub fn rate(&self, session: &Session, name: &str, stars: u8, text: &str) -> Result<(), Error> {
        let body = serde_json::json!({ "stars": stars, "text": text });
        self.send(Method::PUT, &about("ratings", name)?, Some(session), &body)
    }

    pub fn unrate(&self, session: &Session, name: &str) -> Result<(), Error> {
        let path = about("ratings", name)?;
        self.ask(Method::DELETE, &path, Some(session), Vec::new())?;
        Ok(())
    }

    /// Tell the moderators that something is wrong. It needs no account.
    pub fn report(
        &self,
        session: Option<&Session>,
        entry: &Entry,
        reason: &str,
        detail: &str,
    ) -> Result<(), Error> {
        let body = serde_json::json!({
            "name": entry.name, "version": entry.version, "reason": reason, "detail": detail,
        });
        self.send(Method::POST, "reports", session, &body)
    }

    /// Delete a report that the account has sent.
    pub fn unreport(&self, session: &Session, id: u64) -> Result<(), Error> {
        let path = format!("reports/{id}");
        self.ask(Method::DELETE, &path, Some(session), Vec::new())?;
        Ok(())
    }

    pub fn pending(&self, session: &Session) -> Result<Pending, Error> {
        let mut pending: Pending = self.read("moderation", Some(session))?;
        pending
            .waiting
            .retain(|c| c.entry.sane() && listing::login(&c.login));
        pending.reports.retain(|r| named(&r.name, &r.version));
        for report in &mut pending.reports {
            clean(&mut report.detail, 2000, EXPLANATION);
            report.publisher.take_if(|p| !listing::login(p));
            report.login.take_if(|l| !listing::login(l));
        }
        Ok(pending)
    }

    pub fn decide(&self, session: &Session, decision: &Decision) -> Result<(), Error> {
        self.send(Method::POST, "moderation", Some(session), decision)
    }

    /// The questions of a benchmark that is not public yet. Its publisher may
    /// have replaced the file since the list was read.
    pub fn preview(&self, session: &Session, entry: &Entry) -> Result<Listing, Error> {
        let path = file(&entry.name, &entry.version)?;
        let bytes = self.ask(Method::GET, &path, Some(session), Vec::new())?;
        if listing::sha256(&bytes) != entry.sha256 {
            return Err(refused(
                "changed",
                "Its publisher has changed the file. Refresh the list.",
            ));
        }
        Ok(Listing::decode(&bytes)?)
    }
}

/// How many lines a comment and an explanation can have.
const COMMENT: usize = 12;
const EXPLANATION: usize = 20;
const DAMAGED: Error = Error::Marketplace("Its answer is damaged. Try later.");

fn parsed<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, Error> {
    serde_json::from_slice(bytes).map_err(|_| DAMAGED)
}

/// Something that went wrong with an account and that this side has noticed.
pub fn refused(code: &str, text: &str) -> Error {
    Error::Service(Refusal {
        code: code.into(),
        text: text.into(),
        parts: BTreeMap::new(),
    })
}

/// Why the marketplace refused something, in its own words.
fn refusal(bytes: &[u8]) -> Error {
    #[derive(Deserialize)]
    struct Answer {
        error: String,
        #[serde(default)]
        code: String,
        #[serde(flatten)]
        parts: BTreeMap<String, serde_json::Value>,
    }
    let Ok(answer) = serde_json::from_slice::<Answer>(bytes) else {
        return Error::Marketplace("The marketplace returned an error. Try again later.");
    };
    let short = |mut text: String, most| {
        clean(&mut text, most, 1);
        text
    };
    let parts = answer.parts.into_iter().take(10);
    let parts = parts.filter_map(|(name, value)| match value {
        serde_json::Value::String(text) => Some((name, short(text, 200))),
        serde_json::Value::Number(number) => Some((name, number.to_string())),
        _ => None,
    });
    Error::Service(Refusal {
        code: short(answer.code, 40),
        text: short(answer.error, 400),
        parts: parts.collect(),
    })
}
