//! The marketplace read from the folder in this repository, or from an
//! address on this computer where nobody listens. Nothing is sent out.
use super::*;
use modelshot_core::listing::{self, Community, Entry as Item, Order};
use modelshot_engine::catalog::{Catalog, Recent, Source};

/// The catalog of this repository, which is also what the project publishes.
pub fn shelf() -> Source {
    Source::parse(concat!(env!("CARGO_MANIFEST_DIR"), "/../../catalog")).unwrap()
}

/// The same catalog with only the last version of each benchmark, by name.
fn newest(app: &App) -> Catalog {
    let mut catalog = shelf().cached(&app.home).unwrap();
    let mut entries: Vec<_> = catalog.latest().into_iter().cloned().collect();
    entries.sort_by_key(Item::series);
    catalog.entries = entries;
    catalog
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

#[test]
fn the_dots_of_the_days_before_a_publication_fill_whole_pixels() {
    let ctx = test_context();
    let community = Community {
        publisher: "somebody".into(),
        downloads: 4,
        ratings: 0,
        stars: 0,
        since: Some("2026-12-21".into()),
        until: Some("2026-12-22".into()),
        days: vec![3, 1],
    };
    let recent = Recent::of(&community).unwrap();
    let daily = charts::Daily {
        bar: 3.,
        gap: 1.,
        height: 20.,
        scale: 5,
    };
    for (zoom, space) in [(1., 0.5), (1., 7.3), (0.8, 3.1), (1.2, 10.45), (1.5, 1.9)] {
        ctx.set_zoom_factor(zoom);
        let mut shapes = Vec::new();
        for _ in 0..2 {
            let mut output = ctx.run_ui(Default::default(), |ui| {
                ui.add_space(space);
                daily.show(ui, &recent);
            });
            output.textures_delta.clear();
            shapes = output.shapes;
        }
        let dots = shapes.iter().find_map(|s| match &s.shape {
            Shape::Mesh(mesh) => Some(mesh),
            _ => None,
        });
        let dots = dots.unwrap();
        assert_eq!(dots.vertices.len(), 4 * 28);
        for corners in dots.vertices.chunks(4) {
            let [a, b] = [corners[0], corners[3]].map(|corner| corner.pos * ctx.pixels_per_point());
            for edge in [a.x, a.y, b.x, b.y] {
                assert!((edge - edge.round()).abs() < 0.01, "{a} {b} at {zoom}");
            }
            assert!(b.x - a.x > 0.9 && b.y - a.y > 0.9, "{a} {b} at {zoom}");
        }
    }
}

pub fn visit(app: &mut App, ctx: &Context) {
    app.market.source = Some(shelf());
    app.navigate(Page::Marketplace);
    wait(app, ctx);
}

/// A description that uses all the room it is allowed, in a marketplace with
/// accounts.
pub fn crowded(app: &mut App) {
    let mut catalog = shelf().cached(&app.home).unwrap();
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
        entry.earlier_author = Some("Someone before them and ".repeat(8).trim().into());
        entry.earlier_terms = Some("Terms-in-one-very-long-word".repeat(7));
        entry.levels = [1, entry.questions - 2, 1];
        entry.grading = ["exact", "json-fields", "final-answer", "written"]
            .map(Into::into)
            .into();
        entry.community = Some(Community {
            publisher: "a-login-with-thirty-nine-characters-abc".into(),
            downloads: 1_234_567,
            ratings: 1_234,
            stars: 5_555,
            since: Some("2026-09-30".into()),
            until: Some("2026-12-22".into()),
            days: (0..30).map(|n| 41_151 + n % 7 * 1_000).collect(),
        });
        assert!(entry.sane(), "{entry:?}");
    }
    let home = app.home.clone();
    app.market.show(&catalog, &home);
}

/// The list on its first day, or three months later with other publishers, all
/// kinds of histories and every number of ratings.
pub fn counted(app: &mut App, later: bool) {
    let mut catalog = newest(app);
    catalog.accounts = true;
    let until = if later { "2027-03-22" } else { "2026-12-22" };
    for (i, entry) in catalog.entries.iter_mut().enumerate() {
        let steady = |most: u64| (0..30).map(|day| (day * 7 + 3) % 5 * most / 4).collect();
        let (publisher, since, days, before, rated): (_, _, Vec<u64>, u64, (u32, u32)) =
            match (later, i) {
                (false, _) => ("occarjlg6", until, vec![1 + i as u64 % 5], 0, (0, 0)),
                (_, 0) => ("occarjlg6", "2026-12-22", steady(74), 3000, (140, 672)),
                (_, 1) => ("occarjlg6", "2026-12-22", steady(55), 2000, (212, 975)),
                // A first week that is far above everything else.
                (_, 2) => {
                    let days = vec![500, 360, 230, 158, 136, 64, 60, 55, 22, 22, 28, 19, 8];
                    ("jhakimi", "2027-03-10", days, 0, (1, 5))
                }
                (_, 3) => ("moliveira", "2027-02-12", steady(20), 100, (31, 121)),
                (_, 4) => (
                    "dev-tools-guild",
                    "2027-03-19",
                    vec![29, 0, 10, 7],
                    0,
                    (4, 18),
                ),
                (_, 5) => ("occarjlg6", "2026-12-22", steady(3), 40, (9, 42)),
                _ => ("occarjlg6", "2026-12-22", steady(1), 2, (0, 0)),
            };
        entry.added = if i == 1 && later { "2027-03-04" } else { since }.into();
        if publisher != "occarjlg6" {
            entry.author = publisher.into();
        }
        entry.community = Some(Community {
            publisher: publisher.into(),
            downloads: before + days.iter().sum::<u64>(),
            ratings: rated.0,
            stars: rated.1,
            since: Some(since.into()),
            until: Some(until.into()),
            days,
        });
        assert!(entry.sane(), "{entry:?}");
    }
    let home = app.home.clone();
    app.market.show(&catalog, &home);
}

#[test]
fn a_benchmark_is_found_read_downloaded_and_used() {
    let w = Workspace::new("market");
    let mut app = w.app();
    let ctx = test_context();
    visit(&mut app, &ctx);
    let list = visible(&mut app, &ctx);
    for text in [
        "Reading Python code",
        "easy to hard",
        "Spanish",
        "Modelshot",
    ] {
        assert!(list.contains(text), "{text}: {list}");
    }
    // A folder has no accounts, so nobody is verified and nothing is counted.
    for text in ["Downloads", "Rating", "@", "Most downloaded"] {
        assert!(!list.contains(text), "{text}: {list}");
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
    for text in ["Modelshot", "Skills tested", "CC-BY-4.0", "Download"] {
        assert!(entry.contains(text), "{text}: {entry}");
    }
    let tall = vec2(1160., 2600.);
    frame_at(&mut app, &ctx, tall, vec![]);
    let all = texts(frame_at(&mut app, &ctx, tall, vec![])).join("\n");
    for text in [
        "Sample question",
        "Short answer",
        "modelshot marketplace get read-sql",
    ] {
        assert!(all.contains(text), "{text}: {all}");
    }

    // Reading the questions keeps nothing, and Back returns here.
    click(&mut app, &ctx, "View all questions");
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

    // The second click of a double click does not press what took its place.
    click(&mut app, &ctx, "Use in a new check");
    assert_eq!(app.page, Page::Marketplace);
    std::thread::sleep(Duration::from_millis(650));
    app.editor.consent = true;
    click(&mut app, &ctx, "Use in a new check");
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
fn a_double_click_presses_nothing_on_the_page_that_it_opens() {
    // Where Add to library comes up, and Edit for one that is there already.
    // The page can change before the second press or while it is held. A worker
    // reads the file, so on a slow computer it may be there before the press.
    for (owned, across, held) in [(false, 0., false), (true, 45., false), (false, 0., true)] {
        let w = Workspace::new(&format!("double-click-{owned}-{held}"));
        let mut app = w.app();
        let ctx = test_context();
        visit(&mut app, &ctx);
        click(&mut app, &ctx, "Reading SQL queries");
        if owned {
            click(&mut app, &ctx, "Download");
            wait(&mut app, &ctx);
        }
        let kept = app.home.library().unwrap().len();
        let pos = place(&mut app, &ctx, "View all questions") + vec2(across, 0.);
        press_at(&mut app, &ctx, WINDOW, pos);
        let clicked = ctx.input(|i| i.time);
        if held {
            button_at(&mut app, &ctx, WINDOW, pos, true);
        }
        // However long the page takes to open here, a tenth of a second goes by.
        let expiry = Instant::now() + Duration::from_secs(20);
        while app.market.busy() || app.page != Page::Library {
            assert!(Instant::now() < expiry, "the page never opened");
            std::thread::sleep(Duration::from_millis(5));
            frame_when(&mut app, &ctx, WINDOW, Some(clicked + 0.1), vec![]);
        }
        let before = visible(&mut app, &ctx);
        if held {
            button_at(&mut app, &ctx, WINDOW, pos, false);
        } else {
            press_again(&mut app, &ctx, WINDOW, pos);
        }
        assert_eq!(visible(&mut app, &ctx), before);
        assert_eq!(app.home.library().unwrap().len(), kept);
        assert!(app.library.draft.is_none() && app.status.is_none());
        // A click of its own does what the button says.
        press_at(&mut app, &ctx, WINDOW, pos);
        assert_ne!(visible(&mut app, &ctx), before);
    }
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
    // Whoever is typing keeps the keyboard when the warning appears.
    click(&mut app, &ctx, "Search question sets");
    frame(&mut app, &ctx, vec![Input::Text("pyt".into())]);
    wait(&mut app, &ctx);
    frame(&mut app, &ctx, vec![Input::Text("hon".into())]);
    let page = visible(&mut app, &ctx);
    assert!(page.contains("Updated just now."), "{page}");
    assert!(page.contains("python"), "{page}");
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

/// A marketplace that never answers, to look at the page while it waits.
fn silent() -> (std::net::TcpListener, Source) {
    let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", server.local_addr().unwrap());
    (server, Source::parse(&address).unwrap())
}

#[test]
fn one_download_never_blocks_or_names_another() {
    let w = Workspace::new("market-two");
    let mut app = w.app();
    let ctx = test_context();
    visit(&mut app, &ctx);
    let (server, slow) = silent();
    app.market.source = Some(slow);
    click(&mut app, &ctx, "Reading SQL queries");
    click(&mut app, &ctx, "Download");
    assert!(visible(&mut app, &ctx).contains("Downloading…"));
    click(&mut app, &ctx, "Back");
    click(&mut app, &ctx, "Reading Python code");
    assert!(!visible(&mut app, &ctx).contains("Downloading…"));
    app.market.source = Some(shelf());
    click(&mut app, &ctx, "Download");
    let expiry = Instant::now() + Duration::from_secs(20);
    while app.home.library().unwrap().is_empty() {
        frame(&mut app, &ctx, vec![]);
        assert!(
            Instant::now() < expiry,
            "the second download never finished"
        );
    }
    let (text, error) = app.status.clone().unwrap();
    assert!(!error && text.contains("Reading Python code"), "{text}");

    // The answer to a page that was left behind is nobody's problem.
    app.market.source = Some(Source::parse("/nowhere/at/all").unwrap());
    click(&mut app, &ctx, "Back");
    click(&mut app, &ctx, "Reading SQL queries");
    app.navigate(Page::Marketplace);
    click(&mut app, &ctx, "Comprensión lectora con textos breves");
    click(&mut app, &ctx, "View all questions");
    app.navigate(Page::Snapshots);
    drop(server);
    wait(&mut app, &ctx);
    let (text, _) = app.status.clone().unwrap();
    assert!(
        text.starts_with("Not saved to your library: Reading SQL queries. Could not read"),
        "only the download, with its name: {text}"
    );
}

/// Answer the download that waits at a silent marketplace.
fn deliver(server: &std::net::TcpListener, file: &str) {
    use std::io::{Read, Write};
    let (mut stream, _) = server.accept().unwrap();
    let mut head = Vec::new();
    while !head.ends_with(b"\r\n\r\n") {
        let mut byte = [0];
        stream.read_exact(&mut byte).unwrap();
        head.extend(byte);
    }
    let length = file.len();
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n{file}"
    )
    .unwrap();
}

#[test]
fn every_download_that_fails_after_its_page_was_left_is_named() {
    let w = Workspace::new("market-failed");
    let mut app = w.app();
    let ctx = test_context();
    visit(&mut app, &ctx);
    let titles = [
        "Reading SQL queries",
        "Dates and calendars",
        "Reading Python code",
    ];
    let [first, second, last] = titles.map(|title| {
        let (server, slow) = silent();
        app.market.source = Some(slow);
        click(&mut app, &ctx, title);
        click(&mut app, &ctx, "Download");
        click(&mut app, &ctx, "Back");
        server
    });
    app.navigate(Page::Snapshots);
    drop((first, second));
    let expiry = Instant::now() + Duration::from_secs(20);
    let until = |app: &mut App, wanted: &str| loop {
        frame(app, &ctx, vec![]);
        let status = app.status.clone();
        if let Some((text, error)) = status.filter(|(text, _)| text.contains(wanted)) {
            assert!(error, "{text}");
            break text;
        }
        assert!(Instant::now() < expiry, "{wanted}: {:?}", app.status);
        std::thread::sleep(Duration::from_millis(5));
    };
    until(&mut app, titles[0]);
    let text = until(&mut app, titles[1]);
    assert!(text.contains(titles[0]), "{text}");
    assert_eq!(text.matches("Could not read").count(), 1, "{text}");
    // One that arrives in the end does not hide them.
    let version = &newest(&app).versions("read-python")[0].to_owned();
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../catalog/listings");
    let file = std::fs::read_to_string(format!("{folder}/read-python@{version}.json"));
    deliver(&last, &file.unwrap());
    let text = until(&mut app, "Reading Python code is in your library.");
    assert!(titles[..2].iter().all(|t| text.contains(t)), "{text}");
    assert_eq!(app.home.library().unwrap().len(), 1);
}

#[test]
fn the_age_of_a_list_is_a_whole_sentence() {
    const DAY: u64 = 86_400_000;
    let w = Workspace::new("market-age");
    let mut app = w.app();
    let ctx = test_context();
    visit(&mut app, &ctx);
    let mut catalog = shelf().cached(&app.home).unwrap();
    let home = app.home.clone();
    let now = now_ms().unwrap();
    let ahead = now + DAY;
    for (read, text) in [
        (now - DAY, "Updated 1 day ago.".into()),
        (1_604_300_000_000, "Updated on 2 Nov 2020.".into()),
        // The clock of this computer has been put back.
        (ahead, format!("Updated on {}.", when(ahead))),
    ] {
        catalog.fetched_ms = read;
        app.market.show(&catalog, &home);
        app.market.problem = Some("Could not read the marketplace.".into());
        let page = visible(&mut app, &ctx);
        assert!(page.contains(&text), "{text}: {page}");
    }
}

#[test]
fn a_page_shows_the_credits_that_a_file_had_before() {
    let w = Workspace::new("market-earlier");
    let mut app = w.app();
    let ctx = test_context();
    visit(&mut app, &ctx);
    click(&mut app, &ctx, "Reading SQL queries");
    let page = visible(&mut app, &ctx);
    assert!(
        page.contains("Author") && !page.contains("Earlier"),
        "{page}"
    );
    let entry = app.market.open.as_mut().unwrap();
    entry.earlier_author = Some("Grace, before Ada".into());
    entry.earlier_terms = Some("CC-BY-SA-3.0".into());
    let page = visible(&mut app, &ctx);
    for lines in [
        "\nAuthor\nModelshot\n",
        "\nEarlier author\nGrace, before Ada\n",
        "\nLicense\nCC-BY-4.0. The earlier terms still apply: CC-BY-SA-3.0\n",
    ] {
        assert!(page.contains(lines), "{lines}: {page}");
    }
}

#[test]
fn two_benchmarks_that_look_the_same_say_what_is_different() {
    let w = Workspace::new("market-twins");
    let mut app = w.app();
    let ctx = test_context();
    visit(&mut app, &ctx);
    for title in ["Reading SQL queries", "Reading Python code"] {
        click(&mut app, &ctx, title);
        click(&mut app, &ctx, "Download");
        wait(&mut app, &ctx);
        click(&mut app, &ctx, "Back");
    }
    // The file that its author began with.
    let shared = app.home.library().unwrap();
    let shared = shared.iter().find(|p| p.to_string_lossy().contains("sql"));
    let mut pack = modelshot_engine::load_pack(shared.unwrap()).unwrap();
    let sql = format!("v{} · 18 questions", pack.version);
    let catalog = newest(&app);
    let python = format!(
        "read-python\nv{} · 19 questions\n",
        catalog.versions("read-python")[0]
    );
    let mut keep = |app: &mut App, author: &str, terms: &str, reason: &str| {
        let manifest = pack.manifest.as_mut().unwrap();
        (manifest.author, manifest.license) = (author.into(), terms.into());
        pack.families[0].variants[0].rationale = reason.into();
        pack.seal().unwrap();
        app.home.add_pack(&pack).unwrap();
        app.library.reread();
        app.navigate(Page::Library);
        (
            visible(app, &ctx),
            pack.fingerprint().unwrap()[..6].to_owned(),
        )
    };
    let (list, _) = keep(&mut app, "Local author", "Private", "One.");
    for wanted in [
        format!("Local author · {sql}\n"),
        format!("Modelshot · {sql}\n"),
        // Nothing else has this name.
        python,
    ] {
        assert!(list.contains(&wanted), "{wanted}: {list}");
    }

    // The list of a new snapshot says the same, and the right one is taken.
    click(&mut app, &ctx, "New check");
    click(&mut app, &ctx, "Continue");
    click(&mut app, &ctx, "Other questions…");
    click(&mut app, &ctx, &format!("Local author · {sql}"));
    let chosen = app.editor.settings.pack.as_ref().unwrap();
    assert_eq!(chosen.manifest.as_ref().unwrap().author, "Local author");

    let (list, _) = keep(&mut app, "Local author", "CC0-1.0", "One.");
    for own in ["Private", "CC0-1.0", "Modelshot"] {
        let wanted = format!("{own} · {sql}\n");
        assert!(list.contains(&wanted), "{wanted}: {list}");
    }
    let (list, mark) = keep(&mut app, "Local author", "CC0-1.0", "Two.");
    let wanted = format!("file {mark} · {sql}\n");
    assert!(list.contains(&wanted), "{wanted}: {list}");
}

#[test]
fn a_download_survives_a_key_that_is_still_being_typed() {
    let w = Workspace::new("market-key");
    let mut app = w.app();
    let ctx = test_context();
    visit(&mut app, &ctx);
    app.editor.provider = Provider::Openai;
    app.connections.enter(Provider::Openai, "sk-ab");
    click(&mut app, &ctx, "Reading SQL queries");
    click(&mut app, &ctx, "Download");
    wait(&mut app, &ctx);
    assert_eq!(app.home.library().unwrap().len(), 1, "{:?}", app.status);
}

#[test]
fn a_missing_or_damaged_copy_is_downloaded_again() {
    let w = Workspace::new("market-repair");
    let mut app = w.app();
    let ctx = test_context();
    visit(&mut app, &ctx);
    click(&mut app, &ctx, "Reading SQL queries");
    click(&mut app, &ctx, "Download");
    wait(&mut app, &ctx);
    let path = app.home.library().unwrap().remove(0);
    for damage in [
        |path: &std::path::Path| std::fs::remove_file(path).unwrap(),
        |path: &std::path::Path| std::fs::write(path, "{").unwrap(),
    ] {
        damage(&path);
        click(&mut app, &ctx, "View all questions");
        wait(&mut app, &ctx);
        assert_eq!(app.home.library().unwrap(), std::slice::from_ref(&path));
        assert!(modelshot_engine::load_pack(&path).is_ok());
    }
    click(&mut app, &ctx, "View all questions");
    assert_eq!(app.page, Page::Library);
}

#[test]
fn a_visit_never_loses_a_draft_or_the_way_back() {
    let w = Workspace::new("market-draft");
    let mut app = w.app();
    let ctx = test_context();
    app.navigate(Page::Library);
    click(&mut app, &ctx, "New question set");
    click(&mut app, &ctx, "Edit an example");
    app.library.draft.as_mut().unwrap().content.name.push('!');
    visit(&mut app, &ctx);
    click(&mut app, &ctx, "Reading SQL queries");
    click(&mut app, &ctx, "View all questions");
    wait(&mut app, &ctx);
    click(&mut app, &ctx, "Edit");
    // Back at the draft, which asks before it goes.
    assert_eq!(app.page, Page::Library);
    click(&mut app, &ctx, "Keep editing");
    assert!(visible(&mut app, &ctx).contains("Save question set"));

    click(&mut app, &ctx, "Marketplace");
    click(&mut app, &ctx, "Reading SQL queries");
    click(&mut app, &ctx, "View all questions");
    wait(&mut app, &ctx);
    click(&mut app, &ctx, "Back");
    assert_eq!(app.page, Page::Marketplace);
    // The draft is where it was.
    app.navigate(Page::Library);
    assert!(visible(&mut app, &ctx).contains("Save question set"));

    click(&mut app, &ctx, "Back");
    click(&mut app, &ctx, "Discard draft");
    app.navigate(Page::Marketplace);
    click(&mut app, &ctx, "Reading SQL queries");
    click(&mut app, &ctx, "View all questions");
    wait(&mut app, &ctx);
    // Leaving through the sidebar ends the visit. Back stays here later on.
    app.navigate(Page::Library);
    app.navigate(Page::Library);
    click(&mut app, &ctx, "BIG-Bench Extra Hard");
    click(&mut app, &ctx, "Back");
    assert_eq!(app.page, Page::Library);
}

#[test]
fn a_long_list_opens_a_part_at_a_time() {
    let w = Workspace::new("market-long");
    let mut app = w.app();
    let ctx = test_context();
    visit(&mut app, &ctx);
    let mut catalog = shelf().cached(&app.home).unwrap();
    let one = catalog.entries[0].clone();
    catalog.entries = (0..2000)
        .map(|i| Item {
            name: format!("bench-{i}"),
            title: format!("Benchmark number {i}"),
            tags: (0..5).map(|t| format!("topic-{}", i * 5 + t)).collect(),
            ..one.clone()
        })
        .collect();
    let home = app.home.clone();
    app.market.show(&catalog, &home);
    frame(&mut app, &ctx, vec![]);
    let start = Instant::now();
    for _ in 0..5 {
        frame(&mut app, &ctx, vec![]);
    }
    // Each frame took a second before. This is generous for a debug build.
    assert!(
        start.elapsed() < Duration::from_secs(2),
        "{:?}",
        start.elapsed()
    );
    app.market.search("number 1999");
    assert!(visible(&mut app, &ctx).contains("Benchmark number 1999"));

    catalog.entries.clear();
    catalog.skipped = 2;
    let home = app.home.clone();
    app.market.show(&catalog, &home);
    app.market.search("");
    let page = visible(&mut app, &ctx);
    assert!(
        page.contains("2 question sets need a newer version"),
        "{page}"
    );
    catalog.skipped = 1;
    app.market.show(&catalog, &home);
    let page = visible(&mut app, &ctx);
    assert!(
        page.contains("1 question set needs a newer version of Modelshot."),
        "{page}"
    );
}

/// `modelshot marketplace show` explains the rules in the words of the page.
#[test]
fn the_terminal_names_the_rules_like_the_page() {
    for key in ["exact", "json-fields", "final-answer", "written", "rust"] {
        assert_eq!(marketplace::grading_name(key), listing::grading_name(key));
        assert_eq!(
            marketplace::grading_detail(key),
            listing::grading_detail(key)
        );
    }
}

#[test]
fn earlier_terms_of_a_benchmark_are_shown_and_nothing_is_promised() {
    let w = Workspace::new("market-terms");
    let mut app = w.app();
    let ctx = test_context();
    visit(&mut app, &ctx);
    let mut entry = app.market.first();
    let known = listing::LICENSES.iter().find(|l| l.0 == entry.license);
    let promise = known.unwrap().1;
    for (author, terms, expected) in [
        (None, None, promise),
        (Some("Ada"), None, "Credit the earlier author too."),
        (
            Some("Ada"),
            Some("Ask me"),
            "earlier terms still apply: Ask me",
        ),
    ] {
        entry.earlier_author = author.map(Into::into);
        entry.earlier_terms = terms.map(Into::into);
        app.market.open = Some(entry.clone());
        let page = visible(&mut app, &ctx);
        assert!(page.contains(expected), "{page}");
        assert_eq!(page.contains(promise), author.is_none(), "{page}");
        assert_eq!(page.contains("Earlier author"), author.is_some(), "{page}");
    }
}

/// Days that are all high, with the highest one at the end, have no free place
/// beside the bar. An odd entry of a list never shows a total as the downloads
/// of 30 days.
#[test]
fn a_number_beyond_the_scale_is_always_said() {
    let w = Workspace::new("market-beyond");
    let mut app = w.app();
    let ctx = test_context();
    visit(&mut app, &ctx);
    counted(&mut app, true);
    let mut catalog = newest(&app);
    catalog.accounts = true;
    for (entry, known) in catalog.entries.iter_mut().zip(app.market.offered()) {
        entry.community = known.community;
    }
    let days = [vec![60; 25], vec![70, 80, 90, 120, 517]].concat();
    let community = |i: usize| catalog.entries[i].community.clone().unwrap();
    let high = Community {
        days,
        ..community(0)
    };
    let unknown = Community {
        downloads: 7777,
        until: None,
        days: vec![],
        ..community(1)
    };
    catalog.entries[0].community = Some(high);
    catalog.entries[1].community = Some(unknown);
    let home = app.home.clone();
    app.market.show(&catalog, &home);
    let tall = vec2(1440., 2600.);
    let page = |app: &mut App| {
        frame_at(app, &ctx, tall, vec![]);
        texts(frame_at(app, &ctx, tall, vec![])).join("\n")
    };
    let list = page(&mut app);
    assert!(list.contains("\n2,377\nmax. 517\n"), "{list}");
    assert!(!list.contains("7,777"), "{list}");
    app.market.order(Order::Downloads);
    let list = page(&mut app);
    assert!(list.contains("\n7,777\n"), "{list}");
}

/// A folder has no accounts, but its versions say when a benchmark was new.
#[test]
fn the_first_version_dates_a_benchmark_without_accounts() {
    let w = Workspace::new("market-first");
    let mut app = w.app();
    let ctx = test_context();
    visit(&mut app, &ctx);
    let mut catalog = shelf().cached(&app.home).unwrap();
    let short = |e: &&Item| e.author == "Modelshot";
    let mut first = catalog.entries.iter().find(short).unwrap().clone();
    (first.version, first.added) = ("1".into(), "2026-12-01".into());
    let mut second = first.clone();
    (second.version, second.added) = ("2".into(), "2027-01-05".into());
    second.sha256 = "0".repeat(64);
    catalog.entries = vec![second.clone(), first];
    let home = app.home.clone();
    app.market.show(&catalog, &home);
    let list = visible(&mut app, &ctx);
    assert!(list.contains("1 Dec 2026, updated 5 Jan 2027"), "{list}");
    app.market.open = Some(second);
    let page = visible(&mut app, &ctx);
    for text in ["\n1 Dec 2026\n", "2, updated 5\u{a0}Jan\u{a0}2027"] {
        assert!(page.contains(text), "{text}: {page}");
    }
}

/// The rows of the list from the top.
fn rows(app: &mut App, ctx: &Context) -> Vec<String> {
    let names: Vec<_> = app.market.titles();
    let tall = vec2(1440., 2600.);
    frame_at(app, ctx, tall, vec![]);
    let shown = texts(frame_at(app, ctx, tall, vec![]));
    let row = |text: &String| names.contains(text);
    shown.into_iter().filter(row).collect()
}

#[test]
fn the_list_says_who_made_a_benchmark_when_and_how_it_is_received() {
    let w = Workspace::new("market-counted");
    let mut app = w.app();
    let ctx = test_context();
    visit(&mut app, &ctx);
    counted(&mut app, true);
    let tall = vec2(1440., 2600.);
    let page = |app: &mut App| {
        frame_at(app, &ctx, tall, vec![]);
        texts(frame_at(app, &ctx, tall, vec![])).join("\n")
    };
    let list = page(&mut app);
    for text in [
        "\nModelshot\n@occarjlg6\n  ·  22 Dec 2026, updated 4 Mar 2027  ·  Spanish",
        // The author is the account, which is said once.
        "\n@jhakimi\n  ·  10 Mar 2027  ·  English",
        "30 days, scale 0–100 a day",
        "\n816\n4.6\n212 ratings\n",
        // One rating of five stars is no average.
        "\n–\n1 rating\n",
    ] {
        assert!(list.contains(text), "{text}: {list}");
    }
    assert!(!list.contains("5.0"), "{list}");

    // The list stands in the order that its numbers show.
    let newest = rows(&mut app, &ctx);
    assert_eq!(newest[0], "Problemas cotidianos con números");
    app.market.order(Order::Lately);
    let lately = rows(&mut app, &ctx);
    assert_eq!(lately[0], "Dates and calendars");
    app.market.order(Order::Downloads);
    let all = rows(&mut app, &ctx);
    assert_eq!(all[0], "Hard reasoning, 30 questions");
    let list = page(&mut app);
    assert!(list.contains("30 days, scale 0–100 a day"), "{list}");
    assert!(list.contains("\nin total\n4,104\n"), "{list}");
    app.market.order(Order::Rating);
    let rated = rows(&mut app, &ctx);
    assert_eq!(rated[0], "Hard reasoning, 30 questions");
    let one = rated.iter().position(|t| t == "Dates and calendars");
    let low = rated.iter().position(|t| t == "Follow the format exactly");
    assert!(
        low < one,
        "3.9 from 31 ratings come before a single 5: {rated:?}"
    );

    // On the first day nobody has rated anything, and the list leaves it out.
    counted(&mut app, false);
    app.market.order(Order::Newest);
    let list = page(&mut app);
    assert!(!list.contains("Rating") && !list.contains("–\n"), "{list}");
    app.market.open = Some(app.market.first());
    let entry = page(&mut app);
    for text in ["Published 22 Dec", "in total", "Not rated yet"] {
        assert!(entry.contains(text), "{text}: {entry}");
    }
    assert!(!entry.contains("in the last 30 days"), "{entry}");
}
