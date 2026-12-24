//! A benchmark with the lines that describe it to a stranger.
//!
//! The application, the command line and the marketplace server check a
//! listing with this same code, so none of them accepts what another one
//! refuses. Nothing here reads a file, the environment or the network.
use modelshot_bench::{Error, Manifest, Pack, Rubric};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Why a listing cannot be used, in words that follow "this benchmark cannot
/// be used".
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct Rejected(pub String);

pub const SCHEMA: u8 = 1;
/// A pack of the largest accepted size and its description.
pub const MAX_LISTING: u64 = 4 * 1024 * 1024 + 16 * 1024;
const SAMPLE: usize = 1500;
/// How much of earlier credits the list repeats.
const EARLIER: usize = 200;

/// Terms that let others use, change and share a benchmark, with a plain
/// description of each.
pub const LICENSES: [(&str, &str); 5] = [
    (
        "CC-BY-4.0",
        "Anyone may use and change it if they credit the author",
    ),
    ("CC0-1.0", "Anyone may use and change it without conditions"),
    (
        "CC-BY-SA-4.0",
        "Anyone may use and change it if they credit the author and share changes under these terms",
    ),
    ("MIT", "Software terms, keep the copyright notice"),
    ("Apache-2.0", "Software terms with a patent grant"),
];

const NEWER: &str = "it needs a newer version of Modelshot";

/// Look at the version of a file before anything else, because a later one
/// can have another shape. What is not readable at all is reported later.
pub fn readable(bytes: &[u8]) -> Result<(), Rejected> {
    #[derive(Deserialize)]
    struct Header {
        schema: u64,
    }
    match serde_json::from_slice(bytes) {
        Ok(Header { schema }) if schema != u64::from(SCHEMA) => Err(rejected(NEWER)),
        _ => Ok(()),
    }
}

fn rejected(detail: impl Into<String>) -> Rejected {
    Rejected(detail.into())
}

/// Characters that nobody sees, or that reorder what a reader sees. They can
/// make a text claim something else.
pub fn unseen(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{ad}'
                | '\u{61c}'
                | '\u{180e}'
                | '\u{200b}'..='\u{200f}'
                | '\u{2028}'..='\u{202e}'
                | '\u{2060}'..='\u{206f}'
                | '\u{feff}'
                | '\u{e0000}'..='\u{e007f}'
        )
}

/// One line of ordinary text.
fn line(value: &str, range: std::ops::RangeInclusive<usize>) -> bool {
    range.contains(&value.chars().count()) && value.trim() == value && !value.chars().any(unseen)
}

/// Whether a line is only wrong in what its author cannot see: a space at its
/// ends or an invisible character. Its length would be a puzzling reason then.
fn hides(value: &str, range: std::ops::RangeInclusive<usize>) -> bool {
    let seen: String = value.chars().filter(|c| !unseen(*c)).collect();
    range.contains(&seen.trim().chars().count()) && !value.trim().contains(['\n', '\r'])
}

fn word(value: &str) -> bool {
    (1..=64).contains(&value.len())
        && value
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
}

/// A word that is also safe as the start of a file name. Windows keeps some
/// names for devices, whatever follows their first dot.
pub fn label(value: &str) -> bool {
    let stem = value.split('.').next().unwrap_or_default();
    let device = ["con", "prn", "aux", "nul"]
        .iter()
        .any(|d| stem.eq_ignore_ascii_case(d))
        || stem.len() == 4
            && stem.ends_with(|c: char| c.is_ascii_digit())
            && ["com", "lpt"]
                .iter()
                .any(|d| stem[..3].eq_ignore_ascii_case(d));
    word(value) && value.starts_with(|c: char| c.is_ascii_alphanumeric()) && !device
}

fn language(value: &str) -> bool {
    (2..=3).contains(&value.len()) && value.bytes().all(|c| c.is_ascii_lowercase())
}

/// Whether a text can be a topic as it stands.
pub fn topic(value: &str) -> bool {
    (2..=24).contains(&value.len())
        && value
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}

fn tags(values: &[String]) -> bool {
    (1..=5).contains(&values.len())
        && values
            .iter()
            .enumerate()
            .all(|(i, tag)| topic(tag) && !values[..i].contains(tag))
}

fn licensed(value: &str) -> bool {
    LICENSES.iter().any(|(id, _)| *id == value)
}

/// Whether a text about terms starts with these ones, as "CC BY 4.0, see …"
/// starts with CC-BY-4.0.
fn grants(text: &str, license: &str) -> bool {
    let parts = |text: &str| -> Vec<String> {
        text.split(|c: char| !c.is_alphanumeric() && c != '.')
            .filter(|part| !part.is_empty())
            .map(str::to_uppercase)
            .collect()
    };
    parts(text).starts_with(&parts(license))
}

fn hex(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

/// A day that the calendar has, such as `2026-12-22`.
fn date(value: &str) -> bool {
    let shape = value.len() == 10
        && value.bytes().enumerate().all(|(i, c)| match i {
            4 | 7 => c == b'-',
            _ => c.is_ascii_digit(),
        });
    if !shape {
        return false;
    }
    let part = |from: usize, to: usize| value[from..to].parse::<u32>().unwrap_or(0);
    let (year, month, day) = (part(0, 4), part(5, 7), part(8, 10));
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 0,
    };
    year >= 2000 && (1..=days).contains(&day)
}

pub fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// An accent that is stored apart from its letter, as macOS does in the names
/// of files.
pub fn mark(c: char) -> bool {
    matches!(c, '\u{300}'..='\u{36f}')
}

/// One letter without its accent and in lower case. It stays one letter, so
/// that no position in a text moves.
pub fn plain(c: char) -> char {
    let c = match c {
        c if c.is_ascii() => return c.to_ascii_lowercase(),
        c => c.to_lowercase().next().unwrap_or(c),
    };
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => 'a',
        'ç' | 'ć' | 'č' => 'c',
        'ď' => 'd',
        'é' | 'è' | 'ê' | 'ë' | 'ē' | 'ė' | 'ę' | 'ě' => 'e',
        'ğ' => 'g',
        'í' | 'ì' | 'î' | 'ï' | 'ī' | 'į' => 'i',
        'ľ' => 'l',
        'ñ' | 'ń' | 'ň' => 'n',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' | 'ō' | 'ő' => 'o',
        'ř' => 'r',
        'ś' | 'š' | 'ş' | 'ș' => 's',
        'ť' | 'ţ' | 'ț' => 't',
        'ú' | 'ù' | 'û' | 'ü' | 'ū' | 'ů' | 'ű' | 'ų' => 'u',
        'ý' | 'ÿ' => 'y',
        'ź' | 'ž' | 'ż' => 'z',
        'ά' => 'α',
        'έ' => 'ε',
        'ή' => 'η',
        'ί' | 'ϊ' | 'ΐ' => 'ι',
        'ό' => 'ο',
        'ύ' | 'ϋ' | 'ΰ' => 'υ',
        'ώ' => 'ω',
        // The small sigma has a second form at the end of a word.
        'ς' => 'σ',
        'й' => 'и',
        'ё' => 'е',
        'ї' => 'і',
        c => c,
    }
}

/// Lowercase without accents, so that "matematicas" finds "Matemáticas".
pub fn fold(text: &str) -> String {
    let mut folded = String::with_capacity(text.len());
    for c in text.chars().filter(|c| !mark(*c)) {
        match c {
            'ß' | 'ẞ' => folded.push_str("ss"),
            c => folded.push(plain(c)),
        }
    }
    folded
}

/// Languages with an English name. A list can hold others by their code.
const LANGUAGES: [(&str, &str); 20] = [
    ("ar", "Arabic"),
    ("ca", "Catalan"),
    ("de", "German"),
    ("en", "English"),
    ("es", "Spanish"),
    ("eu", "Basque"),
    ("fr", "French"),
    ("gl", "Galician"),
    ("hi", "Hindi"),
    ("it", "Italian"),
    ("ja", "Japanese"),
    ("ko", "Korean"),
    ("nl", "Dutch"),
    ("pl", "Polish"),
    ("pt", "Portuguese"),
    ("ru", "Russian"),
    ("tr", "Turkish"),
    ("uk", "Ukrainian"),
    ("zh", "Chinese"),
    ("mul", "Several languages"),
];

/// The English name of a language, or its code when it has none here.
pub fn language_name(code: &str) -> String {
    let named = LANGUAGES.iter().find(|(known, _)| *known == code);
    named.map_or_else(|| code.to_uppercase(), |(_, name)| (*name).into())
}

/// The code of a language that somebody typed as its code or its English
/// name, in any case.
pub fn language_code(typed: &str) -> String {
    let typed = fold(typed.trim());
    let named = LANGUAGES.iter().find(|(_, name)| fold(name) == typed);
    named.map_or(typed, |(code, _)| (*code).into())
}

/// Topics from a line of text: "Math, everyday life" gives math and
/// everyday-life.
pub fn topics(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for part in text.split([',', ';', '\n']) {
        let words: Vec<_> = fold(part).split_whitespace().map(str::to_owned).collect();
        let topic = words.join("-");
        if !topic.is_empty() && !found.contains(&topic) {
            found.push(topic);
        }
    }
    found
}

/// What `credit` writes before the credits that a file had already.
const AUTHOR: &str = " · earlier author: ";
const TERMS: &str = " · earlier terms: ";

/// The start of an earlier credit, as one line. The file has it in full, and
/// the list repeats it for each benchmark.
fn brief(kept: &str) -> Option<String> {
    let kept: String = kept.chars().filter(|c| !unseen(*c)).collect();
    let mut line: String = kept.trim().chars().take(EARLIER).collect();
    if line.len() < kept.trim().len() {
        line.truncate(line.trim_end().len());
        line.push('…');
    }
    (!line.is_empty()).then_some(line)
}

/// A part of the description that an author fills in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    Title,
    Summary,
    Language,
    Topics,
    Author,
    Terms,
    Name,
}

/// A benchmark with the lines that describe it to a stranger. The pack inside
/// is unchanged, so the marketplace adds nothing to snapshots or packs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Listing {
    pub schema: u8,
    pub title: String,
    pub summary: String,
    pub language: String,
    pub tags: Vec<String>,
    pub license: String,
    pub pack: Pack,
}

/// The author of a pack, unless it only says that nobody named one.
fn named(author: &str) -> Option<&str> {
    let author = author.trim();
    (!matches!(author, "" | "Local author" | "Unknown")).then_some(author)
}

impl Listing {
    /// A pack to describe. It keeps its license when it is on the list.
    pub fn new(pack: Pack) -> Self {
        let before = pack.manifest.as_ref().map_or("", |m| m.license.as_str());
        let kept = LICENSES.iter().find(|(id, _)| grants(before, id));
        let (license, _) = kept.unwrap_or(&LICENSES[0]);
        Self {
            schema: SCHEMA,
            title: String::new(),
            summary: String::new(),
            language: "en".into(),
            tags: Vec::new(),
            license: (*license).into(),
            pack,
        }
    }

    /// Who made the pack, if it says so.
    pub fn author(&self) -> Option<&str> {
        named(&self.pack.manifest.as_ref()?.author)
    }

    /// Name the author and write the chosen terms into the pack, which then
    /// gets a new digest. Earlier terms and authors stay visible.
    pub fn credit(&mut self, author: &str) -> Result<(), Rejected> {
        let count = self.pack.families.len();
        let manifest = self.pack.manifest.get_or_insert_with(|| Manifest {
            schema: 1,
            source: "Original".into(),
            selection: "Complete pack".into(),
            ids: (1..=count).map(|i| format!("item-{i}")).collect(),
            ..Default::default()
        });
        if let Some(before) = earlier_author(manifest, author) {
            manifest.source = format!("{}{AUTHOR}{before}", manifest.source);
        }
        manifest.author = author.trim().into();
        let before = manifest.license.trim();
        if matches!(before, "" | "Private" | "Check original terms") {
            manifest.license.clone_from(&self.license);
        } else if !grants(before, &self.license) {
            manifest.license = format!("{}{TERMS}{before}", self.license);
        }
        // Say what is missing in the words of the form, not of the format.
        if let Some(problem) = self.problem() {
            return Err(rejected(problem));
        }
        self.pack.seal().map_err(|e| rejected(e.to_string()))?;
        Ok(())
    }

    /// The earlier author and the earlier terms that the pack still names.
    /// What they ask for applies beside the terms of this listing.
    pub fn earlier(&self) -> [Option<String>; 2] {
        let after = |text: &str, mark| Some(text.split_once(mark)?.1.replace(mark, ", "));
        match &self.pack.manifest {
            Some(m) => [after(&m.source, AUTHOR), after(&m.license, TERMS)],
            None => [None, None],
        }
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, Rejected> {
        if bytes.len() as u64 > MAX_LISTING {
            return Err(rejected("the file is larger than 4 MiB"));
        }
        readable(bytes)?;
        let listing: Self = serde_json::from_slice(bytes)
            // Never repeat text from the file, which can contain anything.
            .map_err(|e| {
                // Only a rule for the answers has a name from a fixed list.
                if e.to_string().starts_with("unknown variant") {
                    return rejected(NEWER);
                }
                let (line, column) = (e.line(), e.column());
                rejected(format!(
                    "it is not a listing, see line {line}, column {column}"
                ))
            })?;
        listing.validate()?;
        Ok(listing)
    }

    /// Everything that keeps the description from being published, in the
    /// order of the form.
    pub fn problems(&self) -> Vec<(Part, &'static str)> {
        let manifest = self.pack.manifest.as_ref();
        let author = manifest.map_or("", |m| m.author.as_str());
        [
            (
                Part::Title,
                line(&self.title, 3..=80),
                if hides(&self.title, 3..=80) {
                    "Give it a title without spaces at its ends or invisible characters. Type it again if you see none."
                } else {
                    "Give it a title of 3 to 80 characters on one line."
                },
            ),
            (
                Part::Summary,
                line(&self.summary, 20..=280),
                if hides(&self.summary, 20..=280) {
                    "Describe what it tests without spaces at the ends of the text or invisible characters. Type it again if you see none."
                } else {
                    "Describe what it tests in 20 to 280 characters on one line."
                },
            ),
            (
                Part::Language,
                language(&self.language),
                "Use a language code of two or three small letters, such as en or es.",
            ),
            (
                Part::Topics,
                tags(&self.tags),
                "Add 1 to 5 different topics of 2 to 24 lowercase letters, digits or hyphens.",
            ),
            (
                Part::Author,
                line(author, 2..=200),
                if hides(author, 2..=200) {
                    "Name an author without spaces at the ends or invisible characters. Type the name again if you see none."
                } else {
                    "Name an author in 2 to 200 characters on one line."
                },
            ),
            (
                Part::Terms,
                licensed(&self.license),
                "Choose CC-BY-4.0, CC0-1.0, CC-BY-SA-4.0, MIT or Apache-2.0 as the license.",
            ),
            (
                Part::Name,
                label(&self.pack.name) && label(&self.pack.version),
                "Use letters (ASCII), digits, hyphens, underscores or dots for the name and the version, and start both with a letter or digit. Windows keeps names such as aux and con.",
            ),
        ]
        .into_iter()
        .filter_map(|(part, fine, text)| (!fine).then_some((part, text)))
        .collect()
    }

    fn problem(&self) -> Option<&'static str> {
        self.problems().first().map(|(_, text)| *text)
    }

    pub fn validate(&self) -> Result<(), Rejected> {
        if self.schema != SCHEMA {
            return Err(rejected(NEWER));
        }
        if let Some(problem) = self.problem() {
            return Err(rejected(problem));
        }
        let terms = self.pack.manifest.as_ref().map(|m| m.license.as_str());
        if !terms.is_some_and(|terms| grants(terms, &self.license)) {
            return Err(rejected(
                "its description and its questions name different licenses",
            ));
        }
        self.pack.validate().map_err(|e| match e {
            Error::Version => rejected(NEWER),
            e => rejected(e.to_string()),
        })
    }

    /// SHA-256 of the questions alone. It finds a copy whatever its name, its
    /// author and its terms say.
    pub fn content(&self) -> Result<String, Rejected> {
        serde_json::to_vec(&self.pack.families)
            .map(|bytes| sha256(&bytes))
            .map_err(|e| rejected(e.to_string()))
    }

    pub fn file_name(&self) -> String {
        file_name(&self.pack.name, &self.pack.version)
    }

    /// Text that people seldom mean to publish. A pattern cannot find
    /// everything private, so this supports a reading and never replaces it.
    pub fn remarks(&self) -> Vec<Remark> {
        let mut found = Vec::new();
        let mut look = |place: &str, text: &str| {
            for (secret, what) in private_text(text) {
                let place = place.to_owned();
                let remark = Remark {
                    place,
                    what,
                    secret,
                };
                if !found.contains(&remark) {
                    found.push(remark);
                }
            }
        };
        look(
            "The description",
            &format!("{} {}", self.title, self.summary),
        );
        if let Some(m) = &self.pack.manifest {
            for (what, text) in [
                ("author", &m.author),
                ("source", &m.source),
                ("license", &m.license),
                ("selection", &m.selection),
            ] {
                look(&format!("The text about the {what}"), text);
            }
        }
        for (i, family) in self.pack.families.iter().enumerate() {
            // The number that the application and `show` give it. Many
            // identifiers begin with the word question themselves.
            let place = format!("Question {}", i + 1);
            if let Rubric::Written { criteria } = &family.rubric {
                look(&place, &criteria.join("\n"));
            }
            for example in &family.variants {
                for text in [&example.prompt, &example.reference, &example.rationale] {
                    look(&place, text);
                }
            }
        }
        found
    }

    /// The line of the list for this file, once it is validated.
    pub fn entry(&self, bytes: &[u8], added: &str) -> Result<Entry, Rejected> {
        let manifest = self
            .pack
            .manifest
            .as_ref()
            .ok_or_else(|| rejected("the benchmark has no author or license"))?;
        let mut grading = Vec::new();
        let mut skills = Vec::new();
        let mut levels = [0; 3];
        for family in &self.pack.families {
            let name = grading_key(&family.rubric);
            if !grading.iter().any(|g| g == name) {
                grading.push(name.to_owned());
            }
            if !skills.contains(&family.skill) {
                skills.push(family.skill.clone());
            }
            if let Some(level) = levels.get_mut(usize::from(family.difficulty.saturating_sub(1))) {
                *level += 1;
            }
        }
        let prompt = self
            .pack
            .families
            .first()
            .and_then(|f| f.variants.first())
            .map_or("", |e| e.prompt.trim());
        let mut end = prompt.len().min(SAMPLE);
        while !prompt.is_char_boundary(end) {
            end -= 1;
        }
        let mut sample = prompt[..end].to_owned();
        if end < prompt.len() {
            sample.push('…');
        }
        let [earlier_author, earlier_terms] = self.earlier().map(|text| brief(&text?));
        Ok(Entry {
            name: self.pack.name.clone(),
            version: self.pack.version.clone(),
            title: self.title.clone(),
            summary: self.summary.clone(),
            language: self.language.clone(),
            tags: self.tags.clone(),
            license: self.license.clone(),
            author: manifest.author.clone(),
            earlier_author,
            earlier_terms,
            fixed: manifest.fixed,
            questions: self.pack.families.len() as u32,
            levels,
            grading,
            skills,
            sample,
            bytes: bytes.len() as u64,
            sha256: sha256(bytes),
            digest: self
                .pack
                .fingerprint()
                .map_err(|e| rejected(e.to_string()))?,
            added: added.to_owned(),
            community: None,
        })
    }
}

pub fn file_name(name: &str, version: &str) -> String {
    // Neither part can contain the separator.
    format!("{name}@{version}.json")
}

/// Every word of `grading_key`. A list can already name rules that a later
/// version of Modelshot adds.
const GRADING: [&str; 5] = ["exact", "json-fields", "final-answer", "written", "rust"];

/// A stable word per grading rule. Clients translate it for their readers.
pub fn grading_key(rubric: &Rubric) -> &'static str {
    match rubric {
        Rubric::Exact => "exact",
        Rubric::JsonFields => "json-fields",
        Rubric::BbehV1 | Rubric::ShortV1 => "final-answer",
        Rubric::Written { .. } => "written",
        Rubric::Rust { .. } => "rust",
    }
}

/// What people call a grading rule, in the words of the editor.
pub fn grading_name(key: &str) -> &'static str {
    match key {
        "exact" => "Exact text",
        "json-fields" => "JSON fields",
        "final-answer" => "Short answer",
        "written" => "Written answer",
        "rust" => "Rust submission",
        _ => "Another rule",
    }
}

/// How the answers are graded, for someone who has not used that rule yet.
pub fn grading_detail(key: &str) -> &'static str {
    match key {
        "exact" => "The whole answer has to match the reference.",
        "json-fields" => "The answer is a JSON object, and every field counts.",
        "final-answer" => "Only the final answer counts, so a model can reason first.",
        "written" => "You or a judge model grade each answer by its criteria.",
        _ => "This kind of grading has its own rules.",
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Remark {
    pub place: String,
    pub what: &'static str,
    /// It looks like a credential, which stops a submission.
    pub secret: bool,
}

impl std::fmt::Display for Remark {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} contains {}", self.place, self.what)
    }
}

/// How the keys of common services begin, and the least that follows.
const KEYS: [(&str, usize); 6] = [
    ("sk-", 20),
    ("AIza", 30),
    ("ghp_", 30),
    ("github_pat_", 30),
    ("AKIA", 16),
    ("xoxb-", 20),
];

/// Every place where a word or a part of one starts like this. A key can touch
/// a colon, a slash or a quotation mark, but "task-" has no key inside.
fn starts<'a>(text: &'a str, with: &'a str) -> impl Iterator<Item = &'a str> {
    text.match_indices(with)
        .filter(|(at, _)| !text[..*at].ends_with(|c: char| c.is_ascii_alphanumeric()))
        .map(|(at, _)| &text[at + with.len()..])
}

/// What separates words, so a whole word stands between two of them.
fn parts(c: char) -> bool {
    c.is_whitespace() || "\"'`<>()[]{},;=".contains(c)
}

/// How often the kind of character changes within the words of a stretch. Names
/// change little, and letters by chance do it all the time.
fn jumble(text: &str) -> usize {
    let kind = |c: u8| match c {
        b'0'..=b'9' => 1,
        b'a'..=b'z' => 2,
        b'A'..=b'Z' => 3,
        _ => 0,
    };
    let kinds: Vec<u8> = text.bytes().map(kind).collect();
    let changes = kinds.windows(2);
    changes
        .filter(|w| w[0] != w[1] && w[0] > 0 && w[1] > 0)
        .count()
}

/// Whether a text has a key in it. A key is one stretch of letters, digits and
/// two signs, and the first place in a stretch that starts like one says all
/// there is to know about it.
fn has_key(text: &str) -> bool {
    let part = |c: char| c.is_ascii_alphanumeric() || "-_".contains(c);
    let digit = |text: &str| text.bytes().any(|c| c.is_ascii_digit());
    let mut at = 0;
    while let Some(skip) = text[at..].find(part) {
        let start = at + skip;
        let rest = &text[start..];
        let run = &rest[..rest.find(|c| !part(c)).unwrap_or(rest.len())];
        at = start + run.len();
        let marks = ['.', ':', '!', '?'];
        let before = text[..start].trim_end_matches(marks).chars().next_back();
        let after = text[at..].trim_start_matches(marks).chars().next();
        let alone = before.is_none_or(parts) && after.is_none_or(parts);
        let found = KEYS.into_iter().any(|(prefix, least)| {
            let Some(rest) = starts(run, prefix).next() else {
                return false;
            };
            // "sk" is also the start of names, as in the web address of an
            // article on sk-hynix. A key has a long piece or looks like chance.
            let named = prefix == "sk-" && !(alone && run.starts_with(prefix));
            let long = |piece: &str| piece.len() >= 16 && digit(piece);
            let chance = || rest.split(['-', '_']).any(long) || jumble(rest) >= 7;
            rest.len() >= least && digit(rest) && (!named || chance())
        });
        if found {
            return true;
        }
    }
    false
}

fn private_text(text: &str) -> Vec<(bool, &'static str)> {
    let mut found = Vec::new();
    if text.contains("-----BEGIN ") && text.contains("PRIVATE KEY-----") {
        found.push((true, "a private key"));
    }
    if has_key(text) {
        found.push((true, "what looks like an API key"));
    }
    let email = |word: &str| {
        let Some((user, host)) = word.split_once('@') else {
            return false;
        };
        let host = host.trim_end_matches(|c: char| ".:!?".contains(c));
        !user.is_empty()
            && host.rsplit_once('.').is_some_and(|(site, top)| {
                !site.is_empty()
                    && top.len() >= 2
                    && top.bytes().all(|c| c.is_ascii_alphabetic())
                    && !matches!(top, "example" | "test" | "invalid")
                    && !site.ends_with("example")
            })
    };
    if text
        .split(|c: char| c.is_whitespace() || "\"'`<>()[]{},;=*|/“”‘’«»".contains(c))
        .any(email)
    {
        found.push((false, "an email address"));
    }
    if ["/home/", "/Users/", "C:\\Users\\", "file://"]
        .into_iter()
        .any(|p| starts(text, p).next().is_some())
    {
        found.push((false, "a path from a personal computer"));
    }
    found
}

/// What the list says about a benchmark before it is downloaded.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub name: String,
    pub version: String,
    pub title: String,
    pub summary: String,
    pub language: String,
    pub tags: Vec<String>,
    pub license: String,
    pub author: String,
    /// Who wrote it before, and the terms it had then, which still apply and
    /// can ask for more than `license`. Lists from before these two fields
    /// say nothing about it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub earlier_author: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub earlier_terms: Option<String>,
    pub fixed: bool,
    pub questions: u32,
    /// How many questions the author placed at levels 1, 2 and 3.
    pub levels: [u32; 3],
    pub grading: Vec<String>,
    pub skills: Vec<String>,
    /// The start of the first question, never its answer.
    pub sample: String,
    pub bytes: u64,
    /// Of the listing file.
    pub sha256: String,
    /// Of the pack, as its manifest and every snapshot record it.
    pub digest: String,
    pub added: String,
    /// Only a marketplace with accounts has it. The file never contains it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub community: Option<Community>,
}

/// What a marketplace with accounts knows about a benchmark.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Community {
    /// The account that published it, which is verified. The author is not.
    pub publisher: String,
    pub downloads: u64,
    pub ratings: u32,
    /// The sum of all ratings, of 1 to 5 stars each.
    pub stars: u32,
    /// The day when the first version became public.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    /// The last day that `days` counts, in UTC.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<String>,
    /// The downloads of each day, the oldest first, and none from before the
    /// benchmark was public. Empty where only the total is known.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub days: Vec<u64>,
}

/// How many days of downloads a reader sees.
pub const RECENT: usize = 30;

/// Fewer ratings than these have no average. A single one of five stars would
/// look like the best benchmark of all.
pub const ENOUGH: u32 = 5;

impl Community {
    pub fn average(&self) -> Option<f32> {
        (self.ratings >= ENOUGH).then_some(self.stars as f32 / self.ratings as f32)
    }

    /// The downloads of the last 30 days and the last of these days. A younger
    /// benchmark has fewer days, which is not the same as days without any.
    pub fn recent(&self) -> Option<(&[u64], &str)> {
        let until = self.until.as_deref()?;
        let first = self.days.len().saturating_sub(RECENT);
        (!self.days.is_empty()).then(|| (&self.days[first..], until))
    }

    /// All downloads of the last 30 days, if they are known.
    pub fn lately(&self) -> Option<u64> {
        let (days, _) = self.recent()?;
        Some(days.iter().fold(0, |sum, n| sum.saturating_add(*n)))
    }

    fn sane(&self) -> bool {
        login(&self.publisher)
            && [&self.since, &self.until]
                .into_iter()
                .flatten()
                .all(|d| date(d))
            && self.days.len() <= 400
            && (u64::from(self.ratings)..=5 * u64::from(self.ratings))
                .contains(&u64::from(self.stars))
    }
}

/// The order of a list that comes with the newest first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Order {
    #[default]
    Newest,
    /// Of the last 30 days.
    Lately,
    /// Of all time.
    Downloads,
    Rating,
}

impl Order {
    /// The higher, the earlier. Those without an average come last, and few
    /// ratings move a benchmark less than many.
    pub fn score(self, entry: &Entry) -> u64 {
        let Some(community) = &entry.community else {
            return 0;
        };
        match self {
            Self::Newest => 0,
            Self::Lately => community.lately().unwrap_or(0),
            Self::Downloads => community.downloads,
            Self::Rating if community.average().is_none() => community.ratings.into(),
            Self::Rating => {
                let (stars, count) = (u64::from(community.stars), u64::from(community.ratings));
                1000 * (stars + 15) / (count + 5)
            }
        }
    }
}

/// The author that a pack already names, when it is someone else. A published
/// file keeps this name.
pub fn earlier_author<'a>(manifest: &'a Manifest, author: &str) -> Option<&'a str> {
    named(&manifest.author).filter(|before| *before != author.trim())
}

/// The name of a GitHub account. Those that a company manages have an
/// underscore.
pub fn login(value: &str) -> bool {
    (1..=39).contains(&value.len())
        && value
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"-_".contains(&c))
}

impl Entry {
    /// The description of a stranger is safe to show and to use in a path.
    pub fn sane(&self) -> bool {
        label(&self.name)
            && label(&self.version)
            && line(&self.title, 3..=80)
            && line(&self.summary, 20..=280)
            && language(&self.language)
            && tags(&self.tags)
            && licensed(&self.license)
            && line(&self.author, 2..=200)
            && [&self.earlier_author, &self.earlier_terms]
                .into_iter()
                .flatten()
                .all(|text| line(text, 1..=EARLIER + 1))
            && (1..=50).contains(&self.questions)
            && self.levels.iter().try_fold(0_u32, |n, x| n.checked_add(*x)) == Some(self.questions)
            && !self.grading.is_empty()
            && self.grading.len() <= GRADING.len()
            && self.grading.iter().all(|g| GRADING.contains(&g.as_str()))
            && self.skills.len() <= 50
            && self.skills.iter().all(|s| word(s))
            && !self.sample.trim().is_empty()
            && self.sample.len() <= SAMPLE + '…'.len_utf8()
            && (1..=MAX_LISTING).contains(&self.bytes)
            && hex(&self.sha256)
            && hex(&self.digest)
            && date(&self.added)
            && self.community.as_ref().is_none_or(Community::sane)
    }

    /// Every word of the query appears somewhere in the description.
    pub fn matches(&self, query: &str) -> bool {
        let text = fold(&format!(
            "{} {} {} {} {} {} {}",
            language_name(&self.language),
            self.title,
            self.summary,
            self.author,
            self.name,
            self.tags.join(" "),
            self.skills.join(" ")
        ));
        fold(query)
            .split_whitespace()
            .all(|word| text.contains(word))
    }

    /// The same benchmark, whatever its version.
    pub fn series(&self) -> String {
        self.name.to_lowercase()
    }
}
