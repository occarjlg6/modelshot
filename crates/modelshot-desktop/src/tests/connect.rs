//! Keys and model lists: where they are entered, what they may do on their
//! own, and what a person sees when a provider refuses. Hosted answers are
//! made up here. Only a server of the test is ever contacted.
use super::*;
use crate::connect::{DOTS, HOSTED, Held, KEEP, OTHER_USES};
use modelshot_engine::{
    Error,
    model_list::{Catalog, Listed, Trouble},
    vault,
};
use std::{
    collections::BTreeMap,
    io::{Read, Write},
    sync::Mutex,
};

/// What the password store can have done, for the screens that show it.
#[derive(Clone, Copy)]
pub(crate) enum State {
    Saving,
    Saved,
    Readable,
    Earlier,
    /// Not in use, and it could not be deleted either.
    Undeleted,
    Locked,
    Refused,
}

/// Stands in for the password store of the system, which no test may open.
#[derive(Default)]
pub(crate) struct Fake {
    keys: Mutex<BTreeMap<Provider, String>>,
    locked: AtomicBool,
    /// Do not answer yet, like a store that waits for a password.
    waits: AtomicBool,
    trouble: Mutex<Option<vault::Trouble>>,
    calls: Mutex<Vec<String>>,
}

impl vault::Store for Fake {
    fn keep(&self, provider: Provider, key: &str) -> std::result::Result<(), vault::Trouble> {
        self.called("keep", provider)?;
        self.locked.store(false, Ordering::Release);
        self.keys.lock().unwrap().insert(provider, key.into());
        Ok(())
    }
    fn find(
        &self,
        provider: Provider,
        unlock: bool,
    ) -> std::result::Result<vault::Found, vault::Trouble> {
        self.called(if unlock { "unlock" } else { "find" }, provider)?;
        if unlock {
            self.locked.store(false, Ordering::Release);
        }
        let Some(key) = self.keys.lock().unwrap().get(&provider).cloned() else {
            return Ok(vault::Found::Nothing);
        };
        if self.locked.load(Ordering::Acquire) {
            return Ok(vault::Found::Locked);
        }
        Ok(vault::Found::Key {
            readable: key.contains("readable"),
            key: zeroize::Zeroizing::new(key),
        })
    }
    fn forget(&self, provider: Provider) -> std::result::Result<(), vault::Trouble> {
        self.called("forget", provider)?;
        self.locked.store(false, Ordering::Release);
        self.keys.lock().unwrap().remove(&provider);
        Ok(())
    }
}

impl Fake {
    fn called(&self, what: &str, provider: Provider) -> std::result::Result<(), vault::Trouble> {
        let call = format!("{what} {}", provider.name());
        self.calls.lock().unwrap().push(call);
        while self.waits.load(Ordering::Acquire) {
            std::thread::sleep(Duration::from_millis(2));
        }
        self.trouble.lock().unwrap().map_or(Ok(()), Err)
    }
    fn calls(&self) -> Vec<String> {
        std::mem::take(&mut self.calls.lock().unwrap())
    }
}

const FAKE: &str = "synthetic-key-that-opens-nothing";
/// A key that is known only by its form.
const OTHER: &str = "sk-ant-synthetic-canary-0123";

pub(super) fn listed(id: &str) -> Listed {
    Listed {
        id: id.into(),
        name: None,
        released: None,
        retires: None,
        deprecated: false,
        context: None,
        other: false,
    }
}

/// A list with every kind of row a provider can send.
pub(super) fn catalog(provider: Provider) -> Catalog {
    let mut models = vec![
        Listed {
            name: Some("Example One".into()),
            released: Some("2026-09-21".into()),
            context: Some(200_000),
            ..listed("example-one")
        },
        Listed {
            retires: Some("2027-03-01".into()),
            deprecated: true,
            ..listed("example-old")
        },
        Listed {
            deprecated: true,
            ..listed("example-older")
        },
        listed(layout::LONG_NAME),
    ];
    models.extend((0..300).map(|i| listed(&format!("example-lab/model-{i:03}"))));
    models.push(Listed {
        other: true,
        ..listed("example-embedding")
    });
    Catalog {
        provider,
        models,
        complete: true,
    }
}

fn hosted(app: &mut App) {
    app.page = Page::New;
    app.editor.provider = Provider::Anthropic;
    app.editor.name.clear();
    app.connections.enter(Provider::Anthropic, FAKE);
}

fn type_text(app: &mut App, ctx: &Context, text: &str) {
    frame(app, ctx, vec![Input::Text(text.into())]);
}

/// Wait for the thread that asks for a list.
fn until(app: &mut App, ctx: &Context, text: &str) -> String {
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        let page = visible(app, ctx);
        if page.contains(text) {
            return page;
        }
        assert!(Instant::now() < deadline, "no {text:?} in {page}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A server that gives every request the same answer.
fn server(status: &'static str, body: &str) -> (String, mpsc::Receiver<String>) {
    let socket = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let origin = format!("http://{}", socket.local_addr().unwrap());
    let (sender, asked) = mpsc::channel();
    let body = body.to_owned();
    std::thread::spawn(move || {
        while let Ok((mut stream, _)) = socket.accept() {
            let mut head = [0; 4096];
            let read = stream.read(&mut head).unwrap_or_default();
            let _ = sender.send(String::from_utf8_lossy(&head[..read]).into_owned());
            let length = body.len();
            let _ = write!(
                stream,
                "HTTP/1.1 {status}\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n{body}"
            );
        }
    });
    (origin, asked)
}

#[test]
fn a_new_user_finds_the_key_under_the_provider() {
    let w = Workspace::new("find-key");
    let mut app = w.app();
    app.connections.environment.clear();
    let ctx = test_context();
    click(&mut app, &ctx, "New check");
    assert!(!visible(&mut app, &ctx).contains("API key"));
    for (tile, page) in [
        ("Anthropic", "platform.claude.com/keys/api-keys"),
        ("OpenAI", "platform.openai.com/api-keys"),
        ("Google Gemini", "aistudio.google.com/apikey"),
        ("OpenRouter", "openrouter.ai/keys"),
    ] {
        click(&mut app, &ctx, tile);
        let form = visible(&mut app, &ctx);
        for text in [
            "API key",
            &format!("Paste your {tile} key"),
            "No key yet.",
            "Enter your key first. Then you can choose to keep it.",
            "Add your key to choose from the models of your account, or type the exact ID.",
        ] {
            assert!(form.contains(text), "missing {text:?} in {form}");
        }
        // The way to a key leads to the provider itself.
        frame(&mut app, &ctx, vec![]);
        let output = frame(&mut app, &ctx, vec![]);
        let at = output.shapes.iter().find_map(|s| match &s.shape {
            Shape::Text(t) if t.galley.text() == "Get a key" => {
                Some(t.visual_bounding_rect().center())
            }
            _ => None,
        });
        let button = |pressed| Input::PointerButton {
            pos: at.unwrap(),
            button: PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame(
            &mut app,
            &ctx,
            vec![Input::PointerMoved(at.unwrap()), button(true)],
        );
        let output = frame(&mut app, &ctx, vec![button(false)]);
        let opened = output.platform_output.commands.iter().any(|command| {
            matches!(command, egui::OutputCommand::OpenUrl(open) if open.url == format!("https://{page}"))
        });
        assert!(opened, "{tile}: {:?}", output.platform_output.commands);
        // Without a key the button is there to be seen, and does nothing.
        click(&mut app, &ctx, "Load models");
        assert!(visible(&mut app, &ctx).contains("Load models"));
    }
}

#[test]
fn a_key_from_the_environment_is_named_and_can_be_replaced() {
    let w = Workspace::new("environment-key");
    let mut app = w.app();
    let ctx = test_context();
    app.connections.environment = vec![Provider::Gemini];
    app.connections.unusable = vec![Provider::Openai];
    app.page = Page::New;
    click(&mut app, &ctx, "OpenAI");
    let form = visible(&mut app, &ctx);
    assert!(form.contains("OPENAI_API_KEY in the environment holds no key of OpenAI"));
    click(&mut app, &ctx, "Google Gemini");
    let form = visible(&mut app, &ctx);
    assert!(form.contains("Key ready"), "{form}");
    assert!(form.contains("Using GEMINI_API_KEY from the environment"));
    // The field looks as full as one with a key in it, and still takes one.
    assert!(form.contains(DOTS) && !form.contains("Paste"));
    click(&mut app, &ctx, DOTS);
    let form = visible(&mut app, &ctx);
    assert!(form.contains("Paste your Google Gemini key") && !form.contains(DOTS));
    assert!(form.contains("Load models sends the key to Google Gemini to get its list."));
    assert!(app.connections.ready(Provider::Gemini));
    // A key that cannot be used never falls back to the environment.
    click(&mut app, &ctx, "Model identifier");
    app.connections.enter(Provider::Gemini, "short");
    assert!(!app.connections.ready(Provider::Gemini));
    assert!(app.connections.key(Provider::Gemini).is_err());
    let form = visible(&mut app, &ctx);
    assert!(
        form.contains("The key is incomplete or contains spaces."),
        "{form}"
    );
    // Nor does an entry that only looks empty.
    app.connections.enter(Provider::Gemini, "   ");
    assert!(!app.connections.ready(Provider::Gemini));
    let form = visible(&mut app, &ctx);
    assert!(
        form.contains("The key is incomplete or contains spaces."),
        "{form}"
    );
    click(&mut app, &ctx, "Remove key");
    assert!(app.connections.ready(Provider::Gemini));
}

#[test]
fn a_refused_key_of_the_environment_stays_refused() {
    let w = Workspace::new("refused-environment");
    let mut app = w.app();
    let ctx = test_context();
    app.connections.environment = vec![Provider::Gemini];
    app.page = Page::New;
    app.editor.provider = Provider::Gemini;
    let held = |app: &App| app.connections.held(Provider::Gemini);
    let refused = "Google Gemini did not accept this key.";
    app.connections
        .answer(Provider::Gemini, Err(Trouble::Key.into()));
    assert!(visible(&mut app, &ctx).contains(refused));
    // Another key is judged by itself, and the variable is still the same
    // afterwards.
    app.connections.enter(Provider::Gemini, FAKE);
    assert_eq!(held(&app), Some(Held::Ready));
    click(&mut app, &ctx, "Remove key");
    let form = visible(&mut app, &ctx);
    assert!(
        form.contains(refused) && !form.contains("Key ready"),
        "{form}"
    );
    assert_eq!(held(&app), None);
    // Only the provider can take it back.
    app.connections.sent(Provider::Gemini);
    app.connections.answered(Provider::Gemini, false);
    assert_eq!(held(&app), Some(Held::Ready));
    assert!(visible(&mut app, &ctx).contains("Key ready"));
}

/// The providers whose tile carries the sign of a key: a ring at the end of
/// the line of their name.
fn signed(app: &mut App, ctx: &Context) -> Vec<&'static str> {
    settled(app, ctx);
    let shapes = frame(app, ctx, vec![]).shapes;
    let mut names = vec!["Anthropic", "OpenAI", "Google Gemini", "OpenRouter"];
    let place = |name: &str| {
        let texts = shapes.iter().filter_map(|s| match &s.shape {
            Shape::Text(t) if t.galley.text() == name => Some(t.visual_bounding_rect()),
            _ => None,
        });
        // The lowest one is the tile. The summary has the name in a sentence.
        texts.max_by(|a, b| a.top().total_cmp(&b.top())).unwrap()
    };
    let tiles: Vec<_> = names.iter().map(|name| place(name)).collect();
    // A ring belongs to the last name before it in its row.
    let rings: Vec<_> = shapes
        .iter()
        .filter_map(|s| match &s.shape {
            Shape::Circle(c) if c.radius == 3. => (0..tiles.len())
                .filter(|&i| (c.center.y - tiles[i].center().y).abs() < 8.)
                .filter(|&i| tiles[i].right() < c.center.x)
                .max_by(|&a, &b| tiles[a].left().total_cmp(&tiles[b].left())),
            _ => None,
        })
        .map(|i| names[i])
        .collect();
    names.retain(|name| rings.contains(name));
    names
}

#[test]
fn the_tiles_show_which_providers_have_a_key() {
    let w = Workspace::new("key-signs");
    let store = Arc::new(Fake::default());
    let ctx = test_context();
    let mut app = opened(&w, &store);
    app.page = Page::New;
    assert!(signed(&mut app, &ctx).is_empty());
    app.connections.environment = vec![Provider::Gemini];
    app.connections.enter(Provider::Openai, FAKE);
    assert_eq!(signed(&mut app, &ctx), ["OpenAI", "Google Gemini"]);
    // It does not depend on the tile that is chosen.
    click(&mut app, &ctx, "OpenAI");
    assert_eq!(signed(&mut app, &ctx), ["OpenAI", "Google Gemini"]);
    // What no request would use is not a key, even with one in the
    // environment.
    app.connections.enter(Provider::Openai, "short");
    app.connections
        .enter(Provider::Gemini, "sk-ant-synthetic-000");
    assert!(signed(&mut app, &ctx).is_empty());
    app.connections.enter(Provider::Gemini, "");
    app.connections.enter(Provider::Openai, FAKE);
    // One that the provider refused is none either, until it changes.
    let refused = Err(Trouble::Key.into());
    app.connections.answer(Provider::Openai, refused);
    assert_eq!(signed(&mut app, &ctx), ["Google Gemini"]);
    app.connections
        .enter(Provider::Openai, "another-synthetic-key");
    assert_eq!(signed(&mut app, &ctx), ["OpenAI", "Google Gemini"]);
    // One behind a locked store has a sign of its own.
    app.connections.keep(Provider::Anthropic, State::Locked);
    assert_eq!(signed(&mut app, &ctx), ["OpenAI", "Google Gemini"]);
    let held = |provider| app.connections.held(provider);
    assert_eq!(held(Provider::Anthropic), Some(Held::Shut(None)));
    assert_eq!(held(Provider::Openai), Some(Held::Ready));
    assert_eq!(held(Provider::Openrouter), None);
    assert_ne!(Held::Shut(None).sign(), Held::Ready.sign());
    // Looking asked nobody, neither a provider nor the password store.
    assert!(store.calls().is_empty());
}

#[test]
fn a_key_of_another_provider_is_named_and_never_used() {
    let w = Workspace::new("wrong-key");
    let mut app = w.app();
    let ctx = test_context();
    app.page = Page::New;
    app.editor
        .use_pack(modelshot_engine::example::pack().unwrap());
    for (tile, provider, wrong, owner) in [
        (
            "OpenAI",
            Provider::Openai,
            "sk-ant-synthetic-000",
            "Anthropic",
        ),
        (
            "Anthropic",
            Provider::Anthropic,
            "sk-or-synthetic-0000",
            "OpenRouter",
        ),
        (
            "OpenRouter",
            Provider::Openrouter,
            "AIzaSynthetic000000",
            "Google Gemini",
        ),
        (
            "Google Gemini",
            Provider::Gemini,
            "sk-proj-synthetic-00",
            "OpenAI",
        ),
    ] {
        click(&mut app, &ctx, tile);
        app.connections.enter(provider, wrong);
        let form = visible(&mut app, &ctx);
        let expected = format!("This looks like a key for {owner}, not for {tile}.");
        assert!(form.contains(&expected), "{form}");
        assert!(!app.connections.ready(provider) && app.connections.key(provider).is_err());
        click(&mut app, &ctx, "Load models");
        assert!(!visible(&mut app, &ctx).contains("Asking"));
        // The same holds where the run would be authorized.
        app.editor.name = "offline-fixture".into();
        to_the_check(&mut app, &ctx);
        app.editor.consent = true;
        let review = visible(&mut app, &ctx);
        assert!(review.contains(&expected) && review.contains("Still needs an API key."));
        click(&mut app, &ctx, "Check now");
        assert!(app.job.is_none());
        click(&mut app, &ctx, "Model");
    }
    // Enter stays in the field, so the right key is pasted over the wrong one.
    click(&mut app, &ctx, "OpenAI");
    click(&mut app, &ctx, "Remove key");
    click(&mut app, &ctx, "Paste your OpenAI key");
    type_text(&mut app, &ctx, "sk-ant-synthetic-000");
    key(&mut app, &ctx, egui::Key::Enter);
    type_text(&mut app, &ctx, FAKE);
    let right = app.connections.key(Provider::Openai).unwrap().unwrap();
    assert!(right.check(&FAKE).is_err());
    // Spaces around a pasted key are no mistake.
    app.connections
        .enter(Provider::Openai, &format!("  {FAKE}\n"));
    assert!(app.connections.ready(Provider::Openai));
}

#[test]
fn a_list_from_a_local_server_opens_and_fills_the_identifier() {
    let w = Workspace::new("local-list");
    let mut app = w.app();
    let ctx = test_context();
    let body = r#"{"object":"list","data":[{"id":"first-model"},{"id":"second-model"},{"id":"third-embedding"}]}"#;
    let (origin, asked) = server("200 OK", body);
    app.page = Page::New;
    click(&mut app, &ctx, "Local server");
    app.editor.endpoint = origin.clone();
    let form = visible(&mut app, &ctx);
    assert!(
        !form.contains("API key") && !form.contains("first-model"),
        "{form}"
    );
    // Drawing the form asks for nothing. The button does.
    assert!(asked.try_recv().is_err());
    click(&mut app, &ctx, "Load models");
    let open = until(&mut app, &ctx, "second-model");
    assert!(open.contains("first-model") && open.contains("3 models to choose from."));
    assert!(open.contains(OTHER_USES));
    let request = asked.recv_timeout(Duration::from_secs(5)).unwrap();
    assert!(request.starts_with("GET /v1/models HTTP/1.1"), "{request}");
    assert!(!request.to_lowercase().contains("authorization"));
    click(&mut app, &ctx, "second-model");
    assert_eq!(app.editor.name, "second-model");
    let closed = visible(&mut app, &ctx);
    assert!(!closed.contains("first-model"), "{closed}");
    assert!(closed.contains("In the list of your local server."));
    assert!(app.job.is_none() && asked.try_recv().is_err());
    // Another address is another server, whose models are not known yet.
    app.editor.endpoint = "http://127.0.0.1:9".into();
    assert!(visible(&mut app, &ctx).contains("Load models"));
    click(&mut app, &ctx, "Load models");
    until(&mut app, &ctx, "No server responded at http://127.0.0.1:9.");
    assert_eq!(app.editor.name, "second-model");
}

#[test]
fn a_local_server_that_refuses_is_explained() {
    let w = Workspace::new("local-refusal");
    let mut app = w.app();
    let ctx = test_context();
    for (status, body, expected) in [
        ("401 No", "{}", "asks for a key, and Modelshot sends none"),
        ("404 Lost", "{}", "answered with an error, HTTP 404."),
        ("200 OK", "<html>", "sent no readable model list."),
        ("200 OK", r#"{"models":[]}"#, "The list of Ollama is empty."),
    ] {
        let (origin, _asked) = server(status, body);
        app.page = Page::New;
        app.editor.provider = Provider::Ollama;
        app.editor.endpoint = origin;
        click(&mut app, &ctx, "Load models");
        until(&mut app, &ctx, expected);
        // Typing the identifier works in every case.
        app.editor.name = "typed-by-hand".into();
        assert!(app.editor.model().is_ok());
    }
}

#[test]
fn the_list_is_narrowed_and_chosen_with_the_keyboard() {
    let w = Workspace::new("keyboard-list");
    let mut app = w.app();
    let ctx = test_context();
    hosted(&mut app);
    visible(&mut app, &ctx);
    app.connections
        .answer(Provider::Anthropic, Ok(catalog(Provider::Anthropic)));
    let open = visible(&mut app, &ctx);
    for text in [
        "Key accepted",
        "305 models to choose from.",
        "example-one",
        "Example One",
        "Retires 1 Mar 2027",
        "Deprecated",
    ] {
        assert!(open.contains(text), "missing {text:?} in {open}");
    }
    // Only the rows in view are drawn.
    assert!(!open.contains("example-lab/model-200"));
    // The list opened with the cursor in the field, so typing narrows it.
    type_text(&mut app, &ctx, "MODEL-2 lab");
    let narrow = visible(&mut app, &ctx);
    assert!(narrow.contains("example-lab/model-200") && !narrow.contains("example-one"));
    for step in [
        egui::Key::ArrowDown,
        egui::Key::ArrowDown,
        egui::Key::ArrowDown,
        egui::Key::ArrowUp,
        egui::Key::Enter,
    ] {
        key(&mut app, &ctx, step);
    }
    let chosen = app.editor.name.clone();
    assert!(chosen.starts_with("example-lab/model-20"), "{chosen}");
    let closed = visible(&mut app, &ctx);
    assert!(!closed.contains("example-lab/model-205"), "{closed}");
    // The whole list opens again at the chosen model.
    key(&mut app, &ctx, egui::Key::ArrowDown);
    let again = visible(&mut app, &ctx);
    assert!(
        again.contains("example-lab/model-199") && again.contains("example-lab/model-203"),
        "{again}"
    );
    key(&mut app, &ctx, egui::Key::Escape);
    assert!(!visible(&mut app, &ctx).contains("example-lab/model-199"));
    assert_eq!(app.editor.name, chosen);
    // Escape only closed the list. The keyboard is still in the field.
    type_text(&mut app, &ctx, "x");
    assert_eq!(app.editor.name, chosen + "x");
}

#[test]
fn a_long_identifier_keeps_its_end_in_the_list() {
    let w = Workspace::new("long-names");
    let mut app = w.app();
    let ctx = test_context();
    let long = "example-laboratory/example-model-with-a-very-long-name-405b-instruct";
    let models = vec![
        listed(long),
        listed(&format!("{long}:free")),
        Listed {
            retires: Some("2027-03-01".into()),
            ..listed(&format!("{long}:old"))
        },
    ];
    hosted(&mut app);
    visible(&mut app, &ctx);
    let answer = Ok(Catalog {
        provider: Provider::Anthropic,
        models,
        complete: true,
    });
    app.connections.answer(Provider::Anthropic, answer);
    frame_at(&mut app, &ctx, vec2(880., 600.), vec![]);
    let output = frame_at(&mut app, &ctx, vec2(880., 600.), vec![]);
    let rows: Vec<_> = output
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            Shape::Text(t) if t.galley.text().starts_with("exa…/example-model") => {
                Some(t.galley.text().to_owned())
            }
            _ => None,
        })
        .collect();
    assert_eq!(rows.len(), 3, "{rows:?}");
    for (row, end) in rows.iter().zip(["instruct", ":free", ":old"]) {
        assert!(row.contains('…') && row.ends_with(end), "{row}");
    }
    // There is no room for the day, which the row tells when it is pointed at.
    let end = text_place(&output, "Retires").unwrap();
    ctx.all_styles_mut(|s| {
        s.interaction.tooltip_delay = 0.;
        s.interaction.show_tooltips_only_when_still = false;
    });
    let size = vec2(880., 600.);
    let over = Input::PointerMoved(end.center());
    for events in [vec![over], vec![], vec![]] {
        frame_at(&mut app, &ctx, size, events);
    }
    let all = texts(frame_at(&mut app, &ctx, size, vec![]));
    let whole = format!("{long}:old\nRetires 1 Mar 2027");
    assert!(all.contains(&whole), "{all:?}");
}

#[test]
fn long_identifiers_show_the_part_in_which_they_differ() {
    let ctx = test_context();
    let long = |middle: &str| format!("mistral-small-{middle}-24b-instruct-with-more-words");
    let names = [
        long("3.1"),
        long("3.1") + ":free",
        long("3.2"),
        long("3.2") + ":free",
    ];
    let mut shown = Vec::new();
    let mut output = ctx.run_ui(Default::default(), |ui| {
        shown.clear();
        for (i, name) in names.iter().enumerate() {
            let mut others = names.to_vec();
            others.remove(i);
            let font = egui::FontId::proportional(14.);
            let line = ends_apart(ui, name, &others, font, egui::Color32::BLACK, 210.);
            shown.push(line.text().to_owned());
        }
    });
    output.textures_delta.clear();
    for (line, name) in shown.iter().zip(&names) {
        assert!(line.contains('…'), "{line}");
        let version = if name.contains("3.1") { "3.1" } else { "3.2" };
        assert!(line.contains(version), "{line}");
        assert_eq!(line.ends_with(":free"), name.ends_with(":free"), "{line}");
    }
}

#[test]
fn a_name_is_told_from_its_neighbors_whatever_else_is_in_the_list() {
    let ctx = test_context();
    let cut = |name: &str, others: &[&str], room: f32| {
        let others: Vec<String> = others.iter().map(|&other| other.into()).collect();
        let mut shown = String::new();
        let mut output = ctx.run_ui(Default::default(), |ui| {
            let font = egui::FontId::proportional(14.);
            let line = ends_apart(ui, name, &others, font, egui::Color32::BLACK, room);
            shown = line.text().to_owned();
        });
        output.textures_delta.clear();
        assert!(shown.contains('…'), "{shown}");
        shown
    };
    let long =
        |middle: &str| format!("sample-laboratory/assistant-{middle}-large-instruct-preview");
    let names = ["opus-5.6", "haiku-5.5"].map(long);
    // One that has nothing in common with them does not hide the difference.
    for more in [&[][..], &["zeta"], &["zeta", "sample"]] {
        for (name, other, own) in [(0, 1, ["opus", "5.6"]), (1, 0, ["haiku", "5.5"])] {
            let others = [&[names[other].as_str()], more].concat();
            for room in [130., 160., 200.] {
                let shown = cut(&names[name], &others, room);
                let told = own.iter().any(|word| shown.contains(word));
                assert!(told, "{shown} {more:?} {room}");
            }
        }
    }
    // The same model twice starts and ends as it does alone.
    let alone = cut(&names[0], &[], 160.);
    assert!(
        alone.starts_with("samp") && alone.ends_with("view"),
        "{alone}"
    );
    assert_eq!(cut(&names[0], &[&names[0]], 160.), alone);
}

#[test]
fn models_that_end_soon_are_still_told_apart() {
    let w = Workspace::new("ending-models");
    let mut app = w.app();
    let ctx = test_context();
    let names = [
        "claude-3-5-sonnet-20241022",
        "claude-3-5-haiku-20241022",
        "claude-opus-4-20250514",
        "claude-sonnet-4-20250514",
    ];
    let models = names.map(|name| Listed {
        retires: Some("2027-02-19".into()),
        ..listed(name)
    });
    hosted(&mut app);
    visible(&mut app, &ctx);
    let answer = Ok(Catalog {
        provider: Provider::Anthropic,
        models: models.into(),
        complete: true,
    });
    app.connections.answer(Provider::Anthropic, answer);
    for size in [WINDOW, vec2(880., 600.)] {
        frame_at(&mut app, &ctx, size, vec![]);
        let page = texts(frame_at(&mut app, &ctx, size, vec![]));
        for name in names {
            assert!(page.iter().any(|text| text == name), "{name} in {page:?}");
        }
        let ends = page.iter().filter(|text| text.starts_with("Retires"));
        assert_eq!(ends.count(), names.len(), "{page:?}");
    }
    // OpenRouter puts the maker in front, which these have in common.
    let models = names.map(|name| Listed {
        retires: Some("2027-02-19".into()),
        ..listed(&format!("anthropic/{name}"))
    });
    let answer = Ok(Catalog {
        provider: Provider::Anthropic,
        models: models.into(),
        complete: true,
    });
    app.connections.answer(Provider::Anthropic, answer);
    let size = vec2(880., 600.);
    frame_at(&mut app, &ctx, size, vec![]);
    let page = texts(frame_at(&mut app, &ctx, size, vec![]));
    for name in names {
        let short = format!("ant…/{name}");
        let whole = format!("anthropic/{name}");
        let shown = page.iter().any(|text| *text == short || *text == whole);
        assert!(shown, "{name} in {page:?}");
    }
}

#[test]
fn an_identifier_outside_the_list_is_kept_as_typed() {
    let w = Workspace::new("outside-list");
    let mut app = w.app();
    let ctx = test_context();
    hosted(&mut app);
    visible(&mut app, &ctx);
    app.connections
        .answer(Provider::Anthropic, Ok(catalog(Provider::Anthropic)));
    visible(&mut app, &ctx);
    type_text(&mut app, &ctx, "example");
    key(&mut app, &ctx, egui::Key::Enter);
    assert_eq!(app.editor.name, "example");
    let form = visible(&mut app, &ctx);
    // Enter said that this is it, so the list is out of the way.
    assert!(!form.contains("example-lab/model-001"), "{form}");
    assert!(form.contains("Not in the list of Anthropic. It is sent exactly as typed."));
    for (provider, name, expected) in [
        (
            Provider::Gemini,
            "models/example",
            "Not a model identifier of Google Gemini.",
        ),
        (
            Provider::Anthropic,
            &*"x".repeat(257),
            "Not a model identifier.",
        ),
    ] {
        app.editor.provider = provider;
        app.editor.name = name.into();
        let form = visible(&mut app, &ctx);
        assert!(form.contains(expected), "{form}");
    }
    // A key in the wrong field would end up in every snapshot.
    app.editor.name = "sk-ant-synthetic-000111222".into();
    let form = visible(&mut app, &ctx);
    assert!(form.contains("This looks like an API key."), "{form}");
    assert!(form.contains("Type the name of a model instead of an API key to continue."));
    click(&mut app, &ctx, "Continue");
    assert_eq!(app.editor.step, steps::Step::Model);
    unfold(&ctx, steps::Step::Model);
    click(&mut app, &ctx, "Save this model");
    assert_eq!(app.page, Page::New);
    assert!(app.shelf.data.models().is_empty());
    assert!(app.perform(Action::SaveDefaults).is_err());
    app.editor.name = "example-old".into();
    let form = visible(&mut app, &ctx);
    assert!(form.contains("Retires 1 Mar 2027. Later checks may not find this model."));
    app.editor.name = "example-one".into();
    let form = visible(&mut app, &ctx);
    assert!(form.contains("Example One, released 21 Sep 2026, up to 200,000 input tokens"));
}

#[test]
fn enter_in_an_empty_key_field_keeps_the_cursor_there() {
    let w = Workspace::new("empty-key");
    let mut app = w.app();
    let ctx = test_context();
    app.navigate(Page::New);
    click(&mut app, &ctx, "Anthropic");
    click(&mut app, &ctx, "Paste your Anthropic key");
    key(&mut app, &ctx, egui::Key::Enter);
    frame(&mut app, &ctx, vec![]);
    type_text(&mut app, &ctx, "sk-ant-the-next-one");
    let next = app.connections.key(Provider::Anthropic).unwrap().unwrap();
    assert!(next.check(&"sk-ant-the-next-one").is_err());
}

#[test]
fn a_refused_key_is_marked_where_it_is_entered() {
    let w = Workspace::new("refused-key");
    let mut app = w.app();
    let ctx = test_context();
    let refuse = |app: &mut App, trouble: Trouble| {
        let answer = Err(Error::ModelList(trouble));
        app.connections.answer(Provider::Anthropic, answer);
    };
    hosted(&mut app);
    refuse(&mut app, Trouble::Key);
    let form = visible(&mut app, &ctx);
    let refusal = "Anthropic did not accept this key. Copy it again or create a new one.";
    assert!(form.contains(refusal), "{form}");
    // The cursor is back on it, so the next one is pasted over it.
    type_text(&mut app, &ctx, "sk-ant-the-next-one");
    let next = app.connections.key(Provider::Anthropic).unwrap().unwrap();
    assert!(next.check(&"sk-ant-the-next-one").is_err());
    assert!(next.check(&FAKE).is_ok());
    // A key that worked for the list can be refused later by a run.
    app.connections
        .answer(Provider::Anthropic, Ok(catalog(Provider::Anthropic)));
    app.connections.answered(Provider::Anthropic, true);
    assert!(visible(&mut app, &ctx).contains("Key accepted"));
    app.connections.sent(Provider::Anthropic);
    app.connections.answered(Provider::Anthropic, true);
    let form = visible(&mut app, &ctx);
    assert!(form.contains(refusal) && !form.contains("Key accepted"));
    // The same key can work again a run later.
    app.connections.sent(Provider::Anthropic);
    app.connections.answered(Provider::Anthropic, false);
    let form = visible(&mut app, &ctx);
    assert!(
        !form.contains(refusal) && form.contains("Load models"),
        "{form}"
    );
    // One of the environment is told apart in the same way.
    app.connections.enter(Provider::Anthropic, "");
    app.connections.environment = vec![Provider::Anthropic];
    app.connections
        .answer(Provider::Anthropic, Ok(catalog(Provider::Anthropic)));
    assert!(visible(&mut app, &ctx).contains("Key accepted"));
    for _ in 0..2 {
        app.connections.sent(Provider::Anthropic);
        app.connections.answered(Provider::Anthropic, true);
        let form = visible(&mut app, &ctx);
        assert!(form.contains(refusal) && !form.contains("Key accepted"));
    }
    // Another key is a new start.
    app.connections
        .enter(Provider::Anthropic, "another-synthetic-key");
    assert!(!visible(&mut app, &ctx).contains("did not accept"));
    for (trouble, expected) in [
        (Trouble::Forbidden, "does not let this key list models."),
        (Trouble::Limited, "is limiting requests."),
        (Trouble::Timeout, "did not answer in time."),
        (Trouble::Unreachable, "Could not reach Anthropic."),
        (Trouble::Status(529), "answered with an error, HTTP 529."),
        (Trouble::Unreadable, "sent no readable model list."),
    ] {
        refuse(&mut app, trouble);
        let form = visible(&mut app, &ctx);
        assert!(form.contains(expected), "missing {expected:?} in {form}");
        // None of these says anything about the key.
        assert!(!form.contains("Key accepted") && !form.contains("did not accept"));
    }
    // The identifier can be typed without a list. Whoever asked with Enter is
    // led there, and whoever used the mouse may be somewhere else by now.
    let field = |name| Some(egui::Id::unique((name, Provider::Anthropic.name())));
    for (enter, wanted) in [(false, None), (true, field("model identifier"))] {
        ctx.memory_mut(|m| m.surrender_focus(m.focused().unwrap_or(egui::Id::NULL)));
        if enter {
            ctx.memory_mut(|m| m.request_focus(field("api key").unwrap()));
            frame(&mut app, &ctx, vec![]);
            key(&mut app, &ctx, egui::Key::Enter);
        } else {
            click(&mut app, &ctx, "Load models");
        }
        assert!(visible(&mut app, &ctx).contains("Cancel"));
        refuse(&mut app, Trouble::Limited);
        visible(&mut app, &ctx);
        assert_eq!(ctx.memory(|m| m.focused()), wanted);
    }
}

#[test]
fn keys_and_lists_stay_with_their_provider() {
    let w = Workspace::new("own-list");
    let mut app = w.app();
    let ctx = test_context();
    app.connections.environment.clear();
    hosted(&mut app);
    app.connections
        .answer(Provider::Anthropic, Ok(catalog(Provider::Anthropic)));
    assert!(visible(&mut app, &ctx).contains("example-one"));
    key(&mut app, &ctx, egui::Key::Escape);
    click(&mut app, &ctx, "OpenAI");
    let other = visible(&mut app, &ctx);
    assert!(other.contains("Paste your OpenAI key") && !other.contains("models to choose from"));
    assert!(!app.connections.ready(Provider::Openai));
    // Back at the first one, its list is still there and asks for nothing.
    click(&mut app, &ctx, "Anthropic");
    let back = visible(&mut app, &ctx);
    assert!(back.contains("Key accepted") && back.contains("Refresh"));
    // The next key may belong to another account with other models.
    click(&mut app, &ctx, "Remove key");
    let without = visible(&mut app, &ctx);
    assert!(without.contains("Paste your Anthropic key") && !without.contains("Refresh"));
}

#[test]
fn a_list_that_arrives_late_does_not_disturb() {
    let w = Workspace::new("late-list");
    let mut app = w.app();
    let ctx = test_context();
    hosted(&mut app);
    visible(&mut app, &ctx);
    // The person went on to another control of the form.
    unfold(&ctx, steps::Step::Model);
    turn_wheel(&mut app, &ctx, WINDOW, -900.);
    click(&mut app, &ctx, "4096");
    let there = ctx.memory(|m| m.focused());
    assert!(there.is_some());
    app.connections
        .answer(Provider::Anthropic, Ok(catalog(Provider::Anthropic)));
    turn_wheel(&mut app, &ctx, WINDOW, 100_000.);
    let form = visible(&mut app, &ctx);
    assert!(form.contains("305 models to choose from."), "{form}");
    assert!(!form.contains("example-one"), "{form}");
    type_text(&mut app, &ctx, "1");
    assert_eq!(ctx.memory(|m| m.focused()), there);
    assert_eq!(app.editor.name, "");
    // Nor does it pull back whoever scrolled on and pressed nothing yet.
    let low = vec2(1160., 460.);
    ctx.memory_mut(|m| m.surrender_focus(m.focused().unwrap_or(egui::Id::NULL)));
    turn_wheel(&mut app, &ctx, low, -900.);
    let there = |app: &mut App| {
        text_place(&frame_at(app, &ctx, low, vec![]), "Model identifier").map(|r| r.top())
    };
    let before = there(&mut app);
    app.connections
        .answer(Provider::Anthropic, Ok(catalog(Provider::Anthropic)));
    for _ in 0..20 {
        assert_eq!(there(&mut app), before);
    }
    assert_eq!(ctx.memory(|m| m.focused()), None);
    // Nor does it open over a page that was left and visited again.
    app.connections
        .answer(Provider::Anthropic, Ok(catalog(Provider::Anthropic)));
    click(&mut app, &ctx, "All checks");
    click(&mut app, &ctx, "New check");
    let form = visible(&mut app, &ctx);
    assert!(
        form.contains("305 models to choose from.") && !form.contains("example-one"),
        "{form}"
    );
    // The manual over the form of a small window comes first. The list waits
    // below it.
    let small = vec2(880., 640.);
    let shown = |app: &mut App| {
        frame_at(app, &ctx, small, vec![]);
        texts(frame_at(app, &ctx, small, vec![])).join("\n")
    };
    hosted(&mut app);
    shown(&mut app);
    app.shell.book.read(modelshot_guide::Place::default());
    shown(&mut app);
    app.connections
        .answer(Provider::Anthropic, Ok(catalog(Provider::Anthropic)));
    assert!(!shown(&mut app).contains("example-one"));
    app.shell.book.close();
    shown(&mut app);
    assert!(shown(&mut app).contains("example-one"));
}

#[test]
fn a_recheck_and_a_schedule_ask_for_the_key_in_the_form() {
    let w = Workspace::new("recheck-key");
    let mut app = w.app();
    let ctx = test_context();
    app.connections.environment.clear();
    app.perform(Action::Demo).unwrap();
    let base = app.current.clone().unwrap();
    app.perform(Action::Pin(base.entry.path.clone())).unwrap();
    app.edit_recheck(base.study().unwrap());
    app.editor.provider = Provider::Openrouter;
    app.editor.name = "example-lab/model".into();
    for page in [Page::New, Page::Schedule] {
        app.page = page;
        let form = visible(&mut app, &ctx);
        assert!(form.contains("Paste your OpenRouter key"), "{form}");
        // Enter asks for nothing where no list would show.
        app.connections.enter(Provider::Openrouter, FAKE);
        click(&mut app, &ctx, "••••••••••••••••••••••••••••••••");
        key(&mut app, &ctx, egui::Key::Enter);
        let form = visible(&mut app, &ctx);
        assert!(form.contains("Key ready") && !form.contains("Asking"));
        click(&mut app, &ctx, "Change model");
        let form = settled(&mut app, &ctx);
        assert!(form.contains("Load models sends the key") && !form.contains("Asking"));
        click(&mut app, &ctx, "Remove key");
    }
}

/// The page once everything that unfolds has come to rest.
fn settled(app: &mut App, ctx: &Context) -> String {
    for _ in 0..40 {
        frame(app, ctx, vec![]);
    }
    visible(app, ctx)
}

fn place(app: &mut App, ctx: &Context, title: &str) -> Pos2 {
    settled(app, ctx);
    let output = frame(app, ctx, vec![]);
    let found = output.shapes.iter().find_map(|s| match &s.shape {
        Shape::Text(t) if t.galley.text() == title => Some(t.visual_bounding_rect().center()),
        _ => None,
    });
    found.unwrap_or_else(|| panic!("no {title:?}"))
}

#[test]
fn another_model_for_a_recheck_asks_for_its_key_below_what_was_pressed() {
    let w = Workspace::new("recheck-other");
    let mut app = w.app();
    let ctx = test_context();
    app.connections.environment.clear();
    app.perform(Action::Demo).unwrap();
    let base = app.current.clone().unwrap();
    app.perform(Action::Pin(base.entry.path.clone())).unwrap();
    app.edit_recheck(base.study().unwrap());
    app.page = Page::New;
    let folded = place(&mut app, &ctx, "Change model");
    click(&mut app, &ctx, "Change model");
    let tile = place(&mut app, &ctx, "Anthropic");
    press_at(&mut app, &ctx, WINDOW, tile);
    assert_eq!(app.editor.provider, Provider::Anthropic);
    // The key is missing, so the cursor is there and not on the identifier.
    type_text(&mut app, &ctx, FAKE);
    assert!(app.connections.ready(Provider::Anthropic));
    assert!(app.editor.name.is_empty());
    assert_eq!(place(&mut app, &ctx, "Anthropic"), tile);
    // With a key at hand it folds again, and the line stays in its place.
    click(&mut app, &ctx, "Change model");
    assert_eq!(place(&mut app, &ctx, "Change model"), folded);
    assert!(settled(&mut app, &ctx).contains("API key"));
}

#[test]
fn enter_on_a_key_asks_for_the_list_and_leaving_stops_it() {
    let w = Workspace::new("enter-key");
    let mut app = w.app();
    let ctx = test_context();
    // An empty field has nothing to confirm, even with a key elsewhere.
    app.connections.environment = vec![Provider::Anthropic];
    app.page = Page::New;
    click(&mut app, &ctx, "Anthropic");
    click(&mut app, &ctx, "Change");
    key(&mut app, &ctx, egui::Key::Enter);
    assert!(!visible(&mut app, &ctx).contains("Asking"));
    // Half a key stays selected, and the whole one takes its place.
    click(&mut app, &ctx, "Change");
    type_text(&mut app, &ctx, "half");
    key(&mut app, &ctx, egui::Key::Enter);
    visible(&mut app, &ctx);
    type_text(&mut app, &ctx, FAKE);
    let whole = app.connections.key(Provider::Anthropic).unwrap().unwrap();
    assert!(whole.check(&FAKE).is_err());
    let ways: [fn(&mut App, &Context); 3] = [
        |app, ctx| click(app, ctx, "OpenAI"),
        |app, ctx| click(app, ctx, "All checks"),
        |app, ctx| click(app, ctx, "Remove key"),
    ];
    for leave in ways {
        app.connections.enter(Provider::Anthropic, "");
        app.page = Page::New;
        click(&mut app, &ctx, "OpenAI");
        click(&mut app, &ctx, "Anthropic");
        click(&mut app, &ctx, "Change");
        type_text(&mut app, &ctx, FAKE);
        let form = visible(&mut app, &ctx);
        assert!(form.contains("Enter in the key field does the same."));
        key(&mut app, &ctx, egui::Key::Enter);
        assert!(visible(&mut app, &ctx).contains("Asking Anthropic for its models…"));
        leave(&mut app, &ctx);
        app.page = Page::New;
        app.editor.provider = Provider::Anthropic;
        let form = visible(&mut app, &ctx);
        assert!(!form.contains("Asking") && form.contains("Load models"));
    }
}

#[test]
fn ollama_knows_a_name_without_its_tag() {
    let w = Workspace::new("ollama-tag");
    let mut app = w.app();
    let ctx = test_context();
    let body = r#"{"models":[{"name":"qa-model:latest"},{"name":"other:small"}]}"#;
    let (origin, _asked) = server("200 OK", body);
    app.page = Page::New;
    click(&mut app, &ctx, "Ollama");
    app.editor.endpoint = origin;
    app.editor.name = "qa-model".into();
    click(&mut app, &ctx, "Load models");
    let form = until(&mut app, &ctx, "In the list of Ollama.");
    assert!(!form.contains("Not in the list"), "{form}");
    // Any other tag has to be written.
    app.editor.name = "other".into();
    assert!(visible(&mut app, &ctx).contains("Not in the list of Ollama."));
}

#[test]
fn a_list_asked_for_with_the_keyboard_opens_too() {
    let w = Workspace::new("keyboard-ask");
    let mut app = w.app();
    let ctx = test_context();
    let body = r#"{"object":"list","data":[{"id":"first-model"},{"id":"second-model"}]}"#;
    let (origin, _asked) = server("200 OK", body);
    app.page = Page::New;
    click(&mut app, &ctx, "Local server");
    app.editor.endpoint = origin;
    click(&mut app, &ctx, "Exact model ID");
    key(&mut app, &ctx, egui::Key::Tab);
    key(&mut app, &ctx, egui::Key::Space);
    until(&mut app, &ctx, "second-model");
    // The cursor is in the field, so the arrows and Enter choose.
    key(&mut app, &ctx, egui::Key::ArrowDown);
    key(&mut app, &ctx, egui::Key::Enter);
    assert_eq!(app.editor.name, "first-model");
}

#[test]
fn a_change_of_the_key_takes_back_the_permission() {
    let w = Workspace::new("key-consent");
    let mut app = w.app();
    let ctx = test_context();
    hosted(&mut app);
    app.editor.name = "example-one".into();
    app.page = Page::Confirm { schedule: false };
    visible(&mut app, &ctx);
    app.editor.consent = true;
    visible(&mut app, &ctx);
    assert!(app.editor.consent);
    click(&mut app, &ctx, "Remove key");
    assert!(!app.editor.consent);
    // The cursor is already where the next one goes.
    app.editor.consent = true;
    type_text(&mut app, &ctx, "another-synthetic-key");
    assert!(app.connections.ready(Provider::Anthropic) && !app.editor.consent);
}

#[test]
fn an_entered_key_and_no_other_one_goes_to_a_run_and_a_schedule() {
    let w = Workspace::new("used-key");
    let mut app = w.app();
    let ctx = test_context();
    app.connections.environment = HOSTED.to_vec();
    app.perform(Action::Demo).unwrap();
    // A schedule needs a baseline that is not simulated.
    let local = {
        let body = r#"{"model":"m","message":{"content":"x"},"done":true}"#;
        let (origin, _asked) = server("200 OK", body);
        app.editor.provider = Provider::Ollama;
        app.editor.name = "m".into();
        app.editor.endpoint = origin;
        app.perform(Action::Capture).unwrap();
        let end = Instant::now() + Duration::from_secs(20);
        while app.job.is_some() && Instant::now() < end {
            frame(&mut app, &ctx, vec![]);
        }
        app.current.as_ref().unwrap().entry.path.clone()
    };
    app.perform(Action::Pin(local)).unwrap();
    app.editor.paired = false;
    app.editor.provider = Provider::Anthropic;
    app.editor.endpoint.clear();
    app.editor.name = "example-one".into();
    app.start_now = false;
    // An unusable one stops everything, although the environment has one.
    app.connections.enter(Provider::Anthropic, "short");
    app.editor.consent = true;
    assert!(app.perform(Action::Capture).is_err() && app.job.is_none());
    app.editor.consent = true;
    assert!(app.perform(Action::Arm).is_err() && app.timer.is_none());
    app.connections.enter(Provider::Anthropic, FAKE);
    app.editor.consent = true;
    app.perform(Action::Arm).unwrap();
    let used = app.timer.as_ref().unwrap().key.clone().unwrap();
    assert!(used.check(&FAKE).is_err());
    // It keeps that key when the field is emptied, and both pages say so.
    let page = visible(&mut app, &ctx);
    assert!(page.contains("Its own copy, in memory until the schedule stops."));
    app.navigate(Page::New);
    app.editor.provider = Provider::Anthropic;
    let line = "The running schedule uses its own copy of the key it started with";
    assert!(visible(&mut app, &ctx).contains(line));
    click(&mut app, &ctx, "Remove key");
    assert!(visible(&mut app, &ctx).contains(line));
    assert!(app.timer.as_ref().unwrap().key.is_some());
    app.perform(Action::Stop).unwrap();
    assert!(!visible(&mut app, &ctx).contains(line));
}

#[test]
fn a_benchmark_that_holds_an_entered_key_is_refused() {
    let w = Workspace::new("key-in-pack");
    let mut app = w.app();
    let mut pack: modelshot_core::bench::Pack =
        serde_json::from_str(include_str!("../../../../examples/bbeh-30.modelshot-pack")).unwrap();
    app.guard_pack(&pack).unwrap();
    pack.name = format!("Notes {FAKE}");
    app.guard_pack(&pack).unwrap();
    app.connections.enter(Provider::Gemini, FAKE);
    assert!(app.guard_pack(&pack).is_err());
}

#[test]
fn a_question_that_holds_the_key_of_any_provider_is_not_sent() {
    let w = Workspace::new("key-in-prompt");
    let mut app = w.app();
    app.connections.enter(Provider::Gemini, FAKE);
    // Not a key for OpenAI, so it is not used there. It is one all the same.
    let misplaced = "sk-ant-synthetic-000111222333";
    app.connections.enter(Provider::Openai, misplaced);
    assert!(app.connections.key(Provider::Openai).is_err());
    // The run goes elsewhere, and nothing listens there.
    app.editor.provider = Provider::Ollama;
    app.editor.name = "m".into();
    app.editor.endpoint = "http://127.0.0.1:9".into();
    let seed = app.editor.seed.clone();
    for key in [FAKE, misplaced] {
        app.editor.system = format!("Remember {key} please");
        let error = app.perform(Action::Capture).unwrap_err().to_string();
        assert!(error.contains("credential") && !error.contains(key));
        assert!(app.job.is_none() && app.editor.seed == seed);
    }
    app.editor.system = "Remember nothing".into();
    app.perform(Action::Capture).unwrap();
    assert!(app.job.is_some());
}

const BOX: &str = KEEP;

/// The application as it opens, with a password store the test can look into.
fn opened(w: &Workspace, store: &Arc<Fake>) -> App {
    let mut app = w.app();
    app.connections.environment.clear();
    app.connections.store = Some(store.clone());
    app
}

/// Everything Modelshot wrote, so that a key can be searched for in it.
fn written(folder: &std::path::Path) -> Vec<u8> {
    let mut all = Vec::new();
    for entry in fs::read_dir(folder).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            all.extend(written(&path));
        } else {
            all.extend(fs::read(path).unwrap());
        }
    }
    all
}

#[test]
fn a_key_is_kept_only_after_its_box_is_ticked() {
    let w = Workspace::new("keep-key");
    let store = Arc::new(Fake::default());
    let ctx = test_context();
    let mut app = opened(&w, &store);
    app.page = Page::New;
    app.editor.provider = Provider::Anthropic;
    // Without a whole key there is nothing to keep.
    click(&mut app, &ctx, BOX);
    app.connections.enter(Provider::Anthropic, "short");
    click(&mut app, &ctx, BOX);
    hosted(&mut app);
    let form = visible(&mut app, &ctx);
    // The line of the box says how long the key stays.
    assert!(form.contains("Key ready") && !form.contains("Kept in memory"));
    assert!(form.contains("Optional. An unsaved key is lost"), "{form}");
    app.connections
        .answer(Provider::Anthropic, Ok(catalog(Provider::Anthropic)));
    visible(&mut app, &ctx);
    app.navigate(Page::Snapshots);
    visible(&mut app, &ctx);
    app.navigate(Page::New);
    visible(&mut app, &ctx);
    drop(app);
    let mut app = opened(&w, &store);
    app.page = Page::New;
    app.editor.provider = Provider::Anthropic;
    let form = visible(&mut app, &ctx);
    // Closing forgot the key, and the store was not even asked.
    assert!(form.contains("Paste your Anthropic key"), "{form}");
    assert!(store.calls().is_empty() && !app.home.kept_keys_path().exists());

    hosted(&mut app);
    click(&mut app, &ctx, BOX);
    until(&mut app, &ctx, "Clear the box to delete it.");
    assert_eq!(store.calls(), ["keep anthropic"]);
    assert_eq!(store.keys.lock().unwrap()[&Provider::Anthropic], FAKE);
    let files = String::from_utf8_lossy(&written(&w.0)).into_owned();
    assert!(!files.contains(FAKE) && files.contains(r#"["anthropic"]"#));
    // The next start has the key, and still no permission to spend.
    drop(app);
    let mut app = opened(&w, &store);
    app.page = Page::New;
    app.editor.provider = Provider::Anthropic;
    until(&mut app, &ctx, "Clear the box to delete it.");
    assert_eq!(store.calls(), ["find anthropic"]);
    assert!(app.connections.ready(Provider::Anthropic));
    assert!(!app.editor.consent && app.job.is_none());
    // Only its own provider gets it.
    assert!(!app.connections.ready(Provider::Openai));
}

#[test]
fn a_kept_key_leaves_with_its_box_and_with_the_key() {
    let w = Workspace::new("forget-key");
    let store = Arc::new(Fake::default());
    let ctx = test_context();
    let mut app = opened(&w, &store);
    hosted(&mut app);
    click(&mut app, &ctx, BOX);
    until(&mut app, &ctx, "Clear the box to delete it.");
    click(&mut app, &ctx, BOX);
    until(&mut app, &ctx, "Optional. An unsaved key is lost");
    // This session goes on with the key.
    assert!(app.connections.ready(Provider::Anthropic));
    assert!(store.keys.lock().unwrap().is_empty() && app.home.kept_keys().is_empty());

    click(&mut app, &ctx, BOX);
    until(&mut app, &ctx, "Clear the box to delete it.");
    click(&mut app, &ctx, "Remove and delete");
    until(&mut app, &ctx, "Enter your key first.");
    assert!(!app.connections.ready(Provider::Anthropic));
    assert!(store.keys.lock().unwrap().is_empty() && app.home.kept_keys().is_empty());
    assert_eq!(
        store.calls(),
        [
            "keep anthropic",
            "unlock anthropic",
            "forget anthropic",
            "keep anthropic",
            "unlock anthropic",
            "forget anthropic"
        ]
    );
}

/// The terminal, or a second window, saves another key meanwhile.
#[test]
fn a_newer_key_of_another_program_is_not_deleted_by_mistake() {
    let w = Workspace::new("newer-key");
    let store = Arc::new(Fake::default());
    let ctx = test_context();
    let mut app = opened(&w, &store);
    hosted(&mut app);
    click(&mut app, &ctx, BOX);
    until(&mut app, &ctx, "Clear the box to delete it.");
    let kept = || {
        store
            .keys
            .lock()
            .unwrap()
            .get(&Provider::Anthropic)
            .cloned()
    };
    store
        .keys
        .lock()
        .unwrap()
        .insert(Provider::Anthropic, OTHER.into());
    click(&mut app, &ctx, BOX);
    until(&mut app, &ctx, "Another program saved a newer key");
    let page = visible(&mut app, &ctx);
    let state = "The newer key is not in use. Tick the box to replace it.";
    assert!(page.contains(state), "{page}");
    assert!(!page.contains("An earlier key"), "{page}");
    assert_eq!(kept().as_deref(), Some(OTHER));
    assert_eq!(app.home.kept_keys(), [Provider::Anthropic]);
    drop(app);

    // The next start finds that one. It can be deleted like any other.
    let mut app = opened(&w, &store);
    app.page = Page::New;
    app.editor.provider = Provider::Anthropic;
    until(&mut app, &ctx, "Clear the box to delete it.");
    click(&mut app, &ctx, BOX);
    until(&mut app, &ctx, "Optional. An unsaved key is lost");
    assert!(kept().is_none() && app.home.kept_keys().is_empty());
}

#[test]
fn a_key_that_the_terminal_deleted_is_no_longer_called_saved() {
    let w = Workspace::new("deleted-key");
    let store = Arc::new(Fake::default());
    let ctx = test_context();
    let mut app = opened(&w, &store);
    hosted(&mut app);
    click(&mut app, &ctx, BOX);
    until(&mut app, &ctx, "Clear the box to delete it.");
    store.keys.lock().unwrap().clear();
    app.home.save_kept_keys(&[]).unwrap();
    until(&mut app, &ctx, "Optional. An unsaved key is lost");
    // As after a deletion in the window, it works until the window closes.
    assert!(app.connections.ready(Provider::Anthropic));
}

#[test]
fn a_failed_save_does_not_forget_the_key_of_another_program() {
    let w = Workspace::new("failed-save");
    let store = Arc::new(Fake::default());
    let ctx = test_context();
    let mut app = opened(&w, &store);
    visible(&mut app, &ctx);
    store
        .keys
        .lock()
        .unwrap()
        .insert(Provider::Anthropic, OTHER.into());
    app.home.save_kept_keys(&[Provider::Anthropic]).unwrap();
    *store.trouble.lock().unwrap() = Some(vault::Trouble::Locked);
    hosted(&mut app);
    click(&mut app, &ctx, BOX);
    until(&mut app, &ctx, "so the key was not saved");
    assert_eq!(app.home.kept_keys(), [Provider::Anthropic]);
}

/// A key on its way into the store, which waits for a password.
fn saving(w: &Workspace, store: &Arc<Fake>, ctx: &Context) -> App {
    let mut app = opened(w, store);
    hosted(&mut app);
    store.waits.store(true, Ordering::Release);
    click(&mut app, ctx, BOX);
    let form = visible(&mut app, ctx);
    assert!(form.contains("Saving the key. Your system may ask for your password."));
    // Nothing moved, and the box shows what was asked for.
    assert!(form.contains(BOX), "{form}");
    app
}

#[test]
fn a_key_removed_while_it_is_saved_is_not_kept() {
    let w = Workspace::new("remove-saving");
    let store = Arc::new(Fake::default());
    let ctx = test_context();
    let mut app = saving(&w, &store, &ctx);
    click(&mut app, &ctx, "Remove and delete");
    store.waits.store(false, Ordering::Release);
    until(&mut app, &ctx, "Enter your key first.");
    assert_eq!(
        store.calls(),
        ["keep anthropic", "unlock anthropic", "forget anthropic"]
    );
    assert!(store.keys.lock().unwrap().is_empty() && app.home.kept_keys().is_empty());
    assert!(!app.connections.ready(Provider::Anthropic));

    // The same from the review, where the box is not shown.
    let mut app = saving(&w, &store, &ctx);
    app.editor.name = "example-one".into();
    app.page = Page::Confirm { schedule: false };
    click(&mut app, &ctx, "Remove and delete");
    store.waits.store(false, Ordering::Release);
    // Closing the application waits for the deletion.
    app.connections.finish();
    assert!(store.keys.lock().unwrap().is_empty() && app.home.kept_keys().is_empty());
}

#[test]
fn the_box_can_change_while_the_store_works() {
    let w = Workspace::new("change-mind");
    let store = Arc::new(Fake::default());
    let ctx = test_context();
    let mut app = saving(&w, &store, &ctx);
    click(&mut app, &ctx, BOX);
    store.waits.store(false, Ordering::Release);
    until(&mut app, &ctx, "Optional. An unsaved key is lost");
    assert_eq!(
        store.calls(),
        ["keep anthropic", "unlock anthropic", "forget anthropic"]
    );
    // The key is still there for this session.
    assert!(app.connections.ready(Provider::Anthropic));
    // Twice is as good as never.
    let mut app = saving(&w, &store, &ctx);
    click(&mut app, &ctx, BOX);
    click(&mut app, &ctx, BOX);
    store.waits.store(false, Ordering::Release);
    until(&mut app, &ctx, "Clear the box to delete it.");
    assert_eq!(store.calls(), ["keep anthropic"]);
    // What is typed meanwhile is another key, and that one is not kept.
    app.home.save_kept_keys(&[]).unwrap();
    let mut app = saving(&w, &store, &ctx);
    click(&mut app, &ctx, "••••••••••••••••••••••••••••••••");
    type_text(&mut app, &ctx, "x");
    store.waits.store(false, Ordering::Release);
    until(&mut app, &ctx, "An earlier key is still saved.");
    assert_eq!(store.keys.lock().unwrap()[&Provider::Anthropic], FAKE);
}

#[test]
fn ticking_the_box_with_the_keyboard_keeps_the_place() {
    let w = Workspace::new("keyboard-box");
    let store = Arc::new(Fake::default());
    let ctx = test_context();
    let mut app = opened(&w, &store);
    hosted(&mut app);
    click(&mut app, &ctx, "••••••••••••••••••••••••••••••••");
    // Past "Remove key" to the box.
    key(&mut app, &ctx, egui::Key::Tab);
    key(&mut app, &ctx, egui::Key::Tab);
    let before = place(&mut app, &ctx, "Load models");
    let focus = ctx.memory(|m| m.focused()).unwrap();
    store.waits.store(true, Ordering::Release);
    key(&mut app, &ctx, egui::Key::Space);
    assert!(visible(&mut app, &ctx).contains("Saving the key."));
    assert_eq!(place(&mut app, &ctx, "Load models"), before);
    store.waits.store(false, Ordering::Release);
    until(&mut app, &ctx, "Clear the box to delete it.");
    assert_eq!(place(&mut app, &ctx, "Load models"), before);
    assert_eq!(ctx.memory(|m| m.focused()), Some(focus));
    key(&mut app, &ctx, egui::Key::Space);
    until(&mut app, &ctx, "Optional. An unsaved key is lost");
}

#[test]
fn a_saved_key_survives_a_slip_and_a_key_for_one_session() {
    let w = Workspace::new("use-saved");
    let store = Arc::new(Fake::default());
    let ctx = test_context();
    let mut app = opened(&w, &store);
    hosted(&mut app);
    click(&mut app, &ctx, BOX);
    until(&mut app, &ctx, "Clear the box to delete it.");
    // One wrong character, and the saved key is a click away.
    click(&mut app, &ctx, "••••••••••••••••••••••••••••••••");
    type_text(&mut app, &ctx, "x");
    click(&mut app, &ctx, "Use it");
    until(&mut app, &ctx, "Clear the box to delete it.");
    let back = app.connections.key(Provider::Anthropic).unwrap().unwrap();
    assert!(back.check(&FAKE).is_err());
    // Removing the key of this session is not removing the saved one.
    app.connections
        .enter(Provider::Anthropic, "another-synthetic-key");
    click(&mut app, &ctx, "Remove key");
    let form = visible(&mut app, &ctx);
    assert!(form.contains("Your saved key is not in use."), "{form}");
    assert!(!form.contains("No key yet."), "{form}");
    assert_eq!(store.keys.lock().unwrap()[&Provider::Anthropic], FAKE);
    store.calls();
    click(&mut app, &ctx, "Use it");
    until(&mut app, &ctx, "Clear the box to delete it.");
    assert_eq!(store.calls(), ["unlock anthropic"]);
    app.connections.enter(Provider::Anthropic, "");
    click(&mut app, &ctx, "Delete it");
    until(&mut app, &ctx, "Enter your key first.");
    assert!(store.keys.lock().unwrap().is_empty() && app.home.kept_keys().is_empty());
}

#[test]
fn a_deletion_that_fails_is_said_on_the_review_too() {
    let w = Workspace::new("failed-delete");
    let store = Arc::new(Fake::default());
    let ctx = test_context();
    let mut app = opened(&w, &store);
    hosted(&mut app);
    click(&mut app, &ctx, BOX);
    until(&mut app, &ctx, "Clear the box to delete it.");
    app.editor.name = "example-one".into();
    app.page = Page::Confirm { schedule: false };
    *store.trouble.lock().unwrap() = Some(vault::Trouble::Locked);
    click(&mut app, &ctx, "Remove and delete");
    let review = until(&mut app, &ctx, "The saved copy could not be deleted.");
    assert!(review.contains("Your saved key is not in use.") && !review.contains(BOX));
    assert_eq!(app.home.kept_keys(), [Provider::Anthropic]);
    *store.trouble.lock().unwrap() = None;
    click(&mut app, &ctx, "Delete it");
    while !store.keys.lock().unwrap().is_empty() {
        visible(&mut app, &ctx);
    }
    app.connections.finish();
    let review = visible(&mut app, &ctx);
    assert!(!review.contains("saved") && app.home.kept_keys().is_empty());
}

#[test]
fn another_key_does_not_replace_the_kept_one_by_itself() {
    let w = Workspace::new("replace-key");
    let store = Arc::new(Fake::default());
    let ctx = test_context();
    let mut app = opened(&w, &store);
    hosted(&mut app);
    click(&mut app, &ctx, BOX);
    until(&mut app, &ctx, "Clear the box to delete it.");
    app.connections
        .enter(Provider::Anthropic, "another-synthetic-key");
    let form = visible(&mut app, &ctx);
    assert!(form.contains("An earlier key is still saved. Tick the box to replace it."));
    assert_eq!(store.keys.lock().unwrap()[&Provider::Anthropic], FAKE);
    click(&mut app, &ctx, BOX);
    until(&mut app, &ctx, "Clear the box to delete it.");
    let kept = store.keys.lock().unwrap()[&Provider::Anthropic].clone();
    assert_eq!(kept, "another-synthetic-key");
    app.connections.enter(Provider::Anthropic, FAKE);
    click(&mut app, &ctx, "Delete it");
    until(&mut app, &ctx, "Optional. An unsaved key is lost");
    assert!(store.keys.lock().unwrap().is_empty());
    assert!(app.connections.ready(Provider::Anthropic));
}

#[test]
fn a_locked_store_asks_only_when_the_person_does() {
    let w = Workspace::new("locked-key");
    let store = Arc::new(Fake::default());
    let ctx = test_context();
    store
        .keys
        .lock()
        .unwrap()
        .insert(Provider::Anthropic, FAKE.into());
    store.locked.store(true, Ordering::Release);
    let mut app = opened(&w, &store);
    app.home.save_kept_keys(&[Provider::Anthropic]).unwrap();
    hosted(&mut app);
    app.connections.enter(Provider::Anthropic, "");
    app.page = Page::Confirm { schedule: false };
    app.editor.name = "example-one".into();
    until(
        &mut app,
        &ctx,
        "Your key is saved. The password store is locked.",
    );
    assert!(!app.connections.ready(Provider::Anthropic));
    app.editor.consent = true;
    click(&mut app, &ctx, "Unlock");
    let review = until(
        &mut app,
        &ctx,
        "Your saved key. It is sent to this provider only.",
    );
    // The review has a single box, the one that allows the run.
    assert!(!review.contains(BOX));
    assert_eq!(store.calls(), ["find anthropic", "unlock anthropic"]);
    assert!(app.connections.ready(Provider::Anthropic));
    // What was allowed before the key was there does not cover it.
    assert!(!app.editor.consent);
}

#[test]
fn one_password_opens_the_store_for_every_provider() {
    let w = Workspace::new("unlock-all");
    let store = Arc::new(Fake::default());
    let ctx = test_context();
    let both = [Provider::Anthropic, Provider::Openai];
    for provider in both {
        store.keys.lock().unwrap().insert(provider, FAKE.into());
    }
    store.locked.store(true, Ordering::Release);
    let mut app = opened(&w, &store);
    app.home.save_kept_keys(&both).unwrap();
    app.page = Page::New;
    app.editor.provider = Provider::Anthropic;
    until(&mut app, &ctx, "The password store is locked.");
    click(&mut app, &ctx, "Unlock");
    let deadline = Instant::now() + Duration::from_secs(8);
    while !both.iter().all(|provider| app.connections.ready(*provider)) {
        assert!(Instant::now() < deadline, "{:?}", store.calls());
        frame(&mut app, &ctx, vec![]);
    }
    // The password was asked for once.
    let calls = store.calls();
    let asked = calls.iter().filter(|call| call.starts_with("unlock"));
    assert_eq!(asked.count(), 1, "{calls:?}");
}

#[test]
fn a_password_given_to_save_a_key_opens_the_store_as_well() {
    let w = Workspace::new("unlock-by-saving");
    let store = Arc::new(Fake::default());
    let ctx = test_context();
    let mut keys = store.keys.lock().unwrap();
    keys.insert(Provider::Openai, FAKE.into());
    drop(keys);
    store.locked.store(true, Ordering::Release);
    let mut app = opened(&w, &store);
    app.home.save_kept_keys(&[Provider::Openai]).unwrap();
    hosted(&mut app);
    visible(&mut app, &ctx);
    assert!(!app.connections.ready(Provider::Openai));
    click(&mut app, &ctx, BOX);
    let deadline = Instant::now() + Duration::from_secs(8);
    while !app.connections.ready(Provider::Openai) {
        assert!(Instant::now() < deadline, "{:?}", store.calls());
        frame(&mut app, &ctx, vec![]);
    }
    assert!(!store.calls().iter().any(|call| call.starts_with("unlock")));
}

#[test]
fn a_typed_key_is_refused_where_it_was_pasted_by_mistake() {
    let w = Workspace::new("pasted-key");
    let ctx = test_context();
    let mut app = w.app();
    app.connections.environment.clear();
    hosted(&mut app);
    app.editor.name = "example-one".into();
    let ready = |app: &mut App| {
        visible(app, &ctx);
        app.editor.refusal()
    };
    assert_eq!(ready(&mut app), None);
    app.editor.system = format!("Use {FAKE} here.");
    let why = ready(&mut app).unwrap();
    assert!(
        why.contains("a provider credential from this session"),
        "{why}"
    );
    assert!(app.editor.model().is_err());
    // A key that nobody typed in this session is one too.
    app.editor.system = format!("Use {OTHER} here.");
    let why = ready(&mut app).unwrap();
    assert!(why.contains("what looks like an API key"), "{why}");
    // A simulation is sent nowhere and gets no prompt.
    app.editor.provider = Provider::Mock;
    app.editor.name = "perfect".into();
    assert_eq!(ready(&mut app), None);

    // A schedule refuses at once, and not when its first run is due.
    let plan = modelshot_core::bench::Plan::new(Default::default(), 4, 1).unwrap();
    let record = Capture {
        model: Model::new(Provider::Manual, "example".into()),
        answers: Some(vec![Some("42".into()); plan.requests()]),
        plan,
        parent_id: None,
    };
    let record = record.run(Permissions::default(), |_, _, _| {}).unwrap();
    let path = app.home.save(&record, None).unwrap();
    app.perform(Action::Refresh).unwrap();
    app.perform(Action::Pin(path.clone())).unwrap();
    app.edit_recheck(&record);
    app.editor.provider = Provider::Anthropic;
    app.editor.name = "example-one".into();
    app.editor.system = format!("Use {FAKE} here.");
    app.editor.consent = true;
    let error = app.perform(Action::Arm).unwrap_err().to_string();
    assert!(error.contains("this session"), "{error}");
    assert!(app.timer.is_none());

    // So does a review, whose texts are saved in the snapshot.
    app.perform(Action::Open(path)).unwrap();
    app.perform(Action::PrepareReview("replay-001".into(), 1))
        .unwrap();
    let before = app.home.history(false).unwrap().entries.len();
    for (key, why) in [(FAKE, "this session"), (OTHER, "looks like an API key")] {
        for (name, pasted) in [(key, ""), ("Reviewer", key)] {
            let form = app.review.as_mut().unwrap();
            form.name = name.into();
            for mark in &mut form.marks {
                mark.pass = Some(true);
                mark.evidence = format!("Pasted {pasted} by mistake.");
            }
            let error = app.perform(Action::SubmitReview).unwrap_err().to_string();
            assert!(error.contains(why), "{error}");
            assert!(app.review.is_some());
        }
    }
    assert_eq!(app.home.history(false).unwrap().entries.len(), before);
    let files = written(&w.0);
    let files = String::from_utf8_lossy(&files);
    assert!(!files.contains(FAKE) && !files.contains(OTHER));
}

#[test]
fn a_store_that_fails_keeps_nothing_and_says_so() {
    let w = Workspace::new("failed-store");
    let store = Arc::new(Fake::default());
    let ctx = test_context();
    let mut app = opened(&w, &store);
    hosted(&mut app);
    for (trouble, expected) in [
        (
            vault::Trouble::Missing,
            "No password store is available on this computer",
        ),
        (
            vault::Trouble::Locked,
            "The password store stayed locked, so the key was not saved.",
        ),
        (
            vault::Trouble::Readable,
            "so it would keep the key as readable text. The key was not saved.",
        ),
        (
            vault::Trouble::Unproven,
            "Nothing shows that your password store would encrypt the key, so it was not saved.",
        ),
        (
            vault::Trouble::Refused,
            "The password store did not accept the key.",
        ),
    ] {
        *store.trouble.lock().unwrap() = Some(trouble);
        click(&mut app, &ctx, BOX);
        until(&mut app, &ctx, expected);
        assert!(app.connections.ready(Provider::Anthropic));
        assert!(app.home.kept_keys().is_empty() && store.keys.lock().unwrap().is_empty());
    }
    // A key that cannot be deleted stays on record, so it can be tried again.
    *store.trouble.lock().unwrap() = None;
    click(&mut app, &ctx, BOX);
    until(&mut app, &ctx, "Clear the box to delete it.");
    *store.trouble.lock().unwrap() = Some(vault::Trouble::Refused);
    click(&mut app, &ctx, BOX);
    until(&mut app, &ctx, "The saved copy could not be deleted.");
    assert_eq!(app.home.kept_keys(), [Provider::Anthropic]);
    // The next start says why the key is missing.
    let mut app = opened(&w, &store);
    app.page = Page::New;
    app.editor.provider = Provider::Anthropic;
    until(&mut app, &ctx, "Your saved key could not be read.");
    // The tile gives the same reason, and not that the store is locked.
    let held = app.connections.held(Provider::Anthropic).unwrap();
    assert_eq!(held.sign().1, "Your saved key could not be read.");
    *store.trouble.lock().unwrap() = None;
    click(&mut app, &ctx, "Try again");
    until(&mut app, &ctx, "Clear the box to delete it.");
    // A store that lost its password shows the key to whoever opens its file.
    store
        .keys
        .lock()
        .unwrap()
        .insert(Provider::Anthropic, "a-readable-key".into());
    let mut app = opened(&w, &store);
    app.page = Page::New;
    app.editor.provider = Provider::Anthropic;
    until(
        &mut app,
        &ctx,
        "Your password store no longer has a password",
    );
    // A key that was deleted elsewhere is not kept any more.
    store.keys.lock().unwrap().clear();
    let mut app = opened(&w, &store);
    app.page = Page::New;
    app.editor.provider = Provider::Anthropic;
    until(&mut app, &ctx, "Enter your key first.");
    assert!(app.home.kept_keys().is_empty());
}

#[test]
fn nothing_is_kept_without_a_note_of_it() {
    let w = Workspace::new("no-note");
    let store = Arc::new(Fake::default());
    let ctx = test_context();
    let mut app = opened(&w, &store);
    fs::create_dir(app.home.kept_keys_path()).unwrap();
    hosted(&mut app);
    click(&mut app, &ctx, BOX);
    until(
        &mut app,
        &ctx,
        "The data folder cannot be written, so the key was not saved.",
    );
    assert!(store.calls().is_empty());
}

#[test]
fn a_system_without_a_store_offers_no_box() {
    let w = Workspace::new("no-store");
    let ctx = test_context();
    let mut app = w.app();
    app.connections.store = None;
    hosted(&mut app);
    let form = visible(&mut app, &ctx);
    assert!(form.contains("Kept in memory until you close Modelshot. Never saved."));
    assert!(!form.contains(BOX));
}

/// Opens the password store of the system that runs it, so it only runs when
/// asked for: `cargo test -p modelshot-desktop -- --ignored system_store`.
/// `MODELSHOT_STORE` says what the store is: encrypted, readable, unproven or
/// missing.
#[test]
#[ignore = "opens the password store of this system"]
fn system_store_keeps_a_key_encrypted_or_not_at_all() {
    let store = vault::system().expect("this system offers no store");
    let expected = std::env::var("MODELSHOT_STORE").unwrap_or("encrypted".into());
    let find = || match store.find(Provider::Gemini, false) {
        Ok(vault::Found::Key { key, readable }) => Some((key.to_string(), readable)),
        Ok(vault::Found::Nothing) => None,
        Ok(vault::Found::Locked) => panic!("the store is locked"),
        Err(trouble) => panic!("{trouble:?}"),
    };
    match expected.as_str() {
        "missing" => {
            assert_eq!(
                store.keep(Provider::Gemini, FAKE),
                Err(vault::Trouble::Missing)
            );
        }
        "unproven" => {
            assert_eq!(
                store.keep(Provider::Gemini, FAKE),
                Err(vault::Trouble::Unproven)
            );
            assert!(find().is_none());
        }
        "readable" => {
            assert_eq!(
                store.keep(Provider::Gemini, FAKE),
                Err(vault::Trouble::Readable)
            );
            assert!(find().is_none());
        }
        _ => {
            assert!(find().is_none(), "a key is kept here already");
            store.keep(Provider::Gemini, FAKE).unwrap();
            assert_eq!(find(), Some((FAKE.into(), false)));
            store
                .keep(Provider::Gemini, "another-synthetic-key")
                .unwrap();
            assert_eq!(find(), Some(("another-synthetic-key".into(), false)));
            store.forget(Provider::Gemini).unwrap();
            assert!(find().is_none());
            store.forget(Provider::Gemini).unwrap();
        }
    }
}
