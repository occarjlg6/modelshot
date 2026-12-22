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
const NAMES: [&str; 20] = [
    "example-lab/",
    "example-large",
    "Main model",
    "local-model",
    "All correct",
    "Some incorrect",
    "Some unavailable",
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
];
const TITLES: [&str; 3] = ["Seating and schedule", "Turn messy text", "Wide title"];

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
        || label.starts_with("Change snapshots");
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
