//! The reference of every command, written by the program itself. The website
//! and `docs/COMMANDS.md` show this text, and a test fails when that file no
//! longer says what the program does.
use clap::{Arg, ArgAction, Command};
use std::fmt::Write;

/// Commands that belong together, with a sentence on what they are for.
struct Group {
    title: &'static str,
    purpose: &'static str,
    commands: &'static [&'static str],
}

const GROUPS: &[Group] = &[
    Group {
        title: "Set up",
        purpose: "Prepare this computer, keep your defaults and find the manual.",
        commands: &["init", "config", "paths", "demo", "manual"],
    },
    Group {
        title: "Keys, models and settings",
        purpose: "Keep the key of a provider, see which models it offers and give a name to the ones you use.",
        commands: &["key", "models", "saved"],
    },
    Group {
        title: "Benchmarks",
        purpose: "Write your own questions, or use those that other people share.",
        commands: &["benchmark", "marketplace"],
    },
    Group {
        title: "Ask a model",
        purpose: "Take a snapshot of a model, repeat it later or enter answers you collected yourself.",
        commands: &[
            "snapshot", "recheck", "watch", "prepare", "import", "recover",
        ],
    },
    Group {
        title: "Read and compare results",
        purpose: "List what you saved, read every answer with its grade and see what changed.",
        commands: &[
            "history", "baseline", "trend", "inspect", "compare", "find", "verify",
        ],
    },
    Group {
        title: "Grade answers",
        purpose: "Add or repeat a grade. The snapshot you name is never changed.",
        commands: &["regrade", "review", "judge"],
    },
    Group {
        title: "Share results",
        purpose: "Write a report that others can read without Modelshot.",
        commands: &["export"],
    },
    Group {
        title: "Plan a study",
        purpose: "Estimate how many questions you need and check what this computer can run.",
        commands: &["calibrate", "power", "sandbox"],
    },
];

const TOP: &str = "\
# Commands of Modelshot

<!-- The program writes this page: cargo run -- reference > docs/COMMANDS.md \
-->

This page lists every command of the terminal program and every option. The \
manual explains the same commands with examples under \
[Command line basics](MANUAL.md#command-line-basics).
";

pub fn markdown(program: Command) -> String {
    let mut program = program;
    program.build();
    let mut text = TOP.to_owned();
    for group in GROUPS {
        text += &format!("\n## {}\n\n{}\n", group.title, group.purpose);
        for name in group.commands {
            if let Some(command) = program.find_subcommand(name) {
                describe(&mut text, &format!("modelshot {name}"), command);
            }
        }
    }
    text
}

fn describe(text: &mut String, name: &str, command: &Command) {
    let _ = write!(text, "\n### {name}\n\n{}\n", about(command));
    let nested: Vec<_> = command
        .get_subcommands()
        .filter(|c| !c.is_hide_set() && c.get_name() != "help")
        .collect();
    if nested.is_empty() {
        let usage = command.clone().render_usage().to_string();
        let usage = usage.trim_start_matches("Usage: ").trim();
        let _ = write!(text, "\n```sh\n{usage}\n```\n");
        options(text, command);
    }
    let after = command.get_after_long_help().or(command.get_after_help());
    if let Some(after) = after {
        let _ = write!(text, "\n{}\n", paragraphs(&after.to_string()));
    }
    for inner in nested {
        describe(text, &format!("{name} {}", inner.get_name()), inner);
    }
}

fn about(command: &Command) -> String {
    let about = command.get_long_about().or(command.get_about());
    paragraphs(&about.map(ToString::to_string).unwrap_or_default())
}

/// Help as Markdown. What is indented there is something to type.
fn paragraphs(help: &str) -> String {
    let mut parts = Vec::new();
    for paragraph in help.trim().split("\n\n") {
        let (typed, said): (Vec<_>, Vec<_>) =
            paragraph.lines().partition(|line| line.starts_with("  "));
        if !said.is_empty() {
            parts.push(sentence(&said.join("\n")));
        }
        if !typed.is_empty() {
            let typed: Vec<_> = typed.into_iter().map(str::trim).collect();
            parts.push(format!("```sh\n{}\n```", typed.join("\n")));
        }
    }
    parts.join("\n\n")
}

fn options(text: &mut String, command: &Command) {
    let own = |arg: &Arg| !matches!(arg.get_action(), ArgAction::Help | ArgAction::Version);
    let shown = |arg: &&Arg| !arg.is_hide_set() && own(arg);
    let args: Vec<_> = command.get_arguments().filter(shown).collect();
    if args.is_empty() {
        return;
    }
    *text += "\n| Option | Default | What it does |\n| --- | --- | --- |\n";
    for arg in args {
        let help = arg.get_long_help().or(arg.get_help());
        let mut help = sentence(&help.map(ToString::to_string).unwrap_or_default());
        help += &values(arg, &help);
        let cells = [format!("`{}`", spelled(arg)), default(arg), cell(&help)];
        let _ = writeln!(text, "| {} |", cells.join(" | "));
    }
}

/// The words an option takes, unless its explanation names them already.
fn values(arg: &Arg, help: &str) -> String {
    let values = arg.get_possible_values();
    let values: Vec<_> = values.iter().filter(|v| !v.is_hide_set()).collect();
    if !takes_value(arg) || values.iter().all(|v| help.contains(v.get_name())) {
        return String::new();
    }
    if values.iter().any(|v| v.get_help().is_some()) {
        let explained = |v: &&clap::builder::PossibleValue| {
            let help = v.get_help().map(ToString::to_string).unwrap_or_default();
            format!("\n`{}`: {}", v.get_name(), sentence(&help))
        };
        return values.iter().map(explained).collect();
    }
    let names: Vec<_> = values
        .iter()
        .map(|v| format!("`{}`", v.get_name()))
        .collect();
    format!("\nOne of {}.", names.join(", "))
}

/// An option as it is typed, such as `--seed SEED` or `FILE`.
fn spelled(arg: &Arg) -> String {
    let value = arg
        .get_value_names()
        .and_then(|names| names.first())
        .map(ToString::to_string);
    let value = value.unwrap_or_else(|| arg.get_id().to_string().to_uppercase());
    match (arg.get_long(), takes_value(arg)) {
        (Some(long), true) => format!("--{long} {value}"),
        (Some(long), false) => format!("--{long}"),
        (None, _) => value,
    }
}

fn takes_value(arg: &Arg) -> bool {
    matches!(arg.get_action(), ArgAction::Set | ArgAction::Append)
}

/// What holds without the option. Nothing when there is no such value.
fn default(arg: &Arg) -> String {
    if arg.is_required_set() {
        return "Required".into();
    }
    if !takes_value(arg) {
        return "Off".into();
    }
    let values: Vec<_> = arg
        .get_default_values()
        .iter()
        .map(|v| format!("`{}`", v.to_string_lossy()))
        .collect();
    values.join(", ")
}

/// Clap drops the period of a help text. A page has it.
fn sentence(text: &str) -> String {
    let text = text.trim();
    if text.is_empty() || text.ends_with(['.', '?', '!', ':']) {
        text.to_owned()
    } else {
        format!("{text}.")
    }
}

fn cell(text: &str) -> String {
    text.replace('|', "\\|")
        .split('\n')
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("<br>")
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    fn program() -> Command {
        crate::Cli::command()
    }

    /// Every command that is not hidden, with its whole name.
    fn commands(command: &Command, name: &str) -> Vec<(String, Command)> {
        let mut found = Vec::new();
        for inner in command.get_subcommands().filter(|c| !c.is_hide_set()) {
            let name = format!("{name} {}", inner.get_name());
            found.extend(commands(inner, &name));
            found.push((name, inner.clone()));
        }
        found
    }

    #[test]
    fn the_page_of_the_website_says_what_the_program_does() {
        let page = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/COMMANDS.md"
        ))
        .unwrap_or_default()
        .replace("\r\n", "\n");
        assert!(
            page == markdown(program()),
            "docs/COMMANDS.md is out of date. Run: cargo run -- reference > docs/COMMANDS.md"
        );
    }

    #[test]
    fn an_option_that_is_called_version_is_not_the_one_of_the_program() {
        let page = markdown(program());
        let start = page.find("### modelshot marketplace prepare\n").unwrap();
        let section = page[start + 4..].split("\n### ").next().unwrap_or_default();
        assert!(section.contains("| `--version VERSION` |"), "{section}");
        assert!(!page.contains("| `--version` |") && !page.contains("| `--help"));
    }

    #[test]
    fn every_command_has_a_group_and_every_option_an_explanation() {
        let program = program();
        let grouped: Vec<_> = GROUPS.iter().flat_map(|g| g.commands).copied().collect();
        let first = program.get_subcommands().filter(|c| !c.is_hide_set());
        let names: Vec<_> = first.map(Command::get_name).collect();
        for name in &names {
            let times = grouped.iter().filter(|g| *g == name).count();
            assert_eq!(times, 1, "{name} belongs in one group of reference.rs");
        }
        assert_eq!(
            grouped.len(),
            names.len(),
            "a group names an unknown command"
        );
        for (name, command) in commands(&program, "modelshot") {
            assert!(command.get_about().is_some(), "{name} says nothing");
            for arg in command.get_arguments() {
                assert!(
                    arg.get_help().is_some(),
                    "{name}: {} has no explanation",
                    spelled(arg)
                );
            }
        }
    }
}
