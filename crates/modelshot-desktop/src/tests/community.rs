//! Accounts, against a marketplace on this computer that answers what each
//! test tells it to. No test reaches GitHub or any other address.
use super::*;
use crate::community::View;
use modelshot_core::listing::Listing;
use modelshot_engine::account::REASONS;
use modelshot_engine::{
    account::{Pending, Profile, Session},
    catalog::Source,
};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::{Mutex, atomic::AtomicUsize};

/// What was asked: method and path, the session, and the body.
type Asked = (String, Option<String>, String);
/// The status and the body. The connection ends without an answer after 0.
pub type Answers = Box<dyn Fn(&str, &str) -> (u16, String) + Send>;

pub struct Place {
    pub source: Source,
    asked: Arc<Mutex<Vec<Asked>>>,
    stop: Arc<AtomicBool>,
}

impl Place {
    pub fn new(answers: Answers) -> Self {
        let socket = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}/v1", socket.local_addr().unwrap());
        socket.set_nonblocking(true).unwrap();
        let asked: Arc<Mutex<Vec<Asked>>> = Default::default();
        let stop = Arc::new(AtomicBool::new(false));
        let (log, done) = (asked.clone(), stop.clone());
        std::thread::spawn(move || {
            while !done.load(Ordering::Relaxed) {
                let Ok((stream, _)) = socket.accept() else {
                    std::thread::sleep(Duration::from_millis(2));
                    continue;
                };
                stream.set_nonblocking(false).unwrap();
                let limit = Some(Duration::from_secs(5));
                stream.set_read_timeout(limit).unwrap();
                let mut reader = BufReader::new(&stream);
                let mut head = String::new();
                while reader.read_line(&mut head).unwrap_or(0) > 2 {}
                let field = |name: &str| {
                    head.lines().find_map(|l| {
                        let (key, value) = l.split_once(':')?;
                        key.eq_ignore_ascii_case(name).then(|| value.trim().into())
                    })
                };
                let length: Option<String> = field("content-length");
                let mut body = vec![0; length.map_or(0, |n| n.parse().unwrap())];
                reader.read_exact(&mut body).unwrap();
                let body = String::from_utf8(body).unwrap();
                let mut line = head.split(' ');
                let method = line.next().unwrap_or_default();
                let path = line.next().unwrap_or_default().trim_start_matches("/v1/");
                let what = format!("{method} {path}");
                let (code, text) = answers(&what, &body);
                log.lock()
                    .unwrap()
                    .push((what, field("authorization"), body));
                if code == 0 {
                    continue;
                }
                let _ = write!(
                    &stream,
                    "HTTP/1.1 {code} Test\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}",
                    text.len()
                );
            }
        });
        Self {
            source: Source::parse(&address).unwrap(),
            asked,
            stop,
        }
    }

    fn asked(&self, what: &str) -> Vec<Asked> {
        let all = self.asked.lock().unwrap();
        all.iter()
            .filter(|(w, _, _)| w.starts_with(what))
            .cloned()
            .collect()
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

pub fn session(login: &str) -> Session {
    let token = "t".repeat(43);
    serde_json::from_value(json!({ "login": login, "token": token })).unwrap()
}

pub fn profile_of(login: &str) -> Value {
    json!({
        "id": 7, "login": login, "since": "2020-01-01T00:00:00Z", "trusted": false,
        "banned": false, "moderator": false, "terms": "2026-12-22", "listings": [],
        "ratings": [], "reports": [], "sessions": 1,
    })
}

/// The list of this repository as a marketplace with accounts gives it.
pub fn index(publisher: &str) -> String {
    let folder = include_str!("../../../../catalog/index.json");
    let mut index: Value = serde_json::from_str(folder).unwrap();
    index["accounts"] = true.into();
    for entry in index["entries"].as_array_mut().unwrap() {
        entry["community"] =
            json!({ "publisher": publisher, "downloads": 12, "ratings": 6, "stars": 27 });
    }
    index.to_string()
}

pub fn visit(place: &Place, w: &Workspace, ctx: &Context) -> App {
    let mut app = w.app();
    app.market.source = Some(place.source.clone());
    app.navigate(Page::Marketplace);
    market::wait(&mut app, ctx);
    app
}

/// Type into the field under a caption, or into the one that shows `caption`.
fn type_under(app: &mut App, ctx: &Context, caption: &str, text: &str) {
    frame(app, ctx, vec![]);
    let output = frame(app, ctx, vec![]);
    let found = output.shapes.iter().rev().find_map(|s| match &s.shape {
        Shape::Text(t) if t.galley.text() == caption => Some(t.visual_bounding_rect()),
        _ => None,
    });
    let found = found.unwrap_or_else(|| panic!("no field {caption:?}"));
    let at = Pos2::new(found.left() + 12., found.bottom() + 20.);
    press_at(app, ctx, WINDOW, at);
    frame(app, ctx, vec![Input::Text(text.into())]);
}

#[test]
fn signing_in_waits_for_github_and_keeps_the_session_private() {
    let w = Workspace::new("sign-in");
    let ctx = test_context();
    let tries = AtomicBool::new(false);
    let place = Place::new(Box::new(move |what, _| match what {
        "GET index.json" => (200, index("someone")),
        "POST login" => {
            let login = json!({"code": "secret-device-code", "user_code": "WDJB\u{202e}-MJHT", "interval": 0, "expires_in": 60});
            (200, login.to_string())
        }
        "POST session" if !tries.swap(true, Ordering::Relaxed) => (202, "{}".into()),
        "POST session" => {
            let session = json!({ "token": "t".repeat(43), "login": "ada" });
            (200, session.to_string())
        }
        "GET me" => (200, profile_of("ada").to_string()),
        "DELETE session" => (200, "{}".into()),
        other => panic!("{other}"),
    }));
    let mut app = visit(&place, &w, &ctx);
    let list = visible(&mut app, &ctx);
    assert!(list.contains("\n4.5\n6 ratings\n"), "{list}");
    assert!(place.asked("GET me").is_empty());

    click(&mut app, &ctx, "Sign in");
    let page = visible(&mut app, &ctx);
    assert!(page.contains("127.0.0.1"), "who runs it: {page}");
    // Nothing is asked before someone presses the button.
    assert!(place.asked("POST").is_empty());
    app.market.desk.settle();
    click(&mut app, &ctx, "Continue with GitHub");
    let expiry = Instant::now() + Duration::from_secs(20);
    while app.market.desk.session.is_none() {
        let page = visible(&mut app, &ctx);
        assert!(!page.contains("secret-device-code"));
        assert!(Instant::now() < expiry, "{page} {:?}", app.status);
        std::thread::sleep(Duration::from_millis(5));
    }
    market::wait(&mut app, &ctx);
    assert_eq!(app.market.desk.view, Some(View::Account));
    assert!(visible(&mut app, &ctx).contains("ada"));

    // The next start finds it, in a file that only this person can read.
    let folder = w.0.join("marketplace");
    let file = fs::read_dir(&folder).unwrap().find_map(|f| {
        let path = f.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        name.starts_with("session-").then_some(path)
    });
    let file = file.unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(&file).unwrap().permissions().mode();
        assert_eq!(mode & 0o077, 0);
    }
    let mut again = visit(&place, &w, &ctx);
    assert!(visible(&mut again, &ctx).contains("Your account"));

    app.market.desk.settle();
    click(&mut app, &ctx, "Sign out");
    market::wait(&mut app, &ctx);
    assert!(!file.exists() && app.market.desk.session.is_none());
    assert_eq!(
        place.asked("DELETE session")[0].1.as_deref(),
        Some(format!("Bearer {}", "t".repeat(43)).as_str())
    );
}

#[test]
fn a_code_is_forgotten_when_its_page_is_left() {
    let w = Workspace::new("sign-in-left");
    let ctx = test_context();
    let place = Place::new(Box::new(|what, _| match what {
        "GET index.json" => (200, index("someone")),
        "POST login" => (
            200,
            json!({"code": "c", "user_code": "WDJB-MJHT", "interval": 1, "expires_in": 60})
                .to_string(),
        ),
        _ => (
            200,
            json!({ "token": "t".repeat(43), "login": "ada" }).to_string(),
        ),
    }));
    let mut app = visit(&place, &w, &ctx);
    click(&mut app, &ctx, "Sign in");
    app.market.desk.settle();
    click(&mut app, &ctx, "Continue with GitHub");
    market::wait(&mut app, &ctx);
    assert!(visible(&mut app, &ctx).contains("WDJB-MJHT"));
    click(&mut app, &ctx, "Back");
    std::thread::sleep(Duration::from_millis(1200));
    market::wait(&mut app, &ctx);
    assert!(app.market.desk.session.is_none());
    assert!(place.asked("POST session").is_empty());
    assert!(visible(&mut app, &ctx).contains("Sign in"));
}

/// A benchmark in the library, as its author has it.
fn own(app: &App) {
    let pack = include_str!("../../../../catalog/listings/read-sql@1.json");
    let mut listing = Listing::decode(pack.as_bytes()).unwrap();
    listing.pack.name = "my-sql".into();
    let manifest = listing.pack.manifest.as_mut().unwrap();
    // As the editor fills them in.
    manifest.author = "Local author".into();
    manifest.source = "Original".into();
    manifest.license = "Private".into();
    manifest.selection = "Manual".into();
    listing.pack.seal().unwrap();
    app.home.add_pack(&listing.pack).unwrap();
}

#[test]
fn publishing_needs_every_field_and_both_confirmations() {
    let w = Workspace::new("publish");
    let ctx = test_context();
    let place = Place::new(Box::new(|what, _| match what {
        "GET index.json" => (200, index("someone")),
        "GET me" => (200, profile_of("ada").to_string()),
        "POST listings?terms=2026-12-22" => (
            201,
            json!({ "state": "waiting", "name": "my-sql", "version": "1" }).to_string(),
        ),
        other => panic!("{other}"),
    }));
    let mut app = visit(&place, &w, &ctx);
    own(&app);
    app.library.reread();
    app.market.desk.session = Some(session("ada"));
    click(&mut app, &ctx, "Publish a question set");
    market::wait(&mut app, &ctx);
    click(&mut app, &ctx, "Choose one from your library");
    click(&mut app, &ctx, "my-sql-1");
    let size = vec2(1160., 2200.);
    let shown = |app: &mut App| {
        frame_at(app, &ctx, size, vec![]);
        texts(frame_at(app, &ctx, size, vec![])).join("\n")
    };
    let form = shown(&mut app);
    assert!(form.contains("my-sql"), "{form}");
    // The name that everyone sees is proposed, and nothing is confirmed yet.
    assert!(form.contains("ada") && !form.contains("Give it a title"));
    assert!(!form.contains("Everyone can also read this"), "{form}");

    app.market.desk.settle();
    click(&mut app, &ctx, "Publish");
    let form = shown(&mut app);
    for text in [
        "Give it a title of 3 to 80",
        "Describe what it tests",
        "Add 1 to 5 different topics",
        "Required to publish.",
    ] {
        assert!(form.contains(text), "{text}: {form}");
    }
    app.status = None;
    type_under(&mut app, &ctx, "Title", "My SQL questions");
    let summary = "What a query returns, worked out by reading it.";
    let caption = "Description";
    type_under(&mut app, &ctx, caption, summary);
    type_under(
        &mut app,
        &ctx,
        "Topics, separated by commas",
        "SQL, Matemáticas, Big O",
    );
    click(&mut app, &ctx, "Publish");
    let form = shown(&mut app);
    assert!(!form.contains("Give it a title"), "{form}");
    // The accents go, and the page says what stands there instead.
    let named = "Shown in the marketplace as SQL, Mathematics, Big o.";
    assert!(form.contains(named), "{form}");
    assert!(place.asked("POST").is_empty(), "nobody has confirmed it");
    assert!(form.contains("I accept the terms of 127.0.0.1 of 22 Dec 2026."));
    // Whoever accepted earlier terms has not accepted these.
    app.market.desk.form.as_mut().unwrap().confirm("2026-12-01");
    click(&mut app, &ctx, "Publish");
    market::wait(&mut app, &ctx);
    assert!(place.asked("POST").is_empty(), "they accepted other terms");
    // Nor does a confirmation outlast the page.
    app.market.desk.form.as_mut().unwrap().confirm("2026-12-22");
    click(&mut app, &ctx, "Back");
    click(&mut app, &ctx, "Publish a question set");
    app.market.desk.settle();
    click(&mut app, &ctx, "Publish");
    market::wait(&mut app, &ctx);
    assert!(place.asked("POST").is_empty(), "the page was left");
    assert!(
        shown(&mut app).contains("My SQL questions"),
        "its words stay"
    );
    app.market.desk.form.as_mut().unwrap().confirm("2026-12-22");
    click(&mut app, &ctx, "Publish");
    market::wait(&mut app, &ctx);
    let status = app.status.clone().unwrap();
    assert!(!status.1 && status.0.contains("sent"), "{status:?}");
    assert_eq!(app.market.desk.view, Some(View::Account));

    let sent = place.asked("POST listings");
    assert_eq!(sent.len(), 1);
    let listing = Listing::decode(sent[0].2.as_bytes()).unwrap();
    assert_eq!(listing.title, "My SQL questions");
    assert_eq!(listing.tags, ["sql", "matematicas", "big-o"]);
    assert_eq!(listing.pack.families.len(), 18);
    let manifest = listing.pack.manifest.unwrap();
    assert_eq!(
        (manifest.author.as_str(), manifest.license.as_str()),
        ("ada", "CC-BY-4.0")
    );
}

#[test]
fn the_form_names_the_terms_that_the_file_keeps() {
    let w = Workspace::new("publish-terms");
    let ctx = test_context();
    let place = Place::new(Box::new(|what, _| match what {
        "GET index.json" => (200, index("someone")),
        "GET me" => (200, profile_of("ada").to_string()),
        "POST listings?terms=2026-12-22" => (
            201,
            json!({ "state": "waiting", "name": "read-sql", "version": "1" }).to_string(),
        ),
        other => panic!("{other}"),
    }));
    let mut app = visit(&place, &w, &ctx);
    app.market.desk.session = Some(session("ada"));
    let file = include_str!("../../../../catalog/listings/read-sql@1.json");
    app.publish(Listing::decode(file.as_bytes()).unwrap().pack);
    market::wait(&mut app, &ctx);
    app.market.desk.settle();
    let tall = vec2(1160., 2200.);
    let shown = |app: &mut App| {
        frame_at(app, &ctx, tall, vec![]);
        texts(frame_at(app, &ctx, tall, vec![])).join("\n")
    };
    let page = shown(&mut app);
    assert!(!page.contains("earlier terms"), "they are the same: {page}");
    // It says so before anything else is written.
    app.market.desk.form.as_mut().unwrap().license("CC0-1.0");
    let page = shown(&mut app);
    assert!(
        page.contains("The file also names its earlier terms, CC-BY-4.0."),
        "{page}"
    );
    let form = app.market.desk.form.as_mut().unwrap();
    form.describe("My SQL questions");
    form.confirm("2026-12-22");
    click(&mut app, &ctx, "Publish");
    market::wait(&mut app, &ctx);
    let sent = place.asked("POST listings")[0].2.clone();
    let entry = Listing::decode(sent.as_bytes()).unwrap();
    let entry = entry.entry(sent.as_bytes(), "2026-12-22").unwrap();
    assert_eq!(entry.earlier_terms.as_deref(), Some("CC-BY-4.0"));
}

#[test]
fn a_key_of_this_session_is_never_published() {
    const KEY: &str = "synthetic-0123456789abcdef";
    let w = Workspace::new("publish-key");
    let ctx = test_context();
    let place = Place::new(Box::new(|what, _| match what {
        "GET index.json" => (200, index("someone")),
        "GET me" => (200, profile_of("ada").to_string()),
        "POST listings?terms=2026-12-22" => (
            201,
            json!({ "state": "public", "name": "my-sql", "version": "1" }).to_string(),
        ),
        other => panic!("{other}"),
    }));
    let mut app = visit(&place, &w, &ctx);
    own(&app);
    let path = app.home.library().unwrap().remove(0);
    let mut pack = modelshot_engine::load_pack(&path).unwrap();
    // Nothing about its form says that it is one.
    let question = &mut pack.families[0].variants[0].prompt;
    question.push_str(&format!(" curl -H x-api-key:{KEY}"));
    pack.seal().unwrap();
    app.market.desk.session = Some(session("ada"));
    app.publish(pack);
    market::wait(&mut app, &ctx);
    app.market.desk.settle();
    let form = app.market.desk.form.as_mut().unwrap();
    form.describe("My SQL questions");
    form.confirm("2026-12-22");
    app.connections.enter(Provider::Anthropic, KEY);
    click(&mut app, &ctx, "Publish");
    market::wait(&mut app, &ctx);
    let (text, bad) = app.status.clone().unwrap();
    assert!(bad && text.contains("provider credential"), "{text}");
    assert!(place.asked("POST").is_empty());
    // Half a key is none, and nothing else keeps the form from being sent.
    app.connections.enter(Provider::Anthropic, "sy");
    click(&mut app, &ctx, "Publish");
    market::wait(&mut app, &ctx);
    assert_eq!(place.asked("POST").len(), 1, "{:?}", app.status);
}

/// Everywhere that a text is painted, from the top.
fn places(app: &mut App, ctx: &Context, wanted: &str) -> Vec<Pos2> {
    frame(app, ctx, vec![]);
    let output = frame(app, ctx, vec![]);
    let found = output.shapes.iter().filter_map(|s| match &s.shape {
        Shape::Text(t) if t.galley.text() == wanted => Some(t.visual_bounding_rect().center()),
        _ => None,
    });
    let mut found: Vec<_> = found.collect();
    found.sort_by(|a, b| a.y.total_cmp(&b.y));
    assert!(!found.is_empty(), "no {wanted:?}");
    found
}

#[test]
fn a_double_click_does_not_press_what_the_next_page_has_there() {
    let w = Workspace::new("double-click-account");
    let ctx = test_context();
    let place = Place::new(Box::new(|what, _| match what {
        "GET index.json" => (200, index("someone")),
        "GET me" => (200, profile_of("ada").to_string()),
        "DELETE session" => (200, "{}".into()),
        "POST login" => (500, "{}".into()),
        other => panic!("{other}"),
    }));
    let mut app = visit(&place, &w, &ctx);
    own(&app);
    let path = app.home.library().unwrap().remove(0);
    app.market.desk.session = Some(session("ada"));
    app.publish(modelshot_engine::load_pack(&path).unwrap());
    // Without the terms, nothing could be published yet.
    market::wait(&mut app, &ctx);
    app.market.desk.leave_page();

    // "Publish" is shorter and stands at the same end.
    let at = places(&mut app, &ctx, "Publish a question set")[0] + vec2(50., 0.);
    press_at(&mut app, &ctx, WINDOW, at);
    // The page is there before the second click comes.
    frame(&mut app, &ctx, vec![]);
    press_at(&mut app, &ctx, WINDOW, at);
    assert_eq!(app.market.desk.view, Some(View::Publish));
    assert!(app.status.is_none(), "{:?}", app.status);
    // It is a button like any other for whoever clicks there later.
    app.market.desk.settle();
    press_at(&mut app, &ctx, WINDOW, at);
    assert!(app.status.take().is_some());
    click(&mut app, &ctx, "Back");

    let at = places(&mut app, &ctx, "Your account")[0];
    press_at(&mut app, &ctx, WINDOW, at);
    frame(&mut app, &ctx, vec![]);
    press_at(&mut app, &ctx, WINDOW, at);
    assert_eq!(app.market.desk.view, Some(View::Account));
    assert!(app.market.desk.session.is_some() && app.market.desk.form.is_some());
    app.market.desk.settle();
    press_at(&mut app, &ctx, WINDOW, at);
    market::wait(&mut app, &ctx);
    assert!(app.market.desk.session.is_none());

    // Whoever is signed out reads first what the marketplace learns.
    app.market.desk.leave_page();
    let at = places(&mut app, &ctx, "Publish a question set")[0] + vec2(50., 0.);
    press_at(&mut app, &ctx, WINDOW, at);
    frame(&mut app, &ctx, vec![]);
    press_at(&mut app, &ctx, WINDOW, at);
    market::wait(&mut app, &ctx);
    assert!(visible(&mut app, &ctx).contains("Continue with GitHub"));
    assert!(place.asked("POST").is_empty());
}

#[test]
fn a_second_click_does_not_close_the_next_report() {
    let w = Workspace::new("double-click-report");
    let ctx = test_context();
    let closed = Arc::new(AtomicUsize::new(0));
    let now = closed.clone();
    let place = Place::new(Box::new(move |what, _| match what {
        "GET index.json" => (200, index("someone")),
        "GET me" => {
            let mut profile = profile_of("boss");
            profile["moderator"] = true.into();
            (200, profile.to_string())
        }
        "GET moderation" => {
            let reports = ["read-sql", "read-python", "extract-facts"];
            let report = |(i, name)| {
                json!({
                    "id": i, "name": name, "version": "1", "reason": "copied", "detail": "From a book.",
                    "login": null, "state": "public", "publisher_id": 8, "publisher": "eve",
                })
            };
            let reports = reports.into_iter().enumerate();
            let left: Vec<_> = reports
                .skip(now.load(Ordering::Relaxed))
                .map(report)
                .collect();
            (200, json!({ "waiting": [], "reports": left }).to_string())
        }
        "POST moderation" => {
            now.fetch_add(1, Ordering::Relaxed);
            (200, "{}".into())
        }
        other => panic!("{other}"),
    }));
    let mut app = visit(&place, &w, &ctx);
    app.market.desk.session = Some(session("boss"));
    app.market.desk.open(View::Moderation, &app.home);
    market::wait(&mut app, &ctx);
    app.market.desk.settle();
    let at = places(&mut app, &ctx, "Close the report")[0];
    press_at(&mut app, &ctx, WINDOW, at);
    // The answer and the new list are there before the second click comes.
    market::wait(&mut app, &ctx);
    assert_eq!(places(&mut app, &ctx, "Close the report")[0], at);
    press_at(&mut app, &ctx, WINDOW, at);
    market::wait(&mut app, &ctx);
    assert_eq!(closed.load(Ordering::Relaxed), 1);
    // Whoever has read the next one can close it.
    app.market.desk.settle();
    press_at(&mut app, &ctx, WINDOW, at);
    market::wait(&mut app, &ctx);
    assert_eq!(closed.load(Ordering::Relaxed), 2);
}

#[test]
fn ratings_and_reports_are_deleted_only_after_a_question() {
    let w = Workspace::new("delete-rating");
    let ctx = test_context();
    let given = Arc::new(Mutex::new(vec!["Read-SQL", "extract-facts", "read-python"]));
    let place = Place::new(Box::new(move |what, _| match what {
        "GET index.json" => (200, index("someone")),
        "GET me" => {
            let mut profile = profile_of("ada");
            let given = given.lock().unwrap();
            let rating =
                |name| json!({ "name": name, "stars": 4, "text": "", "hidden": false, "note": "" });
            profile["ratings"] = given.iter().map(rating).collect::<Vec<_>>().into();
            profile["reports"] = json!([{ "id": 5, "name": "read-sql", "version": "1", "reason": "wrong", "detail": "Question 3.", "closed_ms": null }]);
            (200, profile.to_string())
        }
        "DELETE reports/5" => (200, "{}".into()),
        other => {
            let name = other.strip_prefix("DELETE ratings/").expect(other);
            given.lock().unwrap().retain(|n| *n != name);
            (200, "{}".into())
        }
    }));
    let mut app = visit(&place, &w, &ctx);
    app.market.desk.session = Some(session("ada"));
    click(&mut app, &ctx, "Your account");
    market::wait(&mut app, &ctx);
    // The second click of a double click only asks the same again.
    let at = places(&mut app, &ctx, "Delete…")[0];
    press_at(&mut app, &ctx, WINDOW, at);
    market::wait(&mut app, &ctx);
    press_at(&mut app, &ctx, WINDOW, at);
    market::wait(&mut app, &ctx);
    assert!(place.asked("DELETE").is_empty());
    let page = visible(&mut app, &ctx);
    assert!(page.contains("Delete your rating of Read-SQL?"), "{page}");
    click(&mut app, &ctx, "Keep it");
    assert!(!visible(&mut app, &ctx).contains("Delete your rating"));
    assert!(place.asked("DELETE").is_empty());
    click(&mut app, &ctx, "Delete…");
    click(&mut app, &ctx, "Delete it");
    market::wait(&mut app, &ctx);
    let sent = place.asked("DELETE ratings");
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].0, "DELETE ratings/Read-SQL");
    let status = app.status.clone().unwrap().0;
    assert_eq!(status, "Your rating is deleted.");

    let at = places(&mut app, &ctx, "Delete…");
    assert_eq!(at.len(), 3, "two ratings and a report");
    press_at(&mut app, &ctx, WINDOW, at[2]);
    let page = visible(&mut app, &ctx);
    assert!(
        page.contains("Delete your report about read-sql 1?"),
        "{page}"
    );
    assert!(place.asked("DELETE reports").is_empty());
    click(&mut app, &ctx, "Delete it");
    market::wait(&mut app, &ctx);
    assert_eq!(place.asked("DELETE reports").len(), 1);
    // The list writes the name without capitals, and had 27 stars from 6 people.
    click(&mut app, &ctx, "Back");
    app.market.search("Reading SQL queries");
    let list = visible(&mut app, &ctx);
    assert!(list.contains("\n4.6\n5 ratings\n"), "{list}");
}

#[test]
fn the_page_of_a_benchmark_asks_before_it_deletes_a_rating() {
    let w = Workspace::new("delete-own-rating");
    let ctx = test_context();
    let place = Place::new(Box::new(|what, _| match what {
        "GET index.json" => (200, index("someone")),
        "GET ratings/read-sql" => (200, json!({ "ratings": [] }).to_string()),
        "GET me" => {
            let mut profile = profile_of("ada");
            profile["ratings"] = json!([{ "name": "read-sql", "stars": 4, "text": "Clear.", "hidden": false, "note": "" }]);
            (200, profile.to_string())
        }
        "PUT ratings/read-sql" | "DELETE ratings/read-sql" => (200, "{}".into()),
        other => panic!("{other}"),
    }));
    let mut app = visit(&place, &w, &ctx);
    app.market.desk.session = Some(session("ada"));
    click(&mut app, &ctx, "Reading SQL queries");
    market::wait(&mut app, &ctx);
    let tall = vec2(1160., 2600.);
    let asks = |app: &mut App| {
        frame_at(app, &ctx, tall, vec![]);
        let page = texts(frame_at(app, &ctx, tall, vec![])).join("\n");
        page.contains("Delete your rating of read-sql? This cannot be undone.")
    };
    // The second click of a double click only asks the same again.
    for _ in 0..2 {
        layout::press(&mut app, &ctx, "Delete…");
        assert!(asks(&mut app));
    }
    layout::press(&mut app, &ctx, "Keep it");
    assert!(!asks(&mut app));
    // Nor does the question wait for the next visit.
    layout::press(&mut app, &ctx, "Delete…");
    click(&mut app, &ctx, "Back");
    click(&mut app, &ctx, "Reading SQL queries");
    assert!(!asks(&mut app));
    market::wait(&mut app, &ctx);
    // Nor for a rating that is changing, or both would be sent at once.
    layout::press(&mut app, &ctx, "Delete…");
    let found = frame_at(&mut app, &ctx, tall, vec![]);
    let label = found.shapes.iter().find_map(|s| match &s.shape {
        Shape::Text(t) if t.galley.text() == "Your rating" => Some(t.visual_bounding_rect()),
        _ => None,
    });
    let second_star = label.unwrap().right_center() + vec2(8. + 1.5 * 28., 0.);
    press_at(&mut app, &ctx, tall, second_star);
    assert!(asks(&mut app));
    layout::press(&mut app, &ctx, "Change my rating");
    assert!(!asks(&mut app));
    market::wait(&mut app, &ctx);
    assert_eq!(place.asked("PUT ratings").len(), 1);
    assert!(place.asked("DELETE").is_empty());
    layout::press(&mut app, &ctx, "Delete…");
    layout::press(&mut app, &ctx, "Delete it");
    assert!(!asks(&mut app));
    market::wait(&mut app, &ctx);
    assert_eq!(place.asked("DELETE").len(), 1);
}

#[test]
fn a_rating_is_counted_at_once_and_a_report_needs_no_account() {
    let w = Workspace::new("rate");
    let ctx = test_context();
    let rated = std::sync::atomic::AtomicBool::new(false);
    let place = Place::new(Box::new(move |what, _| {
        let ada = rated.load(std::sync::atomic::Ordering::Relaxed);
        match what {
        "GET index.json" => (200, index("someone")),
        "GET me" => (200, profile_of("ada").to_string()),
        "GET ratings/read-sql" if ada => (
            200,
            json!({ "counts": [0, 0, 1, 5, 0], "ratings": [
                { "login": "grace", "stars": 4, "text": "Clear questions.", "written_ms": 1 },
                { "login": "ada", "stars": 3, "text": "", "written_ms": 2 },
            ]})
            .to_string(),
        ),
        "GET ratings/read-sql" => (
            200,
            json!({ "counts": [0, 0, 0, 5, 0], "ratings": [
                { "login": "grace", "stars": 4, "text": "Clear questions.\u{202e}", "written_ms": 1 },
                { "login": "../up", "stars": 4, "text": "Not a login", "written_ms": 1 },
                { "login": "bob", "stars": 9, "text": "Not a rating", "written_ms": 1 },
            ]})
            .to_string(),
        ),
        "PUT ratings/read-sql" => {
            rated.store(true, std::sync::atomic::Ordering::Relaxed);
            (200, "{}".into())
        }
        "POST reports" => (429, json!({ "error": "It is already reported." }).to_string()),
        other => panic!("{other}"),
    }
    }));
    let mut app = visit(&place, &w, &ctx);
    click(&mut app, &ctx, "Reading SQL queries");
    market::wait(&mut app, &ctx);
    let tall = vec2(1160., 2600.);
    let shown = |app: &mut App| {
        frame_at(app, &ctx, tall, vec![]);
        texts(frame_at(app, &ctx, tall, vec![])).join("\n")
    };
    let page = shown(&mut app);
    assert!(page.contains("Clear questions.\n"), "{page}");
    assert!(page.contains("Sign in to rate it") && !page.contains("Not a"));
    assert!(place.asked("GET ratings")[0].1.is_none());
    // The list still counts six. The page has the numbers of this moment.
    assert!(page.contains("\n4.0\n5 ratings\n"), "{page}");

    app.market.desk.session = Some(session("ada"));
    frame(&mut app, &ctx, vec![]);
    market::wait(&mut app, &ctx);
    let found = frame_at(&mut app, &ctx, tall, vec![]);
    let label = found.shapes.iter().find_map(|s| match &s.shape {
        Shape::Text(t) if t.galley.text() == "Rate it" => Some(t.visual_bounding_rect()),
        _ => None,
    });
    // The third star after the label.
    let at = label.unwrap().right_center() + vec2(8. + 2.5 * 28., 0.);
    press_at(&mut app, &ctx, tall, at);
    layout::press(&mut app, &ctx, "Publish my rating");
    market::wait(&mut app, &ctx);
    let sent = place.asked("PUT ratings");
    let body: Value = serde_json::from_str(&sent[0].2).unwrap();
    assert_eq!(body, json!({ "stars": 3, "text": "" }));
    assert!(shown(&mut app).contains("\n3.8\n6 ratings\n"));

    // Reading them never says who reads, unless a moderator does.
    let read = place.asked("GET ratings");
    assert!(read.len() > 1 && read.iter().all(|(_, session, _)| session.is_none()));

    app.market.desk.session = None;
    layout::press(&mut app, &ctx, "Report a problem");
    app.market.desk.complain("Question 3 has a wrong answer.");
    layout::press(&mut app, &ctx, "Send the report");
    market::wait(&mut app, &ctx);
    assert_eq!(
        app.status,
        Some(("It is already reported.".into(), true)),
        "the words of the marketplace"
    );
    let sent = place.asked("POST reports");
    let body: Value = serde_json::from_str(&sent[0].2).unwrap();
    assert_eq!((&body["name"], &sent[0].1), (&json!("read-sql"), &None));
}

#[test]
fn a_session_that_ended_leads_back_to_the_sign_in() {
    let w = Workspace::new("ended");
    let ctx = test_context();
    let place = Place::new(Box::new(|what, _| match what {
        "GET index.json" => (200, index("someone")),
        _ => (401, json!({ "error": "Sign in again." }).to_string()),
    }));
    let mut app = visit(&place, &w, &ctx);
    app.market.desk.session = Some(session("ada"));
    click(&mut app, &ctx, "Your account");
    market::wait(&mut app, &ctx);
    assert_eq!(app.market.desk.view, Some(View::SignIn));
    assert!(app.market.desk.session.is_none());
    assert!(visible(&mut app, &ctx).contains("Your session has ended"));
}

#[test]
fn a_deletion_without_an_answer_is_explained_where_one_signs_in() {
    let w = Workspace::new("deleted-unanswered");
    let ctx = test_context();
    // Whether the marketplace has carried it out.
    let gone = Arc::new(AtomicBool::new(false));
    let now = gone.clone();
    let place = Place::new(Box::new(move |what, _| match what {
        "GET index.json" => (200, index("someone")),
        "DELETE me" => (0, String::new()),
        "GET me" if now.load(Ordering::Relaxed) => {
            (401, json!({ "error": "Sign in again." }).to_string())
        }
        "GET me" => (200, profile_of("ada").to_string()),
        other => panic!("{other}"),
    }));
    let mut app = visit(&place, &w, &ctx);
    let warning = "Signing in would then make a new one.";
    let account = |app: &mut App| {
        app.navigate(Page::Marketplace);
        click(app, &ctx, "Your account");
        market::wait(app, &ctx);
    };
    app.market.desk.session = Some(session("ada"));
    account(&mut app);
    layout::press(&mut app, &ctx, "Delete your account");
    layout::press(&mut app, &ctx, "Delete my account…");
    layout::press(&mut app, &ctx, "Delete everything");
    market::wait(&mut app, &ctx);
    // It was not carried out, and the page has looked.
    assert_eq!(app.market.desk.view, Some(View::Account));
    let status = app.status.clone().unwrap().0;
    assert!(status.contains("may be deleted already"), "{status}");
    assert_eq!(place.asked("GET me").len(), 2);
    // So a session that ends later has nothing to do with it.
    gone.store(true, Ordering::Relaxed);
    account(&mut app);
    let page = visible(&mut app, &ctx);
    assert!(page.contains("Continue with GitHub"), "{page}");
    assert!(!page.contains(warning), "{page}");

    gone.store(false, Ordering::Relaxed);
    app.market.desk.session = Some(session("ada"));
    account(&mut app);
    layout::press(&mut app, &ctx, "Delete my account…");
    gone.store(true, Ordering::Relaxed);
    layout::press(&mut app, &ctx, "Delete everything");
    market::wait(&mut app, &ctx);
    assert_eq!(app.market.desk.view, Some(View::SignIn));
    let page = visible(&mut app, &ctx);
    assert!(page.contains(warning), "{page}");
    assert!(!page.contains("Sign in again."), "{page}");
    // It stays until someone signs in.
    app.navigate(Page::Marketplace);
    click(&mut app, &ctx, "Sign in");
    assert!(visible(&mut app, &ctx).contains(warning));
    app.market.desk.adopt(session("ada"));
    app.market.desk.session = None;
    assert!(!visible(&mut app, &ctx).contains(warning));
}

#[test]
fn a_change_without_an_answer_is_looked_up() {
    let w = Workspace::new("unanswered");
    let ctx = test_context();
    let rated = Arc::new(AtomicBool::new(false));
    let now = rated.clone();
    let place = Place::new(Box::new(move |what, _| match what {
        "GET index.json" => (200, index("someone")),
        "GET me" => {
            let mut profile = profile_of("boss");
            profile["moderator"] = true.into();
            if now.load(Ordering::Relaxed) {
                profile["ratings"] = json!([{ "name": "read-sql", "stars": 3, "text": "", "hidden": false, "note": "" }]);
            }
            (200, profile.to_string())
        }
        "GET ratings/read-sql" => {
            let mine =
                json!({ "account": 7, "login": "boss", "stars": 3, "text": "", "written_ms": 1 });
            let (ratings, count) = if now.load(Ordering::Relaxed) {
                (vec![mine], 1)
            } else {
                (vec![], 0)
            };
            let answer = json!({ "counts": [0, 0, count, 0, 0], "ratings": ratings });
            (200, answer.to_string())
        }
        "GET moderation" => {
            let report = json!({
                "id": 3, "name": "extract-facts", "version": "1", "reason": "copied", "detail": "From a book.",
                "login": null, "state": "public", "publisher_id": 8, "publisher": "eve",
            });
            (
                200,
                json!({ "waiting": [], "reports": [report] }).to_string(),
            )
        }
        // It is carried out, and only the answer is lost.
        "PUT ratings/read-sql" => {
            now.store(true, Ordering::Relaxed);
            (0, String::new())
        }
        "POST moderation" => (0, String::new()),
        other => panic!("{other}"),
    }));
    let mut app = visit(&place, &w, &ctx);
    app.market.desk.session = Some(session("boss"));
    click(&mut app, &ctx, "Reading SQL queries");
    market::wait(&mut app, &ctx);
    app.market.desk.opine(3, "");
    layout::press(&mut app, &ctx, "Publish my rating");
    market::wait(&mut app, &ctx);
    let (text, bad) = app.status.clone().unwrap();
    assert!(
        bad && text.contains("Look at your account before you try again."),
        "{text}"
    );
    let tall = vec2(1160., 2600.);
    frame_at(&mut app, &ctx, tall, vec![]);
    let page = texts(frame_at(&mut app, &ctx, tall, vec![])).join("\n");
    assert!(page.contains("Change my rating"), "{page}");
    // A single one has no average.
    assert!(page.contains("\n–\n1 rating\n"), "{page}");

    click(&mut app, &ctx, "Back");
    click(&mut app, &ctx, "Your account");
    market::wait(&mut app, &ctx);
    app.market.desk.settle();
    click(&mut app, &ctx, "Moderation");
    market::wait(&mut app, &ctx);
    let before = place.asked("GET moderation").len();
    app.market.desk.settle();
    layout::press(&mut app, &ctx, "Close the report");
    market::wait(&mut app, &ctx);
    let (text, bad) = app.status.clone().unwrap();
    assert!(bad && text.contains("Trying again does no harm."), "{text}");
    assert_eq!(place.asked("GET moderation").len(), before + 1);
}

#[test]
fn a_lost_answer_is_told_in_the_words_of_the_engine() {
    use modelshot_engine::{Error, account::Decision};
    let w = Workspace::new("lost-words");
    let home = w.app().home;
    let place = Place::new(Box::new(|_, _| (0, String::new())));
    let service = place.source.service().unwrap();
    let ada = session("ada");
    let decision = Decision::Ban { account: 8 };
    for (code, lost) in [
        ("unanswered", service.withdraw(&ada, "read-sql", "1")),
        ("unanswered-again", service.decide(&ada, &decision)),
        ("unanswered-delete", service.leave(&home, &ada)),
    ] {
        let Err(Error::Service(mut refusal)) = lost else {
            panic!("{lost:?}");
        };
        assert_eq!(refusal.code, code);
        let text = std::mem::replace(&mut refusal.text, "Only the engine knows it".into());
        assert_eq!(crate::refusals::told(&Error::Service(refusal)), text);
    }
}

#[test]
fn a_moderator_approves_only_the_file_that_was_read() {
    let w = Workspace::new("moderate");
    let ctx = test_context();
    let file = include_str!("../../../../catalog/listings/read-sql@1.json");
    let mut entry: Value = serde_json::from_str(&index("someone")).unwrap();
    let entry = entry["entries"].as_array_mut().unwrap();
    let mut entry = entry
        .iter()
        .find(|e| e["name"] == "read-sql")
        .unwrap()
        .clone();
    entry.as_object_mut().unwrap().remove("community");
    let sha256 = entry["sha256"].clone();
    let replaced = Arc::new(AtomicBool::new(false));
    let now = replaced.clone();
    let taken = Arc::new(AtomicBool::new(true));
    let title = taken.clone();
    let place = Place::new(Box::new(move |what, _| {
        let mut entry = entry.clone();
        if now.load(Ordering::Relaxed) {
            entry["sha256"] = "0".repeat(64).into();
        }
        match what {
        "GET index.json" => (200, index("someone")),
        "GET me" => {
            let mut profile = profile_of("boss");
            profile["moderator"] = true.into();
            (200, profile.to_string())
        }
        "GET moderation" => (
            200,
            json!({
                "waiting": [{ "entry": entry, "account": 7, "login": "ada", "sent_ms": 1 }],
                "reports": [
                    { "id": 3, "name": "extract-facts", "version": "1", "reason": "wrong", "detail": "Question 2.", "login": null, "state": "public", "publisher_id": 8, "publisher": "eve" },
                    { "id": 5, "name": "extract-facts", "version": "1", "reason": "copied", "detail": "From a book.", "login": "bob", "state": "public", "publisher_id": 8, "publisher": "eve" },
                ],
            })
            .to_string(),
        ),
        "GET listings/read-sql@1.json" => (200, file.into()),
        "POST moderation" if title.load(Ordering::Relaxed) => {
            let text = "Another question set already has this title. Choose another one.";
            (409, json!({ "error": text, "code": "title-taken" }).to_string())
        }
        "POST moderation" => (200, "{}".into()),
        other => panic!("{other}"),
    }
    }));
    let mut app = visit(&place, &w, &ctx);
    app.market.desk.session = Some(session("boss"));
    click(&mut app, &ctx, "Your account");
    market::wait(&mut app, &ctx);
    app.market.desk.settle();
    click(&mut app, &ctx, "Moderation");
    market::wait(&mut app, &ctx);

    app.market.desk.settle();
    click(&mut app, &ctx, "Approve");
    market::wait(&mut app, &ctx);
    assert!(place.asked("POST").is_empty(), "nobody has read it");
    click(&mut app, &ctx, "View all questions");
    market::wait(&mut app, &ctx);
    assert_eq!(app.page, Page::Library, "{:?}", app.status);
    click(&mut app, &ctx, "Back");
    assert_eq!(app.market.desk.view, Some(View::Moderation));
    // Its publisher sends another file before the decision.
    replaced.store(true, Ordering::Relaxed);
    click(&mut app, &ctx, "Refresh");
    market::wait(&mut app, &ctx);
    assert!(visible(&mut app, &ctx).contains("has changed it since you read it"));
    app.market.desk.settle();
    click(&mut app, &ctx, "Approve");
    market::wait(&mut app, &ctx);
    assert!(place.asked("POST").is_empty(), "nobody has read this one");
    replaced.store(false, Ordering::Relaxed);
    click(&mut app, &ctx, "Refresh");
    market::wait(&mut app, &ctx);
    app.market.desk.settle();
    click(&mut app, &ctx, "Approve");
    market::wait(&mut app, &ctx);
    // A moderator cannot choose another title, but can ask for one.
    let (text, bad) = app.status.clone().unwrap();
    assert!(bad && text.contains("Reject this one"), "{text}");
    taken.store(false, Ordering::Relaxed);
    app.market.desk.settle();
    click(&mut app, &ctx, "Approve");
    market::wait(&mut app, &ctx);
    app.market.desk.settle();
    layout::press(&mut app, &ctx, "Close the reports");
    market::wait(&mut app, &ctx);
    // Closing an account asks again.
    layout::press(&mut app, &ctx, "Close the account…");
    assert_eq!(place.asked("POST moderation").len(), 3);
    let page = visible(&mut app, &ctx);
    assert!(
        page.contains("can no longer take part. Modelshot cannot undo this."),
        "{page}"
    );
    layout::press(&mut app, &ctx, "Close the account");
    market::wait(&mut app, &ctx);
    let sent = place.asked("POST moderation");
    let sent: Vec<Value> = sent
        .iter()
        .map(|(_, _, body)| serde_json::from_str(body).unwrap())
        .collect();
    assert_eq!(
        sent,
        [
            json!({ "action": "approve", "name": "read-sql", "version": "1", "sha256": sha256 }),
            json!({ "action": "approve", "name": "read-sql", "version": "1", "sha256": sha256 }),
            json!({ "action": "close", "name": "extract-facts", "version": "1", "report": 5 }),
            json!({ "action": "ban", "account": 8 }),
        ]
    );
}

#[test]
fn an_ended_session_keeps_the_words_and_a_newer_one_goes_on() {
    let w = Workspace::new("ended-words");
    let ctx = test_context();
    let place = Place::new(Box::new(|what, _| match what {
        "GET index.json" => (200, index("someone")),
        "GET ratings/read-sql" => (200, json!({ "ratings": [] }).to_string()),
        "GET me" => (200, profile_of("ada").to_string()),
        _ => (401, json!({ "error": "Sign in again." }).to_string()),
    }));
    let mut app = visit(&place, &w, &ctx);
    app.market.desk.session = Some(session("ada"));
    click(&mut app, &ctx, "Reading SQL queries");
    market::wait(&mut app, &ctx);
    app.market.desk.opine(3, "Written with care.");
    layout::press(&mut app, &ctx, "Publish my rating");
    market::wait(&mut app, &ctx);
    assert!(app.market.desk.session.is_none());
    let status = app.status.clone().unwrap().0;
    assert!(status.contains("Your session has ended"), "{status}");

    // The same person signs in again, and their words are still there.
    app.market.desk.session = Some(session("ada"));
    market::wait(&mut app, &ctx);
    let tall = vec2(1160., 2600.);
    frame_at(&mut app, &ctx, tall, vec![]);
    let page = texts(frame_at(&mut app, &ctx, tall, vec![])).join("\n");
    assert!(page.contains("Written with care."), "{page}");

    // Someone has signed in again from the terminal in the meantime.
    let newer: Session =
        serde_json::from_value(json!({ "login": "ada", "token": "n".repeat(43) })).unwrap();
    let service = place.source.service().unwrap();
    service.keep(&app.home, &newer).unwrap();
    layout::press(&mut app, &ctx, "Publish my rating");
    market::wait(&mut app, &ctx);
    assert_eq!(service.session(&app.home).as_ref(), Some(&newer));
    assert_eq!(app.market.desk.session.as_ref(), Some(&newer));
    let sent = place.asked("PUT ratings");
    assert_eq!(sent.len(), 2);

    // A report with a session that has ended is refused as well.
    layout::press(&mut app, &ctx, "Report a problem");
    app.market.desk.complain("Question 3 has a wrong answer.");
    layout::press(&mut app, &ctx, "Send the report");
    market::wait(&mut app, &ctx);
    assert!(app.market.desk.session.is_none());
    frame_at(&mut app, &ctx, tall, vec![]);
    let page = texts(frame_at(&mut app, &ctx, tall, vec![])).join("\n");
    assert!(page.contains("Question 3 has a wrong answer."), "{page}");
    assert!(page.contains("You can send it without an account."));

    // Someone else signs in from the terminal. The words do not go out under
    // that name, and they do not disappear in silence.
    service.keep(&app.home, &session("grace")).unwrap();
    app.market.desk.open(View::Account, &app.home);
    assert_eq!(app.market.desk.session, Some(session("grace")));
    assert!(app.market.desk.unsent().is_empty());
    let told = "You are signed in as grace. What the other account had not sent yet was discarded.";
    market::wait(&mut app, &ctx);
    assert_eq!(app.status, Some((told.into(), false)));
}

#[test]
fn a_rating_and_a_report_wait_with_their_benchmark_and_leave_after_a_question() {
    let w = Workspace::new("unsent");
    let ctx = test_context();
    let place = Place::new(Box::new(|what, _| match what {
        "GET index.json" => (200, index("someone")),
        "GET me" => (200, profile_of("ada").to_string()),
        what if what.starts_with("GET ratings") => (200, json!({ "ratings": [] }).to_string()),
        "DELETE session" => (200, "{}".into()),
        other => panic!("{other}"),
    }));
    let mut app = visit(&place, &w, &ctx);
    app.market.desk.session = Some(session("ada"));
    let titles: Vec<String> = {
        let folder = include_str!("../../../../catalog/index.json");
        let index: Value = serde_json::from_str(folder).unwrap();
        let titles = index["entries"].as_array().unwrap().iter();
        titles
            .map(|e| e["title"].as_str().unwrap().into())
            .collect()
    };
    let other = titles.iter().find(|t| *t != "Reading SQL queries").unwrap();
    let tall = vec2(1160., 2600.);
    let shown = |app: &mut App| {
        frame_at(app, &ctx, tall, vec![]);
        texts(frame_at(app, &ctx, tall, vec![])).join("\n")
    };
    let open = |app: &mut App, title: &str| {
        app.navigate(Page::Marketplace);
        layout::press(app, &ctx, title);
        market::wait(app, &ctx);
    };
    open(&mut app, "Reading SQL queries");
    app.market.desk.opine(4, "Half a thought");
    layout::press(&mut app, &ctx, "Report a problem");
    app.market.desk.complain("Question 3 has a wrong answer.");

    open(&mut app, other);
    let page = shown(&mut app);
    assert!(!page.contains("Half a thought"), "{page}");
    assert!(!page.contains("Question 3"), "{page}");
    open(&mut app, "Reading SQL queries");
    let page = shown(&mut app);
    assert!(page.contains("Half a thought"), "{page}");
    assert!(page.contains("Question 3 has a wrong answer."), "{page}");
    let facts = ["You have an unsent rating.", "You have an unsent report."];
    assert_eq!(app.ends_with_window(), facts);

    app.navigate(Page::Marketplace);
    click(&mut app, &ctx, "Your account");
    market::wait(&mut app, &ctx);
    app.market.desk.settle();
    click(&mut app, &ctx, "Sign out");
    let page = visible(&mut app, &ctx);
    assert!(facts.iter().all(|fact| page.contains(fact)), "{page}");
    assert!(page.contains("Signing out discards everything unsent."));
    click(&mut app, &ctx, "Stay signed in");
    assert!(app.market.desk.session.is_some());
    assert_eq!(app.market.desk.unsent(), facts);
    assert!(!visible(&mut app, &ctx).contains("Signing out"));
    click(&mut app, &ctx, "Sign out");
    // The button of the question, under the one that asked it.
    layout::press(&mut app, &ctx, "Sign out");
    market::wait(&mut app, &ctx);
    assert!(app.market.desk.session.is_none() && app.market.desk.unsent().is_empty());
    assert_eq!(app.status, Some(("You are signed out.".into(), false)));
    assert_eq!(place.asked("DELETE session").len(), 1);
}

#[test]
fn the_words_of_one_person_are_never_sent_by_another() {
    let w = Workspace::new("other-person");
    let ctx = test_context();
    let place = Place::new(Box::new(|what, _| match what {
        "GET index.json" => (200, index("someone")),
        "GET ratings/read-sql" => (200, json!({ "ratings": [] }).to_string()),
        "GET me" => (200, profile_of("ada").to_string()),
        other => panic!("{other}"),
    }));
    let mut app = visit(&place, &w, &ctx);
    // Written by somebody without an account, who then signs in.
    click(&mut app, &ctx, "Reading SQL queries");
    market::wait(&mut app, &ctx);
    app.market.desk.complain("Written before.");
    frame(&mut app, &ctx, vec![]);
    app.market.desk.adopt(session("ada"));
    market::wait(&mut app, &ctx);
    app.market.desk.opine(2, "By ada.");
    assert_eq!(app.market.desk.unsent().len(), 2);
    frame(&mut app, &ctx, vec![]);
    app.market.desk.adopt(session("bob"));
    assert!(app.market.desk.unsent().is_empty());
}

#[test]
fn a_space_at_the_end_of_a_rating_stays_while_somebody_types() {
    let w = Workspace::new("rating-space");
    let ctx = test_context();
    let place = Place::new(Box::new(|what, _| match what {
        "GET index.json" => (200, index("someone")),
        "GET ratings/read-sql" => (200, json!({ "ratings": [] }).to_string()),
        "GET me" => {
            let mut profile = profile_of("ada");
            profile["ratings"] = json!([{ "name": "read-sql", "stars": 4, "text": "Clear.", "hidden": false, "note": "" }]);
            (200, profile.to_string())
        }
        other => panic!("{other}"),
    }));
    let mut app = visit(&place, &w, &ctx);
    app.market.desk.session = Some(session("ada"));
    click(&mut app, &ctx, "Reading SQL queries");
    market::wait(&mut app, &ctx);
    let tall = vec2(1160., 2600.);
    let output = frame_at(&mut app, &ctx, tall, vec![]);
    let field = text_place(&output, "Clear.").unwrap();
    press_at(&mut app, &ctx, tall, field.right_center() + vec2(4., 0.));
    for text in [" ", "But", " ", "short."] {
        frame_at(&mut app, &ctx, tall, vec![Input::Text(text.into())]);
        frame_at(&mut app, &ctx, tall, vec![]);
    }
    let page = texts(frame_at(&mut app, &ctx, tall, vec![])).join("\n");
    assert!(page.contains("Clear. But short."), "{page}");
}

#[test]
fn a_question_at_the_end_of_the_page_comes_into_view() {
    let w = Workspace::new("question-view");
    let ctx = test_context();
    let place = Place::new(Box::new(|what, _| match what {
        "GET index.json" => (200, index("someone")),
        "GET me" => {
            let mut profile = profile_of("ada");
            let given = |n: usize| json!({ "name": format!("set-{n}"), "stars": 4, "text": "", "hidden": false, "note": "" });
            profile["ratings"] = (0..14).map(given).collect::<Vec<_>>().into();
            profile["sessions"] = 2.into();
            (200, profile.to_string())
        }
        other => panic!("{other}"),
    }));
    let mut app = visit(&place, &w, &ctx);
    app.market.desk.session = Some(session("ada"));
    app.publish(
        modelshot_engine::load_pack(
            &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/dispatch.json"),
        )
        .unwrap(),
    );
    app.market.desk.form.as_mut().unwrap().entitle("Mine");
    app.market.desk.leave_page();
    click(&mut app, &ctx, "Your account");
    market::wait(&mut app, &ctx);
    app.market.desk.settle();
    // Down until the button is the last thing that shows.
    let mut at = None;
    for _ in 0..60 {
        turn_wheel(&mut app, &ctx, WINDOW, -30.);
        let output = frame(&mut app, &ctx, vec![]);
        at = text_place(&output, "Sign out everywhere").filter(|r| r.bottom() < WINDOW.y - 8.);
        if at.is_some() {
            break;
        }
    }
    press_at(&mut app, &ctx, WINDOW, at.unwrap().center());
    for _ in 0..30 {
        frame(&mut app, &ctx, vec![]);
    }
    let answer = place_of(&mut app, &ctx, "Stay signed in");
    assert!(answer.bottom() < WINDOW.y, "{answer:?}");
    // The other button of the page asks with the same words at its start.
    app.market.desk.settle();
    click(&mut app, &ctx, "Sign out");
    for _ in 0..30 {
        frame(&mut app, &ctx, vec![]);
    }
    let answer = place_of(&mut app, &ctx, "Stay signed in");
    assert!((60. ..WINDOW.y).contains(&answer.top()), "{answer:?}");
}

fn place_of(app: &mut App, ctx: &Context, wanted: &str) -> egui::Rect {
    let output = frame(app, ctx, vec![]);
    text_place(&output, wanted).unwrap_or_else(|| panic!("no {wanted:?}"))
}

#[test]
fn a_sign_in_from_the_terminal_needs_no_second_one() {
    let w = Workspace::new("from-terminal");
    let ctx = test_context();
    let place = Place::new(Box::new(|what, _| match what {
        "GET index.json" => (200, index("someone")),
        "GET me" => (200, profile_of("ada").to_string()),
        "DELETE session" => (200, "{}".into()),
        other => panic!("{other}"),
    }));
    let mut app = visit(&place, &w, &ctx);
    let service = place.source.service().unwrap();
    let ada = |letter: &str| -> Session {
        serde_json::from_value(json!({ "login": "ada", "token": letter.repeat(43) })).unwrap()
    };
    let leave = |app: &mut App| {
        app.market.desk.settle();
        click(app, &ctx, "Sign out");
        market::wait(app, &ctx);
        assert!(app.market.desk.session.is_none());
        app.navigate(Page::Marketplace);
    };
    service.keep(&app.home, &ada("a")).unwrap();
    click(&mut app, &ctx, "Sign in");
    market::wait(&mut app, &ctx);
    assert_eq!(app.market.desk.view, Some(View::Account));
    assert_eq!(app.market.desk.session, Some(ada("a")));
    assert_eq!(
        app.status,
        Some(("You are signed in as ada.".into(), false))
    );
    leave(&mut app);

    // The file of the session that has just ended does not count.
    service.keep(&app.home, &ada("a")).unwrap();
    click(&mut app, &ctx, "Sign in");
    assert_eq!(app.market.desk.view, Some(View::SignIn));
    // The page is open already.
    service.keep(&app.home, &ada("b")).unwrap();
    app.market.desk.settle();
    click(&mut app, &ctx, "Continue with GitHub");
    assert_eq!(app.market.desk.view, Some(View::Account));
    assert_eq!(
        app.status,
        Some(("You are signed in as ada.".into(), false))
    );
    market::wait(&mut app, &ctx);
    leave(&mut app);

    service.keep(&app.home, &ada("c")).unwrap();
    click(&mut app, &ctx, "Refresh");
    market::wait(&mut app, &ctx);
    assert_eq!(app.market.desk.session, Some(ada("c")));
    assert!(visible(&mut app, &ctx).contains("Your account"));
}

#[test]
fn a_second_attempt_takes_the_last_error_away() {
    let w = Workspace::new("again");
    let ctx = test_context();
    let answer = Arc::new(AtomicBool::new(false));
    let now = answer.clone();
    let tries = AtomicUsize::new(0);
    let place = Place::new(Box::new(move |what, _| match what {
        "GET index.json" => (200, index("someone")),
        "GET ratings/read-sql" => (200, json!({ "ratings": [] }).to_string()),
        "POST reports" if tries.fetch_add(1, Ordering::Relaxed) == 0 => {
            (429, json!({ "error": "Try again later." }).to_string())
        }
        "POST reports" => {
            while !now.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(2));
            }
            (200, "{}".into())
        }
        other => panic!("{other}"),
    }));
    let mut app = visit(&place, &w, &ctx);
    click(&mut app, &ctx, "Reading SQL queries");
    market::wait(&mut app, &ctx);
    layout::press(&mut app, &ctx, "Report a problem");
    app.market.desk.complain("Question 3 has a wrong answer.");
    layout::press(&mut app, &ctx, "Send the report");
    market::wait(&mut app, &ctx);
    assert_eq!(app.status, Some(("Try again later.".into(), true)));
    layout::press(&mut app, &ctx, "Send the report");
    assert_eq!(app.status, None);
    let tall = vec2(1160., 2600.);
    frame_at(&mut app, &ctx, tall, vec![]);
    let output = frame_at(&mut app, &ctx, tall, vec![]);
    // Nothing can be added that would be lost with the answer.
    let field = text_place(&output, "Question 3 has a wrong answer.").unwrap();
    let page = texts(output).join("\n");
    assert!(page.contains("Sending…"), "{page}");
    press_at(&mut app, &ctx, tall, field.center());
    assert!(!ctx.text_edit_focused());
    answer.store(true, Ordering::Relaxed);
    market::wait(&mut app, &ctx);
    assert!(!app.status.clone().unwrap().1);
    assert!(app.market.desk.unsent().is_empty());
}

#[test]
fn withdrawing_a_version_says_that_others_are_left() {
    let w = Workspace::new("withdraw");
    let ctx = test_context();
    let place = Place::new(Box::new(|what, _| match what {
        "GET index.json" => (200, index("someone")),
        "GET me" => {
            let mut profile = profile_of("ada");
            // One benchmark, although its versions write it differently.
            let mine = |name, version| json!({ "name": name, "version": version, "title": "My SQL", "state": "public", "note": "" });
            profile["listings"] = json!([mine("My-SQL", "2"), mine("my-sql", "1")]);
            (200, profile.to_string())
        }
        "DELETE listings/My-SQL@2.json" => (200, "{}".into()),
        other => panic!("{other}"),
    }));
    let mut app = visit(&place, &w, &ctx);
    app.market.desk.session = Some(session("ada"));
    click(&mut app, &ctx, "Your account");
    market::wait(&mut app, &ctx);
    click(&mut app, &ctx, "Withdraw…");
    click(&mut app, &ctx, "Withdraw it");
    market::wait(&mut app, &ctx);
    let status = app.status.clone().unwrap().0;
    assert!(
        status.contains("Other versions of it still are."),
        "{status}"
    );
}

#[test]
fn a_hidden_rating_says_why_and_only_loses_its_text() {
    let w = Workspace::new("hidden-rating");
    let ctx = test_context();
    let place = Place::new(Box::new(|what, _| match what {
        "GET index.json" => (200, index("someone")),
        "GET ratings/read-sql" => (
            200,
            json!({ "counts": [0, 0, 0, 3, 3], "ratings": [
                { "login": "grace", "stars": 4, "text": "", "written_ms": 1 },
                { "login": "bob", "stars": 5, "text": "", "written_ms": 1 },
            ]})
            .to_string(),
        ),
        "GET me" => {
            let mut profile = profile_of("ada");
            // The same benchmark, whatever the capitals of its first version.
            profile["ratings"] = json!([{
                "name": "Read-SQL", "stars": 1, "text": "Rude words.", "hidden": true, "note": "It insults someone.",
            }]);
            (200, profile.to_string())
        }
        "DELETE ratings/read-sql" => (200, "{}".into()),
        other => panic!("{other}"),
    }));
    let mut app = visit(&place, &w, &ctx);
    app.market.desk.session = Some(session("ada"));
    click(&mut app, &ctx, "Reading SQL queries");
    market::wait(&mut app, &ctx);
    let tall = vec2(1160., 2600.);
    frame_at(&mut app, &ctx, tall, vec![]);
    let page = texts(frame_at(&mut app, &ctx, tall, vec![])).join("\n");
    assert!(page.contains("It insults someone."), "{page}");
    assert!(!page.contains("Change my rating") && page.contains("\n4.5\n6 ratings\n"));
    layout::press(&mut app, &ctx, "Delete comment…");
    market::wait(&mut app, &ctx);
    assert!(place.asked("DELETE").is_empty(), "it asks first");
    layout::press(&mut app, &ctx, "Delete it");
    market::wait(&mut app, &ctx);
    assert_eq!(place.asked("DELETE ratings").len(), 1);
    let status = app.status.clone().unwrap().0;
    assert_eq!(status, "Your comment is deleted.");
    // It never counted, so the average stays.
    frame_at(&mut app, &ctx, tall, vec![]);
    let page = texts(frame_at(&mut app, &ctx, tall, vec![])).join("\n");
    assert!(page.contains("\n4.5\n6 ratings\n"), "{page}");
}

#[test]
fn signing_out_everywhere_can_be_tried_again() {
    let w = Workspace::new("everywhere");
    let ctx = test_context();
    let down = Arc::new(AtomicBool::new(true));
    let now = down.clone();
    let mute = Arc::new(AtomicBool::new(false));
    let lost = mute.clone();
    let place = Place::new(Box::new(move |what, _| match what {
        "GET index.json" => (200, index("someone")),
        "DELETE session?everywhere=1" if lost.load(Ordering::Relaxed) => (0, String::new()),
        "GET me" => {
            let mut profile = profile_of("ada");
            profile["sessions"] = 2.into();
            (200, profile.to_string())
        }
        "DELETE session?everywhere=1" if now.load(Ordering::Relaxed) => {
            let text = "Something went wrong here. Try again later.";
            (500, json!({ "error": text, "code": "failed" }).to_string())
        }
        "DELETE session?everywhere=1" => (200, "{}".into()),
        other => panic!("{other}"),
    }));
    let mut app = visit(&place, &w, &ctx);
    let service = place.source.service().unwrap();
    service.keep(&app.home, &session("ada")).unwrap();
    app.market.desk.session = Some(session("ada"));
    click(&mut app, &ctx, "Your account");
    market::wait(&mut app, &ctx);
    layout::press(&mut app, &ctx, "Sign out everywhere");
    market::wait(&mut app, &ctx);
    let (text, bad) = app.status.clone().unwrap();
    assert!(
        bad && text.contains("other computers are still signed in"),
        "{text}"
    );
    assert!(app.market.desk.session.is_some() && service.session(&app.home).is_some());

    // Without an answer nobody knows that, and the account is read again.
    mute.store(true, Ordering::Relaxed);
    let before = place.asked("GET me").len();
    layout::press(&mut app, &ctx, "Sign out everywhere");
    market::wait(&mut app, &ctx);
    let (text, bad) = app.status.clone().unwrap();
    assert!(bad && !text.contains("still signed in"), "{text}");
    assert!(text.starts_with("The answer did not arrive"), "{text}");
    assert_eq!(place.asked("GET me").len(), before + 1);
    mute.store(false, Ordering::Relaxed);

    down.store(false, Ordering::Relaxed);
    layout::press(&mut app, &ctx, "Sign out everywhere");
    market::wait(&mut app, &ctx);
    let (text, bad) = app.status.clone().unwrap();
    assert!(!bad && text.contains("on every computer"), "{text}");
    assert!(app.market.desk.session.is_none() && service.session(&app.home).is_none());
}

#[test]
fn hiding_answers_the_reports_with_one_decision() {
    let w = Workspace::new("hide-all");
    let ctx = test_context();
    let index_page: Value = serde_json::from_str(&index("someone")).unwrap();
    let mut entry = index_page["entries"][0].clone();
    entry.as_object_mut().unwrap().remove("community");
    let waiting = json!({ "entry": entry, "account": 7, "login": "ada", "sent_ms": 1 });
    let reported = Arc::new(AtomicBool::new(true));
    let now = reported.clone();
    let place = Place::new(Box::new(move |what, body| match what {
        "GET index.json" => (200, index("someone")),
        "GET me" => {
            let mut profile = profile_of("boss");
            profile["moderator"] = true.into();
            (200, profile.to_string())
        }
        "GET moderation" => {
            let report = json!({
                "id": 3, "name": "extract-facts", "version": "1", "reason": "copied", "detail": "From a book.",
                "login": null, "state": "public", "publisher_id": 8, "publisher": "eve",
            });
            let reports: &[Value] = if now.load(Ordering::Relaxed) {
                &[report]
            } else {
                &[]
            };
            (
                200,
                json!({ "waiting": [waiting], "reports": reports }).to_string(),
            )
        }
        "GET ratings/read-sql" => {
            let rating = json!({ "account": 9, "login": "bob", "stars": 1, "text": "Spam.", "written_ms": 1 });
            (200, json!({ "ratings": [rating] }).to_string())
        }
        // Whatever hides a version closes the reports about it as well.
        "POST moderation" if now.swap(false, Ordering::Relaxed) => (200, "{}".into()),
        "POST moderation" => {
            let text = format!("Nothing is left to decide: {body}");
            (409, json!({ "error": text, "code": "decided" }).to_string())
        }
        other => panic!("{other}"),
    }));
    let mut app = visit(&place, &w, &ctx);
    app.market.desk.session = Some(session("boss"));
    click(&mut app, &ctx, "Your account");
    market::wait(&mut app, &ctx);
    app.market.desk.settle();
    click(&mut app, &ctx, "Moderation");
    market::wait(&mut app, &ctx);
    layout::press(&mut app, &ctx, "Reject…");
    let refusal = app.market.desk.refusals.last_mut().unwrap();
    refusal.explain("It is not finished.");
    layout::press(&mut app, &ctx, "Hide it…");
    let page = visible(&mut app, &ctx);
    assert!(page.contains("It is not finished."), "{page}");
    assert!(page.contains("Modelshot cannot undo this."), "{page}");
    assert!(page.contains("only as a new version"), "{page}");
    layout::press(&mut app, &ctx, "Hide every version");
    assert!(place.asked("POST").is_empty(), "it needs a reason");
    let refusal = app.market.desk.refusals.last_mut().unwrap();
    refusal.explain("It copies a book.");
    // The reason is still there after a look at another page.
    click(&mut app, &ctx, "Back");
    market::wait(&mut app, &ctx);
    app.market.desk.settle();
    click(&mut app, &ctx, "Moderation");
    market::wait(&mut app, &ctx);
    assert!(visible(&mut app, &ctx).contains("It copies a book."));
    layout::press(&mut app, &ctx, "Hide every version");
    market::wait(&mut app, &ctx);
    let page = visible(&mut app, &ctx);
    assert!(page.contains("Nothing is reported."), "{page}");
    assert!(app.status.is_none(), "{:?}", app.status);
    // The reason for the other one is still there, and not lost in silence.
    assert!(page.contains("It is not finished."), "{page}");
    let begun = ["You have an unsent moderation reason."];
    assert_eq!(app.market.desk.unsent(), begun);
    layout::press(&mut app, &ctx, "Cancel");
    assert!(app.market.desk.unsent().is_empty());

    // Closing the account answers them, too.
    reported.store(true, Ordering::Relaxed);
    click(&mut app, &ctx, "Refresh");
    market::wait(&mut app, &ctx);
    layout::press(&mut app, &ctx, "Close the account…");
    layout::press(&mut app, &ctx, "Close the account");
    market::wait(&mut app, &ctx);
    let page = visible(&mut app, &ctx);
    assert!(page.contains("Nothing is reported."), "{page}");
    assert!(app.status.is_none(), "{:?}", app.status);
    let sent = place.asked("POST moderation");
    let sent: Vec<Value> = sent
        .iter()
        .map(|(_, _, body)| serde_json::from_str(body).unwrap())
        .collect();
    assert_eq!(
        sent,
        [
            json!({ "action": "hide", "name": "extract-facts", "note": "It copies a book." }),
            json!({ "action": "ban", "account": 8 }),
        ]
    );

    // To hide a rating, the marketplace has to know who asks for them.
    app.navigate(Page::Marketplace);
    app.market.desk.leave_page();
    click(&mut app, &ctx, "Reading SQL queries");
    market::wait(&mut app, &ctx);
    assert!(place.asked("GET ratings").last().unwrap().1.is_some());
}

#[test]
fn a_reason_waits_for_the_moderator_who_wrote_it() {
    let w = Workspace::new("reason-author");
    let ctx = test_context();
    let ended = Arc::new(AtomicBool::new(false));
    let now = ended.clone();
    let place = Place::new(Box::new(move |what, _| match what {
        "GET index.json" => (200, index("someone")),
        "GET me" => {
            let mut profile = profile_of("boss");
            profile["moderator"] = true.into();
            (200, profile.to_string())
        }
        "GET moderation" => {
            let report = |id: u64, name: &str| {
                json!({
                    "id": id, "name": name, "version": "1", "reason": "copied", "detail": "From a book.",
                    "login": null, "state": "public", "publisher_id": 8, "publisher": "eve",
                })
            };
            let reports = [report(3, "extract-facts"), report(4, "read-sql")];
            (
                200,
                json!({ "waiting": [], "reports": reports }).to_string(),
            )
        }
        "POST moderation" if now.load(Ordering::Relaxed) => {
            (401, json!({ "error": "Sign in again." }).to_string())
        }
        "POST moderation" => (200, "{}".into()),
        other => panic!("{other}"),
    }));
    let mut app = visit(&place, &w, &ctx);
    app.market.desk.session = Some(session("boss"));
    let moderate = |app: &mut App| {
        let App { market, home, .. } = app;
        market.desk.open(View::Moderation, home);
        market::wait(app, &ctx);
        app.market.desk.settle();
    };
    moderate(&mut app);

    // Two reports of one publisher ask about the account only where asked.
    let tall = vec2(1160., 2600.);
    let output = frame_at(&mut app, &ctx, tall, vec![]);
    let button = text_place(&output, "Close the account…").unwrap();
    press_at(&mut app, &ctx, tall, button.center());
    let page = texts(frame_at(&mut app, &ctx, tall, vec![]));
    let times = |text: &str| page.iter().filter(|t| *t == text).count();
    assert_eq!(
        (times("Close the account"), times("Close the account…")),
        (1, 1)
    );

    layout::press(&mut app, &ctx, "Hide it…");
    let refusal = app.market.desk.refusals.last_mut().unwrap();
    refusal.explain("It copies a book.");
    ended.store(true, Ordering::Relaxed);
    layout::press(&mut app, &ctx, "Hide version 1");
    market::wait(&mut app, &ctx);
    assert_eq!(place.asked("POST moderation").len(), 1);
    assert!(app.market.desk.session.is_none());
    ended.store(false, Ordering::Relaxed);
    // The same moderator goes on with it, also after another decision.
    app.market.desk.adopt(session("boss"));
    moderate(&mut app);
    layout::press(&mut app, &ctx, "Close the report");
    market::wait(&mut app, &ctx);
    assert_eq!(place.asked("POST moderation").len(), 2);
    assert!(visible(&mut app, &ctx).contains("It copies a book."));
    // Nobody else gets it.
    app.market.desk.adopt(session("bob"));
    assert!(app.market.desk.refusals.is_empty() && app.market.desk.unsent().is_empty());
}

#[test]
fn whoever_is_no_moderator_gets_their_account_and_no_refusal() {
    let w = Workspace::new("no-moderator");
    let ctx = test_context();
    let place = Place::new(Box::new(|what, _| match what {
        "GET index.json" => (200, index("someone")),
        "GET me" => (200, profile_of("bob").to_string()),
        "GET moderation" => {
            let error = "Only moderators can do this.";
            (
                403,
                json!({ "error": error, "code": "moderators" }).to_string(),
            )
        }
        other => panic!("{other}"),
    }));
    let mut app = visit(&place, &w, &ctx);
    app.market.desk.session = Some(session("bob"));
    let App { market, home, .. } = &mut app;
    market.desk.open(View::Moderation, home);
    market::wait(&mut app, &ctx);
    let page = visible(&mut app, &ctx);
    assert_eq!(app.market.desk.view, Some(View::Account), "{page}");
    assert!(!page.contains("not available"), "{page}");
    // Nor does the refusal keep the page from reading itself again.
    assert!(app.market.desk.problem.is_none());
}

#[test]
fn a_report_without_words_does_not_pass_its_choices_on() {
    let w = Workspace::new("report-choices");
    let ctx = test_context();
    let place = Place::new(Box::new(|what, _| match what {
        "GET index.json" => (200, index("someone")),
        "GET ratings/read-sql" => (200, json!({ "ratings": [] }).to_string()),
        "GET me" => (200, profile_of("ada").to_string()),
        other => panic!("{other}"),
    }));
    let mut app = visit(&place, &w, &ctx);
    app.market.desk.session = Some(session("bob"));
    click(&mut app, &ctx, "Reading SQL queries");
    market::wait(&mut app, &ctx);
    layout::press(&mut app, &ctx, "Report a problem");
    let tall = vec2(1160., 2600.);
    let shown = |app: &mut App| {
        frame_at(app, &ctx, tall, vec![]);
        texts(frame_at(app, &ctx, tall, vec![])).join("\n")
    };
    let before = shown(&mut app);
    layout::press(&mut app, &ctx, "Send it with my GitHub name");
    layout::press(&mut app, &ctx, REASONS[0].1);
    layout::press(&mut app, &ctx, REASONS[1].1);
    assert_ne!(shown(&mut app), before);
    // The session of bob ends, and then ada signs in at the same place.
    app.market.desk.session = None;
    frame(&mut app, &ctx, vec![]);
    app.market.desk.adopt(session("ada"));
    market::wait(&mut app, &ctx);
    let page = shown(&mut app);
    let named = "Only the moderators read it and see your name.";
    assert!(before.contains(named) && page.contains(named), "{page}");
    assert!(page.contains(REASONS[0].1), "{page}");
}

#[test]
fn forms_stay_with_their_benchmark_and_their_author() {
    let w = Workspace::new("forms");
    let mut app = w.app();
    own(&app);
    let files = app.home.library().unwrap();
    let pack = modelshot_engine::load_pack(&files[0]).unwrap();
    let mut other = pack.clone();
    other.name = "other-sql".into();
    other.seal().unwrap();
    let desk = &mut app.market.desk;
    // Without an account, the name that everyone sees is still open.
    desk.choose(pack.clone(), None);
    desk.form.as_mut().unwrap().entitle("My questions");
    desk.choose(other, None);
    assert_eq!(desk.form.as_ref().unwrap().facts(), ("", ""));
    desk.choose(pack.clone(), None);
    assert_eq!(desk.form.as_ref().unwrap().facts(), ("My questions", ""));
    desk.adopt(session("ada"));
    assert_eq!(desk.form.as_ref().unwrap().facts(), ("My questions", "ada"));
    // The same person signs in again, and then someone else.
    desk.adopt(session("ada"));
    assert!(desk.form.is_some());
    desk.adopt(session("bob"));
    assert!(desk.form.is_none());
    desk.choose(pack, None);
    assert_eq!(desk.form.as_ref().unwrap().facts(), ("", "bob"));
}

#[test]
fn two_edits_of_one_version_can_be_told_apart() {
    let w = Workspace::new("edits");
    let app = w.app();
    own(&app);
    let files = app.home.library().unwrap();
    let mut pack = modelshot_engine::load_pack(&files[0]).unwrap();
    pack.families.pop();
    pack.manifest.as_mut().unwrap().ids.pop();
    pack.seal().unwrap();
    app.home.add_pack(&pack).unwrap();
    let files = app.home.library().unwrap();
    assert_eq!(files.len(), 2);
    let labels: Vec<_> = files
        .iter()
        .map(|f| crate::community::told_apart(f, &files))
        .collect();
    assert_ne!(labels[0], labels[1]);
    assert!(
        labels.iter().all(|l| l.starts_with("my-sql-1, saved ")),
        "{labels:?}"
    );
    let one = crate::community::told_apart(&files[0], &files[..1]);
    assert_eq!(one, "my-sql-1");
}

/// An account with something in every state, without a connection behind it.
pub fn crowded(app: &mut App, view: View) {
    market::crowded(app);
    let nobody = Source::parse("http://127.0.0.1:9/v1").unwrap();
    app.market.source = Some(nobody.clone());
    let desk = &mut app.market.desk;
    desk.connect(nobody.service(), &app.home);
    let login = "a-login-with-thirty-nine-characters-abc";
    desk.session = Some(session(login));
    let mut profile = profile_of(login);
    profile["moderator"] = true.into();
    profile["banned"] = true.into();
    profile["sessions"] = 3.into();
    let name = "a-name-of-sixty-four-characters-that-fills-the-room-it-has-abcde";
    let long = "Longwordswithoutspaces and others ".repeat(14);
    let states = ["waiting", "public", "hidden", "withdrawn"];
    profile["listings"] = states
        .map(|state| json!({ "name": name, "version": name, "title": "Wide title ".repeat(7), "state": state, "note": long }))
        .to_vec()
        .into();
    profile["ratings"] =
        json!([{ "name": name, "stars": 4, "text": long, "hidden": true, "note": long }]);
    profile["reports"] = json!([
        { "id": 1, "name": name, "version": name, "reason": "other", "detail": long, "closed_ms": null },
        { "id": 2, "name": name, "version": name, "reason": "other", "detail": long, "closed_ms": 1 },
    ]);
    let entry = serde_json::to_value(app.market.first()).unwrap();
    let report = |id: u64, state: &str, publisher: Value| json!({ "id": id, "name": name, "version": state, "reason": "copied", "detail": long, "login": login, "state": state, "publisher_id": 8, "publisher": publisher });
    let pending = json!({
        "waiting": [{ "entry": entry, "account": 7, "login": login }],
        "reports": [report(1, "public", login.into()), report(2, "public", login.into()), report(3, "hidden", Value::Null)],
    });
    let desk = &mut app.market.desk;
    desk.profile = Some(serde_json::from_value::<Profile>(profile).unwrap());
    desk.pending = Some(serde_json::from_value::<Pending>(pending).unwrap());
    desk.view = Some(view);
    app.page = Page::Marketplace;
}
