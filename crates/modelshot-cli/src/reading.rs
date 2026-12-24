//! Reading a snapshot, comparing two and looking for words in one.
pub mod answers;

use crate::{
    common::{DEFAULT_THRESHOLD, Result, load, study},
    legacy,
    options::{fraction, method, some},
    render,
};
use answers::{Field, Reading, SAME};
use clap::{Args, ValueEnum};
use modelshot_core::{
    analysis::{Comparison, Delta},
    bench::Track,
    study::{Method, Record},
};
use modelshot_engine::{
    display::{counted, path as shown, typed, typed_path},
    lookup::{self, Lost},
    search::{self, Needle, Part},
    storage::Document,
    told,
    view::{Certainty, Filter, Row, Sign, TESTABLE},
};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Which answers to show and how. It is the same for one snapshot and for two.
#[derive(Args)]
pub struct Pick {
    /// Show one question only, by the ID that --list shows, or by its ID or number in the benchmark
    #[arg(long, visible_alias = "question", value_name = "ID")]
    task: Option<String>,
    /// Show one attempt of that question only, counted from 1
    #[arg(long, value_name = "NUMBER", requires = "task")]
    attempt: Option<u8>,
    /// Show only one kind of answer
    #[arg(long, value_name = "KIND", conflicts_with = "failures")]
    only: Option<Only>,
    /// Show only questions with these words in their ID, category, skill or title
    #[arg(long, value_name = "WORDS")]
    search: Option<String>,
    /// Show one line for each answer
    #[arg(long, conflicts_with = "text")]
    list: bool,
    /// Show the question, the expected answer and the answer with their own line breaks
    #[arg(long)]
    text: bool,
    /// Print one text exactly as recorded and nothing else
    #[arg(long, value_name = "PART", requires = "task", conflicts_with_all = ["list", "text"])]
    field: Option<Field>,
    /// Show the score of every skill instead of the answers
    #[arg(long, conflicts_with_all = ["task", "only", "search", "list", "text", "field", "failures"])]
    skills: bool,
}

#[derive(Clone, Copy, PartialEq, ValueEnum)]
enum Only {
    /// Answers whose score or kind of grade changed. Only for compare
    Changed,
    /// Answers below full credit
    Below,
    /// Answers without a grade
    Ungraded,
    /// Answers that wait for a person to grade them
    Waiting,
    /// Every answer
    All,
}

impl Only {
    fn filter(self) -> Filter {
        match self {
            Self::Changed => Filter::Changed,
            Self::Below => Filter::Below,
            Self::Ungraded => Filter::Ungraded,
            Self::Waiting => Filter::Waiting,
            Self::All => Filter::All,
        }
    }
}

impl Pick {
    /// Nothing but the usual output, which first-format files have too.
    fn usual(&self) -> bool {
        self.task.is_none()
            && self.only.is_none()
            && self.search.is_none()
            && self.field.is_none()
            && !(self.list || self.text || self.skills)
    }

    /// Some answers only, by what they are and not by their name.
    fn filtered(&self, failures: bool) -> bool {
        failures || self.search.is_some() || self.only.is_some_and(|only| only != Only::All)
    }

    /// Name the chosen question as this snapshot does.
    fn settle(&mut self, reading: &Reading) -> Result<()> {
        if let Some(typed) = &self.task {
            self.task = Some(reading.known(typed, self.attempt)?);
        }
        Ok(())
    }

    /// The chosen answers. Anything that cannot be found is an error before
    /// the first line is printed.
    fn rows<'a>(&self, reading: &'a Reading, failures: bool, fresh: bool) -> Result<Vec<&'a Row>> {
        let pair = reading.view.pair();
        if self.only == Some(Only::Changed) && !pair {
            return Err(
                "one snapshot has no changes. Use modelshot compare BASELINE LATEST --only changed"
                    .into(),
            );
        }
        if self.field == Some(Field::Before) && !pair {
            return Err("one snapshot has no answer before. Use --field answer here, or --field before with modelshot compare".into());
        }
        let filter = self.only.map_or(Filter::All, Only::filter);
        let words = self.search.as_deref().unwrap_or_default();
        let failed = |row: &&Row| {
            let ungraded = if pair {
                row.sign == Sign::Lost
            } else {
                row.ungraded
            };
            !failures || row.below || ungraded
        };
        let rows = reading.view.rows.iter();
        let rows: Vec<_> = rows
            .filter(|row| self.within(row, pair, fresh))
            .filter(failed)
            .filter(|row| row.matches(filter) && row.named(words))
            .collect();
        if self.field.is_some() && rows.is_empty() {
            let why = self.nothing(reading, failures, fresh);
            return Err(format!("there is nothing to print. {why}").into());
        }
        Ok(rows)
    }

    /// Whether an answer belongs to the chosen question. A Fresh question has
    /// no counterpart, so a comparison shows one only when it is asked for.
    fn within(&self, row: &Row, pair: bool, fresh: bool) -> bool {
        match &self.task {
            Some(id) => row.id == *id && self.attempt.is_none_or(|n| row.attempt == n),
            None => !pair || fresh || row.track == Track::Replay,
        }
    }

    /// Say why there is nothing to show, or that this is only a part.
    fn closing(
        &self,
        out: &mut impl Write,
        reading: &Reading,
        shown: usize,
        failures: bool,
        fresh: bool,
    ) -> Result<()> {
        if shown == 0 {
            writeln!(out, "\n{}", self.nothing(reading, failures, fresh))?;
        } else if self.filtered(failures) {
            let pair = reading.view.pair();
            let all = |row: &&Row| !pair || fresh || row.track == Track::Replay;
            let all = counted(reading.view.rows.iter().filter(all).count(), "answer");
            writeln!(out, "\n{shown} of {all} shown.")?;
        }
        Ok(())
    }

    /// Why no answer is left. One option is blamed only when it leaves
    /// nothing by itself.
    fn nothing(&self, reading: &Reading, failures: bool, fresh: bool) -> String {
        let pair = reading.view.pair();
        let rows = &reading.view.rows;
        let listed = |row: &&Row| !pair || fresh || row.track == Track::Replay;
        // Words are looked for in every question, with this kind of grade or without.
        let every = reading.every();
        let words = self.search.as_deref().unwrap_or_default();
        let grade = reading.method.map_or("a grade", told::grade_by);
        let kind = failures || self.only.is_some_and(|only| only != Only::All);
        let used = [
            self.task.is_some(),
            self.search.is_some(),
            kind,
            reading.method.is_some(),
        ];
        match self.only {
            _ if rows.is_empty() => reading.no_grade(),
            _ if !every.rows.iter().any(|row| row.named(words)) => {
                "No question has these words in its ID, category, skill or title. To look in the texts, use modelshot find.".into()
            }
            _ if !every.rows.iter().filter(listed).any(|row| row.named(words)) => {
                "Only Fresh questions have these words. Add --fresh to see them.".into()
            }
            _ if !rows.iter().any(|row| self.within(row, pair, fresh)) => {
                match (&self.task, self.attempt) {
                    (None, _) => format!("Only Fresh answers have {grade}. Add --fresh to see them."),
                    (_, None) => format!("No answer to this question has {grade}."),
                    (_, Some(_)) => format!("This attempt does not have {grade}."),
                }
            }
            _ if used.iter().filter(|used| **used).count() > 1 => {
                "No answer fits all of these options. Leave one out to see more.".into()
            }
            _ if failures && pair => {
                "No repeated answer is below full credit or lost its grade.".into()
            }
            _ if failures => "Every answer shown here earned full credit.".into(),
            Some(Only::Changed) => render::UNCHANGED.into(),
            Some(Only::Below) => "No answer is below full credit.".into(),
            Some(Only::Ungraded) => "Every answer has a grade.".into(),
            Some(Only::Waiting) => "No answer waits for a person.".into(),
            _ => "There are no answers to show.".into(),
        }
    }
}

#[derive(Args)]
pub struct Inspect {
    /// Snapshot: a file, the start of an ID, latest or baseline
    #[arg(value_name = "SNAPSHOT")]
    file: PathBuf,
    #[command(flatten)]
    pick: Pick,
    /// Count only one kind of grade: deterministic (by a rule), ai (by a judge) or human (by a person)
    #[arg(long,value_parser=method)]
    method: Option<Method>,
    /// Leave out the answers with full credit
    #[arg(long)]
    failures: bool,
}

/// The option of a command that repeats this choice of grades.
fn by(method: Option<Method>) -> String {
    method.map_or(String::new(), |m| format!(" --method {}", m.label()))
}

impl Inspect {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        let path = lookup::snapshot(&self.file)?;
        match load(&path)? {
            Document::Demo(r) => {
                if !self.pick.usual() || self.method.is_some() || self.failures {
                    return Err("a file of the first version is always shown in full. Leave out the options".into());
                }
                writeln!(out, "File {}", shown(&path))?;
                legacy::inspect(out, &r)
            }
            Document::Study(r) => self.study(out, &r, &path),
        }
    }

    fn study(mut self, out: &mut impl Write, r: &Record, path: &Path) -> Result<()> {
        let name = typed_path(&self.file);
        let command = format!("modelshot inspect {name}{}", by(self.method));
        let reading = Reading::new(None, r, self.method, Some(command));
        self.pick.settle(&reading)?;
        let pick = &self.pick;
        let rows = pick.rows(&reading, self.failures, false)?;
        if let Some(part) = pick.field {
            return reading.field(out, &rows, part);
        }
        if pick.text {
            reading.texts(out, &rows)?;
        } else if pick.list {
            render::opening(out, r, &reading)?;
            self.next(out, &reading, &name)?;
            reading.list(out, &rows, render::group_scores(r, self.method))?;
        } else if pick.skills {
            render::opening(out, r, &reading)?;
            return render::skills(out, None, r, self.method);
        } else {
            render::opening(out, r, &reading)?;
            self.next(out, &reading, &name)?;
            render::details(out, r, self.method, Some(path))?;
            reading.evidence(out, &rows)?;
        }
        pick.closing(out, &reading, rows.len(), self.failures, false)
    }

    /// Nobody who already chose some answers needs to hear how.
    fn next(&self, out: &mut impl Write, reading: &Reading, name: &str) -> Result<()> {
        if self.pick.filtered(self.failures) || self.pick.task.is_some() {
            return Ok(());
        }
        render::next(out, reading, name, self.pick.list)
    }
}

#[derive(Args)]
pub struct Compare {
    /// The earlier snapshot: a file, the start of an ID, latest or baseline
    #[arg(value_name = "BASELINE")]
    baseline: PathBuf,
    /// The later snapshot, named the same way
    #[arg(value_name = "LATEST")]
    latest: PathBuf,
    #[command(flatten)]
    pick: Pick,
    /// Show line by line how the two answers to a question differ
    #[arg(long, conflicts_with_all = ["list", "field", "skills"])]
    diff: bool,
    /// Show everything: the scores of every category, how each run went, the settings that differ and
    /// the answers that did not change
    #[arg(long, conflicts_with_all = ["list", "text", "field", "skills", "diff"])]
    details: bool,
    /// Show the Fresh answers of the later snapshot too, which have no earlier answer
    #[arg(long, conflicts_with = "skills")]
    fresh: bool,
    /// End with exit code 1 if the exact test finds a drop, or if it cannot: with several attempts
    /// per question, fewer than 6 comparable Replay questions or a regraded copy
    #[arg(long)]
    fail_on_regression: bool,
    /// Show only Replay answers below full credit, and those that lost their grade
    #[arg(long)]
    failures: bool,
    /// Count only one kind of grade: deterministic (by a rule), ai (by a judge) or human (by a person)
    #[arg(long,value_parser=method)]
    method: Option<Method>,
    /// The smallest change of the score that matters to you, 0 to 1. Larger ones are marked
    #[arg(long,value_parser=fraction,allow_negative_numbers=true,default_value_t=DEFAULT_THRESHOLD, value_name = "NUMBER")]
    threshold: f64,
}

impl Compare {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        match (load(&self.baseline)?, load(&self.latest)?) {
            (Document::Demo(a), Document::Demo(b)) => {
                if self.method.is_some() || self.threshold != DEFAULT_THRESHOLD {
                    return Err("v1 demo files have one fixed grading method and no practical threshold. Leave out --method and --threshold.".into());
                }
                if !self.pick.usual() || self.diff || self.fresh {
                    return Err("files of the first version are always compared in full. Only --failures works with them".into());
                }
                legacy::comparison(out, &a, &b, self.failures)?;
                if self.fail_on_regression {
                    return Err("files of the first version have no exact test. Regression check is inconclusive.".into());
                }
                Ok(())
            }
            (Document::Study(a), Document::Study(b)) => self.study(out, &a, &b),
            _ => Err("cannot compare different snapshot schemas. One of the two files comes from the first version of Modelshot, which can only be compared with another one of its kind".into()),
        }
    }

    fn study(mut self, out: &mut impl Write, a: &Record, b: &Record) -> Result<()> {
        let cmp = render::compared(a, b, self.method, self.threshold)?;
        let (from, to) = (typed_path(&self.baseline), typed_path(&self.latest));
        let mut command = format!("modelshot compare {from} {to}{}", by(self.method));
        if self.threshold != DEFAULT_THRESHOLD {
            command += &format!(" --threshold {}", self.threshold);
        }
        let reading = Reading::new(Some(a), b, self.method, Some(command));
        self.pick.settle(&reading)?;
        let pick = &self.pick;
        let mut rows = pick.rows(&reading, self.failures, self.fresh)?;
        let texts = self.diff || pick.text || pick.task.is_some() && !pick.list;
        let chosen = pick.filtered(self.failures) || pick.only.is_some();
        // Without a choice, what stayed the same waits for --details.
        let usual = !(texts || pick.list || self.details);
        let short = usual && !chosen;
        if texts && pick.field.is_none() && reading.same() {
            writeln!(out, "{SAME}")?;
        }
        if let Some(part) = pick.field {
            reading.field(out, &rows, part)?;
        } else if pick.skills {
            render::identities(out, a, b)?;
            render::verdict(out, &reading, &cmp)?;
            render::notes(out, &cmp)?;
            render::skills(out, Some(a), b, self.method)?;
        } else {
            if self.diff {
                reading.differences(out, &rows, pick.text)?;
            } else if pick.text {
                reading.texts(out, &rows)?;
            } else if pick.task.is_some() && !pick.list {
                reading.evidence(out, &rows)?;
            } else {
                render::identities(out, a, b)?;
                render::verdict(out, &reading, &cmp)?;
                if !pick.filtered(self.failures) {
                    render::next_of_pair(out, &reading)?;
                }
                if pick.list {
                    render::notes(out, &cmp)?;
                    reading.list(out, &rows, render::matched_scores(&cmp))?;
                } else if self.details {
                    render::groups(out, a, b, &cmp, self.method)?;
                    reading.pairs(out, &cmp)?;
                    reading.changes(out, &rows)?;
                } else {
                    render::brief(out, a, b, &cmp, self.method)?;
                    if short {
                        rows.retain(|row| row.changed || row.track == Track::Fresh);
                        render::changed(out, &reading, &rows)?;
                    } else {
                        reading.changes(out, &rows)?;
                    }
                }
            }
            if !short {
                pick.closing(out, &reading, rows.len(), self.failures, self.fresh)?;
            }
            if !(self.fresh || texts) {
                reading.more_fresh(out)?;
            }
            if usual {
                render::more(out, &reading)?;
            }
        }
        if !self.fail_on_regression {
            return Ok(());
        }
        if reading.same() {
            return Err("both names stand for the same snapshot, so nothing can differ. Regression check is inconclusive.".into());
        }
        if cmp.regraded_copy {
            return Err("both snapshots hold the same answers, and only the grades can differ. Regression check is inconclusive.".into());
        }
        if cmp.paired.iter().all(|p| p.matched_attempts == 0) {
            return Err("no comparable replay answers. Regression check is inconclusive.".into());
        }
        regression(out, &cmp)
    }
}

/// The exact test decides. Single questions and the average move by chance
/// too, so a script that stopped for them would stop nearly every time.
fn regression(out: &mut impl Write, cmp: &Comparison) -> Result<()> {
    let whole = |d: &&Delta| d.category.is_none() && d.track == Track::Replay;
    let replay = cmp.groups.iter().find(whole);
    let replay = replay.ok_or("no Replay questions. Regression check is inconclusive.")?;
    let certainty = Certainty::of(cmp, replay);
    if certainty == Certainty::SeveralAttempts {
        return Err("the exact test needs a single attempt per question, and these runs have several. Regression check is inconclusive.".into());
    }
    if replay.usable < TESTABLE {
        return Err(format!(
            "the exact test needs at least {TESTABLE} comparable Replay questions, and here are {}. Regression check is inconclusive.",
            replay.usable
        )
        .into());
    }
    if certainty.alarm() {
        return Err(format!(
            "the exact test found a drop. {}",
            told::certainty(certainty).detail
        )
        .into());
    }
    writeln!(
        out,
        "\nRegression check passed. The exact test found no drop, but a small one can go unnoticed."
    )?;
    Ok(())
}

#[derive(Args)]
pub struct Find {
    /// The snapshot to look in: a file, the start of an ID, latest or baseline
    #[arg(value_name = "SNAPSHOT")]
    file: PathBuf,
    /// The words to look for, in upper or lower case and with or without accents. An answer has
    /// to hold all of them
    #[arg(required = true, value_name = "WORDS")]
    words: Vec<String>,
    /// Look in the answers of this earlier snapshot too, to the same questions
    #[arg(long, value_name = "SNAPSHOT")]
    baseline: Option<PathBuf>,
    /// Show at most this many answers
    #[arg(long, value_name = "NUMBER", default_value_t = 50, value_parser = some)]
    limit: usize,
}

impl Find {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        let latest = study(&self.file).map_err(|error| self.lost(error))?;
        let baseline = self.baseline.as_deref().map(study).transpose()?;
        if let Some(earlier) = &baseline {
            render::compared(earlier, &latest, None, DEFAULT_THRESHOLD)?;
        }
        let words = self.words.join(" ");
        let needle = Needle::new(&words).ok_or("type at least two letters to look for")?;
        let (hits, more) = search::answers(&latest, baseline.as_ref(), &needle, self.limit);
        let Some(first) = hits.first() else {
            return Err(format!("no question or answer holds {words:?}").into());
        };
        for hit in &hits {
            let (place, line) = match &hit.quote {
                Some(quote) => (place(quote.part), quote.text.clone()),
                None => ("name", format!("{} / {}", hit.category, hit.skill)),
            };
            writeln!(
                out,
                "{} #{} · {place} · {}",
                hit.id,
                hit.attempt,
                answers::line(&line)
            )?;
        }
        let command = match self.baseline.as_deref().filter(|_| first.paired) {
            Some(earlier) => format!("compare {} {}", typed_path(earlier), typed_path(&self.file)),
            None => format!("inspect {}", typed_path(&self.file)),
        };
        let count = match (more, hits.len()) {
            (true, n) => {
                let shown = counted(n, "answer");
                format!("Only {shown} shown. See more with --limit {}.", n * 2)
            }
            (false, 1) => "1 answer holds these words.".into(),
            (false, n) => format!("{n} answers hold these words."),
        };
        writeln!(
            out,
            "\n{count} Open one with modelshot {command} --task {} --attempt {} --text",
            first.id, first.attempt
        )?;
        Ok(())
    }

    /// The first word may have been meant as one to look for.
    fn lost(&self, error: Box<dyn std::error::Error>) -> Box<dyn std::error::Error> {
        let unknown = matches!(
            error.downcast_ref(),
            Some(modelshot_engine::Error::Lost(
                Lost::Snapshot(_) | Lost::Short
            ))
        );
        if !unknown {
            return error;
        }
        let words: Vec<_> = self.words.iter().map(typed).collect();
        let hyphen = self.words.iter().any(|word| word.starts_with('-'));
        format!(
            "{error}. The snapshot comes first and then the words, such as modelshot find latest {}{}",
            if hyphen { "-- " } else { "" },
            words.join(" ")
        )
        .into()
    }
}

/// The name of `--field` for the text that holds the words.
fn place(part: Part) -> &'static str {
    match part {
        Part::Question => "question",
        Part::Expected => "expected",
        Part::Before => "before",
        Part::After | Part::Response => "answer",
    }
}
