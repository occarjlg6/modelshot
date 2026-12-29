//! The list of snapshots, the pinned baseline, trends and grades.
mod common;

use common::{Workspace, server::Server};
use modelshot_core::{
    bench::{Plan, Settings},
    study::{Model, Observation, Provider, Record, Response, digest, now_ms},
};
use serde_json::{Value, json};
use std::fs;
use std::path::PathBuf;

const DAY: u64 = 86_400_000;

/// A run of a model whose answers somebody typed, of which the first `right`
/// of each track are right, or `None` for an answer that is missing.
fn run(model: &str, right: usize, gap: bool, time: u64) -> Value {
    let plan = Plan::new(Settings::default(), 5, 1).unwrap();
    let half = plan.tasks.len() / 2;
    let answers = plan.tasks.iter().enumerate().map(|(i, task)| {
        let answer = match i % half {
            0 if gap => Response::unavailable(modelshot_core::study::Status::Missing),
            n if n < right => Response::answer(task.reference.clone()),
            _ => Response::answer("nothing".into()),
        };
        Observation::new(task, 1, answer, None).unwrap()
    });
    let answers = answers.collect();
    let model = Model::new(Provider::Manual, model.into());
    let record = Record::new(model, plan, None, answers).unwrap();
    let mut run = record.run().clone();
    run.created_ms = time;
    json!({"sha256": digest(&run).unwrap(), "run": run})
}

fn id(file: &Value) -> &str {
    file["sha256"].as_str().unwrap()
}

fn snapshots(dir: &Workspace) -> PathBuf {
    dir.0.join("personal/snapshots")
}

/// Put it where the program keeps its own.
fn keep(dir: &Workspace, name: &str, file: &Value) {
    fs::create_dir_all(snapshots(dir)).unwrap();
    let path = snapshots(dir).join(format!("{name}.modelshot"));
    fs::write(path, file.to_string()).unwrap();
}

fn saved(dir: &Workspace) -> usize {
    fs::read_dir(snapshots(dir)).unwrap().count()
}

/// Every text stands in the answer, one after the other.
fn in_order(text: &str, wanted: &[&str]) {
    let mut from = 0;
    for part in wanted {
        let at = text[from..].find(part);
        from +=
            at.unwrap_or_else(|| panic!("no {part:?} after byte {from} of {text}")) + part.len();
    }
}

#[test]
fn the_list_says_what_each_snapshot_is_and_can_be_narrowed() {
    let dir = Workspace::new();
    let empty = dir.cli(&["history"], true);
    in_order(
        &empty,
        &["No snapshots", "modelshot snapshot", "0 snapshots in"],
    );
    let now = now_ms().unwrap();
    let old = run("Älpha 1", 6, false, now - 40 * DAY);
    let middle = run("beta", 3, true, now - 3 * DAY);
    keep(&dir, "z", &old);
    keep(&dir, "a", &middle);
    dir.cli(&["snapshot", "--model", "mock:perfect"], true);

    let all = dir.cli(&["history"], true);
    in_order(
        &all,
        &[
            "ID        Time (UTC)        Replay        Fresh         Model               Benchmark  Kind\n",
            &format!(
                "{}  {}  100.0%        100.0%        manual / \"Älpha 1\"  Quick      First run\n",
                &id(&old)[..8],
                modelshot_engine::storage::utc(now - 40 * DAY)[..16].replace('T', " ")
            ),
            " 40.0% (5/6)   40.0% (5/6)  manual / \"beta\"     Quick      First run · PARTIAL\n",
            "mock / \"perfect\"    Quick      First run · SIMULATED\n",
            "3 snapshots in",
        ],
    );
    // The path of each file is in the JSON, which keeps the recorded kind.
    let folder = PathBuf::from("personal").join("snapshots");
    let named = all.matches(folder.to_str().unwrap()).count();
    assert_eq!(named, 1, "{all}");
    let date = &modelshot_engine::storage::utc(now - 10 * DAY)[..10];
    for (args, count) in [
        (&["--search", "alpha"][..], 1),
        (&["--search", "MANUAL quick"], 2),
        (&["--search", "manual", "beta"], 1),
        (&["--search", "all correct"], 1),
        (&["--search", "first run", "beta"], 1),
        (&["--since", "7d"], 2),
        (&["--since", date], 2),
        (&["--last", "2"], 2),
        (&["--model", "beta"], 1),
        (&["--model", "beta", "--since", "1h"], 0),
        (&["--search", "gamma"], 0),
    ] {
        let list = dir.cli(&[&["history"], args].concat(), true);
        let last = list.lines().last().unwrap();
        assert!(
            last.starts_with(&format!("Showing {count} of 3 snapshots in")),
            "{args:?}: {list}"
        );
        assert_eq!(list.contains("No snapshot matches"), count == 0, "{list}");
    }
    let last = dir.cli(&["history", "--last", "1"], true);
    assert!(last.contains("perfect") && !last.contains("beta"));
    for (option, wrong, why) in [
        (
            "--since",
            "yesterday",
            "such as 7d or 12h, or a date such as 2026-12-01",
        ),
        ("--last", "0", "a whole number from 1"),
    ] {
        let told = dir.cli(&["history", option, wrong], false);
        assert!(told.contains(why), "{told}");
    }

    // A program gets the array alone, whatever else there is to say.
    fs::write(snapshots(&dir).join("bad.modelshot"), "bad").unwrap();
    let output = dir.command(&["history", "--json"]).output().unwrap();
    let list: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(list.as_array().unwrap().len(), 3);
    assert_eq!(list[0]["id"], id(&old));
    assert_eq!(list[0]["time_ms"], now - 40 * DAY);
    assert_eq!(list[0]["replay_coverage"]["graded"], 6);
    assert_eq!(list[1]["partial"], true);
    assert_eq!(list[1]["kind"], "Baseline");
    assert_eq!(list[2]["simulated"], true);
    assert!(PathBuf::from(list[1]["path"].as_str().unwrap()).is_file());
    let aside = String::from_utf8(output.stderr).unwrap();
    assert!(aside.contains("bad.modelshot") && aside.contains("modelshot verify"));
}

#[test]
fn a_rebuild_says_that_it_happened_and_keeps_a_damaged_index() {
    let dir = Workspace::new();
    dir.cli(&["snapshot"], true);
    dir.cli(&["history"], true);
    fs::write(dir.0.join("personal/history.sqlite3"), "not a database").unwrap();
    assert!(
        dir.cli(&["history"], true)
            .contains("Use history --rebuild to recover")
    );
    let rebuilt = dir.cli(&["history", "--rebuild"], true);
    assert!(!rebuilt.contains("to recover"), "{rebuilt}");
    in_order(
        &rebuilt,
        &[
            "rebuilt the index",
            "damaged index was kept as",
            "1 snapshot in",
        ],
    );
}

#[test]
fn a_baseline_is_pinned_shown_and_removed_without_touching_a_snapshot() {
    let dir = Workspace::new();
    let none = dir.cli(&["baseline"], true);
    assert!(none.contains("No baseline is pinned"), "{none}");
    let now = now_ms().unwrap();
    let (first, second) = (run("m", 6, false, now - DAY), run("m", 3, true, now));
    keep(&dir, "first", &first);
    keep(&dir, "second", &second);
    let start = &id(&first)[..8];

    let pinned = dir.cli(&["baseline", start], true);
    in_order(
        &pinned,
        &[
            "Pinned as the baseline",
            "manual / \"m\"",
            "1 day ago",
            "replay 100.0% (6/6 graded)",
            id(&first),
            "modelshot prepare --baseline baseline",
            "compare baseline latest",
        ],
    );
    assert!(!pinned.contains("Warning"));
    assert!(dir.cli(&["baseline"], true).contains(id(&first)));
    let list = dir.cli(&["history"], true);
    let marked: Vec<_> = list
        .lines()
        .filter(|l| l.contains("PINNED BASELINE"))
        .collect();
    assert!(marked.len() == 1 && marked[0].contains(start), "{list}");
    dir.cli(&["compare", "baseline", "latest"], true);

    // Only a snapshot of the history can be found again later.
    fs::write(
        dir.0.join("mine.modelshot"),
        run("m", 1, false, now).to_string(),
    )
    .unwrap();
    let refused = dir.cli(&["baseline", "mine.modelshot"], false);
    in_order(&refused, &["not in your history", "Copy it into"]);
    assert!(dir.cli(&["baseline"], true).contains(id(&first)));

    let partial = dir.cli(&["baseline", "latest"], true);
    in_order(
        &partial,
        &[
            "PARTIAL baseline",
            "It replaces",
            &format!("modelshot baseline {start}"),
        ],
    );
    fs::write(snapshots(&dir).join("second.modelshot"), "changed").unwrap();
    for args in [&["baseline"][..], &["verify", "baseline"]] {
        let gone = dir.cli(args, false);
        assert!(
            gone.contains("missing or changed") && gone.contains("--clear"),
            "{gone}"
        );
    }
    assert!(
        dir.cli(&["history"], true)
            .contains("the pinned baseline is missing")
    );
    // Nobody says that a snapshot is there when it is not.
    let clear = ["baseline", "--clear"];
    let cleared = dir.cli(&clear, true);
    assert_eq!(cleared, "The baseline is no longer pinned.\n");
    dir.cli(&["baseline", start], true);
    assert!(
        dir.cli(&clear, true)
            .contains("Its snapshot is still there")
    );
    assert!(
        dir.cli(&["baseline", "--clear"], true)
            .contains("No baseline was pinned")
    );
    assert_eq!(saved(&dir), 2);
}

#[test]
fn a_model_is_deleted_only_with_yes_and_only_what_was_listed() {
    let dir = Workspace::new();
    let now = now_ms().unwrap();
    for (name, model, age) in [("first", "m", 3), ("second", "m", 2), ("other", "m2", 1)] {
        keep(&dir, name, &run(model, 4, false, now - age * DAY));
    }
    // The same name at another provider.
    dir.cli(&["snapshot", "--model", "mock:perfect"], true);
    keep(&dir, "typed", &run("perfect", 4, false, now - DAY / 2));
    let start = id(&run("m", 4, false, now - 3 * DAY))[..8].to_owned();
    dir.cli(&["baseline", &start], true);
    assert_eq!(saved(&dir), 5);

    let asked = dir.command(&["delete", "m"]).output().unwrap();
    assert!(!asked.status.success());
    let listed = String::from_utf8(asked.stdout).unwrap();
    in_order(&listed, &[&start, "PINNED BASELINE"]);
    assert_eq!(listed.matches("manual / \"m\"").count(), 2, "{listed}");
    assert!(!listed.contains("m2"), "{listed}");
    in_order(
        &String::from_utf8(asked.stderr).unwrap(),
        &[
            "this deletes 2 snapshots for good",
            "Nothing is deleted yet",
            "--yes",
        ],
    );
    for (args, why) in [
        (&["delete", "M", "--yes"][..], "in your history"),
        (
            &["delete", "m", "--provider", "openai", "--yes"],
            "with that provider and benchmark",
        ),
        (
            &["delete", "m", "--benchmark", "Standard", "--yes"],
            "with that provider and benchmark",
        ),
    ] {
        let none = dir.cli(args, false);
        assert!(
            none.contains("no snapshot of model") && none.contains(why),
            "{none}"
        );
    }
    assert_eq!(saved(&dir), 5);

    let done = dir.cli(&["delete", "m", "--benchmark", "Quick", "--yes"], true);
    in_order(
        &done,
        &["Deleted 2 snapshots of model \"m\".", "Now none is pinned."],
    );
    assert_eq!(saved(&dir), 3);
    assert!(
        dir.cli(&["baseline"], true)
            .contains("No baseline is pinned")
    );
    dir.cli(&["delete", "perfect", "--provider", "mock", "--yes"], true);
    let left = dir.cli(&["history"], true);
    in_order(
        &left,
        &["manual / \"m2\"", "manual / \"perfect\"", "2 snapshots in"],
    );
}

#[test]
fn a_recheck_leaves_the_pinned_baseline_alone() {
    let dir = Workspace::new();
    dir.cli(&["snapshot"], true);
    let pinned = dir.cli(&["baseline", "latest"], true);
    assert!(
        pinned.contains("run modelshot recheck baseline"),
        "{pinned}"
    );
    dir.cli(&["recheck", "baseline", "--model", "mock:regressed"], true);
    dir.cli(&["recheck", "latest"], true);
    let list = dir.cli(&["history"], true);
    let first = list.lines().nth(1).unwrap();
    assert!(
        first.ends_with("First run · SIMULATED · PINNED BASELINE"),
        "{list}"
    );
    assert_eq!(list.matches("PINNED BASELINE").count(), 1);
}

#[test]
fn a_trend_ends_at_the_named_run_even_when_two_times_are_equal() {
    let dir = Workspace::new();
    let now = now_ms().unwrap();
    keep(&dir, "first", &run("m", 6, false, now - DAY));
    let chosen = run("m", 3, false, now);
    keep(&dir, "a", &chosen);
    keep(&dir, "b", &run("m", 5, false, now));
    let data: Value =
        serde_json::from_str(&dir.cli(&["trend", id(&chosen), "--json"], true)).unwrap();
    assert_eq!(data["runs"].as_array().unwrap().len(), 2);
    assert_eq!(data["runs"][1]["id"], id(&chosen));
    assert!(data["replay"].is_null());
    // A copy in another folder still means the same point in the history.
    fs::write(dir.0.join("copy.modelshot"), chosen.to_string()).unwrap();
    let shown = dir.cli(&["trend", "copy.modelshot"], true);
    in_order(&shown, &["2 comparable runs", "1 later run is left out"]);
    assert!(dir.cli(&["trend"], true).contains("3 comparable runs"));
}

#[test]
fn a_trend_follows_the_comparable_runs_and_says_why_there_is_none() {
    let dir = Workspace::new();
    assert!(dir.cli(&["trend"], false).contains("no snapshots yet"));
    let now = now_ms().unwrap();
    let runs = [(6, 9), (3, 8), (4, 7)].map(|(right, age)| run("m", right, false, now - age * DAY));
    keep(&dir, "0", &runs[0]);
    let alone = dir.cli(&["trend"], true);
    in_order(
        &alone,
        &[
            "only run of its kind",
            "Runs are comparable when",
            "modelshot prepare --baseline",
        ],
    );
    keep(&dir, "1", &runs[1]);
    let two = dir.cli(&["trend"], true);
    in_order(
        &two,
        &[
            "2 comparable runs",
            "first to last -50.0 pp · a change per run needs three runs",
        ],
    );
    keep(&dir, "2", &runs[2]);
    // Neither another model nor a run with gaps is part of it.
    keep(&dir, "other", &run("other", 1, false, now - 5 * DAY));
    keep(&dir, "gap", &run("m", 5, true, now));

    let start = &id(&runs[2])[..8];
    let shown = dir.cli(&["trend", start], true);
    in_order(
        &shown,
        &[
            "manual / \"m\" · benchmark \"Quick\" · 3 comparable runs",
            "In every run: replay 6/6 graded · fresh 6/6 graded",
            &format!("ID {} · replay 100.0% ██████████", &id(&runs[0])[..8]),
            &format!(
                "ID {} · replay  50.0% █████░░░░░  -50.0 pp",
                &id(&runs[1])[..8]
            ),
            &format!("ID {start} · replay  66.7% ███████░░░  +16.7 pp"),
            "replay · first to last -33.3 pp · change per run -16.67 pp · largest step -50.0 pp · largest fall from an earlier high 50.0 pp",
            "fresh  · first to last -33.3 pp",
        ],
    );
    assert!(!shown.contains("later"));
    let data: Value = serde_json::from_str(&dir.cli(&["trend", start, "--json"], true)).unwrap();
    assert_eq!(data["runs"].as_array().unwrap().len(), 3);
    assert_eq!(data["runs"][1]["replay"], 0.5);
    assert_eq!(data["replay"]["largest_step"], -0.5);
    let earlier = dir.cli(&["trend", &id(&runs[1])[..8]], true);
    in_order(&earlier, &["2 comparable runs", "1 later run is left out"]);
    let first = dir.cli(&["trend", &id(&runs[0])[..8]], true);
    in_order(&first, &["the first run of its kind", start]);
    // The list tells two series of one model apart.
    let list = dir.cli(&["history"], true);
    let line = format!(
        "Trend \"m\" (3 comparable runs up to {start}) · benchmark \"Quick\" · change per run"
    );
    assert!(list.contains(&line), "{list}");
    // A program gets an empty list, and its author the reason.
    let args = ["trend", "latest", "--json"];
    let output = dir.command(&args).output().unwrap();
    let data: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(output.status.success() && data["runs"].as_array().unwrap().is_empty());
    let why = String::from_utf8(output.stderr).unwrap();
    assert!(why.contains("missing or have no grade"), "{why}");
    // The newest run has a gap. It has no trend, and it does not hide the others.
    let gap = dir.cli(&["trend", "latest"], true);
    in_order(&gap, &["no trend", "missing or have no grade"]);
    assert!(dir.cli(&["trend"], true).contains("other"));
}

#[test]
fn an_id_that_fits_several_snapshots_is_refused_with_all_of_them() {
    let dir = Workspace::new();
    let base = run("m", 6, false, 0);
    let mut seen = std::collections::HashMap::new();
    let mut run: modelshot_core::study::Run = serde_json::from_value(base["run"].clone()).unwrap();
    // Two of a few hundred digests share their first four letters.
    let pair = (1..).find_map(|time| {
        run.created_ms = time;
        let id = digest(&run).unwrap();
        let twin = seen.insert(id[..4].to_owned(), (time, id.clone()))?;
        Some([twin, (time, id)])
    });
    for (time, id) in pair.iter().flatten() {
        run.created_ms = *time;
        keep(&dir, &time.to_string(), &json!({"sha256": id, "run": run}));
    }
    let [a, b] = pair.unwrap().map(|(_, id)| id);
    let refused = dir.cli(&["verify", &a[..4]], false);
    in_order(&refused, &["several snapshots", &a[..12], &b[..12]]);
    assert!(dir.cli(&["verify", &b[..12]], true).contains(&b));
}

#[test]
fn several_snapshots_are_verified_even_if_one_is_damaged() {
    let dir = Workspace::new();
    dir.cli(&["demo", "--out", "d"], true);
    fs::write(dir.0.join("bad.modelshot"), "{}").unwrap();
    let args = ["verify", "bad.modelshot", "d/latest.modelshot"];
    let output = dir.command(&args).output().unwrap();
    assert!(!output.status.success());
    let told = String::from_utf8(output.stdout).unwrap();
    in_order(
        &told,
        &[
            "bad.modelshot · NOT VERIFIED",
            "d/latest.modelshot · Verified SHA-256",
        ],
    );
    let why = String::from_utf8(output.stderr).unwrap();
    assert!(
        why.contains("1 of 2 snapshots could not be verified"),
        "{why}"
    );
    dir.cli(
        &["verify", "d/baseline.modelshot", "d/latest.modelshot"],
        true,
    );
}

#[test]
fn regrading_saves_only_what_changed_or_was_asked_for() {
    let dir = Workspace::new();
    dir.cli(&["snapshot"], true);
    let same = dir.cli(&["regrade", "latest"], true);
    in_order(&same, &["Every grade is the same", "Nothing was saved"]);
    assert_eq!(saved(&dir), 1);
    assert!(
        dir.cli(
            &["regrade", "latest", "--out", "nowhere/a.modelshot"],
            false
        )
        .contains("output directory \"nowhere\" does not exist")
    );
    let copy = dir.cli(&["regrade", "latest", "--out", "a.modelshot"], true);
    in_order(&copy, &["Every grade is the same", "Saved \"a.modelshot\""]);
    dir.cli(&["verify", "a.modelshot"], true);
}

#[test]
fn a_person_finds_reads_and_grades_the_answers_that_wait() {
    let dir = Workspace::new();
    dir.cli(
        &[
            "snapshot",
            "--writing",
            "--seed",
            "5",
            "--model",
            "mock:perfect",
        ],
        true,
    );
    let list = dir.cli(&["review", "latest"], true);
    in_order(
        &list,
        &[
            "2 answers wait for a person",
            "replay-007 #1",
            "fresh-007 #1",
            "modelshot review latest --task replay-007",
        ],
    );
    let grade = ["review", "latest", "--task", "replay-007"];
    let asked = dir.cli(&grade, true);
    in_order(
        &asked,
        &[
            "no grade yet",
            "\nQuestion\n  Use only",
            "\nExpected answer\n  The member",
            "\nAnswer\n  The member",
            "  1. Correctly explain",
            "  3. State",
            "each of the 3 criteria",
            "--task replay-007 --reviewer NAME --mark \"pass|fail:REASON\"",
        ],
    );
    // Nothing that is missing or wrong saves a snapshot.
    fs::write(dir.0.join("bad.json"), r#"{"marks":[{"pass":true}]}"#).unwrap();
    let ana = [&grade[..], &["--reviewer", "Ana"]].concat();
    let marks = ["--mark", "pass:a", "--mark", "fail:b", "--mark", "pass:c"];
    for (args, why) in [
        ([&grade[..], &marks].concat(), "--reviewer"),
        (
            [&ana[..], &["--mark", "pass:a"]].concat(),
            "needs 3 marks instead of 1",
        ),
        (
            [&ana[..], &marks[..4], &["--mark", "pass: "]].concat(),
            "criterion 3 needs a reason",
        ),
        (
            [&ana[..], &["--mark", "a"]].concat(),
            "write pass: or fail:",
        ),
        (
            [&ana[..], &["--mark", "pass|fail:REASON"]].concat(),
            "write pass: or fail:",
        ),
        (
            [&ana[..], &["--verdict", "none.json"]].concat(),
            "verdict from \"none.json\"",
        ),
        (
            [&ana[..], &["--verdict", "bad.json"]].concat(),
            "missing field `evidence`",
        ),
        (
            [&ana[..], &marks, &["--verdict", "bad.json"]].concat(),
            "cannot be used with",
        ),
        (
            [&ana[..], &marks, &["--out", "nowhere/a"]].concat(),
            "output directory",
        ),
        (
            [&ana[..], &marks, &["--attempt", "2"]].concat(),
            "was asked once",
        ),
        (
            vec!["review", "latest", "--task", "nope"],
            "no question has the ID or number \"nope\". List them with modelshot inspect latest --list",
        ),
    ] {
        let told = dir.cli(&args, false);
        assert!(told.contains(why), "{args:?}: {told}");
    }
    assert_eq!(saved(&dir), 1);

    let done = dir.cli(&[&ana[..], &marks].concat(), true);
    in_order(
        &done,
        &["Saved", "1 answer waits for a person", "--task fresh-007"],
    );
    let kept = dir.cli(&["inspect", "latest", "--task", "replay-007"], true);
    // The marks keep the order in which they were typed.
    in_order(
        &kept,
        &[
            "human · 2/3",
            "1/1",
            "\"a\"",
            "0/1",
            "\"b\"",
            "1/1",
            "\"c\"",
        ],
    );
    let verdict = r#"{"marks":[{"pass":true,"evidence":"x"},{"pass":true,"evidence":"y"},{"pass":true,"evidence":"z"}]}"#;
    let next = [
        "review",
        "latest",
        "--task",
        "fresh-007",
        "--reviewer",
        "Ana",
        "--verdict",
        "-",
    ];
    let done = dir.typed(&next, verdict, true);
    assert!(
        done.contains("No answer of the new snapshot waits"),
        "{done}"
    );
    assert!(
        dir.cli(&["review", "latest"], true)
            .contains("No answer of this snapshot waits")
    );
}

#[test]
fn an_automatic_grade_can_be_corrected_with_one_mark() {
    let dir = Workspace::new();
    dir.cli(
        &["snapshot", "--seed", "5", "--model", "mock:regressed"],
        true,
    );
    let args = ["review", "latest", "--task", "replay-001"];
    let asked = dir.cli(&args, true);
    in_order(
        &asked,
        &["deterministic · 0/1", "1. Does the answer fully satisfy"],
    );
    let mark = ["--reviewer", "Ana", "--mark", "pass:It says the same: 5"];
    let two = [&args[..], &mark, &["--mark", "fail:no"]].concat();
    assert!(
        dir.cli(&two, false)
            .contains("one criterion, so it needs one mark instead of 2")
    );
    dir.cli(&[&args[..], &mark].concat(), true);
    let kept = dir.cli(&["inspect", "latest", "--task", "replay-001"], true);
    in_order(&kept, &["human · 1/1", "\"It says the same: 5\""]);
}

#[test]
fn a_judge_reads_only_written_answers_and_says_what_still_waits() {
    let dir = Workspace::new();
    let mark = r#"{"pass":true,"evidence":"cited"}"#;
    let judge = Server::saying(&format!(r#"{{"marks":[{mark},{mark},{mark}]}}"#));
    dir.cli(&["snapshot", "--writing", "--seed", "5"], true);
    let with = [
        "--provider",
        "compatible",
        "--model",
        "j",
        "--endpoint",
        &judge.address,
    ];
    let ask = |task, success| {
        dir.cli(
            &[&["judge", "latest", "--task", task], &with[..]].concat(),
            success,
        )
    };
    let refused = ask("replay-001", false);
    in_order(
        &refused,
        &[
            "graded automatically",
            "modelshot review latest --task replay-001",
        ],
    );
    assert!(ask("nope", false).contains("no question has the ID or number \"nope\""));
    assert!(judge.requests().is_empty());
    let done = ask("replay-007", true);
    in_order(
        &done,
        &["Saved", "1 answer waits for a person", "--task fresh-007"],
    );
    assert_eq!(judge.requests().len(), 1);

    let lost = Server::saying("no verdict");
    let args = ["judge", "latest", "--task", "fresh-007", "--retries", "0"];
    let with = ["--provider", "compatible", "--model", "j", "--endpoint"];
    let args = [&args[..], &with, &[&lost.address]].concat();
    let output = dir.command(&args).output().unwrap();
    let told = String::from_utf8(output.stdout).unwrap();
    assert!(told.contains("up to 1 request\n"), "{told}");
    for command in [&["history"][..], &["inspect", "latest"]] {
        let shown = dir.cli(command, true);
        assert!(shown.contains("Failed judgment"), "{shown}");
    }
}
