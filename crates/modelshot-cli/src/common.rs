//! What the commands share: opening a snapshot by its path or its name, and
//! saving a result without ever replacing a file.
use crate::render;
use modelshot_core::{
    Error as Legacy,
    listing::unseen,
    study::{Error as Study, Record},
};
use modelshot_engine::{
    Error,
    display::{path as shown, typed},
    library::{KINDS, kind},
    storage::{Document, Home},
};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Five percentage points, as the methodology explains.
pub const DEFAULT_THRESHOLD: f64 = 0.05;

/// Open a snapshot by its path, the start of its ID, `latest` or `baseline`.
pub fn load(name: &Path) -> Result<Document> {
    let path = modelshot_engine::lookup::snapshot(name)?;
    Document::load(&path).map_err(|e| {
        let file = shown(&path);
        if kind(&path) == KINDS[0] {
            return format!(
                "{file} is a benchmark, not a snapshot. Read it with modelshot benchmark show {}",
                typed(&path)
            )
            .into();
        }
        format!("cannot read {file}. {}", unread(&e)).into()
    })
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
        modelshot_engine::require_new(p)?;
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

/// The name of a new file with one of these endings. The first one is added to
/// a name without an ending, such as `report v1.2`. The ending of another kind
/// of file is refused, because the file would not hold what its name says.
pub fn with_ending(path: &Path, own: &[&str]) -> Result<PathBuf> {
    let ending = kind(path);
    if own.contains(&ending.as_str()) {
        return Ok(path.to_owned());
    }
    if OTHER_ENDINGS.contains(&ending.as_str()) {
        return Err(format!(
            "{} has the ending of another kind of file. Use a name such as {}",
            shown(path),
            shown(&path.with_extension(own[0]))
        )
        .into());
    }
    let mut name = path.as_os_str().to_owned();
    name.push(".");
    name.push(own[0]);
    Ok(name.into())
}

pub fn save(out: &mut impl Write, record: &Record, custom: Option<&Path>) -> Result<()> {
    let path = Home::discover()?.save(record, custom)?;
    writeln!(out, "Saved {}", shown(&path))?;
    render::summary(out, record, &saved_as(record, custom))
}

/// What names a snapshot that was just saved in the next command: the start of
/// its ID, or its path outside the history.
pub fn saved_as(record: &Record, custom: Option<&Path>) -> String {
    custom.map_or_else(|| record.id()[..8].to_owned(), typed)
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
