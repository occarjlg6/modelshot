//! The marketplace as somebody uses it from a terminal. Every list comes from
//! the folder of this repository or from a server on this computer.
mod common;

use common::{
    Workspace,
    server::{Request, Server},
};
use modelshot_core::listing::sha256;
use modelshot_engine::catalog::OFFICIAL;
use std::fs;
use std::path::{Path, PathBuf};

const CATALOG: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../catalog");

/// A marketplace command with the list of this repository.
fn market(dir: &Workspace, args: &[&str], success: bool) -> String {
    let all = [&["marketplace"], args, &["--from", CATALOG]].concat();
    dir.cli(&all, success)
}

/// The files of the repository, as a server would send them.
fn file(request: &Request) -> (u16, String) {
    let path = request.line.trim_start_matches("GET /");
    let read = fs::read_to_string(Path::new(CATALOG).join(path));
    read.map_or((404, String::new()), |text| (200, text))
}

/// The highest version of a benchmark of this repository.
fn newest(name: &str) -> String {
    let index = fs::read_to_string(Path::new(CATALOG).join("index.json")).unwrap();
    let index: serde_json::Value = serde_json::from_str(&index).unwrap();
    let entries = index["entries"].as_array().unwrap().iter();
    let versions = entries.filter(|e| e["name"] == name);
    let number = |e: &serde_json::Value| e["version"].as_str().unwrap().parse::<u32>().unwrap();
    versions.map(number).max().unwrap().to_string()
}

fn library(dir: &Workspace) -> Vec<PathBuf> {
    let files = fs::read_dir(dir.0.join("personal/benchmarks"));
    files.map_or_else(|_| Vec::new(), |f| f.map(|e| e.unwrap().path()).collect())
}

#[test]
fn a_list_is_narrowed_by_language_and_topics() {
    let dir = Workspace::new();
    let list = |args: &[&str]| market(&dir, &[&["list"], args].concat(), true);
    let spanish = list(&["--language", "es"]);
    assert!(spanish.contains("problemas-cotidianos") && !spanish.contains("read-sql"));
    assert_eq!(list(&["--language", "ES"]), spanish);
    assert_eq!(list(&["--language", "Spanish"]), spanish);
    let one = list(&["--topic", "SQL", "--topic", "code"]);
    let row = format!("read-sql {}  ", newest("read-sql"));
    assert!(one.contains(&row) && !one.contains("read-python"));
    assert!(one.contains("\n1 benchmark\nThe list comes from the folder "));
    assert!(one.ends_with("and was read just now.\n"), "{one}");

    for (args, told) in [
        (["--language", "klingon"], "The list has English (en), "),
        (["--topic", "pyton"], "no benchmark has the topic \"pyton\""),
        (["--search", "nothing like it"], "Nothing matches."),
    ] {
        let nothing = list(&args);
        assert!(nothing.starts_with("0 benchmarks\n"), "{nothing}");
        let (nothing, told) = (nothing.to_lowercase(), told.to_lowercase());
        assert!(nothing.contains(&told), "{nothing}");
    }

    let topics = list(&["--topics"]);
    for line in ["Languages\n  English (en) · ", "\nTopics\n", "\n  sql · "] {
        assert!(topics.contains(line), "{topics}");
    }
    assert!(!list(&["--topics", "--language", "es"]).contains("sql"));
}

#[test]
fn programs_read_the_list_as_json() {
    let dir = Workspace::new();
    let json = |args: &[&str]| -> serde_json::Value {
        let args = [&["list", "--json"], args].concat();
        serde_json::from_str(&market(&dir, &args, true)).unwrap()
    };
    market(&dir, &["get", "read-sql"], true);
    let list = json(&["--topic", "sql"]);
    assert_eq!(list["from_copy"], false);
    assert!(list["source"].as_str().unwrap().ends_with("catalog"));
    let [entry] = list["benchmarks"].as_array().unwrap().as_slice() else {
        panic!("{list}")
    };
    assert_eq!(entry["name"], "read-sql");
    assert_eq!(entry["in_library"], true);
    assert_eq!(entry["questions"], 18);
    let topics = json(&["--topics", "--topic", "sql"]);
    assert_eq!(topics["languages"][0]["name"], "English");
    assert_eq!(topics["topics"].as_array().unwrap().len(), 3);
}

#[test]
fn the_last_list_answers_when_the_marketplace_does_not() {
    let dir = Workspace::new();
    let server = Server::start(|count, request| match count {
        0 => file(request),
        _ => (500, String::new()),
    });
    let from = ["--from", &server.address];
    let run = |args: &[&str], success| {
        let all = [&["marketplace"], args, &from].concat();
        let output = dir.command(&all).output().unwrap();
        assert_eq!(output.status.success(), success, "{output:?}");
        let text = |bytes| String::from_utf8(bytes).unwrap();
        (text(output.stdout), text(output.stderr))
    };
    let (_, refused) = run(&["list", "--offline"], false);
    assert!(refused.contains("no copy of this list"), "{refused}");
    assert!(server.requests().is_empty());

    let (fresh, quiet) = run(&["list"], true);
    assert!(fresh.contains("read-sql") && quiet.is_empty());
    let (copy, warning) = run(&["list"], true);
    assert_eq!(copy, fresh);
    assert!(warning.contains("returned an error"), "{warning}");
    assert!(warning.contains("This is the last list, read just now."));
    assert!(
        run(&["show", "read-sql"], true)
            .0
            .contains("Sample question")
    );
    // Nobody can download from a copy.
    let (_, failed) = run(&["get", "read-sql"], false);
    assert!(failed.contains("returned an error"), "{failed}");
    assert!(library(&dir).is_empty());

    let asked = server.requests().len();
    let (offline, quiet) = run(&["list", "--offline"], true);
    assert_eq!((offline, quiet.as_str()), (fresh, ""));
    run(&["show", "read-sql", "--offline"], true);
    assert_eq!(server.requests().len(), asked);
}

#[test]
fn a_description_is_explained_in_words() {
    let dir = Workspace::new();
    let show = market(&dir, &["show", "read-sql@1"], true);
    for text in [
        "Terms        CC-BY-4.0. Anyone may use",
        "Language     English (en)",
        "18, fixed. Every snapshot asks the same ones.",
        " easy, ",
        "Short answer. Only the final answer counts",
        "Size         24 KB",
        "In library   no",
        "never programs",
        "modelshot marketplace get read-sql@1 --from",
    ] {
        assert!(show.contains(text), "{text}: {show}");
    }
    assert!(!show.contains("moderators"), "a folder has none");

    // The public list, as an earlier visit has kept it.
    let index = fs::read_to_string(Path::new(CATALOG).join("index.json")).unwrap();
    let copy = serde_json::json!({"fetched_ms": 1_766_000_000_000_u64, "index": index});
    let name = format!("list-{}.json", &sha256(OFFICIAL.as_bytes())[..16]);
    fs::write(
        dir.0.join("personal/marketplace").join(name),
        copy.to_string(),
    )
    .unwrap();
    let show = dir.cli(&["marketplace", "show", "read-sql", "--offline"], true);
    let get = format!(
        "modelshot marketplace get read-sql@{}\n",
        newest("read-sql")
    );
    assert!(show.ends_with(&get), "{show}");
    let list = dir.cli(&["marketplace", "list", "--offline"], true);
    assert!(list.contains("The list comes from https://api.modelshot.dev/v1/ and was read "));
    assert!(list.contains(" days ago, at 2025-12-17 "), "{list}");
    // This one has no accounts, so there is nothing to sort by.
    for (sort, told) in [("rating", true), ("downloads", true), ("newest", false)] {
        let args = ["marketplace", "list", "--offline", "--sort", sort];
        let output = dir.command(&args).output().unwrap();
        assert_eq!(output.stdout, list.as_bytes());
        let notice = String::from_utf8(output.stderr).unwrap();
        let expected = notice.contains("counts no downloads or ratings, so the newest");
        assert_eq!(expected, told, "{notice}");
    }
    // Neither is there anything to sort here.
    for more in [&["--topics"][..], &["--search", "zzzz"]] {
        let args = ["marketplace", "list", "--offline", "--sort", "rating"];
        let output = dir.command(&[&args[..], more].concat()).output().unwrap();
        assert!(output.status.success() && output.stderr.is_empty());
    }
}

#[test]
fn every_question_can_be_read_before_anything_is_kept() {
    let dir = Workspace::new();
    let server = Server::start(|_, request| file(request));
    let show = |args: &[&str], success| {
        let all = [
            &["marketplace", "show"],
            args,
            &["--from", &server.address][..],
        ];
        dir.cli(&all.concat(), success)
    };
    let first = show(&["read-sql"], true);
    let more = format!("marketplace show read-sql@{} --from ", newest("read-sql"));
    assert!(first.contains(&more), "{first}");
    assert!(first.contains(" --questions\n") && !first.contains("Question 18"));
    let all = show(&["read-sql", "--questions"], true);
    assert!(all.contains("Question 18 · "), "{all}");
    assert_eq!(all.matches("  Correct answer\n").count(), 18);
    assert!(library(&dir).is_empty());
    assert!(show(&["read-sql", "--questions", "--offline"], false).contains("cannot be used with"));

    // One version is enough, and two that differ are a mistake.
    show(&["read-sql@1", "--version", "1"], true);
    for version in ["1", "7"] {
        let told = show(&["read-sql@2", "--version", version], false);
        assert!(told.contains("two versions, 2 and "), "{told}");
    }
}

#[test]
fn what_other_people_think_of_a_benchmark_is_shown() {
    let dir = Workspace::new();
    let index = fs::read_to_string(Path::new(CATALOG).join("index.json")).unwrap();
    let mut index: serde_json::Value = serde_json::from_str(&index).unwrap();
    index["accounts"] = true.into();
    let entries = index["entries"].as_array_mut().unwrap();
    entries.retain(|e| e["version"] == newest(e["name"].as_str().unwrap()).as_str());
    for entry in entries {
        let rated = u32::from(entry["name"] == "read-sql");
        entry["community"] = serde_json::json!({
            "publisher": "ana-lab", "downloads": 1234, "ratings": 12 * rated, "stars": 54 * rated,
        });
        // One has a history, and the others come from a marketplace without it.
        if rated > 0 {
            entry["added"] = "2026-12-20".into();
            entry["community"]["since"] = "2026-12-18".into();
            entry["community"]["until"] = "2026-12-22".into();
            entry["community"]["days"] = serde_json::json!([1, 0, 0, 5, 1000]);
        }
    }
    fs::create_dir(dir.0.join("shelf")).unwrap();
    fs::write(dir.0.join("shelf/index.json"), index.to_string()).unwrap();
    let run = |args: &[&str]| {
        let all = [&["marketplace"], args, &["--from", "shelf"]].concat();
        dir.cli(&all, true)
    };
    let show = run(&["show", "read-sql"]);
    for text in [
        "Published by ana-lab on GitHub\n",
        "Rating       4.5 of 5, 12 ratings\n",
        "Downloads    1,006 in the last 30 days, 1,234 in total\n",
        "Skills       filter, order-limit, distinct, join, left-join, ",
        &format!(
            "             {}▁--▁█  at most 1,000 a day, until 2026-12-22\n",
            "·".repeat(25)
        ),
        "\nA dash is a day without a download, and a dot is a day before the benchmark was published.\n",
        "Published    2026-12-18\nUpdated      2026-12-20\n",
        "Read the ratings with modelshot marketplace ratings read-sql --from ",
    ] {
        assert!(show.contains(text), "{text}: {show}");
    }
    let list = run(&["list"]);
    assert_eq!(
        list.matches(" · published 2026-12-18, updated 2026-12-20 · ")
            .count(),
        1,
        "{list}"
    );
    let row = " · 18 questions (4 easy, 9 medium, 5 hard) · English (en) · ";
    assert!(list.contains(row), "{list}");
    assert!(
        list.contains("\n    Modelshot @ana-lab · published "),
        "{list}"
    );
    let known = format!(
        "\n    4.5 of 5, 12 ratings · 1,006 downloads in the last 30 days, 1,234 in total\n    {}▁--▁█\n",
        "·".repeat(25)
    );
    assert_eq!(list.matches(&known).count(), 1, "{list}");
    let scale = "The blocks are the downloads of each of the last 30 days. A full one is 1,000 or more a day.\n";
    assert!(list.contains(scale), "{list}");
    let unknown = "\n    not rated yet · 1,234 downloads in total\n";
    let count = index["entries"].as_array().unwrap().len();
    assert_eq!(list.matches(unknown).count(), count - 1, "{list}");
    // The one with a history comes first, because the others have no number.
    let list = run(&["list", "--sort", "recent-downloads"]);
    assert!(list.starts_with("read-sql "), "{list}");
    assert_eq!(list.matches(" of 5, ").count(), 1, "{list}");
    let other = index["entries"].as_array().unwrap();
    let other = other.iter().find(|e| e["name"] != "read-sql").unwrap();
    let show = run(&["show", other["name"].as_str().unwrap()]);
    let expected = "Rating       Not rated yet\nDownloads    1,234 in total\nTerms ";
    assert!(show.contains(expected), "{show}");
}

#[test]
fn a_download_is_kept_once_and_repaired_when_it_is_damaged() {
    let dir = Workspace::new();
    let server = Server::start(|_, request| file(request));
    let get = |args: &[&str], success| {
        let all = [
            &["marketplace", "get", "read-sql"],
            args,
            &["--from", &server.address],
        ];
        dir.cli(&all.concat(), success)
    };
    // What cannot be written is refused before anybody is asked.
    assert!(get(&["--out", "missing/copy.json"], false).contains("does not exist"));
    assert!(server.requests().is_empty());

    let saved = get(&[], true);
    // Nobody has to look for the file or to import it.
    let told = "Saved Reading SQL queries (18 questions, CC-BY-4.0) to your library. The desktop app shows it under Benchmarks\n\
         Read the questions first with modelshot benchmark show read-sql --questions\n";
    assert!(saved.starts_with(told), "{saved}");
    assert!(saved.ends_with("--pack read-sql\n"), "{saved}");
    assert!(!saved.contains(".modelshot-pack"), "{saved}");
    let read = dir.cli(&["benchmark", "show", "read-sql", "--questions"], true);
    assert!(read.contains("SELECT"), "{read}");
    assert_eq!(server.requests().len(), 2);
    let run = dir.cli(
        &["snapshot", "--model", "mock:perfect", "--pack", "read-sql"],
        true,
    );
    assert!(run.contains("Saved"));

    let again = get(&[], true);
    assert!(again.contains("is already in your library"), "{again}");
    assert_eq!(server.requests().len(), 3, "only the list is read again");
    assert!(market(&dir, &["list"], true).contains("Reading SQL queries · in your library\n"));

    let [path] = library(&dir).try_into().unwrap();
    let whole = fs::read(&path).unwrap();
    fs::write(&path, &whole[..100]).unwrap();
    // A damaged copy cannot be tried, and `get` is what repairs it.
    let page = market(&dir, &["show", "read-sql"], true);
    let version = newest("read-sql");
    let repair =
        format!("Add it to your library with modelshot marketplace get read-sql@{version}");
    assert!(page.contains(&repair) && !page.contains("Try it"), "{page}");
    let repaired = get(&[], true);
    assert!(repaired.contains("was damaged") && repaired.contains(".damaged"));
    assert_eq!(fs::read(&path).unwrap(), whole);
}

#[test]
fn each_repair_keeps_the_damaged_copy_and_names_it() {
    let dir = Workspace::new();
    let get = || market(&dir, &["get", "read-sql"], true);
    get();
    let [path] = library(&dir).try_into().unwrap();
    let whole = fs::read(&path).unwrap();
    for (length, suffix) in [(100, ""), (200, "-2")] {
        fs::write(&path, &whole[..length]).unwrap();
        let repaired = get();
        let stem = path.file_stem().unwrap().to_str().unwrap();
        let name = format!("{stem}{suffix}.damaged");
        assert_eq!(
            fs::read(path.with_extension("damaged")).unwrap(),
            whole[..100]
        );
        assert_eq!(
            fs::read(path.with_file_name(&name)).unwrap(),
            whole[..length]
        );
        assert!(repaired.contains(&name), "{repaired}");
        assert_eq!(fs::read(&path).unwrap(), whole);
    }
}

#[test]
fn another_version_in_the_library_is_named() {
    let dir = Workspace::new();
    fs::create_dir(dir.0.join("shelf")).unwrap();
    let publish = |version: &str| {
        let file = format!("{version}.json");
        let mut args = vec![
            "marketplace",
            "prepare",
            "example",
            "--title",
            "Hard puzzles",
        ];
        args.extend(["--summary", "Thirty puzzles with one final answer."]);
        args.extend(["--topics", "logic", "--name", "puzzles", "--out", &file]);
        args.extend(["--version", version]);
        dir.cli(&args, true);
        dir.cli(
            &["marketplace", "accept", &file, "--catalog", "shelf"],
            true,
        );
    };
    let run = |args: &[&str]| {
        let all = [&["marketplace"], args, &["--from", "shelf"]].concat();
        dir.cli(&all, true)
    };
    publish("1");
    run(&["get", "puzzles"]);
    publish("2");
    assert!(run(&["list"]).contains("Hard puzzles · version 1 is in your library\n"));
    assert!(run(&["show", "puzzles"]).contains("In library   no, but version 1 is\n"));
    // Nobody says when the first version was new, but the list has it.
    let index = dir.0.join("shelf/index.json");
    let mut list: serde_json::Value = serde_json::from_slice(&fs::read(&index).unwrap()).unwrap();
    for entry in list["entries"].as_array_mut().unwrap() {
        let day = if entry["version"] == "1" { "01" } else { "09" };
        entry["added"] = format!("2026-10-{day}").into();
    }
    fs::write(&index, list.to_string()).unwrap();
    let dated = " · published 2026-10-01, updated 2026-10-09 · ";
    assert!(run(&["list"]).contains(dated));
    let dated = "Published    2026-10-01\nUpdated      2026-10-09\n";
    assert!(run(&["show", "puzzles"]).contains(dated));
    assert!(!run(&["show", "puzzles@1"]).contains("Updated"));
    let second = run(&["get", "puzzles"]);
    assert!(second.ends_with("--pack puzzles\n"));
    let told = "\npuzzles means this benchmark from now on. The earlier one is puzzles@1\n";
    assert!(second.contains(told), "{second}");
    // The name alone means the highest version.
    assert!(run(&["get", "puzzles@1"]).ends_with("--pack puzzles@1\n"));
}

#[test]
fn earlier_authors_and_terms_are_told_before_and_after_it_is_shared() {
    let dir = Workspace::new();
    let get = ["get", "read-sql@1", "--out", "sql.modelshot-pack"];
    market(&dir, &get, true);
    let prepare = |file: &str, more: &[&str]| {
        let args = [
            "marketplace",
            "prepare",
            file,
            "--title",
            " SQL again ",
            "--summary",
            "Reading queries once more. ",
            "--topics",
            "sql",
            "--author",
            "Bob",
        ];
        dir.cli(&[&args, more].concat(), true)
    };
    let free = ["--terms", "CC0-1.0", "--out", "again.json"];
    let told = prepare("sql.modelshot-pack", &free);
    assert!(!told.contains("without conditions"), "{told}");
    for warning in [
        "Check before you share it: the file already names the author “Modelshot”, who stays",
        "Check before you share it: the file already has the terms “CC-BY-4.0”. They still apply",
    ] {
        assert!(told.contains(warning), "{told}");
    }

    // A mark that some editors add is no part of the file.
    let text = fs::read_to_string(dir.0.join("again.json")).unwrap();
    fs::write(dir.0.join("again.json"), format!("\u{feff}{text}")).unwrap();
    let accept = ["marketplace", "accept", "again.json", "--catalog", "shelf"];
    assert!(dir.cli(&accept, false).contains("Create this folder first"));
    let index = ["marketplace", "index", "--catalog", "shelf"];
    assert!(dir.cli(&index, false).contains("Create this folder first"));
    fs::create_dir(dir.0.join("shelf")).unwrap();
    dir.cli(&accept, true);
    let kept = dir.0.join("shelf/listings/read-sql@1.json");
    assert_eq!(fs::read_to_string(&kept).unwrap(), text);
    fs::write(kept, format!("\u{feff}{text}")).unwrap();
    dir.cli(&[&index[..], &["--check"]].concat(), true);
    assert!(dir.cli(&index, true).contains("was up to date"));
    let show = |more: &[&str]| {
        let args = ["marketplace", "show", "read-sql", "--from", "shelf"];
        dir.cli(&[&args, more].concat(), true)
    };
    let [short, long] = [show(&[]), show(&["--questions"])];
    for shown in [&short, &long] {
        assert!(!shown.contains("without conditions"), "{shown}");
        for line in [
            "Author       Bob · earlier author: Modelshot\n",
            "Terms        CC0-1.0. The earlier terms still apply: CC-BY-4.0\n",
        ] {
            assert!(shown.contains(line), "{line}: {shown}");
        }
    }
    // A list from before says nothing about it, and the file does.
    let path = dir.0.join("shelf/index.json");
    let mut old: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let entry = old["entries"][0].as_object_mut().unwrap();
    assert!(entry.remove("earlier_author").is_some() && entry.remove("earlier_terms").is_some());
    fs::write(&path, old.to_string()).unwrap();
    assert_eq!(show(&["--questions"]), long);

    // Terms that let nobody else use it are repeated, too.
    dir.cli(
        &["benchmark", "new", "--example", "--out", "mine.json"],
        true,
    );
    let sheet = fs::read_to_string(dir.0.join("mine.json")).unwrap();
    for (terms, warning) in [
        ("Private", "the file says “Private” about its terms."),
        (
            "All rights reserved",
            "the file already has the terms “All rights reserved”.",
        ),
    ] {
        let name = terms.replace(' ', "-");
        let sheet = sheet
            .replace("\"Private\"", &format!("\"{terms}\""))
            .replace("Everyday questions", &name);
        fs::write(dir.0.join("mine.json"), sheet).unwrap();
        dir.cli(&["benchmark", "save", "mine.json"], true);
        let told = prepare(&name, &["--dry-run"]);
        assert!(told.contains(warning), "{told}");
    }
    // Nothing is left to say about a file with terms that others can use.
    let args = ["--author", "Modelshot", "--dry-run"];
    let told = dir.cli(
        &[
            &[
                "marketplace",
                "prepare",
                "sql.modelshot-pack",
                "--title",
                "SQL",
                "--summary",
                "Reading queries once more.",
                "--topics",
                "sql",
            ],
            &args[..],
        ]
        .concat(),
        true,
    );
    assert!(!told.contains("Check before"), "{told}");
}

#[test]
fn a_benchmark_of_ones_own_keeps_its_name() {
    let dir = Workspace::new();
    fs::write(dir.0.join("rows.csv"), "One?,1\n").unwrap();
    let args = [
        "benchmark",
        "new",
        "--from",
        "rows.csv",
        "--name",
        "Read-SQL",
    ];
    dir.cli(&args, true);
    let refused = market(&dir, &["get", "read-sql@1"], false);
    assert!(
        refused.contains("another benchmark called Read-SQL v1"),
        "{refused}"
    );
    assert!(refused.contains("--out FILE") && refused.contains("--keep-both"));
    assert_eq!(library(&dir).len(), 1);
    market(&dir, &["get", "read-sql@1", "--out", "sql.json"], true);
    market(&dir, &["get", "read-sql@1", "--keep-both"], true);
    assert_eq!(library(&dir).len(), 2);
}

#[test]
fn what_cannot_be_used_says_why_and_what_to_do() {
    let dir = Workspace::new();
    let changed = Server::start(|_, request| {
        let (code, text) = file(request);
        (code, text.replace("SELECT", "select"))
    });
    let get = ["marketplace", "get", "read-sql", "--from", &changed.address];
    let refused = dir.cli(&get, false);
    assert!(
        refused.contains("tell whoever runs the marketplace"),
        "{refused}"
    );
    assert!(!refused.contains("Refresh") && library(&dir).is_empty());

    // Everything on this list needs a later version of the program.
    fs::create_dir(dir.0.join("later")).unwrap();
    let list = serde_json::json!({"schema": 1, "entries": [{"name": "new"}]});
    fs::write(dir.0.join("later/index.json"), list.to_string()).unwrap();
    let list = dir.cli(&["marketplace", "list", "--from", "later"], true);
    assert!(
        list.starts_with("0 benchmarks\n1 benchmark needs a newer version of Modelshot\n"),
        "{list}"
    );
}

#[test]
fn preparing_says_everything_that_is_missing_and_can_only_check() {
    let dir = Workspace::new();
    let summary = "Thirty puzzles with one final answer.";
    let prepare = |args: &[&str], success| {
        let all = [
            &["marketplace", "prepare", "example", "--summary", summary],
            args,
        ]
        .concat();
        dir.cli(&all, success)
    };
    let wrong = ["--title", "No", "--topics", "c++, logic", "--terms", "GPL"];
    let out = ["--out", "sent.json"];
    let told = prepare(&[&wrong[..], &out].concat(), false);
    for text in [
        "--title  ",
        "Not usable: \"c++\".",
        "CC0-1.0 · ",
        "Nothing was saved",
    ] {
        assert!(told.contains(text), "{text}: {told}");
    }
    let good = [
        "--title",
        "Hard puzzles",
        "--topics",
        "Logic, Everyday life",
    ];
    let refused = prepare(
        &[&good[..], &["--out", "missing/sent.json"]].concat(),
        false,
    );
    assert!(refused.contains("\"missing\" does not exist"), "{refused}");
    // The file holds JSON, whatever its name says.
    let refused = prepare(&[&good[..], &["--out", "sent.pdf"]].concat(), false);
    assert!(refused.contains("such as \"sent.json\""), "{refused}");
    let unseen = ["--title", "Puzzles\u{200b}", "--topics", "logic"];
    let refused = prepare(&[&unseen[..], &out].concat(), false);
    assert!(
        refused.contains("--title  Give it a title without spaces at its ends or invisible"),
        "{refused}"
    );
    let checked = prepare(&[&good[..], &["--dry-run"], &out].concat(), true);
    assert!(checked.contains("nothing was saved"), "{checked}");
    // The benchmark already names its author and its terms.
    assert!(checked.contains("· logic, everyday-life · by Copyright 2025 Google LLC"));
    assert!(checked.contains("Terms · CC-BY-4.0. Anyone may use"));
    assert!(!dir.0.join("sent.json").exists());
    prepare(&[&good[..], &out].concat(), true);
    assert!(dir.0.join("sent.json").is_file());

    let key = concat!("sk", "-abcdefghij0123456789abcd");
    let secret = ["--title", key, "--topics", "logic", "--dry-run"];
    let refused = prepare(&secret, false);
    assert!(refused.contains("looks like an API key") && !refused.contains(key));

    fs::create_dir(dir.0.join("shelf")).unwrap();
    let pack = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/bbeh-30.modelshot-pack"
    );
    let accept = ["marketplace", "accept", pack, "--catalog", "shelf"];
    assert!(dir.cli(&accept, false).contains("marketplace prepare"));
}

#[test]
fn a_wrong_place_is_blamed_on_the_setting_that_has_it() {
    let dir = Workspace::new();
    let list = ["marketplace", "list"];
    let typed = dir.cli(
        &[&list[..], &["--from", "http://example.test"]].concat(),
        false,
    );
    assert!(typed.contains("http://127.0.0.1:8000"), "{typed}");
    assert!(!typed.contains("MODELSHOT_MARKETPLACE"));
    let output = dir
        .command(&list)
        .env("MODELSHOT_MARKETPLACE", "http://example.test")
        .output()
        .unwrap();
    let told = String::from_utf8(output.stderr).unwrap();
    assert!(!output.status.success() && told.contains("MODELSHOT_MARKETPLACE must be"));
}
