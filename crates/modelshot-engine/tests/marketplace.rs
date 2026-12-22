//! The marketplace read from a folder and from a server on this computer.
//! No test contacts the public address.
use modelshot_core::{
    bench::{Example, Family, Manifest, Pack, Rubric},
    listing::{Entry, LICENSES, Listing, topics},
};
use modelshot_engine::{
    Error,
    catalog::{self, Catalog, Shelf, Source},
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
    assert!(!catalog.stale());
    assert!(!catalog::library_path(&home, &entry).exists());

    let received = server.source().download(&entry).unwrap();
    assert_eq!(received, sent);
    let path = home.add_pack(&received.pack).unwrap();
    assert_eq!(catalog::library_path(&home, &entry), path);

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
    // A copy belongs to the place it was read from.
    assert!(folder.source().cached(&home).is_none());

    let copy = home.0.join("marketplace/index.json");
    let damaged = fs::read_to_string(&copy)
        .unwrap()
        .replace("Small sums\"", "Small\\u202esums\"");
    fs::write(&copy, damaged).unwrap();
    assert!(source.cached(&home).is_none());
    fs::write(&copy, "{").unwrap();
    assert!(source.cached(&home).is_none());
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
fn every_failed_answer_says_what_to_do() {
    let folder = Folder::new();
    let home = folder.home();
    let list = |code, headers| {
        let server = Server::one("/market/index.json", (code, headers, b"{}".to_vec()));
        let text = message(server.source().list(&home));
        assert_eq!(server.asked().len(), 1, "no request is repeated");
        text
    };
    assert!(list(404, "").contains("Nothing is published"));
    assert!(list(429, "").contains("in a few minutes"));
    assert!(list(500, "").contains("Try later"));
    assert!(list(200, "").contains("damaged"));
    // Another address could be anything, so a redirect is an error.
    assert!(list(302, "Location: /market/other.json\r\n").contains("Try later"));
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
        with("license", "All rights reserved".into()),
        with("questions", 51.into()),
        with("levels", serde_json::json!([1, 0, 0])),
        with("sha256", "ABC".into()),
        with("bytes", 0.into()),
        with("added", "yesterday".into()),
        with("grading", "exact".into()),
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

    fs::write(&path, r#"{"schema":2,"entries":[]}"#).unwrap();
    let refused = folder.source().list(&folder.home());
    assert!(message(refused).contains("newer version"));
}

#[test]
fn search_and_versions_follow_the_reader() {
    let folder = Folder::new();
    for (name, version, title) in [
        ("sums", "9", "Sumas y matemáticas"),
        ("sums", "10", "Sumas y matemáticas"),
        ("dates", "1", "Calendar dates"),
    ] {
        let entry = folder.publish(&listing(name, version, title));
        assert!(entry.is_ok(), "{entry:?}");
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
    assert_eq!(found("example author math"), 2);
    assert_eq!(found("sumas calendar"), 0);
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
    assert!(broken(|l| l.title = "  Sums".into()).contains("title"));
    assert!(broken(|l| l.title = "Two\nlines".into()).contains("title"));
    assert!(broken(|l| l.summary = "Sums".into()).contains("Describe"));
    assert!(broken(|l| l.summary = format!("{}\u{202e}", l.summary)).contains("Describe"));
    assert!(broken(|l| l.language = "English".into()).contains("language"));
    assert!(broken(|l| l.tags.clear()).contains("topics"));
    assert!(broken(|l| l.tags = vec!["Math".into()]).contains("topics"));
    assert!(broken(|l| l.tags = vec!["math".into(), "math".into()]).contains("topics"));
    assert!(broken(|l| l.license = "Private".into()).contains("terms"));
    assert!(broken(|l| l.pack.name = "-rf".into()).contains("letter or digit"));
    assert!(broken(|l| l.pack.manifest = None).contains("author"));

    assert_eq!(
        topics(" Math, Everyday  life;matemáticas,math,, "),
        ["math", "everyday-life", "matematicas"]
    );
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
    assert_eq!(terms("", "MIT"), "MIT");
    assert_eq!(terms("CC BY 4.0", "CC-BY-4.0"), "CC BY 4.0");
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
    ] {
        let listing = with(text);
        let remarks = listing.remarks();
        assert!(remarks.iter().any(|r| r.secret), "{text}");
        assert!(remarks[0].to_string().contains("Question item-1 contains"));
        assert!(message(catalog::save(&listing, &file)).contains("Question item-1"));
        assert!(!file.exists());
    }
    for text in ["Write to ana@company.com", "Open /home/ana/notes.txt"] {
        let listing = with(text);
        assert_eq!(listing.remarks().len(), 1, "{text}");
        assert!(!listing.remarks()[0].secret);
        catalog::save(&listing, &file).unwrap();
        assert!(message(catalog::save(&listing, &file)).contains("exists"));
        fs::remove_file(&file).unwrap();
    }
    for text in [
        "Write to ana@shop.example",
        "What does the sk-learn library do?",
        "Is AKIA a word?",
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
    let copied = listing("tiny-sums", "1", "Small sums");
    assert!(message(folder.publish(&copied)).contains("title or the content"));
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
    assert!(message(shelf.check()).contains("rename it to small-sums@1.json"));
    fs::remove_file(&wrong).unwrap();
    fs::write(root.join("listings/note.txt"), "hello").unwrap();
    assert!(shelf.check().is_err());
    fs::remove_file(root.join("listings/note.txt")).unwrap();
    // White space changes the file and therefore its digest.
    fs::write(&kept, [bytes.as_slice(), b"\n"].concat()).unwrap();
    assert!(message(shelf.check()).contains("does not match"));
    assert!(shelf.rebuild(DAY).unwrap().1);
    shelf.check().unwrap();
    fs::remove_file(kept).unwrap();
    assert!(shelf.check().is_err());
    assert!(shelf.rebuild(DAY).unwrap().0.is_empty());
    assert!(folder.list().entries.is_empty());
}

#[test]
fn a_report_opens_the_form_of_this_project() {
    let folder = Folder::new();
    let sent = listing("small-sums", "1", "50% & more #1?template=x");
    let url = catalog::report_url(&folder.publish(&sent).unwrap());
    assert!(url.starts_with(
        "https://github.com/occarjlg6/modelshot/issues/new?template=benchmark_report.yml&title=Report"
    ));
    assert_eq!(url.matches('&').count(), 1);
    assert!(!url.contains('#') && !url.contains(' '));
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
