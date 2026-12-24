//! `docs/PARITY.md` names a command for every control of the application.
//! The application checks that no control is missing there. This checks that
//! what the file, and the manual in its lines "In the terminal", tell people
//! to type exists.
use clap::CommandFactory;

const PARITY: &str = include_str!("../../../docs/PARITY.md");
const MANUAL: &str = include_str!("../../../docs/MANUAL.md");
/// How a section of the manual begins to say what to type.
const TERMINAL: &str = "In the terminal";

/// Whether a command as somebody would type it is one of the program, and
/// has the options written after it.
fn exists(typed: &str) -> Result<(), String> {
    let mut command = crate::Cli::command();
    let mut path = String::from("modelshot");
    for word in typed.split_whitespace().skip(1) {
        let word = word.trim_matches(|c| c == '[' || c == ']');
        if let Some(option) = word.strip_prefix("--") {
            let option = option.split('=').next().unwrap_or_default();
            let known = matches!(option, "help" | "version")
                || command.get_arguments().any(|a| {
                    a.get_long() == Some(option)
                        || a.get_visible_aliases()
                            .is_some_and(|names| names.contains(&option))
                });
            if !known {
                return Err(format!("{path} has no option --{option}"));
            }
        } else if let Some(inner) = command.find_subcommand(word) {
            command = inner.clone();
            path = format!("{path} {word}");
        } else if command.has_subcommands() {
            return Err(format!("{path} has no command {word}"));
        }
    }
    Ok(())
}

/// The commands in a line of Markdown.
fn commands(line: &str) -> impl Iterator<Item = &str> {
    let codes = line.split('`').skip(1).step_by(2);
    codes.filter(|code| *code == "modelshot" || code.starts_with("modelshot "))
}

#[test]
fn every_control_of_the_application_has_a_command_that_exists() {
    let mut wrong = Vec::new();
    let mut rows = 0;
    for line in PARITY.lines().filter(|line| line.starts_with("| `")) {
        rows += 1;
        let answer = line.split_once(" | ").map_or("", |(_, rest)| rest);
        let reason = answer.strip_prefix("Window only: ");
        let said = commands(answer).next().is_some()
            || answer.starts_with("Ctrl+C")
            || reason.is_some_and(|why| why.len() > 20);
        if !said {
            wrong.push(format!("neither a command nor a reason: {line}"));
        }
    }
    assert!(rows > 100, "docs/PARITY.md lost its rows");
    let manual: Vec<_> = MANUAL.lines().filter(|l| l.starts_with(TERMINAL)).collect();
    assert!(manual.len() > 80, "docs/MANUAL.md lost its lines");
    for line in PARITY.lines().chain(manual) {
        let missing = commands(line).filter_map(|c| Some(format!("`{c}`: {}", exists(c).err()?)));
        wrong.extend(missing);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Who reads about a control in the manual learns there how to do the same in
/// a terminal, without looking for it in the chapter about commands. A section
/// whose controls only a window needs says nothing about it.
#[test]
fn every_section_with_a_control_says_what_to_type() {
    let mut told = Vec::new();
    let mut section = String::new();
    for line in MANUAL.lines() {
        if line.starts_with('#') {
            section = modelshot_guide::address(line.trim_start_matches('#').trim());
        } else if line.starts_with(TERMINAL) {
            told.push(section.clone());
        }
    }
    let mut places = std::collections::BTreeSet::new();
    let mut place = "";
    for line in PARITY.lines() {
        if line.starts_with("## [") {
            place = line.split(['#', ')']).nth(3).unwrap_or_default();
        } else if let Some((_, answer)) = line.split_once(" | ")
            && !answer.starts_with("Window only: ")
            && commands(answer).next().is_some()
        {
            places.insert(place);
        }
    }
    assert!(places.len() > 50, "docs/PARITY.md lost its sections");
    for place in places {
        assert!(told.iter().any(|t| t == place), "{place} says nothing");
    }
}

#[test]
fn a_command_that_is_not_there_is_noticed() {
    for (typed, there) in [
        ("modelshot snapshot --model MODEL --dry-run", true),
        ("modelshot --version", true),
        ("modelshot marketplace list", true),
        ("modelshot inspect latest --question ID", true),
        ("modelshot snapshot --modle MODEL", false),
        ("modelshot marketplace lst", false),
        ("modelshot snapshto", false),
    ] {
        assert_eq!(exists(typed).is_ok(), there, "{typed}");
    }
}
