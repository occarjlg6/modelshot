//! The image of a result: where it goes, what stands beside it and what it
//! never says.
mod common;

use common::Workspace;
use std::fs;
use std::path::Path;

const SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

/// Width and height of a file that has to be an image.
fn size(path: &Path) -> (u32, u32) {
    let file = fs::read(path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
    assert_eq!(&file[..8], SIGNATURE, "{path:?}");
    let number = |at: usize| u32::from_be_bytes(file[at..at + 4].try_into().unwrap());
    (number(16), number(20))
}

fn pair(dir: &Workspace) {
    let first = ["snapshot", "--seed", "1", "--out", "a.modelshot"];
    dir.cli(&first, true);
    let second = [
        "recheck",
        "a.modelshot",
        "--model",
        "regressed",
        "--out",
        "b.modelshot",
    ];
    dir.cli(&second, true);
}

#[test]
fn an_image_is_saved_where_a_report_would_be_and_replaces_nothing() {
    let dir = Workspace::new();
    pair(&dir);
    let told = dir.cli(&["share", "a.modelshot"], true);
    assert!(told.contains("Saved the image to") && told.contains("no question or answer"));
    let (wide, tall) = size(&dir.0.join("a.png"));
    assert!(
        wide == 1920 && (1000..3000).contains(&tall),
        "{wide}×{tall}"
    );
    let before = fs::read(dir.0.join("a.png")).unwrap();
    let told = dir.cli(&["share", "a.modelshot"], false);
    assert!(told.contains("already exists"), "{told}");
    assert_eq!(fs::read(dir.0.join("a.png")).unwrap(), before);

    // One of the history gets a name by the time, in the folder for exports.
    dir.cli(&["snapshot", "--seed", "1"], true);
    dir.cli(&["share", "latest"], true);
    let exports: Vec<_> = fs::read_dir(dir.0.join("personal/exports"))
        .unwrap()
        .flatten()
        .collect();
    assert_eq!(exports.len(), 1);
    size(&exports[0].path());

    let change = ["share", "b.modelshot", "--baseline", "a.modelshot", "--out"];
    let with = |more: &[&'static str]| [&change[..], more].concat();
    dir.cli(&with(&["light"]), true);
    dir.cli(&with(&["dark.png", "--dark"]), true);
    let pictures = ["light.png", "dark.png"].map(|name| dir.0.join(name));
    assert_eq!(size(&pictures[0]), size(&pictures[1]));
    assert_ne!(
        fs::read(&pictures[0]).unwrap(),
        fs::read(&pictures[1]).unwrap()
    );
    let told = dir.cli(&with(&["own.jpg"]), false);
    assert!(told.contains("Use a name such as \"own.png\""), "{told}");
}

#[test]
fn the_text_stands_alone_on_standard_output() {
    let dir = Workspace::new();
    pair(&dir);
    let run = |args: &[&str]| dir.command(args).output().unwrap();
    let change = [
        "share",
        "b.modelshot",
        "--baseline",
        "a.modelshot",
        "--text",
    ];
    let text = dir.cli(&change, true);
    assert!(text.starts_with("Simulation: "), "{text}");
    assert!(text.contains("SIMULATED, no real model"));
    assert!(text.contains(" on the same 6 questions."), "{text}");
    let made = concat!(
        "Modelshot ",
        env!("CARGO_PKG_VERSION"),
        ", https://modelshot.dev\n"
    );
    assert!(text.ends_with(made), "{text}");
    let files = || fs::read_dir(&dir.0).unwrap().count();
    let before = files();
    assert_eq!(dir.cli(&change, true), text);
    assert_eq!(files(), before, "only the text was asked for");
    // With a file as well, what is said about it goes to the other output.
    let both = run(&[&change[..], &["--out", "x.png"]].concat());
    assert!(both.status.success());
    assert_eq!(String::from_utf8(both.stdout).unwrap(), text);
    assert!(
        String::from_utf8(both.stderr)
            .unwrap()
            .contains("Saved the image to")
    );
    size(&dir.0.join("x.png"));
}

#[test]
fn what_no_image_can_show_is_refused_before_a_file_is_written() {
    let dir = Workspace::new();
    dir.cli(&["snapshot", "--seed", "1", "--out", "a.modelshot"], true);
    dir.cli(&["snapshot", "--seed", "2", "--out", "b.modelshot"], true);
    for (args, why) in [
        (
            &["--baseline", "a.modelshot"][..],
            "both snapshots are the same one",
        ),
        (&["--baseline", "b.modelshot"], "cannot be compared"),
    ] {
        let told = dir.cli(&[&["share", "a.modelshot"], args].concat(), false);
        assert!(told.contains(why), "{told}");
    }
    assert!(!dir.0.join("a.png").exists());
}

#[test]
fn the_name_of_an_own_benchmark_is_added_only_on_request() {
    let dir = Workspace::new();
    let new = ["benchmark", "new", "--example", "--name", "Mine"];
    dir.cli(&new, true);
    let take = ["snapshot", "--pack", "Mine", "--out", "a.modelshot"];
    dir.cli(&take, true);
    let text = |more: &[&str]| dir.cli(&[&["share", "a.modelshot", "--text"], more].concat(), true);
    assert!(text(&[]).contains("A custom benchmark, name not shown · "));
    assert_eq!(text(&[]), text(&["--benchmark-name", "hide"]));
    assert!(!text(&["--benchmark-name", "show"]).contains("A custom benchmark, name not shown"));
    assert!(text(&["--benchmark-name", "show"]).contains("Mine v1 · "));
    let told = dir.cli(&["share", "a.modelshot"], true);
    assert!(
        told.contains("--benchmark-name show puts the name in"),
        "{told}"
    );
    // Everybody can know the example, and the way to leave it out is said.
    let take = ["snapshot", "--pack", "example", "--out", "b.modelshot"];
    dir.cli(&take, true);
    let told = dir.cli(&["share", "b.modelshot"], true);
    assert!(
        told.contains("--benchmark-name hide leaves the name out"),
        "{told}"
    );
}

#[test]
fn a_change_that_is_shown_backwards_is_said_and_not_refused() {
    let dir = Workspace::new();
    pair(&dir);
    let share = |a: &str, b: &str| {
        let args = ["share", b, "--baseline", a, "--text"];
        dir.command(&args).output().unwrap()
    };
    let right = share("a.modelshot", "b.modelshot");
    assert!(right.status.success() && right.stderr.is_empty());
    let turned = share("b.modelshot", "a.modelshot");
    assert!(turned.status.success());
    let told = String::from_utf8(turned.stderr).unwrap();
    assert!(told.contains("backwards. Swap the two."), "{told}");

    // A chain of rechecks, in which only the time tells which one is later.
    for (from, to) in [("a", "c"), ("c", "d"), ("a", "e")] {
        let from = format!("{from}.modelshot");
        dir.cli(
            &["recheck", &from, "--out", &format!("{to}.modelshot")],
            true,
        );
    }
    dir.cli(
        &["regrade", "a.modelshot", "--out", "again.modelshot"],
        true,
    );
    for (before, latest, turned) in [
        ("a", "d", false),
        ("d", "a", true),
        // Two models can be compared in either order.
        ("e", "b", false),
        // The time of a graded copy is not the one of its answers.
        ("again", "e", false),
    ] {
        let said = share(
            &format!("{before}.modelshot"),
            &format!("{latest}.modelshot"),
        );
        let told = String::from_utf8(said.stderr).unwrap();
        assert!(said.status.success(), "{told}");
        assert_eq!(told.contains("backwards"), turned, "{before} {latest}");
    }
    let same = share("a.modelshot", "again.modelshot");
    let told = String::from_utf8(same.stderr).unwrap();
    assert!(
        !same.status.success() && told.contains("same answers, graded again"),
        "{told}"
    );
}

/// A server has no screen. Elsewhere this would take what the person who runs
/// the tests has copied.
#[cfg(target_os = "linux")]
#[test]
fn without_a_clipboard_the_command_fails_and_names_another_way() {
    let dir = Workspace::new();
    dir.cli(&["snapshot", "--seed", "1", "--out", "a.modelshot"], true);
    let copy = |more: &[&str]| {
        dir.command(&[&["share", "a.modelshot", "--copy"], more].concat())
            .env_remove("DISPLAY")
            .env_remove("WAYLAND_DISPLAY")
            .output()
            .unwrap()
    };
    let output = copy(&[]);
    let told = String::from_utf8(output.stderr).unwrap();
    assert!(
        !output.status.success() && told.contains("--out FILE"),
        "{told}"
    );
    // The file is there all the same, and nothing says that it was copied.
    let output = copy(&["--out", "x.png"]);
    let told = String::from_utf8(output.stdout).unwrap();
    assert!(!output.status.success());
    assert!(
        told.contains("Saved the image to") && !told.contains("Copied"),
        "{told}"
    );
    size(&dir.0.join("x.png"));
}
