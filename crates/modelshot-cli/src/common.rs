//! What the commands share: opening a snapshot by its path or its name, and
//! saving a result without ever replacing a file.
use crate::{render, stop};
use modelshot_core::{
    Error as Legacy,
    listing::unseen,
    study::{Error as Study, Record},
};
use modelshot_engine::{
    Error,
    display::{path as shown, typed_path},
    library::{KINDS, kind},
    load_pack,
    storage::{Document, Home, new_private_directory},
};
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Five percentage points, as the methodology explains.
pub const DEFAULT_THRESHOLD: f64 = 0.05;

/// Open a snapshot by its path, the start of its ID, `latest` or `baseline`.
pub fn load(name: &Path) -> Result<Document> {
    let path = modelshot_engine::lookup::snapshot(name)?;
    Document::load(&path).map_err(|e| {
        let (file, name) = (shown(&path), typed_path(&path));
        match load_pack(&path) {
            Ok(_) => format!("{file} is a benchmark, not a snapshot. Read it with modelshot benchmark show {name}"),
            Err(Error::Unfinished(_)) => format!("{file} is a benchmark that is still being written, not a snapshot. See what is missing with modelshot benchmark check {name}"),
            Err(_) if kind(&path) == KINDS[0] => format!("{file} is a benchmark, not a snapshot. See what is wrong with it with modelshot benchmark check {name}"),
            Err(_) => format!("cannot read {file}. {}", unread(&e)),
        }
        .into()
    })
}

/// Save the two snapshots of an example in a new folder. When one cannot be
/// saved, everything that was made for them goes away again, so the next try
/// can have the name.
pub fn new_pair(
    folder: &Path,
    save: impl FnOnce([&Path; 2]) -> Result<()>,
) -> Result<[PathBuf; 2]> {
    let new = |path: &&Path| !path.as_os_str().is_empty() && !path.exists();
    let made: Vec<_> = folder.ancestors().take_while(new).collect();
    new_private_directory(folder)?;
    let files = ["baseline.modelshot", "latest.modelshot"].map(|name| folder.join(name));
    if let Err(e) = save([&files[0], &files[1]]) {
        // One that was already there belongs to another program.
        let other = match e.downcast_ref() {
            Some(Error::Exists(file)) => Some(file),
            _ => None,
        };
        for file in files.iter().take_while(|file| Some(*file) != other) {
            let _ = fs::remove_file(file);
        }
        // Only an empty folder can be removed like this.
        for folder in made {
            let _ = fs::remove_dir(folder);
        }
        return Err(e);
    }
    Ok(files)
}

/// Why a file is no snapshot to work with, and what helps.
fn unread(error: &Error) -> String {
    const COPY: &str = "Use a copy or a backup";
    match error {
        Error::Io(e) | Error::Core(Study::Io(e)) | Error::Legacy(Legacy::Io(e))
            if e.kind() == ErrorKind::NotFound =>
        {
            "There is no file with this name. See your snapshots with modelshot history".into()
        }
        Error::Core(Study::Integrity) | Error::Legacy(Legacy::Integrity) => {
            format!("The file was changed or damaged after it was saved. {COPY}")
        }
        Error::Core(Study::Inconsistent) | Error::Legacy(Legacy::Inconsistent) => {
            format!("Its answers and grades do not fit together, so something changed it. {COPY}")
        }
        Error::Core(Study::Version) | Error::Legacy(Legacy::Unsupported) => {
            "The file was made by a newer version of Modelshot. Update the program".into()
        }
        Error::Json(_) | Error::Core(Study::Json(_)) | Error::Legacy(Legacy::Json(_)) => {
            format!("The file is not a snapshot, or it is damaged. Check the name. {COPY}")
        }
        Error::Core(Study::TooLarge) | Error::Legacy(Legacy::TooLarge) => {
            "The file is larger than a snapshot can be. Check the name".into()
        }
        other => other.to_string(),
    }
}

pub fn study(name: &Path) -> Result<Record> {
    match load(name)? {
        Document::Study(r) => Ok(*r),
        Document::Demo(_) => Err("this is a legacy v1 demo. Use inspect or compare for these files. Run modelshot demo to create a recheckable pair.".into()),
    }
}

/// Refuse a result file that cannot be written before any work is done.
pub fn preflight_output(path: Option<&Path>) -> Result<()> {
    if let Some(p) = path {
        modelshot_engine::require_free(p)?;
        if let Some(parent) = p.parent().filter(|v| !v.as_os_str().is_empty())
            && !parent.is_dir()
        {
            return Err(format!("output directory {} does not exist", shown(parent)).into());
        }
    }
    Ok(())
}

/// Endings of files that hold something else than what a command writes.
const OTHER_ENDINGS: &[&str] = &[
    "csv",
    "doc",
    "docx",
    "gif",
    "gz",
    "htm",
    "html",
    "jpeg",
    "jpg",
    "json",
    "md",
    "modelshot",
    "modelshot-pack",
    "numbers",
    "ods",
    "odt",
    "pdf",
    "pending",
    "png",
    "ppt",
    "pptx",
    "rtf",
    "svg",
    "tsv",
    "txt",
    "xls",
    "xlsx",
    "xml",
    "yaml",
    "yml",
    "zip",
];

/// Whether somebody names a folder where a new file belongs.
pub fn folder(path: &Path) -> bool {
    path.is_dir() || path.to_string_lossy().ends_with(std::path::is_separator)
}

/// Before any work is done, refuse a result file that cannot be written, or
/// whose name says that it holds something else, such as `sheet.csv`. Any
/// other name stays as it was typed. `own` is the usual ending of the file.
/// All of them hold JSON, so scripts can name each of them `.json`.
pub fn preflight_kind(path: Option<&Path>, own: &str) -> Result<()> {
    if let Some(p) = path {
        if folder(p) {
            let file = p.join("quiz").with_extension(own);
            return Err(format!(
                "{} is a folder. Add the name of the new file, such as {}",
                shown(p),
                shown(&file)
            )
            .into());
        }
        let ending = kind(p);
        if ending != own && ending != "json" && OTHER_ENDINGS.contains(&ending.as_str()) {
            return Err(another_kind(p, own).into());
        }
    }
    preflight_output(path)
}

fn another_kind(path: &Path, own: &str) -> String {
    format!(
        "{} has the ending of another kind of file. Use a name such as {}",
        shown(path),
        shown(&path.with_extension(own))
    )
}

/// The name of a new file with one of these endings. The first one is added to
/// a name without an ending, such as `report v1.2`. The ending of another kind
/// of file is refused, because the file would not hold what its name says.
pub fn with_ending(path: &Path, own: &[&str]) -> Result<PathBuf> {
    let ending = kind(path);
    if own.contains(&ending.as_str()) {
        return Ok(path.to_owned());
    }
    if OTHER_ENDINGS.contains(&ending.as_str()) {
        return Err(another_kind(path, own[0]).into());
    }
    let mut name = path.as_os_str().to_owned();
    name.push(".");
    name.push(own[0]);
    Ok(name.into())
}

pub fn save(out: &mut impl Write, record: &Record, custom: Option<&Path>) -> Result<()> {
    let path = Home::discover()?.save(record, custom)?;
    stop::saved(&path);
    writeln!(out, "Saved {}", shown(&path))?;
    render::summary(out, record, &saved_as(record, custom))
}

/// What names a snapshot that was just saved in the next command: the start of
/// its ID, or its path outside the history.
pub fn saved_as(record: &Record, custom: Option<&Path>) -> String {
    custom.map_or_else(|| record.id()[..8].to_owned(), typed_path)
}

/// JSON for programs.
pub fn json(value: &serde_json::Value) -> Result<String> {
    Ok(escaped(&serde_json::to_string_pretty(value)?))
}

/// JSON that a terminal cannot obey. The same text comes out of it.
pub fn escaped(text: &str) -> String {
    let mut safe = String::with_capacity(text.len());
    for c in text.chars() {
        if c != '\n' && unseen(c) {
            for unit in c.encode_utf16(&mut [0; 2]) {
                safe += &format!("\\u{unit:04x}");
            }
        } else {
            safe.push(c);
        }
    }
    safe
}

/// A terminal obeys control characters and marks that reorder a line, so none
/// of them gets through.
pub fn plain(text: &str) -> String {
    text.replace("\r\n", "\n")
        .chars()
        .map(|c| match c {
            '\n' | '\t' => c,
            c if unseen(c) => '\u{fffd}',
            c => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_keeps_every_character_and_shows_none_that_a_terminal_obeys() {
        let text = "ñ \u{1f9ea}\n\u{1b}[2J \u{202e}\u{9b}\u{e0041}";
        let written = json(&serde_json::json!({"sample": text})).unwrap();
        assert!(!written.chars().any(|c| c != '\n' && unseen(c)));
        assert!(written.contains("ñ \u{1f9ea}"), "{written}");
        let read: serde_json::Value = serde_json::from_str(&written).unwrap();
        assert_eq!(read["sample"], text);
    }

    #[test]
    fn an_example_that_cannot_be_saved_leaves_its_name_free() {
        let name = format!("modelshot-pair-{}", std::process::id());
        let top = std::env::temp_dir().join(name);
        let folder = top.join("one/two");
        for full in [true, false] {
            let saved = new_pair(&folder, |files| {
                fs::write(files[0], "one")?;
                if full {
                    return Err("The disk is full.".into());
                }
                fs::write(files[1], "two")?;
                Ok(())
            });
            assert_eq!(saved.is_err(), full);
            assert_eq!((folder.exists(), top.exists()), (!full, !full));
        }
        // What is there already stays as it is.
        assert!(new_pair(&folder, |_| Ok(())).is_err());
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 2);
        // So does a file that another program saves in the new folder.
        let folder = top.join("three");
        let saved = new_pair(&folder, |files| {
            fs::write(files[0], "one")?;
            fs::write(files[1], "of somebody else")?;
            Err(Error::Exists(files[1].into()).into())
        });
        assert!(saved.is_err());
        let left: Vec<_> = fs::read_dir(&folder).unwrap().collect();
        assert_eq!(left.len(), 1);
        assert!(folder.join("latest.modelshot").exists());
        fs::remove_dir_all(top).unwrap();
    }
}
