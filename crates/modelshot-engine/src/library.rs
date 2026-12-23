//! The benchmarks of this computer: what the library folder holds, the public
//! example, and questions that were written in a spreadsheet. Reading a file
//! never adds it to the library or runs it.
use crate::{
    Error,
    catalog::numbered,
    display, load_pack, names, read_file,
    rows::{self, Rows},
    sheet,
    storage::Home,
};
use modelshot_core::{bench::Pack, listing::unseen};
use std::io::Read;
use std::path::{Path, PathBuf};

/// The ending of a finished benchmark.
pub const PACK: &str = "modelshot-pack";

/// The files that a person may bring, by the ending of their name: a
/// benchmark, three with questions, and those of spreadsheet programs, which
/// have to be saved as CSV first.
pub const KINDS: [&str; 8] = [PACK, "csv", "tsv", "txt", "xlsx", "xls", "ods", "numbers"];
/// How much of an author or of terms fits beside a name.
const CREDIT: usize = 28;
/// More than fifty questions need, and little enough to show in a field.
const MOST: u64 = 1024 * 1024;

/// The name of the public example.
pub const EXAMPLE: &str = "BIG-Bench Extra Hard";
/// What to type for it. No benchmark of the library takes this name away.
pub const PUBLIC: &str = "example";
/// The names of the built-in sizes. Reading one always shows the built-in one.
pub const SIZES: [&str; 3] = ["quick", "standard", "thorough"];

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
        _ => sheet::unfinished(path),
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
    /// What to show beside it, because another one has the same name, version
    /// and number of questions.
    pub apart: Option<Apart>,
}

/// What only one of the benchmarks that look the same has: its author, else
/// its terms, and only when neither helps the start of its digest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Apart {
    Author(String),
    Terms(String),
    File(String),
}

/// An author or terms, short enough for a row.
fn brief(text: &str) -> String {
    let mut letters = text.trim().chars().filter(|c| !unseen(*c));
    let mut line: String = letters.by_ref().take(CREDIT).collect();
    if letters.next().is_some() {
        line.truncate(line.trim_end().len());
        line.push('…');
    }
    line
}

/// Two copies of the very same benchmark stay alike, because either will do.
/// `credits` holds the author and the terms of each one.
fn tell_apart(saved: &mut [Saved], credits: &[[String; 2]]) {
    for i in 0..saved.len() {
        let this = &saved[i];
        let alike = |other: &Saved| {
            this.questions.is_some()
                && (&other.name, &other.version, other.questions)
                    == (&this.name, &this.version, this.questions)
                && other.fingerprint != this.fingerprint
        };
        let twins: Vec<_> = (0..saved.len()).filter(|j| alike(&saved[*j])).collect();
        let [author, terms] = &credits[i];
        let only = |part: usize| {
            let own = &credits[i][part];
            !own.is_empty() && twins.iter().all(|j| credits[*j][part] != *own)
        };
        let apart = if twins.is_empty() {
            None
        } else if only(0) {
            Some(Apart::Author(author.clone()))
        } else if only(1) {
            Some(Apart::Terms(terms.clone()))
        } else {
            this.fingerprint.get(..6).map(|m| Apart::File(m.into()))
        };
        saved[i].apart = apart;
    }
}

impl Saved {
    /// A file of the library, and the author and the terms that it names.
    fn read(path: PathBuf) -> (Self, [String; 2]) {
        let changed_ms = path
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_millis() as u64);
        match load_pack(&path) {
            Ok(pack) => {
                let credits = pack.manifest.as_ref();
                let credits = credits.map(|m| [brief(&m.author), brief(&m.license)]);
                let saved = Self {
                    fingerprint: pack.fingerprint().unwrap_or_default(),
                    questions: Some(pack.families.len()),
                    fixed: pack.fixed(),
                    problem: None,
                    name: pack.name,
                    version: pack.version,
                    changed_ms,
                    path,
                    apart: None,
                };
                (saved, credits.unwrap_or_default())
            }
            Err(error) => {
                let saved = Self {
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
                    apart: None,
                };
                (saved, Default::default())
            }
        }
    }
}

impl Home {
    /// What the library folder holds, the last change first and each with its
    /// other versions right after it. Of one name, in any capitals, the
    /// highest version is the newest. The time of a file changes when the
    /// folder is copied, so it only orders a list and never decides what a
    /// name means.
    pub fn benchmarks(&self) -> Result<Vec<Saved>, Error> {
        let files = self
            .library()
            .map_err(|_| Error::Library(self.0.join("benchmarks")))?;
        let found = files.into_iter().map(Saved::read);
        let (mut found, credits): (Vec<Saved>, Vec<_>) = found.unzip();
        tell_apart(&mut found, &credits);
        found.sort_by_key(|s| std::cmp::Reverse(s.changed_ms));
        let mut sorted: Vec<Saved> = Vec::with_capacity(found.len());
        for saved in found {
            let same = |s: &Saved| s.name.eq_ignore_ascii_case(&saved.name);
            let first = sorted.iter().position(same).unwrap_or(sorted.len());
            let number = numbered(&saved.version);
            let newer = |s: &&Saved| same(s) && numbered(&s.version) >= number;
            let place = first + sorted[first..].iter().take_while(newer).count();
            sorted.insert(place, saved);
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

/// Another benchmark of the library with this name, in any capitals, and this
/// version. A person could not tell the two apart by what they type.
pub fn rival<'a>(
    saved: &'a [Saved],
    name: &str,
    version: &str,
    fingerprint: &str,
) -> Option<&'a Saved> {
    let mut usable = saved.iter().filter(|s| s.questions.is_some());
    usable.find(|s| {
        s.name.eq_ignore_ascii_case(name) && s.version == version && s.fingerprint != fingerprint
    })
}

/// The name and the version in `NAME@VERSION`. A name has no @ of its own.
pub(crate) fn parts(typed: &str) -> (&str, Option<&str>) {
    match typed.split_once('@') {
        Some((name, version)) => (name, Some(version)),
        None => (typed, None),
    }
}

/// What `NAME` or `NAME@VERSION` means: the highest version of that name.
/// Different benchmarks can share both, and then the name means none of them.
/// Other capitals count only when nobody has the name as it is typed, so that
/// a benchmark never answers to the name of another.
pub fn named<'a>(saved: &'a [Saved], typed: &str) -> Vec<&'a Saved> {
    let (name, version) = parts(typed);
    let fits = |s: &&Saved| s.questions.is_some() && version.is_none_or(|v| s.version == v);
    let all = saved.iter().filter(fits);
    let mut found: Vec<_> = all.clone().filter(|s| s.name == name).collect();
    if found.is_empty() {
        found = all.filter(|s| s.name.eq_ignore_ascii_case(name)).collect();
    }
    let rank = |s: &&Saved| (numbered(&s.version), s.version.clone());
    let highest = found.iter().map(rank).max();
    found.retain(|s| Some(rank(s)) == highest);
    // A second copy of the same file is no other benchmark.
    found.sort_by(|a, b| (&a.fingerprint, &a.path).cmp(&(&b.fingerprint, &b.path)));
    found.dedup_by(|a, b| a.fingerprint == b.fingerprint);
    found
}

/// What to type for one of the library: its name, its name and version when a
/// newer one or one that comes with Modelshot has that name, or its path when
/// even both lead to another file, to several ones or to an option of the
/// command.
pub fn typed(saved: &[Saved], wanted: &Saved) -> String {
    let full = format!("{}@{}", wanted.name, wanted.version);
    let leads = |typed: &String| {
        matches!(named(saved, typed)[..], [one] if one.fingerprint == wanted.fingerprint)
            && typed != PUBLIC
            && !SIZES.contains(&typed.as_str())
            && !typed.starts_with('-')
            && !Path::new(typed).is_file()
    };
    let found = [wanted.name.clone(), full].into_iter().find(leads);
    found.unwrap_or_else(|| display::typed(&wanted.path))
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
    let text = text_of(&read_file(path, MOST)?)?;
    let found = match kind(path).as_str() {
        "csv" => rows::read_csv(&text),
        _ => rows::read(&text),
    };
    Ok((text, found))
}

/// The same from what somebody pastes or another program writes.
pub fn pasted(input: impl Read) -> Result<Rows, Error> {
    let mut bytes = Vec::new();
    input.take(MOST + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MOST {
        return Err(Error::ManyRows);
    }
    Ok(rows::read(&text_of(&bytes)?))
}

/// The text of a file with rows. Programs, pictures and text in an encoding
/// without its mark hold zero bytes, and nobody types one.
fn text_of(bytes: &[u8]) -> Result<String, Error> {
    let text = decode(bytes);
    if text.contains('\0') {
        return Err(Error::NotText);
    }
    Ok(text)
}

/// The units of a text in UTF-16, which PowerShell and Notepad can write. The
/// mark in front of it says so.
fn wide(bytes: &[u8]) -> Option<impl Iterator<Item = u16>> {
    let little = bytes.starts_with(&[0xff, 0xfe]);
    if !little && !bytes.starts_with(&[0xfe, 0xff]) {
        return None;
    }
    let (pairs, _) = bytes[2..].as_chunks::<2>();
    Some(pairs.iter().map(move |pair| match little {
        true => u16::from_le_bytes(*pair),
        false => u16::from_be_bytes(*pair),
    }))
}

/// Text that has to arrive as it was written, so nothing is guessed: UTF-8, or
/// UTF-16 with its mark. The mark itself is no part of the text.
pub fn exact(bytes: Vec<u8>) -> Option<String> {
    if let Some(units) = wide(&bytes) {
        let whole = bytes.len().is_multiple_of(2);
        return char::decode_utf16(units)
            .collect::<Result<String, _>>()
            .ok()
            // The mark of UTF-32 begins like this one.
            .filter(|text| whole && !text.contains('\0'));
    }
    let mut text = String::from_utf8(bytes).ok()?;
    if text.starts_with('\u{feff}') {
        text.remove(0);
    }
    Some(text)
}

/// Text as spreadsheets write it. Older ones use the letters of Windows.
pub fn decode(bytes: &[u8]) -> String {
    if let Some(units) = wide(bytes) {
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
    use std::time::{Duration, UNIX_EPOCH};

    #[test]
    fn a_file_from_any_spreadsheet_keeps_its_accents() {
        for bytes in [
            "¿Año?;1 €".as_bytes().to_vec(),
            b"\xbfA\xf1o?;1 \x80".to_vec(),
            [0xff, 0xfe]
                .into_iter()
                .chain("¿Año?;1 €".encode_utf16().flat_map(u16::to_le_bytes))
                .collect(),
            [0xfe, 0xff]
                .into_iter()
                .chain("¿Año?;1 €".encode_utf16().flat_map(u16::to_be_bytes))
                .collect(),
        ] {
            assert_eq!(decode(&bytes), "¿Año?;1 €", "{bytes:?}");
        }
    }

    #[test]
    fn a_text_that_counts_letter_by_letter_is_never_guessed() {
        let wide = |mark: [u8; 2], bytes: fn(u16) -> [u8; 2]| -> Vec<u8> {
            let units = "¿Año?".encode_utf16().flat_map(bytes);
            mark.into_iter().chain(units).collect()
        };
        for bytes in [
            "¿Año?".into(),
            "\u{feff}¿Año?".into(),
            wide([0xff, 0xfe], u16::to_le_bytes),
            wide([0xfe, 0xff], u16::to_be_bytes),
        ] {
            assert_eq!(exact(bytes).as_deref(), Some("¿Año?"));
        }
        let mut cut = wide([0xff, 0xfe], u16::to_le_bytes);
        cut.pop();
        // UTF-32, which begins with the mark of UTF-16.
        let wider = "\u{feff}¿Año?"
            .chars()
            .flat_map(|c| u32::from(c).to_le_bytes());
        let half = vec![0xff, 0xfe, 0x00, 0xd8];
        for bytes in [cut, b"\xbfA\xf1o?".to_vec(), half, wider.collect()] {
            assert_eq!(exact(bytes), None);
        }
    }

    #[test]
    fn what_is_no_text_gives_no_questions() {
        // A program, and UTF-16 without the mark that says so.
        for bytes in [&b"\x7fELF\0,1\n"[..], b"O\0n\0e\0?\0,\0A\0"] {
            assert!(matches!(pasted(bytes), Err(Error::NotText)), "{bytes:?}");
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
            apart: None,
        };
        let all = [
            saved("Quiz", "2", "/b"),
            saved("quiz", "1", "/a"),
            saved("Quiz", "1", "/c"),
            // Somebody else's, which has the name and version of another.
            saved("Quiz", "1", "/d"),
            saved("-x", "1", "/e"),
            saved("quick", "1", "/f"),
        ];
        let names: Vec<_> = all.iter().map(|s| typed(&all, s)).collect();
        assert_eq!(names, ["Quiz", "quiz", "/c", "/d", "/e", "quick@1"]);
        // Other capitals are enough while nobody has that very name.
        assert_eq!(named(&all, "QUIZ"), [&all[0]]);
        assert_eq!(named(&all, "quiz@2"), [&all[0]]);
        // The order of the files says nothing, and neither does a second copy.
        let mut turned = [&all[..], &[saved("Quiz", "2", "/b")]].concat();
        turned.reverse();
        for all in [&all[..], &turned] {
            let paths = |typed: &str| -> Vec<_> {
                let found = named(all, typed).into_iter();
                found.map(|s| s.path.to_str().unwrap()).collect()
            };
            assert_eq!(paths("Quiz"), ["/b"]);
            assert_eq!(paths("Quiz@1"), ["/c", "/d"]);
            assert_eq!(paths("QUIZ@1"), ["/a", "/c", "/d"]);
            assert_eq!(paths("Quiz@3"), Vec::<&str>::new());
        }
        assert_eq!(rival(&all, "QUIZ", "2", "/z"), Some(&all[0]));
        assert_eq!(rival(&all, "QUIZ", "2", "/b"), None);
    }

    #[test]
    fn those_that_look_the_same_say_what_only_they_have() {
        let folder = format!("modelshot-twins-{}", std::process::id());
        let home = Home(std::env::temp_dir().join(folder));
        let mut pack = example().unwrap();
        pack.families.truncate(1);
        pack.manifest.as_mut().unwrap().ids.truncate(1);
        let long = "A name of more than twenty-eight letters";
        for (name, author, terms, reason) in [
            ("alone", "Ana", "MIT", "One."),
            ("quiz", "Local author", "Private", "One."),
            ("quiz", long, "MIT", "One."),
            ("quiz", long, "CC0-1.0", "One."),
            ("quiz", long, "CC0-1.0", "Another explanation."),
        ] {
            pack.name = name.into();
            let manifest = pack.manifest.as_mut().unwrap();
            (manifest.author, manifest.license) = (author.into(), terms.into());
            pack.families[0].variants[0].rationale = reason.into();
            pack.seal().unwrap();
            home.add_pack(&pack).unwrap();
        }
        let found = home.benchmarks().unwrap();
        std::fs::remove_dir_all(&home.0).unwrap();
        let mut apart: Vec<_> = found
            .iter()
            .map(|s| match &s.apart {
                None => s.name.clone(),
                Some(Apart::Author(own) | Apart::Terms(own)) => own.clone(),
                Some(Apart::File(mark)) => {
                    assert!(s.fingerprint.starts_with(mark));
                    "a mark".into()
                }
            })
            .collect();
        apart.sort();
        assert_eq!(apart, ["Local author", "MIT", "a mark", "a mark", "alone"]);
        assert_eq!(brief(long), "A name of more than twenty-e…");
    }

    #[test]
    fn the_highest_version_is_the_newest_whatever_the_time_of_its_file() {
        let folder = format!("modelshot-library-{}", std::process::id());
        let home = Home(std::env::temp_dir().join(folder));
        let mut pack = example().unwrap();
        let all = [("Quiz", "10"), ("quiz", "2"), ("Other", "1"), ("Quiz", "9")];
        for (second, (name, version)) in (1..).zip(all) {
            pack.name = name.into();
            pack.version = version.into();
            pack.seal().unwrap();
            let path = home.add_pack(&pack).unwrap();
            let file = std::fs::File::options().write(true).open(path).unwrap();
            let time = UNIX_EPOCH + Duration::from_secs(second);
            file.set_modified(time).unwrap();
        }
        let found = home.benchmarks().unwrap();
        std::fs::remove_dir_all(&home.0).unwrap();
        let found: Vec<_> = found
            .iter()
            .map(|s| format!("{}@{}", s.name, s.version))
            .collect();
        assert_eq!(found, ["Quiz@10", "Quiz@9", "quiz@2", "Other@1"]);
    }
}
