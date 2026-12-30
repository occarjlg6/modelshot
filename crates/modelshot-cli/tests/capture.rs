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
    storage::{Document, Home},
};
use std::fs;
use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::process::Command;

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

    /// A snapshot with written answers that wait for a grade.
    fn essays(&self) {
        let server = Server::saying("An essay.");
        let run = ["snapshot", "--writing", "--provider", "compatible"];
        let run = [&run[..], &["--model", "m", "--endpoint", &server.address]].concat();
        self.cli(&run, true);
    }

    /// The last snapshot of the history.
    fn newest(&self) -> Record {
        let history = self.home().history(false).unwrap();
        Record::load(&history.entries.last().unwrap().path).unwrap()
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

/// The reply of a judge that approves all three criteria of a question.
fn verdict() -> String {
    let mark = serde_json::json!({"pass": true, "evidence": "it does"});
    let marks = serde_json::json!({"marks": [mark, mark, mark]});
    let choice =
        serde_json::json!({"message": {"content": marks.to_string()}, "finish_reason": "stop"});
    serde_json::json!({"model": "j", "choices": [choice]}).to_string()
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
    use std::process::{Child, Stdio};
    use std::time::{Duration, Instant};

    const REPLY: &str = r#"{"choices":[{"message":{"content":"x"},"finish_reason":"stop"}]}"#;

    fn signal(child: &Child, name: &str) {
        let id = child.id().to_string();
        let sent = Command::new("kill").args([name, &id]).status().unwrap();
        assert!(sent.success());
    }

    fn interrupt(child: &Child) {
        signal(child, "-INT");
    }

    #[test]
    fn a_first_ctrl_c_saves_the_answers_so_far() {
        let dir = Workspace::new();
        let (began, wait) = std::sync::mpsc::channel();
        let server = Server::start(move |count, _| {
            if count == 1 {
                began.send(()).unwrap();
                std::thread::sleep(Duration::from_millis(400));
            }
            (200, REPLY.into())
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
    fn ctrl_c_ends_the_wait_for_a_provider_that_limits_requests() {
        let dir = Workspace::new();
        dir.essays();
        let to = ["--provider", "compatible", "--model", "m", "--endpoint"];
        for (run, answered, last) in [
            (
                &["judge", "latest", "--task", "replay-007"][..],
                0,
                "the judge gave no verdict",
            ),
            (&["snapshot"], 2, "stopped with 2 of 12 answers."),
        ] {
            let server = Server::start(move |count, _| match count {
                n if n < answered => (200, REPLY.into()),
                _ => super::limited(60),
            });
            let mut child = dir
                .command(&[run, &to, &[&server.address]].concat())
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap();
            let lines = BufReader::new(child.stderr.take().unwrap()).lines();
            let mut lines = lines.map(Result::unwrap);
            let mut told = String::new();
            while !told.ends_with("limits requests. Resuming in 60 s.\n") {
                let line = lines.next().unwrap_or_else(|| panic!("{told}"));
                told += &(line + "\n");
            }
            let start = Instant::now();
            interrupt(&child);
            // Nothing is under way that could still cost money.
            let rest = Vec::from_iter(lines).join("\n");
            assert!(!rest.contains("stopping after this request"), "{rest}");
            says(&rest, &[last]);
            assert_eq!(child.wait().unwrap().code(), Some(130));
            assert!(start.elapsed() < Duration::from_secs(20));
            assert_eq!(server.requests().len(), answered + 1);
        }
    }

    #[test]
    fn a_second_ctrl_c_says_which_command_saves_the_answers_so_far() {
        let dir = Workspace::new();
        let (began, wait) = std::sync::mpsc::channel();
        let server = Server::start(move |count, _| {
            if count == 1 {
                began.send(()).unwrap();
                std::thread::sleep(Duration::from_secs(5));
            }
            // An answer that was cut off was paid for like any other.
            (200, REPLY.replace("stop", "length"))
        });
        let run = ["snapshot", "--provider", "compatible", "--model", "m"];
        let to = ["--endpoint", &server.address, "--out", "a.modelshot"];
        let run = [&run[..], &to].concat();
        let mut child = dir
            .command(&run)
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        wait.recv_timeout(Duration::from_secs(20)).unwrap();
        let mut told = BufReader::new(child.stderr.take().unwrap()).lines();
        let mut line = || told.next().unwrap().unwrap();
        says(&line(), &["0/12 Waiting for the first answer."]);
        says(&line(), &["1/12 Truncated"]);
        interrupt(&child);
        says(&line(), &["Press Ctrl+C again to quit now."]);
        interrupt(&child);
        says(
            &line(),
            &[
                "The answers so far are kept. To save them, run modelshot recover a.modelshot.pending",
            ],
        );
        assert_eq!(child.wait().unwrap().code(), Some(130));

        // The name is taken, which is said before anything else.
        let (code, out, told) = dir.all(&run);
        assert_eq!((code, out.as_str()), (Some(1), ""));
        says(
            &told,
            &["this name is taken by", "recover a.modelshot.pending and"],
        );
        // The name that was given to --out leads to the file.
        let recover = |out| dir.cli(&["recover", "a.modelshot", "--out", out], true);
        let free = "\"a.modelshot.pending\" is unchanged, and you can delete it now.";
        let taken = "no run can use the name \"a.modelshot\".";
        says(&recover("b.modelshot"), &[free, taken]);
        // Without the file, the snapshot would still have the name.
        let told = recover("a.modelshot");
        says(&told, &[free]);
        assert!(!told.contains(taken), "{told}");
    }

    #[test]
    fn a_second_ctrl_c_says_when_nothing_is_kept() {
        let dir = Workspace::new();
        dir.essays();
        let to = ["--provider", "compatible", "--model", "m"];
        let to = [&to[..], &["--out", "a.modelshot", "--endpoint"]].concat();
        for (run, last) in [
            (
                &["snapshot"][..],
                "ended at once. No answer had arrived, so you can delete \"a.modelshot.pending\". The last request can still have cost money.",
            ),
            (
                &["judge", "latest", "--task", "replay-007"],
                "ended at once. Nothing was saved. The request to the judge can still have cost money.",
            ),
        ] {
            let (began, wait) = std::sync::mpsc::channel();
            let server = Server::start(move |_, _| {
                began.send(()).unwrap();
                std::thread::sleep(Duration::from_secs(5));
                (200, REPLY.into())
            });
            let mut child = dir
                .command(&[run, &to, &[&server.address]].concat())
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap();
            wait.recv_timeout(Duration::from_secs(20)).unwrap();
            let lines = BufReader::new(child.stderr.take().unwrap()).lines();
            let mut lines = lines.map(Result::unwrap);
            interrupt(&child);
            assert!(lines.any(|line| line.contains("Press Ctrl+C again")));
            interrupt(&child);
            says(&lines.last().unwrap(), &[last]);
            assert_eq!(child.wait().unwrap().code(), Some(130));
            assert!(!dir.0.join("a.modelshot").exists());
            // It would keep the name from the next command.
            let _ = fs::remove_file(dir.0.join("a.modelshot.pending"));
        }
    }

    #[test]
    fn answers_outlive_the_folder_they_were_meant_for() {
        let dir = Workspace::new();
        fs::create_dir(dir.0.join("d")).unwrap();
        let folder = dir.0.join("d");
        let server = Server::start(move |_, _| {
            let _ = fs::remove_dir_all(&folder);
            (200, REPLY.into())
        });
        let run = ["snapshot", "--provider", "compatible", "--model", "m"];
        let to = ["--endpoint", &server.address, "--out", "d/a.modelshot"];
        let told = dir.cli(&[&run[..], &to].concat(), false);
        says(
            &told,
            &[
                "so it is in your history, at \"",
                "Cannot save a file in the folder \"d\". No such file",
            ],
        );
        let entries = dir.home().history(false).unwrap().entries;
        assert_eq!(entries.len(), 1);
        assert!(!entries[0].partial());
    }

    /// `nohup` ignores one signal, and a script does so for a job in the
    /// background.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_signal_that_is_switched_off_leaves_the_others_on() {
        let usual = ["Ctrl+C stops and saves.", "Press Ctrl+C again to quit"];
        let killed = ["Ctrl+C is switched off here.", "Use kill again to quit"];
        for (off, sent, told) in [
            ("HUP", "-INT", usual),
            ("HUP", "-TERM", usual),
            ("INT", "-TERM", killed),
        ] {
            let dir = Workspace::new();
            let (began, wait) = std::sync::mpsc::channel();
            let server = Server::start(move |_, _| {
                began.send(()).unwrap();
                std::thread::sleep(Duration::from_millis(400));
                (200, REPLY.into())
            });
            let run = ["snapshot", "--provider", "compatible", "--model", "m"];
            let run = [&run[..], &["--endpoint", &server.address]].concat();
            let ignore = format!("trap '' {off}; exec \"$0\" \"$@\"");
            let child = common::by_shell(&ignore, &dir.command(&run))
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap();
            wait.recv_timeout(Duration::from_secs(20)).unwrap();
            signal(&child, sent);
            let output = child.wait_with_output().unwrap();
            let text = String::from_utf8(output.stderr).unwrap();
            assert_eq!(output.status.code(), Some(130), "{off} {sent}: {text}");
            says(&text, &told);
            says(&text, &["stopped with 1 of 12 answers"]);
            assert!(dir.pending().is_empty(), "{off} {sent}: {text}");
        }
        let dir = Workspace::new();
        dir.cli(&["snapshot"], true);
        let watch = dir.command(&["watch", "latest", "--every", "1h", "--dry-run"]);
        let mut watch = common::by_shell("trap '' INT; exec \"$0\" \"$@\"", &watch);
        let told = String::from_utf8(watch.output().unwrap().stdout).unwrap();
        says(
            &told,
            &["a snapshot every 1h. Ctrl+C is switched off here."],
        );
    }

    #[test]
    fn a_first_ctrl_c_waits_for_the_verdict_of_a_judge() {
        let dir = Workspace::new();
        dir.essays();
        let (began, wait) = std::sync::mpsc::channel();
        let judge = Server::start(move |_, _| {
            began.send(()).unwrap();
            std::thread::sleep(Duration::from_millis(400));
            (200, verdict())
        });
        let child = dir
            .command(&["judge", "latest", "--task", "replay-007"])
            .args(["--provider", "compatible", "--model", "j"])
            .args(["--endpoint", &judge.address])
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        wait.recv_timeout(Duration::from_secs(20)).unwrap();
        interrupt(&child);
        let output = child.wait_with_output().unwrap();
        let told = String::from_utf8(output.stderr).unwrap();
        assert!(output.status.success(), "{told}");
        says(
            &told,
            &["Waiting for the judge.", "stopping after this request"],
        );
        let entries = dir.home().history(false).unwrap().entries;
        assert_eq!(entries.len(), 2);
        says(
            &dir.cli(&["inspect", "latest"], true),
            &["PARTIAL 13/14 graded"],
        );
    }

    #[test]
    fn a_reader_that_leaves_stops_the_run_before_the_next_request() {
        let dir = Workspace::new();
        let (began, wait) = std::sync::mpsc::channel();
        let (go, gone) = std::sync::mpsc::channel();
        let server = Server::start(move |count, _| {
            if count == 1 {
                began.send(()).unwrap();
                gone.recv_timeout(Duration::from_secs(20)).unwrap();
            } else if count > 1 {
                // A program that another test starts right now holds a copy of
                // the output for an instant, so the end can come a bit late.
                std::thread::sleep(Duration::from_millis(100));
            }
            (200, REPLY.into())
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
        let sent = server.requests().len();
        assert!((2..12).contains(&sent), "{sent}: {told}");
        let stopped = format!("stopped with {sent} of 12 answers. The partial snapshot is in");
        says(&told, &["the reader of this output closed it", &stopped]);
        let cancelled = format!("Cancelled: {}", 12 - sent);
        says(&dir.cli(&["inspect", "latest"], true), &[&cancelled]);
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

    #[test]
    fn a_schedule_that_has_no_place_any_more_says_how_to_go_on() {
        let dir = Workspace::new();
        let server = Server::saying("x");
        let id = dir.baseline(local("m", &server.address)).id()[..8].to_owned();
        let run = ["watch", "latest", "--every", "3s", "--runs", "2"];
        let mut child = dir
            .command(&[&run[..], &["--endpoint", &server.address]].concat())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
        assert!(lines.any(|line| line.unwrap().starts_with("Next run due")));
        no_folder(&dir.0.join("personal/snapshots"));
        let output = child.wait_with_output().unwrap();
        let told = String::from_utf8(output.stderr).unwrap();
        assert_eq!(output.status.code(), Some(1), "{told}");
        let go_on = format!(
            "Nothing was sent for the next run. To go on, run modelshot watch {id} --every 3s --runs 2 with the other options you gave."
        );
        says(&told, &["the schedule ended after 0 of 2 runs. ", &go_on]);
        assert!(server.requests().is_empty());
    }
}

/// Take a folder away, and leave something in its place so that nobody makes
/// it again.
fn no_folder(folder: &Path) {
    let _ = fs::remove_dir_all(folder);
    let _ = fs::write(folder, "not a folder");
}

/// The same command, for which no file can be larger than this many blocks of
/// 512 bytes. That stands for a full disk.
#[cfg(target_os = "linux")]
fn small_files(run: &Command, blocks: u64) -> Command {
    let limit = format!("trap '' XFSZ; ulimit -f {blocks}; exec \"$0\" \"$@\"");
    common::by_shell(&limit, run)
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
                max_output_tokens: Some(9000),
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
        "--saved-profile",
        "long",
    ];
    let typed = ["--temperature", "0.1", "--max-requests", "1"];
    let told = dir.cli(&[&lab[..], &typed].concat(), true);
    says(
        &told,
        &[
            "Profile \"Long\" sets output tokens, temperature, reasoning effort, system prompt.",
            "Limits lifted · output tokens 4096 → 9000.",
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
            r#""max_tokens":9000"#,
            r#""reasoning_effort":"high""#,
            "Take your time.",
        ],
    );
    let cloud = ["--saved-model", "cloudy", "--dry-run"];
    let told = dir.cli(&[&["snapshot"][..], &cloud, &lab[3..]].concat(), true);
    says(
        &told,
        &["Anthropic does not take the reasoning effort of this profile, so it is left out."],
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
            "The same model as the snapshot it repeats.",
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
        &["The same model as the snapshot it repeats, without its system prompt."],
    );
    assert!(
        !told.contains("Taken over") && !told.contains("USD 0.5"),
        "{told}"
    );
    let empty = dir.cli(&[&same[..], &["--system", " "]].concat(), true);
    says(&empty, &["without its system prompt"]);
}

#[test]
fn a_setting_taken_away_wins_over_the_snapshot_and_a_profile() {
    let dir = Workspace::new();
    dir.home()
        .change_saved(|saved| {
            saved.add_profile(Profile {
                name: "Mine".into(),
                temperature: Some(0.7),
                max_requests: Some(5),
                reasoning_effort: Some("high".into()),
                system_prompt: Some("Take your time.".into()),
                ..Profile::default()
            });
            Ok(())
        })
        .unwrap();
    let mut old = local("m", "http://127.0.0.1:8080");
    old.max_requests = Some(5);
    dir.baseline(old);
    let recheck = ["recheck", "latest", "--dry-run", "--endpoint", "usual"];
    let with = [&recheck[..], &["--saved-profile", "mine"]].concat();
    let told = dir.cli(&with, true);
    says(&told, &["temperature 0.7", "System prompt · 15 bytes"]);
    // The profile sets this limit as well, so it does not come from the snapshot.
    assert!(!told.contains("Taken over"), "{told}");
    let bare = ["--unset", "system", "--unset", "temperature"];
    let bare = [&bare[..], &["--unset", "max-requests"]].concat();
    let told = dir.cli(&[&with[..], &bare].concat(), true);
    says(
        &told,
        &[
            "Profile \"Mine\" sets reasoning effort.",
            "up to 12 inference requests",
            "left to the provider: temperature",
        ],
    );
    assert!(!told.contains("System prompt ·"), "{told}");

    for (one, other, words) in [
        (
            &["--unset", "temperature"][..],
            &["--temperature", "1"][..],
            "--unset temperature and --temperature contradict each other. Leave one of them out",
        ),
        (
            &["--unset", "system"],
            &["--system-file", "a.txt"],
            "--unset system and --system-file contradict",
        ),
        (
            &["--unset", "system"],
            &["--keep-system-prompt"],
            "--unset system and --keep-system-prompt contradict",
        ),
        (
            &["--key-from", "ask"],
            &[],
            "compatible takes no key. Leave it out",
        ),
    ] {
        says(&dir.cli(&[&recheck, one, other].concat(), false), &[words]);
    }
}

#[test]
fn a_key_in_a_system_prompt_is_refused_before_anything_is_sent() {
    let dir = Workspace::new();
    let server = Server::saying("x");
    let secret = "ANTHROPIC_API_KEY=sk-ant-synthetic-canary-0123";
    fs::write(dir.0.join("env"), secret).unwrap();
    let to = ["--provider", "compatible", "--model", "m"];
    let to = [&to[..], &["--endpoint", &server.address]].concat();
    for prompt in [["--system", secret], ["--system-file", "env"]] {
        let told = dir.cli(&[&["snapshot"], &to[..], &prompt].concat(), false);
        says(&told, &[prompt[0], "holds what looks like an API key"]);
        // Only what was typed is in the list of the shell.
        assert_eq!(told.contains("Your terminal"), prompt[0] == "--system");
        assert!(!told.contains("canary"), "{told}");
    }
    assert!(server.requests().is_empty());
    assert!(dir.pending().is_empty());

    // A path is written once and for every system in the same way.
    let missing = ["snapshot", "--system-file", "back\\slash", "--dry-run"];
    says(
        &dir.cli(&missing, false),
        &["--system-file \"back\\slash\"."],
    );

    // The provider of a snapshot has its prompt already. Another one does not.
    let mut old = Model::new(Provider::Openrouter, "vendor/one".into());
    old.system_prompt = Some(secret.into());
    dir.baseline(old);
    let recheck = ["recheck", "latest", "--dry-run"];
    let told = dir.cli(&recheck, true);
    says(&told, &["System prompt · 46 bytes before every question"]);
    let other = [&recheck[..], &to, &["--keep-system-prompt"]].concat();
    let told = dir.cli(&other, false);
    says(
        &told,
        &["never sent to another one. Leave out --keep-system-prompt"],
    );
}

#[test]
fn a_key_in_a_verdict_is_refused_before_it_is_saved() {
    let dir = Workspace::new();
    dir.essays();
    let before = dir.newest().id().to_owned();
    let review = ["review", "latest", "--task", "replay-007"];
    for evidence in ["Clear.", "Pasted sk-ant-synthetic-canary-0123 by mistake."] {
        let mark = serde_json::json!({"pass": true, "evidence": evidence});
        let marks = serde_json::json!({"marks": [mark, mark, mark]});
        fs::write(dir.0.join("verdict.json"), marks.to_string()).unwrap();
        let from = ["--reviewer", "Ana", "--verdict", "verdict.json"];
        let clean = !evidence.contains("canary");
        let told = dir.cli(&[&review[..], &from].concat(), clean);
        assert!(!told.contains("canary"), "{told}");
        if clean {
            assert_ne!(dir.newest().id(), before);
            continue;
        }
        says(&told, &["the verdict holds what looks like an API key"]);
        assert_eq!(dir.home().history(false).unwrap().entries.len(), 2);
    }
}

#[test]
fn a_judge_with_settings_that_its_provider_refuses_is_stopped_before_the_request() {
    let dir = Workspace::new();
    dir.essays();
    let judge = ["judge", "latest", "--task", "replay-007"];
    for (model, why) in [
        (
            &["anthropic", "--model", "m", "--temperature", "1.5"][..],
            "Anthropic accepts a temperature between 0 and 1",
        ),
        (
            &["gemini", "--model", "models/m"],
            "Write it without \"models/\" in front",
        ),
    ] {
        for more in ["--dry-run", "--allow-remote"] {
            let to = [&["--provider"], model, &[more]].concat();
            let told = dir.cli(&[&judge[..], &to].concat(), false);
            says(&told, &[why]);
        }
    }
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

    // Another provider is asked where the defaults say, as a new snapshot is.
    let whom = ["--provider", "compatible", "--model", "m"];
    dir.cli(&[&["config"], &whom[..], &typed].concat(), true);
    dir.baseline(Model::new(Provider::Anthropic, "m".into()));
    for run in [&["snapshot", "--dry-run"][..], &same] {
        let told = dir.cli(&[run, &whom].concat(), true);
        says(&told, &["on this computer, http://127.0.0.1:4567."]);
    }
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
    // Fifteen questions were never asked, so they count as no response.
    let shown = dir.cli(&["inspect", "latest"], true);
    says(&shown, &[" · responses 1 · retries 0 · "]);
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
            " input tokens (an estimate) and at most 49,152 output tokens.",
            "Anthropic bills input and output tokens. For a rough cost, multiply both numbers by the prices on its page",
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
    assert!(!shown.contains("the prices on its page"), "{shown}");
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
        "snapshot --provider=anthropic --model",
        "import a.json --model",
        "snapshot --dry-run --saved-model",
        "import a.json --saved-model",
        "snapshot --provider=ollama --model=m --endpoint",
        "snapshot --saved-profile",
        "saved model add openai",
        "saved model add ollama m --name",
        "saved model add compatible m --endpoint",
        "saved profile add",
        "saved profile add p --system",
        "saved profile add p --reasoning-effort",
        "models --provider=ollama --search",
        "config --endpoint",
        "history --model",
        "history --search",
        "benchmark list --search",
        "benchmark new --example --name",
        "benchmark edit example --name",
        "marketplace list --search",
        "marketplace list --language",
        "marketplace list --topic",
        "review latest --task=a --mark=pass:b --reviewer",
    ] {
        let args: Vec<_> = args.split(' ').chain([key]).collect();
        let (code, out, told) = dir.all(&args);
        assert_eq!(code, Some(1), "{args:?}: {out}");
        says(&told, &["looks like an API key", "replace this key"]);
        assert!(!format!("{out}{told}").contains("canary"), "{told}");
    }
}

#[test]
fn the_short_name_of_a_saved_model_is_no_id() {
    let dir = Workspace::new();
    dir.essays();
    let add = ["saved", "model", "add", "compatible", "my-model"];
    dir.cli(&[&add[..], &["--name", "Tiny"]].concat(), true);
    let server = Server::saying("x");
    let to = ["--provider", "compatible", "--model", "tiny"];
    let to = [&to[..], &["--endpoint", &server.address]].concat();
    for run in [
        &["snapshot"][..],
        &["recheck", "latest"],
        &["watch", "latest", "--every", "1h", "--start-now"],
        &["judge", "latest", "--task", "replay-007"],
    ] {
        let told = dir.cli(&[run, &to].concat(), false);
        let why = "\"tiny\" is the short name of a model you saved";
        let exact = "save it first with modelshot saved model add compatible tiny";
        says(&told, &[why, "Use --saved-model Tiny instead of", exact]);
    }
    // That advice leads to a model that can be asked by the name it prints.
    let other = Workspace::new();
    other.cli(&[&add[..4], &["b", "--name", "Tiny"]].concat(), true);
    let told = other.cli(&[&add[..4], &["tiny"]].concat(), true);
    let exact = ["snapshot", "--saved-model", "compatible:tiny"];
    says(&told, &[&format!("modelshot {}", exact.join(" "))]);
    let plan = other.cli(&[&exact[..], &["--dry-run"]].concat(), true);
    says(&plan, &["tiny"]);
    // Another provider can have a model with that ID.
    for run in [&["snapshot", "--dry-run"][..], &["config"]] {
        let ollama = ["--provider", "ollama", "--model", "tiny"];
        dir.cli(&[run, &ollama].concat(), true);
        says(&dir.cli(&[run, &to].concat(), false), &["short name"]);
    }
    assert!(server.requests().is_empty());
    // It is the ID of the model of this snapshot.
    dir.baseline(local("tiny", &server.address));
    dir.cli(
        &[&["recheck", "latest", "--dry-run"], &to[..]].concat(),
        true,
    );
    // The scripted answers keep their names.
    dir.cli(&[&add[..4], &["b", "--name", "perfect"]].concat(), true);
    dir.cli(&["snapshot", "--model", "mock:perfect"], true);
}

#[test]
fn a_name_for_another_kind_of_file_is_refused_before_anything_else() {
    let dir = Workspace::new();
    for (command, good) in [
        ("prepare --out a.csv", "a.json"),
        ("snapshot --out a.CSV", "a.modelshot"),
        ("recheck none --out a.html", "a.modelshot"),
        ("import none.json --model m --out a.docx", "a.modelshot"),
        (
            "review none --task a --reviewer b --mark pass:c --out a.md",
            "a.modelshot",
        ),
        ("judge none --task a --out a.pdf", "a.modelshot"),
        ("regrade none --out a.txt", "a.modelshot"),
        ("recover none --out a.xlsx", "a.modelshot"),
    ] {
        let args: Vec<_> = command.split(' ').collect();
        let good = format!("Use a name such as \"{good}\"");
        says(&dir.cli(&args, false), &["another kind of file", &good]);
    }
    // Any other name stays as it was typed.
    for name in ["a", "a.json", "a v1.2"] {
        dir.cli(&["snapshot", "--out", name], true);
        assert!(dir.0.join(name).is_file());
    }
}

#[test]
fn a_simulation_says_that_it_takes_no_settings_and_what_does() {
    let dir = Workspace::new();
    let add = ["saved", "profile", "add", "careful", "--temperature", "0.2"];
    let told = dir.cli(&add, true);
    says(
        &told,
        &["--saved-profile careful --provider PROVIDER --model ID"],
    );
    for (option, value) in [
        ("--saved-profile", "careful"),
        ("--temperature", "0.2"),
        ("--reasoning-effort", "low"),
        ("--retries", "1"),
        ("--timeout-seconds", "9"),
    ] {
        let told = dir.cli(&["snapshot", option, value], false);
        let why = format!("a simulation sends no requests, so settings such as {option} change");
        says(&told, &[&why, "Choose a real model with --provider"]);
    }
    dir.cli(&["snapshot", "--retries", "0", "--system", ""], true);
}

/// A refusal that names a time, in the body as Google does.
fn limited(seconds: u8) -> (u16, String) {
    let body = format!(r#"{{"error":{{"details":[{{"retryDelay":"{seconds}s"}}]}}}}"#);
    (429, body)
}

#[test]
fn a_run_waits_for_a_provider_that_limits_requests() {
    let dir = Workspace::new();
    let server = Server::start(|count, _| match count {
        2 => limited(1),
        _ => (200, Server::reply("x")),
    });
    let run = ["snapshot", "--provider", "compatible", "--model", "m"];
    let run = [&run[..], &["--endpoint", &server.address]].concat();
    let (code, _, told) = dir.all(&run);
    assert_eq!(code, Some(0), "{told}");
    let lines = Vec::from_iter(told.lines().map(str::trim));
    let wait = lines
        .iter()
        .position(|line| line.starts_with("The provider"));
    let wait = wait.unwrap_or_else(|| panic!("{told}"));
    assert_eq!(
        lines[wait],
        "The provider limits requests. Resuming in 1 s."
    );
    says(lines[wait - 1], &["2/12 Complete"]);
    says(lines[wait + 1], &["3/12 Complete"]);
    says(&told, &["12/12 Complete"]);
    assert_eq!(server.requests().len(), 13);
}

#[test]
fn a_run_that_gives_up_says_why_and_how_to_go_on() {
    let dir = Workspace::new();
    let server = Server::start(|count, _| match count % 5 {
        0..4 => (200, Server::reply("x")),
        _ => (429, r#"{"error":{"type":"insufficient_quota"}}"#.into()),
    });
    let run = ["snapshot", "--provider", "compatible", "--model", "m"];
    let run = [&run[..], &["--endpoint", &server.address]].concat();
    let (code, out, told) = dir.all(&[&run[..], &["--out", "a.modelshot"]].concat());
    assert_eq!(code, Some(0), "{told}");
    says(&told, &["12/12 Not sent after earlier failures"]);
    let last = out.lines().last().unwrap();
    says(
        last,
        &[
            "The run stopped after earlier failures, so 7 of 12 requests were not sent. The provider’s rate limit rejected the request.",
            "To ask every question, run the same command with --seed ",
            " and another name for --out.",
        ],
    );
    dir.cli(&run, true);
    let id = || dir.newest().id()[..8].to_owned();
    // The same command would repeat the new snapshot, which has gaps.
    let again = format!(
        "To ask every question, run modelshot recheck {} --fresh-seed ",
        id()
    );
    let told = dir.cli(&["recheck", "latest", "--endpoint", &server.address], true);
    says(&told, &[&again, " with the other options you gave."]);
    let go_on = format!(
        "To go on, run modelshot watch {} --every 1h with the other options you gave.",
        id()
    );
    let watch = ["watch", "latest", "--every", "1h", "--start-now"];
    let watch = [&watch[..], &["--endpoint", &server.address]].concat();
    says(
        &dir.cli(&watch, false),
        &[
            "the schedule ended after 1 run. The run stopped after earlier failures",
            &go_on,
        ],
    );
}

/// Nobody can make a file in this folder, not even the system administrator.
#[cfg(target_os = "linux")]
#[test]
fn nothing_is_sent_when_the_result_has_no_place() {
    let dir = Workspace::new();
    dir.essays();
    let server = Server::saying("x");
    let to = ["--provider", "compatible", "--model", "m"];
    let to = [&to[..], &["--endpoint", &server.address]].concat();
    let to = [&to[..], &["--out", "/proc/a.modelshot"]].concat();
    for run in [
        &["snapshot"][..],
        &["judge", "latest", "--task", "replay-007"],
    ] {
        let told = dir.cli(&[run, &to].concat(), false);
        says(
            &told,
            &[
                "cannot save a file in the folder \"/proc\". ",
                "or choose another folder. Nothing was sent",
            ],
        );
        assert!(!told.contains("Waiting"), "{told}");
    }
    assert!(server.requests().is_empty());
}

#[test]
fn a_verdict_that_cannot_be_saved_in_its_file_goes_to_the_history() {
    let dir = Workspace::new();
    dir.essays();
    let taken = dir.0.join("a.modelshot");
    let server = Server::start(move |_, _| {
        fs::write(&taken, "somebody else was faster").unwrap();
        (200, verdict())
    });
    let judge = ["judge", "latest", "--task", "replay-007"];
    let to = ["--provider", "compatible", "--model", "j"];
    let to = [&to[..], &["--endpoint", &server.address]].concat();
    let told = dir.cli(
        &[&judge[..], &to, &["--out", "a.modelshot"]].concat(),
        false,
    );
    says(
        &told,
        &[
            "so it is in your history, at ",
            "Output \"a.modelshot\" already exists.",
        ],
    );
    says(
        &dir.cli(&["inspect", "latest"], true),
        &["PARTIAL 13/14 graded"],
    );
}

#[test]
fn a_verdict_that_no_file_takes_is_called_lost() {
    for more in [&[][..], &["--out", "d/a.modelshot"]] {
        let dir = Workspace::new();
        dir.essays();
        fs::create_dir(dir.0.join("d")).unwrap();
        let folders = [dir.0.join("d"), dir.0.join("personal/snapshots")];
        let server = Server::start(move |_, _| {
            folders.iter().for_each(|folder| no_folder(folder));
            (200, verdict())
        });
        let judge = ["judge", "latest", "--task", "replay-007"];
        let to = ["--provider", "compatible", "--model", "j"];
        let to = [&to[..], &["--endpoint", &server.address], more].concat();
        let told = dir.cli(&[&judge[..], &to].concat(), false);
        says(
            &told,
            &[
                "annot save a file in the folder ",
                ". The judge answered, but its verdict could not be kept. The request can have cost money",
            ],
        );
    }
}

#[cfg(target_os = "linux")]
#[test]
fn a_full_disk_stops_a_judge_and_never_hides_what_a_run_lost() {
    let dir = Workspace::new();
    dir.essays();
    let judge = Server::start(|_, _| (200, verdict()));
    let run = ["judge", "latest", "--task", "replay-007"];
    let to = ["--provider", "compatible", "--model", "m", "--endpoint"];
    let run = dir.command(&[&run[..], &to, &[&judge.address]].concat());
    let failed = |run: &Command, blocks| {
        let output = small_files(run, blocks).output().unwrap();
        let told = String::from_utf8(output.stderr).unwrap();
        assert_eq!(output.status.code(), Some(1), "{told}");
        told
    };
    says(&failed(&run, 130), &["Nothing was sent"]);
    assert!(judge.requests().is_empty());

    let file = dir.0.join("a.modelshot.pending");
    let one = "The last answer is lost, because the file for the answers did not take it either. The run was not saved as a snapshot, but the answers before the last one are kept.";
    let all = "The file for the answers failed too, so no answer of this run is kept. Its requests can still have cost money";
    for (blocks, why) in [(130, one), (75, all)] {
        let server = Server::saying(&"x".repeat(20_000));
        let to = [&to[..], &[&server.address, "--out", "a.modelshot"]].concat();
        let told = failed(&dir.command(&[&["snapshot"], &to[..]].concat()), blocks);
        says(&told, &["annot save a file in the folder ", why]);
        let sent = server.requests().len();
        assert_eq!(file.exists(), sent > 1, "{told}");
        if file.exists() {
            let told = dir.cli(&["recover", "a.modelshot"], true);
            let kept = format!("Complete: {} · ", sent - 1);
            says(&told, &["Interrupted: 1", &kept]);
            fs::remove_file(&file).unwrap();
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
fn an_output_that_is_full_does_not_hide_where_the_snapshot_is() {
    let dir = Workspace::new();
    dir.essays();
    let blocks = 2000;
    let full = dir.0.join("output");
    let server = Server::start({
        let full = full.clone();
        move |_, _| {
            let file = fs::OpenOptions::new().append(true).open(&full);
            file.unwrap().set_len(blocks * 512).unwrap();
            (200, verdict())
        }
    });
    let to = ["--provider", "compatible", "--model", "m", "--endpoint"];
    let to = [&to[..], &[&server.address]].concat();
    let watch = ["watch", "latest", "--every", "1h", "--runs", "3"];
    let ended = [
        "the schedule ended after 1 of 3 runs. The output could not be written. ",
        " To go on, run modelshot watch ",
        " --every 1h --runs 2 with",
    ];
    for (run, words) in [
        (
            &["judge", "latest", "--task", "replay-007"][..],
            &["the output could not be written. "][..],
        ),
        (&["snapshot"], &["the output could not be written. "]),
        (&[&watch[..], &["--start-now"]].concat(), &ended),
    ] {
        let _ = fs::remove_file(&full);
        let output = fs::File::options().create(true).append(true).open(&full);
        let mut run = small_files(&dir.command(&[run, &to].concat()), blocks);
        let run = run.stdout(output.unwrap()).output().unwrap();
        let told = String::from_utf8(run.stderr).unwrap();
        assert_eq!(run.status.code(), Some(1), "{told}");
        let history = dir.home().history(false).unwrap();
        let path = &history.entries.last().unwrap().path;
        let saved = format!("The snapshot is saved in {path:?}");
        says(&told, &[words, &[&saved]].concat());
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
            " input tokens (an estimate) and at most 344,064 output tokens · stops after USD 2 reported by all runs together",
            "All runs · at most 84 requests · about ",
            "multiply both numbers of all runs by the prices on its page",
            "Each run · about ",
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
    let warm = [
        "--provider",
        "anthropic",
        "--model",
        "m",
        "--temperature",
        "1.5",
    ];
    says(
        &dir.cli(&[&watch[..], &warm].concat(), false),
        &["between 0 and 1"],
    );
    let mock = [&watch[..], &["--model", "mock:perfect"]].concat();
    says(&dir.cli(&mock, false), &["a simulation cannot repeat"]);
    let once = ["watch", "latest", "--every", "6h", "--dry-run"];
    says(&dir.cli(&once, false), &["Add it, such as --runs 7"]);
    let one = [&once[..], &["--runs", "1", "--max-requests", "1"]].concat();
    says(
        &dir.cli(&one, true),
        &[
            "up to 1 inference request (",
            "All runs · at most 1 request ·",
            "multiply both numbers by the prices on its page",
        ],
    );

    dir.cli(&["snapshot"], true);
    // The last of these dates is later than any calendar goes.
    let long = ["watch", "latest", "--every", "365d", "--dry-run"];
    let told = dir.cli(&[&long[..], &["--runs", "4294967295"]].concat(), true);
    says(&told, &["4294967295 runs, one every 365d · first 2"]);
    assert!(!told.contains(" · last "), "{told}");
    let real = [&watch[..], &["--provider", "ollama", "--model", "m"]].concat();
    says(
        &dir.cli(&real, false),
        &["modelshot snapshot --provider ollama --model m,"],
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
            "Compared with the snapshot it repeats · replay 100.0% → 66.7% · fresh 100.0% → 66.7% · 2 questions scored lower, 0 higher",
            "Exact test: No clear change. 2 answers lost full credit, none gained it.",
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

/// Each run would look unchanged beside the one before it, however far both are
/// from the first.
#[test]
fn every_run_of_a_schedule_is_compared_with_the_snapshot_it_repeats() {
    let dir = Workspace::new();
    dir.cli(&["snapshot"], true);
    let twice = ["watch", "latest", "--every", "1s", "--runs", "2"];
    let more = ["--start-now", "--model", "mock:regressed"];
    let told = dir.cli(&[&twice[..], &more].concat(), true);
    let compared = "Compared with the snapshot it repeats · replay 100.0% → 66.7% ·";
    assert_eq!(told.matches(compared).count(), 2, "{told}");
    let saved = dir.home().history(false).unwrap().entries;
    let runs: Vec<_> = saved.iter().filter(|e| e.model == "regressed").collect();
    let first = saved.iter().find(|e| e.model == "perfect").unwrap();
    assert_eq!(runs.len(), 2);
    for run in runs {
        let Document::Study(record) = Document::load(&run.path).unwrap() else {
            panic!("no study");
        };
        assert_eq!(record.run().parent_id.as_deref(), Some(first.id.as_str()));
    }
}

#[test]
fn only_the_pinned_snapshot_is_called_the_baseline() {
    let dir = Workspace::new();
    let snapshot = |more: &[&str]| dir.cli(&[&["snapshot"], more].concat(), true);
    let compare = "run modelshot compare baseline ";
    assert!(!snapshot(&["--seed", "3"]).contains(compare));
    dir.cli(&["baseline", "latest"], true);
    let told = dir.cli(&["recheck", "baseline"], true);
    says(&told, &["The same model as the baseline."]);
    assert!(!told.contains(compare), "{told}");
    let told = dir.cli(&["recheck", "latest", "--dry-run"], true);
    says(&told, &["The same model as the snapshot it repeats."]);
    let watch = ["--every", "1h", "--runs", "1", "--start-now"];
    let told = dir.cli(&[&["watch", "baseline"], &watch[..]].concat(), true);
    says(&told, &["Compared with the baseline · "]);

    // Other questions cannot be compared.
    assert!(!snapshot(&["--seed", "4"]).contains(compare));
    let told = snapshot(&["--seed", "3", "--model", "mock:regressed"]);
    let (_, name) = told.split_once(compare).unwrap();
    let told = dir.cli(&["compare", "baseline", name.trim()], true);
    says(&told, &["Comparing two snapshots · "]);
}

#[test]
fn a_judge_is_announced_and_explained_like_a_run() {
    let dir = Workspace::new();
    dir.essays();
    let server = Server::start(|count, _| match count {
        0 => (500, "{}".into()),
        1 => (200, verdict().replace("evidence", "nothing")),
        _ => (200, verdict()),
    });
    let judge = ["judge", "latest", "--task", "replay-007"];
    let to = ["--provider", "compatible", "--model", "j"];
    let to = [&to[..], &["--endpoint", &server.address]].concat();
    let how = ["--temperature", "0", "--system", "Be fair."];
    let run = [&judge[..], &to, &how].concat();
    let told = dir.cli(&[&run[..], &["--dry-run"]].concat(), true);
    says(
        &told,
        &[
            "for compatible / \"j\" · ",
            "up to 1 request\n",
            &format!("a server on this computer, {}.", server.address),
            "Settings · at most 4096 tokens per answer · timeout 90 s · retries 0 · temperature 0 ·",
            "System prompt · 8 bytes",
            "Dry run · nothing was sent or saved.",
        ],
    );
    assert!(server.requests().is_empty());
    let hosted = ["--provider", "openrouter", "--model", "j", "--dry-run"];
    let stop = ["--retries", "3", "--stop-at", "0.5"];
    let told = dir.cli(&[&judge[..], &hosted, &stop].concat(), true);
    says(
        &told,
        &[
            "up to 1 request\n",
            "retries 0",
            "A real run needs --allow-remote too.",
        ],
    );

    for why in ["HTTP 500", "It answered, but not with one mark"] {
        let told = dir.cli(&run, false);
        says(
            &told,
            &[
                "the judge gave no verdict, so the grade stays as it was. ",
                why,
                "Evidence saved at",
            ],
        );
    }
    // The one that failed brought no verdict that could be wrong.
    let history = "AI judge history · compatible · 3 requests · 1 without a complete answer · 1 unusable verdict · ";
    says(&dir.cli(&run, true), &["Saved", history]);
    let kept = dir.cli(&["inspect", "latest", "--task", "replay-007"], true);
    says(
        &kept,
        &[
            "Judge request without a complete answer (grade unchanged)",
            "Unusable judge response (grade unchanged)",
        ],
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
            "modelshot recover a.modelshot.pending",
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
    let damaged = dir.home().snapshots().join("capture-2.pending");
    fs::write(&damaged, "x").unwrap();
    let list = dir.cli(&["recover"], true);
    let (_, told) = list.split_once("capture-2.pending").unwrap();
    says(told, &["It is damaged, or a newer version"]);
    let told = told.split("\n\n").next().unwrap();
    assert!(!told.contains("modelshot recover"), "{list}");
    fs::remove_file(damaged).unwrap();
    let file = "personal/snapshots/capture-1.pending";
    dir.cli(&["recover", "capture-1.pending", "--keep"], true);
    for (args, words) in [
        (
            &["recover", "none.pending"][..],
            "There is no file with this name. See your interrupted runs with modelshot recover",
        ),
        (
            &["import", "none.json", "--model", "m"],
            "There is no file with this name. Check the name and the folder",
        ),
    ] {
        says(&dir.cli(args, false), &[words]);
    }
    assert_eq!(dir.pending(), std::slice::from_ref(&own));
    // Nothing is saved when the file cannot be moved away after that.
    let first = dir.home().history(false).unwrap().entries.remove(0).path;
    fs::remove_file(&first).unwrap();
    no_folder(&dir.0.join("personal/recovered"));
    dir.cli(&["recover", file], false);
    assert!(dir.home().history(false).unwrap().entries.is_empty());
    fs::remove_file(dir.0.join("personal/recovered")).unwrap();
    says(&dir.cli(&["recover", file], true), &["Recovered offline"]);
    assert!(dir.pending().is_empty() && !own.exists());
    let history = dir.home().history(false).unwrap();
    assert_eq!(history.entries.len(), 1);
    let record = Record::load(&history.entries[0].path).unwrap();
    assert_eq!(record.run().kind, Kind::Recovery);
    let told = dir.cli(
        &["recover", history.entries[0].path.to_str().unwrap()],
        false,
    );
    let finished =
        "This is a finished snapshot, so there is nothing to recover. Run modelshot inspect ";
    says(&told, &[finished]);
    // A file from elsewhere stays where it is. It goes before the other file
    // that has the name.
    let told = dir.cli(&["recover", "a.modelshot"], true);
    says(&told, &["\"a.modelshot.pending\" is unchanged"]);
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
            "Comparing two snapshots · anthropic / \"m\" → manual / \"m\"",
        ],
    );
    for entry in dir.home().history(false).unwrap().entries {
        fs::remove_file(entry.path).unwrap();
    }
    let told = dir.cli(&import, true);
    let command = format!("{}, which is not in your history", &old.id()[..12]);
    says(&told, &[&command, "modelshot compare FILE"]);
}
