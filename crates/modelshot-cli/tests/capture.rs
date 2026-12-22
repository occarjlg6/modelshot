//! Asking a model: what is said before anything is sent, what is taken over
//! from the defaults or an earlier snapshot, and what is left after a stop.
mod common;

use common::Workspace;
use common::server::Server;
use modelshot_core::{
    bench::{Plan, Settings},
    study::{Kind, Model, Observation, Provider, Record, Response},
};
use modelshot_engine::{
    saved::{Profile, SavedModel},
    storage::Home,
};
use std::fs;
use std::path::PathBuf;

impl Workspace {
    fn home(&self) -> Home {
        let home = Home(self.0.join("personal"));
        home.init().unwrap();
        home
    }

    /// A complete snapshot of any model, as if it had been asked before.
    fn baseline(&self, model: Model) -> Record {
        let plan = Plan::new(Settings::default(), 7, 1).unwrap();
        let answers = plan.tasks.iter().map(|task| {
            let answer = Response::answer(task.reference.clone());
            Observation::new(task, 1, answer, None).unwrap()
        });
        let answers = answers.collect();
        let record = Record::new(model, plan, None, answers).unwrap();
        self.home().save(&record, None).unwrap();
        record
    }

    /// The exit code, standard output and standard error.
    fn all(&self, args: &[&str]) -> (Option<i32>, String, String) {
        let run = self.command(args).output().unwrap();
        let text = |bytes| String::from_utf8(bytes).unwrap();
        (run.status.code(), text(run.stdout), text(run.stderr))
    }

    fn pending(&self) -> Vec<PathBuf> {
        self.home().history(false).unwrap().pending
    }
}

fn local(id: &str, address: &str) -> Model {
    let mut model = Model::new(Provider::Compatible, id.into());
    model.endpoint = Some(address.into());
    model
}

/// Every text in `words` stands in `text`.
fn says(text: &str, words: &[&str]) {
    for word in words {
        assert!(text.contains(word), "{word:?} is missing in {text}");
    }
}

#[cfg(unix)]
mod stopping {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::process::{Child, Command, Stdio};
    use std::time::Duration;

    fn interrupt(child: &Child) {
        let id = child.id().to_string();
        let sent = Command::new("kill").args(["-INT", &id]).status().unwrap();
        assert!(sent.success());
    }

    #[test]
    fn a_first_ctrl_c_saves_the_answers_so_far() {
        let dir = Workspace::new();
        let (began, wait) = std::sync::mpsc::channel();
        let reply = r#"{"choices":[{"message":{"content":"x"},"finish_reason":"stop"}]}"#;
        let server = Server::start(move |count, _| {
            if count == 1 {
                began.send(()).unwrap();
                std::thread::sleep(Duration::from_millis(400));
            }
            (200, reply.into())
        });
        let child = dir
            .command(&["snapshot", "--provider", "compatible", "--model", "m"])
            .args(["--endpoint", &server.address, "--seed", "3"])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        wait.recv_timeout(Duration::from_secs(20)).unwrap();
        interrupt(&child);
        let output = child.wait_with_output().unwrap();
        let told = String::from_utf8(output.stderr).unwrap();
        assert_eq!(output.status.code(), Some(130), "{told}");
        assert_eq!(server.requests().len(), 2, "{told}");
        says(
            &told,
            &[
                "stopping after this request",
                "  2/12 Complete · 0:0",
                "stopped with 2 of 12 answers. The partial snapshot is in",
                "run the same command again",
            ],
        );
        assert!(!told.contains("  3/12"), "{told}");
        says(&String::from_utf8(output.stdout).unwrap(), &["Saved"]);
        says(&dir.cli(&["inspect", "latest"], true), &["Cancelled: 10"]);
        assert!(dir.pending().is_empty());
    }

    #[test]
    fn a_reader_that_leaves_stops_the_run_before_the_next_request() {
        let dir = Workspace::new();
        let (began, wait) = std::sync::mpsc::channel();
        let (go, gone) = std::sync::mpsc::channel();
        let reply = r#"{"choices":[{"message":{"content":"x"},"finish_reason":"stop"}]}"#;
        let server = Server::start(move |count, _| {
            if count == 1 {
                began.send(()).unwrap();
                gone.recv_timeout(Duration::from_secs(20)).unwrap();
            }
            (200, reply.into())
        });
        let mut child = dir
            .command(&["snapshot", "--provider", "compatible", "--model", "m"])
            .args(["--endpoint", &server.address, "--seed", "3"])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        wait.recv_timeout(Duration::from_secs(20)).unwrap();
        drop(child.stdout.take());
        go.send(()).unwrap();
        let output = child.wait_with_output().unwrap();
        let told = String::from_utf8(output.stderr).unwrap();
        assert_eq!(output.status.code(), Some(130), "{told}");
        assert_eq!(server.requests().len(), 2, "{told}");
        says(
            &told,
            &[
                "the reader of this output closed it",
                "stopped with 2 of 12 answers. The partial snapshot is in",
            ],
        );
        says(&dir.cli(&["inspect", "latest"], true), &["Cancelled: 10"]);
    }

    #[test]
    fn a_schedule_stops_while_it_waits_and_says_how_to_go_on() {
        let dir = Workspace::new();
        dir.cli(&["snapshot"], true);
        let mut child = dir
            .command(&["watch", "latest", "--every", "1h", "--runs", "3"])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
        let due = lines.find(|line| line.as_ref().unwrap().starts_with("Next run due"));
        says(&due.unwrap().unwrap(), &["completed 0 of 3"]);
        // The line comes right before the wait begins.
        std::thread::sleep(Duration::from_millis(100));
        interrupt(&child);
        let output = child.wait_with_output().unwrap();
        let told = String::from_utf8(output.stderr).unwrap();
        assert_eq!(output.status.code(), Some(130), "{told}");
        says(
            &told,
            &["stopped with 0 of 3 runs complete", "--every 1h --runs 3"],
        );
        assert!(!told.contains("stopping after this request"), "{told}");
    }
}

#[test]
fn a_saved_model_and_a_profile_fill_the_request_and_typed_options_go_first() {
    let dir = Workspace::new();
    let server = Server::saying("x");
    dir.home()
        .change_saved(|saved| {
            saved.keep_model(SavedModel {
                alias: Some("Lab".into()),
                endpoint: Some(server.address.clone()),
                ..SavedModel::new(Provider::Compatible, "small")
            });
            saved.keep_model(SavedModel::new(Provider::Anthropic, "cloudy"));
            saved.add_profile(Profile {
                name: "Long".into(),
                max_output_tokens: Some(900),
                temperature: Some(0.7),
                reasoning_effort: Some("high".into()),
                system_prompt: Some("Take your time.".into()),
                ..Profile::default()
            });
            Ok(())
        })
        .unwrap();
    let lab = [
        "snapshot",
        "--saved-model",
        "lab",
        "--settings-profile",
        "long",
    ];
    let typed = ["--temperature", "0.1", "--max-requests", "1"];
    let told = dir.cli(&[&lab[..], &typed].concat(), true);
    says(
        &told,
        &[
            "Profile \"Long\" sets output tokens, temperature, reasoning effort, system prompt.",
            "Limits lifted · output tokens 512 → 900.",
            "System prompt · 15 bytes before every question",
            &server.address,
        ],
    );
    let body = &server.requests()[0].body;
    says(
        body,
        &[
            r#""model":"small""#,
            r#""temperature":0.1"#,
            r#""max_tokens":900"#,
            r#""reasoning_effort":"high""#,
            "Take your time.",
        ],
    );
    let cloud = ["--saved-model", "cloudy", "--dry-run"];
    let told = dir.cli(&[&["snapshot"][..], &cloud, &lab[3..]].concat(), true);
    says(
        &told,
        &["Anthropic takes no reasoning effort, so it is left out."],
    );

    // A saved model is as explicit as a judge has to be.
    let judge = ["judge", "latest", "--task", "replay-001"];
    let refused = dir.cli(&[&judge[..], &["--saved-model", "lab"]].concat(), false);
    says(&refused, &["judge grades only written answers"]);
    let both = ["snapshot", "--saved-model", "lab", "--model", "other"];
    says(&dir.cli(&both, false), &["cannot be used with"]);
}

#[test]
fn another_provider_gets_the_limits_of_a_snapshot_but_not_its_system_prompt() {
    let dir = Workspace::new();
    let server = Server::saying("x");
    let mut old = Model::new(Provider::Openrouter, "vendor/one".into());
    old.system_prompt = Some("private words".into());
    old.temperature = Some(0.3);
    old.max_requests = Some(1);
    old.stop_at_usd = Some("0.5".parse().unwrap());
    dir.baseline(old);
    let recheck = |more: &[&str]| {
        let other = [
            "recheck",
            "latest",
            "--provider",
            "compatible",
            "--model",
            "m",
        ];
        let other = [&other[..], &["--endpoint", &server.address], more].concat();
        // The baseline stays the latest one.
        let args = [&other[..], &["--out", "again.modelshot"]].concat();
        let told = dir.cli(&args, true);
        fs::remove_file(dir.0.join("again.modelshot")).unwrap();
        (told, server.requests().pop().unwrap().body)
    };
    let (told, body) = recheck(&[]);
    says(
        &told,
        &[
            "Repeats openrouter / \"vendor/one\"",
            "replay 100.0% (6/6 graded)",
            "without its system prompt. The result will compare two models.",
            "Not taken over from OpenRouter · system prompt · spending stop. Use --keep-system-prompt",
            "Taken over from the snapshot · max requests 1. Remove with --unset max-requests.",
        ],
    );
    assert!(!body.contains("private words"), "{body}");
    says(&body, &[r#""temperature":0.3"#]);
    let (told, body) = recheck(&["--keep-system-prompt", "--unset", "temperature"]);
    says(&body, &["private words"]);
    assert!(!body.contains("temperature"), "{body}");
    says(&told, &["Not taken over from OpenRouter · spending stop."]);

    let same = ["recheck", "latest", "--dry-run"];
    let told = dir.cli(&same, true);
    says(
        &told,
        &[
            "The same model as the baseline.",
            "stop after USD 0.5",
            "13 bytes",
        ],
    );
    let told = dir.cli(&[&same[..], &["--show-questions"]].concat(), true);
    says(
        &told,
        &["System prompt · before every question\n  private words\n\nreplay-001"],
    );
    let bare = [
        "--unset",
        "system",
        "--unset",
        "stop-at",
        "--unset",
        "max-requests",
    ];
    let told = dir.cli(&[&same[..], &bare].concat(), true);
    says(
        &told,
        &["The same model as the baseline, without its system prompt."],
    );
    assert!(
        !told.contains("Taken over") && !told.contains("USD 0.5"),
        "{told}"
    );
    let empty = dir.cli(&[&same[..], &["--system", " "]].concat(), true);
    says(&empty, &["without its system prompt"]);
}

#[test]
fn a_custom_address_of_a_snapshot_is_named_and_not_contacted_by_itself() {
    let dir = Workspace::new();
    dir.baseline(local("m", "http://127.0.0.1:4567"));
    let same = ["recheck", "latest", "--dry-run"];
    let refused = dir.cli(&same, false);
    says(
        &refused,
        &["Add --endpoint http://127.0.0.1:4567 to ask there again"],
    );
    let typed = ["--endpoint", "http://127.0.0.1:4567"];
    let told = dir.cli(&[&same[..], &typed].concat(), true);
    says(
        &told,
        &["a server on this computer, http://127.0.0.1:4567."],
    );
    let told = dir.cli(&[&same[..], &["--endpoint", "usual"]].concat(), true);
    says(
        &told,
        &["a server on this computer, http://127.0.0.1:8080."],
    );
}

#[test]
fn a_new_snapshot_uses_every_saved_default() {
    let dir = Workspace::new();
    let server = Server::saying("x");
    let model = ["--provider", "compatible", "--model", "m"];
    let extras = ["--code", "true", "--writing", "true"];
    let address = ["--endpoint", &server.address];
    dir.cli(&[&["config"][..], &model, &extras, &address].concat(), true);
    let told = dir.cli(&["snapshot", "--max-requests", "1"], true);
    assert_eq!(server.requests().len(), 1);
    says(
        &told,
        &[
            "Quick with Rust programs and open questions · 16 questions",
            "No grade for 2 Rust programs, because --execute-code is missing",
        ],
    );
    let told = dir.cli(&["snapshot", "--no-code", "--dry-run"], true);
    says(&told, &["Quick with open questions · 14 questions"]);
    // An address belongs to its provider, and extras to the built-in sizes.
    let other = [
        "snapshot",
        "--provider",
        "ollama",
        "--model",
        "m",
        "--dry-run",
    ];
    let told = dir.cli(&[&other[..], &["--pack", "example"]].concat(), true);
    says(
        &told,
        &["http://127.0.0.1:11434.", " · fixed · 30 questions"],
    );
    let sheet = ["prepare", "--out", "a.json", "--no-writing"];
    says(
        &dir.cli(&sheet, true),
        &["Quick with Rust programs · 14 questions"],
    );
}

#[test]
fn a_dry_run_shows_the_very_questions_and_what_is_still_missing() {
    let dir = Workspace::new();
    let server = Server::saying("x");
    let hosted = [
        "snapshot",
        "--provider",
        "anthropic",
        "--model",
        "m",
        "--dry-run",
    ];
    let told = dir.cli(&hosted, true);
    says(
        &told,
        &[
            "Goes to Anthropic, a cloud service that may charge your account.",
            "Key · none yet. Save one with modelshot key save anthropic, or set ANTHROPIC_API_KEY",
            "nothing was sent or saved. A real run needs --allow-remote too.",
        ],
    );
    let (_, seed) = told.split_once("Add --seed ").unwrap();
    let seed = seed.split(' ').next().unwrap();
    let local = ["snapshot", "--provider", "compatible", "--model", "m"];
    let local = [&local[..], &["--endpoint", &server.address, "--seed", seed]].concat();
    let list = ["--dry-run", "--show-questions"];
    let shown = dir.cli(&[&local[..], &list].concat(), true);
    assert!(server.requests().is_empty());
    assert!(!shown.contains("Add --seed"), "{shown}");
    dir.cli(&local, true);
    let asked = server.requests();
    assert_eq!(asked.len(), 12);
    for request in asked {
        let body: serde_json::Value = serde_json::from_str(&request.body).unwrap();
        let prompt = body["messages"][0]["content"].as_str().unwrap();
        for line in prompt.lines() {
            assert!(shown.contains(line.trim_end()), "{line:?} in {shown}");
        }
    }
    let own = ["snapshot", "--provider", "openai", "--model", "m"];
    let told = dir.cli(&[&own[..], &["--dry-run", "--allow-remote"]].concat(), true);
    says(&told, &["Key · OPENAI_API_KEY from the environment"]);
    assert!(
        !told.contains("--allow-remote") && !told.contains("canary"),
        "{told}"
    );
    // Both gaps at once, and nothing is asked twice.
    let refused = dir.cli(&hosted[..5], false);
    says(&refused, &["explicit --allow-remote", "no key yet either"]);
}

#[test]
fn a_key_in_the_place_of_a_model_is_refused_and_not_repeated() {
    let dir = Workspace::new();
    dir.cli(&["prepare", "--out", "a.json"], true);
    let key = "sk-ant-synthetic-canary";
    for args in [
        ["snapshot", "--provider=anthropic", "--model"],
        ["import", "a.json", "--model"],
        ["snapshot", "--dry-run", "--saved-model"],
        ["import", "a.json", "--saved-model"],
    ] {
        let (code, out, told) = dir.all(&[&args[..], &[key]].concat());
        assert_eq!(code, Some(1));
        says(&told, &["looks like an API key"]);
        assert!(!format!("{out}{told}").contains("canary"), "{told}");
    }
}

#[test]
fn a_schedule_is_checked_and_added_up_before_it_waits() {
    let dir = Workspace::new();
    let mut hosted = Model::new(Provider::Openrouter, "vendor/one".into());
    hosted.stop_at_usd = Some("2".parse().unwrap());
    dir.baseline(hosted);
    let watch = ["watch", "latest", "--every", "6h", "--runs", "7"];
    let told = dir.cli(
        &[&watch[..], &["--dry-run", "--show-questions"]].concat(),
        true,
    );
    says(
        &told,
        &[
            "7 runs, one every 6h · first ",
            "All runs · at most 84 requests · 43008 output tokens · stops after USD 2 reported by all runs together",
            "replay-006",
            "Fresh questions are generated when a run starts",
            "Key · none yet.",
        ],
    );
    assert!(!told.contains("fresh-001"), "{told}");
    says(&dir.cli(&watch, false), &["explicit --allow-remote"]);
    let allowed = [&watch[..], &["--allow-remote"]].concat();
    says(
        &dir.cli(&allowed, false),
        &["there is no key for OpenRouter"],
    );
    let mock = [&watch[..], &["--model", "mock:perfect"]].concat();
    says(&dir.cli(&mock, false), &["a simulation cannot repeat"]);

    dir.cli(&["snapshot"], true);
    let real = [&watch[..], &["--provider", "ollama", "--model", "m"]].concat();
    says(
        &dir.cli(&real, false),
        &["modelshot snapshot --provider ollama --model \"m\""],
    );
}

#[test]
fn a_schedule_compares_each_run_and_fails_when_it_ends_early() {
    let dir = Workspace::new();
    dir.cli(&["snapshot"], true);
    let once = [
        "watch",
        "latest",
        "--every",
        "1h",
        "--runs",
        "1",
        "--start-now",
    ];
    let told = dir.cli(&[&once[..], &["--model", "mock:regressed"]].concat(), true);
    says(
        &told,
        &[
            "Run 1 of 1 · fresh seed ",
            "Compared with the baseline · replay 100.0% → 66.7% · fresh 100.0% → 66.7% · 2 questions got worse, 0 better",
            "Run limit reached. 1 run complete and saved.",
        ],
    );
    let (_, command) = told.split_once("modelshot compare ").unwrap();
    let names: Vec<_> = command.lines().next().unwrap().split(' ').collect();
    dir.cli(&[&["compare"][..], &names].concat(), true);

    let server = Server::start(|_, _| (500, "{}".into()));
    dir.baseline(local("m", &server.address));
    let every = [
        "watch",
        "latest",
        "--every",
        "1h",
        "--runs",
        "2",
        "--start-now",
    ];
    let (code, out, told) = dir.all(&[&every[..], &["--endpoint", &server.address]].concat());
    assert_eq!(code, Some(1), "{out}");
    says(
        &told,
        &["the schedule ended after 0 of 2 runs. No answer could be graded."],
    );
}

#[test]
fn a_run_that_cannot_be_saved_leads_to_its_answers() {
    let dir = Workspace::new();
    let taken = dir.0.join("a.modelshot");
    let reply = r#"{"choices":[{"message":{"content":"x"},"finish_reason":"stop"}]}"#;
    let server = Server::start(move |_, _| {
        fs::write(&taken, "somebody else was faster").unwrap();
        (200, reply.into())
    });
    let run = ["snapshot", "--provider", "compatible", "--model", "m"];
    let run = [
        &run[..],
        &["--endpoint", &server.address, "--out", "a.modelshot"],
    ]
    .concat();
    says(
        &dir.cli(&run, false),
        &[
            "already exists",
            "the answers that arrived are kept",
            "modelshot recover \"a.modelshot.pending\"",
        ],
    );
    assert_eq!(
        fs::read_to_string(dir.0.join("a.modelshot")).unwrap(),
        "somebody else was faster"
    );

    // The same file as an interrupted run of the history.
    says(&dir.cli(&["recover"], true), &["No interrupted runs"]);
    let own = dir.home().snapshots().join("capture-1.pending");
    fs::copy(dir.0.join("a.modelshot.pending"), &own).unwrap();
    let list = dir.cli(&["recover"], true);
    says(
        &list,
        &[
            "1 interrupted run without a snapshot",
            "compatible / \"m\"",
            "12 of 12 answers",
            "modelshot recover ",
            "capture-1.pending",
        ],
    );
    let file = "personal/snapshots/capture-1.pending";
    dir.cli(&["recover", file, "--keep"], true);
    assert_eq!(dir.pending(), std::slice::from_ref(&own));
    says(&dir.cli(&["recover", file], true), &["Recovered offline"]);
    assert!(dir.pending().is_empty() && !own.exists());
    let history = dir.home().history(false).unwrap();
    assert_eq!(history.entries.len(), 1);
    let record = Record::load(&history.entries[0].path).unwrap();
    assert_eq!(record.run().kind, Kind::Recovery);
    // A file from elsewhere stays where it is.
    dir.cli(&["recover", "a.modelshot.pending"], true);
    assert!(dir.0.join("a.modelshot.pending").exists());
}

#[test]
fn an_imported_sheet_is_compared_with_the_snapshot_it_repeats() {
    let dir = Workspace::new();
    let old = dir.baseline(Model::new(Provider::Anthropic, "m".into()));
    dir.cli(
        &["prepare", "--baseline", "latest", "--out", "a.json"],
        true,
    );
    let import = ["import", "a.json", "--model", "m"];
    let told = dir.cli(&import, true);
    says(
        &told,
        &[
            "The sheet has 0 of 12 answers.",
            "Comparison · anthropic / \"m\" → manual / \"m\"",
        ],
    );
    for entry in dir.home().history(false).unwrap().entries {
        fs::remove_file(entry.path).unwrap();
    }
    let told = dir.cli(&import, true);
    let command = format!("{}, which is not in your history", &old.id()[..12]);
    says(&told, &[&command, "modelshot compare FILE"]);
}
