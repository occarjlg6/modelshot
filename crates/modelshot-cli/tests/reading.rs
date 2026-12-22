//! Reading results: which answers are shown, in which form, and what a
//! snapshot, a comparison, a search and a report say about themselves.
mod common;

use common::Workspace;
use modelshot_core::bench::{Example, Family, Manifest, Pack, Rubric};
use std::fs;

const LONG: &str = "First line\nSecond line\n\nThe total takes 14 minutes in all.\n\u{1b}[31mred";

/// Three questions of an own benchmark, asked twice of a made-up chat
/// application. The first answer gains a line break, the second one never
/// comes again and the third one waits for a person in both runs.
fn own_questions(dir: &Workspace) {
    let question = |prompt: &str, reference: &str, rubric| Family {
        category: "travel_words".into(),
        skill: "ask-politely".into(),
        difficulty: 1,
        rubric,
        variants: vec![Example {
            prompt: prompt.into(),
            reference: reference.into(),
            rationale: "Made up.".into(),
        }],
    };
    let written = Rubric::Written {
        criteria: vec!["Two lines".into()],
    };
    let mut pack = Pack {
        name: "Travel".into(),
        version: "1.0".into(),
        families: vec![
            question("Ask for the bill in Spanish.", "La cuenta", Rubric::Exact),
            question(
                "Name the capital of Peru.\nOne word.",
                "Lima",
                Rubric::Exact,
            ),
            question("Summarize the timetable.", "Two lines.", written),
        ],
        manifest: Some(Manifest {
            schema: 1,
            fixed: true,
            author: "Ana Example".into(),
            source: "Own work".into(),
            license: "CC0-1.0".into(),
            selection: "All of them".into(),
            seed: None,
            ids: ["bill", "peru", "table"].map(Into::into).into(),
            sha256: String::new(),
        }),
    };
    pack.seal().unwrap();
    let file = dir.0.join("travel.modelshot-pack");
    fs::write(&file, serde_json::to_vec(&pack).unwrap()).unwrap();
    let import = |sheet: &str, how: &[&str], answers: [Option<&str>; 3], to: &str| {
        dir.cli(&[&["prepare"], how, &["--out", sheet]].concat(), true);
        let path = dir.0.join(sheet);
        let mut filled: serde_json::Value =
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        for (i, answer) in answers.iter().enumerate() {
            filled["responses"][i]["answer"] = serde_json::json!(answer);
        }
        fs::write(&path, filled.to_string()).unwrap();
        dir.cli(&["import", sheet, "--model", "Chat", "--out", to], true);
    };
    import(
        "one.json",
        &["--pack", "travel.modelshot-pack"],
        [Some("La cuenta"), Some("Peru: Lima"), Some(LONG)],
        "before.modelshot",
    );
    let later = LONG.replace("14", "41");
    import(
        "two.json",
        &["--baseline", "before.modelshot"],
        [Some("La cuenta\n"), None, Some(&later)],
        "after.modelshot",
    );
}

const PAIR: [&str; 3] = ["compare", "before.modelshot", "after.modelshot"];

fn with<'a>(command: &[&'a str], more: &[&'a str]) -> Vec<&'a str> {
    [command, more].concat()
}

/// Run a command that an output ended a line with.
fn follow(dir: &Workspace, shown: &str, before: &str) -> String {
    let at = shown
        .find(before)
        .unwrap_or_else(|| panic!("{before}: {shown}"))
        + before.len();
    let line = shown[at..].lines().next().unwrap();
    let args: Vec<_> = line
        .trim()
        .trim_start_matches("modelshot ")
        .split(' ')
        .collect();
    dir.cli(&args, true)
}

#[test]
fn a_list_has_one_line_for_each_chosen_answer() {
    let dir = Workspace::new();
    own_questions(&dir);
    let all = dir.cli(&with(&PAIR, &["--list"]), true);
    for line in [
        "Travel words · Replay · 100.0% → 0.0% on 1 of 3 questions",
        "replay-001 #1  Scored lower    100.0% →   0.0%  Ask for the bill in Spanish. · Format-only",
        "replay-002 #1  Lost its grade    0.0% →      —  Name the capital of Peru. · Missing",
        "replay-003 #1  Ungraded             — →      —  Summarize the timetable. · To judge",
    ] {
        assert!(all.contains(line), "{line}\n{all}");
    }
    assert!(!all.contains("Prompt:"));
    let chosen = |more: &[&str]| -> Vec<String> {
        let shown = dir.cli(&with(&PAIR, &with(more, &["--list"])), true);
        let ids = shown.lines().filter(|line| line.starts_with("  replay-"));
        ids.map(|line| line[2..12].to_owned()).collect()
    };
    assert_eq!(chosen(&["--only", "changed"]), ["replay-001", "replay-002"]);
    assert_eq!(chosen(&["--only", "waiting"]), ["replay-003"]);
    assert_eq!(
        chosen(&["--only", "ungraded"]),
        ["replay-002", "replay-003"]
    );
    assert_eq!(chosen(&["--search", "CAPITAL"]), ["replay-002"]);
    assert_eq!(
        chosen(&["--search", "ask politely", "--only", "below"]),
        ["replay-001"]
    );
    let one = ["inspect", "before.modelshot"];
    let waiting = dir.cli(&with(&one, &["--only", "waiting", "--list"]), true);
    assert!(waiting.contains("1 answer waits for your judgment. Scores leave it out"));
    assert!(waiting.contains("1 of 3 answers shown."), "{waiting}");
    let none = dir.cli(&with(&one, &["--search", "zebra", "--list"]), true);
    assert!(none.contains("use modelshot find"), "{none}");
    for (more, why) in [
        (&["--only", "changed"][..], "modelshot compare"),
        (&["--task", "nope"], "--list"),
        (&["--task", "replay-001", "--attempt", "2"], "has 1 attempt"),
    ] {
        let told = dir.cli(&with(&one, more), false);
        assert!(told.contains(why), "{told}");
    }
}

#[test]
fn a_text_keeps_its_lines_and_a_field_every_byte() {
    let dir = Workspace::new();
    own_questions(&dir);
    let shown = dir.cli(&with(&PAIR, &["--task", "replay-003", "--text"]), true);
    for part in [
        "\nQuestion\n  Summarize the timetable.\n",
        "\nExpected answer\n  Two lines.\n",
        "\nAnswer before\n  First line\n  Second line\n\n  The total takes 14 minutes",
        "\nAnswer after\n  First line",
        "No score · Awaiting a human or AI rubric review.",
    ] {
        assert!(shown.contains(part), "{part}\n{shown}");
    }
    assert!(!shown.contains('\u{1b}'));
    let field = |command: &[&str], task: &str, part: &str| {
        let more = ["--task", task, "--field", part];
        dir.command(&with(command, &more)).output().unwrap()
    };
    let alone = ["inspect", "before.modelshot"];
    assert_eq!(
        field(&alone, "replay-003", "answer").stdout,
        LONG.as_bytes()
    );
    assert_eq!(field(&PAIR, "replay-003", "before").stdout, LONG.as_bytes());
    assert_eq!(field(&PAIR, "replay-001", "answer").stdout, b"La cuenta\n");
    assert_eq!(field(&PAIR, "replay-001", "expected").stdout, b"La cuenta");
    let missing = field(&PAIR, "replay-002", "answer");
    assert_eq!(missing.status.code(), Some(1));
    assert!(missing.stdout.is_empty());
    let told = String::from_utf8(missing.stderr).unwrap();
    assert!(told.contains("No answer was recorded."), "{told}");
    let before = field(&alone, "replay-003", "before");
    assert!(!before.status.success() && before.stdout.is_empty());
}

#[test]
fn a_difference_is_read_line_by_line() {
    let dir = Workspace::new();
    own_questions(&dir);
    let shown = dir.cli(&with(&PAIR, &["--diff"]), true);
    for part in [
        "Only line breaks differ",
        "Later snapshot · No answer was recorded.\n- Peru: Lima\n",
        "  Second line\n  \n- The total takes 14 minutes in all.\n    differs in \"14\"\n+ The total takes 41 minutes in all.\n    differs in \"41\"\n",
    ] {
        assert!(shown.contains(part), "{part}\n{shown}");
    }
    assert!(!shown.contains('\u{1b}'));
    let itself = ["compare", "before.modelshot", "before.modelshot", "--diff"];
    let same = dir.cli(&itself, true);
    assert!(
        same.contains("3 answers are the same in both snapshots"),
        "{same}"
    );
    let one = dir.cli(&with(&itself, &["--task", "replay-001"]), true);
    assert!(one.contains("Both answers are identical, character by character."));
}

#[test]
fn every_result_starts_with_what_was_found_and_a_command_that_works() {
    let dir = Workspace::new();
    let demo = dir.cli(&["demo", "--out", "pair"], true);
    let (a, b) = ("pair/baseline.modelshot", "pair/latest.modelshot");
    let shown = dir.cli(&["compare", a, b], true);
    for text in [&demo, &shown] {
        assert!(
            text.contains("2 of 6 Replay questions scored lower. The other 4 kept their score.")
        );
        assert!(text.contains(
            "How sure is this? Inconclusive. 2 answers lost full credit, none gained it."
        ));
    }
    assert!(shown.contains("2 lost full credit, 0 gained it · McNemar p=0.500000 · inconclusive"));
    let changed = follow(&dir, &shown, "Read the 2 answers that changed with ");
    assert!(changed.contains("\nAnswer after\n") && changed.contains("2 of 6 answers shown."));
    let fresh = follow(&dir, &shown, "See them with ");
    assert_eq!(fresh.matches("\n  fresh-00").count(), 6, "{fresh}");
    // No change is not the same as an unclear one.
    let itself = dir.cli(&["compare", a, a], true);
    assert!(itself.contains("How sure is this? Nothing to test."));
    assert!(
        !itself.contains("McNemar") && !itself.contains("inconclusive"),
        "{itself}"
    );

    let shown = dir.cli(&["inspect", b], true);
    for part in [
        "4 of 12 answers fell below full credit.",
        "Answers · 8 full credit · 4 below full credit",
        "Benchmark Quick · 12 tasks",
    ] {
        assert!(shown.contains(part), "{part}\n{shown}");
    }
    let lost = follow(&dir, &shown, "Read what lost points with ");
    assert_eq!(lost.matches("Lost 1 · Exact answer").count(), 4);

    let runs = ["snapshot", "--seed", "3", "--repeats", "2"];
    dir.cli(&with(&runs, &["--out", "twice.modelshot"]), true);
    let recheck = ["recheck", "twice.modelshot", "--model", "mock:flaky"];
    let shown = dir.cli(&with(&recheck, &["--out", "flaky.modelshot"]), true);
    assert!(shown.contains("No exact test. It needs a single attempt per question"));
    assert!(
        shown.contains("Latest · The model did not answer in time."),
        "{shown}"
    );
    let skills = ["compare", "twice.modelshot", "flaky.modelshot", "--skills"];
    let table = dir.cli(&skills, true);
    assert!(table.contains("Range within a question"));
    assert!(
        table.contains("Rust iterators     Replay  100.0% →      —  2/2 → 0/2"),
        "{table}"
    );
}

#[test]
fn a_new_grade_and_another_kind_of_grade_are_called_that() {
    let dir = Workspace::new();
    own_questions(&dir);
    let marks = serde_json::json!({"marks": [{"pass": false, "evidence": "Four lines."}]});
    fs::write(dir.0.join("verdict.json"), marks.to_string()).unwrap();
    let mut file = "before.modelshot".to_owned();
    for task in ["replay-001", "replay-003"] {
        let next = format!("{task}.modelshot");
        let review = ["review", &file, "--task", task, "--reviewer", "Ana"];
        dir.cli(
            &with(&review, &["--verdict", "verdict.json", "--out", &next]),
            true,
        );
        file = next;
    }
    let shown = dir.cli(&["compare", "before.modelshot", &file], true);
    assert!(
        shown.contains("Newly graded  replay-003 #1  unscored → 0/1"),
        "{shown}"
    );
    assert!(shown.contains("Grading method changed  replay-001 #1  1/1 → 0/1"));
    assert!(shown.contains("1 answer was graded in another way and is left out."));
    let human = ["--method", "human", "--failures"];
    let none = dir.cli(&with(&["inspect", "before.modelshot"], &human), true);
    assert!(
        none.contains("No answer here has a grade by a person."),
        "{none}"
    );
    assert!(!none.contains("earned full credit"));
    let two = dir.cli(&with(&["inspect", &file], &human), true);
    assert_eq!(two.matches("· human · 0/1").count(), 2, "{two}");
}

#[test]
fn what_keeps_two_snapshots_apart_is_named_before_anything_is_written() {
    let dir = Workspace::new();
    let take = |seed, repeats, out| {
        let args = [
            "snapshot",
            "--seed",
            seed,
            "--repeats",
            repeats,
            "--out",
            out,
        ];
        dir.cli(&args, true);
    };
    take("1", "1", "a.modelshot");
    take("2", "2", "b.modelshot");
    for args in [
        &["compare", "a.modelshot", "b.modelshot", "--list"][..],
        &["export", "b.modelshot", "--baseline", "a.modelshot"],
        &["find", "b.modelshot", "vector", "--baseline", "a.modelshot"],
    ] {
        let output = dir.command(args).output().unwrap();
        assert!(
            !output.status.success() && output.stdout.is_empty(),
            "{args:?}"
        );
        let told = String::from_utf8(output.stderr).unwrap();
        for part in [
            "Replay seed · differs · 1 → 2",
            "Attempts · differs · 1 → 2",
            "Answers · the same · Simulated",
            "modelshot recheck",
        ] {
            assert!(told.contains(part), "{part}\n{told}");
        }
    }
    assert!(!dir.0.join("b.html").exists());
}

#[test]
fn words_are_found_where_they_stand() {
    let dir = Workspace::new();
    own_questions(&dir);
    let shown = dir.cli(&["find", "before.modelshot", "TOTAL", "takes"], true);
    assert!(shown.contains("replay-003 #1 · answer · "), "{shown}");
    assert!(shown.contains("The total takes 14 minutes") && !shown.contains('\u{1b}'));
    let opened = follow(&dir, &shown, "Open one with ");
    assert!(opened.contains("\nAnswer\n  First line"), "{opened}");
    let place = |words: &str, place: &str| {
        let args = [
            "find",
            "after.modelshot",
            words,
            "--baseline",
            "before.modelshot",
        ];
        let shown = dir.cli(&args, true);
        assert!(
            shown.contains(&format!(" #1 · {place} · ")),
            "{words}: {shown}"
        );
        shown
    };
    place("capital", "question");
    place("Two lines", "expected");
    place("41 minutes", "answer");
    place("politely", "name");
    let shown = place("14 minutes", "before");
    assert!(follow(&dir, &shown, "Open one with ").contains("\nAnswer before\n"));
    let first = dir.cli(
        &["find", "before.modelshot", "politely", "--limit", "1"],
        true,
    );
    assert_eq!(first.matches(" #1 · name · ").count(), 1);
    assert!(first.contains("See more with --limit 2."), "{first}");
    let nothing = dir
        .command(&["find", "before.modelshot", "zebra"])
        .output()
        .unwrap();
    assert_eq!(nothing.status.code(), Some(1));
    assert!(nothing.stdout.is_empty());
    let told = dir.cli(&["find", "zebra", "crossing"], false);
    assert!(told.contains("The snapshot comes first"), "{told}");
}

#[test]
fn a_report_says_what_it_holds_and_gets_a_name_of_its_own() {
    let dir = Workspace::new();
    dir.cli(&["snapshot", "--seed", "1"], true);
    for _ in 0..2 {
        let shown = dir.cli(&["export", "latest"], true);
        assert!(shown.contains("every question and answer") && shown.contains("Keep it private"));
        assert!(
            shown.contains("Snapshot · mock / \"perfect\" · 2"),
            "{shown}"
        );
    }
    let exports = dir.0.join("personal/exports");
    let names: Vec<_> = fs::read_dir(&exports).unwrap().flatten().collect();
    assert_eq!(names.len(), 2);
    let ends = |entry: &fs::DirEntry| entry.file_name().to_string_lossy().ends_with(".html");
    assert!(names.iter().all(ends));
    let redacted = ["export", "latest", "--redact", "--format", "json"];
    let shown = dir.cli(&with(&redacted, &["--out", "summary"]), true);
    assert!(shown.contains("scores and counts only") && dir.0.join("summary.json").is_file());
    dir.cli(&["export", "latest", "--out", "nowhere/report"], false);
    dir.cli(&["demo", "--out", "pair"], true);
    let shown = dir.cli(&["export", "pair/latest.modelshot"], true);
    assert!(shown.contains("report \"pair/latest.html\""), "{shown}");
}
