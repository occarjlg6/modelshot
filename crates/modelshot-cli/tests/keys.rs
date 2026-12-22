//! Keys and model lists. No test reaches a provider or a password store: the
//! address of the store leads nowhere, and so does every way out.
mod common;

use common::{Workspace, server::Server};
use std::process::Command;

/// The program with a key of its own for OpenAI, and no way to any provider.
fn with_key(dir: &Workspace, args: &[&str], key: &str) -> Command {
    let mut command = dir.command(args);
    for name in ["HTTPS_PROXY", "https_proxy", "ALL_PROXY", "all_proxy"] {
        command.env(name, "http://127.0.0.1:9");
    }
    command
        .env("NO_PROXY", "")
        .env("no_proxy", "")
        .env("OPENAI_API_KEY", key);
    command
}

/// What a command says on both streams, and whether it succeeded.
fn said(mut command: Command) -> (bool, String) {
    let output = command.output().unwrap();
    let text = [output.stdout, output.stderr].concat();
    (output.status.success(), String::from_utf8(text).unwrap())
}

#[test]
fn a_key_of_another_provider_never_leaves() {
    let dir = Workspace::new();
    let key = "sk-ant-synthetic-0123456789";
    let (ok, list) = said(with_key(&dir, &["key", "list"], key));
    assert!(ok && list.contains("looks like a key for Anthropic, not for OpenAI"));
    assert!(list.contains("https://openrouter.ai/keys"));
    for args in [
        &["key", "check", "openai", "--allow-remote"][..],
        &["models", "--provider", "openai", "--allow-remote"],
        &[
            "snapshot",
            "--provider",
            "openai",
            "--model",
            "example",
            "--allow-remote",
        ],
    ] {
        let (ok, told) = said(with_key(&dir, args, key));
        assert!(
            !ok && told.contains("OPENAI_API_KEY cannot be used"),
            "{told}"
        );
        assert!(!told.contains("synthetic"), "{told}");
        assert!(!told.contains("Asking"), "{told}");
    }
    assert!(!dir.0.join("personal/snapshots").exists());
}

#[test]
fn a_key_is_only_sent_after_permission() {
    let dir = Workspace::new();
    for args in [
        &["key", "check", "openai"][..],
        &["models", "--provider", "openai"],
    ] {
        let told = dir.cli(args, false);
        assert!(told.contains("Add --allow-remote"), "{told}");
        assert!(told.contains("No question is sent"), "{told}");
    }
}

#[test]
fn a_key_on_the_command_line_is_never_repeated() {
    let dir = Workspace::new();
    let key = "sk-ant-synthetic-0123456789";
    let short = "sk-synthetic-0123456789012";
    let option = format!("--key={key}");
    let provider = format!("--provider={short}");
    let variable = format!("OPENAI_API_KEY={short}");
    for (args, code) in [
        (&["key", "save", key][..], 2),
        (&["key", "save", "openai", short], 2),
        (&["key", "save", "openai", &option], 2),
        (&["key", "save", "openai", &variable], 2),
        (&["snapshot", &provider], 2),
        (&["snapshot", "--modle", "x", "--system", key], 2),
        (&[key], 2),
        // These are understood, and fail later.
        (&["inspect", key], 1),
        (&["benchmark", "show", short], 1),
    ] {
        let output = dir.command(args).output().unwrap();
        assert_eq!(output.status.code(), Some(code), "{args:?}");
        let (_, told) = said(dir.command(args));
        assert!(!told.contains("synthetic"), "{told}");
        assert!(told.starts_with("modelshot: this looks like an API key"));
        assert!(told.contains("in the history of your shell"), "{told}");
        assert!(told.contains("modelshot key save PROVIDER"), "{told}");
    }
}

#[test]
fn the_commands_of_keys_repeat_no_word_that_they_do_not_know() {
    let dir = Workspace::new();
    for args in [
        &["key", "save", "open-sesame"][..],
        &["key", "save", "openai", "open-sesame"],
        &["key", "save", "openai", "--open-sesame"],
        &["key", "save", "openai", "--key=open-sesame"],
        &["key", "save", "openai", "--stdin=open-sesame"],
        &["key", "check", "openai", "--key-from=open-sesame"],
        &["key", "forget", "open-sesame"],
        &["key", "open-sesame"],
        &["key", "help", "open-sesame"],
    ] {
        let told = dir.cli(args, false);
        assert!(!told.contains("sesame"), "{args:?}: {told}");
        assert!(told.contains("can be a key"), "{args:?}: {told}");
        assert!(told.contains("in the history of your shell"), "{told}");
    }
    // The words that would have been right are no secret.
    let told = dir.cli(&["key", "chek", "openai"], false);
    assert!(told.contains("Did you mean check?"), "{told}");
    let told = dir.cli(&["key", "check", "openai", "--key-from=x"], false);
    assert!(told.contains("choose one of auto, env, "), "{told}");
    let told = dir.cli(&["key", "save"], false);
    assert!(told.contains("<PROVIDER>"), "{told}");
}

// Elsewhere the store of the person who runs this test would answer.
#[cfg(target_os = "linux")]
#[test]
fn a_key_that_cannot_be_kept_is_refused_and_not_noted() {
    let dir = Workspace::new();
    let save = |args: &[&str], typed: &str| {
        let args = [&["key", "save"], args].concat();
        let told = dir.typed(&args, typed, false);
        assert!(!told.contains("synthetic"), "{told}");
        told
    };
    let noted = || dir.0.join("personal/kept-keys.json");
    for (args, typed, why) in [
        (["anthropic", "--stdin"], "\n", "no key was given"),
        (
            ["anthropic", "--stdin"],
            "synthetic one\n",
            "not a whole key",
        ),
        (
            ["gemini", "--stdin"],
            "sk-or-synthetic-012\n",
            "for OpenRouter",
        ),
        (["gemini", "--from-env"], "", "GEMINI_API_KEY holds no key"),
        (["ollama", "--stdin"], "", "choose anthropic"),
    ] {
        let told = save(&args, typed);
        assert!(told.contains(why), "{args:?}: {told}");
        assert!(!noted().exists());
    }
    let told = save(&["anthropic", "--stdin"], "synthetic-key-0123\n");
    assert!(told.contains("No password store answers"), "{told}");
    let told = save(&["openai", "--from-env"], "");
    assert!(told.contains("No password store answers"), "{told}");
    assert_eq!(std::fs::read_to_string(noted()).unwrap(), "[]");
    let told = dir.cli(&["key", "forget", "openai"], true);
    assert!(told.contains("OPENAI_API_KEY is still set"), "{told}");
}

#[test]
fn the_models_of_a_local_server_are_listed_searched_and_looked_up() {
    let dir = Workspace::new();
    let server = Server::start(|_, _| {
        let models = r#"[{"id":"qwen:latest"},{"id":"Llama-8b"},{"id":"nomic-embed-text"}]"#;
        (200, format!(r#"{{"object":"list","data":{models}}}"#))
    });
    let ask = |more: &[&str], success| {
        let at = [
            "models",
            "--provider",
            "compatible",
            "--endpoint",
            &server.address,
        ];
        dir.cli(&[&at[..], more].concat(), success)
    };
    let all = ask(&[], true);
    assert!(
        all.starts_with("qwen:latest\nLlama-8b\nOther uses"),
        "{all}"
    );
    assert!(all.contains("3 models of your local server"), "{all}");
    let found = ask(&["--search", "LLÁMA"], true);
    assert_eq!(
        found,
        "Llama-8b\nFound 1 of 3 models of your local server.\n"
    );
    assert!(ask(&["--search", "none"], true).starts_with("Found 0 of 3"));
    assert!(ask(&["--model", "Llama-8b"], true).contains("is in the list"));
    assert!(ask(&["--model", "llama-8b"], false).contains("\"llama-8b\" is not in the list"));
    let json: serde_json::Value = serde_json::from_str(&ask(&["--json"], true)).unwrap();
    assert_eq!(json["models"][1]["id"], "Llama-8b");
    assert_eq!(json["models"][2]["other"], true);
    assert_eq!(json["complete"], true);
    let seen = server.requests();
    assert_eq!(seen.len(), 6);
    assert!(
        seen.iter()
            .all(|r| r.line == "GET /v1/models" && r.body.is_empty())
    );

    // The saved provider with its saved address needs no option.
    let told = dir.cli(&["models"], false);
    assert!(told.contains("Simulation (offline) has no list"), "{told}");
    let at = ["--provider", "compatible", "--model", "m", "--endpoint"];
    dir.cli(&[&["config"], &at[..], &[&server.address]].concat(), true);
    assert_eq!(dir.cli(&["models"], true), all);
    let away = [
        "models",
        "--provider",
        "ollama",
        "--endpoint",
        "http://127.0.0.1:9",
    ];
    let told = dir.cli(&away, false);
    assert!(
        told.contains("Nothing answers at http://127.0.0.1:9"),
        "{told}"
    );
    let hosted = [
        "models",
        "--provider",
        "openai",
        "--endpoint",
        &server.address,
    ];
    let told = dir.cli(&[&hosted[..], &["--allow-remote"]].concat(), false);
    assert!(told.contains("servers on this computer"), "{told}");
}
