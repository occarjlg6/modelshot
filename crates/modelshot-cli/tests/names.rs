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
