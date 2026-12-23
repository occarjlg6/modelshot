//! The answers of one snapshot or of a pair, in the forms a person can ask
//! for: a list, the texts, the differences, all the evidence or one text.
use crate::{
    common::{Result, escaped, plain},
    render::{percent, points},
};
use clap::ValueEnum;
use modelshot_core::{
    analysis::{Comparison, regraded_copy},
    bench::{Rubric, Task, Track},
    study::{Diagnostics, Execution, Grade, Method, Observation, Record, Review, Status},
};
use modelshot_engine::{
    diff::{self, Step},
    display::{counted, metadata, number, outcome, settings, value},
    names::readable,
    storage::utc,
    told,
    view::{Moves, Note, Row, Sign, View, questions, tally, ungraded},
};
use std::io::{self, IsTerminal, Write};

/// One text of one answer.
#[derive(Clone, Copy, PartialEq, ValueEnum)]
pub enum Field {
    /// What the model was asked
    Question,
    /// The expected answer
    Expected,
    /// What the model answered, in compare the later time
    Answer,
    /// What the model answered the time before. Only for compare
    Before,
}

/// A text of somebody else on one line.
pub fn line(text: &str) -> String {
    plain(text).replace(['\n', '\t'], " ")
}

/// Names of questions are cut in a list. Their ID finds the whole text.
fn title(row: &Row) -> String {
    const ROOM: usize = 60;
    let text = line(&row.title);
    match text.char_indices().nth(ROOM) {
        Some((end, _)) => format!("{}…", text[..end].trim_end()),
        None => text,
    }
}

/// What two snapshots or one hold, with the answers in the order of the view.
pub struct Reading<'a> {
    pub view: View,
    pub method: Option<Method>,
    /// The command that reads them, to name the next one.
    pub command: Option<String>,
    latest: &'a Record,
    before: Option<Vec<&'a Observation>>,
    after: Vec<(&'a Task, &'a Observation)>,
    /// Both snapshots hold the same answers.
    regraded_copy: bool,
}

/// The one question that somebody means by an ID or a number. `list` is the
/// command that shows all of them.
pub fn chosen<'a>(r: &'a Record, typed: &str, list: &str) -> Result<&'a Task> {
    let found = questions(r.run(), typed);
    if let [task] = found[..] {
        return Ok(task);
    }
    let ids: Vec<_> = found.iter().map(|task| task.id.as_str()).collect();
    Err(match &ids[..] {
        [] => format!("no question has the ID or number {typed:?}. List them with {list}"),
        ids => format!(
            "the snapshot has {} versions of question {typed:?}. Name one of them, {}",
            ids.len(),
            ids.join(" or ")
        ),
    }
    .into())
}

impl<'a> Reading<'a> {
    pub fn new(
        baseline: Option<&'a Record>,
        latest: &'a Record,
        method: Option<Method>,
        command: Option<String>,
    ) -> Self {
        Self {
            view: View::graded(baseline, latest, method),
            method,
            command,
            latest,
            before: baseline.map(|r| r.run().rows().map(|(_, o)| o).collect()),
            after: latest.run().rows().collect(),
            regraded_copy: baseline.is_some_and(|before| regraded_copy(before, latest)),
        }
    }

    /// Every question of the snapshot, whoever graded its answers.
    pub fn every(&self) -> View {
        View::new(None, self.latest)
    }

    pub fn moves(&self, cmp: &Comparison) -> Moves {
        Moves::count(cmp, &self.view)
    }

    /// Whether both names of a comparison stand for one snapshot.
    pub fn same(&self) -> bool {
        self.view.key.0.as_ref() == Some(&self.view.key.1)
    }

    /// The answers that the demo shows, without a choice.
    pub fn failures(&self) -> Vec<&Row> {
        let failed = |row: &&Row| row.track == Track::Replay && (row.below || lost(row));
        self.view.rows.iter().filter(failed).collect()
    }

    /// The question, the answer before when both runs asked it, and the answer.
    fn answer(&self, row: &Row) -> (&'a Task, Option<&'a Observation>, &'a Observation) {
        let (task, after) = self.after[row.index];
        let before = self.before.as_ref().filter(|_| row.track == Track::Replay);
        (task, before.map(|all| all[row.index]), after)
    }

    /// The ID of the question that somebody means. One that leads nowhere is an
    /// error, with the way to the right one.
    pub fn known(&self, typed: &str, attempt: Option<u8>) -> Result<String> {
        let command = self.command.as_deref().unwrap_or("modelshot inspect");
        let id = &chosen(self.latest, typed, &format!("{command} --list"))?.id;
        let repeats = self.view.repeats;
        if attempt.is_some_and(|n| !(1..=repeats).contains(&n)) {
            let count = counted(repeats.into(), "attempt");
            return Err(format!("{id} has {count}, counted from 1").into());
        }
        Ok(id.clone())
    }

    /// Why nothing is left when only one kind of grade counts.
    pub fn no_grade(&self) -> String {
        told::no_grade(self.method)
    }

    /// Why an answer of a comparison stands alone.
    fn alone(&self, out: &mut impl Write, margin: &str) -> io::Result<()> {
        if self.view.pair() && !self.same() {
            writeln!(out, "{margin}{NEW}")?;
        }
        Ok(())
    }

    /// One line for each answer, by category and track as the question map of
    /// the application has them.
    pub fn list(
        &self,
        out: &mut impl Write,
        rows: &[&Row],
        score: impl Fn(Track, &str) -> Option<String>,
    ) -> Result<()> {
        let widest = |of: fn(&Row) -> usize| rows.iter().map(|row| of(row)).max().unwrap_or(0);
        let name = widest(|row| name(row).len());
        let sign = widest(|row| told::sign(row.sign).len());
        for category in self.view.categories() {
            for track in [Track::Replay, Track::Fresh] {
                let group = |row: &&&Row| row.track == track && row.category == category;
                let mut group = rows.iter().filter(group).peekable();
                if group.peek().is_none() {
                    continue;
                }
                let score = score(track, category).map(|score| format!(" · {score}"));
                writeln!(
                    out,
                    "\n{} · {}{}",
                    line(&readable(category)),
                    readable(track.label()),
                    score.unwrap_or_default()
                )?;
                for row in group {
                    let remark = self.remark(row).map(|note| format!(" · {note}"));
                    writeln!(
                        out,
                        "  {:name$}  {:sign$}  {}  {}{}",
                        self::name(row),
                        told::sign(row.sign),
                        self.score(row, 6),
                        title(row),
                        remark.unwrap_or_default()
                    )?;
                }
            }
        }
        Ok(())
    }

    /// The score, or both of a pair, with room for the widest one.
    fn score(&self, row: &Row, width: usize) -> String {
        let after = percent(row.after);
        if self.view.pair() && row.track == Track::Replay {
            format!("{:>width$} → {after:>width$}", percent(row.before))
        } else {
            format!("{after:>width$}")
        }
    }

    /// What the sign does not say: why there is no score, or what is unusual.
    fn remark(&self, row: &Row) -> Option<&'static str> {
        let status = self.answer(row).2.response.status;
        let note = match row.note? {
            Note::NewlyUngraded if status != Status::Complete => Note::Unanswered(status),
            Note::NewlyUngraded if row.waiting => Note::ToJudge,
            Note::NewlyUngraded | Note::NewlyGraded => return None,
            note => note,
        };
        Some(told::note(note)).filter(|text| *text != told::sign(row.sign))
    }

    /// One line that says which answer follows and what happened to it.
    fn heading(&self, out: &mut impl Write, row: &Row) -> io::Result<()> {
        let remark = self.remark(row).map(|note| format!(" · {note}"));
        writeln!(
            out,
            "\n{} · {} · {} · {} · {}{}",
            name(row),
            line(&readable(&row.category)),
            title(row),
            told::sign(row.sign),
            self.score(row, 0),
            remark.unwrap_or_default()
        )
    }

    /// The texts as they were written, each under a short heading.
    pub fn texts(&self, out: &mut impl Write, rows: &[&Row]) -> Result<()> {
        for row in rows {
            let (task, before, after) = self.answer(row);
            self.heading(out, row)?;
            question(out, task)?;
            let Some(before) = before else {
                self.response(out, "Answer", task, after)?;
                continue;
            };
            self.response(out, "Answer before", task, before)?;
            if before.response.raw.is_some() && before.response.raw == after.response.raw {
                writeln!(out, "\nAnswer after\n{IDENTICAL}")?;
                self.reasons(out, task, after)?;
            } else {
                self.response(out, "Answer after", task, after)?;
            }
        }
        Ok(())
    }

    fn response(
        &self,
        out: &mut impl Write,
        heading: &str,
        task: &Task,
        o: &Observation,
    ) -> Result<()> {
        match o.response.raw.as_deref() {
            Some(raw) => block(out, heading, raw)?,
            None => writeln!(out, "\n{heading}\n{}", outcome(o.response.status).1)?,
        }
        self.reasons(out, task, o)
    }

    /// The points and why some were lost, or why an answer has none.
    fn reasons(&self, out: &mut impl Write, task: &Task, o: &Observation) -> Result<()> {
        if o.response.raw.is_some() && o.response.status != Status::Complete {
            let what = outcome(o.response.status).1;
            writeln!(out, "{what} It is left out of the score.")?;
        }
        let Some(g) = o.effective(task, self.method) else {
            return Ok(());
        };
        if let Some(why) = o.unscored(&g) {
            if o.response.status == Status::Complete {
                writeln!(out, "No score · {}", line(reason_in_words(task, o, why)))?;
            }
            return Ok(());
        }
        writeln!(out, "Score {}", points(Some(&g)))?;
        for c in g.criteria.iter().filter(|c| c.awarded < c.maximum) {
            let (name, why) = told::criterion(c);
            let lost = c.maximum - c.awarded;
            writeln!(out, "Lost {lost} · {} · {}", line(name), line(why))?;
        }
        Ok(())
    }

    /// The two answers to each question as one text, with what went and what
    /// came. Answers that are the same and kept their score are only counted,
    /// unless one question was asked for.
    pub fn differences(
        &self,
        out: &mut impl Write,
        rows: &[&Row],
        question_too: bool,
    ) -> Result<()> {
        let mut identical = 0;
        for row in rows {
            let (task, before, after) = self.answer(row);
            let Some(before) = before else {
                self.heading(out, row)?;
                if question_too {
                    question(out, task)?;
                }
                self.alone(out, "")?;
                self.response(out, "Answer", task, after)?;
                continue;
            };
            let same = before.response.raw.is_some() && before.response.raw == after.response.raw;
            if same && !row.changed && rows.len() > 1 && !question_too {
                identical += 1;
                continue;
            }
            self.heading(out, row)?;
            if question_too {
                question(out, task)?;
                writeln!(out)?;
            }
            difference(out, before, after)?;
            // The words do not tell why the score changed, or is missing.
            if same || after.response.status != Status::Complete {
                self.reasons(out, task, after)?;
            }
        }
        if identical > 0 {
            writeln!(
                out,
                "\n{} the same in both snapshots, character by character.",
                match identical {
                    1 => "1 answer is".to_owned(),
                    n => format!("{n} answers are"),
                }
            )?;
        }
        Ok(())
    }

    /// Exactly the recorded text. A terminal gets a safe copy of it.
    pub fn field(&self, out: &mut impl Write, rows: &[&Row], part: Field) -> Result<()> {
        let Some(row) = rows.first() else {
            return Err(self.no_grade().into());
        };
        let own = matches!(part, Field::Answer | Field::Before);
        if own && rows.len() > 1 {
            return Err(format!(
                "{} has {} attempts. Choose one with --attempt",
                row.id,
                rows.len()
            )
            .into());
        }
        let (task, before, after) = self.answer(row);
        let answer = |o: &'a Observation| {
            let text = o.response.raw.as_deref();
            text.ok_or_else(|| {
                format!(
                    "there is no answer to print. {}",
                    outcome(o.response.status).1
                )
            })
        };
        let text = match part {
            Field::Question => &task.prompt,
            Field::Expected => &task.reference,
            Field::Answer => answer(after)?,
            Field::Before => answer(before.ok_or("a Fresh question has no answer before")?)?,
        };
        if !io::stdout().is_terminal() {
            out.write_all(text.as_bytes())?;
            return Ok(());
        }
        let safe = plain(text);
        writeln!(out, "{safe}")?;
        if safe != *text {
            let _ = writeln!(
                io::stderr(),
                "modelshot: signs that a terminal would obey are shown as \u{fffd}. Send the output to a file to keep them."
            );
        }
        Ok(())
    }

    /// Everything that was recorded about these answers.
    pub fn evidence(&self, out: &mut impl Write, rows: &[&Row]) -> Result<()> {
        for row in rows {
            let (task, before, after) = self.answer(row);
            let Some(before) = before else {
                self.single(out, row, task, after)?;
                self.alone(out, "  ")?;
                continue;
            };
            self.pair_heading(out, row, task, before, after)?;
            writeln!(
                out,
                "  {}/{} · level {}\n  Prompt: {:?}\n  Expected: {:?}\n  Reference: {:?}",
                task.category,
                task.skill,
                task.difficulty,
                task.prompt,
                task.reference,
                task.rationale
            )?;
            for (label, o) in [("Before", before), ("After", after)] {
                let g = o.effective(task, self.method);
                let method = g.as_ref().map_or("not graded", |g| g.method.label());
                writeln!(out, "\n{label} · {method} · {}", points(g.as_deref()))?;
                writeln!(out, "  Actual: {}", value(o.response.raw.as_deref()))?;
                self.record(out, task, o)?;
            }
            same_text(out, before, after)?;
        }
        Ok(())
    }

    fn single(&self, out: &mut impl Write, row: &Row, t: &Task, o: &Observation) -> Result<()> {
        let g = o.effective(t, self.method);
        writeln!(
            out,
            "\n{} · {}/{} · level {} · {} · {}",
            name(row),
            t.category,
            t.skill,
            t.difficulty,
            g.as_ref().map_or("not graded", |g| g.method.label()),
            points(g.as_deref())
        )?;
        writeln!(
            out,
            "  Prompt: {:?}\n  Expected: {:?}\n  Actual: {}\n  Reference: {:?}",
            t.prompt,
            t.reference,
            value(o.response.raw.as_deref()),
            t.rationale
        )?;
        self.record(out, t, o)
    }

    /// How an answer arrived, how it was graded, what ran and who reviewed it.
    fn record(&self, out: &mut impl Write, t: &Task, o: &Observation) -> Result<()> {
        for row in metadata(&o.response) {
            writeln!(out, "  {row}")?;
        }
        if let Some(d) = o.diagnostic(t, self.method) {
            writeln!(out, "  {}", d.label())?;
        }
        if o.format_only(t, self.method) {
            writeln!(
                out,
                "  Format-only miss · strict answer format was required."
            )?;
        }
        if let Some(g) = o.effective(t, self.method) {
            points_of(out, "  ", t, o, &g)?;
        }
        if let Some(exec) = &o.execution {
            execution(out, exec)?;
        }
        for failed in &o.failed_judgments {
            let what = match failed.judge.response.status {
                Status::Complete => "Unusable judge response",
                _ => "Judge request without a complete answer",
            };
            writeln!(
                out,
                "  {what} (grade unchanged) {}",
                escaped(&serde_json::to_string(failed)?)
            )?;
        }
        if !o.reviews.is_empty() {
            let g = &o.original;
            let method = g.method.label();
            writeln!(out, "  Original grade · {method} · {}", points(Some(g)))?;
            points_of(out, "    ", t, o, g)?;
            for review in &o.reviews {
                reviewed(out, t, o, review)?;
            }
        }
        Ok(())
    }

    fn pair_heading(
        &self,
        out: &mut impl Write,
        row: &Row,
        task: &Task,
        before: &Observation,
        after: &Observation,
    ) -> Result<()> {
        let direction = match (row.sign, row.note) {
            (Sign::Lost, _) => "Newly ungraded",
            (Sign::Gained, _) => "Newly graded",
            (Sign::Regraded, _) => told::note(Note::MethodChanged),
            // An answer that stayed the same did not get better or worse.
            (Sign::Lower | Sign::Higher, _) if self.regraded_copy => told::sign(row.sign),
            (Sign::Lower, _) => "Regressed",
            (Sign::Higher, _) => "Improved",
            (Sign::Ungraded, _) if row.waiting => told::note(Note::ToJudge),
            (Sign::Ungraded, _) => "Unscored",
            _ => "Unchanged",
        };
        let points = |o: &Observation| points(o.effective(task, self.method).as_deref());
        writeln!(
            out,
            "\n{direction}  {}  {} → {} · {}",
            name(row),
            points(before),
            points(after),
            title(row)
        )?;
        Ok(())
    }

    /// How many pairs got worse, above all of them.
    pub fn pairs(&self, out: &mut impl Write, cmp: &Comparison) -> Result<()> {
        let moves = self.moves(cmp);
        let lower = match moves.regraded_copy {
            true => format!("{} scored lower", counted(moves.lower, "question")),
            false => counted(moves.lower, "regressed question"),
        };
        writeln!(
            out,
            "\nExact replay pairs · {lower} · {} · Fresh questions are summarized by matched group only",
            counted(moves.lost, "newly ungraded attempt")
        )?;
        Ok(())
    }

    /// The pairs of a comparison: what was expected, what came and which
    /// points were lost.
    pub fn changes(&self, out: &mut impl Write, rows: &[&Row]) -> Result<()> {
        for row in rows {
            let (task, before, y) = self.answer(row);
            let Some(x) = before else {
                self.single(out, row, task, y)?;
                self.alone(out, "  ")?;
                continue;
            };
            self.pair_heading(out, row, task, x, y)?;
            writeln!(
                out,
                "  Expected: {:?}\n  Previous: {}\n  Actual:   {}",
                task.reference,
                value(x.response.raw.as_deref()),
                value(y.response.raw.as_deref())
            )?;
            same_text(out, x, y)?;
            if y.response.status != Status::Complete {
                writeln!(out, "  Status: {}", y.response.status.label())?;
            }
            if y.format_only(task, self.method) {
                writeln!(
                    out,
                    "  Format-only miss · the strict score includes response format."
                )?;
            }
            for (label, o) in [("Previous", x), ("Latest", y)] {
                self.losses(out, label, task, o)?;
            }
            writeln!(out, "  Reference: {:?}", task.rationale)?;
        }
        Ok(())
    }

    fn losses(
        &self,
        out: &mut impl Write,
        label: &str,
        task: &Task,
        o: &Observation,
    ) -> Result<()> {
        let Some(g) = o.effective(task, self.method) else {
            return Ok(());
        };
        if let Some(why) = o.unscored(&g) {
            writeln!(out, "  {label} · {}", reason_in_words(task, o, why))?;
        }
        for c in g.criteria.iter().filter(|c| c.awarded < c.maximum) {
            let (name, why) = told::criterion(c);
            writeln!(
                out,
                "  {label} lost {} · {name:?}: {why:?} · expected {:?}, got {:?}",
                c.maximum - c.awarded,
                c.expected,
                c.actual
            )?;
        }
        Ok(())
    }

    /// The Fresh answers that a comparison leaves out, and how to see them.
    pub fn more_fresh(&self, out: &mut impl Write) -> Result<()> {
        let fresh: Vec<_> = self
            .view
            .rows
            .iter()
            .filter(|row| row.track == Track::Fresh)
            .collect();
        if fresh.is_empty() || self.same() {
            return Ok(());
        }
        let counts: Vec<_> = tally(&fresh).into_iter().map(told::tallied).collect();
        writeln!(
            out,
            "\nThe later snapshot also has {} to new questions · {}",
            counted(fresh.len(), "Fresh answer"),
            counts.join(" · ")
        )?;
        if let Some(command) = &self.command {
            writeln!(out, "See them with {command} --fresh --list")?;
        }
        Ok(())
    }
}

const IDENTICAL: &str = "Both answers are identical, character by character.";
const NEW: &str = "This question is new in the later snapshot, so there is no earlier answer.";
pub const SAME: &str = "Both names stand for the same snapshot, so nothing can differ.";

/// The ID with the attempt, as every output writes it.
fn name(row: &Row) -> String {
    format!("{} #{}", row.id, row.attempt)
}

fn lost(row: &Row) -> bool {
    row.sign == Sign::Lost
}

/// Why there is no score. An answer that never came is told in words, because
/// the recorded reason only repeats its status. The one of a written answer
/// asks for a grade that it can have by now.
fn reason_in_words<'a>(task: &Task, o: &Observation, reason: &'a str) -> &'a str {
    match o.response.status {
        Status::Complete if matches!(task.rubric, Rubric::Written { .. }) && !ungraded(task, o) => {
            "No rule can grade a written answer, so a person or a judge did."
        }
        Status::Complete => reason,
        status => outcome(status).1,
    }
}

/// What a grade gave for each criterion, or why it gave nothing.
fn points_of(
    out: &mut impl Write,
    margin: &str,
    task: &Task,
    o: &Observation,
    g: &Grade,
) -> io::Result<()> {
    if let Some(reason) = o.unscored(g) {
        let why = reason_in_words(task, o, reason);
        writeln!(out, "{margin}Unscored: {why}")?;
    }
    for c in &g.criteria {
        let (name, why) = told::criterion(c);
        writeln!(
            out,
            "{margin}{}/{} {name:?} · expected {:?}, got {:?} · {why:?}",
            c.awarded, c.maximum, c.expected, c.actual
        )?;
    }
    Ok(())
}

/// A later grade by a person or a judge, with all that the judge was asked and
/// answered.
fn reviewed(out: &mut impl Write, task: &Task, o: &Observation, review: &Review) -> Result<()> {
    let g = review.evaluate(task, &o.response)?;
    writeln!(
        out,
        "  Review by {:?} · {} · {} · {}",
        review.reviewer,
        g.method.label(),
        utc(review.recorded_ms),
        points(Some(&g))
    )?;
    points_of(out, "    ", task, o, &g)?;
    if let Some(judge) = &review.judge {
        writeln!(out, "    Prompt: {:?}", judge.prompt)?;
        writeln!(out, "    Actual: {}", value(judge.response.raw.as_deref()))?;
        for row in settings(&judge.model)
            .iter()
            .chain(&metadata(&judge.response))
        {
            writeln!(out, "    {row}")?;
        }
    }
    Ok(())
}

fn same_text(out: &mut impl Write, x: &Observation, y: &Observation) -> io::Result<()> {
    if x.response.raw.is_some() && x.response.raw == y.response.raw {
        writeln!(out, "  {IDENTICAL}")?;
    }
    Ok(())
}

fn question(out: &mut impl Write, task: &Task) -> io::Result<()> {
    block(out, "Question", &task.prompt)?;
    block(out, "Expected answer", &task.reference)?;
    if !task.rationale.is_empty() {
        block(out, "Explanation", &task.rationale)?;
    }
    Ok(())
}

/// A text under its heading. The margin tells its lines from ours.
fn block(out: &mut impl Write, heading: &str, text: &str) -> io::Result<()> {
    writeln!(out, "\n{heading}")?;
    if text.trim().is_empty() {
        return writeln!(out, "The text is empty.");
    }
    for line in plain(text).lines() {
        match line {
            "" => writeln!(out)?,
            line => writeln!(out, "  {line}")?,
        }
    }
    Ok(())
}

fn difference(out: &mut impl Write, before: &Observation, after: &Observation) -> Result<()> {
    let texts = [before, after].map(|o| o.response.raw.as_deref());
    for (which, o) in [("Earlier", before), ("Later", after)] {
        if o.response.raw.is_none() {
            let why = outcome(o.response.status).1;
            writeln!(out, "{which} snapshot · {why}")?;
        }
    }
    if texts[0] == texts[1] {
        if texts[0].is_some() {
            writeln!(out, "{IDENTICAL}")?;
        }
        return Ok(());
    }
    let [old, new] = texts.map(Option::unwrap_or_default);
    let found = diff::compare(old, new);
    if !found.visible() {
        writeln!(
            out,
            "The words are identical. Only line breaks differ, such as one at the end."
        )?;
        return Ok(());
    }
    steps(out, &found.steps(old, new))?;
    Ok(())
}

/// Every difference with a few lines around it.
fn steps(out: &mut impl Write, steps: &[Step]) -> io::Result<()> {
    const AROUND: usize = 3;
    let near = |i: usize| {
        let around = &steps[i.saturating_sub(AROUND)..(i + AROUND + 1).min(steps.len())];
        around.iter().any(|step| !matches!(step, Step::Same(_)))
    };
    let mut hidden = 0;
    for (i, step) in steps.iter().enumerate() {
        if !near(i) {
            hidden += 1;
            continue;
        }
        left_out(out, std::mem::take(&mut hidden))?;
        let (sign, text, words) = match step {
            Step::Same(text) => (' ', text, &[][..]),
            Step::Gone(text, words) => ('-', text, *words),
            Step::New(text, words) => ('+', text, *words),
        };
        writeln!(out, "{sign} {}", plain(text))?;
        if !words.is_empty() {
            const MOST: usize = 8;
            let parts: Vec<_> = words
                .iter()
                .filter_map(|range| text.get(range.clone()))
                .collect();
            let more = parts.len().saturating_sub(MOST);
            let parts: Vec<_> = parts
                .iter()
                .take(MOST)
                .map(|part| format!("{part:?}"))
                .collect();
            let more = if more > 0 {
                format!(" and {more} more")
            } else {
                String::new()
            };
            writeln!(out, "    differs in {}{more}", parts.join(", "))?;
        }
    }
    left_out(out, hidden)
}

fn left_out(out: &mut impl Write, lines: usize) -> io::Result<()> {
    match lines {
        0 => Ok(()),
        1 => writeln!(out, "  … 1 line that is the same"),
        n => writeln!(out, "  … {n} lines that are the same"),
    }
}

fn execution(out: &mut impl Write, exec: &Execution) -> Result<()> {
    writeln!(
        out,
        "  Sandbox {:?} · {:?} · elapsed {} ms · seed {}",
        exec.backend,
        exec.status,
        number(exec.elapsed_ms),
        exec.seed
    )?;
    writeln!(
        out,
        "  Diagnostics {:?}\n  Stdout {:?}",
        exec.diagnostics, exec.stdout
    )?;
    if let Some(example) = exec.smallest_failure() {
        writeln!(
            out,
            "  Smallest observed failure · {} case {} · input {:?} · expected {}, got {:?}",
            if example.diagnostic {
                "diagnostic"
            } else {
                "scored"
            },
            example.case_number,
            example.input,
            example.expected,
            example.actual
        )?;
    }
    if let Some(probes) = &exec.reductions {
        reductions(out, probes)?;
    }
    for (i, c) in exec.cases.iter().enumerate() {
        writeln!(out, "    Case {}: {:?} -> {}", i + 1, c.input, c.expected)?;
    }
    Ok(())
}

/// Smaller inputs that were tried after a failure. They never count.
fn reductions(out: &mut impl Write, d: &Diagnostics) -> io::Result<()> {
    writeln!(
        out,
        "  Unscored reduction probes · {:?} · {} cases · {} ms · diagnostics {:?}",
        d.status,
        d.cases.len(),
        d.elapsed_ms,
        d.diagnostics
    )?;
    writeln!(out, "    Probe stdout {:?}", d.stdout)?;
    for (i, c) in d.cases.iter().enumerate() {
        writeln!(out, "    Probe {}: {:?} -> {}", i + 1, c.input, c.expected)?;
    }
    Ok(())
}
