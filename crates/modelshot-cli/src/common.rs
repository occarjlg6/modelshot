//! What the commands share: opening a snapshot by its path or its name, and
//! saving a result without ever replacing a file.
use crate::render;
use modelshot_core::{listing::unseen, study::Record};
use modelshot_engine::{
    display::path as shown,
    library::{KINDS, kind},
    storage::{Document, Home},
};
use std::io::Write;
use std::path::Path;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Five percentage points, as the methodology explains.
pub const DEFAULT_THRESHOLD: f64 = 0.05;

/// Open a snapshot by its path, the start of its ID, `latest` or `baseline`.
pub fn load(name: &Path) -> Result<Document> {
    let path = modelshot_engine::lookup::snapshot(name)?;
    Document::load(&path).map_err(|e| {
        let file = shown(&path);
        if kind(&path) == KINDS[0] {
            return format!("{file} is a benchmark, not a snapshot. Read it with modelshot benchmark show {file}").into();
        }
        format!("cannot read {file}. {e}").into()
    })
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

pub fn save(out: &mut impl Write, record: &Record, custom: Option<&Path>) -> Result<()> {
    let path = Home::discover()?.save(record, custom)?;
    writeln!(out, "Saved {}", shown(&path))?;
    render::summary(out, record, None, false)
}

/// JSON that a terminal cannot obey. The same text comes out of it.
pub fn json(value: &serde_json::Value) -> Result<String> {
    let text = serde_json::to_string_pretty(value)?;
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
    Ok(safe)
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
}
