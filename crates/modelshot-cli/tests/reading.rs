//! Reading results: which answers are shown, in which form, and what a
//! snapshot, a comparison, a search and a report say about themselves.
mod common;

use common::{Workspace, server::Server};
use modelshot_core::bench::{Example, Family, Manifest, Pack, Rubric};
use serde_json::json;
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

/// Run a line that an output printed, as a shell reads it.
#[cfg(unix)]
fn paste(dir: &Workspace, shown: &str, before: &str) -> String {
    use std::process::Command;
    let from = shown
        .find(before)
        .unwrap_or_else(|| panic!("{before}: {shown}"));
    let line = shown[from + before.len()..].lines().next().unwrap();
    let program = env!("CARGO_BIN_EXE_modelshot").replace('\'', r"'\''");
    let script = format!("modelshot() {{ '{program}' \"$@\"; }}; {line}");
    let mut command = Command::new("sh");
    let own = dir.command(&[]);
    let own = own
        .get_envs()
        .filter_map(|(name, value)| Some((name, value?)));
    let output = command.args(["-c", &script]).envs(own).current_dir(&dir.0);
    let output = output.output().unwrap();
    assert!(output.status.success(), "{line}: {output:?}");
    String::from_utf8(output.stdout).unwrap()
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
    // As find reads them: in any order and with any accents.
    assert_eq!(chosen(&["--search", "perú capital"]), ["replay-002"]);
    assert_eq!(
        chosen(&["--search", "ask politely", "--only", "below"]),
        ["replay-001"]
    );
    let one = ["inspect", "before.modelshot"];
    let whole = dir.cli(&one, true);
    let left = follow(&dir, &whole, "Grade what waits for a person with ");
    assert!(left.contains("1 answer waits for a person:"), "{left}");
    let waiting = dir.cli(&with(&one, &["--only", "waiting", "--list"]), true);
    assert!(waiting.contains("1 answer waits for your judgment. Scores leave it out"));
    assert!(waiting.contains("1 of 3 answers shown."), "{waiting}");
    let read = dir.cli(&with(&PAIR, &["--task", "replay-003"]), true);
    assert!(read.contains("To judge  replay-003 #1"), "{read}");
    let none = dir.cli(&with(&one, &["--search", "zebra", "--list"]), true);
    assert!(none.contains("use modelshot find"), "{none}");
    // The benchmark has names of its own, and a question can have a number.
    for typed in ["peru", "2"] {
        let shown = dir.cli(&with(&one, &["--question", typed, "--list"]), true);
        assert!(shown.contains("replay-002 #1") && !shown.contains("replay-001 #1"));
        let shown = dir.cli(&with(&PAIR, &["--task", typed]), true);
        assert!(shown.contains("Peru: Lima") && !shown.contains("replay-001"));
    }
    let asked = dir.cli(&["review", "before.modelshot", "--task", "table"], true);
    assert!(asked.contains("--task replay-003 --reviewer"), "{asked}");
    let judge = ["judge", "before.modelshot", "--task", "1"];
    let local = ["--provider", "ollama", "--model", "m"];
    let told = dir.cli(&with(&judge, &local), false);
    assert!(
        told.contains("replay-001 is graded automatically"),
        "{told}"
    );
    for (more, why) in [
        (&["--only", "changed"][..], "modelshot compare"),
        (&["--task", "nope"], "--list"),
        (&["--task", "4"], "no question has the ID or number \"4\""),
        (&["--task", "replay-001", "--attempt", "2"], "has 1 attempt"),
    ] {
        let told = dir.cli(&with(&one, more), false);
        assert!(told.contains(why), "{told}");
    }
}

#[test]
fn a_question_that_changes_has_a_version_for_each_track() {
    let dir = Workspace::new();
    let version =
        |n| json!({"prompt": format!("Mammal {n}?"), "reference": "yes", "rationale": "Made up."});
    let question = json!({
        "category": "own", "skill": "words", "difficulty": 1, "rubric": {"type": "exact"},
        "variants": [version(1), version(2), version(3)],
    });
    let pack = json!({"name": "Solo", "version": "1", "families": [question]});
    let file = "solo.modelshot-pack";
    fs::write(dir.0.join(file), pack.to_string()).unwrap();
    dir.cli(&["snapshot", "--pack", file], true);
    for command in ["inspect", "review"] {
        let told = dir.cli(&[command, "latest", "--task", "1"], false);
        assert!(
            told.contains("Name one of them, replay-001 or fresh-001"),
            "{told}"
        );
    }
    let twice = dir.cli(&["calibrate", "latest", "latest"], true);
    assert!(twice.contains(" 1 duplicate prompt excluded"), "{twice}");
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
        same.starts_with("Both names stand for the same snapshot, so nothing can differ.\n")
            && same.contains("3 answers are the same in both snapshots"),
        "{same}"
    );
    let one = dir.cli(&with(&itself, &["--task", "replay-001"]), true);
    assert!(one.contains("Both answers are identical, character by character."));
}

#[test]
fn every_result_starts_with_what_was_found_and_a_command_that_works() {
    let dir = Workspace::new();
    let demo = dir.cli(&["demo", "--out", "example"], true);
    for part in [
        "8 of 25 questions scored lower than in the baseline. 2 scored higher and 15 kept their score.",
        "Exact test: Change detected. 8 answers lost full credit, 1 gained it. If the model performed the same as before, a difference at least this large would appear in about 4 of 100 comparisons (p = 0.0391).",
        "replay 91.7% (25/25 graded) → 73.4% (25/25 graded)",
    ] {
        assert!(demo.contains(part), "{part}\n{demo}");
    }
    dir.built_in_pair();
    let (a, b) = ("pair/baseline.modelshot", "pair/latest.modelshot");
    let shown = dir.cli(&["compare", a, b], true);
    assert!(shown.contains(
        "2 of 6 repeated questions scored lower than in the baseline. The other 4 kept their score."
    ));
    assert!(
        shown.contains("Exact test: No clear change. 2 answers lost full credit, none gained it.")
    );
    let changed = follow(&dir, &shown, "Read the 2 answers that changed with ");
    assert!(changed.contains("\nAnswer after\n") && changed.contains("2 of 6 answers shown."));
    let fresh = follow(&dir, &shown, "See them with ");
    assert_eq!(fresh.matches("\n  fresh-00").count(), 6, "{fresh}");
    // No change is not the same as an unclear one, and one snapshot is not two.
    let itself = dir.cli(&["compare", a, a], true);
    assert!(itself.contains("Both names stand for the same snapshot, so nothing can differ."));
    for claim in [
        "later snapshot",
        "Fresh answers",
        "How sure",
        "No clear change",
        "Change detected",
    ] {
        assert!(!itself.contains(claim), "{claim}: {itself}");
    }
    dir.cli(&["recheck", a, "--out", "again.modelshot"], true);
    let again = dir.cli(&["compare", a, "again.modelshot"], true);
    assert!(again.contains("Exact test: Nothing to test."));
    assert!(again.contains("\nNo answer changed its score or the way it is graded.\n"));
    assert!(!again.contains("replay-00"), "{again}");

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
fn a_comparison_is_short_and_names_the_command_for_the_rest() {
    let dir = Workspace::new();
    dir.built_in_pair();
    let pair = [
        "compare",
        "pair/baseline.modelshot",
        "pair/latest.modelshot",
    ];
    let short = dir.cli(&pair, true);
    for part in [
        "Note: SIMULATED.",
        "Note: Observed changes cannot establish permanent degradation",
        "  Replay 100.0% (6/6 graded) →  66.7% (6/6 graded, 2 unclear) · -33.3 pp\n",
        "  Fresh  100.0% (6/6 graded) →  66.7% (6/6 graded, 2 unclear) · ",
        "Regressed  replay-001 #1  1/1 → 0/1",
    ] {
        assert!(short.contains(part), "{part}\n{short}");
    }
    let last = short.lines().last().unwrap();
    assert!(last.ends_with(" --details"), "{short}");
    let all = follow(&dir, &short, "did not change with ");
    for part in [
        "2 lost full credit, 0 gained it · McNemar p=0.500000 · no clear change",
        "Earlier snapshot · ",
        "Configuration · ",
        "Fresh operation · ",
        "replay math ",
        "Unchanged  replay-002 #1",
    ] {
        assert!(all.contains(part), "{part}\n{all}");
        assert!(!short.contains(part), "{part}\n{short}");
    }
    // Every group lacks an interval for the same reason.
    assert_eq!(all.matches("need at least 12 paired").count(), 1, "{all}");
    assert_eq!(all.matches("Try the thorough preset").count(), 1, "{all}");
    for other in ["--list", "--text", "--diff", "--skills"] {
        let told = dir.cli(&with(&pair, &["--details", other]), false);
        assert!(told.contains("cannot be used with"), "{told}");
    }
}

/// The model can change without a different score. The comparison tells it, and
/// a check for scripts still goes by the answers alone.
#[test]
fn another_model_and_less_reasoning_are_told_beside_the_result() {
    let dir = Workspace::new();
    let server = Server::start(|count, _| {
        let (name, tokens) = match count {
            0..12 => ("model-a", 200),
            _ => ("model-b\n", 90),
        };
        let body = serde_json::json!({
            "model": name,
            "choices": [{"message": {"content": "1"}, "finish_reason": "stop"}],
            "usage": {
                "prompt_tokens": 10,
                "completion_tokens": 250,
                "completion_tokens_details": {"reasoning_tokens": tokens},
            },
        });
        (200, body.to_string())
    });
    let own = ["--provider", "compatible", "--model", "m"];
    let own = with(&own, &["--endpoint", &server.address, "--out"]);
    dir.cli(&with(&["snapshot"], &with(&own, &["a.modelshot"])), true);
    let again = with(&["recheck", "a.modelshot"], &with(&own, &["b.modelshot"]));
    dir.cli(&again, true);
    assert_eq!(server.requests().len(), 24);

    let clues = [
        r#"The server named another model than in the baseline for 12 of 12 answers. Baseline: "model-a". This snapshot: "model-b\n"."#,
        "The model reasoned 55% less than in the baseline: 1200 → 540 tokens. 6 of 6 questions took fewer and 0 took more. The score and the exact test do not count this.",
    ];
    let pair = ["compare", "a.modelshot", "b.modelshot"];
    for more in [&[][..], &["--details"], &["--fail-on-regression"]] {
        let shown = dir.cli(&with(&pair, more), true);
        for clue in clues {
            assert!(shown.contains(&format!("  Note: {clue}\n")), "{shown}");
        }
        // The first note stands for what the server reports.
        assert!(!shown.contains("of the two runs differ"), "{shown}");
    }
    // The way back is an increase.
    let shown = dir.cli(&["compare", "b.modelshot", "a.modelshot"], true);
    assert!(shown.contains("122% more than in the baseline: 540 → 1200 tokens"));

    let export = ["export", "b.modelshot", "--baseline", "a.modelshot"];
    let read = |more: &[&str], name: &str| {
        dir.cli(&with(&export, &with(more, &["--out", name])), true);
        fs::read_to_string(dir.0.join(name)).unwrap()
    };
    let page = read(&[], "own.html");
    let json = read(&["--format", "json"], "own.json");
    let own: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(own["comparison"]["other_model"]["answers"], 12);
    assert_eq!(own["comparison"]["reasoning"]["shift"], "less");
    let data = page.split_once("id=\"data\">").unwrap().1;
    let data = data.split_once("</script>").unwrap().0;
    let data: serde_json::Value = serde_json::from_str(data).unwrap();
    assert_eq!(data["comparison"]["told"], serde_json::json!(clues));
    // A summary for anybody has neither the names nor the tokens.
    let summary = read(&["--redact"], "summary.html");
    assert!(!summary.contains("model-a") && !summary.contains("\"told\""));
}

#[test]
fn what_was_just_saved_comes_with_the_command_that_shows_what_matters() {
    let dir = Workspace::new();
    let lost = "Read what lost points with ";
    let taken = dir.cli(&["snapshot", "--model", "mock:regressed"], true);
    assert!(taken.contains(" · 1 attempt per question\n"), "{taken}");
    let read = follow(&dir, &taken, lost);
    assert!(read.contains("4 of 12 answers shown."), "{read}");
    let latest = dir.cli(&["inspect", "latest"], true);
    let file = dir.0.join("personal/snapshots");
    let file = format!("\nFile \"{}", file.display());
    assert!(cfg!(windows) || latest.contains(&file), "{latest}");

    let again = dir.cli(&["recheck", "latest", "--model", "mock:perfect"], true);
    let read = follow(&dir, &again, "Read the 2 answers that changed with ");
    assert!(read.contains("2 of 6 answers shown."), "{read}");
    assert!(follow(&dir, &again, "did not change with ").contains("McNemar"));
    assert!(!again.contains("McNemar"), "{again}");

    let hint = "See every answer on one line with ";
    let list = follow(&dir, &dir.cli(&["inspect", "latest"], true), hint);
    assert!(list.contains("replay-001 #1") && !list.contains(hint));

    let mark = ["--reviewer", "Ana", "--mark", "fail:No."];
    let review = ["review", "latest", "--task", "replay-001"];
    let graded = dir.cli(&[&review[..], &mark, &["--out", "graded"]].concat(), true);
    let read = follow(&dir, &graded, lost);
    assert!(read.contains("1 of 12 answers shown."), "{read}");

    let args = ["snapshot", "--code", "--out", "code.modelshot"];
    let code = dir.cli(&args, true);
    let read = follow(&dir, &code, "See the 2 answers without a grade with ");
    assert!(read.contains("2 of 14 answers shown."), "{read}");
}

#[test]
fn a_lost_point_is_explained_without_the_name_of_the_grader() {
    let dir = Workspace::new();
    let pack = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/bbeh-30.modelshot-pack"
    );
    let run = ["snapshot", "--model", "mock:regressed", "--pack", pack];
    dir.cli(&run, true);
    let one = ["inspect", "latest", "--only", "below"];
    let shown = dir.cli(&with(&one, &["--text"]), true);
    let why = "Lost 1 · Final answer · The final answer is not the expected one.";
    assert!(shown.contains(why), "{shown}");
    assert!(!shown.contains("BBEH v1 final answer"), "{shown}");
    // A page shows the same words, and a program reads the recorded ones.
    let page = r#""told":[["Final answer","The final answer is not the expected one."]]"#;
    for (name, plain) in [("a.html", true), ("a.json", false)] {
        dir.cli(&["export", "latest", "--out", name], true);
        let report = fs::read_to_string(dir.0.join(name)).unwrap();
        assert_eq!(
            (report.contains(page), report.contains("told\":")),
            (plain, plain)
        );
        assert!(report.contains("BBEH v1 final answer"));
    }
    // So does the grade that a person or a judge has replaced.
    let person = ["--reviewer", "Ana", "--mark", "pass:Fine."];
    let first = ["review", "latest", "--task", "replay-001"];
    dir.cli(&with(&first, &person), true);
    let one = dir.cli(&["inspect", "latest", "--task", "replay-001"], true);
    for part in [
        "\n  Original grade · deterministic · 0/1\n    0/1 \"Final answer\" · expected \"10828\"",
        " · \"The final answer is not the expected one.\"\n  Review by \"Ana\" · human · 2",
        "Z · 1/1\n    1/1 \"Does the answer fully satisfy",
    ] {
        assert!(one.contains(part), "{part}: {one}");
    }
    assert!(!one.contains("BBEH v1 final answer") && !one.contains("{\"method\""));
    own_questions(&dir);
    let judge = Server::saying(r#"{"marks":[{"pass":true,"evidence":"Two."}]}"#);
    let ask = ["judge", "before.modelshot", "--task", "replay-003"];
    let model = ["--provider", "compatible", "--model", "j", "--endpoint"];
    let ask = [&ask[..], &model, &[&judge.address]].concat();
    dir.cli(&with(&ask, &["--out", "judged.modelshot"]), true);
    let judged = ["inspect", "judged.modelshot", "--task", "replay-003"];
    let one = dir.cli(&judged, true);
    for part in [
        "\n  Original grade · deterministic · unscored\n    Unscored: No rule can grade",
        "\n  Review by \"j\" · ai · 2",
        "Z · 1/1\n    1/1 \"Two lines\" · expected \"pass\", got \"pass\" · \"Two.\"\n",
        "\n    Prompt: \"Evaluate the candidate",
        "\n    Actual: \"{\\\"marks\\\"",
        "requested \"j\" via compatible",
    ] {
        assert!(one.contains(part), "{part}: {one}");
    }
}

/// A name that came from somebody else never becomes a part of the command.
#[cfg(unix)]
#[test]
fn a_name_in_a_command_stays_a_name() {
    let dir = Workspace::new();
    let names = ["it's $5.modelshot", "a `touch pwned` b.modelshot"];
    for name in [names[0], names[1], "-dash.modelshot"] {
        let to = format!("--out={name}");
        let args = ["snapshot", "--writing", "--model", "mock:regressed", &to];
        let taken = dir.cli(&args, true);
        let read = paste(&dir, &taken, "Read what lost points with ");
        assert!(read.contains(" of 14 answers shown."), "{read}");
        let left = paste(&dir, &taken, "Grade what waits for a person with ");
        paste(&dir, &left, "To read one and its criteria, run ");
        let shown = dir.cli(&["compare", "--list", "--", name, name], true);
        assert!(!shown.contains(" with modelshot"), "{shown}");
    }
    assert!(!dir.0.join("pwned").exists());
}

#[test]
fn an_answer_that_was_cut_off_is_named_even_if_it_kept_its_text() {
    let dir = Workspace::new();
    let server = Server::start(|count, _| {
        let end = if count == 14 { "length" } else { "stop" };
        let choice = json!({"message": {"content": "same"}, "finish_reason": end});
        (200, json!({"choices": [choice]}).to_string())
    });
    let run = ["snapshot", "--provider", "compatible", "--model", "m"];
    let to = ["--endpoint", &server.address, "--out", "a.modelshot"];
    dir.cli(&[&run[..], &to].concat(), true);
    let again = ["recheck", "a.modelshot", "--endpoint", &server.address];
    dir.cli(&with(&again, &["--out", "b.modelshot"]), true);
    let pair = ["compare", "a.modelshot", "b.modelshot"];
    let why = "Both answers are identical, character by character.\nThe answer was cut off at the output token cap, or where the context of the model ended. It is left out of the score.\n";
    for how in [
        &["--diff"][..],
        &["--diff", "--only", "changed"],
        &["--text", "--task", "replay-003"],
    ] {
        let shown = dir.cli(&with(&pair, how), true);
        assert!(shown.contains("replay-003 #1"), "{shown}");
        assert!(shown.contains(why), "{shown}");
    }
}

#[test]
fn when_nothing_fits_only_the_option_that_is_to_blame_is_named() {
    let dir = Workspace::new();
    own_questions(&dir);
    let one = ["inspect", "before.modelshot"];
    let all = "No answer fits all of these options. Leave one out to see more.";
    let words = "No question has these words";
    for (command, more, why) in [
        (&one[..], &["--search", "bill", "--only", "below"][..], all),
        (&one, &["--search", "zebra", "--only", "below"], words),
        (&one, &["--task", "replay-001", "--only", "below"], all),
        (&PAIR, &["--search", "bill", "--only", "waiting"], all),
        (&PAIR, &["--only", "below", "--search", "zebra"], words),
        (
            &one,
            &["--method", "ai", "--only", "below"],
            "by an AI judge",
        ),
    ] {
        let shown = dir.cli(&with(command, &with(more, &["--list"])), true);
        assert!(
            shown.ends_with("\n") && shown.contains(why),
            "{more:?}: {shown}"
        );
    }
    dir.built_in_pair();
    let pair = [
        "compare",
        "pair/baseline.modelshot",
        "pair/latest.modelshot",
    ];
    let shown = dir.cli(&with(&pair, &["--search", "fresh-001", "--list"]), true);
    assert!(shown.contains("Add --fresh to see them."), "{shown}");

    // A person graded one answer, and the other questions are still there.
    let grade = |file: &str, task: &str, to: &str| {
        let review = ["review", file, "--task", task, "--reviewer", "Ana"];
        dir.cli(&with(&review, &["--mark", "pass:Yes.", "--out", to]), true);
    };
    grade("before.modelshot", "replay-003", "graded.modelshot");
    let human = ["inspect", "graded.modelshot", "--method", "human"];
    let alone = "No answer to this question has a grade by a person.";
    for (more, why) in [
        (&["--search", "capital"][..], all),
        (&["--search", "zebra"], words),
        (&["--task", "replay-002"], alone),
    ] {
        let shown = dir.cli(&with(&human, &with(more, &["--list"])), true);
        assert!(shown.contains(why), "{more:?}: {shown}");
    }
    let field = ["--task", "replay-002", "--field", "answer"];
    let told = dir.cli(&with(&human, &field), false);
    assert!(told.contains(alone), "{told}");
    grade(pair[2], "fresh-001", "fresh.modelshot");
    let pair = ["compare", pair[1], "fresh.modelshot", "--method", "human"];
    let shown = dir.cli(&with(&pair, &["--list"]), true);
    assert!(
        shown.contains("Only Fresh answers have a grade by a person. Add --fresh to see them."),
        "{shown}"
    );
    assert!(!shown.contains("--diff") && !shown.contains("No answer here"));

    // What a person graded waits for nobody, whichever grade counts.
    let rule = ["inspect", "graded.modelshot", "--method", "deterministic"];
    let shown = dir.cli(&with(&rule, &["--task", "replay-003", "--text"]), true);
    assert!(
        shown
            .contains("No score · No rule can grade a written answer, so a person or a judge did.")
    );
    for more in [&[][..], &["--only", "waiting", "--list"]] {
        let shown = dir.cli(&with(&rule, more), true);
        for wrong in ["your judgment", "To judge", "waits for a person with"] {
            assert!(!shown.contains(wrong), "{wrong}: {shown}");
        }
    }
}

#[test]
fn a_file_that_cannot_be_read_says_why_and_what_to_do() {
    let dir = Workspace::new();
    dir.built_in_pair();
    let good = fs::read_to_string(dir.0.join("pair/latest.modelshot")).unwrap();
    let changed = good.replace("regressed", "perfect");
    let mut newer: serde_json::Value = serde_json::from_str(&good).unwrap();
    newer["run"]["schema_version"] = 99.into();
    for (name, text) in [
        ("changed", changed),
        ("newer", newer.to_string()),
        ("other", "hello".into()),
    ] {
        fs::write(dir.0.join(name), text).unwrap();
    }
    for (name, why) in [
        (
            "changed",
            "changed or damaged after it was saved. Use a copy",
        ),
        ("newer", "a newer version of Modelshot. Update the program"),
        ("other", "The file is not a snapshot, or it is damaged"),
        (
            "nofile.modelshot",
            "no file with this name. See your snapshots with modelshot history",
        ),
        ("pair", "\"pair\" is a folder. Name one snapshot in it"),
    ] {
        for command in ["inspect", "verify"] {
            let told = dir.cli(&[command, name], false);
            assert!(told.contains(why), "{name}: {told}");
        }
    }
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
    let first = ["inspect", "replay-001.modelshot", "--method", "human"];
    let one = dir.cli(&with(&first, &["--only", "below", "--list"]), true);
    assert!(one.contains("\n1 of 1 answer shown.\n"), "{one}");
    let shown = dir.cli(&["compare", "before.modelshot", &file], true);
    assert!(
        shown.contains("Newly graded  replay-003 #1  unscored → 0/1"),
        "{shown}"
    );
    assert!(shown.contains("Grading method changed  replay-001 #1  1/1 → 0/1"));
    assert!(shown.contains("1 answer was graded in another way and is left out."));
    let told = "Answers · 1 newly graded · 1 graded in another way · ";
    assert!(shown.contains(told), "{shown}");
    let human = ["--method", "human", "--failures"];
    let none = dir.cli(&with(&["inspect", "before.modelshot"], &human), true);
    assert!(
        none.contains("No answer here has a grade by a person."),
        "{none}"
    );
    assert!(!none.contains("earned full credit"));
    let two = dir.cli(&with(&["inspect", &file], &human), true);
    assert_eq!(two.matches("· human · 0/1").count(), 2, "{two}");

    // Both answers have a first grade by a person, and the hint keeps the choice.
    let pair = ["compare", "before.modelshot", &file, "--method", "human"];
    let shown = dir.cli(&pair, true);
    assert!(shown.contains("Answers · 2 newly graded"), "{shown}");
    assert!(shown.contains("Newly graded  replay-001 #1  unscored → 0/1"));
    let read = follow(&dir, &shown, "Read the 2 answers that changed with ");
    assert!(read.contains("2 of 2 answers shown."), "{read}");
    let back = ["compare", &file, "before.modelshot", "--method", "human"];
    let shown = dir.cli(&back, true);
    let told = "1 answer waits for your judgment and is left out. 1 answer lost its grade and is left out.";
    assert!(shown.contains(told), "{shown}");
    let shown = dir.cli(&["inspect", &file, "--method", "human"], true);
    let read = follow(&dir, &shown, "Read what lost points with ");
    assert!(read.contains("2 of 2 answers shown."), "{read}");
}

#[test]
fn two_grades_of_the_same_answers_are_no_regression_of_the_model() {
    let dir = Workspace::new();
    own_questions(&dir);
    for (reviewer, mark, out) in [
        ("Ana", "pass:Clear.", "one.modelshot"),
        ("Bea", "fail:Too long.", "two.modelshot"),
    ] {
        let review = ["review", "before.modelshot", "--task", "replay-001"];
        let grade = ["--reviewer", reviewer, "--mark", mark, "--out", out];
        dir.cli(&with(&review, &grade), true);
    }
    let pair = ["compare", "one.modelshot", "two.modelshot"];
    let shown = dir.cli(&pair, true);
    for told in [
        "The same answers, graded again. 1 of 2 questions scored lower than in the baseline. The other one kept its score.",
        "\nScored lower  replay-001 #1  1/1 → 0/1",
        "Exact test: No exact test. Both snapshots hold the same answers, so a test would say nothing about the model.",
        "A change of the score says nothing about the model.",
        "Not the same person graded both runs.",
    ] {
        assert!(shown.contains(told), "{told}\n{shown}");
    }
    let refused = dir.cli(&with(&pair, &["--fail-on-regression"]), false);
    assert!(
        refused.contains("Regression check is inconclusive."),
        "{refused}"
    );
}

/// The exact test decides. Without it, or without enough questions for it, the
/// check does not pass either.
#[test]
fn a_check_for_scripts_fails_for_a_drop_and_not_for_a_wavering_answer() {
    let dir = Workspace::new();
    let snapshot = |name: &str, more: &[&str]| {
        let to = ["snapshot", "--model", "mock:perfect", "--seed", "3"];
        dir.cli(&[&to[..], more, &["--out", name]].concat(), true);
    };
    let worse = |from: &str, to: &str| {
        let again = ["recheck", from, "--model", "mock:regressed", "--out", to];
        dir.cli(&again, true);
    };
    let check = |a: &str, b: &str, passes: bool| {
        dir.cli(&["compare", a, b, "--fail-on-regression"], passes)
    };
    dir.built_in_pair();
    let (few, worse_few) = ("pair/baseline.modelshot", "pair/latest.modelshot");
    let told = check(few, worse_few, true);
    assert!(told.contains("2 of 6 repeated questions scored lower than in the baseline."));
    let passed = "Regression check passed. The exact test found no drop, but a small one can go unnoticed.\n";
    assert!(told.ends_with(passed), "{told}");

    let (many, worse_many) = ("many.modelshot", "worse-many.modelshot");
    snapshot(many, &["--preset", "standard"]);
    worse(many, worse_many);
    let told = check(many, worse_many, false);
    assert!(
        told.contains("the exact test found a drop. 9 answers lost full credit, none gained it."),
        "{told}"
    );
    // The same change the other way round is a gain.
    assert!(check(worse_many, many, true).ends_with(passed));

    let (twice, worse_twice) = ("twice.modelshot", "worse-twice.modelshot");
    snapshot(twice, &["--repeats", "2"]);
    worse(twice, worse_twice);
    let told = check(twice, worse_twice, false);
    assert!(
        told.contains("and these runs have several. Regression check is inconclusive."),
        "{told}"
    );

    let missing = ["recheck", few, "--model", "mock:flaky"];
    dir.cli(&with(&missing, &["--out", "part.modelshot"]), true);
    let told = check(few, "part.modelshot", false);
    let why = "the exact test needs at least 6 comparable Replay questions, and here are ";
    assert!(told.contains(why), "{told}");
}

#[test]
fn a_change_measured_on_some_of_the_attempts_says_on_how_many() {
    let dir = Workspace::new();
    let run = |args: &[&str]| dir.cli(args, true);
    let take = ["snapshot", "--model", "mock:regressed", "--repeats", "2"];
    run(&with(&take, &["--seed", "42", "--out", "a.modelshot"]));
    let again = ["recheck", "a.modelshot", "--fresh-seed", "9"];
    run(&with(&again, &["--out", "b.modelshot"]));
    let review = ["review", "b.modelshot", "--task", "1", "--reviewer", "Ana"];
    run(&with(
        &review,
        &["--mark", "pass:Fine.", "--out", "c.modelshot"],
    ));
    let shown = run(&["compare", "a.modelshot", "c.modelshot"]);
    let replay = "on 11 of 12 attempts graded the same way · every graded answer ";
    assert!(shown.contains(replay), "{shown}");
    let shown = run(&["compare", "a.modelshot", "c.modelshot", "--details"]);
    let replay = "on 6/6 matched questions · every graded answer ";
    assert!(shown.contains(replay), "{shown}");
    assert!(shown.contains(" · 11/12 matched attempts · "), "{shown}");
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
    // As the lists print it.
    place("ask-politely", "name");
    let both = "travel_words/ask-politely";
    place(both, "name");
    let list = ["inspect", "after.modelshot", "--list", "--search", both];
    assert!(dir.cli(&list, true).contains("3 of 3 answers shown."));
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
    // Behind two dashes everything is a word to look for, as it was typed.
    let words = ["find", "before.modelshot", "--", "--threshold", "-0,3"];
    let told = dir.cli(&words, false);
    assert!(told.contains("\"--threshold -0,3\""), "{told}");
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
    let starts = |name: &str| fs::read(dir.0.join(name)).unwrap()[0];
    let export = ["export", "latest", "--out"];
    // The ending says what the file holds, and a version is no ending.
    dir.cli(&with(&export, &["own.json"]), true);
    dir.cli(&with(&export, &["own.htm"]), true);
    dir.cli(&with(&export, &["report v1.2"]), true);
    assert_eq!((starts("own.json"), starts("own.htm")), (b'{', b'<'));
    assert_eq!(starts("report v1.2.html"), b'<');
    for (more, why) in [
        (&["own.pdf"][..], "Use a name such as \"own.html\""),
        (
            &["new.json", "--format", "html"],
            "Use a name such as \"new.html\"",
        ),
        (
            &["new.html", "--format", "json"],
            "Use a name such as \"new.json\"",
        ),
    ] {
        let told = dir.cli(&with(&export, more), false);
        assert!(told.contains(why), "{told}");
        assert!(!dir.0.join(more[0]).exists());
    }
    // Only the answers with such a grade are in the report.
    let mark = [
        "--reviewer",
        "Ana",
        "--mark",
        "pass:Yes.",
        "--out",
        "graded.modelshot",
    ];
    let review = ["review", "latest", "--task", "replay-001"];
    dir.cli(&with(&review, &mark), true);
    let export = ["export", "graded.modelshot", "--method"];
    let some = dir.cli(&with(&export, &["human", "--out", "some"]), true);
    assert!(
        some.contains("1 of 12 answers, those with a grade by a person"),
        "{some}"
    );
    own_questions(&dir);
    let own = ["export", "before.modelshot", "--method", "deterministic"];
    let rule = dir.cli(&own, true);
    for part in [
        "every question and answer",
        " 2 of 3 answers have an automatic grade.\n",
    ] {
        assert!(rule.contains(part), "{rule}");
    }
    let none = dir.cli(&with(&export, &["ai", "--out", "none"]), true);
    assert!(
        none.contains("No answer here has a grade by an AI judge."),
        "{none}"
    );
    dir.cli(&["demo", "--out", "pair"], true);
    let shown = dir.cli(&["export", "pair/latest.modelshot"], true);
    assert!(shown.contains("report \"pair/latest.html\""), "{shown}");
}

#[test]
fn right_answers_in_the_wrong_format_are_counted_beside_the_strict_score() {
    let dir = Workspace::new();
    dir.cli(&["prepare", "--seed", "7", "--out", "a.json"], true);
    let read = |name: &str| -> serde_json::Value {
        serde_json::from_slice(&fs::read(dir.0.join(name)).unwrap()).unwrap()
    };
    let plan = read("a.json.private.json");
    let answer = |file: &str, form: &dyn Fn(usize, &str) -> String| {
        let mut sheet = read("a.json");
        let slots = sheet["responses"].as_array_mut().unwrap();
        for (i, slot) in slots.iter_mut().enumerate() {
            let tasks = plan["plan"]["tasks"].as_array().unwrap();
            let task = tasks.iter().find(|t| t["id"] == slot["task"]).unwrap();
            slot["answer"] = form(i, task["reference"].as_str().unwrap()).into();
        }
        fs::write(dir.0.join("a.json"), sheet.to_string()).unwrap();
        let import = ["import", "a.json", "--model", "chat", "--out", file];
        dir.cli(&import, true)
    };
    answer("a.modelshot", &|_, right| right.to_owned());
    // Two Replay questions, one in each of the first two categories.
    let shown = answer("b.modelshot", &|i, right| match i {
        0 => format!("I worked it out.\n\n**Answer:** {right}"),
        1 => format!("{right} or 1000"),
        _ => right.to_owned(),
    });
    let count = "6/6 graded, 1 format-only miss, 1 unclear";
    assert!(shown.contains(count), "{shown}");
    let whole = dir.cli(&["inspect", "b.modelshot"], true);
    for part in [
        // The score is the strict one.
        "  replay all categories   mean  66.7%",
        count,
        "  replay programming      mean   0.0% · full credit   0.0% · 1/1 graded, 1 format-only miss\n",
        "  replay math             mean   0.0% · full credit   0.0% · 1/1 graded, 1 unclear\n",
        "Content match · Format mismatch · Read as ",
        "Content unclear · Format mismatch · Read as ",
        "The response gives several answers that differ.",
    ] {
        assert!(whole.contains(part), "{part}\n{whole}");
    }
    let skills = dir.cli(&["inspect", "b.modelshot", "--skills"], true);
    assert!(skills.contains("1/1 · 1 format-only miss\n"), "{skills}");
    let list = dir.cli(&["inspect", "b.modelshot", "--list"], true);
    assert!(list.contains(" · Unclear\n"), "{list}");
    let pair = ["compare", "a.modelshot", "b.modelshot"];
    let short = dir.cli(&pair, true);
    assert!(short.contains(count), "{short}");
    for (more, part) in [
        ("--skills", "1/1 → 1/1 · format-only misses 0 → 1\n"),
        ("--skills", "1/1 → 1/1 · unclear 0 → 1\n"),
        ("--list", "Programming · Replay · 100.0% → 0.0% on "),
        ("--list", " · format-only misses 0 → 1\n"),
    ] {
        let shown = dir.cli(&with(&pair, &[more]), true);
        assert!(shown.contains(part), "{part}\n{shown}");
    }
}
