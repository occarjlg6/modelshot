//! A benchmark as a text file that a person changes with an editor of their
//! own, where the application shows a form. The fields have the names of that
//! form and stand in its order.
//!
//! A sheet becomes a `Draft`, so both clients miss and refuse the same
//! things. It holds the whole draft: a benchmark that is written to a sheet
//! and saved again without a change is the same benchmark.
use crate::{
    Error,
    draft::{
        CRITERIA, Content, Credits, Draft, Gap, Grading, Kept, Part, Pasted, Place, Problem,
        Question, Unfit, bbeh_matches, former, label,
    },
    ensure_private,
    library::{self, KINDS, decode, kind},
    load_pack, read_file, read_input, require_new,
    rows::Rows,
    storage::{self, unwritable},
};
use modelshot_core::{
    bench::{Example, Manifest, Pack, Rubric, short},
    study::write_new,
};
use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{Error as _, IgnoredAny, MapAccess, SeqAccess, Visitor},
};
use serde_json::{Map, Value};
use std::{
    fmt,
    path::{Path, PathBuf},
};

/// The same questions take more room here than in a finished file, which is
/// held to its own limit when it is saved.
const MOST: u64 = 64 * 1024 * 1024;

/// How a reply is checked, by the word that a person writes for it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Rule {
    #[default]
    Short,
    Exact,
    Json,
    Written,
}

impl Rule {
    pub const ALL: [Self; 4] = [Self::Short, Self::Exact, Self::Json, Self::Written];

    pub fn key(self) -> &'static str {
        match self {
            Self::Short => "short",
            Self::Exact => "exact",
            Self::Json => "json",
            Self::Written => "written",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Short => "Short answer",
            Self::Exact => "Exact text",
            Self::Json => "JSON fields",
            Self::Written => "Written answer",
        }
    }

    /// What it accepts, in the words of the application.
    pub fn hint(self) -> &'static str {
        match self {
            Self::Short => {
                "Modelshot reads the final answer of the reply, as in “The answer is: 42”, also in bold or LaTeX. Capital letters, a final dot and the format of a number do not matter. Accents and extra words do. A unit that the question names can be left out, and an option can be given by its letter or its text."
            }
            Self::Exact => {
                "The whole reply must be this text, with the same spaces and capital letters."
            }
            Self::Json => {
                "The reply must be one JSON object with the same fields and values. Their order does not matter."
            }
            Self::Written => "A person scores each reply afterwards, against the criteria.",
        }
    }

    pub fn grading(self) -> Grading {
        match self {
            Self::Short => Grading::Final,
            Self::Exact => Grading::Exact,
            Self::Json => Grading::Fields,
            Self::Written => Grading::Written,
        }
    }
}

impl From<Grading> for Rule {
    fn from(grading: Grading) -> Self {
        match grading {
            Grading::Final => Self::Short,
            Grading::Exact => Self::Exact,
            Grading::Fields => Self::Json,
            Grading::Written => Self::Written,
        }
    }
}

/// The rule of a finished question: its name and what it accepts. A program is
/// checked by running it, which only the built-in questions do.
pub fn rule(rubric: &Rubric) -> Option<(&'static str, &'static str)> {
    let rule = match rubric {
        Rubric::BbehV1 => {
            return Some((
                "Short answer (BBEH v1)",
                "BBEH v1 is the first rule for short answers. It reads what follows “The answer is” or “The final answer is”, written exactly like that and not in bold, or a reply that is only the answer. In the answer itself, capital letters and a final dot do not matter. Accents do.",
            ));
        }
        Rubric::ShortV1 => Rule::Short,
        Rubric::Exact => Rule::Exact,
        Rubric::JsonFields => Rule::Json,
        Rubric::Written { .. } => Rule::Written,
        Rubric::Rust { .. } => return None,
    };
    Some((rule.name(), rule.hint()))
}

/// Text on one line, or a list of its lines, because JSON has no other way to
/// break one.
#[derive(Clone, Debug, Default, PartialEq)]
struct Text(String);

impl Text {
    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl From<&str> for Text {
    fn from(text: &str) -> Self {
        Self(text.to_owned())
    }
}

impl Serialize for Text {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        if self.0.contains('\n') {
            to.collect_seq(self.0.split('\n'))
        } else {
            to.serialize_str(&self.0)
        }
    }
}

struct Lines;

impl<'de> Visitor<'de> for Lines {
    type Value = Text;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("text between quotes, or a list of its lines")
    }

    fn visit_str<E>(self, text: &str) -> Result<Text, E> {
        Ok(text.into())
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut from: A) -> Result<Text, A::Error> {
        let mut lines: Vec<String> = Vec::new();
        while let Some(line) = from.next_element()? {
            lines.push(line);
        }
        Ok(Text(lines.join("\n")))
    }
}

impl<'de> Deserialize<'de> for Text {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        from.deserialize_any(Lines)
    }
}

/// An answer. One that is data can stand here as it is, without the signs
/// that JSON needs inside of quotes.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
enum Answer {
    Text(Text),
    Data(Map<String, Value>),
}

impl Default for Answer {
    fn default() -> Self {
        Self::Text(Text::default())
    }
}

struct Reply;

impl<'de> Visitor<'de> for Reply {
    type Value = Answer;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("text between quotes, a list of its lines, or fields between { and }")
    }

    fn visit_str<E: serde::de::Error>(self, text: &str) -> Result<Answer, E> {
        Lines.visit_str(text).map(Answer::Text)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, from: A) -> Result<Answer, A::Error> {
        Lines.visit_seq(from).map(Answer::Text)
    }

    fn visit_map<A: MapAccess<'de>>(self, mut from: A) -> Result<Answer, A::Error> {
        let mut fields = Map::new();
        while let Some((name, value)) = from.next_entry()? {
            if fields.insert(name, value).is_some() {
                return Err(A::Error::custom(
                    "twice, expected each field of an answer once",
                ));
            }
        }
        Ok(Answer::Data(fields))
    }
}

impl<'de> Deserialize<'de> for Answer {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        from.deserialize_any(Reply)
    }
}

impl Answer {
    /// Data only when it says the same, letter by letter, once it is read.
    fn of(text: &str, rule: Rule) -> Self {
        if rule == Rule::Json
            && let Ok(fields) = serde_json::from_str::<Map<String, Value>>(text)
            && serde_json::to_string(&fields).is_ok_and(|same| same == text)
        {
            return Self::Data(fields);
        }
        Self::Text(text.into())
    }
}

fn level<'de, D: Deserializer<'de>>(from: D) -> Result<u8, D::Error> {
    struct Level;
    impl Visitor<'_> for Level {
        type Value = u8;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a level of 1, 2 or 3")
        }

        fn visit_u64<E: serde::de::Error>(self, n: u64) -> Result<u8, E> {
            u8::try_from(n)
                .ok()
                .filter(|n| (1..=3).contains(n))
                .ok_or_else(|| E::invalid_value(serde::de::Unexpected::Unsigned(n), &self))
        }
    }
    from.deserialize_any(Level)
}

/// One version of a question that has several.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Version {
    question: Text,
    answer: Answer,
    explanation: Text,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Asked {
    #[serde(skip_serializing_if = "Option::is_none")]
    question: Option<Text>,
    rule: Rule,
    #[serde(skip_serializing_if = "Option::is_none")]
    ask_to_finish: Option<bool>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    criteria: Vec<Text>,
    #[serde(skip_serializing_if = "Option::is_none")]
    answer: Option<Answer>,
    #[serde(skip_serializing_if = "Option::is_none")]
    explanation: Option<Text>,
    #[serde(skip_serializing_if = "Option::is_none")]
    versions: Option<Vec<Version>>,
    topic: Text,
    skill: Text,
    #[serde(deserialize_with = "level")]
    level: u8,
    #[serde(skip_serializing_if = "Text::is_empty")]
    id: Text,
}

impl Default for Asked {
    fn default() -> Self {
        Self {
            question: None,
            rule: Rule::default(),
            ask_to_finish: None,
            criteria: Vec::new(),
            answer: None,
            explanation: None,
            versions: None,
            topic: "general".into(),
            skill: "general".into(),
            level: 2,
            id: Text::default(),
        }
    }
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Sheet {
    /// For whoever opens the file. Nothing reads it.
    #[serde(skip_serializing_if = "Text::is_empty")]
    about: Text,
    name: Text,
    version: Text,
    author: Text,
    source: Text,
    #[serde(alias = "licence")]
    license: Text,
    selection: Text,
    #[serde(skip_serializing_if = "Option::is_none")]
    seed: Option<u64>,
    rotating: bool,
    questions: Vec<Asked>,
}

/// What a person leaves out has the value of an empty form.
impl Default for Sheet {
    fn default() -> Self {
        let mut empty = Draft::new(Grading::Final);
        empty.content.questions.clear();
        Self::of(&empty, None)
    }
}

impl Asked {
    fn of(question: &Question, rotating: bool, known: bool) -> Self {
        let rule = Rule::from(question.grading);
        let version = |v: &Example| Version {
            question: Text(v.prompt.clone()),
            answer: Answer::of(&v.reference, rule),
            explanation: Text(v.rationale.clone()),
        };
        let mut asked = Self {
            rule,
            ask_to_finish: (rule == Rule::Short).then_some(question.finish),
            criteria: match rule {
                Rule::Written => question.criteria.iter().cloned().map(Text).collect(),
                _ => Vec::new(),
            },
            topic: Text(question.topic.clone()),
            skill: Text(question.skill.clone()),
            level: question.difficulty,
            // The place of a new question names it. An older one keeps its
            // ID wherever it moves.
            id: if known {
                Text(question.id.clone())
            } else {
                Text::default()
            },
            ..Self::default()
        };
        if rotating {
            asked.versions = Some(question.versions.iter().map(version).collect());
        } else {
            let one = question.versions.first().map(version).unwrap_or_default();
            asked.question = Some(one.question);
            asked.answer = Some(one.answer);
            asked.explanation = Some(one.explanation);
        }
        asked
    }

    /// The question at place `n`, or why it cannot be understood.
    fn question(self, n: usize) -> Result<Question, String> {
        let alone = self.question.is_some() || self.answer.is_some() || self.explanation.is_some();
        let versions = match self.versions {
            Some(_) if alone => {
                return Err(format!(
                    "Question {n} has versions, so its question, answer and explanation belong inside of them"
                ));
            }
            Some(versions) if !versions.is_empty() => versions,
            _ => vec![Version {
                question: self.question.unwrap_or_default(),
                answer: self.answer.unwrap_or_default(),
                explanation: self.explanation.unwrap_or_default(),
            }],
        };
        if self.criteria.len() > CRITERIA {
            return Err(format!(
                "Question {n} has {} criteria. Keep up to {CRITERIA}",
                self.criteria.len()
            ));
        }
        let mut criteria: Vec<String> = self.criteria.into_iter().map(|c| c.0).collect();
        if criteria.is_empty() {
            criteria.push(String::new());
        }
        let mut examples = Vec::with_capacity(versions.len());
        for version in versions {
            let reference = match version.answer {
                Answer::Text(text) => text.0,
                Answer::Data(fields) if self.rule == Rule::Json => {
                    Value::Object(fields).to_string()
                }
                Answer::Data(_) => {
                    return Err(format!(
                        "Question {n} has an answer between {{ and }}, which needs the rule json. For any other rule, write the answer between quotes"
                    ));
                }
            };
            examples.push(Example {
                prompt: version.question.0,
                reference,
                rationale: version.explanation.0,
            });
        }
        Ok(Question {
            key: n,
            id: self.id.0,
            topic: self.topic.0,
            skill: self.skill.0,
            difficulty: self.level,
            grading: self.rule.grading(),
            criteria,
            finish: self.ask_to_finish.unwrap_or(true),
            versions: examples,
            selected: true,
            trial: String::new(),
            bbeh: false,
            former: false,
        })
    }
}

impl Sheet {
    fn of(draft: &Draft, seed: Option<u64>) -> Self {
        let content = &draft.content;
        let credits = &content.credits;
        let chosen = content.questions.iter().filter(|q| q.selected);
        Self {
            about: Text::default(),
            name: Text(content.name.clone()),
            version: Text(content.version.clone()),
            author: Text(credits.author.clone()),
            source: Text(credits.source.clone()),
            license: Text(credits.license.clone()),
            selection: Text(credits.selection.clone()),
            seed,
            rotating: content.rotating,
            questions: chosen
                .map(|q| Asked::of(q, content.rotating, draft.existing))
                .collect(),
        }
    }

    fn draft(self) -> Result<Draft, String> {
        if self.questions.is_empty() {
            return Err("It has no questions. Write at least one in its list of questions".into());
        }
        let asked = self.questions.into_iter().enumerate();
        let mut questions = asked
            .map(|(i, asked)| asked.question(i + 1))
            .collect::<Result<Vec<_>, _>>()?;
        let placed = questions.iter().any(|q| q.id.trim().is_empty());
        name(&mut questions);
        // The only draft that takes a sampling seed is that of a benchmark
        // which already has one.
        let mut draft = Draft::edit(Pack {
            name: String::new(),
            version: String::new(),
            families: Vec::new(),
            manifest: Some(Manifest {
                seed: self.seed,
                ..Manifest::default()
            }),
        });
        draft.existing = false;
        draft.parent = None;
        draft.placed = placed;
        draft.content = Content {
            name: self.name.0,
            version: self.version.0,
            credits: Credits {
                author: self.author.0,
                source: self.source.0,
                license: self.license.0,
                selection: self.selection.0,
            },
            rotating: self.rotating,
            questions,
        };
        Ok(draft)
    }
}

/// Give an ID to every question that has none, after the highest number in
/// use, so that it does not take the ID of one that was removed in between.
fn name(questions: &mut [Question]) {
    let number = |q: &Question| label(&q.id).strip_prefix("question-")?.parse::<u32>().ok();
    let highest = questions.iter().filter_map(number).max().unwrap_or(0);
    let mut last = u64::from(highest);
    for question in questions.iter_mut().filter(|q| q.id.trim().is_empty()) {
        last += 1;
        question.id = format!("question-{last}");
    }
}

/// The file name in a command, if a terminal takes it without quotes.
fn typed(path: &Path) -> &str {
    let plain = |c: char| c.is_ascii_alphanumeric() || "-_./".contains(c);
    path.to_str()
        .filter(|text| text.chars().all(plain) && !text.starts_with('-'))
        .unwrap_or("FILE")
}

fn about(path: &Path) -> Text {
    let file = typed(path);
    Text(format!(
        "\
A benchmark to change with any text editor. Modelshot ignores these lines.
See what is missing: modelshot benchmark check {file}
Save it to your library: modelshot benchmark save {file}
rule says how a reply is checked: short, exact, json or written.
short reads the final answer of a reply. With ask_to_finish, the model is asked to end with \"The answer is: …\".
exact wants the whole reply letter by letter, and json an object with the same fields.
written is for a person, who scores each reply against criteria, a list of what a good answer must do.
Long text can be a list of its lines, like this one. The model never reads the explanation.
To add a question, copy one from its {{ to its }}, put a comma between the two, and remove the id of the copy if it has one.
A question needs its text and its answer. The rest can be left out, and an id is then chosen for you.
level is 1 for easy, 2 for medium or 3 for hard. topic and skill are words of your own, and the results are grouped by them.
With rotating true, every question has versions in place of its question, answer and explanation: a list of 3 or more, each with a question, an answer and an explanation between {{ and }}."
    ))
}

/// Write a draft to a new file. `seed` is the sampling seed of the benchmark
/// that it was made from.
pub fn write(draft: &Draft, seed: Option<u64>, path: &Path) -> Result<(), Error> {
    if KINDS.contains(&kind(path).as_str()) {
        return Err(Error::SheetName(path.into()));
    }
    require_new(path)?;
    let mut sheet = Sheet::of(draft, seed);
    ensure_private(&sheet)?;
    sheet.about = about(path);
    let mut bytes = serde_json::to_vec_pretty(&sheet)?;
    bytes.push(b'\n');
    write_new(path, &bytes).map_err(|e| unwritable(path, e))
}

/// The draft in a file that somebody changed.
pub fn read(path: &Path) -> Result<Draft, Error> {
    let wrong = |detail| Error::Input(path.into(), detail);
    let text = decode(&read_file(path, MOST)?);
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    let sheet: Sheet = serde_json::from_str(text).map_err(|e| wrong(trouble(&e)))?;
    ensure_private(&sheet)?;
    sheet.draft().map_err(wrong)
}

/// How the files of `Home::leave_draft()` begin.
const LEFT: &str = "unsaved-benchmark";

impl storage::Home {
    /// Keep a benchmark that is being written when the program has to end
    /// without a question, as a Mac does with Cmd+Q and when someone signs out.
    pub fn leave_draft(&self, draft: &Draft, pasted: Option<Pasted>) -> Result<(), Error> {
        let kept = Kept::of(draft, pasted);
        ensure_private(&kept)?;
        // All windows end together when somebody signs out. Without the lock
        // the draft is still worth writing.
        let _hold = self.lock().ok();
        let path = self.0.join(storage::free_name(&self.0, LEFT, "json"));
        write_new(&path, &serde_json::to_vec(&kept)?).map_err(|e| unwritable(&path, e))
    }

    /// The file of the benchmark that was left first and still waits.
    pub fn first_left(&self) -> Option<PathBuf> {
        let names = std::fs::read_dir(&self.0).ok()?.flatten();
        // Recovery removes the file. Only take names that leave_draft writes.
        let left = names.filter_map(|entry| {
            let name = entry.file_name();
            let stem = name.to_str()?.strip_suffix(".json")?;
            if stem != LEFT {
                let suffix = stem.strip_prefix(LEFT)?.strip_prefix('-')?;
                let n = suffix.parse::<u32>().ok()?;
                if n < 2 || n.to_string() != suffix {
                    return None;
                }
            }
            let meta = entry.metadata().ok()?;
            meta.is_file().then(|| (meta.modified().ok(), entry.path()))
        });
        left.min().map(|(_, path)| path)
    }

    /// The benchmark that was left this way, which is back in a window from
    /// now on. One that cannot be read is put aside, and the error names it.
    pub fn left_draft(&self) -> Option<Result<(Draft, Option<Pasted>), Error>> {
        self.first_left()?;
        let _hold = self.lock().ok();
        // Another window may have taken it up meanwhile.
        let path = self.first_left()?;
        let read = |path: &Path| -> Result<Kept, Error> {
            let kept = serde_json::from_slice(&read_file(path, MOST)?)
                .map_err(|e| Error::Input(path.into(), trouble(&e)))?;
            ensure_private(&kept)?;
            Ok(kept)
        };
        match read(&path) {
            Ok(mut kept) => {
                let _ = std::fs::remove_file(&path);
                let pasted = kept.pasted.take();
                Some(Ok((kept.draft(), pasted)))
            }
            Err(error) => {
                let aside = storage::free_name(&self.0, "unreadable-benchmark", "json");
                let aside = self.0.join(aside);
                Some(Err(match std::fs::rename(&path, &aside) {
                    Ok(()) => read(&aside).err().unwrap_or(error),
                    Err(_) => error,
                }))
            }
        }
    }
}

/// What is wrong with the text of a sheet. It never repeats a value, which
/// could be private.
fn trouble(error: &serde_json::Error) -> String {
    let text = error.to_string();
    let text = text
        .rsplit_once(" at line ")
        .map_or(&*text, |(text, _)| text);
    let (start, wanted) = text.rsplit_once(", expected ").unwrap_or((text, ""));
    let wanted = wanted.replace('`', "");
    let wanted = wanted.trim_start_matches("one of ");
    let field = start.split('`').nth(1).unwrap_or_default();
    let what = if error.is_eof() {
        "the text ends before its last bracket or quote is closed".into()
    } else if text.starts_with("control character") {
        "a text between quotes goes on in the next line. Write it as a list of lines".into()
    } else if !error.is_data() {
        format!("this is not valid JSON, {}", text.replace('`', ""))
    } else if start.starts_with("unknown field") {
        // Only a name that could be a slip of the pen is shown.
        let slip = !field.is_empty() && label(field) == field && ensure_private(&field).is_ok();
        let named = if slip {
            format!("there is no field {field:?} here")
        } else {
            "there is a field that does not belong here".into()
        };
        format!("{named}. The fields are {wanted}")
    } else if start.starts_with("duplicate field") {
        format!("the field {field:?} is there twice")
    } else {
        match wanted {
            "a boolean" => "expected true or false".into(),
            "a string" => "expected text between quotes".into(),
            "a sequence" => "expected a list between [ and ]".into(),
            "u64" => "expected a whole number".into(),
            "" => "there is something unexpected".into(),
            text if text.starts_with("struct ") => "expected fields between { and }".into(),
            text => format!("expected {text}"),
        }
    };
    format!("Line {}, column {}: {what}", error.line(), error.column())
}

/// What a person may bring: a finished benchmark, one that is being written,
/// or the rows of a spreadsheet.
pub enum Opened {
    Benchmark(Pack),
    Sheet(Box<Draft>),
    Rows(Rows),
}

/// Tells a sheet from a finished benchmark, and both from the file of a
/// marketplace, without reading the rest.
#[derive(Default, Deserialize)]
struct Peek {
    families: Option<IgnoredAny>,
    questions: Option<IgnoredAny>,
    schema: Option<IgnoredAny>,
    pack: Option<IgnoredAny>,
}

impl Peek {
    fn of(path: &Path) -> Self {
        let text = read_file(path, MOST).map(|bytes| decode(&bytes));
        let text = text.unwrap_or_default();
        let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
        serde_json::from_str(text).unwrap_or_default()
    }

    /// A benchmark inside of the description that a marketplace shows.
    fn listed(&self) -> bool {
        self.schema.is_some() && self.pack.is_some()
    }
}

/// What a file is that somebody takes for a finished benchmark.
pub(crate) fn unfinished(path: &Path) -> Option<Error> {
    let file = Peek::of(path);
    if file.listed() {
        return Some(Error::Listed(path.into()));
    }
    let sheet = file.questions.is_some() && file.families.is_none();
    sheet.then(|| Error::Unfinished(path.into()))
}

pub fn open(path: &Path) -> Result<Opened, Error> {
    let kind = kind(path);
    if KINDS[1..].contains(&kind.as_str()) {
        let (_, rows) = library::questions(path)?;
        return Ok(Opened::Rows(rows));
    }
    let finished = || {
        let file = Peek::of(path);
        file.families.is_some() || file.listed()
    };
    if kind == KINDS[0] || finished() {
        load_pack(path).map(Opened::Benchmark)
    } else {
        read(path).map(|draft| Opened::Sheet(Box::new(draft)))
    }
}

/// A finished benchmark as it is, to look at it question by question.
pub fn finished(pack: Pack) -> Draft {
    let version = pack.version.clone();
    let selection = pack.manifest.as_ref().map(|m| m.selection.clone());
    let families = pack.families.iter();
    let old = families.map(|f| (f.rubric == Rubric::BbehV1, former(f)));
    let old: Vec<(bool, bool)> = old.collect();
    let mut draft = Draft::edit(pack);
    for (question, old) in draft.content.questions.iter_mut().zip(old) {
        (question.bbeh, question.former) = old;
    }
    draft.content.version = version;
    if let Some(selection) = selection {
        draft.content.credits.selection = selection;
    }
    draft
}

/// Everything that is wrong with a benchmark file that cannot be used, as far
/// as it can be told question by question.
pub fn flaws(path: &Path) -> Vec<String> {
    let Ok(pack) = read_input::<Pack>(path, MOST) else {
        return Vec::new();
    };
    if ensure_private(&pack).is_err() {
        return Vec::new();
    }
    finished(pack).gaps().iter().map(told).collect()
}

/// A gap with its place in words, by the names of the fields in a sheet.
pub fn told(gap: &Gap) -> String {
    let field = match gap.place {
        Place::Question(_, _, part) => match part {
            Part::Ask => ", question",
            Part::Answer => ", answer",
            Part::Why => ", explanation",
            Part::Criterion(i) => {
                return format!("{}, criterion {}: {}", gap.whose, i + 1, gap.problem);
            }
            Part::Id => ", id",
            Part::Topic => ", topic",
            Part::Skill => ", skill",
            Part::Versions => ", versions",
        },
        _ => "",
    };
    let next = match &gap.problem {
        Problem::Credits(names) => {
            let each = if names.len() == 1 { "this" } else { "each" };
            let names = names.join(", ");
            return format!("{names}: Fill {each} in, on one line of up to 4 KiB.");
        }
        Problem::RepeatsId(_) => " Remove this id or write another one.",
        Problem::Unmatched(Unfit::Signs | Unfit::Long) => " In a sheet that is the rule exact.",
        Problem::Versions => {
            r#" In a sheet they are a list: "versions": [{"question": "...", "answer": "..."}, ...]"#
        }
        _ => "",
    };
    format!("{}{field}: {}{next}", gap.whose, gap.problem)
}

/// What an author should know although it keeps nobody from saving, or from
/// using a benchmark that is finished.
pub fn remarks(draft: &Draft) -> Vec<String> {
    let content = &draft.content;
    let mut found = Vec::new();
    let mut renamed = |place: String, text: &str| {
        let saved = label(text);
        if !saved.is_empty() && saved != text.trim() {
            found.push(format!("{place}: It is saved as {saved}."));
        }
    };
    renamed("Name".into(), &content.name);
    renamed("Version".into(), &content.version);
    let mut silent = 0;
    for (i, q) in content.questions.iter().enumerate() {
        for (field, text) in [("topic", &q.topic), ("skill", &q.skill), ("id", &q.id)] {
            renamed(format!("Question {}, {field}", i + 1), text);
        }
    }
    for (i, q) in content.questions.iter().enumerate() {
        let used = draft.used(q);
        let mut say = |field: &str, text: &str| {
            found.push(format!("Question {}, {field}: {text}", i + 1));
        };
        if q.versions.len() > used.len() {
            say(
                "versions",
                "Only the first one is saved, because rotating is false.",
            );
        }
        if q.grading != Grading::Written && q.criteria.iter().any(|c| !c.trim().is_empty()) {
            say(
                "criteria",
                "They are left out, because the rule is not written.",
            );
        }
        for version in used {
            let answer = &version.reference;
            if q.grading == Grading::Exact && !answer.is_empty() && answer.trim() != answer {
                say(
                    "answer",
                    "There is a space or an empty line at an end of this text. The reply must have it too.",
                );
            }
            if q.bbeh && !bbeh_matches(answer) {
                say("answer", "Under BBEH v1 no reply can match this text.");
            }
            if q.grading == Grading::Final && short::decimal(answer) {
                say(
                    "answer",
                    "This is read as a decimal number. For more than a thousand, write it without the point.",
                );
            }
        }
        let asks = |v: &Example| v.prompt.contains("answer is");
        silent += usize::from(q.grading == Grading::Final && !q.finish && !used.iter().all(asks));
    }
    let first = content.questions.iter().filter(|q| q.bbeh).count();
    if first > 0 {
        let who = if first == 1 {
            "1 question uses".into()
        } else {
            format!("{first} questions use")
        };
        found.push(format!(
            "{who} BBEH v1, the first rule for short answers. It gives no credit to “Answer: X” or “**The answer is:** X”. A sheet written with modelshot benchmark edit uses the present rule."
        ));
    }
    if silent > 0 {
        let who = if silent == 1 {
            "1 question with a short answer does".into()
        } else {
            format!("{silent} questions with a short answer do")
        };
        found.push(format!(
            "{who} not ask the model to end with “The answer is: …”, so a right reply that explains itself can get no credit. In a sheet, ask_to_finish adds that line."
        ));
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use modelshot_core::bench::Family;

    /// A folder that goes away with the test.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let folder = format!("modelshot-sheet-{name}-{}", std::process::id());
            let folder = std::env::temp_dir().join(folder);
            std::fs::create_dir(&folder).unwrap();
            Self(folder)
        }

        /// What somebody typed, read as a sheet.
        fn typed(&self, text: &str) -> Result<Draft, String> {
            let path = self.0.join("typed.json");
            std::fs::write(&path, text).unwrap();
            read(&path).map_err(|e| e.to_string())
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn recovering_drafts_leaves_personal_copies_alone() {
        let folder = Folder::new("drafts");
        let home = storage::Home(folder.0.clone());
        let draft = Draft::new(Grading::Final);
        home.leave_draft(&draft, None).unwrap();
        home.leave_draft(&draft, None).unwrap();
        let original = home.0.join("unsaved-benchmark.json");
        let backup = home.0.join("unsaved-benchmark-backup.json");
        std::fs::copy(&original, &backup).unwrap();
        for _ in 0..2 {
            home.left_draft().unwrap().unwrap();
        }
        assert!(home.left_draft().is_none());
        assert!(backup.is_file());
        for suffix in ["-1", "-02", "-+2", "s", "-2.copy"] {
            std::fs::write(home.0.join(format!("{LEFT}{suffix}.json")), "{}").unwrap();
        }
        std::fs::create_dir(&original).unwrap();
        assert!(home.first_left().is_none());
    }

    fn example(prompt: &str, reference: &str, rationale: &str) -> Example {
        Example {
            prompt: prompt.into(),
            reference: reference.into(),
            rationale: rationale.into(),
        }
    }

    /// Every rule, with texts that a careless copy would change.
    fn pack(fixed: bool) -> Pack {
        let written = Rubric::Written {
            criteria: vec!["Names two causes\nand a date".into(), " Is short ".into()],
        };
        let texts = [
            (Rubric::ShortV1, "Paris"),
            (Rubric::ShortV1, "2, 3"),
            (Rubric::Exact, " a \"quote\"\r\n\tand\\more\n\n"),
            (Rubric::Exact, r#"{"a":1}"#),
            (Rubric::JsonFields, r#"{"a":1,"b":[true,null,"ñ"]}"#),
            (Rubric::JsonFields, "{ \"b\": 1.50,\n \"a\": 1e3 }"),
            (Rubric::JsonFields, r#"{"a":18446744073709551615}"#),
            (
                written.clone(),
                "The author gave no model answer. Judge by the criteria.",
            ),
            (written, "Two causes:\n1. …\n2. …"),
        ];
        let ending = format!("\n\n{}", crate::draft::FINISH);
        let families = texts.into_iter().enumerate();
        let mut pack = Pack {
            name: "Every-rule".into(),
            version: "1.9".into(),
            families: families
                .map(|(i, (rubric, reference))| Family {
                    category: "history".into(),
                    skill: "dates_2".into(),
                    difficulty: (i % 3 + 1) as u8,
                    rubric,
                    variants: (0..if fixed { 1 } else { 3 })
                        .map(|j| match i {
                            0 => example(&format!("Which {j}?{ending}"), reference, "So it is."),
                            1 => example(
                                &format!(" Two\r\nlines\n{j} \n"),
                                reference,
                                "The author gave no explanation.",
                            ),
                            _ => example(&format!("{i} {j}"), reference, "First.\nSecond."),
                        })
                        .collect(),
                })
                .collect(),
            manifest: Some(Manifest {
                schema: 1,
                fixed,
                author: "Ana \"the\" author".into(),
                source: "https://example.org/a?b=c".into(),
                license: "CC BY 4.0".into(),
                selection: "All of them".into(),
                seed: Some(u64::MAX),
                ids: (0..9).map(|i| format!("id-{}", 9 - i)).collect(),
                sha256: String::new(),
            }),
        };
        pack.seal().unwrap();
        pack
    }

    #[test]
    fn a_benchmark_comes_back_from_its_sheet_as_it_was() {
        let folder = Folder::new("lossless");
        let old = serde_json::from_str(include_str!("../../../examples/dispatch.json")).unwrap();
        for (i, pack) in [pack(true), pack(false), old].into_iter().enumerate() {
            let path = folder.0.join(format!("{i}.json"));
            let draft = Draft::edit(pack.clone());
            let seed = pack.manifest.as_ref().and_then(|m| m.seed);
            write(&draft, seed, &path).unwrap();
            let again = read(&path).unwrap();
            assert_eq!(again.content, draft.content);
            let saved = again.pack().unwrap();
            assert_eq!(saved.families, pack.families);
            assert_eq!(saved.name, pack.name);
            let manifest = saved.manifest.unwrap();
            assert!(manifest.selection.contains(&pack.fingerprint().unwrap()));
            if let Some(before) = pack.manifest {
                let same = Manifest {
                    selection: before.selection.clone(),
                    sha256: before.sha256.clone(),
                    ..manifest
                };
                assert_eq!(same, before);
            }
            // A sheet is never replaced.
            assert!(matches!(write(&draft, seed, &path), Err(Error::Exists(_))));
        }
    }

    #[test]
    fn a_benchmark_keeps_its_former_last_line_and_a_new_version_gets_the_present_one() {
        let former = "End your reply with one line in this form: The answer is: X";
        for rule in [Rubric::BbehV1, Rubric::ShortV1] {
            let mut old = library::example().unwrap();
            for family in &mut old.families {
                family.rubric = rule.clone();
                family.variants[0].prompt += &format!("\n\n{former}");
            }
            // This one asks for no form at all.
            let plain = "Compute X and Y.";
            old.families[1].variants[0].prompt = plain.into();
            let prompts = |pack: Pack| -> Vec<String> {
                let families = pack.families.into_iter();
                families.map(|mut f| f.variants.remove(0).prompt).collect()
            };
            let kept = finished(old.clone());
            assert_eq!(prompts(kept.pack().unwrap()), prompts(old.clone()));
            let asked = &kept.content.questions[0];
            assert!(asked.finish && !asked.versions[0].prompt.contains("End your reply"));
            assert!(!kept.content.questions[1].finish);
            let now = prompts(Draft::edit(old.clone()).pack().unwrap());
            let new = |prompt: String| prompt.replace(former, crate::draft::FINISH);
            assert_eq!(now, prompts(old).into_iter().map(new).collect::<Vec<_>>());
        }
    }

    #[test]
    fn a_new_version_of_an_old_benchmark_gets_the_present_rule_for_short_answers() {
        let old = library::example().unwrap();
        let rubrics = |pack: Pack| -> Vec<Rubric> {
            let families = pack.families.into_iter();
            families.map(|f| f.rubric).collect()
        };
        assert_eq!(rubrics(old.clone()), vec![Rubric::BbehV1; 30]);
        // The rule that graded a finished benchmark is the one to try it with.
        let mut kept = finished(old.clone());
        assert_eq!(rubrics(kept.pack().unwrap()), rubrics(old.clone()));
        let note = "30 questions use BBEH v1, the first rule for short answers";
        assert!(remarks(&kept).iter().any(|line| line.starts_with(note)));
        // It takes the dot from a reply and leaves it here.
        let answer = &mut kept.content.questions[2].versions[0].reference;
        *answer = "Paris.".into();
        let notes = remarks(&kept);
        let lost: Vec<_> = notes.iter().filter(|n| n.contains("no reply")).collect();
        let text = "Question 3, answer: Under BBEH v1 no reply can match this text.";
        assert_eq!(lost, [text]);
        let mut new = Draft::edit(old);
        assert_eq!(rubrics(new.pack().unwrap()), vec![Rubric::ShortV1; 30]);
        assert!(new.regraded && !Draft::edit(new.pack().unwrap()).regraded);
        assert!(!remarks(&new).iter().any(|line| line.contains("BBEH v1")));
        for (draft, right) in [(&mut kept, false), (&mut new, true)] {
            let question = &mut draft.content.questions[0];
            question.trial = format!("**The answer is:** {}", question.versions[0].reference);
            assert_eq!(question.try_out().unwrap().is_ok(), right);
        }
    }

    #[test]
    fn an_answer_that_can_mean_thousands_gets_a_note() {
        let folder = Folder::new("thousands");
        let text = r#"{"name": "Quiz", "questions": [
            {"question": "One?", "answer": "1.234"},
            {"question": "Two?", "answer": "1234"},
            {"question": "Three?", "answer": "1.234", "rule": "exact"}
        ]}"#;
        let notes = remarks(&folder.typed(text).unwrap());
        assert_eq!(
            notes,
            [
                "Question 1, answer: This is read as a decimal number. For more than a thousand, write it without the point."
            ]
        );
    }

    #[test]
    fn a_question_and_its_answer_are_enough_and_ids_are_given_once() {
        let folder = Folder::new("short");
        let text = r#"{"name": "Quiz", "questions": [
            {"question": "One?", "answer": "1"},
            {"question": ["Two", "lines?"], "answer": "2", "id": "question-1"},
            {"question": "Where?", "rule": "json", "answer": {"city": "Paris"}},
            {"question": "Why?", "rule": "written", "criteria": ["Says why"]}
        ]}"#;
        let draft = folder.typed(&format!("\u{feff}{text}")).unwrap();
        let pack = draft.pack().unwrap();
        let ids = pack.manifest.unwrap().ids;
        assert_eq!(
            ids,
            ["question-2", "question-1", "question-3", "question-4"]
        );
        assert!(draft.placed, "an ID depends on the place of its question");
        let first = &pack.families[0];
        assert_eq!((first.difficulty, &*first.category), (2, "general"));
        assert!(first.variants[0].prompt.ends_with(crate::draft::FINISH));
        assert!(
            pack.families[1].variants[0]
                .prompt
                .starts_with("Two\nlines?")
        );
        assert_eq!(
            pack.families[2].variants[0].reference,
            r#"{"city":"Paris"}"#
        );
    }

    #[test]
    fn a_slip_is_told_with_its_place_and_without_its_value() {
        let folder = Folder::new("slips");
        for (text, wanted) in [
            (
                "{\n \"questions\": [{\"anser\": \"secret\"}]}",
                "Line 2, column 23: there is no field \"anser\" here. The fields are question, rule,",
            ),
            (r#"{"my secret": 1}"#, "a field that does not belong here"),
            (r#"{"name": 5}"#, "expected text between quotes, or a list"),
            (r#"{"rotating": "secret"}"#, "expected true or false"),
            (r#"{"seed": "secret"}"#, "expected a whole number"),
            (r#"{"questions": {}}"#, "expected a list between [ and ]"),
            (
                r#"{"questions": ["secret"]}"#,
                "expected fields between { and }",
            ),
            (
                r#"{"questions": [{"rule": "secret"}]}"#,
                "expected short, exact, json, written",
            ),
            (
                r#"{"questions": [{"level": 4}]}"#,
                "expected a level of 1, 2 or 3",
            ),
            (
                r#"{"questions": [{"answer": 85}]}"#,
                "expected text between quotes",
            ),
            (
                r#"{"questions": [{"answer": {"a": 1, "a": 2}}]}"#,
                "expected each field of an answer once",
            ),
            (
                r#"{"name": "a", "name": "secret"}"#,
                "\"name\" is there twice",
            ),
            (r#"{"name": "a","#, "the text ends before"),
            (r#"{"name": "a",}"#, "not valid JSON, trailing comma"),
            ("{\"name\": \"a\nsecret\"}", "Write it as a list of lines"),
            ("{}", "It has no questions"),
            (
                r#"{"questions": [{"question": "a", "versions": []}]}"#,
                "Question 1 has versions",
            ),
            (
                r#"{"questions": [{}, {"answer": {"a": 1}}]}"#,
                "Question 2 has an answer between { and }, which needs the rule json",
            ),
        ] {
            let told = folder.typed(text).err().unwrap();
            assert!(told.contains(wanted), "{text}: {told}");
            assert!(!told.contains("secret"), "{told}");
        }
    }

    #[test]
    fn an_author_hears_what_changes_and_what_is_left_out() {
        let folder = Folder::new("remarks");
        let draft = folder
            .typed(
                r#"{"name": "Año 1", "questions": [
                {"question": "A?", "answer": "Paris.", "topic": "Física"},
                {"question": "B?", "answer": "x ", "rule": "exact", "criteria": ["c"]},
                {"answer": "x", "ask_to_finish": false},
                {"versions": [{"question": "C?", "answer": "1"}, {}]}
            ]}"#,
            )
            .unwrap();
        let told = remarks(&draft);
        for (line, wanted) in told.iter().zip([
            "Name: It is saved as Ano-1.",
            "Question 1, topic: It is saved as Fisica.",
            "Question 2, criteria: They are left out",
            "Question 2, answer: There is a space",
            "Question 4, versions: Only the first one is saved",
            "1 question with a short answer does not ask",
        ]) {
            assert!(line.starts_with(wanted), "{line}");
        }
        assert_eq!(told.len(), 6, "{told:?}");
        let gaps: Vec<_> = draft.gaps().iter().map(super::told).collect();
        assert_eq!(gaps, ["Question 3, question: Write the question."]);
    }

    #[test]
    fn a_gap_names_the_fields_of_the_sheet_and_what_to_do() {
        let folder = Folder::new("gaps");
        let told = |text: &str| -> Vec<String> {
            let draft = folder.typed(text).unwrap();
            draft.gaps().iter().map(super::told).collect()
        };
        let twice = r#"{"question": "A?", "answer": "1", "id": "a"},
            {"question": "B?", "answer": "2", "id": "a"}"#;
        assert_eq!(
            told(&format!(
                r#"{{"name": "Q", "author": ["Me", "You"], "selection": "", "questions": [{twice}]}}"#
            )),
            [
                "Question 2, id: Question 1 has the same ID. Remove this id or write another one.",
                "author, selection: Fill each in, on one line of up to 4 KiB.",
            ]
        );
        let one =
            r#"{"name": "Q", "rotating": true, "questions": [{"question": "A?", "answer": "1"}]}"#;
        assert!(
            told(one)[0].ends_with(r#""versions": [{"question": "...", "answer": "..."}, ...]"#)
        );
        // Whoever has only the file reads there what each field means.
        let about = about(Path::new("quiz.json")).0;
        for field in ["level", "topic", "skill", "rotating", "versions", "id"] {
            assert!(about.contains(field), "{field}");
        }
    }

    #[test]
    fn a_file_is_told_from_the_others_by_what_it_holds() {
        let folder = Folder::new("kinds");
        let draft = Draft::example();
        for name in ["a.csv", "a.modelshot-pack"] {
            assert!(matches!(
                write(&draft, None, &folder.0.join(name)),
                Err(Error::SheetName(_))
            ));
        }
        let sheet = folder.0.join("sheet.json");
        write(&draft, None, &sheet).unwrap();
        assert!(matches!(open(&sheet), Ok(Opened::Sheet(_))));
        assert!(matches!(load_pack(&sheet), Err(Error::Unfinished(_))));
        // A finished benchmark may have any name.
        let done = folder.0.join("done.json");
        let mut pack = pack(true);
        std::fs::write(&done, serde_json::to_vec(&pack).unwrap()).unwrap();
        assert!(matches!(open(&done), Ok(Opened::Benchmark(_))));
        // Some editors put a mark in front of the text.
        let marked = folder.0.join("marked.json");
        let text = serde_json::to_string(&pack).unwrap();
        std::fs::write(&marked, format!("\u{feff}{text}")).unwrap();
        assert!(matches!(open(&marked), Ok(Opened::Benchmark(_))));
        assert_eq!(load_pack(&marked).unwrap(), pack);
        // The file for a marketplace has a benchmark inside of it.
        let listed = folder.0.join("listed.json");
        std::fs::write(
            &listed,
            format!(r#"{{"schema":1,"title":"T","pack":{text}}}"#),
        )
        .unwrap();
        assert!(matches!(open(&listed), Err(Error::Listed(_))));
        assert!(matches!(load_pack(&listed), Err(Error::Listed(_))));
        // Its flaws have a place, unlike the error of the file.
        pack.families[2].variants[0].reference.clear();
        std::fs::write(&done, serde_json::to_vec(&pack).unwrap()).unwrap();
        assert!(open(&done).is_err());
        assert_eq!(
            flaws(&done),
            ["Question 3, answer: Add the correct answer."]
        );
        let rows = folder.0.join("rows.csv");
        std::fs::write(&rows, "One?,1\nTwo?,2").unwrap();
        assert!(matches!(open(&rows), Ok(Opened::Rows(r)) if r.found.len() == 2));
        assert!(matches!(load_pack(&rows), Err(Error::Rows(_))));
    }
}
