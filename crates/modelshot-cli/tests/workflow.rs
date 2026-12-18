use modelshot_core::Snapshot;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

struct Workspace(PathBuf);

impl Workspace {
    fn new() -> Self {
        let ns = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("modelshot-{}-{ns}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }

    fn cli(&self, args: &[&str], success: bool) -> String {
        let output = Command::new(env!("CARGO_BIN_EXE_modelshot"))
            .current_dir(&self.0)
            .env("MODELSHOT_HOME", self.0.join("personal"))
            .env("OPENAI_API_KEY", "synthetic-credential-canary")
            .args(args)
            .output()
            .unwrap();
        assert_eq!(output.status.success(), success, "{args:?}: {output:?}");
        String::from_utf8(if success {
            output.stdout
        } else {
            output.stderr
        })
        .unwrap()
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn default_demo_persists_a_pair_and_repeats_safely() {
    let dir = Workspace::new();
    for _ in 0..2 {
        let demo = dir.cli(&["demo"], true);
        assert!(demo.contains("SIMULATED"));
        assert!(demo.contains("Reproduced all 3 challenges independently with seed 42"));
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
    dir.cli(&["demo", "--seed", "42", "--out", "pair"], true);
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
    dir.cli(&["demo", "--out", "demo"], true);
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
    assert!(!message.contains(canary));
}

#[test]
fn refuses_overwrites_corruption_and_incompatible_pairs() {
    let dir = Workspace::new();
    dir.cli(&["demo", "--out", "a"], true);
    let path = dir.0.join("a/baseline.modelshot");
    let original = fs::read_to_string(&path).unwrap();
    dir.cli(&["demo", "--out", "a"], false);
    assert!(Snapshot::load(&path).unwrap().save(&path).is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), original);
    dir.cli(&["demo", "--seed", "17", "--out", "b"], true);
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
            .contains("SHA-256 mismatch")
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
            &["compare", "a.modelshot", "b.modelshot", "--failures"],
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

#[test]
fn interrupted_capture_recovery_is_offline_bounded_and_preserves_partial_billing() {
    use modelshot_core::study::{Kind, Record, Status};
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::process::Stdio;
    use std::time::{Duration, Instant};

    let dir = Workspace::new();
    let socket = TcpListener::bind("127.0.0.1:0").unwrap();
    socket.set_nonblocking(true).unwrap();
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
    let accept = || -> TcpStream {
        let start = Instant::now();
        loop {
            match socket.accept() {
                Ok((s, _)) => return s,
                Err(e)
                    if e.kind() == std::io::ErrorKind::WouldBlock
                        && start.elapsed() < Duration::from_secs(10) =>
                {
                    std::thread::sleep(Duration::from_millis(5))
                }
                Err(e) => panic!("missing local request: {e}"),
            }
        }
    };
    let mut first = accept();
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
    let pending_request = accept();
    // An active capture must refuse concurrent recovery.
    let locked = dir.cli(&["recover", file], false);
    child.kill().unwrap();
    child.wait().unwrap();
    drop(pending_request);
    drop(socket);
    assert!(locked.contains("busy"));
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

#[cfg(unix)]
#[test]
fn reset_refuses_symlinks_and_leaves_the_target_untouched() {
    let dir = Workspace::new();
    dir.cli(&["init"], true);
    let path = dir.0.join("personal/preferences.json");
    let target = dir.0.join("untouched");
    fs::write(&target, "private").unwrap();
    fs::remove_file(&path).unwrap();
    std::os::unix::fs::symlink(&target, &path).unwrap();
    dir.cli(&["config", "--reset"], false);
    dir.cli(&["config", "--model", "perfect"], false);
    assert!(path.is_symlink());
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
