//! The marketplace read from a folder and from a server on this computer.
//! No test contacts the public address.
use modelshot_core::{
    bench::{Example, Family, Manifest, Pack, Rubric},
    listing::{Community, Entry, LICENSES, Listing, language_code, language_name, topics},
};
use modelshot_engine::{
    Error,
    catalog::{self, Catalog, Filter, Shelf, Source, owned, tally},
    display,
    storage::Home,
};
use std::collections::BTreeMap;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

const DAY: &str = "2026-12-22";

struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("modelshot-market-{}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(path.join("shelf/listings")).unwrap();
        Self(path)
    }

    fn shelf(&self) -> PathBuf {
        self.0.join("shelf")
    }

    fn home(&self) -> Home {
        Home(self.0.join("home"))
    }

    /// Hand in a listing and accept it, as the owner of the shelf would.
    fn publish(&self, listing: &Listing) -> Result<Entry, Error> {
        let file = self.0.join("handed-in.json");
        let _ = fs::remove_file(&file);
        catalog::save(listing, &file)?;
        Shelf(&self.shelf()).accept(&file, DAY)
    }

    fn source(&self) -> Source {
        Source::parse(self.shelf().to_str().unwrap()).unwrap()
    }

    fn list(&self) -> Catalog {
        self.source().list(&self.home()).unwrap()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn pack(name: &str, version: &str, prompt: &str) -> Pack {
    let family = |difficulty, prompt: &str, rubric| Family {
        category: "tests".into(),
        skill: "arithmetic".into(),
        difficulty,
        rubric,
        variants: vec![Example {
            prompt: prompt.into(),
            reference: "4".into(),
            rationale: "Two and two make four.".into(),
        }],
    };
    Pack {
        name: name.into(),
        version: version.into(),
        families: vec![
            family(1, prompt, Rubric::Exact),
            family(3, "What is 2 + 2? Explain it.", Rubric::BbehV1),
        ],
        manifest: Some(Manifest {
            schema: 1,
            fixed: true,
            source: "Original".into(),
            selection: "Complete pack".into(),
            ids: vec!["item-1".into(), "item-2".into()],
            ..Default::default()
        }),
    }
}

fn listing(name: &str, version: &str, title: &str) -> Listing {
    let mut listing = Listing::new(pack(name, version, "What is 2 + 2?"));
    listing.title = title.into();
    listing.summary = "Small sums that every model should get right.".into();
    listing.tags = vec!["math".into()];
    listing.credit("Example Author").unwrap();
    listing
}

/// Serves fixed replies until it is dropped and remembers what was asked.
struct Server {
    address: String,
    asked: Arc<Mutex<Vec<String>>>,
    stop: Arc<AtomicBool>,
    thread: Option<thread::JoinHandle<()>>,
}

type Reply = (u16, &'static str, Vec<u8>);

impl Server {
    fn new(replies: BTreeMap<String, Reply>) -> Self {
        let socket = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}/market", socket.local_addr().unwrap());
        socket.set_nonblocking(true).unwrap();
        let asked = Arc::new(Mutex::new(Vec::new()));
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
                stream
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                let mut request = String::new();
                let mut reader = BufReader::new(&stream);
                while reader.read_line(&mut request).unwrap_or(0) > 2 {}
                let path = request.split(' ').nth(1).unwrap_or_default().to_owned();
                let missing = (404, "", Vec::new());
                let (code, headers, body) = replies.get(&path).unwrap_or(&missing);
                log.lock().unwrap().push(request);
                let head = format!(
                    "HTTP/1.1 {code} Test\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                // A client that already has enough may hang up first.
                let _ = (&stream)
                    .write_all(head.as_bytes())
                    .and_then(|()| (&stream).write_all(body));
            }
        });
        Self {
            address,
            asked,
            stop,
            thread: Some(thread),
        }
    }

    /// Serve the files of a shelf as they are.
    fn shelf(folder: &Path) -> Self {
        let mut replies = BTreeMap::new();
        let mut serve = |url: String, path: &Path| {
            replies.insert(url, (200, "", fs::read(path).unwrap()));
        };
        serve("/market/index.json".into(), &folder.join("index.json"));
        for file in fs::read_dir(folder.join("listings")).unwrap() {
            let file = file.unwrap();
            let name = file.file_name().into_string().unwrap();
            serve(format!("/market/listings/{name}"), &file.path());
        }
        Self::new(replies)
    }

    fn one(path: &str, reply: Reply) -> Self {
        Self::new(BTreeMap::from([(path.to_owned(), reply)]))
    }

    fn source(&self) -> Source {
        Source::parse(&self.address).unwrap()
    }

    fn asked(&self) -> Vec<String> {
        self.asked.lock().unwrap().clone()
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        self.thread.take().unwrap().join().unwrap();
    }
}

fn message<T>(result: Result<T, impl std::fmt::Display>) -> String {
    result.err().expect("this should be refused").to_string()
}

#[test]
fn a_benchmark_travels_from_its_author_to_another_library() {
    let folder = Folder::new();
    let sent = listing("small-sums", "1", "Small sums");
    let entry = folder.publish(&sent).unwrap();
    assert_eq!(entry.questions, 2);
    assert_eq!(entry.levels, [1, 0, 1]);
    assert_eq!(entry.grading, ["exact", "final-answer"]);
    assert_eq!(entry.skills, ["arithmetic"]);
    assert_eq!(entry.sample, "What is 2 + 2?");
    assert_eq!(entry.added, DAY);

    let server = Server::shelf(&folder.shelf());
    let home = folder.home();
    assert!(server.source().cached(&home).is_none());
    let catalog = server.source().list(&home).unwrap();
    assert_eq!(catalog.entries, std::slice::from_ref(&entry));
    assert_eq!(catalog.skipped, 0);
    assert!(!catalog::stale(catalog.fetched_ms));
    assert!(!owned(&home, &entry));

    let received = server.source().download(&entry).unwrap();
    assert_eq!(received, sent);
    let path = home.add_pack(&received.pack).unwrap();
    assert_eq!(catalog::library_path(&home, &entry), path);
    assert!(owned(&home, &entry));

    // Two plain requests that say nothing about the person or the program.
    let asked = server.asked();
    assert_eq!(asked.len(), 2);
    assert!(asked[0].starts_with("GET /market/index.json HTTP/1.1"));
    assert!(asked[1].starts_with("GET /market/listings/small-sums@1.json HTTP/1.1"));
    for request in asked {
        let request = request.to_lowercase();
        for header in ["cookie", "authorization", "user-agent", "referer"] {
            assert!(!request.contains(&format!("\n{header}:")), "{request}");
        }
    }
}

#[test]
fn the_last_list_stays_readable_without_a_connection() {
    let folder = Folder::new();
    folder
        .publish(&listing("small-sums", "1", "Small sums"))
        .unwrap();
    let home = folder.home();
    let server = Server::shelf(&folder.shelf());
    let source = server.source();
    let read = source.list(&home).unwrap();
    drop(server);
    assert!(message(source.list(&home)).contains("Check your internet connection"));
    assert_eq!(source.cached(&home).unwrap(), read);
    let (copy, problem) = source.list_or_copy(&home).unwrap();
    assert_eq!(copy, read);
    assert!(problem.unwrap().to_string().contains("Check your internet"));
    // Each place has its own copy, and reading one never loses another.
    assert!(folder.source().cached(&home).is_none());
    assert!(folder.source().list_or_copy(&home).unwrap().1.is_none());
    folder.source().list(&home).unwrap();
    assert_eq!(source.cached(&home).unwrap(), read);

    // A later version of the program can read more of the same copy.
    let change = |from: &str, to: &str| {
        for file in fs::read_dir(home.0.join("marketplace")).unwrap() {
            let copy = file.unwrap().path();
            let text = fs::read_to_string(&copy).unwrap();
            assert!(text.contains(from), "{text}");
            fs::write(&copy, text.replace(from, to)).unwrap();
        }
    };
    change("Small sums", "Small\u{202e}sums");
    assert_eq!(source.cached(&home).unwrap().skipped, 1);
    change("{", "");
    assert!(source.cached(&home).is_none());
}

#[test]
fn a_list_is_old_after_a_day_or_when_it_comes_from_the_future() {
    const DAY_MS: u64 = 24 * 60 * 60 * 1000;
    let now = modelshot_core::study::now_ms().unwrap();
    assert!(!catalog::stale(now - DAY_MS / 2));
    assert!(catalog::stale(now - 2 * DAY_MS));
    assert!(catalog::stale(now + 365 * DAY_MS));
}

#[test]
fn a_damaged_copy_in_the_library_is_set_aside_and_replaced() {
    let home = Folder::new().home();
    let pack = listing("small-sums", "1", "Small sums").pack;
    let path = home.add_pack(&pack).unwrap();
    let whole = fs::read(&path).unwrap();
    fs::write(&path, &whole[..whole.len() / 2]).unwrap();
    assert_eq!(home.add_pack(&pack).unwrap(), path);
    assert_eq!(fs::read(&path).unwrap(), whole);
    let mut double = std::ffi::OsString::from("._");
    double.push(path.file_name().unwrap());
    fs::write(path.with_file_name(double), b"Mac OS X").unwrap();
    assert_eq!(home.library().unwrap(), [path]);
    fs::remove_dir_all(home.0).unwrap();
}

#[test]
fn a_file_that_is_not_the_listed_one_is_refused() {
    let folder = Folder::new();
    let entry = folder
        .publish(&listing("small-sums", "1", "Small sums"))
        .unwrap();
    let path = "/market/listings/small-sums@1.json";
    let good = fs::read(folder.shelf().join("listings/small-sums@1.json")).unwrap();

    let changed = String::from_utf8(good.clone())
        .unwrap()
        .replace("make four", "make five")
        .into_bytes();
    assert_ne!(changed, good);
    let server = Server::one(path, (200, "", changed));
    assert!(message(server.source().download(&entry)).contains("Refresh the list"));

    // The right file behind a list that describes it differently.
    let server = Server::one(path, (200, "", good.clone()));
    assert!(server.source().download(&entry).is_ok());
    for lie in [
        Entry {
            title: "Large sums".into(),
            ..entry.clone()
        },
        Entry {
            license: "CC0-1.0".into(),
            ..entry.clone()
        },
        Entry {
            author: "Somebody else".into(),
            ..entry.clone()
        },
        Entry {
            digest: "0".repeat(64),
            ..entry.clone()
        },
    ] {
        assert!(message(server.source().download(&lie)).contains("differs from its description"));
    }
    let escape = Entry {
        name: "../small-sums".into(),
        ..entry.clone()
    };
    assert!(message(server.source().download(&escape)).contains("not valid"));

    let large = vec![b' '; 4 * 1024 * 1024 + 20 * 1024];
    let server = Server::one(path, (200, "", large));
    assert!(message(server.source().download(&entry)).contains("larger than expected"));
}

#[test]
fn a_benchmark_with_a_later_rule_needs_a_newer_version() {
    let mut file = serde_json::to_value(listing("Quiz", "1", "A small quiz")).unwrap();
    let read = |file: &serde_json::Value| Listing::decode(file.to_string().as_bytes());
    assert!(read(&file).is_ok());
    let rubric = &mut file["pack"]["families"][0]["rubric"];
    *rubric = serde_json::json!({"type": "short_v9"});
    assert_eq!(
        message(read(&file)),
        "it needs a newer version of Modelshot"
    );
    file["pack"]["families"][0]["rubric"] = serde_json::json!({"type": "exact"});
    file["pack"]["manifest"]["schema"] = 2.into();
    assert_eq!(
        message(read(&file)),
        "it needs a newer version of Modelshot"
    );
    file["pack"]["families"][0]["rubric"] = serde_json::json!(9);
    assert!(message(read(&file)).starts_with("it is not a listing"));
}

#[test]
fn every_failed_answer_says_what_to_do() {
    let folder = Folder::new();
    let home = folder.home();
    let list = |code, headers| {
        let body = if code == 200 { "<html>" } else { "" };
        let server = Server::one("/market/index.json", (code, headers, body.into()));
        let text = message(server.source().list(&home));
        assert_eq!(server.asked().len(), 1, "no request is repeated");
        text
    };
    // The whole list is missing, and not one benchmark.
    let missing = list(404, "");
    assert!(missing.contains("returned an error") && !missing.contains("benchmark"));
    assert!(list(429, "").contains("in a few minutes"));
    assert!(list(500, "").contains("Try again later"));
    assert!(list(200, "").contains("damaged"));
    // Another address could be anything, so a redirect is an error.
    assert!(list(302, "Location: /market/other.json\r\n").contains("Try again later"));
    assert!(!home.0.join("marketplace").exists());
}

#[test]
fn only_https_or_this_computer_can_serve_a_marketplace() {
    for place in [
        "https://example.test/catalog",
        "http://127.0.0.1:8000/catalog/",
        "http://localhost/catalog",
        "http://[::1]:8000/",
        "catalog",
        "/srv/catalog",
    ] {
        assert!(Source::parse(place).is_ok(), "{place}");
    }
    for place in [
        "http://example.test/catalog",
        "ftp://example.test/catalog",
        "file:///srv/catalog",
        "https://user:pass@example.test/catalog",
        "https://example.test/catalog?token=1",
        "https://example.test/catalog#part",
        "https://",
    ] {
        assert!(matches!(
            Source::parse(place),
            Err(Error::MarketplaceSource)
        ));
    }
}

#[test]
fn an_entry_that_cannot_be_shown_never_hides_the_others() {
    let folder = Folder::new();
    folder
        .publish(&listing("small-sums", "1", "Small sums"))
        .unwrap();
    let path = folder.shelf().join("index.json");
    let good: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let entry = good["entries"][0].clone();
    let with = |key: &str, value: serde_json::Value| {
        let mut entry = entry.clone();
        entry["name"] = "another".into();
        entry[key] = value;
        entry
    };
    let bad = [
        with("title", "Small\u{202e}sums".into()),
        with("title", "Small\u{1b}[2Jsums".into()),
        with("summary", "short".into()),
        with("name", "../../etc/passwd".into()),
        with("name", ".hidden".into()),
        with("version", "1/2".into()),
        // Windows keeps these names for devices.
        with("name", "aux".into()),
        with("name", "Lpt1.sums".into()),
        // Invisible, or it changes the order of the text.
        with("author", "Ana\u{61c}Author".into()),
        with("title", "Small\u{ad}sums".into()),
        with("title", "Small\u{e0041}sums".into()),
        with("license", "All rights reserved".into()),
        with("questions", 51.into()),
        with("levels", serde_json::json!([1, 0, 0])),
        with("sha256", "ABC".into()),
        with("bytes", 0.into()),
        with("added", "yesterday".into()),
        with("grading", "exact".into()),
        // A rule that only a later version can apply.
        with("grading", serde_json::json!(["exact", "numeric"])),
        // The same name and version again.
        with("name", "SMALL-SUMS".into()),
        serde_json::json!(7),
    ];
    // A field that a later version adds is no reason to hide a benchmark.
    let mut later = with("name", "from-the-future".into());
    later["stars"] = 5.into();
    let mut entries = bad.to_vec();
    entries.push(entry);
    entries.push(later);
    let list = serde_json::json!({"schema": 1, "entries": entries});
    fs::write(&path, list.to_string()).unwrap();
    let catalog = folder.list();
    let names: Vec<_> = catalog.entries.iter().map(|e| e.name.as_str()).collect();
    // The first copy of a name wins, whatever its capitals.
    assert_eq!(names, ["SMALL-SUMS", "from-the-future"]);
    assert_eq!(catalog.skipped, bad.len());

    // A later format can have any shape and still asks for a newer version.
    for later in [r#"{"schema":2,"entries":[]}"#, r#"{"schema":2,"items":{}}"#] {
        fs::write(&path, later).unwrap();
        let refused = folder.source().list(&folder.home());
        assert!(message(refused).contains("newer version"));
    }
    let refused = Listing::decode(br#"{"schema":2,"pages":[]}"#);
    assert!(message(refused).contains("newer version"));
}

#[test]
fn nobody_is_verified_without_accounts() {
    let folder = Folder::new();
    folder
        .publish(&listing("small-sums", "1", "Small sums"))
        .unwrap();
    let path = folder.shelf().join("index.json");
    let mut list: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    list["entries"][0]["community"] =
        serde_json::json!({"publisher": "famous", "downloads": 9, "ratings": 6, "stars": 27});
    fs::write(&path, list.to_string()).unwrap();
    assert_eq!(folder.list().entries[0].community, None);

    list["accounts"] = true.into();
    fs::write(&path, list.to_string()).unwrap();
    let catalog = folder.list();
    let community = catalog.entries[0].community.as_ref().unwrap();
    assert_eq!(community.average(), Some(4.5));
    // A download is compared without what only the list can know.
    assert!(folder.source().download(&catalog.entries[0]).is_ok());

    for impossible in [
        serde_json::json!({"publisher": "a b", "downloads": 9, "ratings": 2, "stars": 9}),
        serde_json::json!({"publisher": "famous", "downloads": 9, "ratings": 2, "stars": 11}),
        serde_json::json!({"publisher": "famous", "downloads": 9, "ratings": 2, "stars": 1}),
        serde_json::json!({"publisher": "famous", "downloads": 9, "ratings": 0, "stars": 0, "since": "yesterday"}),
        serde_json::json!({"publisher": "famous", "downloads": 9, "ratings": 0, "stars": 0, "until": "2026-02-30"}),
    ] {
        list["entries"][0]["community"] = impossible;
        fs::write(&path, list.to_string()).unwrap();
        assert_eq!(folder.list().skipped, 1);
    }
    let none = Community {
        publisher: "famous".into(),
        downloads: 0,
        ratings: 0,
        stars: 0,
        since: None,
        until: None,
        days: Vec::new(),
    };
    assert_eq!(none.average(), None);
    assert_eq!((none.recent(), none.lately()), (None, None));
    let counted = Community {
        until: Some("2027-01-31".into()),
        days: (0..40).collect(),
        ..none
    };
    let (days, until) = counted.recent().unwrap();
    assert_eq!((days.len(), days[0], until), (30, 10, "2027-01-31"));
    assert_eq!(counted.lately(), Some((10..40).sum()));
}

#[test]
fn long_numeric_versions_keep_their_order() {
    let nines = "9".repeat(60);
    let next = format!("1{}", "0".repeat(60));
    let entry = |version| {
        listing("sums", version, "Some sums")
            .entry(b"", DAY)
            .unwrap()
    };
    let catalog = Catalog {
        entries: vec![entry(&nines), entry(&next)],
        ..Catalog::default()
    };
    assert_eq!(catalog.find("sums", None).unwrap().version, next);
    assert_eq!(catalog.versions("sums"), [next, nines]);
}

#[test]
fn the_newest_version_is_the_highest_one() {
    for (order, newest) in [
        (["9", "10", "2"], "10"),
        (["1.9", "1.10", "1.2"], "1.10"),
        (["v9", "v10", "v1"], "v10"),
        (["2.0-beta", "2.0", "1.5"], "2.0"),
        // A correction of an older version, published later.
        (["2.0", "2.0.1", "1.9.9"], "2.0.1"),
    ] {
        let folder = Folder::new();
        for (i, version) in order.iter().enumerate() {
            let mut sent = listing("sums", version, "Some sums");
            sent.pack.families[0].variants[0].prompt = format!("What is {i} + 4 - {i}?");
            sent.credit("Example Author").unwrap();
            folder.publish(&sent).unwrap();
        }
        let catalog = folder.list();
        assert_eq!(catalog.find("sums", None).unwrap().version, newest);
        assert_eq!(catalog.versions("SUMS")[0], newest);
        assert_eq!(catalog.versions("sums").len(), 3);
    }
}

#[test]
fn search_and_versions_follow_the_reader() {
    let folder = Folder::new();
    for (name, version, title) in [
        ("sums", "9", "Sumas y matemáticas"),
        ("sums", "10", "Sumas y matemáticas"),
        ("dates", "1", "Calendar dates"),
    ] {
        let mut sent = listing(name, version, title);
        sent.pack.families[0].variants[0].prompt = format!("What is 2 + 2 in {name}?");
        sent.credit("Example Author").unwrap();
        folder.publish(&sent).unwrap();
    }
    let catalog = folder.list();
    let latest: Vec<_> = catalog
        .latest()
        .iter()
        .map(|e| format!("{} {}", e.name, e.version))
        .collect();
    assert_eq!(latest, ["dates 1", "sums 10"]);
    assert_eq!(catalog.find("SUMS", None).unwrap().version, "10");
    assert_eq!(catalog.find("sums", Some("9")).unwrap().version, "9");
    assert!(catalog.find("sums", Some("1")).is_none());
    let found = |query: &str| catalog.latest().iter().filter(|e| e.matches(query)).count();
    assert_eq!(found(""), 2);
    assert_eq!(found("MATEMATICAS"), 1);
    assert_eq!(found("matema\u{301}ticas"), 1, "an accent stored apart");
    assert_eq!(found("english"), 2);
    assert_eq!(found("example author math"), 2);
    assert_eq!(found("sumas calendar"), 0);
}

#[test]
fn a_filter_keeps_what_has_all_of_it_and_a_tally_counts_the_rest() {
    let entry = |name: &str, language: &str, tags: &[&str]| {
        let mut sent = listing(name, "1", name);
        sent.language = language.into();
        sent.tags = tags.iter().map(|t| (*t).into()).collect();
        sent.entry(b"{}", DAY).unwrap()
    };
    let all = [
        entry("sums", "en", &["math", "office"]),
        entry("sumas", "es", &["math"]),
        entry("tables", "en", &["office", "code"]),
    ];
    let kept = |query: &str, language: Option<&str>, topics: &[&str]| -> Vec<&str> {
        let filter = Filter {
            query: query.into(),
            language: language.map(language_code),
            topics: topics.iter().map(|t| (*t).into()).collect(),
        };
        let found = all.iter().filter(|e| filter.keeps(e));
        found.map(|e| e.name.as_str()).collect()
    };
    assert_eq!(kept("", None, &[]), ["sums", "sumas", "tables"]);
    assert_eq!(kept("", Some("English"), &[]), ["sums", "tables"]);
    assert_eq!(kept("", Some(" ES "), &[]), ["sumas"]);
    assert_eq!(kept("", None, &["math", "office"]), ["sums"]);
    assert_eq!(kept("spanish", None, &["math"]), ["sumas"]);
    assert_eq!(
        tally(all.iter().flat_map(|e| &e.tags)),
        [("math", 2), ("office", 2), ("code", 1)]
    );
    assert_eq!(
        (language_name("mul"), language_name("xx")),
        ("Several languages".into(), "XX".into())
    );
}

#[test]
fn a_description_is_complete_before_it_is_published() {
    let good = listing("small-sums", "1", "Small sums");
    assert!(good.problems().is_empty());
    let broken = |change: fn(&mut Listing)| {
        let mut listing = good.clone();
        change(&mut listing);
        assert!(listing.validate().is_err());
        let problems = listing.problems();
        assert_eq!(problems.len(), 1);
        problems[0].1
    };
    assert!(broken(|l| l.title = "No".into()).contains("title of 3 to 80"));
    assert!(broken(|l| l.title = "Two\nlines".into()).contains("title of 3 to 80"));
    assert!(broken(|l| l.summary = "Sums".into()).contains("20 to 280"));
    // What nobody sees is the reason, unless the length is wrong without it.
    let title = "title without spaces at its ends or invisible";
    assert!(broken(|l| l.title = "Sums ".into()).contains(title));
    assert!(broken(|l| l.title = "Sums\u{200b}".into()).contains(title));
    assert!(broken(|l| l.title = "No \u{200b}".into()).contains("title of 3 to 80"));
    assert!(broken(|l| l.summary = format!("{}\u{202e}", l.summary)).contains("invisible"));
    let named = |l: &mut Listing| l.pack.manifest.as_mut().unwrap().author = "\u{200b}Ana".into();
    assert!(broken(named).contains("Name an author without"));
    assert!(broken(|l| l.language = "English".into()).contains("language"));
    assert!(broken(|l| l.language = "EN".into()).contains("small letters"));
    assert!(broken(|l| l.tags.clear()).contains("topics"));
    assert!(broken(|l| l.tags = vec!["Math".into()]).contains("topics"));
    assert!(broken(|l| l.tags = vec!["math".into(), "math".into()]).contains("topics"));
    let terms = broken(|l| l.license = "GPL-3.0".into());
    assert!(LICENSES.iter().all(|(id, _)| terms.contains(id)), "{terms}");
    assert!(broken(|l| l.pack.name = "-rf".into()).contains("letter or digit"));
    assert!(broken(|l| l.pack.manifest = None).contains("author"));

    assert_eq!(
        topics(" Math, Everyday  life;matemáticas,math,, "),
        ["math", "everyday-life", "matematicas"]
    );
    assert_eq!(topics("Straßenverkehr"), ["strassenverkehr"]);
    let mut later = good.clone();
    later.schema = 2;
    assert!(message(later.validate()).contains("newer version"));
    let mut changed = good.clone();
    changed.pack.families[0].variants[0].reference = "5".into();
    assert!(
        changed.validate().is_err(),
        "the pack no longer has its digest"
    );
}

#[test]
fn credit_keeps_the_terms_that_a_benchmark_already_had() {
    let terms = |before: &str, chosen: &str| {
        let mut listing = listing("small-sums", "1", "Small sums");
        listing.pack.manifest.as_mut().unwrap().license = before.into();
        listing.license = chosen.into();
        listing.credit("  Example Author ").unwrap();
        listing.validate().unwrap();
        let manifest = listing.pack.manifest.unwrap();
        assert_eq!(manifest.author, "Example Author");
        manifest.license
    };
    assert_eq!(terms("Private", "CC-BY-4.0"), "CC-BY-4.0");
    // Nobody has to repeat terms that are on the list.
    let mut kept = listing("small-sums", "1", "Small sums").pack;
    kept.manifest.as_mut().unwrap().license = "MIT, see LICENSE".into();
    let kept = Listing::new(kept);
    assert_eq!(
        (kept.license.as_str(), kept.author()),
        ("MIT", Some("Example Author"))
    );
    assert_eq!(terms("", "MIT"), "MIT");
    assert_eq!(terms("CC BY 4.0", "CC-BY-4.0"), "CC BY 4.0");
    // These letters are inside another word.
    assert_eq!(
        terms("Limited use", "MIT"),
        "MIT · earlier terms: Limited use"
    );
    assert_eq!(
        terms("MIT · earlier terms: CC-BY-4.0", "CC-BY-4.0"),
        "CC-BY-4.0 · earlier terms: MIT · earlier terms: CC-BY-4.0"
    );
    let mut twice = listing("small-sums", "1", "Small sums");
    assert_eq!(twice.earlier(), [None, None]);
    twice.pack.manifest.as_mut().unwrap().license = "MIT · earlier terms: CC-BY-4.0".into();
    twice.credit("Somebody Else").unwrap();
    assert_eq!(
        twice.earlier(),
        [Some("Example Author".into()), Some("MIT, CC-BY-4.0".into())]
    );
    let mut contradicts = listing("small-sums", "1", "Small sums");
    contradicts.license = "CC0-1.0".into();
    assert!(message(contradicts.validate()).contains("different licenses"));

    // Whoever wrote it first stays in the credits.
    let mut derived = listing("small-sums", "1", "Small sums");
    derived.credit("Somebody Else").unwrap();
    derived.credit("Somebody Else").unwrap();
    let manifest = derived.pack.manifest.unwrap();
    assert_eq!(manifest.author, "Somebody Else");
    assert_eq!(manifest.source, "Original · earlier author: Example Author");

    assert_eq!(
        terms("Apache 2.0", "CC-BY-4.0"),
        "CC-BY-4.0 · earlier terms: Apache 2.0"
    );
    let mut nameless = listing("small-sums", "1", "Small sums");
    assert!(message(nameless.credit(" ")).contains("Name an author"));
    assert!(
        LICENSES
            .iter()
            .all(|(id, text)| !id.is_empty() && text.len() > 20)
    );
}

#[test]
fn the_list_says_what_a_file_said_before() {
    let entry = |license: &str, author: &str| {
        let mut listing = listing("small-sums", "1", "Small sums");
        listing.pack.manifest.as_mut().unwrap().license = license.into();
        listing.license = "CC0-1.0".into();
        listing.credit(author).unwrap();
        let entry = listing.entry(b"x", DAY).unwrap();
        assert!(entry.sane(), "{entry:?}");
        entry
    };
    let own = entry("Private", "Example Author");
    assert_eq!((own.earlier_terms, own.earlier_author), (None, None));
    // The new terms promise more than the author of the questions gave.
    let copied = entry("CC-BY-4.0", "Bob");
    assert_eq!(copied.license, "CC0-1.0");
    assert_eq!(copied.earlier_terms.as_deref(), Some("CC-BY-4.0"));
    assert_eq!(copied.earlier_author.as_deref(), Some("Example Author"));
    let twice = entry("MIT · earlier terms: CC-BY-4.0", "Bob");
    assert_eq!(twice.earlier_terms.as_deref(), Some("MIT, CC-BY-4.0"));
    // It fits one line of the list, whatever the file has.
    let long = entry(&format!("Ask\u{202e} me {}", "ñ".repeat(900)), "Bob");
    let long = long.earlier_terms.unwrap();
    assert!(long.starts_with("Ask me") && long.ends_with("ñ…"), "{long}");
    let mut lies = copied.clone();
    lies.earlier_terms = Some("CC0\u{202e}".into());
    assert!(!lies.sane());
}

#[test]
fn private_text_is_pointed_out_and_credentials_stop_a_submission() {
    let folder = Folder::new();
    let file = folder.0.join("out.json");
    let with = |prompt: &str| {
        let mut listing = Listing::new(pack("private", "1", prompt));
        listing.title = "Private text".into();
        listing.summary = "A benchmark that says more than it should.".into();
        listing.tags = vec!["test".into()];
        listing.credit("Example Author").unwrap();
        listing
    };
    for text in [
        concat!("Use sk", "-abcdefghij0123456789abcd as the key"),
        concat!("token=ghp", "_abcdefghij0123456789abcdefghij0123"),
        concat!("-----BEGIN RSA PRIVATE ", "KEY----- MII"),
        // A key seldom stands alone. It touches whatever is around it.
        concat!(
            "curl -H \"x-api-key:sk",
            "-ant-api03-abcdefghij0123456789\""
        ),
        concat!("?key=AI", "zaSyA0123456789abcdefghijklmnopqrstu&alt=sse"),
        concat!("**sk", "-abcdefghij0123456789abcd**"),
        concat!("“sk", "-abcdefghij0123456789abcd”"),
        concat!("https://ana:sk", "-abcdefghij0123456789abcd@host.example"),
        concat!("|AK", "IA0123456789ABCDEF|"),
        concat!("密钥是sk", "-abcdefghij0123456789abcd"),
        concat!("KEY_sk", "-proj-ab-abcdefghij0123456789_cd"),
        concat!("“sk", "-22b57f17-afc5-0e3b-d29e-ad77d68144fa”"),
        concat!("https://ana:sk", "-LU2Iy2m_G1B24vus-FRqML@host.example"),
        concat!("key:sk", "-aXtaE6_XWOJVYNLKNxRawZ"),
        concat!("Is it sk", "-made-of-words-2026-10?"),
    ] {
        let listing = with(text);
        let remarks = listing.remarks();
        assert!(remarks.iter().any(|r| r.secret), "{text}");
        // An identifier such as question-1 would repeat the word.
        assert!(remarks[0].to_string().starts_with("Question 1 contains"));
        assert!(message(catalog::save(&listing, &file)).contains("Question 1 contains"));
        assert!(!file.exists());
    }
    for text in [
        "Write to ana@company.com",
        "Write to **ana@company.com**.",
        "Open /home/ana/notes.txt",
        "path:/home/ana/notes.txt",
    ] {
        let listing = with(text);
        assert_eq!(listing.remarks().len(), 1, "{text}");
        assert!(!listing.remarks()[0].secret);
        catalog::save(&listing, &file).unwrap();
        assert!(message(catalog::save(&listing, &file)).contains("exists"));
        fs::remove_file(&file).unwrap();
    }
    let mut terms = with("What is 2 + 2?");
    terms.pack.manifest.as_mut().unwrap().license = "CC-BY-4.0, ask ana@company.com".into();
    assert_eq!(terms.remarks().len(), 1);
    assert_eq!(
        terms.remarks()[0].to_string(),
        "The text about the license contains an email address"
    );
    for text in [
        "Write to ana@shop.example",
        "What does the sk-learn library do?",
        "Is AKIA a word?",
        "Name the folder task-list-of-the-year-2026 and desk-abcdefghij0123456789abcd",
        "The page is https://news.example/home/today",
        "Read https://news.example/tech/sk-hynix-posts-record-q3-profit-2025-10-29/",
        "Read https://news.example/supplier-sk-hynix-posts-record-profit-2025-10-29",
        "Gdańsk-Warszawa-Berlin-2026 and påsk-och-sommarlov-schema-2026",
        "Read https://shop.example/sk-samsung-galaxys24ultra-256gb",
        "The path is /homework/a and the ratio is 3@4",
    ] {
        assert!(with(text).remarks().is_empty(), "{text}");
    }
}

#[test]
fn a_published_version_is_final_and_names_keep_their_author() {
    let folder = Folder::new();
    let first = listing("small-sums", "1", "Small sums");
    folder.publish(&first).unwrap();
    let before = fs::read(folder.shelf().join("index.json")).unwrap();

    let mut again = first.clone();
    again.summary = "The same version with another description.".into();
    assert!(message(folder.publish(&again)).contains("needs a new version"));
    let mut taken = listing("Small-Sums", "2", "Other sums");
    taken.credit("Somebody Else").unwrap();
    assert!(message(folder.publish(&taken)).contains("belongs to Example Author"));
    let copied = listing("tiny-sums", "1", "Tiny sums");
    assert!(message(folder.publish(&copied)).contains("same questions as small-sums 1"));
    let mut titled = listing("tiny-sums", "1", "SMALL SUMS");
    titled.pack.families[0].variants[0].prompt = "What is 1 + 3?".into();
    titled.credit("Example Author").unwrap();
    assert!(message(folder.publish(&titled)).contains("already has this title"));
    assert_eq!(fs::read(folder.shelf().join("index.json")).unwrap(), before);
    assert_eq!(
        fs::read_dir(folder.shelf().join("listings"))
            .unwrap()
            .count(),
        1
    );

    // The same author can publish a new version.
    let second = listing("small-sums", "2", "Small sums");
    let shelf = folder.shelf();
    folder.publish(&second).unwrap();
    assert_eq!(Shelf(&shelf).check().unwrap().len(), 2);
}

#[test]
fn what_accept_refuses_is_also_refused_when_two_folders_are_joined() {
    let folder = Folder::new();
    let root = folder.shelf();
    folder
        .publish(&listing("small-sums", "1", "Small sums"))
        .unwrap();
    let mut other = listing("small-sums", "2", "Small sums");
    other.credit("Somebody Else").unwrap();
    let file = root.join("listings/small-sums@2.json");
    catalog::save(&other, &file).unwrap();
    assert!(message(Shelf(&root).rebuild(DAY)).contains("belongs to Example Author"));
    assert!(message(Shelf(&root).check()).contains("belongs to Example Author"));
    fs::remove_file(file).unwrap();

    // Git can leave both sides of a conflict in the list.
    let index = root.join("index.json");
    let list = fs::read_to_string(&index).unwrap();
    fs::write(&index, format!("<<<<<<< ours\n{list}")).unwrap();
    assert!(message(Shelf(&root).rebuild(DAY)).contains("Restore an earlier copy"));
    // It can also end the lines as Windows does.
    fs::write(&index, list.replace('\n', "\r\n")).unwrap();
    assert_eq!(Shelf(&root).check().unwrap().len(), 1);
}

#[test]
fn several_people_can_accept_at_once() {
    let folder = Folder::new();
    let root = folder.shelf();
    thread::scope(|scope| {
        for i in 0..8 {
            let (root, folder) = (&root, &folder);
            scope.spawn(move || {
                let mut sent = listing(&format!("sums-{i}"), "1", &format!("Sums number {i}"));
                sent.pack.families[0].variants[0].prompt = format!("What is {i} + 4 - {i}?");
                sent.credit("Example Author").unwrap();
                let file = folder.0.join(format!("sent-{i}.json"));
                catalog::save(&sent, &file).unwrap();
                Shelf(root).accept(&file, DAY).unwrap();
            });
        }
    });
    assert_eq!(Shelf(&root).check().unwrap().len(), 8);
}

#[test]
fn the_list_always_matches_the_files() {
    let folder = Folder::new();
    folder
        .publish(&listing("small-sums", "1", "Small sums"))
        .unwrap();
    let root = folder.shelf();
    let shelf = Shelf(&root);
    assert!(!shelf.rebuild("2030-01-01").unwrap().1, "dates stay");
    assert_eq!(shelf.check().unwrap()[0].added, DAY);

    let kept = root.join("listings/small-sums@1.json");
    let bytes = fs::read(&kept).unwrap();
    let wrong = root.join("listings/other-name@1.json");
    fs::write(&wrong, &bytes).unwrap();
    assert!(message(shelf.check()).contains("Rename it to small-sums@1.json"));
    fs::remove_file(&wrong).unwrap();
    fs::write(root.join("listings/note.txt"), "hello").unwrap();
    assert!(message(shelf.check()).contains("Remove this file, it does not belong here"));
    fs::remove_file(root.join("listings/note.txt")).unwrap();
    // One that has only been damaged is not thrown away.
    fs::write(&wrong, &bytes[..99]).unwrap();
    assert!(message(shelf.check()).contains("It is not a listing, see line 1"));
    fs::remove_file(&wrong).unwrap();
    // A file manager leaves its own notes in a folder.
    fs::write(root.join("listings/.DS_Store"), "Bud1").unwrap();
    assert_eq!(shelf.check().unwrap().len(), 1);
    // White space changes the file, and a published version never changes.
    fs::write(&kept, [bytes.as_slice(), b"\n"].concat()).unwrap();
    assert!(message(shelf.check()).contains("small-sums 1 has changed"));
    assert!(message(shelf.rebuild(DAY)).contains("Give it a new version"));
    fs::write(&kept, bytes).unwrap();
    shelf.check().unwrap();
    fs::remove_file(kept).unwrap();
    assert!(shelf.check().is_err());
    assert!(shelf.rebuild(DAY).unwrap().0.is_empty());
    assert!(folder.list().entries.is_empty());
}

#[test]
fn a_folder_that_is_no_marketplace_stays_as_it_is() {
    let folder = Folder::new();
    let wrong = folder.0.join("wrong");
    fs::create_dir(&wrong).unwrap();
    assert!(message(Shelf(&wrong).rebuild(DAY)).contains("no folder with the name listings"));
    assert!(message(Shelf(&wrong).check()).contains("no folder with the name listings"));
    assert_eq!(fs::read_dir(&wrong).unwrap().count(), 0);
    // The folder inside of a marketplace is none of its own.
    let inside = folder.shelf().join("listings");
    let file = folder.0.join("sent.json");
    let sent = listing("small-sums", "1", "Small sums");
    folder.publish(&sent).unwrap();
    catalog::save(&sent, &file).unwrap();
    assert!(message(Shelf(&inside).accept(&file, DAY)).contains("Use the folder above this one"));
    assert!(message(Shelf(&inside).rebuild(DAY)).contains("Use the folder above this one"));
    assert_eq!(fs::read_dir(&inside).unwrap().count(), 1);
    let source = Source::parse(wrong.to_str().unwrap()).unwrap();
    assert!(message(source.list(&folder.home())).contains("no index.json"));
}

#[test]
fn a_mistyped_folder_is_named_and_never_made() {
    let folder = Folder::new();
    let root = folder.0.join("nodir");
    let file = folder.0.join("sent.json");
    catalog::save(&listing("small-sums", "1", "Small sums"), &file).unwrap();
    let shelf = Shelf(&root);
    let shown = display::path(&root);
    let expected = format!("could not read {shown}. Create this folder first");
    assert!(message(shelf.accept(&file, DAY)).starts_with(&expected));
    assert!(message(shelf.rebuild(DAY)).starts_with(&expected));
    assert!(message(shelf.check()).starts_with(&expected));
    assert!(!root.exists());
}

#[test]
fn a_file_of_another_kind_is_told_what_it_should_be() {
    let folder = Folder::new();
    let good = listing("small-sums", "1", "Small sums");
    let file = folder.0.join("file");
    let write = |text: &str| fs::write(&file, text).unwrap();
    let pack = serde_json::to_string(&good.pack).unwrap();
    let prepared = serde_json::to_string(&good).unwrap();
    let lines = "{\"canary\":1}\n{\"canary\":2}\n";
    for other in [&pack, "hello canary", r#"{"run":{"canary":1}}"#, lines] {
        write(other);
        let refused = message(catalog::open(&file));
        let expected = "Expected a prepared file. Make one from your benchmark with modelshot marketplace prepare";
        assert!(refused.ends_with(expected), "{refused}");
        assert!(!refused.contains("canary"), "{refused}");
    }
    write(&prepared);
    let refused = message(catalog::unprepared(&file));
    assert!(refused.contains("is a file for a marketplace. Publish it"));
    for other in ["hello canary", r#"{"run":{"canary":1}}"#, lines] {
        write(other);
        let refused = message(catalog::unprepared(&file));
        assert!(refused.contains("Expected a benchmark file. Export one"));
        assert!(!refused.contains("canary"), "{refused}");
    }
    write(&pack);
    assert_eq!(catalog::unprepared(&file).unwrap(), good.pack);
    // Whoever writes one by hand needs the place of a mistake.
    write(&pack.replacen(':', " ", 1));
    assert!(message(catalog::unprepared(&file)).contains("line 1, column"));
    write(&prepared.replacen(',', " ", 1));
    assert!(message(catalog::open(&file)).contains("line 1, column"));
    // Some editors put a mark before the text. Nobody publishes it.
    write(&format!("\u{feff}{pack}"));
    assert_eq!(catalog::unprepared(&file).unwrap(), good.pack);
    write(&format!("\u{feff}{prepared}"));
    assert_eq!(catalog::open(&file).unwrap().1, prepared.as_bytes());
    write(r#"{"schema":2,"pages":[]}"#);
    assert!(message(catalog::open(&file)).contains("newer version"));
}

#[test]
fn the_marketplace_of_this_project_has_an_address_of_its_own() {
    let source = Source::parse(catalog::OFFICIAL).unwrap();
    assert_eq!(source.place(), "api.modelshot.dev");
    // Paths are joined to it, so it has to end like a folder.
    assert!(catalog::OFFICIAL.ends_with("/v1/"));
}

#[test]
fn the_published_folder_matches_its_list() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../catalog");
    let entries = Shelf(&root).check().unwrap();
    assert!(entries.iter().any(|e| e.name == "dates-and-calendars"));
    for entry in entries {
        assert!(!entry.title.is_empty() && entry.community.is_none());
    }
}
