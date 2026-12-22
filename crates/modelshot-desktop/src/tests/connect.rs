//! Keys and model lists: where they are entered, what they may do on their
//! own, and what a person sees when a provider refuses. Hosted answers are
//! made up here. Only a server of the test is ever contacted.
use super::*;
use modelshot_engine::{
    Error,
    catalog::{Catalog, Listed, Trouble},
};
use std::io::{Read, Write};

const FAKE: &str = "synthetic-key-that-opens-nothing";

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
    click(&mut app, &ctx, "New snapshot");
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
            "Kept in memory until you close Modelshot. Never saved.",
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
    app.page = Page::New;
    click(&mut app, &ctx, "Google Gemini");
    let form = visible(&mut app, &ctx);
    assert!(form.contains("Using GEMINI_API_KEY from the environment"));
    assert!(form.contains("Load models asks Google Gemini for its list."));
    assert!(app.connections.ready(Provider::Gemini));
    // A key that cannot be used never falls back to the environment.
    app.connections.enter(Provider::Gemini, "short");
    assert!(!app.connections.ready(Provider::Gemini));
    assert!(app.connections.key(Provider::Gemini).is_err());
    let form = visible(&mut app, &ctx);
    assert!(form.contains("This is not a whole key."), "{form}");
    click(&mut app, &ctx, "Remove key");
    assert!(app.connections.ready(Provider::Gemini));
}

#[test]
fn a_key_of_another_provider_is_named_and_never_used() {
    let w = Workspace::new("wrong-key");
    let mut app = w.app();
    let ctx = test_context();
    app.page = Page::New;
    for (tile, provider, key, owner) in [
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
    ] {
        click(&mut app, &ctx, tile);
        app.connections.enter(provider, key);
        let form = visible(&mut app, &ctx);
        let expected = format!("This looks like a key for {owner}, not for {tile}.");
        assert!(form.contains(&expected), "{form}");
        assert!(!app.connections.ready(provider) && app.connections.key(provider).is_err());
        click(&mut app, &ctx, "Load models");
        assert!(!visible(&mut app, &ctx).contains("Asking"));
        // The same holds where the run would be authorized.
        app.editor.name = "offline-fixture".into();
        click(&mut app, &ctx, "Review snapshot");
        app.editor.consent = true;
        let review = visible(&mut app, &ctx);
        assert!(review.contains(&expected) && review.contains("Still needs an API key."));
        click(&mut app, &ctx, "Capture snapshot");
        assert!(app.job.is_none());
        click(&mut app, &ctx, "Back");
    }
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
    assert!(open.contains("Other uses, such as images, sound or embeddings"));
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
    until(&mut app, &ctx, "Nothing answers at http://127.0.0.1:9.");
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
        "Anthropic accepted this key.",
        "305 models to choose from.",
        "example-one",
        "Example One",
        "Retires 2027-03-01",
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
    assert!(form.contains("Not in the list of Anthropic. It is sent exactly as typed."));
    app.editor.name = "example-old".into();
    let form = visible(&mut app, &ctx);
    assert!(form.contains("Retires 2027-03-01. Later rechecks may not find this model."));
    app.editor.name = "example-one".into();
    let form = visible(&mut app, &ctx);
    assert!(form.contains("Example One, released 2026-09-21, up to 200,000 input tokens"));
}

#[test]
fn a_refused_key_is_marked_where_it_is_entered() {
    let w = Workspace::new("refused-key");
    let mut app = w.app();
    let ctx = test_context();
    let refuse = |app: &mut App, trouble: Trouble| {
        let answer = Err(Error::Catalog(trouble));
        app.connections.answer(Provider::Anthropic, answer);
    };
    hosted(&mut app);
    refuse(&mut app, Trouble::Key);
    let form = visible(&mut app, &ctx);
    let refusal = "Anthropic did not accept this key. Copy it again or create a new one.";
    assert!(form.contains(refusal), "{form}");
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
        assert!(!form.contains("accepted this key") && !form.contains("did not accept"));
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
    assert!(back.contains("Anthropic accepted this key.") && back.contains("Refresh"));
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
    click(&mut app, &ctx, "Advanced settings");
    click(&mut app, &ctx, "Automatic");
    app.connections
        .answer(Provider::Anthropic, Ok(catalog(Provider::Anthropic)));
    let form = visible(&mut app, &ctx);
    assert!(form.contains("305 models to choose from.") && !form.contains("example-one"));
    type_text(&mut app, &ctx, "12");
    assert_eq!(
        (app.editor.seed.as_str(), app.editor.name.as_str()),
        ("12", "")
    );
    // Nor does it open over a page that was left and visited again.
    app.connections
        .answer(Provider::Anthropic, Ok(catalog(Provider::Anthropic)));
    click(&mut app, &ctx, "Snapshots");
    click(&mut app, &ctx, "New snapshot");
    let form = visible(&mut app, &ctx);
    assert!(
        form.contains("305 models to choose from.") && !form.contains("example-one"),
        "{form}"
    );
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
    }
}
