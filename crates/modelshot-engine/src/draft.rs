// People may use what this file writes into theirs on any terms. See NOTICE.
//! A benchmark while someone writes it: what was typed, what is still
//! missing, and the file it becomes. Nothing here draws anything.
//!
//! A person writes a question and its answer. Everything else a benchmark
//! file asks for gets a sensible value here and can be changed under
//! More options. Nothing typed is altered in silence: a name that has to be
//! written differently is shown, and a gap is named where it is.
use crate::{names, rows};
use modelshot_core::{
    bench::{
        Example, Family, MAX_PROMPT, Manifest, Pack, Rubric, Task, Track, json_object,
        number::Number,
        short::{self, Flaw, Reading},
    },
    listing,
    study::{Response, grade},
};
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use std::{
    collections::{BTreeMap, HashMap, HashSet, hash_map::Entry},
    fmt,
};

/// How many questions, and versions of one question, a file can hold.
pub const QUESTIONS: usize = 50;
pub const VERSIONS: std::ops::RangeInclusive<usize> = 3..=128;
pub const CRITERIA: usize = 12;

/// The last line of a question whose answer is read from the reply. The
/// grader looks for these words and for others that say the same.
///
/// It has no letter in place of the answer. After "Compute X and Y", models took
/// the X of the former line for that value and left out the other one.
pub const FINISH: &str = "End your reply with one line in this form: The answer is: …";
/// The line of benchmarks from before, which stay as they are.
const FORMER: &str = "End your reply with one line in this form: The answer is: X";
pub const NO_REASON: &str = "The author gave no explanation.";
pub const NO_ANSWER: &str = "The author gave no model answer. Judge by the criteria.";

/// Who decides whether a reply is right, and how.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Grading {
    /// The final answer of a reply, whatever surrounds it.
    Final,
    /// The whole reply, letter by letter.
    Exact,
    /// A JSON object with the same names and values.
    Fields,
    /// A person, against criteria.
    Written,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Question {
    /// Tells the questions apart while they move.
    pub key: usize,
    pub id: String,
    pub topic: String,
    pub skill: String,
    pub difficulty: u8,
    pub grading: Grading,
    pub criteria: Vec<String>,
    /// Ask for the line that the grader reads.
    pub finish: bool,
    /// One, or several when a benchmark varies its questions.
    pub versions: Vec<Example>,
    /// Whether it goes into the file.
    pub selected: bool,
    /// An answer someone tries before using the question.
    pub trial: String,
    /// Graded by BBEH v1, the first rule for short answers. Only a finished
    /// benchmark has it. A new version of it gets the present rule.
    pub(crate) bbeh: bool,
    /// Ends with the line from before `FINISH`. Only a finished benchmark has it.
    /// A new version of it gets the present line.
    #[serde(skip)]
    pub(crate) former: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Credits {
    pub author: String,
    pub source: String,
    pub license: String,
    pub selection: String,
}

/// Everything that was typed or chosen.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Content {
    pub name: String,
    pub version: String,
    pub credits: Credits,
    pub rotating: bool,
    pub questions: Vec<Question>,
}

pub struct Draft {
    pub content: Content,
    /// Made from a benchmark that already exists.
    pub existing: bool,
    /// The fingerprint of that benchmark.
    pub parent: Option<String>,
    /// That benchmark has short answers under BBEH v1. The present rule grades
    /// them from now on.
    pub regraded: bool,
    /// Its sheet has a question without an ID, which then gets one for its
    /// place in the list.
    pub placed: bool,
    /// The content when it was opened, to know if anything would be lost.
    before: Content,
    seed: Option<u64>,
    next: usize,
    /// Every ID given or found while this draft is open. A question that was
    /// taken out can come back, and its ID still means that question.
    given: HashSet<String>,
    /// Names and versions in the library, which a new file must not repeat.
    saved: Vec<(String, String)>,
    /// The questions that were taken out, and where they were.
    pub removed: Vec<(usize, Question)>,
}

/// Text on the spreadsheet page that is no question yet.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pasted {
    pub text: String,
    /// Whether commas separate its columns.
    pub csv: bool,
    /// Whether its questions get the line of `FINISH`.
    pub finish: bool,
    /// The file it came from, or nothing.
    pub name: String,
}

/// A draft as it stands, with everything that a finished benchmark leaves out:
/// questions without a mark, IDs that were typed, and gaps. A newer version may
/// have written more, which must not get lost without a word.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Kept {
    content: Content,
    existing: bool,
    parent: Option<String>,
    regraded: bool,
    placed: bool,
    seed: Option<u64>,
    /// Whether the questions themselves were changed.
    written: bool,
    pub(crate) pasted: Option<Pasted>,
}

impl Kept {
    pub(crate) fn of(draft: &Draft, pasted: Option<Pasted>) -> Self {
        Self {
            content: draft.content.clone(),
            existing: draft.existing,
            parent: draft.parent.clone(),
            regraded: draft.regraded,
            placed: draft.placed,
            seed: draft.seed,
            written: draft.written(),
            pasted,
        }
    }

    pub(crate) fn draft(self) -> Draft {
        let mut draft = Draft::from(self.content, self.existing, self.seed);
        let keys = draft.content.questions.iter().map(|q| q.key);
        draft.next = draft.next.max(keys.max().unwrap_or(0) + 1);
        draft.parent = self.parent;
        draft.regraded = self.regraded;
        draft.placed = self.placed;
        if self.written {
            // No draft can look like this one, so it still counts as unsaved.
            draft.before.questions.clear();
            draft.before.version.clear();
        }
        draft
    }
}

/// A control of the editor, to lead someone to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Ask,
    Answer,
    Why,
    Criterion(usize),
    Id,
    Topic,
    Skill,
    Versions,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Place {
    Name,
    Version,
    Credits,
    Questions,
    /// The key of a question, one of its versions, and the control.
    Question(usize, usize, Part),
}

/// Something that keeps the draft from being a benchmark yet.
#[derive(Clone, Debug, PartialEq)]
pub struct Gap {
    pub place: Place,
    pub whose: Whose,
    pub problem: Problem,
}

/// What a gap is about, for a list of several. Questions and versions are
/// counted from one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Whose {
    #[error("Benchmark")]
    Benchmark,
    #[error("Name")]
    Name,
    #[error("Version")]
    Version,
    #[error("Credits")]
    Credits,
    #[error("Questions")]
    Questions,
    #[error("Question {0}")]
    Question(usize),
    #[error("Question {0}, version {1}")]
    Variant(usize, usize),
}

/// What to do about a gap, as a sentence that stands on its own under the
/// control.
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum Problem {
    #[error("A benchmark holds up to 50 questions. Remove some.")]
    TooMany,
    #[error("Give the benchmark a name.")]
    Unnamed,
    #[error("Use at least one letter from A to Z or one digit.")]
    NoLetter,
    #[error("Add a question.")]
    NoQuestions,
    #[error("Select at least one question.")]
    NoneSelected,
    #[error("Write the question.")]
    NoQuestion,
    #[error("Shorten the question to 96 KiB.")]
    LongQuestion,
    #[error("This repeats another version of the same question.")]
    RepeatsVersion,
    #[error("This asks the same as question {0}.")]
    RepeatsQuestion(usize),
    #[error("Add the correct answer.")]
    NoAnswer,
    #[error("Shorten the answer to 8 KiB.")]
    LongAnswer,
    #[error("{0}")]
    Unmatched(Unfit),
    #[error("Shorten the explanation to 4 KiB.")]
    LongReason,
    #[error("Write 3 to 128 versions of this question.")]
    Versions,
    #[error("Add a criterion.")]
    NoCriterion,
    #[error("Shorten this to 1 KiB.")]
    LongCriterion,
    #[error("Question {0} has the same ID.")]
    RepeatsId(usize),
    #[error("Give it a version, such as 1.")]
    NoVersion,
    #[error("Your library already has this version. Write another one.")]
    TakenVersion,
    /// The names of those that are empty, too long or on several lines.
    #[error("Fill in the four credits, each on one line.")]
    Credits(Vec<&'static str>),
    #[error(r#"Write the answer as JSON, such as {{"city": "Paris"}}."#)]
    NotJson,
    /// The grader takes no field twice.
    #[error("The same field stands there twice. Keep one.")]
    FieldTwice,
    #[error("Use 1 to 12 fields.")]
    FieldCount,
    #[error(
        "Rename the field {0:?}. Use letters from A to Z, digits, hyphens, underscores or dots."
    )]
    FieldName(String),
    #[error("The number in {0:?} is too long to be compared exactly. Put it in quotes.")]
    LongNumber(String),
    #[error("Use the same field names in every version.")]
    OtherFields,
    /// What the file refuses beyond all of the above, such as its total size.
    #[error("{0}")]
    File(String),
}

/// Why a short answer can never be found in a reply.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Unfit {
    #[error("This cannot be checked as a short answer. Write it on one line.")]
    Lines,
    #[error("A short answer has up to 500 characters. Choose Exact text for a longer one.")]
    Long,
    #[error(
        "The comma can mean thousands or decimals. Write the number without it, or with a point for decimals."
    )]
    Comma,
    #[error("Write only the answer, without “The answer is”.")]
    Phrase,
    #[error("This cannot be checked as a short answer. Choose Exact text for it.")]
    Signs,
}

/// Why an answer that someone tried does not get full credit.
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum Lost {
    #[error("{name} should be {expected}.")]
    Field { name: String, expected: String },
    #[error("It must be one JSON object with exactly these fields.")]
    Shape,
    #[error("The text differs, spaces and signs included.")]
    Text,
    #[error("The final answer differs.")]
    Answer,
    #[error(
        "Only the unit differs. If the question names the unit, the number counts with it and without it."
    )]
    Unit,
    #[error("The reply gives more than one final answer.")]
    Several,
    #[error("The reply has to be only the answer, or end with “The answer is: …”.")]
    Unmarked,
}

/// What a tried answer got, and why that is not everything.
#[derive(Clone, Debug, PartialEq)]
pub struct Shortfall {
    pub got: u32,
    pub most: u32,
    pub lost: Vec<Lost>,
}

impl fmt::Display for Shortfall {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self.got {
            0 => write!(f, "No credit.")?,
            got => write!(f, "{got} of {} points.", self.most)?,
        }
        self.lost.iter().try_for_each(|why| write!(f, " {why}"))
    }
}

fn blank() -> Example {
    Example {
        prompt: String::new(),
        reference: String::new(),
        rationale: String::new(),
    }
}

/// Whether an apostrophe stands before a whole word and not before an ending.
fn joins(rest: &str) -> bool {
    let word = rest.chars().skip(1).take_while(|c| c.is_alphabetic());
    word.take(3).count() == 3
}

/// Text as a benchmark file can hold it: letters without accents, digits and
/// a few signs. What already fits stays as it is.
pub fn label(text: &str) -> String {
    let fits = |c: char| c.is_ascii_alphanumeric() || "-_.".contains(c);
    let text = text.trim();
    if text.chars().all(fits) {
        return text.chars().take(64).collect();
    }
    let mut out = String::new();
    let mut letter = [0; 4];
    for (at, c) in text.char_indices() {
        let folded = listing::plain(c);
        let plain: &str = match c.to_lowercase().next().unwrap_or(c) {
            // Between two words, as in l'été and dell'arte, but not in don't.
            '\'' | '’' if joins(&text[at..]) => "",
            // The accent of the letter before it.
            c if listing::mark(c) => continue,
            _ if folded.is_ascii_alphanumeric() => folded.encode_utf8(&mut letter),
            'ø' => "o",
            'ı' => "i",
            'đ' | 'ð' => "d",
            'ł' => "l",
            'ß' => "ss",
            'æ' => "ae",
            'œ' => "oe",
            'þ' => "th",
            // Part of an ordinal or a word, and nothing to keep apart.
            'º' | 'ª' | '\'' | '’' | '´' | '`' => continue,
            _ => "",
        };
        if fits(c) {
            out.push(c);
        } else if plain.is_empty() {
            if !out.is_empty() && !out.ends_with('-') {
                out.push('-');
            }
        } else if c.is_uppercase() {
            let mut letters = plain.chars();
            out.extend(letters.next().map(|c| c.to_ascii_uppercase()));
            out.extend(letters);
        } else {
            out.push_str(plain);
        }
    }
    out.truncate(64);
    out.trim_matches('-').to_owned()
}

/// The version after this one: its last number goes up.
fn following(version: &str) -> String {
    let digits = version.len() - version.trim_end_matches(|c: char| c.is_ascii_digit()).len();
    let (start, number) = version.split_at(version.len() - digits);
    match number.parse::<u64>() {
        // A long one, such as a checksum, has no room for another digit.
        Ok(n) if n < u64::MAX && version.len() < 64 => format!("{start}{}", n + 1),
        _ => {
            let start: String = version.chars().take(60).collect();
            format!("{start}-2")
        }
    }
}

/// Whether `label` keeps something to read, and not only signs.
fn legible(text: &str) -> bool {
    label(text).chars().any(|c| c.is_ascii_alphanumeric())
}

/// Why no reply can match a short answer, if that is so.
fn unfit(answer: &str) -> Option<Unfit> {
    let announces = matches!(short::read(answer), Reading::Answer { announced, .. } if announced);
    short::flaw(answer).map(|flaw| match flaw {
        Flaw::Lines => Unfit::Lines,
        Flaw::Long => Unfit::Long,
        Flaw::Comma => Unfit::Comma,
        Flaw::Unread if announces => Unfit::Phrase,
        Flaw::Unread => Unfit::Signs,
    })
}

/// A question for the real grader that belongs to no benchmark.
fn trial(rubric: Rubric, prompt: String, reference: String, rationale: String) -> Task {
    Task {
        id: "trial".into(),
        track: Track::Replay,
        category: "general".into(),
        skill: "general".into(),
        difficulty: 1,
        prompt,
        reference,
        rationale,
        rubric,
    }
}

/// Whether BBEH v1 gives credit to a reply that is right. It takes a final dot
/// and the signs for bold from a reply and leaves them in the expected answer,
/// so no reply matches "Paris."
pub fn bbeh_matches(answer: &str) -> bool {
    let task = trial(Rubric::BbehV1, String::new(), answer.into(), String::new());
    let reply = Response::answer(format!("The answer is: {answer}"));
    let given = grade(&task, &reply, None).ok();
    given.is_some_and(|g| g.criteria.iter().all(|c| c.awarded == c.maximum))
}

impl Question {
    fn new(key: usize, grading: Grading) -> Self {
        Self {
            key,
            id: format!("question-{key}"),
            topic: "general".into(),
            skill: "general".into(),
            difficulty: 2,
            grading,
            criteria: vec![String::new()],
            // It counts once the final answer of a reply is read.
            finish: true,
            versions: vec![blank()],
            selected: true,
            trial: String::new(),
            bbeh: false,
            former: false,
        }
    }

    pub fn add_version(&mut self) {
        self.versions.push(blank());
    }

    /// Nothing was typed into it yet.
    pub fn untouched(&self) -> bool {
        self.versions.iter().all(|v| *v == blank())
            && self.criteria.iter().all(|c| c.trim().is_empty())
    }

    /// The rule that grades its replies.
    pub fn rubric(&self) -> Rubric {
        match self.grading {
            Grading::Final if self.bbeh => Rubric::BbehV1,
            Grading::Final => Rubric::ShortV1,
            Grading::Exact => Rubric::Exact,
            Grading::Fields => Rubric::JsonFields,
            Grading::Written => Rubric::Written {
                criteria: self.criteria.clone(),
            },
        }
    }

    fn asks_to_finish(&self) -> bool {
        self.finish && self.grading == Grading::Final
    }

    /// One version as it goes into the file and to the model.
    pub fn example(&self, version: &Example) -> Example {
        let or = |text: &String, other: &str| {
            if text.trim().is_empty() {
                other.to_owned()
            } else {
                text.clone()
            }
        };
        Example {
            prompt: if self.asks_to_finish() {
                let line = if self.former { FORMER } else { FINISH };
                format!("{}\n\n{line}", version.prompt)
            } else {
                version.prompt.clone()
            },
            reference: match self.grading {
                Grading::Written => or(&version.reference, NO_ANSWER),
                _ => version.reference.clone(),
            },
            rationale: or(&version.rationale, NO_REASON),
        }
    }

    /// What the real grader says about the answer that is tried. `None` for
    /// an empty answer, an unfinished question or one that a person judges.
    pub fn try_out(&self) -> Option<Result<(), Shortfall>> {
        let version = self.versions.first()?;
        let fields = || json_object(&version.reference).is_some_and(|o| !o.is_empty());
        if self.trial.trim().is_empty()
            || version.reference.trim().is_empty()
            || self.grading == Grading::Written
            || self.grading == Grading::Fields && !fields()
        {
            return None;
        }
        let example = self.example(version);
        let (prompt, reference) = (example.prompt, example.reference);
        let task = trial(self.rubric(), prompt, reference, example.rationale);
        let given = grade(&task, &Response::answer(self.trial.clone()), None).ok()?;
        let lost: Vec<Lost> = given
            .criteria
            .iter()
            .filter(|c| c.awarded < c.maximum)
            .map(|c| match self.grading {
                Grading::Fields if c.name != "JSON shape" => Lost::Field {
                    name: c.name.clone(),
                    expected: c.expected.clone(),
                },
                Grading::Fields => Lost::Shape,
                Grading::Exact => Lost::Text,
                _ => match short::read_for(&task.prompt, &self.trial) {
                    Reading::Several(_) => Lost::Several,
                    reading if reading.unnamed(&version.reference) => Lost::Unit,
                    reading if reading.brief(&version.reference) => Lost::Answer,
                    _ => Lost::Unmarked,
                },
            })
            .collect();
        let points = given.criteria.iter();
        let (got, most) = points.fold((0, 0), |(got, most), c| {
            (got + u32::from(c.awarded), most + u32::from(c.maximum))
        });
        Some(if lost.is_empty() {
            Ok(())
        } else {
            Err(Shortfall { got, most, lost })
        })
    }
}

impl Draft {
    fn from(content: Content, existing: bool, seed: Option<u64>) -> Self {
        Self {
            next: content.questions.len() + 1,
            given: content.questions.iter().map(|q| q.id.clone()).collect(),
            before: content.clone(),
            content,
            existing,
            parent: None,
            regraded: false,
            placed: false,
            seed,
            saved: Vec::new(),
            removed: Vec::new(),
        }
    }

    /// Keep clear of what the library holds. The version of a copy goes up
    /// until it is free.
    pub fn beside(mut self, saved: Vec<(String, String)>) -> Self {
        self.look_again(saved);
        // One more than there are can always be free.
        for _ in 0..=self.saved.len() {
            if self.existing && self.taken() {
                self.content.version = following(&self.content.version);
            }
        }
        self.before = self.content.clone();
        self
    }

    /// What the library holds by now. The version stays as it was typed, and
    /// is a gap when somebody else took it in the meantime.
    pub fn look_again(&mut self, saved: Vec<(String, String)>) {
        self.saved = saved;
    }

    /// An empty benchmark with one question to fill in.
    pub fn new(grading: Grading) -> Self {
        let content = Content {
            name: String::new(),
            version: "1".into(),
            credits: Credits {
                author: "Local author".into(),
                source: "Original".into(),
                license: "Private".into(),
                selection: "Manual".into(),
            },
            rotating: false,
            questions: vec![Question::new(1, grading)],
        };
        Self::from(content, false, None)
    }

    /// Three finished questions to look at and change.
    pub fn example() -> Self {
        let mut draft = Self::new(Grading::Final);
        draft.content.name = "Everyday questions".into();
        draft.empty();
        for (ask, answer, why) in [
            (
                "A train leaves at 9:40 and arrives at 11:05. How many minutes does the trip take?",
                "85",
                "From 9:40 to 11:05 is 1 hour and 25 minutes.",
            ),
            (
                "Which of these is a mammal? (A) Penguin (B) Dolphin (C) Shark. Answer with the letter.",
                "B",
                "Dolphins breathe air and feed milk to their young.",
            ),
            (
                "Anna is older than Ben. Ben is older than Carla. Who is the youngest?",
                "Carla",
                "Both others are older than Carla.",
            ),
        ] {
            let question = draft.add(Grading::Final);
            question.versions[0] = Example {
                prompt: ask.into(),
                reference: answer.into(),
                rationale: why.into(),
            };
        }
        draft
    }

    /// Take out the questions that nobody wrote anything into.
    fn empty(&mut self) {
        self.content.questions.retain(|q| !q.untouched());
        if self.content.questions.is_empty() && self.removed.is_empty() {
            self.next = 1;
            self.given.clear();
        }
    }

    /// How the next question is judged: like the one before it.
    pub fn grading(&self) -> Grading {
        let last = self.content.questions.last();
        last.map_or(Grading::Final, |q| q.grading)
    }

    /// Questions and answers that were already written somewhere else. For
    /// someone who judges the replies, the second column says what a good
    /// one must do.
    pub fn filled(&mut self, rows: Vec<rows::Row>, finish: bool) {
        let grading = self.grading();
        self.empty();
        for row in rows {
            if self.content.questions.len() >= QUESTIONS {
                break;
            }
            let question = self.add(grading);
            question.finish = finish;
            let mut answer = row.answer;
            if grading == Grading::Written {
                question.criteria = vec![std::mem::take(&mut answer)];
            }
            question.versions[0] = Example {
                prompt: row.question,
                reference: answer,
                rationale: row.why,
            };
        }
    }

    /// A copy of a finished benchmark, under the version that follows.
    pub fn edit(mut pack: Pack) -> Self {
        let n = pack.families.len();
        let regraded = pack.families.iter().any(|f| f.rubric == Rubric::BbehV1);
        let fingerprint = pack.fingerprint().unwrap_or_default();
        let m = pack.manifest.take().unwrap_or_else(|| Manifest {
            schema: 1,
            ids: (1..=n).map(|i| format!("item-{i}")).collect(),
            author: "Unknown".into(),
            license: "Check original terms".into(),
            source: "Legacy private pack".into(),
            ..Default::default()
        });
        let questions = pack.families.into_iter().zip(m.ids).enumerate();
        let content = Content {
            name: pack.name,
            version: following(&pack.version),
            credits: Credits {
                author: m.author,
                source: m.source,
                license: m.license,
                selection: format!("Manual selection or edit from SHA-256 {fingerprint}"),
            },
            rotating: !m.fixed,
            questions: questions
                .map(|(i, (family, id))| known(i + 1, id, family))
                .collect(),
        };
        Self {
            parent: Some(fingerprint),
            regraded,
            ..Self::from(content, true, m.seed)
        }
    }

    /// Ask one version of each question, or several. What was written in the
    /// others stays while the draft is open.
    pub fn vary(&mut self, rotating: bool) {
        self.content.rotating = rotating;
        for question in &mut self.content.questions {
            while rotating && question.versions.len() < *VERSIONS.start() {
                question.add_version();
            }
        }
    }

    pub fn add(&mut self, grading: Grading) -> &mut Question {
        let used = |id: &String| {
            self.given.contains(id) || self.content.questions.iter().any(|q| q.id == *id)
        };
        while used(&format!("question-{}", self.next)) {
            self.next += 1;
        }
        let mut question = Question::new(self.next, grading);
        self.given.insert(question.id.clone());
        self.next += 1;
        if self.content.rotating {
            question.versions.resize(*VERSIONS.start(), blank());
        }
        let at = self.content.questions.len();
        self.content.questions.push(question);
        &mut self.content.questions[at]
    }

    /// Take a question out and keep it at hand.
    pub fn remove(&mut self, i: usize) {
        self.removed.push((i, self.content.questions.remove(i)));
    }

    /// Bring back the question that was taken out last.
    pub fn restore(&mut self) {
        if let Some((i, question)) = self.removed.pop() {
            let at = i.min(self.content.questions.len());
            self.content.questions.insert(at, question);
        }
    }

    /// The sampling seed of the benchmark that it was made from.
    pub fn seed(&self) -> Option<u64> {
        self.seed
    }

    /// Whether the benchmark is another one than at the start.
    pub fn written(&self) -> bool {
        self.content != self.before
    }

    /// The versions of a question that go into the file. The others are kept
    /// while the draft is open, in case someone changes their mind.
    pub fn used<'a>(&self, question: &'a Question) -> &'a [Example] {
        if self.content.rotating {
            &question.versions
        } else {
            &question.versions[..question.versions.len().min(1)]
        }
    }

    /// What is missing, from the top of the page to its end.
    pub fn gaps(&self) -> Vec<Gap> {
        let content = &self.content;
        let mut found = Vec::new();
        let mut gap = |place, whose, problem| {
            found.push(Gap {
                place,
                whose,
                problem,
            });
        };
        if content.questions.iter().filter(|q| q.selected).count() > QUESTIONS {
            gap(Place::Questions, Whose::Questions, Problem::TooMany);
        }
        if content.name.trim().is_empty() {
            gap(Place::Name, Whose::Name, Problem::Unnamed);
        } else if !legible(&content.name) {
            gap(Place::Name, Whose::Name, Problem::NoLetter);
        }
        if !content.questions.iter().any(|q| q.selected) {
            let problem = if content.questions.is_empty() {
                Problem::NoQuestions
            } else {
                Problem::NoneSelected
            };
            gap(Place::Questions, Whose::Questions, problem);
        }
        let mut asked: HashMap<String, usize> = HashMap::new();
        let mut ids: HashMap<String, usize> = HashMap::new();
        for (i, q) in content.questions.iter().enumerate() {
            if !q.selected {
                continue;
            }
            let n = i + 1;
            let used = self.used(q);
            for (j, version) in used.iter().enumerate() {
                let whose = if content.rotating {
                    Whose::Variant(n, j + 1)
                } else {
                    Whose::Question(n)
                };
                let mut gap = |part, problem| {
                    gap(Place::Question(q.key, j, part), whose, problem);
                };
                if version.prompt.trim().is_empty() {
                    gap(Part::Ask, Problem::NoQuestion);
                } else {
                    let sent = q.example(version).prompt;
                    if sent.len() > MAX_PROMPT {
                        gap(Part::Ask, Problem::LongQuestion);
                    }
                    // Compared the way the file compares them.
                    match asked.entry(sent.trim().to_owned()) {
                        Entry::Occupied(other) if *other.get() == n => {
                            gap(Part::Ask, Problem::RepeatsVersion);
                        }
                        Entry::Occupied(other) => {
                            gap(Part::Ask, Problem::RepeatsQuestion(*other.get()));
                        }
                        Entry::Vacant(place) => {
                            place.insert(n);
                        }
                    }
                }
                let answer = &version.reference;
                if answer.trim().is_empty() {
                    if q.grading != Grading::Written {
                        gap(Part::Answer, Problem::NoAnswer);
                    }
                } else if answer.len() > 8192 {
                    gap(Part::Answer, Problem::LongAnswer);
                } else if q.grading == Grading::Final
                    && !q.bbeh
                    && let Some(why) = unfit(answer)
                {
                    gap(Part::Answer, Problem::Unmatched(why));
                } else if q.grading == Grading::Fields
                    && let Some(problem) = fields_gap(answer, &used[0].reference)
                {
                    gap(Part::Answer, problem);
                }
                if version.rationale.len() > 4096 {
                    gap(Part::Why, Problem::LongReason);
                }
            }
            let mut gap = |part, problem| {
                gap(Place::Question(q.key, 0, part), Whose::Question(n), problem);
            };
            if content.rotating && !VERSIONS.contains(&used.len()) {
                gap(Part::Versions, Problem::Versions);
            }
            if q.grading == Grading::Written {
                for (j, criterion) in q.criteria.iter().enumerate() {
                    if criterion.trim().is_empty() {
                        gap(Part::Criterion(j), Problem::NoCriterion);
                    } else if criterion.len() > 1024 {
                        gap(Part::Criterion(j), Problem::LongCriterion);
                    }
                }
            }
            for (part, value) in [(Part::Topic, &q.topic), (Part::Skill, &q.skill)] {
                if !legible(value) {
                    gap(part, Problem::NoLetter);
                }
            }
            if !legible(&q.id) {
                gap(Part::Id, Problem::NoLetter);
            } else if let Some(other) = ids.insert(label(&q.id), n) {
                gap(Part::Id, Problem::RepeatsId(other));
            }
        }
        if !legible(&content.version) {
            gap(Place::Version, Whose::Version, Problem::NoVersion);
        } else if self.taken() {
            gap(Place::Version, Whose::Version, Problem::TakenVersion);
        }
        let c = &content.credits;
        let mut wrong = vec![
            ("author", &c.author),
            ("source", &c.source),
            ("license", &c.license),
            ("selection", &c.selection),
        ];
        wrong.retain(|(_, s)| {
            s.trim().is_empty() || s.len() > 4096 || s.chars().any(char::is_control)
        });
        if !wrong.is_empty() {
            let names = wrong.into_iter().map(|(name, _)| name).collect();
            gap(Place::Credits, Whose::Credits, Problem::Credits(names));
        }
        found
    }

    /// The library holds another benchmark with this name, in any capitals,
    /// and this version. The file would be kept beside it and nobody could
    /// tell the two apart.
    fn taken(&self) -> bool {
        let (name, version) = (label(&self.content.name), label(&self.content.version));
        let mut saved = self.saved.iter();
        saved.any(|(n, v)| n.eq_ignore_ascii_case(&name) && *v == version)
    }

    /// The finished benchmark, or what is missing.
    pub fn pack(&self) -> Result<Pack, Vec<Gap>> {
        let gaps = self.gaps();
        if !gaps.is_empty() {
            return Err(gaps);
        }
        let content = &self.content;
        let questions: Vec<&Question> = content.questions.iter().filter(|q| q.selected).collect();
        let mut pack = Pack {
            name: label(&content.name),
            version: label(&content.version),
            families: questions
                .iter()
                .map(|q| Family {
                    category: label(&q.topic),
                    skill: label(&q.skill),
                    difficulty: q.difficulty,
                    rubric: q.rubric(),
                    variants: self.used(q).iter().map(|v| q.example(v)).collect(),
                })
                .collect(),
            manifest: Some(Manifest {
                schema: 1,
                fixed: !content.rotating,
                author: content.credits.author.clone(),
                source: content.credits.source.clone(),
                license: content.credits.license.clone(),
                selection: content.credits.selection.clone(),
                seed: self.seed,
                ids: questions.iter().map(|q| label(&q.id)).collect(),
                sha256: String::new(),
            }),
        };
        // The file has the last word. Whatever it refuses beyond the list
        // above belongs to the whole benchmark, such as its total size.
        pack.seal().map_err(|error| {
            vec![Gap {
                place: Place::Questions,
                whose: Whose::Benchmark,
                problem: Problem::File(names::sentence(&error.to_string())),
            }]
        })?;
        Ok(pack)
    }
}

/// Whether every version of a question ends with the line from before `FINISH`.
pub(crate) fn former(family: &Family) -> bool {
    let read = matches!(family.rubric, Rubric::BbehV1 | Rubric::ShortV1);
    let ending = format!("\n\n{FORMER}");
    read && family.variants.iter().all(|v| v.prompt.ends_with(&ending))
}

/// A question of a finished benchmark, the way it is written here.
fn known(key: usize, id: String, family: Family) -> Question {
    let (grading, criteria) = match family.rubric {
        Rubric::BbehV1 | Rubric::ShortV1 => (Grading::Final, None),
        Rubric::JsonFields => (Grading::Fields, None),
        Rubric::Written { criteria } => (Grading::Written, Some(criteria)),
        // A benchmark file with a program to run is refused when it is read.
        Rubric::Exact | Rubric::Rust { .. } => (Grading::Exact, None),
    };
    let mut versions = family.variants;
    let read = grading == Grading::Final;
    let ending = [FINISH, FORMER].map(|line| format!("\n\n{line}"));
    let ending = ending
        .iter()
        .find(|end| read && versions.iter().all(|v| v.prompt.ends_with(*end)));
    let finish = !read || ending.is_some();
    for version in &mut versions {
        if let Some(ending) = ending {
            version.prompt.truncate(version.prompt.len() - ending.len());
        }
        if version.rationale == NO_REASON {
            version.rationale.clear();
        }
        if grading == Grading::Written && version.reference == NO_ANSWER {
            version.reference.clear();
        }
    }
    Question {
        key,
        id,
        topic: family.category,
        skill: family.skill,
        difficulty: family.difficulty,
        grading,
        criteria: criteria.unwrap_or_else(|| vec![String::new()]),
        finish,
        versions,
        selected: true,
        trial: String::new(),
        bbeh: false,
        former: false,
    }
}

/// What is wrong with an answer that has to be a JSON object.
fn fields_gap(answer: &str, first: &str) -> Option<Problem> {
    let Some(object) = json_object(answer) else {
        // Any other mistake stops this one too, so the grader took a field twice.
        let last = serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(answer);
        return Some(if last.is_ok() {
            Problem::FieldTwice
        } else {
            Problem::NotJson
        });
    };
    if !(1..=12).contains(&object.len()) {
        return Some(Problem::FieldCount);
    }
    if let Some(name) = object
        .keys()
        .find(|k| label(k) != **k || k.is_empty() || k.len() > 64)
    {
        return Some(Problem::FieldName(name.clone()));
    }
    let written: BTreeMap<String, Box<RawValue>> = serde_json::from_str(answer).unwrap_or_default();
    if let Some((name, _)) = written.iter().find(|(_, value)| vast(value.get())) {
        return Some(Problem::LongNumber(name.clone()));
    }
    let same = json_object(first).is_none_or(|other| other.keys().eq(object.keys()));
    (!same).then_some(Problem::OtherFields)
}

/// Whether a number in this JSON has more digits than the grader keeps. A
/// snapshot is graded again when it is opened, so the grader cannot learn to
/// keep them.
fn vast(json: &str) -> bool {
    let mut quoted = false;
    let mut escaped = false;
    let outside = json.chars().map(|c| {
        let inside = quoted;
        match c {
            _ if escaped => escaped = false,
            '\\' => escaped = quoted,
            '"' => quoted = !quoted,
            _ => {}
        }
        if inside { ' ' } else { c }
    });
    let outside: String = outside.collect();
    outside
        .split(|c: char| !(c.is_ascii_alphanumeric() || "+-.".contains(c)))
        .any(|number| {
            let digits = number.trim_start_matches('-');
            if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) {
                return number.parse::<i64>().is_err() && number.parse::<u64>().is_err();
            }
            // With a point or an exponent it is kept as a binary fraction.
            let kept = number.parse::<f64>().map(|kept| kept.to_string());
            kept.is_ok_and(|kept| Number::read(&kept) != Number::read(number))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use modelshot_core::bench::{Plan, Settings};

    #[test]
    fn an_apostrophe_between_two_words_keeps_them_apart() {
        for (text, name) in [
            ("Géographie de l'été", "Geographie-de-l-ete"),
            ("Storia dell’arte", "Storia-dell-arte"),
            ("What you don't know", "What-you-dont-know"),
            ("The King's English", "The-Kings-English"),
            ("'Quoted'", "Quoted"),
            ("Straße", "Strasse"),
        ] {
            assert_eq!(label(text).trim_end_matches('-'), name, "{text}");
        }
    }

    #[test]
    fn a_number_that_the_grader_would_round_is_refused() {
        let gap = |answer: &str| fields_gap(answer, answer);
        for fine in [
            "{\"n\":18446744073709551615}",
            "{\"n\":-5,\"m\":[0.25,1e9]}",
            "{\"n\":[0.1,-0.0,1.50,6.022e23,0.30000000000000004,1E+5]}",
        ] {
            assert_eq!(gap(fine), None, "{fine}");
        }
        for long in [
            "{\"n\":100000000000000000001}",
            "{\"n\":[{\"m\":-9223372036854775809}]}",
            "{\"n\":9007199254740993.0}",
            "{\"n\":3.14159265358979323846}",
        ] {
            assert!(matches!(gap(long), Some(Problem::LongNumber(_))), "{long}");
        }
    }

    fn written(mut draft: Draft) -> Draft {
        draft.content.name = "Quiz".into();
        for (i, q) in draft.content.questions.iter_mut().enumerate() {
            for (j, version) in q.versions.iter_mut().enumerate() {
                version.prompt = format!("Return {i}{j}");
                version.reference = format!("{i}{j}");
            }
        }
        draft
    }

    fn missing(draft: &Draft) -> Vec<(Place, String)> {
        let gaps = draft.gaps().into_iter();
        gaps.map(|gap| (gap.place, gap.problem.to_string()))
            .collect()
    }

    #[test]
    fn any_name_becomes_one_that_a_file_can_hold() {
        for (typed, saved) in [
            ("Historia 1.º ESO", "Historia-1.-ESO"),
            ("Año Ñandú", "Ano-Nandu"),
            ("  spaced  out!  ", "spaced-out"),
            ("l'été", "l-ete"),
            ("Straße", "Strasse"),
            ("Øre Łódź ıŞ Čz Œuvre", "Ore-Lodz-iS-Cz-Oeuvre"),
            // The same letters as macOS writes them in the name of a file.
            ("Ana\u{301}lisis N\u{303}", "Analisis-N"),
            ("Άλφα й 3", "3"),
            ("already-fine_1.2", "already-fine_1.2"),
            ("-kept-as-it-is-", "-kept-as-it-is-"),
            ("数学", ""),
            ("数学 2", "2"),
            ("", ""),
        ] {
            assert_eq!(label(typed), saved, "{typed}");
        }
        assert_eq!(label(&"ñ".repeat(90)).len(), 64);
    }

    #[test]
    fn a_question_and_an_answer_are_enough() {
        for rotating in [false, true] {
            let mut draft = Draft::new(Grading::Final);
            draft.vary(rotating);
            assert!(draft.pack().is_err());
            let draft = written(draft);
            let pack = draft.pack().unwrap();
            assert_eq!(pack.fixed(), !rotating);
            let settings = Settings {
                pack: Some(pack.clone()),
                ..Default::default()
            };
            let plan = Plan::new(settings, 26, 1).unwrap();
            assert_eq!(plan.requests(), if rotating { 2 } else { 1 });
            // The model is told how to end, and the author wrote no reason.
            let version = &pack.families[0].variants[0];
            assert_eq!(version.prompt, format!("Return 00\n\n{FINISH}"));
            assert_eq!(version.rationale, NO_REASON);
        }
    }

    #[test]
    fn editing_shows_what_was_typed_and_saves_the_same_questions() {
        for grading in [
            Grading::Final,
            Grading::Exact,
            Grading::Fields,
            Grading::Written,
        ] {
            let mut draft = written(Draft::new(grading));
            let question = &mut draft.content.questions[0];
            question.criteria = vec!["Is short".into()];
            question.versions[0].prompt = "  Keep these spaces \n".into();
            question.versions[0].reference = match grading {
                Grading::Fields => r#"{"a": 1}"#.into(),
                // The model answer is optional here.
                Grading::Written => String::new(),
                _ => " 4".into(),
            };
            let pack = draft.pack().unwrap();
            let again = Draft::edit(pack.clone());
            assert!(!again.written());
            let (one, other) = (&draft.content.questions[0], &again.content.questions[0]);
            assert_eq!(one.versions, other.versions, "{grading:?}");
            assert_eq!(one.finish, other.finish, "{grading:?}");
            assert_eq!(one.grading, other.grading);
            assert_eq!(again.content.version, "2");
            let copy = again.pack().unwrap();
            assert_eq!(copy.families, pack.families, "{grading:?}");
            assert_ne!(copy.version, pack.version);
        }
    }

    #[test]
    fn every_gap_names_its_place() {
        let mut draft = Draft::new(Grading::Final);
        let first = draft.content.questions[0].key;
        let ask = Place::Question(first, 0, Part::Ask);
        assert_eq!(
            missing(&draft),
            [
                (Place::Name, "Give the benchmark a name.".into()),
                (ask, "Write the question.".into()),
                (
                    Place::Question(first, 0, Part::Answer),
                    "Add the correct answer.".into()
                ),
            ]
        );
        let second = draft.add(Grading::Written).key;
        let mut draft = written(draft);
        draft.content.name = "数学".into();
        draft.content.version = " ".into();
        draft.content.credits.author.clear();
        let texts = |draft: &Draft| {
            missing(draft)
                .into_iter()
                .map(|(p, _)| p)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            texts(&draft),
            [
                Place::Name,
                Place::Question(second, 0, Part::Criterion(0)),
                Place::Version,
                Place::Credits,
            ]
        );
        draft.content.name = "Quiz".into();
        draft.content.version = "1".into();
        draft.content.credits.author = "Me".into();
        draft.content.questions[1].grading = Grading::Final;
        draft.content.questions[1].finish = true;
        draft.content.questions[1].versions[0].prompt = "Return 00".into();
        draft.content.questions[1].id = "question-1".into();
        assert_eq!(
            missing(&draft),
            [
                (
                    Place::Question(second, 0, Part::Ask),
                    "This asks the same as question 1.".into()
                ),
                (
                    Place::Question(second, 0, Part::Id),
                    "Question 1 has the same ID.".into()
                ),
            ]
        );
        // What is not selected needs nothing.
        draft.content.questions[1].selected = false;
        assert_eq!(draft.pack().unwrap().families.len(), 1);
        draft.content.questions[0].selected = false;
        assert_eq!(texts(&draft), [Place::Questions]);
    }

    #[test]
    fn json_answers_say_what_is_wrong_with_them() {
        let mut draft = written(Draft::new(Grading::Fields));
        for (answer, wanted) in [
            ("Paris", "Write the answer as JSON"),
            ("[1]", "Write the answer as JSON"),
            ("{}", "Use 1 to 12 fields."),
            (r#"{"el país": 1}"#, "Rename the field \"el país\"."),
        ] {
            draft.content.questions[0].versions[0].reference = answer.into();
            let found = missing(&draft);
            assert!(
                found.len() == 1 && found[0].1.starts_with(wanted),
                "{answer}: {found:?}"
            );
            assert!(draft.pack().is_err());
        }
        // Digits that the grader would round away are refused, also inside.
        for answer in [
            r#"{"n": 123456789012345678901}"#,
            r#"{"n": -9223372036854775809}"#,
            r#"{"list": [1, {"deep": 99999999999999999999}]}"#,
        ] {
            draft.content.questions[0].versions[0].reference = answer.into();
            let found = missing(&draft);
            assert!(
                found.len() == 1 && found[0].1.contains("too long to be compared exactly"),
                "{answer}: {found:?}"
            );
        }
        for answer in [
            r#"{"pais": "España"}"#,
            r#"{"avogadro": 6.022e23, "large": 1E19, "small": -1.5e-40}"#,
            r#"{"most": 18446744073709551615, "least": -9223372036854775808}"#,
            r#"{"text": "say \"12345678901234567890123\" or 98765432109876543210", "ok": true}"#,
        ] {
            draft.content.questions[0].versions[0].reference = answer.into();
            assert!(draft.pack().is_ok(), "{answer}: {:?}", missing(&draft));
        }
    }

    #[test]
    fn a_part_of_the_points_is_not_called_no_credit() {
        let mut draft = written(Draft::new(Grading::Fields));
        let question = &mut draft.content.questions[0];
        question.versions[0].reference = r#"{"city": "Paris", "river": "Seine"}"#.into();
        let mut tried = |answer: &str| {
            question.trial = answer.into();
            question.try_out().unwrap()
        };
        assert_eq!(tried(r#"{"river": "Seine", "city": "Paris"}"#), Ok(()));
        let part = tried(r#"{"city": "Paris", "river": "Rhône"}"#).unwrap_err();
        let part = part.to_string();
        assert!(part.starts_with("2 of 3 points. river should be"), "{part}");
        let none = tried("Paris").unwrap_err().to_string();
        assert!(none.starts_with("No credit."), "{none}");
    }

    #[test]
    fn a_question_changed_to_a_short_answer_asks_the_model_to_end_with_it() {
        for grading in [Grading::Written, Grading::Fields, Grading::Exact] {
            let mut draft = Draft::new(grading);
            draft.content.questions[0].grading = Grading::Final;
            assert!(draft.content.questions[0].finish, "{grading:?}");
        }
        // Someone who took the mark away keeps it so.
        let mut draft = Draft::new(Grading::Final);
        draft.content.questions[0].finish = false;
        draft.content.questions[0].grading = Grading::Exact;
        draft.content.questions[0].grading = Grading::Final;
        assert!(!draft.content.questions[0].finish);
    }

    #[test]
    fn a_tried_answer_gets_the_real_grade() {
        let mut draft = Draft::example();
        let mut tried = |i: usize, answer: &str| {
            let question = &mut draft.content.questions[i];
            question.trial = answer.into();
            question.try_out()
        };
        assert_eq!(tried(2, ""), None);
        assert_eq!(tried(2, "Carla"), Some(Ok(())));
        assert_eq!(
            tried(2, "Let me see.\n\nThe answer is: carla."),
            Some(Ok(()))
        );
        let anna = tried(2, "Anna").unwrap().unwrap_err();
        assert_eq!(anna.lost, [Lost::Answer]);
        assert_eq!(anna.to_string(), "No credit. The final answer differs.");
        assert_eq!(tried(1, "The answer is: (B)"), Some(Ok(())));
        let question = &mut draft.content.questions[0];
        question.grading = Grading::Fields;
        question.trial = r#"{"city": "Rome"}"#.into();
        // The question is not finished, so there is nothing to compare with.
        assert_eq!(question.try_out(), None);
        question.versions[0].reference = r#"{"city": "Paris"}"#.into();
        assert_eq!(
            question.try_out(),
            Some(Err(Shortfall {
                got: 1,
                most: 2,
                lost: vec![Lost::Field {
                    name: "city".into(),
                    expected: "\"Paris\"".into(),
                }],
            }))
        );
        question.trial = "Paris".into();
        let lost = question.try_out().unwrap().unwrap_err();
        assert_eq!(lost.lost[0], Lost::Shape);
        question.grading = Grading::Written;
        assert_eq!(question.try_out(), None);
    }

    #[test]
    fn a_tried_answer_is_told_when_the_question_names_no_unit() {
        let mut draft = written(Draft::new(Grading::Final));
        let question = &mut draft.content.questions[0];
        question.trial = "The answer is: 85".into();
        question.versions[0].reference = "85 minutes".into();
        question.versions[0].prompt = "How long is the film?".into();
        let lost = question.try_out().unwrap().unwrap_err();
        assert_eq!(lost.lost, [Lost::Unit]);
        question.versions[0].prompt = "How many minutes long is the film?".into();
        assert_eq!(question.try_out(), Some(Ok(())));
        // Without a unit in the reference the number decides.
        question.trial = "The answer is: 85 minutes".into();
        question.versions[0].reference = "85".into();
        question.versions[0].prompt = "How long is the film?".into();
        assert_eq!(question.try_out(), Some(Ok(())));
    }

    #[test]
    fn versions_survive_a_change_of_mind_and_only_the_first_is_saved() {
        let mut draft = Draft::new(Grading::Final);
        draft.vary(true);
        let mut draft = written(draft);
        draft.vary(false);
        assert_eq!(draft.pack().unwrap().families[0].variants.len(), 1);
        draft.vary(true);
        assert_eq!(draft.pack().unwrap().families[0].variants.len(), 3);
    }

    #[test]
    fn a_copy_takes_the_next_free_version() {
        for (version, next) in [
            ("1", "2"),
            ("1.9", "1.10"),
            ("beta", "beta-2"),
            ("v09", "v10"),
        ] {
            assert_eq!(following(version), next);
        }
        let pack = written(Draft::new(Grading::Final)).pack().unwrap();
        // The same name in other capitals is the same name.
        let saved = [("Quiz", "1"), ("QUIZ", "2")].map(|(n, v)| (n.to_owned(), v.to_owned()));
        let mut copy = Draft::edit(pack).beside(saved.to_vec());
        assert_eq!(copy.content.version, "3");
        assert!(!copy.written());
        copy.content.version = "2".into();
        assert_eq!(missing(&copy)[0].0, Place::Version);
    }

    #[test]
    fn pasted_rows_fill_the_empty_question_and_stop_at_the_limit() {
        let row = |n: usize| rows::Row {
            question: format!("How much is {n} + 1?"),
            answer: (n + 1).to_string(),
            why: String::new(),
        };
        let mut draft = Draft::new(Grading::Final);
        draft.filled((0..60).map(row).collect(), true);
        draft.content.name = "Sums".into();
        assert_eq!(draft.content.questions.len(), QUESTIONS);
        assert_eq!(draft.pack().unwrap().families.len(), QUESTIONS);
    }

    /// One question with this answer, as the grader would see it.
    fn answered(answer: &str) -> Draft {
        let mut draft = written(Draft::new(Grading::Final));
        draft.content.questions[0].versions[0].reference = answer.into();
        draft
    }

    #[test]
    fn a_message_says_what_to_change() {
        let first = |draft: &Draft| {
            draft
                .gaps()
                .first()
                .map_or(String::new(), |g| g.problem.to_string())
        };
        for (answer, says) in [
            ("The answer is Paris", "without “The answer is”"),
            ("La respuesta es: París", "without “The answer is”"),
            ("Paris\nFrance", "Write it on one line."),
            (&*"Paris ".repeat(100), "up to 500 characters"),
            ("1,234", "The comma can mean thousands or decimals."),
            ("$$", "Choose Exact text"),
        ] {
            let text = first(&answered(answer));
            assert!(text.contains(says), "{answer:?}: {text}");
        }
        let twice = fields_gap(r#"{"a": 1, "a": 2}"#, r#"{"a": 1}"#);
        assert_eq!(twice, Some(Problem::FieldTwice));
        // Other text that cannot be used is not that.
        for other in [
            r#"{"n": 1e999}"#,
            r#"{"icon": "\ud83d"}"#,
            r#"{"a": 1"#,
            "{a: 1}",
        ] {
            assert_eq!(fields_gap(other, other), Some(Problem::NotJson), "{other}");
        }

        let mut draft = answered("Paris");
        draft.content.questions.clear();
        assert_eq!(first(&draft), "Add a question.");
        // A name needs something to read, and so does everything like it.
        let mut draft = answered("Paris");
        for (name, version) in [("---", "1"), ("...", "."), ("Quiz", ".")] {
            draft.content.name = name.into();
            draft.content.version = version.into();
            assert!(draft.pack().is_err(), "{name} {version}");
        }
        draft.content.version = "1".into();
        draft.content.questions[0].topic = "--".into();
        assert!(draft.pack().is_err());
    }

    #[test]
    fn an_answer_that_no_reply_could_match_is_never_saved() {
        for typed in [
            "Paris.",
            "9:40 a.m.",
            "**Paris**",
            "$5$",
            "Alcalá-Zamora",
            "2**3",
            "1, 234",
            "[]",
            ".",
        ] {
            let mut draft = answered(typed);
            let pack = draft.pack().unwrap();
            assert_eq!(pack.families[0].variants[0].reference, typed);
            for reply in [typed.to_owned(), format!("Well. The answer is: {typed}")] {
                draft.content.questions[0].trial = reply;
                let given = draft.content.questions[0].try_out();
                assert_eq!(given, Some(Ok(())), "{typed}");
            }
        }
        for typed in ["Paris\nor Lyon", "$$", "****", "'", "#"] {
            let gaps = missing(&answered(typed));
            assert_eq!(gaps.len(), 1, "{typed}: {gaps:?}");
            assert!(
                gaps[0]
                    .1
                    .starts_with("This cannot be checked as a short answer.")
            );
            let mut draft = answered(typed);
            draft.content.questions[0].grading = Grading::Exact;
            assert!(draft.pack().is_ok(), "{typed} is fine as the whole reply");
        }
    }

    #[test]
    fn a_long_version_still_finds_a_free_one() {
        for version in ["ab".repeat(32), "9".repeat(64), "1".repeat(63) + "a"] {
            let mut pack = written(Draft::new(Grading::Final)).pack().unwrap();
            pack.version = version.clone();
            let saved = vec![("Quiz".to_owned(), version)];
            let draft = Draft::edit(pack).beside(saved);
            assert!(draft.gaps().is_empty(), "{:?}", draft.gaps());
        }
    }

    #[test]
    fn an_id_is_given_once() {
        let ids = |d: &Draft| -> Vec<String> {
            let questions = d.content.questions.iter();
            questions.map(|q| q.id.clone()).collect()
        };
        let mut draft = Draft::example();
        assert_eq!(ids(&draft), ["question-1", "question-2", "question-3"]);
        draft.content.name = "Quiz".into();
        let mut draft = Draft::edit(draft.pack().unwrap());
        draft.remove(2);
        draft.add(Grading::Final);
        assert_eq!(ids(&draft)[2], "question-4");
    }

    #[test]
    fn pasted_rows_are_judged_like_the_questions_around_them() {
        let row = |question: &str, answer: &str| rows::Row {
            question: question.into(),
            answer: answer.into(),
            why: String::new(),
        };
        let mut draft = Draft::new(Grading::Written);
        draft.content.name = "Essays".into();
        let rows = vec![row("Write about the war", "Names two causes")];
        draft.filled(rows, true);
        let pack = draft.pack().unwrap();
        assert_eq!(pack.families[0].variants[0].prompt, "Write about the war");
        let Rubric::Written { criteria } = &pack.families[0].rubric else {
            panic!("{:?}", pack.families[0].rubric);
        };
        assert_eq!(criteria, &["Names two causes"]);
    }

    #[test]
    fn questions_that_differ_only_in_spaces_are_the_same_one() {
        let mut draft = written(Draft::new(Grading::Exact));
        draft.add(Grading::Exact).versions[0] = Example {
            prompt: "Return 00\n".into(),
            reference: "1".into(),
            rationale: String::new(),
        };
        let gaps = missing(&draft);
        assert_eq!(gaps[0].1, "This asks the same as question 1.");
    }
}
