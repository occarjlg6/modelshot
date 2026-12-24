//! Saved models and settings profiles, which the app reads from the same file.
mod common;

use common::{QUOTE, Workspace, server::Server};
use serde_json::{Value, json};
use std::fs;

fn json(dir: &Workspace, what: &str) -> Value {
    serde_json::from_str(&dir.cli(&["saved", what, "list", "--json"], true)).unwrap()
}

/// Run the command that a deletion printed, as somebody would paste it.
fn paste(dir: &Workspace, told: &str) {
    let line = told.lines().nth(2).or(told.lines().nth(1)).unwrap().trim();
    let parts: Vec<&str> = line
        .split(QUOTE)
        .enumerate()
        .flat_map(|(i, part)| match i % 2 {
            0 => part.split_whitespace().collect(),
            _ => vec![part],
        })
        .collect();
    assert_eq!(parts[0], "modelshot", "{told}");
    dir.cli(&parts[1..], true);
}

#[test]
fn a_model_is_saved_renamed_corrected_deleted_and_brought_back() {
    let dir = Workspace::new();
    let run = |args: &[&str], success| dir.cli(&[&["saved", "model"], args].concat(), success);
    assert!(run(&["list"], true).contains("No saved models yet"));
    let told = run(
        &["add", "openai", " example-1 ", "--name", " Every day "],
        true,
    );
    let named = format!("--saved-model {QUOTE}Every day{QUOTE}");
    assert!(told.contains(&named), "{told}");
    assert!(run(&["add", "openai", "example-1"], true).starts_with("Already saved"));
    let usual = "http://127.0.0.1:8080";
    run(&["add", "compatible", "local", "--endpoint", usual], true);
    let again = run(&["add", "compatible", "local", "--endpoint", "usual"], true);
    assert!(again.starts_with("Already saved"), "{again}");
    let kept = json!([
        {"provider": "openai", "id": "example-1", "alias": "Every day"},
        {"provider": "compatible", "id": "local"},
    ]);
    assert_eq!(json(&dir, "model"), kept);

    // A refused command says why and changes nothing.
    for (args, why) in [
        (&["add", "mock", "perfect"][..], "simulation"),
        (&["add", "manual", "a chat"], "answers you import"),
        (&["add", "gemini", "models/example"], "models/"),
        (
            &["add", "openai", "other", "--name", "every DAY"],
            "same alias",
        ),
        (
            &["add", "openai", "sk-synthetic-0123456789abcdef"],
            "looks like an API key, so nothing was sent or saved. Your terminal",
        ),
        (
            &["add", "ollama", "x", "--endpoint", "http://192.0.2.1:80"],
            "local",
        ),
        (&["edit", "every day"], "nothing would change"),
        (
            &["edit", "every day", "--name", "x", "--unset", "name"],
            "--unset name and --name contradict each other. Leave one of them out",
        ),
        (&["edit", "nobody", "--name", "x"], "saved model list"),
    ] {
        let told = run(args, false);
        assert!(told.contains(why), "{args:?}: {told}");
        assert!(!told.contains("synthetic"), "{told}");
    }
    assert_eq!(json(&dir, "model"), kept);

    run(&["edit", "every day", "--id", "example-2"], true);
    let there = "http://127.0.0.1:9000";
    run(
        &["edit", "local", "--name", "Mine", "--endpoint", there],
        true,
    );
    run(&["edit", "openai:example-2", "--unset", "name"], true);
    let changed = json!([
        {"provider": "openai", "id": "example-2"},
        {"provider": "compatible", "id": "local", "alias": "Mine", "endpoint": there},
    ]);
    assert_eq!(json(&dir, "model"), changed);
    let told = run(&["delete", "mine"], true);
    assert_eq!(json(&dir, "model").as_array().unwrap().len(), 1);
    paste(&dir, &told);
    assert_eq!(json(&dir, "model"), changed);
}

#[test]
fn numbers_are_typed_as_in_the_window() {
    let dir = Workspace::new();
    let add = |temperature, requests, success| {
        let args = ["saved", "profile", "add", "Comma", "--temperature"];
        let rest = [temperature, "--max-requests", requests];
        dir.cli(&[&args[..], &rest].concat(), success)
    };
    // This one could mean two things, and the others mean none.
    assert!(add("1,500", "5", false).contains("'1,500'"));
    assert!(add("0,7", "1,00", false).contains("use a whole number"));
    assert!(add("0,7", "99999999999", false).contains("too large"));
    assert_eq!(json(&dir, "profile"), json!([]));
    add("0,7", "1,000", true);
    let kept = json!([{"name": "Comma", "max_requests": 1000, "temperature": 0.7}]);
    assert_eq!(json(&dir, "profile"), kept);

    let run = ["snapshot", "--provider", "openrouter", "--model", "a/b"];
    let more = ["--top-p", "0,9", "--stop-at", "0,05", "--dry-run"];
    let told = dir.cli(&[&run[..], &more].concat(), true);
    for part in ["top-p 0.9", "Stop after USD 0.05"] {
        assert!(told.contains(part), "{told}");
    }

    let study = ["power", "--pairs", "0,200", "--discordance", "0,30"];
    let told = dir.cli(&[&study[..], &["--effect", "-0,15"]].concat(), false);
    assert!(told.contains("use a whole number"), "{told}");
    let study = ["power", "--pairs", "200", "--discordance"];
    let [comma, point] = [["0,30", "-0,125"], ["0.30", "-0.125"]]
        .map(|[pairs, effect]| dir.cli(&[&study[..], &[pairs, "--effect", effect]].concat(), true));
    assert_eq!(comma, point);
    // The sign of an effect does not matter, and each of these is one tenth.
    let tenth = |effect| {
        let args = [
            "power",
            "--pairs",
            "50",
            "--discordance",
            "0.3",
            "--effect",
            effect,
        ];
        dir.cli(&args, true)
    };
    for effect in ["-.1", "-,1", "-1e-1", "-0,1", "0,1"] {
        assert_eq!(tenth(effect), tenth("0.1"), "{effect}");
    }
    let none = dir.cli(
        &["power", "--effect", "--pairs", "5", "--discordance", "0.3"],
        false,
    );
    assert!(
        none.contains("a value is required for '--effect <NUMBER>'"),
        "{none}"
    );
    let far = ["compare", "latest", "latest", "--threshold"];
    for number in ["-0,1", "-0.1"] {
        let told = dir.cli(&[&far[..], &[number]].concat(), false);
        assert!(told.contains("use a number from 0 to 1"), "{told}");
    }
    let report = ["marketplace", "unreport", "1,2"];
    assert!(dir.cli(&report, false).contains("use a whole number"));
    let shown = |seed| dir.cli(&["benchmark", "show", "quick", "--seed", seed], true);
    assert_eq!(shown("1,234"), shown("1234"));
    dir.cli(&["config", "--max-output-tokens", "1,000"], true);
    let kept = dir.cli(&["config"], true);
    assert!(kept.contains("1000") || kept.contains("1,000"), "{kept}");
}

#[test]
fn a_profile_is_saved_changed_copied_deleted_and_brought_back() {
    let dir = Workspace::new();
    let run = |args: &[&str], success| dir.cli(&[&["saved", "profile"], args].concat(), success);
    let told = run(
        &[
            "add",
            " Daily ",
            "--temperature",
            "0.2",
            "--max-requests",
            "5",
            "--system",
            "Be brief.",
        ],
        true,
    );
    let line = "Daily · at most 5 requests, temperature 0.2, a system prompt";
    assert!(told.contains(line), "{told}");
    assert!(run(&["show", "daily"], true).contains("Be brief."));
    // An empty prompt is none, and a profile of defaults is a profile.
    run(&["add", "Plain", "--system", " "], true);
    let kept = json!([
        {"name": "Daily", "max_requests": 5, "temperature": 0.2, "system_prompt": "Be brief."},
        {"name": "Plain"},
    ]);
    assert_eq!(json(&dir, "profile"), kept);
    for (args, why) in [
        (&["add", "daily"][..], "same name"),
        (&["add", "Hot", "--temperature", "3"], "between 0 and 2"),
        (
            &["add", "Key", "--system", "sk-ant-synthetic-01234567"],
            "looks like an API key, so nothing was sent or saved. Your terminal",
        ),
        (
            &["add", "File", "--system-file", "missing"],
            "--system-file",
        ),
        (&["edit", "Daily", "--name", "plain"], "same name"),
        (&["edit", "Daily"], "nothing would change"),
        (
            &["edit", "Daily", "--retries", "2", "--unset", "retries"],
            "--unset retries and --retries contradict each other",
        ),
        (&["show", "nobody"], "saved profile list"),
    ] {
        let told = run(args, false);
        assert!(told.contains(why), "{args:?}: {told}");
        assert!(!told.contains("synthetic"), "{told}");
    }
    assert_eq!(json(&dir, "profile"), kept);

    let more = [
        "--name",
        "Weekly",
        "--unset",
        "temperature",
        "--retries",
        "2",
    ];
    run(&[&["edit", "DAILY"], &more[..]].concat(), true);
    run(&["copy", "weekly"], true);
    let weekly =
        |name| json!({"name": name, "max_requests": 5, "retries": 2, "system_prompt": "Be brief."});
    let now = json(&dir, "profile");
    assert_eq!(
        (&now[0], &now[2]),
        (&weekly("Weekly"), &weekly("Weekly copy"))
    );
    paste(&dir, &run(&["delete", "weekly copy"], true));
    assert_eq!(json(&dir, "profile"), now);

    // Signs that a shell would read are printed below, not in the command.
    fs::write(dir.0.join("system"), "Costs $5.\nSay \"yes\".\n").unwrap();
    run(&["add", "Signs", "--system-file", "system"], true);
    let told = run(&["delete", "signs"], true);
    assert!(told.contains("add Signs --system-file FILE\n"), "{told}");
    assert!(told.contains("Costs $5.\nSay \"yes\"."), "{told}");
}

#[test]
fn a_snapshot_gives_its_model_and_its_settings() {
    let dir = Workspace::new();
    let server = Server::saying("x");
    fs::write(dir.0.join("system"), "Be brief.").unwrap();
    let at = [
        "--provider",
        "compatible",
        "--model",
        "local",
        "--endpoint",
        &server.address,
    ];
    let how = [
        "--system-file",
        "system",
        "--temperature",
        "0.5",
        "--max-requests",
        "2",
    ];
    dir.cli(&[&["snapshot"], &at[..], &how].concat(), true);
    dir.cli(&["saved", "model", "add", "--from", "latest"], true);
    assert_eq!(
        json(&dir, "model"),
        json!([{"provider": "compatible", "id": "local", "endpoint": server.address}])
    );
    let add = |name, more: &[&str]| {
        let args = ["saved", "profile", "add", name, "--from", "latest"];
        dir.cli(&[&args[..], more].concat(), true)
    };
    assert!(add("Without", &["--retries", "1"]).contains("Add --with-system-prompt"));
    add("With", &["--with-system-prompt"]);
    let kept = json(&dir, "profile");
    assert_eq!(kept[0]["temperature"], 0.5);
    assert_eq!(
        (&kept[0]["retries"], &kept[1]["retries"]),
        (&json!(1), &json!(0))
    );
    assert_eq!(kept[0].get("system_prompt"), None);
    assert_eq!(kept[1]["system_prompt"], "Be brief.");

    // What a run would ask for, without asking.
    let asked = server.requests().len();
    let shown = dir.cli(
        &["saved", "profile", "show", "with", "--saved-model", "local"],
        true,
    );
    assert!(shown.contains("Temperature 0.5"), "{shown}");
    dir.cli(
        &[
            "saved",
            "profile",
            "add",
            "Hot",
            "--temperature",
            "1.5",
            "--reasoning-effort",
            "low",
        ],
        true,
    );
    let to = ["--provider", "anthropic", "--model", "example"];
    let shown = dir.cli(
        &[&["saved", "profile", "show", "hot"], &to[..]].concat(),
        true,
    );
    assert!(
        shown.contains("does not take the reasoning effort of this profile"),
        "{shown}"
    );
    assert!(shown.contains("between 0 and 1"), "{shown}");
    assert_eq!(server.requests().len(), asked);

    dir.cli(&["snapshot", "--model", "mock:perfect"], true);
    for what in [&["model", "add"][..], &["profile", "add", "Mock"]] {
        let told = dir.cli(&[&["saved"], what, &["--from", "latest"]].concat(), false);
        assert!(told.to_lowercase().contains("simulation"), "{told}");
    }
}

#[test]
fn only_a_file_that_cannot_be_read_is_put_aside() {
    let dir = Workspace::new();
    dir.cli(&["saved", "model", "add", "ollama", "example"], true);
    let told = dir.cli(&["saved", "reset"], false);
    assert!(told.contains("nothing was reset"), "{told}");
    let file = dir.0.join("personal/saved.json");
    fs::write(&file, "{ not json").unwrap();
    for args in [&["model", "list"][..], &["profile", "add", "Daily"]] {
        let told = dir.cli(&[&["saved"], args].concat(), false);
        assert!(told.contains("modelshot saved reset"), "{told}");
    }
    assert_eq!(fs::read_to_string(&file).unwrap(), "{ not json");
    let told = dir.cli(&["saved", "reset"], true);
    let kept = told.split('"').nth(1).unwrap();
    assert_eq!(fs::read_to_string(kept).unwrap(), "{ not json");
    assert!(
        dir.cli(&["saved", "model", "list"], true)
            .contains("No saved models")
    );
}

#[test]
fn a_saved_model_becomes_the_default() {
    let dir = Workspace::new();
    let address = "http://127.0.0.1:9999";
    let add = ["saved", "model", "add"];
    let tiny = ["compatible", "my-model", "--name", "tiny"];
    let at = ["--endpoint", address];
    dir.cli(&[&add[..], &tiny, &at].concat(), true);
    dir.cli(&[&add[..], &["openai", "gpt-x"]].concat(), true);
    let kept = || -> Value {
        let text = std::fs::read(dir.0.join("personal/preferences.json")).unwrap();
        serde_json::from_slice(&text).unwrap()
    };
    let config = |args: &[&str]| {
        let args = [&["config"], args].concat();
        let output = dir.command(&args).output().unwrap();
        assert!(output.status.success(), "{output:?}");
        String::from_utf8(output.stderr).unwrap()
    };
    config(&["--saved-model", "Tiny", "--repeats", "3"]);
    let prefs = kept();
    assert_eq!(prefs["provider"], "compatible");
    assert_eq!(prefs["model"], "my-model");
    assert_eq!(prefs["desktop_endpoint"], address);
    assert_eq!(prefs["repeats"], 3);
    let plan = dir.cli(&["snapshot", "--dry-run"], true);
    assert!(plan.contains("\"my-model\"") && plan.contains(address));
    // Another provider does not keep that address.
    config(&["--saved-model", "gpt-x"]);
    let prefs = kept();
    assert_eq!(
        (&prefs["provider"], &prefs["model"]),
        (&"openai".into(), &"gpt-x".into())
    );
    assert_eq!(prefs["desktop_endpoint"], Value::Null);
    for (args, why) in [
        (
            &["--saved-model", "none"][..],
            "no saved model has the name",
        ),
        (
            &["--saved-model", "tiny", "--model", "x"],
            "cannot be used with",
        ),
    ] {
        let told = dir.cli(&[&["config"], args].concat(), false);
        assert!(told.contains(why), "{told}");
    }
    // A short name behind --model is no ID, and nothing is saved then.
    let short = ["config", "--provider", "compatible", "--model", "tiny"];
    let told = dir.cli(&short, false);
    assert!(
        told.contains("Use --saved-model tiny instead of --provider and --model"),
        "{told}"
    );
    assert_eq!(kept()["model"], "gpt-x");
    config(&["--provider", "compatible", "--model", "other"]);
    // The ID of a saved model is what it says, also when another has that name.
    assert_eq!(config(&["--model", "my-model"]), "");
    dir.cli(&[&add[..], &["compatible", "tiny"]].concat(), true);
    assert_eq!(config(&["--model", "tiny"]), "");
}

#[test]
fn a_name_that_starts_with_a_hyphen_is_printed_as_it_has_to_be_typed() {
    let dir = Workspace::new();
    let model = ["saved", "model", "add", "ollama", "m2", "--name=-m"];
    let profile = ["saved", "profile", "add", "--retries", "2", "--", "-x"];
    for (args, hint) in [
        (&model[..], "modelshot snapshot --saved-model=-m"),
        (&profile, "modelshot snapshot --saved-profile=-x "),
    ] {
        let told = dir.cli(args, true);
        assert!(told.contains(hint), "{told}");
    }
    let run = ["snapshot", "--saved-model=-m", "--saved-profile=-x"];
    dir.cli(&[&run[..], &["--dry-run"]].concat(), true);
    // What brings a deleted one back works as it is printed.
    for kind in ["model", "profile"] {
        let name = if kind == "model" { "-m" } else { "-x" };
        let told = dir.cli(&["saved", kind, "delete", "--", name], true);
        let again = told
            .lines()
            .find_map(|l| l.trim().strip_prefix("modelshot "));
        let again: Vec<_> = again.expect(&told).split(' ').collect();
        dir.cli(&again, true);
        assert!(dir.cli(&["saved", kind, "list"], true).contains(name));
    }
}
