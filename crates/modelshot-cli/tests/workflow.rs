mod common;

use common::Workspace;
use modelshot_core::Snapshot;
use std::fs;
use std::process::Command;

/// Windows gives the first thread of a program 1 MiB of stack. This asks for the
/// same here, so that a command too many is noticed on any computer.
#[cfg(unix)]
#[test]
fn the_program_starts_with_the_stack_that_windows_gives() {
    let dir = Workspace::new();
    for args in [["demo", "--legacy"], ["marketplace", "--help"]] {
        let output = Command::new("sh")
            .args(["-c", "ulimit -s 1024 && exec \"$0\" \"$@\""])
            .arg(env!("CARGO_BIN_EXE_modelshot"))
            .args(args)
            .current_dir(&dir.0)
            .env("MODELSHOT_HOME", dir.0.join("personal"))
            .output()
            .unwrap();
        assert!(output.status.success(), "{args:?}: {output:?}");
    }
}

#[test]
fn legacy_demo_persists_a_pair_and_repeats_safely() {
    let dir = Workspace::new();
    for _ in 0..2 {
        let demo = dir.cli(&["demo", "--legacy"], true);
        assert!(demo.contains("SIMULATED"));
        assert!(demo.contains("Reproduced all 3 questions independently with seed 42"));
        assert!(demo.contains("2 regressed, 0 improved, 1 unchanged"));
        assert!(demo.contains("Unchanged  reasoning/order-3  1/1 -> 1/1"));
        assert!(demo.contains("Regressed  reasoning/order-4  1/1 -> 0/1"));
        assert!(demo.contains("Regressed  rust/checked-add  1/1 -> 0/1"));
        assert_eq!(demo.matches("Deducted 1 point").count(), 2);
    }
    let runs: Vec<_> = fs::read_dir(dir.0.join("modelshot-runs"))
        .unwrap()
        .map(|r| r.unwrap().path())
        .collect();
    assert_eq!(runs.len(), 2);
    let load = |i: usize, name: &str| Snapshot::load(&runs[i].join(name)).unwrap();
    let first = load(0, "baseline.modelshot");
    let latest = load(0, "latest.modelshot");
    assert_eq!(latest.run().parent_id.as_deref(), Some(first.id()));
    assert_eq!(
        first.run().evaluations,
        load(1, "baseline.modelshot").run().evaluations
    );
    assert_eq!(
        latest.run().evaluations,
        load(1, "latest.modelshot").run().evaluations
    );
}

#[test]
fn independent_commands_show_answers_and_deductions() {
    let dir = Workspace::new();
    dir.cli(&["demo", "--legacy", "--seed", "42", "--out", "pair"], true);
    let a = "pair/baseline.modelshot";
    let b = "pair/latest.modelshot";
    let baseline = dir.cli(&["inspect", a], true);
    assert!(baseline.contains("SIMULATED"));
    assert_eq!(baseline.matches("Exact match.").count(), 3);
    let inspection = dir.cli(&["inspect", b], true);
    assert!(inspection.contains("Arrange ABCD"));
    assert!(inspection.contains("fn increment"));
    let comparison = dir.cli(&["compare", a, b, "--failures"], true);
    assert!(!comparison.contains("reasoning/order-3"));
    for report in [inspection, comparison] {
        assert!(report.contains("SIMULATED"));
        assert!(report.contains("Expected: \"BACD\""));
        assert!(report.contains("Actual:   \"DCAB\""));
        assert!(report.contains("Expected: \"[2, 1]\""));
        assert!(report.contains("Actual:   \"[2, 0, 1]\""));
        assert!(report.contains("filter_map skips"));
        assert_eq!(report.matches("Deducted 1 point").count(), 2);
    }
}

#[test]
fn legacy_reader_checks_for_accidental_credential_echoes() {
    let dir = Workspace::new();
    dir.cli(&["demo", "--legacy", "--out", "demo"], true);
    // Treat a known answer as a synthetic credential in the reader process.
    let canary = "[2, 0, 1]";
    let output = Command::new(env!("CARGO_BIN_EXE_modelshot"))
        .current_dir(&dir.0)
        .env("MODELSHOT_HOME", dir.0.join("personal"))
        .env("GEMINI_API_KEY", canary)
        .args(["inspect", "demo/latest.modelshot"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    let message = String::from_utf8(output.stderr).unwrap();
    assert!(message.contains("provider credential"));
    assert!(message.contains("GEMINI_API_KEY"));
    assert!(!message.contains(canary));
}

#[test]
fn refuses_overwrites_corruption_and_incompatible_pairs() {
    let dir = Workspace::new();
    dir.cli(&["demo", "--legacy", "--out", "a"], true);
    let path = dir.0.join("a/baseline.modelshot");
    let original = fs::read_to_string(&path).unwrap();
    dir.cli(&["demo", "--legacy", "--out", "a"], false);
    assert!(Snapshot::load(&path).unwrap().save(&path).is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), original);
    dir.cli(&["demo", "--legacy", "--seed", "17", "--out", "b"], true);
    assert!(
        dir.cli(
            &["compare", "a/baseline.modelshot", "b/latest.modelshot"],
            false
        )
        .contains("cannot pair different benchmarks")
    );
    fs::write(&path, original.replace("CAB", "ABC")).unwrap();
    assert!(
        dir.cli(&["inspect", "a/baseline.modelshot"], false)
            .contains("changed or damaged after it was saved. Use a copy or a backup")
    );
}

#[test]
fn recorded_runs_are_verifiable_comparable_and_preserved() {
    let dir = Workspace::new();
    dir.cli(&["init"], true);
    for model in ["perfect", "regressed"] {
        dir.cli(&["snapshot", "--seed", "314", "--model", model], true);
    }
    let history = dir.cli(&["history", "--rebuild"], true);
    assert!(history.contains("perfect"));
    assert!(history.contains("regressed"));
    dir.cli(
        &[
            "snapshot",
            "--model",
            "mock:perfect",
            "--writing",
            "--seed",
            "42",
            "--out",
            "a.modelshot",
        ],
        true,
    );
    let bytes = fs::read(dir.0.join("a.modelshot")).unwrap();
    let output = dir.cli(
        &[
            "recheck",
            "a.modelshot",
            "--model",
            "mock:regressed",
            "--fresh-seed",
            "2",
            "--out",
            "b.modelshot",
        ],
        true,
    );
    assert!(output.contains("Regressed  replay-001"));
    assert!(!output.contains("Regressed  fresh-"));
    assert!(
        dir.cli(&["verify", "b.modelshot"], true)
            .contains("Verified SHA-256")
    );
    assert!(
        dir.cli(
            &["compare", "a.modelshot", "b.modelshot", "--details"],
            true
        )
        .contains("McNemar")
    );
    assert!(
        dir.cli(&["inspect", "b.modelshot", "--task", "fresh-002"], true)
            .contains("Prompt:")
    );
    dir.cli(
        &[
            "regrade",
            "b.modelshot",
            "--offline",
            "--out",
            "derived.modelshot",
        ],
        true,
    );
    dir.cli(
        &[
            "regrade",
            "b.modelshot",
            "--offline",
            "--out",
            "derived.modelshot",
        ],
        false,
    );
    fs::write(dir.0.join("verdict.json"),r#"{"marks":[{"pass":false,"evidence":"R1"},{"pass":true,"evidence":"R2"},{"pass":true,"evidence":"R3"}]}"#).unwrap();
    dir.cli(
        &[
            "review",
            "a.modelshot",
            "--task",
            "replay-007",
            "--reviewer",
            "reviewer",
            "--verdict",
            "verdict.json",
            "--out",
            "reviewed.modelshot",
        ],
        true,
    );
    let review = dir.cli(
        &["inspect", "reviewed.modelshot", "--method", "human"],
        true,
    );
    assert!(review.contains("human · 2/3"));
    assert_eq!(fs::read(dir.0.join("a.modelshot")).unwrap(), bytes);
}

#[test]
fn repository_repair_is_replayable_and_fully_gradable_without_a_compiler() {
    let dir = Workspace::new();
    dir.cli(
        &[
            "snapshot",
            "--model",
            "mock:perfect",
            "--repository",
            "--seed",
            "42",
            "--out",
            "a.modelshot",
        ],
        true,
    );
    let first = dir.cli(&["inspect", "a.modelshot", "--task", "replay-007"], true);
    assert!(first.contains("rust-repository-repair"));
    assert!(first.contains("deterministic · 6/6"));
    assert!(first.contains("src/load.rs"));
    assert!(!first.contains("Sandbox"));
    dir.cli(
        &[
            "recheck",
            "a.modelshot",
            "--model",
            "mock:regressed",
            "--fresh-seed",
            "43",
            "--out",
            "b.modelshot",
        ],
        true,
    );
    let changes = dir.cli(
        &["compare", "a.modelshot", "b.modelshot", "--failures"],
        true,
    );
    let repair = changes
        .split_once("Regressed  replay-007 #1  6/6 → 0/6")
        .unwrap()
        .1;
    assert_eq!(repair.matches("Latest lost 1").count(), 6);
    dir.cli(&["verify", "b.modelshot"], true);
}

#[test]
fn manual_provider_exposes_only_prompts_and_accepts_missing_answers() {
    let dir = Workspace::new();
    dir.cli(&["prepare", "--seed", "988", "--out", "sheet.json"], true);
    let path = dir.0.join("sheet.json");
    let text = fs::read_to_string(&path).unwrap();
    for field in [
        "\"seed\"",
        "reference",
        "rationale",
        "replay_seed",
        "system_prompt",
    ] {
        assert!(!text.contains(field));
    }
    let mut sheet: serde_json::Value = serde_json::from_str(&text).unwrap();
    sheet["responses"][0]["answer"] = serde_json::json!("untrusted\u{001b}[2J");
    fs::write(&path, sheet.to_string()).unwrap();
    dir.cli(
        &[
            "import",
            "sheet.json",
            "--model",
            "unverified",
            "--subject",
            "consumer",
            "--out",
            "import.modelshot",
        ],
        true,
    );
    let report = dir.cli(&["inspect", "import.modelshot"], true);
    assert!(report.contains("Missing: 11"));
    assert!(!report.contains('\u{001b}'));
    assert!(report.contains("version unknown"));
    sheet["responses"][0]["prompt"] = serde_json::json!("altered");
    fs::write(&path, sheet.to_string()).unwrap();
    dir.cli(&["import", "sheet.json", "--model", "external"], false);
    fs::remove_file(dir.0.join("sheet.json.private.json")).unwrap();
    let told = dir.cli(&["import", "sheet.json", "--model", "external"], false);
    assert!(
        told.contains("It needs the file \"sheet.json.private.json\""),
        "{told}"
    );
}

#[test]
fn no_implicit_remote_inference_or_credential_echo() {
    let dir = Workspace::new();
    let blocked = dir.cli(
        &["snapshot", "--provider", "openai", "--model", "example"],
        false,
    );
    assert!(blocked.contains("--allow-remote"));
    let budget = dir.cli(
        &[
            "snapshot",
            "--provider",
            "openai",
            "--model",
            "example",
            "--budget",
            "5.00",
        ],
        false,
    );
    assert!(budget.contains("No calls made"));
    let dry = dir.cli(
        &[
            "snapshot",
            "--provider",
            "openai",
            "--model",
            "example",
            "--dry-run",
        ],
        true,
    );
    assert!(dry.contains("Exact spending unavailable"));
    let file = dir.0.join("system.txt");
    fs::write(&file, "do not persist synthetic-credential-canary").unwrap();
    let rejected = dir.cli(
        &[
            "snapshot",
            "--provider",
            "openai",
            "--model",
            "example",
            "--system-file",
            "system.txt",
            "--dry-run",
        ],
        false,
    );
    assert!(rejected.contains("credential"));
    assert!(!rejected.contains("synthetic-credential-canary"));
}

#[test]
fn command_shapes_are_consistent() {
    let dir = Workspace::new();
    for name in [
        "snapshot", "recheck", "watch", "prepare", "import", "config", "inspect", "compare",
        "judge", "review", "history", "power", "verify", "regrade",
    ] {
        assert!(dir.cli(&[name, "--help"], true).contains("Usage:"));
    }
}

#[test]
fn export_is_inert_and_redaction_drops_raw_text_and_identifiers() {
    let dir = Workspace::new();
    dir.cli(&["prepare", "--out", "answers.json"], true);
    let path = dir.0.join("answers.json");
    let mut sheet: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let hostile = "</script><img src=x onerror=alert(42)>PRIVATE-ANSWER\u{2028}";
    sheet["responses"][1]["answer"] = serde_json::json!(hostile);
    fs::write(&path, sheet.to_string()).unwrap();
    dir.cli(
        &[
            "import",
            "answers.json",
            "--model",
            "PRIVATE-MODEL",
            "--out",
            "x.modelshot",
        ],
        true,
    );
    dir.cli(&["export", "x.modelshot", "--out", "report.html"], true);
    let html = fs::read_to_string(dir.0.join("report.html")).unwrap();
    assert!(html.contains("PRIVATE-ANSWER"));
    assert!(html.contains("Content-Security-Policy"));
    assert!(html.contains("\\u003c/script\\u003e"));
    assert!(!html.contains("<img src=x"));
    assert!(!html.contains("innerHTML"));
    dir.cli(
        &[
            "export",
            "x.modelshot",
            "--redact",
            "--format",
            "json",
            "--out",
            "redacted.json",
        ],
        true,
    );
    let redacted = fs::read_to_string(dir.0.join("redacted.json")).unwrap();
    assert!(!redacted.contains("PRIVATE"));
    assert!(!redacted.contains("prompt"));
    assert!(!redacted.contains("raw_response"));
    let v: serde_json::Value = serde_json::from_str(&redacted).unwrap();
    assert_eq!(v["redacted"], true);
    assert!(v["latest"].get("meta").is_none());
    dir.cli(&["export", "x.modelshot", "--out", "report.html"], false);
}

fn accept_local(socket: &std::net::TcpListener) -> std::net::TcpStream {
    use std::time::{Duration, Instant};
    socket.set_nonblocking(true).unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        match socket.accept() {
            Ok((s, _)) => {
                // Accepted sockets can inherit nonblocking mode on Windows.
                s.set_nonblocking(false).unwrap();
                return s;
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(5))
            }
            Err(e) => panic!("missing local request: {e}"),
        }
    }
}

#[test]
fn interrupted_capture_recovery_is_offline_bounded_and_preserves_partial_billing() {
    use modelshot_core::study::{Kind, Record, Status};
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::process::Stdio;
    use std::time::Duration;

    let dir = Workspace::new();
    let socket = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", socket.local_addr().unwrap());
    let file = "trial.modelshot.pending";
    let mut child = Command::new(env!("CARGO_BIN_EXE_modelshot"))
        .current_dir(&dir.0)
        .env("MODELSHOT_HOME", dir.0.join("personal"))
        .env("OPENAI_API_KEY", "synthetic-credential-canary")
        .args([
            "snapshot",
            "--provider",
            "compatible",
            "--endpoint",
            &url,
            "--model",
            "local-fixture",
            "--seed",
            "10",
            "--out",
            "trial.modelshot",
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut first = accept_local(&socket);
    first
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let mut reader = BufReader::new(&first);
    let mut line = String::new();
    let mut length = 0usize;
    loop {
        line.clear();
        assert_ne!(reader.read_line(&mut line).unwrap(), 0);
        if line == "\r\n" {
            break;
        }
        if let Some(size) = line.to_lowercase().strip_prefix("content-length: ") {
            length = size.trim().parse().unwrap();
        }
    }
    reader.read_exact(&mut vec![0; length]).unwrap();
    let body = r#"{"model":"test-version-1","choices":[{"message":{"content":"first answer"},"finish_reason":"stop"}]}"#;
    write!(first,"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
    drop(first);
    let pending_request = accept_local(&socket);
    // An active capture must refuse concurrent recovery.
    let locked = dir.cli(&["recover", file], false);
    child.kill().unwrap();
    child.wait().unwrap();
    drop(pending_request);
    drop(socket);
    assert!(locked.contains("This run is still going on. Wait"));
    let pending = dir.0.join(file);
    let data = fs::read_to_string(&pending).unwrap();
    assert!(data.contains("first answer"));
    assert!(!data.contains("synthetic-credential-canary"));
    assert!(!dir.0.join("trial.modelshot").exists());
    fs::write(&pending, format!("{data}torn tail without newline")).unwrap();
    let log = dir.cli(&["recover", file, "--out", "recovered.modelshot"], true);
    assert!(log.contains("Recovered offline"));
    let record = Record::load(&dir.0.join("recovered.modelshot")).unwrap();
    let rows = &record.run().observations;
    assert_eq!(record.run().kind, Kind::Recovery);
    assert_eq!(rows[0].response.raw.as_deref(), Some("first answer"));
    assert_eq!(rows[1].response.status, Status::Interrupted);
    assert!(
        rows[2..]
            .iter()
            .all(|o| o.response.status == Status::Cancelled)
    );
    assert_eq!(
        modelshot_core::analysis::summarize(&record, None)
            .operations
            .unreported,
        2
    );
    assert!(pending.is_file());
    let home = modelshot_engine::storage::Home(dir.0.join("personal"));
    home.init().unwrap();
    let local = home.snapshots().join("interrupted.pending");
    fs::copy(&pending, &local).unwrap();
    let (saved, archive) = home.recover_and_archive(&local).unwrap();
    assert_eq!(fs::read(archive).unwrap(), fs::read(&pending).unwrap());
    assert_eq!(Record::load(&saved).unwrap().id(), record.id());
    assert_eq!(home.save(&record, None).unwrap(), saved);
    let history = home.history(false).unwrap();
    assert!(history.pending.is_empty() && history.entries[0].partial());
    assert!(history.entries[0].series.is_none());
    fs::write(&pending, data.replace("first answer", "changed answer")).unwrap();
    assert!(dir.cli(&["recover", file], false).contains("damaged"));
}

#[test]
fn calibration_lists_unique_fresh_items_and_refuses_a_different_model() {
    let dir = Workspace::new();
    dir.cli(
        &[
            "snapshot",
            "--model",
            "mock:perfect",
            "--seed",
            "42",
            "--out",
            "a.modelshot",
        ],
        true,
    );
    dir.cli(
        &[
            "recheck",
            "a.modelshot",
            "--model",
            "mock:regressed",
            "--out",
            "b.modelshot",
        ],
        true,
    );
    let display = dir.cli(&["calibrate", "a.modelshot", "a.modelshot"], true);
    assert!(display.contains("SIMULATED") && display.contains("6 duplicate prompts excluded"));
    let help = dir.cli(&["calibrate", "--help"], true);
    assert!(
        help.contains("starts of an ID, latest or baseline"),
        "{help}"
    );
    let data: serde_json::Value =
        serde_json::from_str(&dir.cli(&["calibrate", "a.modelshot", "--json"], true)).unwrap();
    assert_eq!(data["simulated"], true);
    assert_eq!(data["levels"].as_array().unwrap().len(), 6);
    assert!(
        data["levels"][0]["items"][0]["task"]
            .as_str()
            .unwrap()
            .starts_with("fresh-")
    );
    assert!(
        dir.cli(&["calibrate", "a.modelshot", "b.modelshot"], false)
            .contains("same model")
    );
}

#[test]
fn damaged_preferences_cannot_block_inspection_or_be_silently_replaced() {
    let dir = Workspace::new();
    dir.cli(&["init"], true);
    dir.cli(
        &["snapshot", "--model", "mock:perfect", "--seed", "42"],
        true,
    );
    let home = dir.0.join("personal");
    let prefs = home.join("preferences.json");
    let record = fs::read_dir(home.join("snapshots"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let original = fs::read(&record).unwrap();
    let damaged = br#"{"provider":"openai","model":"broken saved identifier""#;
    fs::write(&prefs, damaged).unwrap();
    assert!(
        dir.cli(&["config", "--model", "perfect"], false)
            .contains("config --reset")
    );
    assert!(
        !dir.cli(&["init"], false)
            .contains("broken saved identifier")
    );
    dir.cli(&["config", "--reset", "--provider", "openai"], false);
    assert_eq!(fs::read(&prefs).unwrap(), damaged);
    assert!(
        dir.cli(&["history", "--rebuild"], true)
            .contains("SIMULATED")
    );
    dir.cli(&["verify", record.to_str().unwrap()], true);
    let result = dir.cli(&["config", "--reset"], true);
    assert!(result.contains("Kept previous preferences"));
    let backup = fs::read_dir(&home)
        .unwrap()
        .filter_map(Result::ok)
        .find(|e| {
            e.file_name()
                .to_string_lossy()
                .starts_with("preferences-before-reset-")
        })
        .unwrap();
    assert_eq!(
        fs::read(backup.path().join("preferences.json")).unwrap(),
        damaged
    );
    assert!(
        dir.cli(&["config"], true)
            .contains("\"provider\": \"mock\"")
    );
    dir.cli(&["snapshot", "--seed", "43"], true);
    assert_eq!(fs::read(record).unwrap(), original);
}

#[test]
fn settings_changed_at_the_same_time_are_all_kept() {
    let dir = Workspace::new();
    // Showing them writes nothing, not even the folder.
    assert!(dir.cli(&["config"], true).contains("\"repeats\": 1"));
    assert!(!dir.0.join("personal").exists());
    let changes = [
        ["--model", "flaky"],
        ["--preset", "thorough"],
        ["--repeats", "4"],
        ["--max-output-tokens", "777"],
        ["--code", "true"],
        ["--writing", "true"],
        ["--repository", "true"],
    ];
    let running: Vec<_> = changes
        .iter()
        .map(|change| {
            let mut command = dir.command(&[&["config"], &change[..]].concat());
            command.stdout(std::process::Stdio::null()).spawn().unwrap()
        })
        .collect();
    for mut child in running {
        assert!(child.wait().unwrap().success());
    }
    let shown = dir.cli(&["config"], true);
    for (name, value) in [
        ("model", "\"flaky\""),
        ("preset", "\"thorough\""),
        ("repeats", "4"),
        ("max_output_tokens", "777"),
        ("desktop_code", "true"),
        ("desktop_writing", "true"),
        ("desktop_repository", "true"),
    ] {
        assert!(shown.contains(&format!("\"{name}\": {value}")), "{shown}");
    }
}

#[cfg(unix)]
#[test]
fn reset_moves_symlinks_and_leaves_the_target_untouched() {
    let dir = Workspace::new();
    dir.cli(&["init"], true);
    let path = dir.0.join("personal/preferences.json");
    let target = dir.0.join("untouched");
    fs::write(&target, "private").unwrap();
    fs::remove_file(&path).unwrap();
    std::os::unix::fs::symlink(&target, &path).unwrap();
    dir.cli(&["config", "--model", "perfect"], false);
    assert!(path.is_symlink());
    dir.cli(&["config", "--reset"], true);
    assert!(!path.is_symlink());
    dir.cli(&["config"], true);
    assert_eq!(fs::read_to_string(&target).unwrap(), "private");
}

#[test]
fn html_preserves_execution_seeds_outside_javascript_integer_precision() {
    let dir = Workspace::new();
    dir.cli(
        &[
            "snapshot",
            "--model",
            "mock:perfect",
            "--code",
            "--seed",
            "18446744073709551615",
            "--out",
            "max.modelshot",
        ],
        true,
    );
    for format in ["html", "json"] {
        dir.cli(
            &[
                "export",
                "max.modelshot",
                "--format",
                format,
                "--out",
                &format!("max.{format}"),
            ],
            true,
        );
    }
    let html = fs::read_to_string(dir.0.join("max.html")).unwrap();
    let read = |file: &str| {
        serde_json::from_slice::<serde_json::Value>(&fs::read(dir.0.join(file)).unwrap()).unwrap()
    };
    let snapshot = read("max.modelshot");
    let export = read("max.json");
    let mut checked = 0;
    for (i, obs) in snapshot["run"]["observations"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
    {
        if let Some(seed) = obs["execution"]["seed"].as_u64() {
            assert!(seed > (1 << 53));
            assert_eq!(export["latest"]["answers"][i]["execution"]["seed"], seed);
            assert!(html.contains(&format!("\"seed\":\"{seed}\"")));
            checked += 1;
        }
    }
    assert_eq!(checked, 2);
}
#[test]
fn modern_demo_has_repeatable_tasks_private_files_and_a_working_next_step() {
    use modelshot_core::study::Record;
    let dir = Workspace::new();
    for folder in ["one", "two"] {
        let demo = dir.cli(
            &["demo", "--seed", "18446744073709551615", "--out", folder],
            true,
        );
        assert!(
            demo.contains("SIMULATED") && demo.contains("Reproduced all 12 baseline questions")
        );
        assert!(demo.contains("2 regressed questions"));
        assert!(
            demo.contains("Expected:") && demo.contains("Actual:") && demo.contains("Latest lost")
        );
        assert!(demo.contains("modelshot recheck"));
    }
    for file in ["baseline.modelshot", "latest.modelshot"] {
        let load = |s: &str| Record::load(&dir.0.join(s).join(file)).unwrap();
        let a = load("one");
        let b = load("two");
        assert_eq!(a.run().schema_version, 2);
        assert_eq!(a.run().plan, b.run().plan);
        assert_eq!(a.run().observations, b.run().observations);
    }
    let a = "one/baseline.modelshot";
    let b = "one/latest.modelshot";
    dir.cli(
        &[
            "recheck",
            a,
            "--fresh-seed",
            "37",
            "--out",
            "next.modelshot",
        ],
        true,
    );
    dir.cli(
        &["regrade", b, "--offline", "--out", "grade.modelshot"],
        true,
    );
    dir.cli(&["verify", "grade.modelshot"], true);
    let inspect = dir.cli(&["inspect", a], true);
    for debug in ["Model {", "Usage {", "Latency None", "Some("] {
        assert!(!inspect.contains(debug));
    }
    assert!(
        dir.cli(&["compare", a, b, "--fail-on-regression"], false)
            .contains("lower replay task score")
    );
    assert!(
        dir.cli(&["compare", b, a], true)
            .contains("Reversed lineage")
    );
    assert!(
        dir.cli(&["compare", a, a, "--fail-on-regression"], true)
            .contains("Self-comparison")
    );
    dir.cli(&["demo", "--legacy", "--out", "legacy"], true);
    assert!(
        dir.cli(&["recheck", "legacy/baseline.modelshot"], false)
            .contains("legacy v1 demo")
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for p in ["one", "legacy", a, "legacy/latest.modelshot"] {
            assert_eq!(
                fs::metadata(dir.0.join(p)).unwrap().permissions().mode() & 0o077,
                0
            );
        }
    }
}

#[test]
fn partial_history_and_failure_filters_expose_availability_losses_and_exclude_trends() {
    use modelshot_core::study::Record;
    use modelshot_engine::storage::Home;
    let dir = Workspace::new();
    dir.cli(
        &[
            "snapshot",
            "--model",
            "mock:perfect",
            "--preset",
            "standard",
            "--seed",
            "11",
        ],
        true,
    );
    let home = Home(dir.0.join("personal"));
    let first = home.history(false).unwrap().entries.remove(0);
    let a = first.path.to_str().unwrap();
    let seed = Record::load(&first.path)
        .unwrap()
        .run()
        .plan
        .fresh_seed
        .to_string();
    let output = dir.cli(
        &["recheck", a, "--model", "mock:flaky", "--fresh-seed", &seed],
        true,
    );
    assert!(output.contains("repeated previous prompts"));
    let last = home
        .history(false)
        .unwrap()
        .entries
        .into_iter()
        .find(|e| e.model == "flaky")
        .unwrap();
    let b = last.path.to_str().unwrap();
    assert!(last.partial() && last.series.is_none());
    let history = dir.cli(&["history"], true);
    assert_eq!(history.matches("(16/25)").count(), 2, "{history}");
    let failures = ["compare", a, b, "--failures", "--fail-on-regression"];
    let short = dir.cli(&failures, true);
    assert!(short.contains("on 16 of 25 questions · PARTIAL 25/25 graded before, 16/25 after"));
    let diff = dir.cli(&[&failures[..], &["--details"]].concat(), true);
    assert_eq!(diff.matches("Newly ungraded  replay-").count(), 9);
    assert!(!diff.contains("Regressed  replay-"));
    assert!(diff.contains("16/25 matched attempts"));
    assert!(diff.contains("PARTIAL 32/50 graded"));
    assert!(diff.contains("Try the thorough preset"));
    let view = dir.cli(&["inspect", b, "--failures"], true);
    assert_eq!(view.matches("Unscored:").count(), 18);
    assert!(
        dir.cli(&["recheck", b, "--dry-run"], true)
            .contains("PARTIAL snapshot")
    );
}

#[test]
fn dead_endpoint_stops_early_saves_evidence_and_does_not_report_success() {
    use modelshot_core::study::{Record, Status};
    let dir = Workspace::new();
    // Close three connections before sending HTTP. An unbound port can
    // instead time out on Windows or be reused by an unrelated process.
    let socket = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", socket.local_addr().unwrap());
    let server = std::thread::spawn(move || {
        for _ in 0..3 {
            drop(accept_local(&socket));
        }
    });
    let args = [
        "snapshot",
        "--model",
        "local-test",
        "--provider",
        "compatible",
        "--endpoint",
        &url,
        "--timeout-seconds",
        "5",
        "--out",
        "dead.modelshot",
    ];
    let result = dir.cli(&args, false);
    server.join().unwrap();
    assert!(
        result.contains("The local server did not answer."),
        "{result}"
    );
    let r = Record::load(&dir.0.join("dead.modelshot")).unwrap();
    let op = modelshot_core::analysis::summarize(&r, None).operations;
    assert_eq!(op.status[&Status::TransportError], 3);
    assert_eq!(op.status[&Status::NotSent], 9);
    assert_eq!(op.unreported, 3);
    assert!(op.identities.is_empty());
    assert!(dir.cli(&args, false).contains("already exists"));
    let pending = dir.0.join("dead.modelshot.pending");
    fs::rename(dir.0.join("dead.modelshot"), &pending).unwrap();
    let blocked = dir.cli(&args, false);
    assert!(blocked.contains("modelshot recover") && blocked.contains("dead.modelshot.pending"));
}

#[test]
fn placeholder_keys_do_not_break_offline_work_and_invalid_inputs_name_the_field() {
    let dir = Workspace::new();
    let output = Command::new(env!("CARGO_BIN_EXE_modelshot"))
        .current_dir(&dir.0)
        .env("MODELSHOT_HOME", dir.0.join("personal"))
        .env("OPENAI_API_KEY", "1")
        .env("GEMINI_API_KEY", "ollama")
        .env("OPENROUTER_API_KEY", "none")
        .env("ANTHROPIC_API_KEY", "mock")
        .args(["demo", "--out", "example"])
        .output()
        .unwrap();
    assert!(output.status.success());
    for (args, field) in [
        (vec!["snapshot", "--model", "mock:bad"], "mock model"),
        (vec!["snapshot", "--model", "unspecified"], "--provider"),
        (
            vec![
                "snapshot",
                "--provider",
                "gemini",
                "--model",
                "../x",
                "--dry-run",
            ],
            "Gemini",
        ),
        (vec!["snapshot", "--temperature", "3"], "temperature"),
        (vec!["snapshot", "--retries", "9"], "retries"),
        (
            vec![
                "snapshot",
                "--provider",
                "openrouter",
                "--model",
                "example",
                "--stop-at",
                "0",
            ],
            "stop-at",
        ),
        (
            vec![
                "snapshot",
                "--provider",
                "anthropic",
                "--model",
                "example",
                "--reasoning-effort",
                "high",
            ],
            "reasoning effort",
        ),
        (
            vec![
                "judge",
                "example/latest.modelshot",
                "--task",
                "replay-001",
                "--provider",
                "mock",
                "--model",
                "perfect",
            ],
            "a simulation cannot judge an answer. Choose a real model",
        ),
        (
            vec!["import", "absent.json", "--model", "fixture"],
            "\"absent.json\"",
        ),
    ] {
        let message = dir.cli(&args, false);
        assert!(message.contains(field), "{args:?} {message}");
    }
    let relative = Command::new(env!("CARGO_BIN_EXE_modelshot"))
        .current_dir(&dir.0)
        .env("MODELSHOT_HOME", "relative")
        .arg("history")
        .output()
        .unwrap();
    assert!(!relative.status.success());
    assert!(
        String::from_utf8(relative.stderr)
            .unwrap()
            .contains("absolute path")
    );
    assert!(!dir.0.join("relative").exists());
    let opts = ["snapshot", "--pack", "wrong.json", "--dry-run"];
    let path = dir.0.join("wrong.json");
    fs::write(&path, r#"{"unexpected_field":"sensitive content"}"#).unwrap();
    let invalid = dir.cli(&opts, false);
    assert!(invalid.contains("unexpected_field") && !invalid.contains("sensitive content"));
    fs::File::create(path)
        .unwrap()
        .set_len(4 * 1024 * 1024 + 1)
        .unwrap();
    assert!(dir.cli(&opts, false).contains("4 MiB"));
    dir.cli(&["prepare", "--out", "form.json"], true);
    let path = dir.0.join("form.json");
    let mut sheet: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    sheet["responses"][1]["attempt"] = 2.into();
    fs::write(&path, sheet.to_string()).unwrap();
    assert!(
        dir.cli(&["import", "form.json", "--model", "fixture"], false)
            .contains("entry 2")
    );
}

#[cfg(unix)]
#[test]
fn closed_output_pipes_do_not_print_errors_or_panic() {
    use std::process::Stdio;
    let dir = Workspace::new();
    dir.cli(&["demo", "--out", "demo"], true);
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let output = Command::new(env!("CARGO_BIN_EXE_modelshot"))
        .current_dir(&dir.0)
        .args(["inspect", "demo/latest.modelshot"])
        .stdout(Stdio::from(writer.try_clone().unwrap()))
        .stderr(Stdio::from(writer))
        .status()
        .unwrap();
    assert!(output.success(), "{output}");
}

/// Run with a standard output whose reader has already left.
#[cfg(unix)]
fn unread(dir: &Workspace, args: &[&str]) -> std::process::Output {
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    Command::new(env!("CARGO_BIN_EXE_modelshot"))
        .current_dir(&dir.0)
        .env("MODELSHOT_HOME", dir.0.join("personal"))
        .args(args)
        .stdout(std::process::Stdio::from(writer))
        .output()
        .unwrap()
}

#[cfg(unix)]
#[test]
fn a_reader_that_leaves_early_changes_neither_the_result_nor_the_exit_code() {
    let dir = Workspace::new();
    dir.cli(&["demo", "--out", "demo"], true);
    let saved = unread(
        &dir,
        &[
            "snapshot",
            "--model",
            "mock:perfect",
            "--out",
            "a.modelshot",
        ],
    );
    assert!(
        saved.status.success() && saved.stderr.is_empty(),
        "{saved:?}"
    );
    dir.cli(&["verify", "a.modelshot"], true);
    let check = [
        "compare",
        "demo/baseline.modelshot",
        "demo/latest.modelshot",
        "--fail-on-regression",
    ];
    let lower = unread(&dir, &check);
    assert_eq!(lower.status.code(), Some(1), "{lower:?}");
    assert!(String::from_utf8_lossy(&lower.stderr).contains("lower replay task score"));
}

#[cfg(unix)]
#[test]
fn nothing_is_sent_when_nobody_can_read_what_a_run_involves() {
    let dir = Workspace::new();
    let socket = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    socket.set_nonblocking(true).unwrap();
    let url = format!("http://{}", socket.local_addr().unwrap());
    let run = unread(
        &dir,
        &[
            "snapshot",
            "--provider",
            "compatible",
            "--model",
            "fixture",
            "--endpoint",
            &url,
            "--out",
            "a.modelshot",
        ],
    );
    assert_eq!(run.status.code(), Some(130), "{run:?}");
    assert!(String::from_utf8_lossy(&run.stderr).contains("Stopped before the next request"));
    assert!(socket.accept().is_err() && !dir.0.join("a.modelshot").exists());
}

#[test]
fn a_comparison_with_gaps_never_pairs_a_matched_mean_with_the_whole_count() {
    let dir = Workspace::new();
    let capture = |args: &[&str]| dir.cli(args, true);
    capture(&[
        "snapshot",
        "--model",
        "mock:flaky",
        "--seed",
        "42",
        "--out",
        "a.modelshot",
    ]);
    capture(&[
        "recheck",
        "a.modelshot",
        "--model",
        "mock:regressed",
        "--fresh-seed",
        "43",
        "--out",
        "b.modelshot",
    ]);
    let whole = capture(&["inspect", "b.modelshot"]);
    assert!(whole.contains("mean  66.7%"), "{whole}");
    let short = capture(&["compare", "a.modelshot", "b.modelshot"]);
    let replay = "Replay 100.0% →  75.0% on 4 of 6 questions · PARTIAL 4/6 graded before, 6/6 after · every graded answer 100.0% → 66.7% · -25.0 pp";
    assert!(short.contains(replay), "{short}");
    let text = capture(&["compare", "a.modelshot", "b.modelshot", "--details"]);
    let replay = "replay all categories   100.0% →  75.0% on 4/6 matched answers · PARTIAL 4/6 graded before, 6/6 after · every graded answer 100.0% → 66.7%";
    assert!(text.contains(replay), "{text}");
    assert!(!text.contains("75.0% (6/6 graded)"), "{text}");
}

#[test]
fn both_spellings_of_a_simulated_profile_work_everywhere() {
    let dir = Workspace::new();
    let shown = dir.cli(&["config", "--model", "mock:flaky"], true);
    assert!(shown.contains(r#""model": "flaky""#), "{shown}");
    let args = ["--provider", "mock", "--model", "mock:perfect"];
    let plan = [&["snapshot"][..], &args, &["--dry-run"]].concat();
    dir.cli(&plan, true);
    let unknown = dir.cli(&["config", "--model", "mock:best"], false);
    assert!(unknown.contains("unknown mock model"), "{unknown}");
}

#[test]
fn errors_name_the_file_or_the_option_and_what_is_accepted() {
    let dir = Workspace::new();
    dir.cli(&["demo", "--out", "demo"], true);
    dir.cli(&["demo", "--legacy", "--out", "old"], true);
    let new = "demo/latest.modelshot";
    let old = fs::read_dir(dir.0.join("old"))
        .unwrap()
        .map(|f| f.unwrap().path())
        .next()
        .unwrap();
    let old = old.to_str().unwrap();
    for (args, expected) in [
        (&["verify", "nofile"][..], "nofile"),
        (&["compare", new, "nofile"], "nofile"),
        (&["export", new, "--baseline", "nofile"], "nofile"),
        (&["recover", "nofile"], "nofile"),
        (&["prepare", "--out", "nowhere/a.json"], "nowhere"),
        (&["config", "--repeats", "0"], "between 1 and 10"),
        (
            &["config", "--max-output-tokens", "32769"],
            "between 1 and 32768",
        ),
        (&["watch", "demo/baseline.modelshot", "--every", "5"], "6h"),
        (&["history", "--threshold", "nan"], "from 0 to 1"),
        (&["compare", new, new, "--threshold", "-0.1"], "from 0 to 1"),
        (&["compare", old, old, "--method", "human"], "--method"),
        (&["export", old, "--method", "human"], "first snapshot"),
        (&["export", new, "--baseline", old], "first snapshot"),
    ] {
        let text = dir.cli(args, false);
        assert!(text.contains(expected), "{args:?}: {text}");
    }
    let power = ["power", "--pairs", "10", "--discordance", "0.5"];
    dir.cli(&[&power[..], &["--effect", "-0.5"]].concat(), true);
    let one = ["power", "--pairs", "1", "--discordance", "0.5"];
    let one = dir.cli(&[&one[..], &["--effect", "0.5"]].concat(), true);
    assert!(one.contains("for 1 independent binary pair ·"), "{one}");
}

#[cfg(unix)]
#[test]
fn a_path_keeps_its_backslashes() {
    let dir = Workspace::new();
    let run = ["snapshot", "--provider", "ollama", "--model", "x"];
    let prompt = ["--system-file", r"a\b", "--dry-run"];
    let told = dir.cli(&[&run[..], &prompt].concat(), false);
    assert!(told.contains(r#"--system-file "a\b". Supply"#), "{told}");
    let told = dir.cli(&["demo", "--legacy", "--out", r"c\d"], true);
    assert!(told.contains(r#"Saved "c\d/baseline"#), "{told}");
    let home = dir.0.join(r"e\f");
    fs::create_dir_all(home.join("preferences.json")).unwrap();
    let mut reset = dir.command(&["config", "--reset"]);
    let output = reset.env("MODELSHOT_HOME", home).output().unwrap();
    let told = String::from_utf8(output.stderr).unwrap();
    assert!(
        told.contains(r#"e\f/preferences.json" is not a file"#),
        "{told}"
    );
}

#[test]
fn an_empty_result_says_so() {
    let dir = Workspace::new();
    let pack = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/bbeh-30.modelshot-pack"
    );
    let perfect = ["snapshot", "--model", "mock:perfect"];
    dir.cli(&perfect, true);
    dir.cli(
        &[&perfect[..], &["--pack", pack, "--out", "fixed.modelshot"]].concat(),
        true,
    );
    let seeded = ["--pack", pack, "--seed", "7", "--dry-run"];
    let seeded = dir.cli(&[&perfect[..], &seeded].concat(), true);
    assert!(seeded.contains("so --seed changes nothing."), "{seeded}");
    let seeded = ["recheck", "fixed.modelshot", "--dry-run"];
    let text = dir.cli(&seeded, true);
    assert!(!text.contains("changes nothing"), "{text}");
    let text = dir.cli(&[&seeded[..], &["--fresh-seed", "7"]].concat(), true);
    assert!(text.contains("so --fresh-seed changes nothing."), "{text}");
    let code = ["--code", "--execute-code", "--out", "code.modelshot"];
    let code = dir.cli(&[&perfect[..], &code].concat(), true);
    if !modelshot_engine::sandbox::Sandbox::detect(true).available() {
        assert!(
            code.contains("2 Rust answers not compiled or graded"),
            "{code}"
        );
    }
    for (args, expected) in [
        (
            &["inspect", "fixed.modelshot", "--failures"][..],
            "Every answer shown here earned full credit.",
        ),
        (&["calibrate", "fixed.modelshot"], "No Fresh questions"),
        (&["history", "--model", "nope"], "No snapshots of model"),
        (
            &["export", "fixed.modelshot", "--with-history"],
            "no history chart",
        ),
    ] {
        let text = dir.cli(args, true);
        assert!(text.contains(expected), "{args:?}: {text}");
    }
}

#[test]
fn credential_echo_from_loopback_is_discarded_and_stops_the_run() {
    use modelshot_core::study::{Record, Status};
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::time::Duration;
    const SECRET: &str = "synthetic-credential-canary";
    let dir = Workspace::new();
    let socket = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", socket.local_addr().unwrap());
    let server = std::thread::spawn(move || {
        let mut channel = accept_local(&socket);
        channel
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let mut reader = BufReader::new(&channel);
        let mut len = None;
        loop {
            let mut line = String::new();
            assert!(reader.read_line(&mut line).unwrap() > 0);
            if line == "\r\n" {
                break;
            }
            let lower = line.to_ascii_lowercase();
            assert!(!lower.starts_with("authorization:"));
            if let Some(size) = lower.strip_prefix("content-length:") {
                len = Some(size.trim().parse::<usize>().unwrap());
            }
        }
        let mut body = vec![0; len.unwrap()];
        reader.read_exact(&mut body).unwrap();
        assert!(!String::from_utf8_lossy(&body).contains(SECRET));
        let reply = serde_json::json!({"model":"fixture","choices":[{
          "message":{"role":"assistant","content": SECRET},"finish_reason":"stop"
        }]})
        .to_string();
        write!(channel, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",reply.len(),reply).unwrap();
    });
    let output = Command::new(env!("CARGO_BIN_EXE_modelshot"))
        .current_dir(&dir.0)
        .env("MODELSHOT_HOME", dir.0.join("personal"))
        .env("OPENAI_API_KEY", SECRET)
        .args([
            "snapshot",
            "--model",
            "fixture",
            "--provider",
            "compatible",
            "--endpoint",
            &url,
            "--out",
            "redacted.modelshot",
        ])
        .output()
        .unwrap();
    server.join().unwrap();
    assert!(!output.status.success());
    let path = dir.0.join("redacted.modelshot");
    let r = Record::load(&path).unwrap();
    let rows = &r.run().observations;
    assert_eq!(rows[0].response.status, Status::CredentialBlocked);
    assert!(rows[0].response.raw.is_none());
    assert!(
        rows[1..]
            .iter()
            .all(|o| o.response.status == Status::NotSent)
    );
    assert!(!dir.0.join("redacted.modelshot.pending").exists());
    for data in [output.stdout, output.stderr, fs::read(path).unwrap()] {
        assert!(!String::from_utf8_lossy(&data).contains(SECRET));
    }
    assert!(
        dir.cli(&["inspect", "redacted.modelshot", "--failures"], true)
            .contains("Credential echo blocked")
    );
}

#[test]
fn a_benchmark_is_prepared_published_and_downloaded_from_a_folder() {
    let dir = Workspace::new();
    let shelf = dir.0.join("shelf");
    fs::create_dir_all(&shelf).unwrap();
    let example = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/bbeh-30.modelshot-pack"
    );
    let prepare = |extra: &[&str], success| {
        let mut args = vec!["marketplace", "prepare", example];
        args.extend(["--summary", "Thirty logic questions with one final answer."]);
        args.extend([
            "--author",
            "Example \u{1f9ea} Author",
            "--topics",
            "reasoning",
        ]);
        args.extend(["--out", "to-send.json"]);
        args.extend(extra);
        dir.cli(&args, success)
    };
    assert!(prepare(&["--title", "No"], false).contains("Give it a title"));
    assert!(!dir.0.join("to-send.json").exists());
    let ready = prepare(&["--title", "Thirty logic questions"], true);
    assert!(ready.contains("both become public when"));
    assert!(prepare(&["--title", "Thirty logic questions"], false).contains("exists"));

    let accept = [
        "marketplace",
        "accept",
        "to-send.json",
        "--catalog",
        "shelf",
    ];
    assert!(dir.cli(&accept, true).contains("Published"));
    assert!(dir.cli(&accept, false).contains("needs a new version"));
    let check = ["marketplace", "index", "--catalog", "shelf", "--check"];
    assert!(dir.cli(&check, true).contains("Verified 1 listing\n"));

    let list = |extra: &[&str]| {
        let mut args = vec!["marketplace", "list", "--from", "shelf"];
        args.extend(extra);
        dir.cli(&args, true)
    };
    assert!(list(&[]).contains("Thirty logic questions"));
    assert!(list(&["--search", "nothing like it"]).contains("0 benchmarks"));
    assert!(list(&["--language", "es"]).contains("0 benchmarks"));
    let name = fs::read_dir(shelf.join("listings")).unwrap().next();
    let name = name.unwrap().unwrap().file_name().into_string().unwrap();
    let name = name.split('@').next().unwrap();
    let from = ["--from", "shelf"];
    let show = dir.cli(&[&["marketplace", "show", name][..], &from].concat(), true);
    assert!(show.contains("First question") && show.contains("Versions     1\n"));
    let missing = ["marketplace", "show", name, "--version", "7"];
    let missing = dir.cli(&[&missing[..], &from].concat(), false);
    assert!(missing.contains("Available: 1"), "{missing}");
    assert!(
        dir.cli(&["marketplace", "show", "none", "--from", "shelf"], false)
            .contains("none")
    );
    let get = dir.cli(&[&["marketplace", "get", name][..], &from].concat(), true);
    assert!(get.contains("Saved Thirty logic questions"));
    let saved = fs::read_dir(dir.0.join("personal/benchmarks"))
        .unwrap()
        .count();
    assert_eq!(saved, 1);
    let out = [
        "marketplace",
        "get",
        name,
        "--out",
        "copy.json",
        "--from",
        "shelf",
    ];
    dir.cli(&out, true);
    assert!(dir.0.join("copy.json").is_file());
}

#[test]
fn the_manual_is_read_searched_and_saved_without_a_network() {
    let dir = Workspace::new();
    let list = dir.cli(&["manual"], true);
    assert!(list.contains("Take a snapshot") && list.contains("Output token cap"));
    let section = dir.cli(&["manual", "output", "token", "cap"], true);
    assert!(section.contains("Output token cap") && section.contains("512"));
    assert!(!section.contains("**"), "{section}");
    // Other words are searched for. A search names the sections it found.
    let found = dir.cli(&["manual", "docker", "container"], true);
    assert!(found.contains("Code execution"), "{found}");
    // A chapter lists what its sections are about.
    let chapter = dir.cli(&["manual", "Files", "and", "privacy"], true);
    assert!(chapter.starts_with("Files and privacy\n") && chapter.contains("\nData folder\n"));
    // A link to the web is of no use without its address.
    let printed = dir.cli(&["manual", "private", "information"], true);
    assert!(printed.contains("(https://"), "{printed}");
    // Words that are also a name can still be searched for, and a hit says in
    // which chapter it is.
    let named = dir.cli(&["manual", "seed", "--search"], true);
    assert!(named.matches("\n  ").count() > 2, "{named}");
    assert!(named.contains("(Files and privacy)") || named.contains("(Command line)"));
    let all = dir.cli(&["manual", "--all"], true);
    for section in modelshot_guide::manual().sections() {
        assert!(all.contains(&section.1.printed()), "{}", section.1.title);
    }
    let missing = dir.cli(&["manual", "xyzzy"], false);
    assert!(missing.contains("nothing in the manual matches"));

    let file = dir.0.join("manual.pdf");
    dir.cli(&["manual", "--out", "manual.pdf"], true);
    let saved = fs::read(&file).unwrap();
    assert!(saved.starts_with(b"%PDF-1.7") && saved.len() > 200_000);
    let refused = dir.cli(&["manual", "--out", "manual.pdf"], false);
    assert!(refused.contains("already exists"));
    assert_eq!(fs::read(&file).unwrap(), saved);
    for name in ["manual.html", "manual", "folder/"] {
        let refused = dir.cli(&["manual", "--out", name], false);
        assert!(refused.contains("has to end in .pdf"), "{refused}");
        assert!(!dir.0.join(name).exists());
    }
    dir.cli(&["manual", "--out", "SECOND.PDF"], true);
    dir.cli(&["manual", "seed", "--out", "seed.pdf"], false);
    // Reading creates no data folder.
    assert!(!dir.0.join("personal").exists());
}

/// The long options in a text, such as `--seed`.
fn options(text: &str) -> std::collections::BTreeSet<String> {
    let words = text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'));
    let long = words.filter(|w| w.len() > 3 && w.starts_with("--"));
    long.map(|w| w.trim_end_matches('-').to_owned()).collect()
}

#[test]
fn the_manual_names_every_command_and_option_and_no_others() {
    let dir = Workspace::new();
    let manual = modelshot_guide::SOURCE.replace("\r\n", "\n");
    let from = manual.find("\n## Command line\n").unwrap();
    let to = manual[from + 4..].find("\n## ").unwrap() + from + 4;
    let chapter = &manual[from..to];
    let commands = |help: &str| -> Vec<String> {
        // The first help has them in groups, each under its title.
        let list = help.split("Commands:\n").nth(1).unwrap_or_default();
        let list = list.split("\nOptions:\n").next().unwrap_or_default();
        let rows = list.lines().filter(|line| line.starts_with("  "));
        let names = rows.filter(|line| !line.starts_with("   "));
        names
            .filter_map(|line| line.split_whitespace().next())
            .filter(|name| *name != "help")
            .map(str::to_owned)
            .collect()
    };
    let first = commands(&dir.cli(&["--help"], true));
    let last = ["init", "key", "snapshot", "judge", "sandbox"];
    assert!(first.len() > 25 && last.iter().all(|c| first.contains(&(*c).to_owned())));
    let mut known = options("--help --version");
    let mut open: Vec<Vec<String>> = vec![vec![]];
    while let Some(path) = open.pop() {
        let mut args: Vec<&str> = path.iter().map(String::as_str).collect();
        args.push("--help");
        let help = dir.cli(&args, true);
        known.extend(options(&help));
        for name in commands(&help) {
            let named = [format!("`{name}`"), format!("modelshot {name}")];
            let nested = !path.is_empty() && chapter.contains(&name);
            assert!(
                nested || named.iter().any(|n| chapter.contains(n)),
                "the manual does not name the command {path:?} {name}"
            );
            open.push(path.iter().cloned().chain([name]).collect());
        }
    }
    let written = options(chapter);
    let missing: Vec<_> = known.difference(&written).collect();
    assert!(missing.is_empty(), "not in the manual: {missing:?}");
    let invented: Vec<_> = written
        .difference(&known)
        .filter(|o| !["--locked", "--frozen", "--path"].contains(&o.as_str()))
        .collect();
    assert!(invented.is_empty(), "only in the manual: {invented:?}");
}
