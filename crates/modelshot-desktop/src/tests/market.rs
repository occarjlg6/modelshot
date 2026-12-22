//! The marketplace read from the folder in this repository, or from an
//! address on this computer where nobody listens. Nothing is sent out.
use super::*;
use modelshot_core::listing::Community;
use modelshot_engine::catalog::Source;

/// The catalog of this repository, which is also what the project publishes.
pub fn shelf() -> Source {
    Source::parse(concat!(env!("CARGO_MANIFEST_DIR"), "/../../catalog")).unwrap()
}

/// Draw frames until no worker is left.
pub fn wait(app: &mut App, ctx: &Context) {
    let expiry = Instant::now() + Duration::from_secs(20);
    loop {
        frame(app, ctx, vec![]);
        if !app.market.busy() {
            break;
        }
        assert!(Instant::now() < expiry, "the worker never finished");
        std::thread::sleep(Duration::from_millis(5));
    }
    frame(app, ctx, vec![]);
}

pub fn visit(app: &mut App, ctx: &Context) {
    app.market.source = Some(shelf());
    app.navigate(Page::Marketplace);
    wait(app, ctx);
}

/// A description that uses all the room it is allowed, in a marketplace with
/// accounts.
pub fn crowded(app: &mut App) {
    let catalog = app.market.catalog.as_mut().unwrap();
    catalog.accounts = true;
    catalog.skipped = 3;
    for (i, entry) in catalog.entries.iter_mut().enumerate() {
        entry.title = format!("{i} {}", "Wide title ".repeat(7)).trim().into();
        entry.summary = "Longwordswithoutspaces ".repeat(12).trim().into();
        entry.author = "Somebody with a long name and many credits "
            .repeat(4)
            .trim()
            .into();
        entry.tags = (0..5)
            .map(|n| format!("a-topic-of-twenty-four-{n}"))
            .collect();
        entry.levels = [1, entry.questions - 2, 1];
        entry.grading = ["exact", "json-fields", "final-answer", "written"]
            .map(Into::into)
            .into();
        entry.community = Some(Community {
            publisher: "a-login-with-thirty-nine-characters-abc".into(),
            downloads: 1_234_567,
            ratings: 1_234,
            stars: 5_555,
        });
        assert!(entry.sane(), "{entry:?}");
    }
}

#[test]
fn a_benchmark_is_found_read_downloaded_and_used() {
    let w = Workspace::new("market");
    let mut app = w.app();
    let ctx = test_context();
    visit(&mut app, &ctx);
    let list = visible(&mut app, &ctx);
    for text in ["Reading SQL queries", "18 questions", "Spanish", "GitHub"] {
        assert_eq!(list.contains(text), text != "GitHub", "{text}: {list}");
    }
    app.market.search("matematicas numeros");
    let found = visible(&mut app, &ctx);
    assert!(
        found.contains("Problemas cotidianos con números"),
        "{found}"
    );
    assert!(!found.contains("Reading SQL queries"));
    app.market.search("no such thing");
    assert!(visible(&mut app, &ctx).contains("Nothing matches"));
    click(&mut app, &ctx, "Clear the filters");

    click(&mut app, &ctx, "Reading SQL queries");
    let entry = visible(&mut app, &ctx);
    for text in ["First question", "CC-BY-4.0", "Final answer", "Download"] {
        assert!(entry.contains(text), "{text}: {entry}");
    }

    // Reading the questions keeps nothing, and Back returns here.
    click(&mut app, &ctx, "Read all questions");
    wait(&mut app, &ctx);
    assert_eq!(app.page, Page::Library, "{:?}", app.status);
    assert!(visible(&mut app, &ctx).contains("read-sql"));
    assert!(app.home.library().unwrap().is_empty());
    click(&mut app, &ctx, "Back");
    assert_eq!(app.page, Page::Marketplace);

    click(&mut app, &ctx, "Download");
    wait(&mut app, &ctx);
    assert_eq!(app.page, Page::Marketplace);
    assert_eq!(app.home.library().unwrap().len(), 1);
    let saved = visible(&mut app, &ctx);
    assert!(saved.contains("In your library") && !saved.contains("Download\n"));
    app.status = None;

    app.editor.consent = true;
    click(&mut app, &ctx, "Use in new snapshot");
    assert_eq!(app.page, Page::New);
    assert!(
        !app.editor.consent,
        "no permission travels with a benchmark"
    );
    let pack = app.editor.settings.pack.as_ref().unwrap();
    assert_eq!((pack.name.as_str(), pack.families.len()), ("read-sql", 18));
    assert!(app.job.is_none() && app.history.entries.is_empty());
}

#[test]
fn a_list_without_a_connection_says_so_and_keeps_the_last_one() {
    let w = Workspace::new("market-offline");
    let mut app = w.app();
    let ctx = test_context();
    // Nothing is read before someone opens the page.
    let nobody = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", nobody.local_addr().unwrap());
    drop(nobody);
    app.market.source = Some(Source::parse(&address).unwrap());
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![]);
    }
    assert!(!app.market.busy());
    app.navigate(Page::Marketplace);
    wait(&mut app, &ctx);
    let page = visible(&mut app, &ctx);
    assert!(page.contains("The marketplace is not available"), "{page}");
    assert!(page.contains("Check your internet connection"), "{page}");
    // One failure is not repeated until someone asks for it.
    frame(&mut app, &ctx, vec![]);
    assert!(!app.market.busy());

    app.market = Default::default();
    visit(&mut app, &ctx);
    app.market.source = Some(Source::parse(&address).unwrap());
    click(&mut app, &ctx, "Refresh");
    wait(&mut app, &ctx);
    let page = visible(&mut app, &ctx);
    assert!(page.contains("This list was read just now."), "{page}");
    assert!(page.contains("Reading Python code"), "{page}");
}

#[test]
fn a_damaged_download_is_reported_and_never_saved() {
    let w = Workspace::new("market-damaged");
    let mut app = w.app();
    let ctx = test_context();
    visit(&mut app, &ctx);
    click(&mut app, &ctx, "Reading SQL queries");
    app.market.open.as_mut().unwrap().sha256 = "0".repeat(64);
    click(&mut app, &ctx, "Download");
    wait(&mut app, &ctx);
    let (text, error) = app.status.clone().unwrap();
    assert!(
        error && text.contains("differs from the one in the list"),
        "{text}"
    );
    assert!(app.home.library().unwrap().is_empty());
}
