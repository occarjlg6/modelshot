//! Naming a snapshot or a benchmark without its path.
mod common;

use common::Workspace;

fn id(shown: &str) -> &str {
    let at = shown.find("SHA-256 ").unwrap() + 8;
    &shown[at..at + 64]
}

#[test]
fn a_snapshot_is_known_by_latest_and_by_the_start_of_its_id() {
    let dir = Workspace::new();
    assert!(
        dir.cli(&["verify", "latest"], false)
            .contains("no snapshots yet")
    );
    dir.cli(&["snapshot", "--seed", "1"], true);
    let first = dir.cli(&["verify", "latest"], true);
    dir.cli(&["snapshot", "--seed", "2"], true);
    let second = dir.cli(&["verify", "latest"], true);
    let (first, second) = (id(&first), id(&second));
    assert_ne!(first, second);
    for name in [first, &first[..12], &first[..12].to_uppercase()] {
        assert_eq!(id(&dir.cli(&["verify", name], true)), first);
    }
    for (name, why) in [
        ("latst", "no snapshot has an ID that starts like that"),
        ("ab", "at least 4 characters"),
        ("baseline", "no baseline is pinned"),
        ("missing.modelshot", "cannot read \"missing.modelshot\""),
        ("missing/file", "cannot read"),
    ] {
        let told = dir.cli(&["verify", name], false);
        assert!(told.contains(why), "{name}: {told}");
    }
    // A file with that name goes first.
    dir.cli(&["demo", "--out", "pair"], true);
    std::fs::copy(dir.0.join("pair/baseline.modelshot"), dir.0.join("latest")).unwrap();
    let file = dir.cli(&["verify", "latest"], true);
    assert_ne!(id(&file), second);
}

#[test]
fn a_benchmark_is_known_by_its_name_and_version() {
    let dir = Workspace::new();
    let run = |name, success| {
        let args = ["snapshot", "--model", "mock:perfect", "--pack", name];
        dir.cli(&args, success)
    };
    assert!(run("example", true).contains("Saved"));
    assert!(run("bbeh-30", false).contains("no benchmark of your library has that name"));
}

#[cfg(unix)]
#[test]
fn a_first_ctrl_c_saves_the_answers_so_far() {
    use common::server::Server;
    use std::process::{Command, Stdio};
    use std::time::Duration;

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
        .args(["--endpoint", &server.address])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    wait.recv_timeout(Duration::from_secs(20)).unwrap();
    let id = child.id().to_string();
    assert!(
        Command::new("kill")
            .args(["-INT", &id])
            .status()
            .unwrap()
            .success()
    );
    let output = child.wait_with_output().unwrap();
    let told = String::from_utf8(output.stderr).unwrap();
    assert!(told.contains("stopping after this request"), "{told}");
    assert_eq!(server.requests().len(), 2, "{told}");
    let said = String::from_utf8(output.stdout).unwrap();
    assert!(said.contains("Saved"), "{said}\n{told}");
    assert!(
        dir.cli(&["inspect", "latest"], true)
            .contains("Cancelled: 10")
    );
}
