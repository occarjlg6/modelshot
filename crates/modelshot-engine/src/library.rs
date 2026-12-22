//! The benchmarks of this computer: what the library folder holds, the public
//! example, and questions that were written in a spreadsheet. Reading a file
//! never adds it to the library or runs it.
use crate::{
    Error, load_pack,
    rows::{self, Rows},
    storage::Home,
};
use modelshot_core::{bench::Pack, study::read_bounded};
use std::path::{Path, PathBuf};

/// The ending of a finished benchmark.
pub const PACK: &str = "modelshot-pack";

/// The files that a person may bring, by the ending of their name: a
/// benchmark, three with questions, and those of spreadsheet programs, which
/// have to be saved as CSV first.
pub const KINDS: [&str; 8] = [PACK, "csv", "tsv", "txt", "xlsx", "xls", "ods", "numbers"];
/// More than fifty questions need, and little enough to show in a field.
const MOST: u64 = 1024 * 1024;

/// The name of the public example.
pub const EXAMPLE: &str = "BIG-Bench Extra Hard";

/// What a file is, from its name.
pub fn kind(path: &Path) -> String {
    let ending = path.extension().unwrap_or_default();
    ending.to_string_lossy().to_lowercase()
}

/// An unofficial selection of 30 public questions, which comes with Modelshot.
pub fn example() -> Result<Pack, Error> {
    let pack: Pack =
        serde_json::from_str(include_str!("../../../examples/bbeh-30.modelshot-pack"))?;
    pack.validate()?;
    Ok(pack)
}

/// A benchmark file of the library, described by what is in it.
#[derive(Clone, Debug, PartialEq)]
pub struct Saved {
    pub path: PathBuf,
    pub name: String,
    pub version: String,
    /// `None` when the file cannot be used.
    pub questions: Option<usize>,
    pub changed_ms: u64,
    pub fingerprint: String,
}

impl Saved {
    fn read(path: PathBuf) -> Self {
        let changed_ms = path
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_millis() as u64);
        match load_pack(&path) {
            Ok(pack) => Self {
                fingerprint: pack.fingerprint().unwrap_or_default(),
                questions: Some(pack.families.len()),
                name: pack.name,
                version: pack.version,
                changed_ms,
                path,
            },
            Err(_) => Self {
                name: path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into(),
                version: String::new(),
                questions: None,
                changed_ms,
                fingerprint: String::new(),
                path,
            },
        }
    }
}

impl Home {
    /// What the library folder holds, the newest first and each with its
    /// earlier versions right after it.
    pub fn benchmarks(&self) -> Result<Vec<Saved>, Error> {
        let mut found: Vec<Saved> = self.library()?.into_iter().map(Saved::read).collect();
        found.sort_by_key(|s| std::cmp::Reverse(s.changed_ms));
        let mut sorted: Vec<Saved> = Vec::with_capacity(found.len());
        for saved in found {
            let after = sorted.iter().rposition(|s| s.name == saved.name);
            sorted.insert(after.map_or(sorted.len(), |i| i + 1), saved);
        }
        Ok(sorted)
    }
}

/// The names and versions that a new file must not repeat.
pub fn taken(saved: &[Saved]) -> Vec<(String, String)> {
    let names = saved.iter().map(|s| (s.name.clone(), s.version.clone()));
    names.collect()
}

/// Questions and answers from a file of a spreadsheet: what it says, and the
/// rows that were understood.
pub fn questions(path: &Path) -> Result<(String, Rows), Error> {
    if KINDS[4..].contains(&kind(path).as_str()) {
        return Err(Error::Spreadsheet);
    }
    if path.metadata().is_ok_and(|file| file.len() > MOST) {
        return Err(Error::ManyRows);
    }
    let bytes = read_bounded(path, MOST)?;
    let text = decode(&bytes);
    let found = rows::read(&text);
    Ok((text, found))
}

/// Text as spreadsheets write it. Older ones use the letters of Windows.
pub fn decode(bytes: &[u8]) -> String {
    if let Some(rest) = bytes.strip_prefix(&[0xff, 0xfe]) {
        let (pairs, _) = rest.as_chunks::<2>();
        let units = pairs.iter().map(|pair| u16::from_le_bytes(*pair));
        return char::decode_utf16(units)
            .map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER))
            .collect();
    }
    if let Ok(text) = std::str::from_utf8(bytes) {
        return text.to_owned();
    }
    const SIGNS: [char; 32] = [
        '€', ' ', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', ' ', 'Ž', ' ', ' ', '‘',
        '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', ' ', 'ž', 'Ÿ',
    ];
    bytes
        .iter()
        .map(|&b| match b {
            0x80..=0x9f => SIGNS[usize::from(b - 0x80)],
            _ => char::from(b),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_from_any_spreadsheet_keeps_its_accents() {
        for bytes in [
            "¿Año?;1 €".as_bytes().to_vec(),
            b"\xbfA\xf1o?;1 \x80".to_vec(),
            [0xff, 0xfe]
                .into_iter()
                .chain("¿Año?;1 €".encode_utf16().flat_map(u16::to_le_bytes))
                .collect(),
        ] {
            assert_eq!(decode(&bytes), "¿Año?;1 €", "{bytes:?}");
        }
    }
}
