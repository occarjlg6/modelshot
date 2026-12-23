//! Accounts of a marketplace, against a server on this computer that answers
//! what each test tells it to. No test contacts GitHub or a public address.
use modelshot_core::listing::{Listing, file_name, sha256};
use modelshot_engine::{
    Error,
    account::{Decision, Service, Session, State},
    catalog::Source,
    storage::Home,
};
use serde_json::{Value, json};
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

const LISTING: &str = include_str!("../../../catalog/listings/read-sql@1.json");
const INDEX: &str = include_str!("../../../catalog/index.json");

struct Asked {
    what: String,
    session: Option<String>,
    body: String,
}

/// The status and the body of an answer. No status hangs up without one.
type Reply = (u16, String);
type Answers = Box<dyn FnMut(&str) -> Reply + Send>;

struct Server {
    address: String,
    asked: Arc<Mutex<Vec<Asked>>>,
    stop: Arc<AtomicBool>,
    thread: Option<thread::JoinHandle<()>>,
}

impl Server {
    fn new(mut answers: Answers) -> Self {
        let socket = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}/v1", socket.local_addr().unwrap());
        socket.set_nonblocking(true).unwrap();
        let asked: Arc<Mutex<Vec<Asked>>> = Default::default();
        let stop = Arc::new(AtomicBool::new(false));
        let (log, done) = (asked.clone(), stop.clone());
        let thread = thread::spawn(move || {
            while !done.load(Ordering::Relaxed) {
                let Ok((stream, _)) = socket.accept() else {
                    thread::sleep(Duration::from_millis(5));
                    continue;
                };
                // Winsock can inherit the listener's nonblocking mode.
                stream.set_nonblocking(false).unwrap();
                let limit = Some(Duration::from_secs(5));
                stream.set_read_timeout(limit).unwrap();
                let mut reader = BufReader::new(&stream);
                let mut head = String::new();
                while reader.read_line(&mut head).unwrap_or(0) > 2 {}
                let field = |name: &str| {
                    head.lines().find_map(|l| {
                        let (key, value) = l.split_once(':')?;
                        key.eq_ignore_ascii_case(name)
                            .then(|| value.trim().to_owned())
                    })
                };
                let length = field("content-length").map_or(0, |n| n.parse().unwrap());
                let mut body = vec![0; length];
                reader.read_exact(&mut body).unwrap();
                let what = head.split(" HTTP").next().unwrap().replace("/v1/", "");
                let (status, text) = answers(&what);
                log.lock().unwrap().push(Asked {
                    what,
                    session: field("authorization"),
                    body: String::from_utf8(body).unwrap(),
                });
                if status > 0 {
                    let _ = write!(
                        &stream,
                        "HTTP/1.1 {status} Test\r\nLocation: /elsewhere\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}",
                        text.len()
                    );
                }
            }
        });
        Self {
            address,
            asked,
            stop,
            thread: Some(thread),
        }
    }

    /// The same answer to everything.
    fn always(status: u16, body: impl ToString) -> Self {
        let body = body.to_string();
        Self::new(Box::new(move |_| (status, body.clone())))
    }

    /// One answer after another, and the last one from then on.
    fn turns(mut replies: Vec<Reply>) -> Self {
        Self::new(Box::new(move |_| {
            if replies.len() > 1 {
                replies.remove(0)
            } else {
                replies[0].clone()
            }
        }))
    }

    fn service(&self) -> Service {
        Source::parse(&self.address).unwrap().service().unwrap()
    }

    fn asked(&self) -> Vec<(String, String)> {
        let asked = self.asked.lock().unwrap();
        asked
            .iter()
            .map(|a| (a.what.clone(), a.body.clone()))
            .collect()
    }

    /// The `Authorization` of each question.
    fn sessions(&self) -> Vec<Option<String>> {
        let asked = self.asked.lock().unwrap();
        asked.iter().map(|a| a.session.clone()).collect()
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        self.thread.take().unwrap().join().unwrap();
    }
}

struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("modelshot-account-{}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        Self(path)
    }

    fn home(&self) -> Home {
        Home(self.0.clone())
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const TOKEN: &str = "synthetic-session-key";

fn session() -> Session {
    serde_json::from_value(json!({ "login": "ada", "token": TOKEN })).unwrap()
}

fn code(expires_in: u64) -> Reply {
    let login = json!({
        "code": "device-code", "user_code": "WDJB\u{1b}[2J-MJHT\u{202e}",
        "interval": 1, "expires_in": expires_in,
    });
    (200, login.to_string())
}

fn refused<T>(result: Result<T, Error>) -> String {
    result.err().expect("this should be refused").to_string()
}

#[test]
fn a_sign_in_waits_for_its_code_and_stays_on_this_computer() {
    let folder = Folder::new();
    let home = folder.home();
    let server = Server::turns(vec![
        code(60),
        (202, "{}".into()),
        // A lost connection and a busy server are not the end of it.
        (0, String::new()),
        (503, "busy".into()),
        (200, json!({ "token": TOKEN, "login": "ada" }).to_string()),
    ]);
    let service = server.service();
    let login = service.start().unwrap();
    assert_eq!(login.user_code, "WDJB[2J-MJHT", "cleaned for a terminal");
    let started = Instant::now();
    let found = service.wait(&login, &AtomicBool::new(false)).unwrap();
    assert!(
        started.elapsed() >= Duration::from_secs(4),
        "one per second"
    );
    let found = found.unwrap();
    assert_eq!(found, session());
    assert_eq!(format!("{found:?}"), "Session(ada)");
    let asked = server.asked();
    assert_eq!(asked[0], ("POST login".into(), String::new()));
    assert_eq!(
        asked[1],
        ("POST session".into(), r#"{"code":"device-code"}"#.into())
    );
    assert_eq!(asked.len(), 5);

    assert!(service.session(&home).is_none(), "nothing is kept unasked");
    service.keep(&home, &found).unwrap();
    assert_eq!(service.session(&home), Some(found.clone()));
    // The key of one marketplace is never offered to another.
    let other = Server::always(200, "{}");
    assert!(other.service().session(&home).is_none());
    #[cfg(unix)]
    for file in fs::read_dir(folder.0.join("marketplace")).unwrap() {
        use std::os::unix::fs::PermissionsExt;
        let mode = file.unwrap().metadata().unwrap().permissions().mode();
        assert_eq!(mode & 0o077, 0);
    }
    // An older session that ends does not take the newer one with it.
    let newer: Session =
        serde_json::from_value(json!({ "token": "newer", "login": "ada" })).unwrap();
    service.keep(&home, &newer).unwrap();
    service.forget(&home, &found).unwrap();
    assert_eq!(service.session(&home).as_ref(), Some(&newer));
    service.forget(&home, &newer).unwrap();
    service.forget(&home, &newer).unwrap();
    assert!(service.session(&home).is_none());
}

#[test]
fn a_sign_in_ends_when_it_expires_is_refused_or_is_cancelled() {
    let server = Server::turns(vec![code(1), (202, "{}".into())]);
    let service = server.service();
    let login = service.start().unwrap();
    let still = AtomicBool::new(false);
    assert!(refused(service.wait(&login, &still)).contains("expired"));

    // GitHub asks for fewer questions, and never for more of them.
    let slower = (202, json!({ "interval": 30 }).to_string());
    let server = Server::turns(vec![code(60), slower]);
    let service = server.service();
    let login = service.start().unwrap();
    let stop = AtomicBool::new(false);
    thread::scope(|scope| {
        let waiting = scope.spawn(|| service.wait(&login, &stop));
        thread::sleep(Duration::from_millis(2500));
        stop.store(true, Ordering::Relaxed);
        assert!(waiting.join().unwrap().unwrap().is_none());
    });
    assert_eq!(server.asked().len(), 2, "{:?}", server.asked());

    for (reply, reason) in [
        (
            (400, json!({ "error": "You said no.\u{1b}" }).to_string()),
            "You said no.",
        ),
        (
            (
                200,
                json!({ "token": TOKEN, "login": "../ada" }).to_string(),
            ),
            "damaged",
        ),
        ((200, "<html>".into()), "damaged"),
    ] {
        let server = Server::turns(vec![code(60), reply]);
        let service = server.service();
        let login = service.start().unwrap();
        let said = refused(service.wait(&login, &still));
        assert!(
            said.contains(reason) && !said.contains('\u{1b}'),
            "{said:?}"
        );
    }
}

#[test]
fn every_change_says_exactly_what_was_decided() {
    let folder = Folder::new();
    let home = folder.home();
    let server = Server::always(200, json!({ "state": "waiting" }));
    let service = server.service();
    let me = session();
    let listing = Listing::decode(LISTING.as_bytes()).unwrap();
    let index: Value = serde_json::from_str(INDEX).unwrap();
    let entries = index["entries"].as_array().unwrap();
    let entry = entries.iter().find(|e| e["name"] == "read-sql").unwrap();
    let entry = serde_json::from_value(entry.clone()).unwrap();

    let state = service.publish(&me, &listing, "2026-12-22&x=1").unwrap();
    assert_eq!(state, State::Waiting);
    service.withdraw(&me, "read-sql", "1").unwrap();
    service.rate(&me, "read-sql", 4, "Clear.").unwrap();
    service.unrate(&me, "read-sql").unwrap();
    let detail = "Question 3.";
    service.report(None, &entry, "wrong", detail).unwrap();
    service.report(Some(&me), &entry, "other", detail).unwrap();
    service.unreport(&me, 12).unwrap();
    let (name, version) = ("read-sql".to_owned(), "1".to_owned());
    let decisions = [
        Decision::Approve {
            name: name.clone(),
            version: version.clone(),
            sha256: "ab".into(),
        },
        Decision::Hide {
            name: name.clone(),
            version: Some(version.clone()),
            note: "Copied.".into(),
        },
        Decision::Hide {
            name: name.clone(),
            version: None,
            note: "All copied.".into(),
        },
        Decision::HideRating {
            name: name.clone(),
            account: 9,
            note: "Spam.".into(),
        },
        Decision::Close {
            name,
            version,
            report: 5,
        },
        Decision::Ban { account: 9 },
    ];
    for decision in &decisions {
        service.decide(&me, decision).unwrap();
    }
    service.keep(&home, &me).unwrap();
    service.sign_out(&home, &me).unwrap();
    service.sign_out_everywhere(&home, &me).unwrap();
    service.keep(&home, &me).unwrap();
    service.leave(&home, &me).unwrap();
    assert!(service.session(&home).is_none());

    let asked = server.asked();
    let report =
        |reason| json!({ "name": "read-sql", "version": "1", "reason": reason, "detail": detail });
    let expected = [
        ("POST listings?terms=2026-12-22%26x%3D1", Value::Null),
        ("DELETE listings/read-sql@1.json", Value::Null),
        (
            "PUT ratings/read-sql",
            json!({ "stars": 4, "text": "Clear." }),
        ),
        ("DELETE ratings/read-sql", Value::Null),
        ("POST reports", report("wrong")),
        ("POST reports", report("other")),
        ("DELETE reports/12", Value::Null),
        (
            "POST moderation",
            json!({ "action": "approve", "name": "read-sql", "version": "1", "sha256": "ab" }),
        ),
        (
            "POST moderation",
            json!({ "action": "hide", "name": "read-sql", "version": "1", "note": "Copied." }),
        ),
        (
            "POST moderation",
            json!({ "action": "hide", "name": "read-sql", "note": "All copied." }),
        ),
        (
            "POST moderation",
            json!({ "action": "hide-rating", "name": "read-sql", "account": 9, "note": "Spam." }),
        ),
        (
            "POST moderation",
            json!({ "action": "close", "name": "read-sql", "version": "1", "report": 5 }),
        ),
        ("POST moderation", json!({ "action": "ban", "account": 9 })),
        ("DELETE session", Value::Null),
        ("DELETE session?everywhere=1", Value::Null),
        ("DELETE me", Value::Null),
    ];
    assert_eq!(asked.len(), expected.len());
    for ((what, body), (wanted, sent)) in asked.iter().zip(&expected) {
        assert_eq!(what, wanted);
        if !sent.is_null() {
            assert_eq!(serde_json::from_str::<Value>(body).unwrap(), *sent);
        }
    }
    // What is published is the file itself, byte for byte.
    assert_eq!(sha256(asked[0].1.as_bytes()), sha256(LISTING.as_bytes()));
    let key = Some(format!("Bearer {TOKEN}"));
    for (i, sent) in server.sessions().into_iter().enumerate() {
        // Only the report without an account goes without the key.
        assert_eq!(sent, if i == 4 { None } else { key.clone() }, "{i}");
    }
}

#[test]
fn an_answer_is_cleaned_before_anyone_reads_it() {
    let dirty = "Fine\u{1b}[31m\u{202e}\u{200b}\nand more";
    let clean = "Fine[31m\nand more";
    let profile = json!({
        "id": 1, "login": "ada", "since": "2020-01-01T00:00:00Z", "trusted": true, "banned": false, "moderator": true,
        "terms": "t", "sessions": 2, "from-a-newer-server": {},
        "listings": [{ "name": "a", "version": "1", "title": dirty, "state": "hidden", "note": dirty }],
        "ratings": [{ "name": "a", "stars": 5, "text": dirty, "hidden": true, "note": dirty }],
        "reports": [
            { "id": 3, "name": "a", "version": "1", "reason": "other", "detail": dirty },
            { "id": 4, "name": "\u{1b}[2J", "version": "1", "reason": "other", "detail": dirty, "closed_ms": 1 },
        ],
    });
    let server = Server::always(200, &profile);
    let found = server.service().profile(&session()).unwrap();
    assert_eq!(found.reports.len(), 1, "no benchmark has such a name");
    assert_eq!(found.reports[0].closed_ms, None);
    assert_eq!(found.listings[0].title, "Fine[31m and more", "one line");
    assert_eq!(found.since, "2020-01-01");
    let texts = [
        &found.listings[0].note,
        &found.ratings[0].text,
        &found.ratings[0].note,
        &found.reports[0].detail,
    ];
    assert!(texts.iter().all(|t| *t == clean), "{texts:?}");

    // Nobody pushes away what follows with empty lines or many short ones.
    let long = format!("a{}b{}", "\n".repeat(50), "\nc".repeat(50));
    let ratings =
        json!({ "ratings": [{ "login": "bob", "stars": 5, "text": long, "written_ms": 1 }] });
    let server = Server::always(200, &ratings);
    let found = server.service().ratings(None, "read-sql").unwrap().ratings;
    assert!(found[0].text.lines().count() <= 12, "{:?}", found[0].text);
    assert!(found[0].text.starts_with("a\n\nb\nc"));

    let rating = |login: &str, stars: u8, text: &str| json!({ "login": login, "stars": stars, "text": text, "written_ms": 1 });
    let ratings = json!({ "ratings": [
        rating("bob", 5, dirty),
        rating("bob", 0, "no stars"),
        rating("bob", 6, "too many"),
        rating("b\u{202e}ob", 5, "a name that GitHub never gives"),
        rating("eve", 1, &"x".repeat(4000)),
    ]});
    let server = Server::always(200, &ratings);
    let found = server.service().ratings(None, "read-sql").unwrap();
    // Counted here, because an older server does not say it.
    assert_eq!(found.counts, Some([1, 0, 0, 0, 1]));
    let found = found.ratings;
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].text, clean);
    assert_eq!(found[1].text.len(), 500);
    assert_eq!(server.sessions(), [None]);

    // More ratings than a marketplace sends are only known if it counts them.
    let many: Vec<_> = (0..50).map(|_| rating("bob", 4, "")).collect();
    let counts = [0, 1, 2, 90, 7];
    for (answer, known) in [
        (json!({ "ratings": many }), None),
        (json!({ "ratings": many, "counts": counts }), Some(counts)),
    ] {
        let server = Server::always(200, &answer);
        let found = server.service().ratings(None, "read-sql").unwrap();
        assert_eq!((found.counts, found.ratings.len()), (known, 50));
    }

    // Also when one of them cannot be shown.
    let mut many = many;
    many[7] = rating("some[bot]", 4, "");
    let server = Server::always(200, &json!({ "ratings": many }));
    let found = server.service().ratings(None, "read-sql").unwrap();
    assert_eq!((found.counts, found.ratings.len()), (None, 49));

    let index: Value = serde_json::from_str(INDEX).unwrap();
    let mut wrong = index["entries"][0].clone();
    wrong["title"] = "Two\nlines".into();
    let waiting =
        |entry: &Value, login: &str| json!({ "entry": entry, "account": 1, "login": login });
    let pending = json!({
        "waiting": [
            waiting(&index["entries"][0], "ada"),
            waiting(&wrong, "ada"),
            waiting(&index["entries"][0], "a/b"),
        ],
        "reports": [{
            "id": 1, "name": "a", "version": "1", "reason": "other", "detail": dirty, "login": "a/b",
            "state": "public", "publisher_id": 7, "publisher": "a b",
        }],
    });
    let server = Server::always(200, &pending);
    let found = server.service().pending(&session()).unwrap();
    assert_eq!(found.waiting.len(), 1);
    let report = &found.reports[0];
    assert_eq!(report.detail, clean);
    assert_eq!((&report.login, &report.publisher), (&None, &None));
    assert_eq!(report.publisher_id, Some(7));
}

#[test]
fn a_typed_name_never_leads_to_another_address() {
    let server = Server::always(200, "{}");
    let service = server.service();
    let me = session();
    for name in [
        "../me",
        "..",
        "a/../../me",
        "/v1/me",
        "http://127.0.0.1/",
        "me?x",
        "",
    ] {
        for result in [
            service.unrate(&me, name),
            service.rate(&me, name, 5, ""),
            service.ratings(None, name).map(drop),
            service.withdraw(&me, name, "1"),
            service.withdraw(&me, "read-sql", name),
        ] {
            assert!(refused(result).contains("is not published here"), "{name}");
        }
    }
    assert!(server.asked().is_empty());
}

#[test]
fn a_moderator_reads_the_file_that_the_list_describes() {
    let index: Value = serde_json::from_str(INDEX).unwrap();
    let entries = index["entries"].as_array().unwrap();
    let entry = entries.iter().find(|e| e["name"] == "read-sql").unwrap();
    let entry = serde_json::from_value(entry.clone()).unwrap();
    let server = Server::always(200, LISTING);
    let read = server.service().preview(&session(), &entry).unwrap();
    assert_eq!(read, Listing::decode(LISTING.as_bytes()).unwrap());
    let path = format!("GET listings/{}", file_name("read-sql", "1"));
    assert_eq!(server.asked()[0].0, path);

    let server = Server::always(200, LISTING.replacen("SQL", "sql", 1));
    let changed = refused(server.service().preview(&session(), &entry));
    assert!(changed.contains("has changed the file"), "{changed}");
}

#[test]
fn a_refusal_is_told_and_the_key_never_follows_a_redirect() {
    let me = session();
    let ended = Server::always(401, json!({ "error": "x" }));
    let result = ended.service().profile(&me);
    assert!(matches!(result, Err(Error::SignedOut)), "{result:?}");

    let answer = json!({
        "error": "The name a is taken.\u{202e}\n\n", "code": "name-taken", "name": "a\u{202e}", "most": 5,
    });
    let server = Server::always(403, &answer);
    let result = server.service().rate(&me, "read-sql", 5, "");
    let Err(Error::Service(refusal)) = result else {
        panic!("{result:?}");
    };
    assert_eq!(refusal.code, "name-taken");
    assert_eq!(refusal.to_string().trim_end(), "The name a is taken.");
    let parts: Vec<_> = refusal.parts.iter().collect();
    assert_eq!(
        parts,
        [(&"most".into(), &"5".into()), (&"name".into(), &"a".into())] as [(&String, &String); 2]
    );
    let server = Server::always(500, "<html>secret details</html>");
    let said = refused(server.service().rate(&me, "read-sql", 5, ""));
    assert!(!said.contains("secret"), "{said}");

    let server = Server::always(302, "");
    refused(server.service().profile(&me));
    assert_eq!(server.asked().len(), 1);

    // Without a connection the session ends here all the same.
    let folder = Folder::new();
    let home = folder.home();
    let gone = Source::parse("http://127.0.0.1:9/v1").unwrap();
    let service = gone.service().unwrap();
    service.keep(&home, &me).unwrap();
    refused(service.sign_out_everywhere(&home, &me));
    assert!(service.session(&home).is_some(), "it can be tried again");
    refused(service.sign_out(&home, &me));
    assert!(service.session(&home).is_none());
    // A folder has no accounts at all.
    let shelf = Source::parse(folder.0.to_str().unwrap()).unwrap();
    assert!(shelf.service().is_none());
}

#[test]
fn a_change_whose_answer_is_lost_may_have_been_made() {
    let folder = Folder::new();
    let home = folder.home();
    let me = session();
    let listing = Listing::decode(LISTING.as_bytes()).unwrap();
    let index: Value = serde_json::from_str(INDEX).unwrap();
    let entry = serde_json::from_value(index["entries"][0].clone()).unwrap();
    let code = |result: Result<(), Error>| match result {
        Err(Error::Service(refusal)) => refusal.code,
        other => panic!("{other:?}"),
    };
    // It takes every question and hangs up.
    let server = Server::always(0, "");
    let service = server.service();
    service.keep(&home, &me).unwrap();
    for result in [
        service.publish(&me, &listing, "2026-12-22").map(drop),
        service.withdraw(&me, "read-sql", "1"),
        service.rate(&me, "read-sql", 4, "Clear."),
        service.unrate(&me, "read-sql"),
        service.report(Some(&me), &entry, "wrong", "Question 3."),
        service.unreport(&me, 12),
        service.sign_out_everywhere(&home, &me),
    ] {
        assert_eq!(code(result), "unanswered");
    }
    // Nobody who signs in to look finds the deleted account again.
    let gone = service.leave(&home, &me);
    let said = gone.as_ref().unwrap_err().to_string();
    assert!(said.contains("signing in would make a new one"), "{said}");
    assert_eq!(code(gone), "unanswered-delete");
    assert!(service.session(&home).is_some(), "it can be tried again");
    // The account shows neither a decision nor a report without a name.
    let ban = Decision::Ban { account: 9 };
    for result in [
        service.decide(&me, &ban),
        service.report(None, &entry, "wrong", "Question 3."),
    ] {
        assert_eq!(code(result), "unanswered-again");
    }
    // What only reads, and a sign-in, can simply be asked again.
    for said in [
        refused(service.profile(&me)),
        refused(service.ratings(Some(&me), "read-sql")),
        refused(service.pending(&me)),
        refused(service.start()),
    ] {
        assert!(said.contains("Check your internet connection"), "{said}");
    }

    // An answer that breaks off is lost as well.
    let socket = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/v1", socket.local_addr().unwrap());
    let half = thread::spawn(move || {
        let (stream, _) = socket.accept().unwrap();
        let mut reader = BufReader::new(&stream);
        let mut head = String::new();
        while reader.read_line(&mut head).unwrap() > 2 {}
        write!(&stream, "HTTP/1.1 200 Test\r\nContent-Length: 9\r\n\r\n{{").unwrap();
    });
    let service = Source::parse(&address).unwrap().service().unwrap();
    assert_eq!(code(service.unrate(&me, "read-sql")), "unanswered");
    half.join().unwrap();

    // Without a connection nothing has been done.
    let service = Source::parse("http://127.0.0.1:9/v1").unwrap();
    let service = service.service().unwrap();
    for result in [
        service.unrate(&me, "read-sql"),
        service.leave(&home, &me),
        service.decide(&me, &ban),
    ] {
        let said = refused(result);
        assert!(said.contains("Check your internet connection"), "{said}");
    }
}
