//! Writing, checking, reading and keeping benchmarks of one's own.
mod common;

use common::Workspace;
use modelshot_core::{
    bench::Pack,
    study::{Record, digest},
};
use serde_json::{Value, json, value::RawValue};
use std::{fs, path::Path};

fn json_of(dir: &Workspace, name: &str) -> Value {
    serde_json::from_slice(&fs::read(dir.0.join(name)).unwrap()).unwrap()
}

/// Everything that the library folder holds.
fn library(dir: &Workspace) -> Vec<String> {
    let Ok(files) = fs::read_dir(dir.0.join("personal/benchmarks")) else {
        return Vec::new();
    };
    let mut names: Vec<String> = files
        .map(|f| f.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

/// Standard output and standard error of a command that fails.
fn refused(dir: &Workspace, args: &[&str]) -> (String, String) {
    let output = dir.command(args).output().unwrap();
    assert_eq!(output.status.code(), Some(1), "{args:?}: {output:?}");
    (
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap(),
    )
}

fn holds(text: &str, wanted: &[&str]) {
    for part in wanted {
        assert!(text.contains(part), "{part:?} is missing in:\n{text}");
    }
}

#[test]
fn a_benchmark_is_written_in_a_sheet_checked_saved_and_asked() {
    let dir = Workspace::new();
    let list = dir.cli(&["benchmark", "list"], true);
    holds(
        &list,
        &[
            "quick · 12 questions",
            "example · BIG-Bench Extra Hard · 30 questions",
            "Your library is empty",
        ],
    );

    let wrote = dir.cli(&["benchmark", "new", "--out", "quiz"], true);
    holds(
        &wrote,
        &["Wrote \"quiz.json\"", "3 problems to fix before saving"],
    );
    let (gaps, error) = refused(&dir, &["benchmark", "check", "quiz.json"]);
    assert_eq!(
        gaps,
        "Name: Give the benchmark a name.\nQuestion 1, question: Write the question.\nQuestion 1, answer: Add the correct answer.\n"
    );
    holds(&error, &["3 problems to fix before saving"]);
    refused(&dir, &["benchmark", "save", "quiz.json"]);
    assert!(library(&dir).is_empty());

    let mut sheet = json_of(&dir, "quiz.json");
    sheet["name"] = "Historia de España".into();
    sheet["questions"][0]["question"] = json!(["Read this.", "Who painted Las meninas?"]);
    sheet["questions"][0]["answer"] = "Velázquez.".into();
    fs::write(dir.0.join("quiz.json"), sheet.to_string()).unwrap();
    let ready = dir.cli(&["benchmark", "check", "quiz.json"], true);
    holds(
        &ready,
        &[
            "Name: It is saved as Historia-de-Espana.",
            "Nothing is missing · Historia-de-Espana v1 · 1 question · fixed",
        ],
    );
    assert!(library(&dir).is_empty());
    let saved = dir.cli(&["benchmark", "save", "quiz.json"], true);
    holds(
        &saved,
        &[
            "modelshot snapshot --pack Historia-de-Espana\n",
            "Start the next version with modelshot benchmark edit Historia-de-Espana --out SHEET, which keeps the ID",
        ],
    );
    assert_eq!(library(&dir).len(), 1);

    // The same one again is no mistake, and another one needs a version.
    holds(
        &dir.cli(&["benchmark", "save", "quiz.json"], true),
        &["Already in your library"],
    );
    sheet["questions"][0]["answer"] = "Goya".into();
    fs::write(dir.0.join("quiz.json"), sheet.to_string()).unwrap();
    holds(
        &refused(&dir, &["verify", "quiz.json"]).1,
        &["modelshot benchmark check quiz.json"],
    );
    let (gaps, _) = refused(&dir, &["benchmark", "save", "quiz.json"]);
    holds(
        &gaps,
        &[
            "Your library already has this version",
            "The next free one is 2, and modelshot benchmark save quiz.json --next-version takes it.",
        ],
    );
    assert_eq!(library(&dir).len(), 1);
    let next = ["benchmark", "save", "quiz.json", "--next-version"];
    holds(&dir.cli(&next, true), &["Historia-de-Espana v2"]);
    // The same command again makes no third version of the same questions.
    holds(
        &dir.cli(&next, true),
        &["Already in your library · Historia-de-Espana v2"],
    );
    assert_eq!(library(&dir).len(), 2);
    let list = dir.cli(
        &["benchmark", "list", "--search", "espana 1 question"],
        true,
    );
    holds(
        &list,
        &[
            "  Historia-de-Espana · v2 · 1 question · fixed",
            "  Historia-de-Espana@1 · v1",
        ],
    );
    assert!(!list.contains("quick"));

    let args = [
        "snapshot",
        "--model",
        "mock:perfect",
        "--pack",
        "Historia-de-Espana@1",
        "--out",
        "run.modelshot",
    ];
    dir.cli(&args, true);
    holds(
        &dir.cli(&["inspect", "run.modelshot"], true),
        &["Velázquez", "End your reply with one line"],
    );
}

#[test]
fn rows_of_a_spreadsheet_become_questions_and_say_what_is_left_out() {
    let dir = Workspace::new();
    let rows = "\u{feff}question;answer;why\nCapital of France?;Paris;It is.\nHalf;\na;b;c;d;e\n2, 3 or 5?;5\n";
    fs::write(dir.0.join("Capitals.csv"), rows).unwrap();
    let told = [
        "2 questions found",
        "1 line with too many columns left out",
        "1 line without a question or an answer is left out: “Half”",
        "   1 · Capital of France? · Paris\n   2 · 2, 3 or 5? · 5\n",
        "Capitals v1 · 2 questions · fixed",
    ];
    for args in [
        &["benchmark", "check", "Capitals.csv"][..],
        &["benchmark", "new", "--from", "Capitals.csv", "--dry-run"],
    ] {
        let shown = dir.cli(args, true);
        holds(&shown, &told);
        assert!(library(&dir).is_empty());
    }
    holds(
        &dir.cli(&["benchmark", "new", "--from", "Capitals.csv"], true),
        &told,
    );
    fs::write(
        dir.0.join("Options.csv"),
        "My quiz;;\nquestion;answer;options\nCapital of France?;Paris;Paris or Rome\n",
    )
    .unwrap();
    holds(
        &dir.cli(&["benchmark", "check", "Options.csv"], true),
        &[
            "1 question found",
            "The column “options” is read as the reason and not sent to the model.",
            "1 line without a question or an answer is left out: “My quiz”",
        ],
    );
    // Another try says the same as the command itself.
    for args in [
        &["benchmark", "check", "Capitals.csv"][..],
        &["benchmark", "new", "--from", "Capitals.csv", "--dry-run"],
        &["benchmark", "new", "--from", "Capitals.csv"],
    ] {
        let again = dir.cli(args, true);
        holds(&again, &["Already in your library · Capitals v1"]);
        assert!(!again.contains("left before"), "{again}");
    }
    fs::write(dir.0.join("other.csv"), "Prompt,Expected answer\nOne?,1\n").unwrap();
    let args = [
        "benchmark",
        "new",
        "--from",
        "other.csv",
        "--name",
        "Capitals",
    ];
    let (gaps, _) = refused(&dir, &args);
    holds(
        &gaps,
        &[
            "1 question found\n   1 · One? · 1\n",
            "Add --next-version to modelshot benchmark new to take 2, or give another --name",
        ],
    );
    let read = [
        "benchmark",
        "show",
        "Capitals",
        "--question",
        "1",
        "--field",
    ];
    let field = |name| dir.cli(&[&read[..], &[name]].concat(), true);
    assert_eq!(field("answer"), "Paris");
    assert_eq!(field("explanation"), "It is.");
    assert!(field("question").ends_with("The answer is: X"));

    // More of them, judged by a person, from a program.
    let essays: String = (0..60)
        .map(|n| format!("Write about {n}\tNames {n}\n"))
        .collect();
    let args = [
        "benchmark",
        "new",
        "--from",
        "-",
        "--rule",
        "written",
        "--name",
        "Essays",
    ];
    let made = dir.typed(&args, &essays, true);
    holds(
        &made,
        &[
            "60 questions found",
            "The first 50 are added",
            "   5 · Write about 4 · Names 4\nAnd 45 more.\n",
            "Essays v1 · 50 questions",
        ],
    );
    let one = dir.cli(&["benchmark", "show", "Essays", "--question", "50"], true);
    holds(&one, &["Criteria\n    • Names 49\n"]);

    // Further rows for a benchmark that exists, in one step.
    let args = ["benchmark", "edit", "Capitals", "--from", "-"];
    let more = dir.typed(&args, "Capital of Italy?\tRome", true);
    holds(
        &more,
        &[
            "1 question found\n   3 · Capital of Italy? · Rome\n",
            "Capitals v2 · 3 questions",
        ],
    );
    let (_, full) = refused(
        &dir,
        &["benchmark", "edit", "Essays", "--from", "Capitals.csv"],
    );
    holds(&full, &["up to 50 questions"]);

    fs::write(dir.0.join("book.xlsx"), "PK").unwrap();
    fs::write(dir.0.join("empty.csv"), "only text\n").unwrap();
    let words = "Word,Question,Answer\nbank,Is it a noun?,yes\n";
    fs::write(dir.0.join("words.csv"), words).unwrap();
    let wide = "Question,Answer,Why,Level\nOne?,1,Yes,2\nTwo?,2,Yes,2\n";
    fs::write(dir.0.join("wide.csv"), wide).unwrap();
    fs::write(dir.0.join("program.csv"), b"\x7fELF\0\0,1\n").unwrap();
    for (file, why) in [
        (
            "book.xlsx",
            "Save the spreadsheet as CSV and run modelshot benchmark new --from FILE.csv",
        ),
        ("empty.csv", "Every line needs a question and its answer"),
        // Nobody can tell whether a text belongs to the question.
        ("words.csv", "no question is left. Keep only three columns"),
        (
            "wide.csv",
            "no question is left. Keep only three columns: the question,",
        ),
        ("absent.csv", "modelshot: there is no file \"absent.csv\"\n"),
        (
            "program.csv",
            "\"program.csv\". This file is not plain text",
        ),
    ] {
        let (_, error) = refused(&dir, &["benchmark", "new", "--from", file]);
        holds(&error, &[why]);
    }
    let (told, _) = refused(&dir, &["benchmark", "check", "wide.csv"]);
    holds(&told, &["\n2 lines with too many columns left out."]);
    // A number for each question is left out, and the terminal says so. The
    // headings can put the answer first, and a tab can stand in a sentence.
    for (rows, told) in [
        (
            "No,Question,Answer\n1,One?,1\n",
            "\nThe first column, “No”, is left out. If the questions need it, write it into them.\n",
        ),
        ("Respuesta;Pregunta\nUno;One?\n", "\n   1 · One? · Uno\n"),
        (
            "What is a\tb?, ab\nWhat is c\td?, cd\nOne?, 1\n",
            "3 questions found\n",
        ),
    ] {
        fs::write(dir.0.join("some.csv"), rows).unwrap();
        let shown = dir.cli(&["benchmark", "check", "some.csv"], true);
        holds(&shown, &[told]);
        assert_eq!(shown.contains("left out"), rows.starts_with("No"));
    }
    let unnamed = dir.typed(&["benchmark", "new", "--from", "-"], "One?,1", false);
    holds(&unnamed, &["Name the benchmark with --name"]);
    // A run says what they are, too.
    for file in ["Capitals.csv", "book.xlsx"] {
        let (_, error) = refused(&dir, &["snapshot", "--pack", file, "--dry-run"]);
        holds(&error, &["modelshot benchmark new --from FILE"]);
    }
}

#[test]
fn an_edit_makes_a_new_version_and_leaves_the_first_one() {
    let dir = Workspace::new();
    let part = dir.cli(
        &[
            "benchmark",
            "edit",
            "example",
            "--only",
            "1-2, spatial_reasoning-7",
            "--name",
            "Part",
        ],
        true,
    );
    holds(
        &part,
        &[
            "The new version leaves out 27 questions.",
            "Part v2 · 3 questions",
        ],
    );
    let shown = dir.cli(&["benchmark", "show", "Part"], true);
    holds(
        &shown,
        &[
            "Manual selection or edit from SHA-256 e454d16f",
            "sampling seed 42",
            "Checked by Short answer 3",
            "   3 · You have been given",
            "spatial_reasoning-7",
        ],
    );

    // A sheet that nobody changed holds the same questions. Only the rule for
    // short answers is the present one.
    let written = dir.cli(&["benchmark", "edit", "example", "--out", "all.json"], true);
    holds(&written, &["The earlier version keeps BBEH v1."]);
    let sheet = json_of(&dir, "all.json");
    assert_eq!(sheet["questions"].as_array().unwrap().len(), 30);
    dir.cli(&["benchmark", "save", "all.json"], true);
    dir.cli(
        &["benchmark", "export", "BBEH-Modelshot-30", "--out", "copy"],
        true,
    );
    dir.cli(
        &[
            "benchmark",
            "export",
            "example",
            "--out",
            "first.modelshot-pack",
        ],
        true,
    );
    let (copy, first) = (
        json_of(&dir, "copy.modelshot-pack"),
        json_of(&dir, "first.modelshot-pack"),
    );
    let asked = |pack: &Value| {
        let families = pack["families"].as_array().unwrap().iter();
        let asked = families.map(|f| f["variants"].clone());
        asked.collect::<Vec<_>>()
    };
    assert_eq!(asked(&copy), asked(&first));
    for (file, name, rule) in [
        ("copy", "Checked by Short answer 30", "short_v1"),
        ("first", "Checked by Short answer (BBEH v1) 30", "bbeh_v1"),
    ] {
        let file = format!("{file}.modelshot-pack");
        holds(&dir.cli(&["benchmark", "show", &file], true), &[name]);
        let families = json_of(&dir, &file)["families"].clone();
        for family in families.as_array().unwrap() {
            assert_eq!(family["rubric"], json!({"type": rule}));
        }
    }
    let first_rule = ["benchmark", "check", "first.modelshot-pack"];
    holds(
        &dir.cli(&first_rule, true),
        &["Note · 30 questions use BBEH v1, the first rule for short answers."],
    );
    // The present rule is a reason for a new version, and only once.
    holds(
        &dir.cli(&["benchmark", "edit", "example"], true),
        &["Already in your library · BBEH-Modelshot-30 v2"],
    );
    assert_eq!(copy["manifest"]["ids"], first["manifest"]["ids"]);
    assert_eq!(
        (&copy["version"], &first["version"]),
        (&json!("2"), &json!("1"))
    );
    let made = dir.cli(&["benchmark", "show", "copy.modelshot-pack"], true);
    assert!(!made.contains("Made from"), "{made}");

    // Several versions of each question, and only the first of them again.
    dir.cli(
        &[
            "benchmark",
            "edit",
            "Part",
            "--only",
            "1",
            "--rotating",
            "--out",
            "turns.json",
        ],
        true,
    );
    let mut turns = json_of(&dir, "turns.json");
    let versions = turns["questions"][0]["versions"].as_array_mut().unwrap();
    assert_eq!(versions.len(), 3);
    versions[1] = json!({"question": "Two?", "answer": "2"});
    versions[2] = json!({"question": "Three?", "answer": "3"});
    fs::write(dir.0.join("turns.json"), turns.to_string()).unwrap();
    holds(
        &dir.cli(&["benchmark", "save", "turns.json"], true),
        &["Part v3 · 1 question · rotating"],
    );
    let question = ["benchmark", "show", "Part", "--question", "1"];
    holds(
        &dir.cli(&question, true),
        &["  Version 1\n", "  Version 3\n    Three?"],
    );
    let (_, error) = refused(&dir, &[&question[..], &["--field", "answer"]].concat());
    holds(&error, &["question 1 has 3 versions"]);
    let third = [
        &question[..],
        &["--field", "answer", "--version-of-question", "3"],
    ]
    .concat();
    assert_eq!(dir.cli(&third, true), "3");
    // Rows have one version of each question, and only a sheet takes the others.
    fs::write(dir.0.join("rows.csv"), "One?,1\n").unwrap();
    for args in [
        &["benchmark", "edit", "Part", "--from", "rows.csv"][..],
        &["benchmark", "edit", "Part@2", "--rotating"],
        &["benchmark", "new", "--from", "rows.csv", "--rotating"],
        &["benchmark", "new", "--example", "--rotating", "--dry-run"],
    ] {
        let (shown, error) = refused(&dir, args);
        assert!(!shown.contains("Write the question"), "{shown}");
        holds(&error, &["at least 3 versions. Add --out quiz.json"]);
    }
    let fixed = dir.cli(&["benchmark", "edit", "Part", "--fixed"], true);
    holds(
        &fixed,
        &["2 other versions left out", "Part v4 · 1 question · fixed"],
    );
    holds(
        &dir.cli(&["benchmark", "show", "Part"], true),
        &["Made from  Part v3 of your library"],
    );

    for (args, why) in [
        (
            &["benchmark", "edit", "Part"][..],
            "this would change nothing",
        ),
        (
            &["benchmark", "edit", "Part", "--fixed", "--only", "1"],
            "this would change nothing",
        ),
        (
            &[
                "benchmark",
                "edit",
                "Part@3",
                "--rotating",
                "--name",
                "Part",
            ],
            "this would change nothing",
        ),
        (
            &["benchmark", "edit", "quick", "--out", "a.json"],
            "are generated",
        ),
        (
            &["benchmark", "edit", "example", "--only", "0-3"],
            "which has 30 questions",
        ),
        (
            &["benchmark", "edit", "example", "--only", "none"],
            "there is no question \"none\"",
        ),
        (
            &["benchmark", "edit", "example", "--out", "all.json"],
            "already exists",
        ),
        (
            &["benchmark", "edit", "example", "--out", "a.csv"],
            "Use a name such as \"a.json\"",
        ),
    ] {
        holds(&refused(&dir, args).1, &[why]);
    }
    assert!(!dir.0.join("a.json").exists());
}

#[test]
fn a_reply_gets_the_real_grade_and_the_reason() {
    let dir = Workspace::new();
    let sheet = json!({"name": "Mix", "questions": [
        {"question": "Where?", "rule": "json", "answer": {"city": "Paris", "n": 3}},
        {"question": "Who?", "answer": "Carla"},
        {"question": "Say hi", "rule": "exact", "answer": "hi"},
        {"question": "Why?", "rule": "written", "criteria": ["Says why"]},
        {"question": "Not finished"},
        {"question": "How many?", "answer": "1,234"},
    ]});
    fs::write(dir.0.join("mix.json"), sheet.to_string()).unwrap();
    let args = |question, answer| {
        [
            "benchmark",
            "try",
            "mix.json",
            "--question",
            question,
            "--answer",
            answer,
        ]
    };
    for (question, answer) in [
        ("1", r#"{"n": 3, "city": "Paris"}"#),
        ("question-2", "Let me think.\nThe answer is: **carla**."),
        ("2", "Anna is the oldest.\n\n**Final answer**\nCarla"),
        ("3", "hi"),
    ] {
        holds(
            &dir.cli(&args(question, answer), true),
            &["Correct. Full credit."],
        );
    }
    for (question, answer, told) in [
        (
            "1",
            r#"{"n": 3, "city": "Rome"}"#,
            "2 of 3 points. city should be \"Paris\".",
        ),
        ("1", "Paris", "No credit. It must be one JSON object"),
        ("2", "Anna", "No credit. The final answer differs."),
        (
            "2",
            "The answer is Carla. Wait, Anna.",
            "No credit. The reply gives more than one final answer.",
        ),
        (
            "2",
            "The oldest of the three is Carla",
            "or end with “The answer is: …”",
        ),
        ("3", "Hi", "No credit. The text differs"),
    ] {
        let (shown, error) = refused(&dir, &args(question, answer));
        holds(&shown, &[told]);
        holds(&error, &["does not get full credit"]);
    }
    for (question, why) in [
        ("4", "Its criteria are in the field criteria of the sheet"),
        ("5", "modelshot benchmark check mix.json\n"),
        ("6", "cannot be used as it is written"),
        ("7", "from 1 to 6"),
    ] {
        holds(&refused(&dir, &args(question, "x")).1, &[why]);
    }
    // The name of a file from somebody else can hold a command of its own.
    #[cfg(unix)]
    {
        let essay = json!({"name": "Essay", "questions": [sheet["questions"][3]]});
        fs::write(dir.0.join("essay.json"), essay.to_string()).unwrap();
        dir.cli(&["benchmark", "save", "essay.json"], true);
        let [open, done] = ["x$(id).json", "x$(id).modelshot-pack"];
        fs::copy(dir.0.join("mix.json"), dir.0.join(open)).unwrap();
        dir.cli(&["benchmark", "export", "Essay", "--out", done], true);
        for (file, question, command) in [
            (open, "5", "benchmark check 'x$(id).json'\n"),
            (
                done,
                "1",
                "benchmark show 'x$(id).modelshot-pack' --question 1\n",
            ),
        ] {
            let mut args = args(question, "x");
            args[2] = file;
            holds(&refused(&dir, &args).1, &[command]);
        }
        let essay = essay.to_string().replace("Essay", "-e");
        fs::write(dir.0.join("essay.json"), essay).unwrap();
        dir.cli(&["benchmark", "save", "essay.json"], true);
        let args = [&args("1", "x")[..2], &args("1", "x")[3..], &["--", "-e"]];
        let (_, error) = refused(&dir, &args.concat());
        assert!(!error.contains(" show -e"), "{error}");
        holds(&error, &["benchmark show ", " --question 1\n"]);
    }
    // The rule of an older benchmark says what it accepts.
    let (shown, _) = refused(
        &dir,
        &[
            "benchmark",
            "try",
            "example",
            "--question",
            "11",
            "--answer",
            "**The answer is:** clementine",
        ],
    );
    holds(
        &shown,
        &[
            " · Short answer (BBEH v1)\nNo credit.",
            "BBEH v1 is the first rule for short answers.",
        ],
    );
    let missing = [
        "benchmark",
        "try",
        "mix.json",
        "--question",
        "2",
        "--answer-file",
        "absent",
    ];
    holds(&refused(&dir, &missing).1, &["there is no file \"absent\""]);
    let piped = [
        "benchmark",
        "try",
        "mix.json",
        "--question",
        "3",
        "--answer-file",
        "-",
    ];
    dir.typed(&piped, "hi\n", true);
    dir.typed(&piped, "hi\n\n", false);
    holds(
        &dir.cli(
            &[
                "benchmark",
                "try",
                "example",
                "--question",
                "11",
                "--answer",
                "clementine",
            ],
            true,
        ),
        &["Correct"],
    );
}

#[test]
fn a_file_of_somebody_else_is_read_and_checked_before_it_is_added() {
    let dir = Workspace::new();
    dir.cli(&["benchmark", "new", "--example"], true);
    dir.cli(
        &[
            "benchmark",
            "export",
            "Everyday-questions",
            "--out",
            "theirs",
        ],
        true,
    );
    let file = "theirs.modelshot-pack";
    fs::remove_dir_all(dir.0.join("personal")).unwrap();

    let shown = dir.cli(
        &["benchmark", "show", file, "--questions", "--hide-answers"],
        true,
    );
    holds(
        &shown,
        &[
            "Author     Local author",
            "Not in your library",
            "Who is the youngest?",
        ],
    );
    assert!(
        !shown.contains("Carla are older") && !shown.contains("Why it is right"),
        "{shown}"
    );
    holds(
        &dir.cli(&["benchmark", "show", file, "--question", "2"], true),
        &["Dolphins breathe air"],
    );
    let checked = dir.cli(&["benchmark", "check", file], true);
    holds(
        &checked,
        &[
            "This benchmark can be used · Everyday-questions v1",
            "(verified)",
        ],
    );
    assert!(library(&dir).is_empty());
    holds(
        &dir.cli(&["benchmark", "add", file], true),
        &["Saved to your library"],
    );
    holds(
        &dir.cli(&["benchmark", "add", file], true),
        &["Already in your library"],
    );
    assert_eq!(library(&dir).len(), 1);

    // Another one that calls itself the same.
    dir.cli(
        &[
            "benchmark",
            "new",
            "--example",
            "--no-finish",
            "--out",
            "other.json",
        ],
        true,
    );
    let home = |command: &mut std::process::Command| {
        command.env("MODELSHOT_HOME", dir.0.join("another"));
        assert!(command.output().unwrap().status.success());
    };
    home(&mut dir.command(&["benchmark", "save", "other.json"]));
    home(&mut dir.command(&[
        "benchmark",
        "export",
        "Everyday-questions",
        "--out",
        "other",
    ]));
    let (_, error) = refused(&dir, &["benchmark", "add", "other.modelshot-pack"]);
    holds(
        &error,
        &[
            "another benchmark called Everyday-questions v1",
            "--keep-both",
        ],
    );
    let both = dir.cli(
        &["benchmark", "add", "other.modelshot-pack", "--keep-both"],
        true,
    );
    // Only the file says which of the two somebody means, whatever its time.
    holds(
        &both,
        &[
            "\n2 different benchmarks of your library are called Everyday-questions v1 now. Only the file says which one you mean:\n  ",
        ],
    );
    let all: Value = serde_json::from_str(&dir.cli(
        &["benchmark", "list", "--json", "--search", "everyday"],
        true,
    ))
    .unwrap();
    let paths = [0, 1].map(|i| all[i]["path"].as_str().unwrap());
    for (i, path) in paths.into_iter().enumerate() {
        assert_eq!(all[i]["pack"], path);
        holds(&both, &[path]);
        dir.cli(&["benchmark", "show", path], true);
    }
    for name in ["Everyday-questions", "everyday-questions@1"] {
        for command in [
            &["benchmark", "show"][..],
            &["benchmark", "check"],
            &["benchmark", "edit", "--only", "1"],
            &["snapshot", "--pack"],
        ] {
            let (_, error) = refused(&dir, &[command, &[name]].concat());
            let told = format!("{name:?} means 2 different benchmarks of your library. Give the");
            holds(&error, &[&told, paths[0], paths[1]]);
        }
    }

    // What is wrong with a file has a place, and nothing is added.
    let mut broken = json_of(&dir, file);
    broken["families"][1]["variants"][0]["reference"] = "".into();
    fs::write(dir.0.join("broken.json"), broken.to_string()).unwrap();
    let (gaps, error) = refused(&dir, &["benchmark", "check", "broken.json"]);
    assert_eq!(gaps, "Question 2, answer: Add the correct answer.\n");
    holds(&error, &["could not read \"broken.json\""]);
    refused(&dir, &["benchmark", "add", "broken.json"]);
    assert_eq!(library(&dir).len(), 2);
    fs::copy(
        dir.0.join("broken.json"),
        dir.0.join("personal/benchmarks/broken.modelshot-pack"),
    )
    .unwrap();
    holds(
        &dir.cli(&["benchmark", "list"], true),
        &["\"broken.modelshot-pack\" cannot be used · "],
    );
    holds(
        &refused(&dir, &["inspect", file]).1,
        &["is a benchmark, not a snapshot"],
    );
}

#[test]
fn a_benchmark_never_answers_to_the_name_of_another() {
    let dir = Workspace::new();
    fs::write(dir.0.join("rows.csv"), "One?,1\n").unwrap();
    let new =
        |name: &str| ["benchmark", "new", "--from", "rows.csv", "--name", name].map(str::to_owned);
    let new = |name: &str, success| dir.cli(&new(name).each_ref().map(String::as_str), success);
    let answer = |name: &str| {
        let args = [
            "benchmark",
            "show",
            name,
            "--question",
            "1",
            "--field",
            "answer",
        ];
        dir.cli(&args, true)
    };
    new("QUIZ", true);
    dir.cli(&["benchmark", "export", "QUIZ", "--out", "theirs"], true);
    fs::remove_dir_all(dir.0.join("personal")).unwrap();
    dir.cli(&["benchmark", "new", "--example", "--name", "Quiz"], true);
    let quiz = ["benchmark", "new", "--from", "rows.csv", "--name", "quiz"];
    holds(
        &refused(&dir, &quiz).0,
        &["In your library it is called Quiz."],
    );
    let add = ["benchmark", "add", "theirs.modelshot-pack", "--keep-both"];
    holds(
        &refused(&dir, &add[..3]).1,
        &["another benchmark called Quiz v1"],
    );
    holds(
        &dir.cli(&add, true),
        &["QUIZ means this benchmark from now on. The earlier one is Quiz\n"],
    );
    assert_eq!([answer("Quiz@1"), answer("QUIZ")], ["85", "1"]);
    holds(
        &refused(&dir, &["benchmark", "show", "quiz"]).1,
        &["\"quiz\" means 2 different benchmarks"],
    );
    new("Example", true);
    assert_eq!([answer("example"), answer("Example")], ["10828", "1"]);

    // What the program prints to type works as it stands.
    for name in ["ends.modelshot-pack", "-x"] {
        let name = format!("--name={name}");
        let made = dir.cli(&["benchmark", "new", "--from", "rows.csv", &name], true);
        let typed = made.split("benchmark show ").nth(1).unwrap();
        let typed = typed.lines().next().unwrap().trim_matches('"');
        assert_eq!(answer(typed), "1", "{made}");
    }
}

#[test]
fn no_benchmark_takes_the_name_of_the_public_example() {
    let dir = Workspace::new();
    let new = ["benchmark", "new", "--example", "--name", "example"];
    let made = dir.cli(&new, true);
    holds(&made, &["benchmark show example@1\n", "--pack example@1\n"]);
    let list = dir.cli(&["benchmark", "list"], true);
    holds(
        &list,
        &["  example · BIG-Bench", "  example@1 · v1 · 3 questions"],
    );
    let show = |name: &str| dir.cli(&["benchmark", "show", name], true);
    holds(&show("example"), &["BBEH-Modelshot-30"]);
    holds(&show("example@1"), &["example v1 · 3 questions"]);
    // In some commands the name of a size is no benchmark of the library.
    let new = ["benchmark", "new", "--example", "--name", "quick"];
    dir.cli(&new, true);
    dir.cli(&["benchmark", "edit", "quick", "--only", "1"], true);
    let export = ["benchmark", "export", "quick@2", "--out", "second"];
    dir.cli(&export, true);
    fs::remove_dir_all(dir.0.join("personal")).unwrap();
    dir.cli(&new, true);
    let added = dir.cli(&["benchmark", "add", "second.modelshot-pack"], true);
    holds(
        &added,
        &["\nType quick@2 for this benchmark and quick@1 for the earlier one\n"],
    );
    assert!(!added.contains("from now on"), "{added}");
}

#[test]
fn a_number_that_is_an_id_means_the_same_question_in_every_command() {
    let dir = Workspace::new();
    let question = |ask: &str, id: &str| json!({"question": ask, "answer": ask, "id": id});
    let sheet = json!({"name": "Zero", "questions": [
        question("Zeroth", "0"),
        question("First", "1"),
        {"question": "Second", "rule": "written", "criteria": ["Says it"], "id": "4"},
        {"question": "Third", "rule": "written", "criteria": ["Says it"], "id": "3"},
    ]});
    fs::write(dir.0.join("zero.json"), sheet.to_string()).unwrap();
    dir.cli(&["benchmark", "save", "zero.json"], true);
    let shown = dir.cli(&["benchmark", "show", "Zero", "--question", "1"], true);
    holds(&shown, &["Question 2 · ", "    First\n"]);
    let answer = ["--question", "1", "--answer", "First"];
    let tried = [&["benchmark", "try", "Zero"][..], &answer].concat();
    holds(&dir.cli(&tried, true), &["Question 2 · First", "Correct."]);
    dir.cli(&["snapshot", "--pack", "Zero"], true);
    let read = ["inspect", "latest", "--question", "1", "--field"];
    holds(
        &dir.cli(&[&read[..], &["expected"]].concat(), true),
        &["First"],
    );
    // Its number would name another one, so the command has the ID.
    let judged = ["--question", "4", "--answer", "x"];
    let (_, error) = refused(&dir, &[&["benchmark", "try", "Zero"][..], &judged].concat());
    holds(&error, &["benchmark show Zero --question 4\n"]);
}

#[test]
fn commands_at_the_same_time_take_different_versions() {
    let dir = Workspace::new();
    dir.cli(&["benchmark", "new", "--example", "--name", "Quiz"], true);
    let running: Vec<_> = ["1", "2", "3", "1-2", "2-3"]
        .map(|only| {
            let mut command = dir.command(&["benchmark", "edit", "Quiz@1", "--only", only]);
            command.stdout(std::process::Stdio::null()).spawn().unwrap()
        })
        .into();
    for mut child in running {
        assert!(child.wait().unwrap().success());
    }
    let list = dir.cli(&["benchmark", "list", "--search", "quiz"], true);
    for version in 1..=6 {
        assert_eq!(list.matches(&format!("v{version} ·")).count(), 1, "{list}");
    }

    // A sheet gets the free version as well.
    let next = ["benchmark", "new", "--example", "--name", "Quiz"];
    let next = [&next[..], &["--next-version", "--out", "quiz.json"]].concat();
    holds(&dir.cli(&next, true), &["Quiz v7"]);
    assert_eq!(json_of(&dir, "quiz.json")["version"], "7");
}

#[test]
fn a_copy_in_a_folder_has_the_name_and_the_version_of_the_benchmark() {
    let dir = Workspace::new();
    fs::create_dir(dir.0.join("shared.files")).unwrap();
    let export = ["benchmark", "export", "example", "--out", "shared.files/"];
    dir.cli(&export, true);
    let copy = "shared.files/BBEH-Modelshot-30-1.modelshot-pack";
    assert!(dir.0.join(copy).is_file());
    holds(&refused(&dir, &export).1, &[copy, "already exists"]);
    holds(
        &refused(
            &dir,
            &["benchmark", "export", "example", "--out", "absent/"],
        )
        .1,
        &["\"absent\" does not exist"],
    );
    // A sheet has no name yet, so it needs one.
    let such_as = |folder: &str, name: &str| {
        let path = Path::new(folder).join(name);
        format!("such as \"{}\"", path.display())
    };
    for args in [
        ["new", "--example", "--out", "shared.files"],
        ["edit", "example", "--out", "shared.files/"],
    ] {
        holds(
            &refused(&dir, &[&["benchmark"], &args[..]].concat()).1,
            &["is a folder", &such_as(args[3], "quiz.json")],
        );
    }
    assert!(!dir.0.join("shared.json").exists() && !dir.0.join("shared.files.json").exists());
    // So does every other result.
    for (command, name) in [
        ("prepare", "quiz.json"),
        ("snapshot", "quiz.modelshot"),
        ("marketplace get read-sql", "quiz.modelshot-pack"),
    ] {
        let mut args: Vec<_> = command.split(' ').collect();
        args.extend(["--out", "shared.files/"]);
        holds(
            &refused(&dir, &args).1,
            &["is a folder", &such_as("shared.files/", name)],
        );
    }
}

#[test]
fn a_name_says_nothing_else_than_what_the_file_holds() {
    let dir = Workspace::new();
    let describe = "marketplace prepare example --title Puzzles --summary A --topics logic";
    for (command, wrong, good) in [
        ("prepare", "a.modelshot a.pending a.zip", "a.json"),
        (describe, "a.modelshot a.modelshot-pack", "a.json"),
        (
            "benchmark new --example",
            "a.modelshot a.pdf a.numbers",
            "a.json",
        ),
        ("benchmark edit example", "a.zip a.csv", "a.json"),
        ("snapshot", "a.pending a.modelshot-pack", "a.modelshot"),
        (
            "benchmark export example",
            "a.csv a.modelshot",
            "a.modelshot-pack",
        ),
        (
            "marketplace get read-sql",
            "a.zip a.modelshot",
            "a.modelshot-pack",
        ),
    ] {
        for name in wrong.split(' ') {
            let mut args: Vec<_> = command.split(' ').collect();
            args.extend(["--out", name]);
            let good = format!("another kind of file. Use a name such as \"{good}\"");
            holds(&refused(&dir, &args).1, &[&good]);
        }
    }
    // Any other name stays as it was typed, because scripts rely on it.
    dir.cli(&["prepare", "--out", "a"], true);
    assert!(dir.0.join("a").is_file());
}

/// Nobody can make a file there, not even the owner of the system.
#[cfg(target_os = "linux")]
#[test]
fn a_folder_that_takes_no_file_is_named() {
    let dir = Workspace::new();
    dir.cli(&["snapshot", "--out", "a.modelshot"], true);
    let describe = "marketplace prepare example --title Puzzles --topics logic --summary";
    let summary = "Thirty_puzzles_with_one_final_answer.";
    for command in [
        "benchmark new --example --out /proc/a.json",
        "benchmark export example --out /proc/a",
        "export a.modelshot --out /proc/a",
        &format!("{describe} {summary} --out /proc/a.json"),
    ] {
        let args: Vec<_> = command.split(' ').collect();
        let (_, error) = refused(&dir, &args);
        holds(
            &error,
            &["modelshot: cannot save a file in the folder \"/proc\". "],
        );
    }
}

#[test]
fn a_key_never_reaches_a_sheet_or_the_library() {
    let dir = Workspace::new();
    let key = "synthetic-credential-canary";
    let sheet =
        json!({"name": "Leak", "questions": [{"question": format!("Use {key}"), "answer": "1"}]});
    fs::write(dir.0.join("leak.json"), sheet.to_string()).unwrap();
    fs::write(dir.0.join("leak.csv"), format!("Use {key},1")).unwrap();
    for args in [
        &["benchmark", "check", "leak.json"][..],
        &["benchmark", "save", "leak.json"],
        &["benchmark", "check", "leak.csv"],
        &["benchmark", "new", "--from", "leak.csv"],
        &["benchmark", "new", "--from", "leak.csv", "--dry-run"],
        &[
            "benchmark",
            "new",
            "--from",
            "leak.csv",
            "--out",
            "new.json",
        ],
    ] {
        let (shown, error) = refused(&dir, args);
        assert!(
            !shown.contains(key) && !error.contains(key),
            "{args:?}: {shown}{error}"
        );
        holds(&error, &["OPENAI_API_KEY"]);
    }
    assert!(library(&dir).is_empty() && !dir.0.join("new.json").exists());
}

#[test]
fn a_text_that_a_terminal_would_obey_is_never_printed_as_it_is() {
    let dir = Workspace::new();
    let trap = "One\u{1b}[2J\u{202e}?\nQuestion 9 · Forged";
    let sheet = json!({"name": "Trap", "author": trap.replace('\n', " "), "questions": [
        {"question": trap, "rule": "written", "criteria": [trap], "answer": trap, "explanation": trap},
        {"question": "Two?", "rule": "exact", "answer": trap},
    ]});
    fs::write(dir.0.join("trap.json"), sheet.to_string()).unwrap();
    // The credits of a file hold no control characters at all.
    refused(&dir, &["benchmark", "save", "trap.json"]);
    let mut sheet = sheet;
    sheet["author"] = "Me".into();
    fs::write(dir.0.join("trap.json"), sheet.to_string()).unwrap();
    for args in [
        &["benchmark", "check", "trap.json"][..],
        &["benchmark", "save", "trap.json"],
        &["benchmark", "show", "Trap"],
        &["benchmark", "show", "Trap", "--questions"],
    ] {
        let shown = dir.cli(args, true);
        assert!(!shown.contains(['\u{1b}', '\u{202e}']), "{shown:?}");
        assert!(!shown.contains("\nQuestion 9"), "{shown}");
    }
    let (shown, _) = refused(
        &dir,
        &[
            "benchmark",
            "try",
            "trap.json",
            "--question",
            "2",
            "--answer",
            "x",
        ],
    );
    assert!(!shown.contains('\u{1b}'));
    // Neither does a file name, also in the list for programs.
    #[cfg(unix)]
    {
        use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
        for name in [
            "a\u{202e}\u{9b}[2J.modelshot-pack".as_bytes(),
            b"b\xff.modelshot-pack",
        ] {
            let folder = dir.0.join("personal/benchmarks");
            // Some systems refuse a name that is no text.
            let _ = fs::write(folder.join(OsStr::from_bytes(name)), "x");
        }
        let list = dir.cli(&["benchmark", "list", "--json"], true);
        assert!(!list.contains(['\u{202e}', '\u{9b}']), "{list}");
        holds(&list, &["a\\u202e\\u009b[2J.modelshot-pack"]);
    }
    // A file or another program gets every sign.
    let exact = [
        "benchmark",
        "show",
        "Trap",
        "--question",
        "2",
        "--field",
        "answer",
    ];
    assert_eq!(dir.cli(&exact, true), trap);
}

#[test]
fn built_in_questions_can_be_read_by_seed() {
    let dir = Workspace::new();
    let shown = dir.cli(&["benchmark", "show", "quick"], true);
    holds(
        &shown,
        &[
            "programming, math, reasoning, instructions and context",
            "--preset quick --seed 1",
            "  12 · ",
        ],
    );
    let args = [
        "benchmark",
        "show",
        "quick",
        "--seed",
        "7",
        "--question",
        "replay-002",
        "--field",
        "question",
    ];
    let question = dir.cli(&args, true);
    dir.cli(
        &[
            "snapshot",
            "--seed",
            "7",
            "--preset",
            "quick",
            "--out",
            "run.modelshot",
        ],
        true,
    );
    holds(&dir.cli(&["inspect", "run.modelshot"], true), &[&question]);
    // No benchmark of the library hides them.
    let new = ["benchmark", "new", "--example", "--name", "quick"];
    holds(
        &dir.cli(&new, true),
        &["benchmark show quick@1\n", "--pack quick@1\n"],
    );
    assert_eq!(dir.cli(&["benchmark", "show", "quick"], true), shown);
    let (_, error) = refused(&dir, &["benchmark", "show", "example", "--seed", "7"]);
    holds(&error, &["--seed is for quick, standard and thorough"]);
}

#[test]
fn a_library_that_is_no_folder_says_what_to_check() {
    let dir = Workspace::new();
    fs::create_dir(dir.0.join("personal")).unwrap();
    fs::write(dir.0.join("personal/benchmarks"), "").unwrap();
    for args in [
        &["benchmark", "list"][..],
        &["benchmark", "new", "--example"],
        &["benchmark", "new", "--example", "--out", "sheet.json"],
        &["snapshot", "--pack", "Mine"],
    ] {
        holds(
            &refused(&dir, args).1,
            &[
                "your library cannot be read",
                "is a folder that you can open",
            ],
        );
    }
    assert!(!dir.0.join("sheet.json").exists());
    // Reading a file needs no library.
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/dispatch.json");
    let shown = dir.cli(&["benchmark", "show", file], true);
    holds(
        &shown,
        &["dispatch v", "no checksum of its own", "· 12 versions"],
    );
}

/// The same questions, checked by the first rule for short answers.
fn first_rule(dir: &Workspace, name: &str) {
    let mut pack = json_of(dir, name);
    for family in pack["families"].as_array_mut().unwrap() {
        family["rubric"]["type"] = json!("bbeh_v1");
    }
    let mut pack: Pack = serde_json::from_value(pack).unwrap();
    pack.seal().unwrap();
    fs::write(dir.0.join(name), serde_json::to_vec(&pack).unwrap()).unwrap();
}

#[test]
fn a_new_version_and_a_comparison_say_that_the_rule_for_short_answers_changed() {
    let dir = Workspace::new();
    fs::write(dir.0.join("q.csv"), "One?,1\nTwo?,2\n").unwrap();
    let file = "old.modelshot-pack";
    let rows = ["benchmark", "new", "--from", "q.csv", "--name", "Old"];
    dir.cli(&[&rows[..], &["--out", "old.json"]].concat(), true);
    dir.cli(&rows, true);
    dir.cli(&["benchmark", "export", "Old", "--out", file], true);
    let run = |benchmark: &str, name: &str| {
        let args = ["snapshot", "--provider", "mock", "--pack", benchmark];
        dir.cli(&[&args[..], &["--out", name]].concat(), true);
    };
    run(file, "new.modelshot");
    first_rule(&dir, file);
    run(file, "old.modelshot");
    let (_, error) = refused(&dir, &["compare", "old.modelshot", "new.modelshot"]);
    holds(
        &error,
        &[
            "Benchmark · differs · Old v1, 2 questions in both, with other questions, notes or grading methods",
            "Grader · differs · criteria/1 · Short answer (BBEH v1) → criteria/1 · Short answer",
        ],
    );

    // An answer that only the first rule takes is corrected in a sheet.
    let file_of = |answer: &str| {
        let mut pack = json_of(&dir, file);
        pack["families"][0]["variants"][0]["reference"] = json!(answer);
        fs::write(dir.0.join("flaw.modelshot-pack"), pack.to_string()).unwrap();
        first_rule(&dir, "flaw.modelshot-pack");
        "flaw.modelshot-pack"
    };
    let (shown, error) = refused(&dir, &["benchmark", "edit", file_of("1,234")]);
    holds(&shown, &["Question 1, answer: The comma can mean"]);
    assert!(!shown.contains("The new version"), "{shown}");
    holds(
        &error,
        &["1 problem to fix before saving. Add --out quiz.json to correct it in a text editor"],
    );
    let edit = ["benchmark", "edit", file_of("3")];
    holds(&dir.cli(&edit, true), &["Old v2", "The new version grades"]);
    let again = dir.cli(&edit, true);
    holds(&again, &["Already in your library · Old v2"]);
    assert!(!again.contains("The new version"), "{again}");

    // A sheet names no rule, so it gets the present one.
    let other = Workspace::new();
    for name in [file, "old.json"] {
        fs::copy(dir.0.join(name), other.0.join(name)).unwrap();
    }
    other.cli(&["benchmark", "add", file], true);
    const NOTE: &str = "The new version grades its short answers by the present rule. The earlier version keeps BBEH v1.";
    let (shown, _) = refused(&other, &["benchmark", "check", "old.json"]);
    holds(&shown, &[NOTE, "Your library already has this version"]);
    let save = ["benchmark", "save", "old.json", "--next-version"];
    holds(&other.cli(&save, true), &[NOTE, "Old v2 · 2 questions"]);
    let again = other.cli(&save, true);
    assert!(!again.contains(NOTE), "{again}");
}

#[test]
fn a_file_of_a_newer_version_is_not_called_damaged() {
    let dir = Workspace::new();
    fs::write(dir.0.join("q.csv"), "One?,1\nTwo?,2\n").unwrap();
    let rows = ["benchmark", "new", "--from", "q.csv", "--name", "Quiz"];
    dir.cli(&rows, true);
    let pack = "later.modelshot-pack";
    dir.cli(&["benchmark", "export", "Quiz", "--out", pack], true);
    fs::copy(dir.0.join(pack), dir.0.join("now.modelshot-pack")).unwrap();
    dir.cli(
        &[
            "snapshot",
            "--provider",
            "mock",
            "--pack",
            pack,
            "--out",
            "now.modelshot",
        ],
        true,
    );
    let later = |name: &str| {
        let text = fs::read_to_string(dir.0.join(name)).unwrap();
        text.replace("\"short_v1\"", "\"short_v9\"")
    };
    fs::write(dir.0.join(pack), later(pack)).unwrap();
    for command in ["check", "show", "add"] {
        let (_, error) = refused(&dir, &["benchmark", command, pack]);
        holds(
            &error,
            &[
                "Unknown value \"short_v9\" at line 1, column ",
                ". Check its spelling, or update Modelshot",
            ],
        );
    }
    let later_schema = fs::read_to_string(dir.0.join("now.modelshot-pack")).unwrap();
    let later_schema = later_schema.replace("\"schema\":1", "\"schema\":2");
    fs::write(dir.0.join(pack), later_schema).unwrap();
    let (_, error) = refused(&dir, &["benchmark", "check", pack]);
    holds(
        &error,
        &["This benchmark needs a newer version of Modelshot"],
    );

    // Its checksum tells a later rule from a change by hand.
    fs::write(dir.0.join("changed.modelshot"), later("now.modelshot")).unwrap();
    let (_, error) = refused(&dir, &["verify", "changed.modelshot"]);
    holds(&error, &["it is damaged"]);
    let record = Record::load(&dir.0.join("now.modelshot")).unwrap();
    let run = serde_json::to_string(record.run()).unwrap();
    let run = RawValue::from_string(run.replace("\"short_v1\"", "\"short_v9\"")).unwrap();
    let whole = later("now.modelshot").replace(record.id(), &digest(&run).unwrap());
    fs::write(dir.0.join("later.modelshot"), whole).unwrap();
    let (_, error) = refused(&dir, &["verify", "later.modelshot"]);
    holds(
        &error,
        &["The file was made by a newer version of Modelshot. Update the program"],
    );
}
