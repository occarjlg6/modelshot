//! The benchmarks of this computer: what the library folder holds, the public
//! example, and questions that were written in a spreadsheet. Reading a file
//! never adds it to the library or runs it.
use crate::{
    Error, display, load_pack, names,
    rows::{self, Rows},
    sheet,
    storage::Home,
};
use modelshot_core::{bench::Pack, study::read_bounded};
use std::io::Read;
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

/// What it is, for whoever meets its name in a list.
pub const EXAMPLE_NOTE: &str = "An unofficial selection from a public benchmark: arithmetic in several steps, positions in space and order in time. A model may have seen public questions before.";

/// What the questions of the built-in sizes are about.
pub const BUILT_IN_NOTE: &str =
    "Generated questions on programming, math, reasoning, instructions and context.";

/// What a file is, from its name.
pub fn kind(path: &Path) -> String {
    let ending = path.extension().unwrap_or_default();
    ending.to_string_lossy().to_lowercase()
}

/// Why a file with questions cannot be used as a benchmark yet, for someone
/// who takes it for a finished one.
pub(crate) fn not_yet(path: &Path) -> Option<Error> {
    if !path.is_file() {
        return None;
    }
    match KINDS.iter().position(|k| *k == kind(path)) {
        Some(4..) => Some(Error::Spreadsheet),
        Some(1..) => Some(Error::Rows(path.into())),
        _ => sheet::unfinished(path).then(|| Error::Unfinished(path.into())),
    }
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
    /// Every snapshot asks the same questions.
    pub fixed: bool,
    /// Why the file cannot be used.
    pub problem: Option<String>,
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
                fixed: pack.fixed(),
                problem: None,
                name: pack.name,
                version: pack.version,
                changed_ms,
                path,
            },
            Err(error) => Self {
                name: path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into(),
                version: String::new(),
                questions: None,
                fixed: false,
                problem: Some(match error {
                    // The path stands beside it already.
                    Error::Input(_, detail) => names::sentence(&detail),
                    error => names::sentence(&error.to_string()),
                }),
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
        let files = self
            .library()
            .map_err(|_| Error::Library(self.0.join("benchmarks")))?;
        let mut found: Vec<Saved> = files.into_iter().map(Saved::read).collect();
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

/// The same benchmark in the library, whatever it is called there.
pub fn same<'a>(saved: &'a [Saved], pack: &Pack) -> Option<&'a Saved> {
    let fingerprint = pack.fingerprint().ok()?;
    saved.iter().find(|s| s.fingerprint == fingerprint)
}

/// What to type for one of the library, in the order of `benchmarks`: its
/// name, its name and version when a newer one has that name, or its path
/// when even both lead to another file.
pub fn typed(saved: &[Saved], wanted: &Saved) -> String {
    let mut usable = saved.iter().filter(|s| s.questions.is_some());
    let named = |s: &&Saved| s.name.eq_ignore_ascii_case(&wanted.name);
    if usable.clone().find(named) == Some(wanted) {
        return wanted.name.clone();
    }
    if usable.find(|s| named(s) && s.version == wanted.version) == Some(wanted) {
        return format!("{}@{}", wanted.name, wanted.version);
    }
    display::path(&wanted.path)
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

/// The same from what somebody pastes or another program writes.
pub fn pasted(input: impl Read) -> Result<Rows, Error> {
    let mut bytes = Vec::new();
    input.take(MOST + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MOST {
        return Err(Error::ManyRows);
    }
    Ok(rows::read(&decode(&bytes)))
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

    #[test]
    fn each_one_of_the_library_has_something_to_type() {
        let saved = |name: &str, version: &str, path: &str| Saved {
            path: path.into(),
            name: name.into(),
            version: version.into(),
            questions: Some(1),
            fixed: true,
            problem: None,
            changed_ms: 0,
            fingerprint: path.into(),
        };
        let all = [
            saved("Quiz", "2", "/b"),
            saved("quiz", "1", "/a"),
            // Somebody else's, which has the name and version of another.
            saved("Quiz", "1", "/c"),
        ];
        let names: Vec<_> = all.iter().map(|s| typed(&all, s)).collect();
        assert_eq!(names, ["Quiz", "quiz@1", "\"/c\""]);
    }
}
