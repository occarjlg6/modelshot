//! The same choices make the same run in the terminal and in the window. Both
//! clients start from the file below, and a test of each compares what it
//! would send with the runs written there.
mod common;

use common::Workspace;
use common::server::Server;
use modelshot_core::study::{Record, digest};
use modelshot_engine::storage::{Document, Home};
use serde_json::{Value, json};
use std::fs;

const CHOICES: &str = include_str!("../../modelshot-engine/tests/fixtures/same-run.json");

/// What a run asks, and whom and how. The address changes with every test.
fn run(record: &Record) -> Value {
    let mut model = record.run().model.clone();
    model.endpoint = None;
    json!({"model": model, "plan": digest(&record.run().plan).unwrap()})
}

#[test]
fn the_terminal_asks_what_the_window_asks() {
    let choices: Value = serde_json::from_str(CHOICES).unwrap();
    let dir = Workspace::new();
    let server = Server::start(|_, _| {
        let reply = json!({
            "choices": [{"message": {"content": "x"}, "finish_reason": "stop"}],
            "message": {"content": "x"}, "done": true, "done_reason": "stop",
        });
        (200, reply.to_string())
    });
    let home = Home(dir.0.join("personal"));
    home.init().unwrap();
    let mut preferences = choices["preferences"].clone();
    preferences["desktop_endpoint"] = json!(server.address);
    fs::write(home.preferences_path(), preferences.to_string()).unwrap();
    let mut saved = choices["saved"].clone();
    saved["models"][0]["endpoint"] = json!(server.address);
    fs::write(home.saved_path(), saved.to_string()).unwrap();

    let mut runs = json!({});
    for (name, args) in [
        ("saved defaults", "snapshot --seed 42"),
        (
            "with a profile",
            "snapshot --seed 42 --settings-profile Careful",
        ),
        ("asked again", "recheck PROFILE --fresh-seed 43"),
        (
            "another model",
            "recheck PROFILE --fresh-seed 43 --saved-model Second",
        ),
        (
            "another model without the profile",
            "recheck PROFILE --fresh-seed 43 --saved-model Second --default-settings",
        ),
    ] {
        let file = format!("{}.modelshot", name.replace(' ', "-"));
        let mut args: Vec<_> = args.split(' ').collect();
        for arg in &mut args {
            if *arg == "PROFILE" {
                *arg = "with-a-profile.modelshot";
            }
        }
        args.extend(["--out", &file]);
        dir.cli(&args, true);
        let Document::Study(record) = Document::load(&dir.0.join(&file)).unwrap() else {
            panic!("{file} is not a study");
        };
        runs[name] = run(&record);
    }
    assert_eq!(
        runs, choices["runs"],
        "the terminal makes other runs than those in same-run.json: {runs:#}"
    );
}
