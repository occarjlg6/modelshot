//! Every function of the application also works in the terminal. This test
//! collects the controls of all screens and looks for each one in
//! `docs/PARITY.md`, which names its command or says why only a window needs
//! it. A new control without a line there fails. The command line has its own
//! test that every command in that file exists.
use super::*;
use crate::help::{Help, Topic};
use egui::accesskit::{Node, Role};
use std::collections::{BTreeMap, BTreeSet};

/// What the fixtures call their models, benchmarks and snapshots. In the file
/// each of them is `NAME`.
const NAMES: [&str; 23] = [
    "example-lab/",
    "example-large",
    "Main model",
    "local-model",
    "All correct",
    "Some incorrect",
    "Some unavailable",
    "Example model",
    "Regressed",
    "house-rules",
    "House-rules",
    "Second",
    "damaged.modelshot-pack",
    "Everything",
    "One request",
    "Comprensión lectora",
    "Dates and calendars",
    "Follow the format",
    "Hard reasoning",
    "Problemas cotidianos",
    "Reading ",
    "Fictional policy",
    "Two hop retrieval",
];
/// What a question is called: its first words, or its skill.
const TITLES: [&str; 14] = [
    "Seating and schedule",
    "Turn messy text",
    "Wide title",
    "Can this order be returned?",
    "How much is due in total?",
    "Integer reasoning",
    "JSON constraints",
    "Precedence",
    "Read this ",
    "Rust iterators",
    "Sort these three messages.",
    "When is the return due?",
    "When will it arrive?",
    "Which team handles this?",
];

fn stands_for_a_name(text: &str) -> bool {
    NAMES
        .iter()
        .chain(&TITLES)
        .any(|name| text.starts_with(name))
}

/// What a control is called in the file. A number in a name is `N`, and what
/// follows a name, such as a count or a shortcut, stays out.
fn called(node: &Node) -> String {
    let label = node.label().unwrap_or_default();
    match (node.role(), label) {
        (Role::TextInput | Role::MultilineTextInput | Role::PasswordInput, _) => {
            return "field".into();
        }
        (Role::ComboBox, _) => return "list".into(),
        (Role::SpinButton, _) | (Role::Button, "Increase" | "Decrease") => return "number".into(),
        _ => {}
    }
    let label = label.split("  ").next().unwrap_or_default();
    let label = label.trim_start_matches(|c: char| c.is_ascii_digit() || c == ' ');
    // The marketplace of the test is an address of this computer.
    if label.starts_with("I accept the terms of ") {
        return "I accept the terms of HOST of DATE.".into();
    }
    // Each system has its own place for a key.
    if label == crate::connect::KEEP {
        return "Save this key securely in NAME".into();
    }
    if matches!(node.role(), Role::Button | Role::RadioButton) {
        if stands_for_a_name(label) {
            return "NAME".into();
        }
        for verb in ["Open ", "Repeat "] {
            if label.strip_prefix(verb).is_some_and(stands_for_a_name) {
                return format!("{verb}NAME");
            }
        }
    }
    let counted = matches!(node.role(), Role::Grid | Role::ListBox | Role::RadioButton)
        || label.starts_with("Choose other checks");
    let label = match label.split_once(", ") {
        Some((first, _)) if counted => first,
        _ => label,
    };
    let mut name = String::new();
    for c in label.chars() {
        if !c.is_ascii_digit() {
            name.push(c);
        } else if !name.ends_with('N') {
            name.push('N');
        }
    }
    name
}

/// The controls of every screen, by the section of the manual they lead to.
fn controls() -> BTreeSet<(Topic, String)> {
    let ctx = test_context();
    ctx.enable_accesskit();
    let mut found = BTreeSet::new();
    each_screen(&Fixture::new("parity"), &ctx, |_, app| {
        // Reading the manual has a command of its own.
        if app.shell.book.is_open() {
            return;
        }
        // Tall enough for every page, so nothing has to be scrolled into view.
        let output = settle(app, &ctx, vec2(WINDOW.x, 9000.));
        let targets = crate::help::targets(&ctx);
        let tree = output.platform_output.accesskit_update.unwrap();
        let nodes: BTreeMap<_, _> = tree.nodes.into_iter().collect();
        ctx.viewport(|viewport| {
            let widgets = &viewport.prev_pass.widgets;
            for w in widgets.layers().flat_map(|(_, all)| all) {
                if !w.sense.is_focusable() || !w.interact_rect.is_positive() {
                    continue;
                }
                let at = w.interact_rect.center();
                let topic = Help::at(&targets, w.layer_id, at).map(|t| t.topic);
                if let (Some(topic), Some(node)) = (topic, nodes.get(&w.id.accesskit_id())) {
                    found.insert((topic, called(node)));
                }
            }
        });
    });
    found
}

/// The controls that the file names, each with the address of its section.
fn listed(file: &str) -> BTreeSet<(String, String)> {
    let mut found = BTreeSet::new();
    let mut section = String::new();
    for line in file.lines() {
        if let Some(title) = line.strip_prefix("## ") {
            let address = title.split_once("(MANUAL.md#").map(|(_, rest)| rest);
            section = address.unwrap_or(title).trim_end_matches(')').into();
        } else if let Some(row) = line.strip_prefix("| `") {
            let (controls, _) = row.split_once(" | ").unwrap();
            for control in controls.split('`').step_by(2).filter(|c| !c.is_empty()) {
                assert!(
                    found.insert((section.clone(), control.into())),
                    "docs/PARITY.md names {control:?} twice under {section}"
                );
            }
        }
    }
    found
}

#[test]
fn every_control_has_a_command_or_a_reason_not_to_need_one() {
    let file = include_str!("../../../../../docs/PARITY.md");
    let named = listed(file);
    let shown: BTreeSet<_> = controls()
        .into_iter()
        .map(|(topic, name)| (topic.address().to_owned(), name))
        .collect();
    let list = |all: BTreeSet<&(String, String)>| -> String {
        let lines = all.iter().map(|(at, name)| format!("  {at}: `{name}`\n"));
        lines.collect()
    };
    let new = list(shown.difference(&named).collect());
    assert!(
        new.is_empty(),
        "The application has controls that docs/PARITY.md does not name:\n{new}\
         Every function of the application also works in the terminal. Write the \
         command and add a line to the section of the control, or say there why \
         only the window needs it."
    );
    let gone = list(named.difference(&shown).collect());
    assert!(
        gone.is_empty(),
        "docs/PARITY.md names controls that are on no screen any more:\n{gone}"
    );
}

/// What makes a button, a box to tick or an entry of a menu.
const MAKERS: [&str; 15] = [
    "primary",
    "secondary",
    "quiet",
    "companion",
    "action",
    "menu_item",
    "switch",
    "checkbox",
    "selectable_label",
    "way_out",
    "button",
    "link",
    "press",
    "quit",
    "tick",
];

/// The buttons whose name is not written where they are made, each with every
/// name it can have. A helper that makes buttons for others has none: its
/// callers are makers too, and so is what a saved model or a file is called.
/// While a button works it says so instead of its name, and cannot be used.
const ELSEWHERE: [(&str, &str, &[&str]); 50] = [
    (
        "capture.rs",
        "checkbox(&mut self.start_now, now)",
        &["Start now"],
    ),
    ("capture.rs", "secondary(ui, another)", &["Choose another"]),
    (
        "community.rs",
        "checkbox(&mut accepted, text)",
        &["I accept the terms of HOST of DATE."],
    ),
    (
        "community.rs",
        "primary(ui, text)",
        &["Continue with GitHub"],
    ),
    ("community.rs", "primary(ui, text)", &["Publish"]),
    (
        "community.rs",
        "quiet(ui, act)",
        &["Withdraw…", "Delete…", "Delete comment…"],
    ),
    (
        "community.rs",
        "quiet(ui, keep)",
        &["Keep it", "Keep my account", "Cancel", "Stay signed in"],
    ),
    (
        "community.rs",
        "secondary(ui, act)",
        &[
            "Withdraw it",
            "Delete it",
            "Delete everything",
            "Close the account",
            "Sign out",
        ],
    ),
    (
        "community.rs",
        "secondary(ui, text)",
        &["Change my rating", "Publish my rating"],
    ),
    ("community.rs", "secondary(ui, text)", &["Send the report"]),
    ("community.rs", "selectable_label(false, label)", &[]),
    ("community.rs", "way_out(ui, &go)", &["Go to Question sets"]),
    ("connect.rs", "action(ui, text)", &[]),
    (
        "connect.rs",
        "checkbox(&mut ticked, say(KEEP))",
        &["Save this key securely in NAME"],
    ),
    (
        "editor.rs",
        "menu_item(ui, &one.name, &library::detail(one))",
        &[],
    ),
    ("guide.rs", "primary(ui, name)", &["Finish", "Next"]),
    (
        "home.rs",
        "link(ui, tour)",
        &["Take the tour", "Take the tour again"],
    ),
    (
        "home.rs",
        "quiet(ui, &all)",
        &["See all 9 checks", "See the only check"],
    ),
    (
        "marketplace.rs",
        "companion(ui, text)",
        &["Your account", "Sign in"],
    ),
    ("marketplace.rs", "companion(ui, text)", &["Refresh"]),
    (
        "marketplace.rs",
        "companion(ui, text)",
        &["View all questions"],
    ),
    ("marketplace.rs", "primary(ui, text)", &["Download"]),
    ("marketplace.rs", "way_out(ui, &more)", &["Show 4 more"]),
    (
        "moderation.rs",
        "quiet(ui, text)",
        &["Close the report", "Close the reports"],
    ),
    // Its callers name the button, and `press` is a maker too.
    ("moderation.rs", "secondary(ui, text)", &[]),
    (
        "outcome.rs",
        "link(ui, name)",
        &[
            "Why it counts as right",
            "Why it counts as wrong",
            "Why it has no grade",
        ],
    ),
    (
        "outcome.rs",
        "quiet(ui, &name)",
        &["Show 9 more", "Show less"],
    ),
    (
        "outcome.rs",
        "secondary(ui, &judge)",
        &["Judge 1 answer", "Judge 2 answers"],
    ),
    (
        "outcome.rs",
        "secondary(ui, &name)",
        &[
            "Show the other answer",
            "Show the other 9 answers",
            "Show the other question",
            "Show the other 9 questions",
            "Show less",
        ],
    ),
    ("overlay.rs", "companion(ui, text)", &[]),
    (
        "overview.rs",
        "link(words(text, Weight::Medium, size::BODY, accent))",
        &[],
    ),
    (
        "overview.rs",
        "primary(ui, next)",
        &[
            "Judge 1 answer",
            "Judge 2 answers",
            "View 2 answers",
            "View 2 changed answers",
            "View the answer",
            "View answers",
            "View the changed answer",
            "View 1 ungraded answer",
            "View 2 ungraded answers",
        ],
    ),
    (
        "reader.rs",
        "link(words(label, Weight::Medium, size::SMALL, c.accent))",
        &["Show all 40 lines", "Show less", "Show the whole text"],
    ),
    ("results.rs", "selectable_label(selected, label(e))", &[]),
    // Each language is called by its own name.
    (
        "settings.rs",
        "link(words(language.name(), weight, size::BODY, ink))",
        &["English", "Español"],
    ),
    (
        "settings.rs",
        "selectable_label(language == chosen, language.name())",
        &["English", "Español"],
    ),
    ("shell.rs", "companion(ui, text)", &["Stop"]),
    (
        "shell.rs",
        "menu_item(ui, keys, &keys_label(ui, &SHOW_KEYS))",
        &["Keyboard shortcuts"],
    ),
    // The pages of the menu, which are in the sidebar too.
    (
        "shell.rs",
        "menu_item(ui, name, &keys_label(ui, keys))",
        &["All checks", "Question sets", "Schedule", "Marketplace"],
    ),
    (
        "shell.rs",
        "menu_item(ui, search, &keys_label(ui, &JUMP))",
        &["Search…"],
    ),
    ("shell.rs", "menu_item(ui, manual, HELP_KEY)", &["Manual"]),
    ("shell.rs", "menu_item(ui, settings, &keys)", &["Settings"]),
    (
        "shell.rs",
        "menu_item(ui, open, &keys_label(ui, &OPEN_FILE))",
        &["Open a check file…"],
    ),
    (
        "steps.rs",
        "quiet(ui, &name)",
        &["Use 1 example question", "Use 9 example questions"],
    ),
    ("widgets.rs", "action(ui, text)", &[]),
    ("widgets.rs", "checkbox(on, text)", &[]),
    ("widgets.rs", "secondary(ui, text)", &[]),
    (
        "writer.rs",
        "primary(ui, &name)",
        &["Add 1 question", "Add 2 questions", "Add questions"],
    ),
    (
        "writer.rs",
        "primary(ui, save)",
        &["Save question set", "Save new version"],
    ),
    (
        "writer.rs",
        "quiet(ui, name)",
        &["Clear selection", "Select all"],
    ),
];

/// What stands between the brackets of a call, whose first bracket is left
/// out, and the texts in it.
fn texts(call: &str) -> (String, Vec<String>) {
    let mut found = Vec::new();
    let mut depth = 1;
    let mut chars = call.chars();
    let mut end = 0;
    while depth > 0 {
        end = call.len() - chars.as_str().len();
        match chars.next() {
            Some('(') => depth += 1,
            Some(')') => depth -= 1,
            Some('"') => {
                let mut text = String::new();
                loop {
                    match chars.next() {
                        Some('\\') => text.extend(chars.next()),
                        Some('"') | None => break,
                        Some(c) => text.push(c),
                    }
                }
                found.push(text);
            }
            Some(_) => {}
            None => break,
        }
    }
    let within: Vec<_> = call[..end].split_whitespace().collect();
    (within.join(" "), found)
}

/// A name with `N` for each part that changes, as in the file: `Show {} more`
/// is `Show N more`.
fn general(name: &str) -> String {
    let parts = name.split(['{', '}']).enumerate();
    let name: String = parts
        .map(|(i, p)| if i % 2 == 0 { p } else { "0" })
        .collect();
    let name = name.replace("NAME", "0");
    let words = name.split(|c: char| c.is_ascii_digit());
    let mut general = String::new();
    for (i, word) in words.enumerate() {
        if i > 0 && !general.ends_with('N') {
            general.push('N');
        }
        general += word;
    }
    general
}

fn sources(folder: &std::path::Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            if !path.ends_with("tests") {
                sources(&path, found);
            }
        } else if path.extension().is_some_and(|e| e == "rs") && !path.ends_with("tests.rs") {
            found.push(path);
        }
    }
}

/// The screens of the other test do not show everything: a menu that is closed
/// and a button for a rare moment are missing there. Their names are in the
/// code all the same.
#[test]
fn every_button_in_the_code_has_a_line_too() {
    let file = include_str!("../../../../../docs/PARITY.md");
    let rows = file.lines().filter_map(|l| l.strip_prefix("| "));
    let named: BTreeSet<_> = rows
        .filter_map(|row| Some(row.split_once(" | ")?.0))
        .flat_map(|controls| match controls.contains('`') {
            true => controls.split('`').skip(1).step_by(2).collect(),
            false => controls.split(", ").collect::<Vec<_>>(),
        })
        .map(general)
        .collect();
    let mut files = Vec::new();
    sources(
        &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
    );
    let (mut seen, mut missing) = (0, String::new());
    let mut elsewhere = Vec::new();
    for path in files {
        let code = fs::read_to_string(&path).unwrap();
        for maker in MAKERS {
            for (at, call) in code.match_indices(&format!("{maker}(")) {
                let before = &code[..at];
                let part_of_a_name = |c: char| c.is_alphanumeric() || c == '_';
                // The window itself has a function called tick as well.
                let other = before.ends_with("fn ") || before.ends_with("self.");
                let line = before.rsplit('\n').next().unwrap().trim_start();
                if before.ends_with(part_of_a_name) || other || line.starts_with("//") {
                    continue;
                }
                let (within, names) = texts(&code[at + call.len()..]);
                if names.is_empty() {
                    let file = path.file_name().unwrap().to_str().unwrap().to_owned();
                    elsewhere.push((file, format!("{maker}({within})")));
                }
                for name in names.iter().filter(|name| !name.is_empty()) {
                    seen += 1;
                    if !named.contains(&general(name)) {
                        let line = before.matches('\n').count() + 1;
                        missing += &format!("  {name:?} in {}:{line}\n", path.display());
                    }
                }
            }
        }
    }
    for name in ELSEWHERE.iter().flat_map(|(.., names)| *names) {
        if !named.contains(&general(name)) {
            missing += &format!("  {name:?} in the list of this test\n");
        }
    }
    elsewhere.sort();
    let mut known = ELSEWHERE.map(|(file, call, _)| (file.to_owned(), call.to_owned()));
    known.sort();
    assert_eq!(
        elsewhere, known,
        "These buttons take their name from somewhere else. Write each in the \
         list ELSEWHERE of this test, with every name it can have."
    );
    assert!(seen > 80, "only {seen} buttons were found in the code");
    assert!(
        missing.is_empty(),
        "docs/PARITY.md does not name these buttons:\n{missing}\
         Write their command and add a line to their section. A button that no \
         screen of the tests shows stands there without backticks."
    );
}
