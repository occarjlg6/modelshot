//! The reference of every command, written by the program itself. The website
//! and `docs/COMMANDS.md` show this text, and a test fails when that file no
//! longer says what the program does. The help of the program has the commands
//! in the same groups.
use crate::options::Target;
use clap::{Arg, ArgAction, Args, Command};
use modelshot_engine::{key_name, keys, names};
use modelshot_guide::address;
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
            "history", "baseline", "trend", "inspect", "compare", "find", "verify", "delete",
        ],
    },
    Group {
        title: "Grade answers",
        purpose: "Add or repeat a grade. The snapshot you name is never changed.",
        commands: &["regrade", "review", "judge"],
    },
    Group {
        title: "Share results",
        purpose: "Make an image for a post, or write a report that others can read without Modelshot.",
        commands: &["share", "export"],
    },
    Group {
        title: "Plan a study",
        purpose: "Estimate how many questions you need and check what this computer can run.",
        commands: &["calibrate", "power", "sandbox"],
    },
];

/// The options that several commands share stand once, under this title.
const MODEL: &str = "Options for the model";
const VARIABLES: &str = "Environment variables";
const EXIT_CODES: &str = "Exit codes";

const TOP: &str = "\
# Commands of Modelshot

<!-- The program writes this page: cargo run -- reference > docs/COMMANDS.md \
-->

This page lists every command of the terminal program and every option. The \
manual explains the same commands with examples under \
[Command line basics](MANUAL.md#command-line-basics).
";

/// The program with its commands in groups when it prints its help.
pub fn grouped(program: Command) -> Command {
    let (title, name) = {
        let styles = program.get_styles();
        (*styles.get_header(), *styles.get_literal())
    };
    let names = program.get_subcommands().map(|c| c.get_name().len());
    let width = names.max().unwrap_or_default();
    let mut list = format!("{title}Commands:{title:#}\n");
    for group in GROUPS {
        let _ = writeln!(list, "\n{title}{}{title:#}", group.title);
        for command in group.commands {
            let command = program.find_subcommand(command);
            let Some((called, about)) = command.and_then(|c| Some((c.get_name(), c.get_about()?)))
            else {
                continue;
            };
            let _ = writeln!(list, "  {name}{called:width$}{name:#}  {about}");
        }
    }
    program.help_template(format!(
        "{{about-with-newline}}\n{{usage-heading}} {{usage}}\n\n{list}\n{title}Options:{title:#}\n{{options}}{{after-help}}"
    ))
}

pub fn markdown(program: Command) -> String {
    let mut program = program;
    program.build();
    let mut text = TOP.to_owned() + "\n" + &contents(&program);
    for group in GROUPS {
        text += &format!("\n## {}\n\n{}\n", group.title, group.purpose);
        for name in group.commands {
            if let Some(command) = program.find_subcommand(name) {
                describe(&mut text, &format!("modelshot {name}"), command);
            }
        }
    }
    text + &model() + &variables() + &exit_codes()
}

/// The groups and their commands, each with a link to its place on the page.
fn contents(program: &Command) -> String {
    let mut text = String::new();
    for group in GROUPS {
        let mut names = Vec::new();
        for name in group.commands {
            if let Some(command) = program.find_subcommand(name) {
                usable(command, name, &mut names);
            }
        }
        let links = names.iter().map(|name| {
            let place = address(&format!("modelshot {name}"));
            format!("[{name}](#{place})")
        });
        let links: Vec<_> = links.collect();
        let _ = writeln!(text, "- {}: {}", link(group.title), links.join(", "));
    }
    for title in [MODEL, VARIABLES, EXIT_CODES] {
        let _ = writeln!(text, "- {}", link(title));
    }
    text
}

fn link(title: &str) -> String {
    format!("[{title}](#{})", address(title))
}

/// The names of what can be typed: the command, or the ones inside it.
fn usable(command: &Command, name: &str, names: &mut Vec<String>) {
    let inner = nested(command);
    if inner.is_empty() {
        names.push(name.to_owned());
    }
    for command in inner {
        usable(command, &format!("{name} {}", command.get_name()), names);
    }
}

fn nested(command: &Command) -> Vec<&Command> {
    command
        .get_subcommands()
        .filter(|c| !c.is_hide_set() && c.get_name() != "help")
        .collect()
}

fn model() -> String {
    let mut text = format!("\n## {MODEL}\n\n");
    text += "\
These options say which model is asked, with which settings and up to which limits. \
[snapshot](#modelshot-snapshot), [recheck](#modelshot-recheck), [watch](#modelshot-watch) and \
[judge](#modelshot-judge) take all of them. \
[saved profile add](#modelshot-saved-profile-add) keeps some of them under a name, and \
[saved profile edit](#modelshot-saved-profile-edit) changes them. What you leave out comes from \
your defaults, or from the snapshot that you repeat. A judge has no default, so it needs \
`--provider` and `--model`, or `--saved-model`.
";
    let target = Target::augment_args(Command::new("model"));
    table(&mut text, target.get_arguments().map(row));
    text
}

fn variables() -> String {
    let mut text = format!("\n## {VARIABLES}\n\n");
    text += "\
Set a variable before you start Modelshot. The application reads the same ones. \
[key list](#modelshot-key-list) says which key a run would use, and [paths](#modelshot-paths) \
shows your folders.

| Variable | Default | What it does |
| --- | --- | --- |
| `MODELSHOT_HOME` | The usual folder of your system | Where Modelshot keeps your snapshots, \
benchmarks and defaults. It needs a full path. |
| `MODELSHOT_MARKETPLACE` | The public marketplace | Another marketplace: a folder, an https \
address or an http address on this computer. |
";
    for provider in keys::HOSTED {
        if let Some(variable) = key_name(provider) {
            let _ = writeln!(
                text,
                "| `{variable}` | The key you saved | Your key for {}. A run takes it before a saved one. |",
                names::provider(provider)
            );
        }
    }
    text
}

fn exit_codes() -> String {
    format!(
        "\n## {EXIT_CODES}\n\n\
A script can read from the exit code how a command ended. The reason goes to standard error.

| Exit code | What it means | For example |
| --- | --- | --- |
| `0` | The command did its work. | A snapshot is saved, also when some of its answers are missing. |
| `1` | The command failed, or a check that you asked for did not pass. | [compare]\
(#modelshot-compare) with `--fail-on-regression` found a drop, or a run got no answer. |
| `2` | The command was not understood, and nothing was done. | An option is misspelled or missing. |
| `101` | Modelshot stopped by its own mistake. | Please report what you typed and what you saw. |
| `130` | You stopped a run with Ctrl+C. | The answers that arrived are saved, and the message \
says how to go on. |
"
    )
}

fn describe(text: &mut String, name: &str, command: &Command) {
    let _ = write!(text, "\n### {name}\n\n{}\n", about(command));
    let nested = nested(command);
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
    let target = Target::augment_args(Command::new("model"));
    let model: Vec<_> = target.get_arguments().map(row).collect();
    let (shared, own): (Vec<_>, Vec<_>) = args.iter().partition(|arg| model.contains(&row(arg)));
    if !own.is_empty() {
        table(text, own.into_iter().map(row));
    }
    if !shared.is_empty() {
        let names = shared.iter().filter_map(|arg| arg.get_long());
        let names: Vec<_> = names.map(|name| format!("`--{name}`")).collect();
        let _ = writeln!(
            text,
            "\nIt also takes these [options for the model](#{}): {}.",
            address(MODEL),
            names.join(", ")
        );
    }
}

fn table(text: &mut String, rows: impl Iterator<Item = String>) {
    *text += "\n| Option | Default | What it does |\n| --- | --- | --- |\n";
    rows.for_each(|row| *text += &row);
}

fn row(arg: &Arg) -> String {
    let help = arg.get_long_help().or(arg.get_help());
    let mut help = sentence(&help.map(ToString::to_string).unwrap_or_default());
    help += &values(arg, &help);
    for alias in arg.get_visible_aliases().unwrap_or_default() {
        let _ = write!(help, "\n`--{alias}` is the same.");
    }
    let cells = [format!("`{}`", spelled(arg)), default(arg), cell(&help)];
    format!("| {} |\n", cells.join(" | "))
}

/// The words an option takes, each with what it gives. Words that nothing
/// explains are left out when the explanation of the option has them already.
fn values(arg: &Arg, help: &str) -> String {
    let values = arg.get_possible_values();
    let values: Vec<_> = values.iter().filter(|v| !v.is_hide_set()).collect();
    if !takes_value(arg) {
        return String::new();
    }
    if values.iter().any(|v| v.get_help().is_some()) {
        let explained = |v: &&clap::builder::PossibleValue| {
            let help = v.get_help().map(ToString::to_string).unwrap_or_default();
            format!("\n`{}`: {}", v.get_name(), sentence(&help))
        };
        return values.iter().map(explained).collect();
    }
    let letter = |c: char| c.is_ascii_alphanumeric() || c == '-';
    let named = |name| help.split(|c| !letter(c)).any(|word| word == name);
    if values.iter().all(|v| named(v.get_name())) {
        return String::new();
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
                let typed = spelled(arg);
                assert!(arg.get_help().is_some(), "{name}: {typed} says nothing");
                assert!(!typed.ends_with(" N"), "{name}: {typed} takes a NUMBER");
            }
        }
    }

    /// The part of the page under a heading, up to the next one.
    fn section<'a>(page: &'a str, heading: &str) -> &'a str {
        let start = page.find(&format!("\n{heading}\n"));
        let rest = &page[start.unwrap_or_else(|| panic!("no {heading}")) + 1..];
        let end = rest[heading.len()..].find("\n##");
        end.map_or(rest, |end| &rest[..heading.len() + end])
    }

    #[test]
    fn every_command_shows_or_names_each_of_its_options() {
        let page = markdown(program());
        let model = section(&page, "## Options for the model");
        for (name, command) in commands(&program(), "modelshot") {
            let part = section(&page, &format!("### {name}"));
            for arg in command.get_arguments() {
                let row = row(arg);
                let long = arg.get_long().unwrap_or_default();
                let linked = model.contains(&row)
                    && part.contains(&format!("`--{long}`"))
                    && page.matches(&row).count() == 1;
                assert!(part.contains(&row) || linked, "{name}: {row}");
            }
        }
        // What these share stands only there, so its words are the same for all.
        let target = Target::augment_args(Command::new("model"));
        for name in ["snapshot", "recheck", "watch", "judge", "saved profile add"] {
            let part = section(&page, &format!("### modelshot {name}"));
            assert!(part.contains("(#options-for-the-model): `--"), "{part}");
            for arg in target.get_arguments() {
                let first = format!("\n| `{}` |", spelled(arg));
                assert!(!part.contains(&first), "{name}: {first}");
            }
        }
        for told in [
            "none, minimal, low, medium, high or xhigh",
            "`--question` is the same.",
            "`--benchmark` is the same.",
            "| `--out FOLDER` |",
        ] {
            assert!(page.contains(told), "{told}");
        }
    }

    #[test]
    fn every_word_an_option_takes_is_on_the_page_and_explained() {
        for (name, command) in commands(&program(), "modelshot") {
            for arg in command.get_arguments().filter(|arg| takes_value(arg)) {
                let row = row(arg);
                for value in arg.get_possible_values() {
                    let word = value.get_name();
                    let known = value.get_help().is_some() && row.contains(&format!("`{word}`: "));
                    // Two of them need no words but those of the option itself.
                    let plain = matches!(word, "true" | "false" | "html" | "json");
                    assert!(
                        known || plain && row.contains(word),
                        "{name}: {word} in {row}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_page_starts_with_links_that_all_lead_somewhere() {
        let page = markdown(program());
        let headings = page.lines().filter(|line| line.starts_with("##"));
        let places: Vec<_> = headings
            .map(|line| address(line.trim_start_matches('#').trim()))
            .collect();
        let links = page
            .split("](#")
            .skip(1)
            .filter_map(|l| l.split(')').next());
        for link in links {
            assert!(places.iter().any(|place| place == link), "#{link}");
        }
        let start = page.split("\n## ").next().unwrap_or_default();
        for (name, command) in commands(&program(), "modelshot") {
            let link = format!("](#{})", address(&name));
            assert!(command.has_subcommands() || start.contains(&link), "{name}");
        }
        for title in GROUPS
            .iter()
            .map(|g| g.title)
            .chain([MODEL, VARIABLES, EXIT_CODES])
        {
            assert!(start.contains(&link(title)), "{title}");
        }
    }

    #[test]
    fn the_help_has_every_command_in_its_group_and_says_what_a_script_needs() {
        let help = grouped(program()).render_long_help().to_string();
        let (list, rest) = help.split_once("\nOptions:\n").unwrap();
        let list = list.split_once("Commands:\n").unwrap().1;
        let program = program();
        let mut lines = list.lines().filter(|line| !line.is_empty());
        for group in GROUPS {
            assert_eq!(lines.next(), Some(group.title));
            for name in group.commands {
                let about = program.find_subcommand(name).unwrap().get_about().unwrap();
                let line = lines.next().unwrap();
                assert!(line.starts_with(&format!("  {name} ")), "{line}");
                assert!(line.ends_with(&format!("  {about}")), "{line}");
            }
        }
        assert_eq!(lines.next(), None);
        assert!(rest.contains("--help") && rest.contains("--version"));
        let page = markdown(program);
        for title in [VARIABLES, EXIT_CODES] {
            let part = section(&page, &format!("## {title}"));
            for row in part.lines().filter(|line| line.starts_with("| `")) {
                let named = row.split('`').nth(1).unwrap();
                // A mistake of the program is not worth a line in its help.
                assert!(named == "101" || rest.contains(named), "{named}");
            }
        }
        for provider in keys::HOSTED {
            assert!(page.contains(&format!("| `{}` |", key_name(provider).unwrap())));
        }
    }
}
