//! What both clients show about each answer: whether it changed, whether it
//! got full credit and who still has to look at it. Derived once when a
//! snapshot or a pair is opened.
//!
//! This only reads grades the engine already recorded. It computes no score.
use crate::{
    names::{first_line, readable},
    search,
};
use modelshot_core::{
    analysis::{Comparison, Content, Delta, Pair},
    bench::{Rubric, Task, Track},
    study::{Diagnostic, Method, Observation, Record, Run, Status},
};
use std::cmp::Ordering;

/// The questions that somebody means: the one with this ID or, when a
/// snapshot has none, those with this ID or this number in its benchmark. A
/// benchmark that changes its questions asks two versions of each.
pub fn questions<'a>(run: &'a Run, typed: &str) -> Vec<&'a Task> {
    let tasks = &run.plan.tasks;
    if let Some(task) = tasks.iter().find(|task| task.id == typed) {
        return vec![task];
    }
    let pack = run.plan.settings.pack.as_ref();
    let count = pack.map_or(tasks.len(), |pack| pack.families.len());
    let ids = pack.and_then(|pack| pack.manifest.as_ref()).map(|m| &m.ids);
    let number = || typed.parse::<usize>().ok()?.checked_sub(1);
    let place = ids.and_then(|ids| ids.iter().position(|id| id == typed));
    match place.or_else(number).filter(|place| *place < count) {
        Some(place) => tasks.iter().skip(place).step_by(count).collect(),
        None => Vec::new(),
    }
}

/// Whether this answer has no score yet, by a rule, a judge or a person.
pub fn ungraded(task: &Task, answer: &Observation) -> bool {
    let newest = answer.effective(task, None);
    newest.is_none_or(|grade| grade.points().is_none())
}

/// Whether an answer is there and only a judgment is missing.
pub fn waits(task: &Task, answer: &Observation) -> bool {
    ungraded(task, answer)
        && answer.response.status == Status::Complete
        && matches!(task.rubric, Rubric::Written { .. })
}

/// How a score moved. Averages of the same grades can differ in their last
/// digit, and that is no change.
pub fn moved(before: f64, after: f64) -> Ordering {
    if (after - before).abs() <= 1e-12 {
        Ordering::Equal
    } else {
        after.total_cmp(&before)
    }
}

/// What happened to one answer. The same sign appears in the answer map, in
/// lists and beside the evidence.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sign {
    Lower,
    Higher,
    Full,
    Below,
    /// The content was right and only the required format was not met.
    Format,
    Ungraded,
    /// Graded in the baseline and not any more.
    Lost,
    /// Not graded in the baseline, so there is no score to compare with.
    Gained,
    /// Both grades exist but came from different methods, such as a rule and a
    /// person, so the comparison leaves the pair out. The two scores say
    /// nothing about the answers.
    Regraded,
    /// No change in a group score.
    Same,
}

/// Why there is no score, or what is unusual about it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Note {
    /// No complete answer arrived.
    Unanswered(Status),
    /// A person has to say how good the answer is.
    ToJudge,
    Ungraded,
    FormatOnly,
    /// It gives no clear final answer, so its content could not be checked.
    Unclear,
    NewlyUngraded,
    NewlyGraded,
    MethodChanged,
}

/// Which answers the list shows.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Filter {
    /// The recorded score or grading method differs from the baseline.
    Changed,
    Below,
    Ungraded,
    /// A person has to say how good the answer is.
    Waiting,
    All,
}

/// One answer of the latest snapshot, with its counterpart in the baseline
/// when both snapshots asked the same question.
pub struct Row {
    /// Position in `Run::rows` of both records.
    pub index: usize,
    pub track: Track,
    pub id: String,
    pub attempt: u8,
    pub category: String,
    pub skill: String,
    /// What names the question in a list.
    pub title: String,
    pub sign: Sign,
    pub before: Option<f64>,
    pub after: Option<f64>,
    pub changed: bool,
    pub below: bool,
    pub ungraded: bool,
    /// The answer is complete, and a person has to say how good it is.
    pub waiting: bool,
    pub note: Option<Note>,
}

impl Row {
    pub fn matches(&self, filter: Filter) -> bool {
        match filter {
            Filter::Changed => self.changed,
            Filter::Below => self.below,
            Filter::Ungraded => self.ungraded,
            Filter::Waiting => self.waiting,
            Filter::All => true,
        }
    }

    /// Whether the names of the question together hold every word, as in the
    /// other searches. Names are read as they are shown and as the benchmark
    /// spells them, such as "two hop" and "two-hop".
    pub fn named(&self, query: &str) -> bool {
        let both = format!("{}/{}", self.category, self.skill);
        let names = [&self.id, &self.category, &self.skill, &both, &self.title];
        let holds = |word: &str| {
            let has = |name: &&String| {
                search::contains(name, word) || search::contains(&readable(name), word)
            };
            names.iter().any(has)
        };
        query.split_whitespace().all(holds)
    }
}

pub struct View {
    /// Identifiers of the baseline, when comparing, and of the snapshot.
    pub key: (Option<String>, String),
    pub repeats: u8,
    pub rows: Vec<Row>,
}

impl View {
    pub fn pair(&self) -> bool {
        self.key.0.is_some()
    }

    /// The rows of the answer list. Fresh questions differ between runs, so
    /// a comparison lists only the Replay pairs.
    pub fn listed(&self, filter: Filter, query: &str) -> Vec<&Row> {
        self.scope()
            .filter(|row| row.matches(filter) && row.named(query))
            .collect()
    }

    pub fn count(&self, filter: Filter) -> usize {
        self.scope().filter(|row| row.matches(filter)).count()
    }

    fn scope(&self) -> impl Iterator<Item = &Row> {
        let pair = self.pair();
        self.rows
            .iter()
            .filter(move |row| !pair || row.track == Track::Replay)
    }

    /// The answers that a person has to judge.
    pub fn waiting(&self) -> impl Iterator<Item = &Row> {
        self.scope().filter(|row| row.waiting)
    }

    /// The most useful list to open first.
    pub fn opening(&self) -> Filter {
        let order: &[Filter] = if self.pair() {
            &[Filter::Changed, Filter::Below, Filter::Ungraded]
        } else {
            &[Filter::Below, Filter::Ungraded]
        };
        order
            .iter()
            .copied()
            .find(|filter| self.count(*filter) > 0)
            .unwrap_or(Filter::All)
    }

    /// Categories in the order the benchmark asks them.
    pub fn categories(&self) -> Vec<&str> {
        let mut found: Vec<&str> = Vec::new();
        for row in &self.rows {
            if !found.contains(&row.category.as_str()) {
                found.push(&row.category);
            }
        }
        found
    }

    /// By the newest grade of each answer.
    pub fn new(baseline: Option<&Record>, latest: &Record) -> Self {
        Self::graded(baseline, latest, None)
    }

    /// By the grades of one method, which leaves out the answers without one
    /// in either snapshot.
    pub fn graded(baseline: Option<&Record>, latest: &Record, method: Option<Method>) -> Self {
        let own = latest.run().plan.settings.pack.is_some();
        let mut previous = baseline.map(|record| record.run().rows());
        let mut rows = Vec::new();
        for (index, (task, new)) in latest.run().rows().enumerate() {
            let old = previous.as_mut().and_then(Iterator::next);
            let old = old.filter(|_| task.track == Track::Replay);
            let earlier = old.and_then(|(task, old)| old.effective(task, method));
            let grade = new.effective(task, method);
            if grade.is_none() && earlier.is_none() {
                continue;
            }
            let after = grade.as_ref().and_then(|g| g.fraction());
            let below = grade.as_ref().and_then(|g| g.passed()) == Some(false);
            // One kind of grade can be missing where another one stands.
            let waiting = waits(task, new);
            let missed = new.missed(task, method);
            let format = missed.as_ref().is_some_and(Diagnostic::format_only);
            let unclear = missed.as_ref().is_some_and(Diagnostic::unclear);
            let plain = match after {
                None => Sign::Ungraded,
                Some(_) if format => Sign::Format,
                Some(_) if below => Sign::Below,
                Some(_) => Sign::Full,
            };
            let mut row = Row {
                index,
                track: task.track,
                id: task.id.clone(),
                attempt: new.attempt,
                category: task.category.clone(),
                skill: task.skill.clone(),
                title: question_title(task, own),
                sign: plain,
                before: None,
                after,
                changed: false,
                below,
                ungraded: after.is_none(),
                waiting,
                note: match after {
                    None if new.response.status != Status::Complete => {
                        Some(Note::Unanswered(new.response.status))
                    }
                    None if waiting => Some(Note::ToJudge),
                    None => Some(Note::Ungraded),
                    Some(_) if format => Some(Note::FormatOnly),
                    Some(_) => unclear.then_some(Note::Unclear),
                },
            };
            // An earlier answer without a grade of this method has no score to
            // compare with, just as one whose grade is missing.
            if old.is_some() {
                row.before = earlier.as_ref().and_then(|g| g.fraction());
                let another = grade
                    .zip(earlier)
                    .is_some_and(|(g, earlier)| g.method != earlier.method);
                let direction = row.before.zip(after).map(|(x, y)| moved(x, y));
                row.changed =
                    another || direction.map_or(row.before != after, |direction| direction.is_ne());
                row.sign = match (row.before, after, direction) {
                    (_, _, Some(_)) if another => Sign::Regraded,
                    (_, _, Some(Ordering::Less)) => Sign::Lower,
                    (_, _, Some(Ordering::Greater)) => Sign::Higher,
                    // One that a person has to judge again lost nothing.
                    (Some(_), None, _) if !waiting => Sign::Lost,
                    (None, Some(_), _) => Sign::Gained,
                    _ => plain,
                };
                match row.sign {
                    Sign::Lost => row.note = Some(Note::NewlyUngraded),
                    Sign::Gained => row.note = Some(Note::NewlyGraded),
                    _ if another && !waiting => row.note = Some(Note::MethodChanged),
                    _ => {}
                }
            }
            rows.push(row);
        }
        Self {
            key: (
                baseline.map(|record| record.id().to_owned()),
                latest.id().to_owned(),
            ),
            repeats: latest.run().plan.repeats,
            rows,
        }
    }
}

/// How many of these answers carry each sign, what changed first.
pub fn tally(rows: &[&Row]) -> Vec<(Sign, usize)> {
    [
        Sign::Lower,
        Sign::Higher,
        Sign::Lost,
        Sign::Gained,
        Sign::Regraded,
        Sign::Full,
        Sign::Below,
        Sign::Format,
        Sign::Ungraded,
    ]
    .map(|sign| (sign, rows.iter().filter(|row| row.sign == sign).count()))
    .into_iter()
    .filter(|(_, count)| *count > 0)
    .collect()
}

/// A built-in question is known by its kind, because its text is generated.
/// One that a person wrote is known by its first words.
pub fn question_title(task: &Task, own: bool) -> String {
    match first_line(&task.prompt) {
        line if own && !line.is_empty() => line.chars().take(200).collect(),
        _ => readable(&task.skill),
    }
}

/// How the paired questions moved. Counts questions, not attempts.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Moves {
    /// Both snapshots hold the same answers, so only their grades moved.
    pub regraded_copy: bool,
    /// The snapshots also have Fresh questions, which nothing here counts.
    pub fresh: bool,
    /// Answers that a person has to judge first.
    pub waiting: usize,
    pub lower: usize,
    pub higher: usize,
    pub same: usize,
    pub matched: usize,
    /// Attempts that had a grade and no longer do.
    pub lost: usize,
    /// Attempts with two grades that came from different methods, such as a
    /// human review of one of them.
    pub regraded: usize,
    /// Those of `lower` that lost points only for the format.
    pub format: usize,
    /// Answers with the right content, whatever their format, where that is
    /// not the same as the strict score.
    pub content: Option<Content>,
}

impl Moves {
    pub fn count(cmp: &Comparison, view: &View) -> Self {
        let count = |direction: Ordering| {
            let went = |p: &&Pair| p.before.zip(p.after).map(|(x, y)| moved(x, y));
            let same = |p: &&Pair| went(p) == Some(direction);
            cmp.paired.iter().filter(same).count()
        };
        let judged = |row: &&Row| row.waiting && row.before.is_some();
        let whole = |d: &&Delta| d.category.is_none() && d.track == Track::Replay;
        let content = cmp.groups.iter().find(whole).and_then(|d| d.content);
        let lost: usize = cmp.paired.iter().map(|p| p.lost_attempts.len()).sum();
        Self {
            regraded_copy: cmp.regraded_copy,
            fresh: cmp.groups.iter().any(|d| d.track == Track::Fresh),
            waiting: view.waiting().count(),
            lower: count(Ordering::Less),
            higher: count(Ordering::Greater),
            same: count(Ordering::Equal),
            matched: cmp.paired.iter().filter(|p| p.matched_attempts > 0).count(),
            lost: lost.saturating_sub(view.rows.iter().filter(judged).count()),
            regraded: view
                .rows
                .iter()
                .filter(|row| row.sign == Sign::Regraded)
                .count(),
            format: cmp.paired.iter().filter(|p| p.format_only).count(),
            content: content.filter(|c| c.differs && !cmp.regraded_copy),
        }
    }
}

/// How far a paired result can be trusted. An observed difference and an
/// exact test are kept apart.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Certainty {
    /// The model answered only once, so a test would be about the graders.
    SameAnswers,
    /// The test needs a single attempt per question.
    SeveralAttempts,
    /// No question was graded the same way in both runs.
    NoPairs,
    /// No answer moved between full credit and less.
    NoMoves,
    Tested {
        /// Answers that lost full credit, and that gained it.
        lost: usize,
        gained: usize,
        /// Those of `lost` with the right content in the wrong format.
        format: usize,
        /// How often chance alone splits them at least this unevenly.
        p: f64,
        /// At or below 5%, also after the other groups count.
        clear: bool,
    },
}

impl Certainty {
    /// How sure the difference of one group is.
    pub fn of(cmp: &Comparison, d: &Delta) -> Self {
        let (lost, gained) = (d.newly_failed.unwrap_or(0), d.newly_solved.unwrap_or(0));
        match d.exact_p {
            None if cmp.regraded_copy => Self::SameAnswers,
            None if d.several_attempts() => Self::SeveralAttempts,
            None => Self::NoPairs,
            Some(_) if lost + gained == 0 => Self::NoMoves,
            Some(p) => Self::Tested {
                lost,
                gained,
                format: d.failed_by_format.unwrap_or(0),
                p,
                clear: d.adjusted_p.unwrap_or(p) <= 0.05,
            },
        }
    }

    /// Whether the exact test found a drop. Nothing else is an alarm: the
    /// score, its interval and single questions move by chance too.
    pub fn alarm(self) -> bool {
        matches!(self, Self::Tested { lost, gained, clear: true, .. } if lost > gained)
    }
}

/// The fewest questions with which the exact test can find anything.
pub const TESTABLE: usize = 6;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::simulated;
    use modelshot_core::{
        analysis,
        bench::{Example, Family, Manifest, Pack, Plan, Settings},
        study::{Mark, Model, Provider, Response, Review, Verdict},
    };

    /// A run of two questions that a person wrote, with their own IDs.
    fn asked(fixed: bool) -> Record {
        let family = |name: &str| Family {
            category: "own".into(),
            skill: "words".into(),
            difficulty: 1,
            rubric: Rubric::Exact,
            variants: (1..=if fixed { 1 } else { 3 })
                .map(|n| Example {
                    prompt: format!("{name} {n}?"),
                    reference: "yes".into(),
                    rationale: "Made up.".into(),
                })
                .collect(),
        };
        let mut pack = Pack {
            name: "Own".into(),
            version: "1".into(),
            families: ["One", "Two"].map(family).into(),
            manifest: Some(Manifest {
                schema: 1,
                fixed,
                author: "Ana".into(),
                source: "Own work".into(),
                license: "CC0-1.0".into(),
                selection: "All".into(),
                ids: vec!["2".into(), "question-9".into()],
                ..Manifest::default()
            }),
        };
        pack.seal().unwrap();
        let settings = Settings {
            pack: Some(pack),
            ..Settings::default()
        };
        let plan = Plan::new(settings, 1, 1).unwrap();
        let answers = plan.tasks.iter();
        let answers = answers.map(|t| Observation::new(t, 1, Response::answer("yes".into()), None));
        let answers = answers.collect::<Result<_, _>>().unwrap();
        let model = Model::new(Provider::Manual, "m".into());
        Record::new(model, plan, None, answers).unwrap()
    }

    #[test]
    fn a_question_answers_to_the_names_of_its_benchmark_too() {
        let ids = |run: &Run, typed: &str| -> Vec<String> {
            questions(run, typed).iter().map(|t| t.id.clone()).collect()
        };
        let fixed = asked(true);
        for (typed, id) in [
            ("replay-001", Some("replay-001")),
            ("question-9", Some("replay-002")),
            ("1", Some("replay-001")),
            // An ID goes before a number.
            ("2", Some("replay-001")),
            ("0", None),
            ("3", None),
            ("question-1", None),
        ] {
            assert_eq!(ids(fixed.run(), typed), Vec::from_iter(id), "{typed}");
        }
        // One version that is repeated and one that changes.
        let rotating = asked(false);
        for (typed, all) in [
            ("question-9", &["replay-002", "fresh-002"][..]),
            ("fresh-002", &["fresh-002"]),
            ("3", &[]),
        ] {
            assert_eq!(ids(rotating.run(), typed), all, "{typed}");
        }
        // Numbered as modelshot benchmark show quick lists them.
        let built_in = simulated(42).unwrap().1;
        assert_eq!(ids(built_in.run(), "7"), ["fresh-001"]);
        assert!(ids(built_in.run(), "13").is_empty());
    }

    #[test]
    fn a_grade_of_another_kind_makes_no_answer_better_or_worse() {
        let first = simulated(17).unwrap().0;
        let review = Review {
            reviewer: "Ana".into(),
            recorded_ms: 1,
            verdict: Verdict {
                marks: vec![Mark {
                    pass: false,
                    evidence: "Not what was asked.".into(),
                }],
            },
            judge: None,
        };
        let reviewed = first.review("replay-001", 1, review).unwrap();
        for (a, b) in [(&first, &reviewed), (&reviewed, &first)] {
            let view = View::new(Some(a), b);
            let rows: Vec<_> = view.rows.iter().collect();
            let row = rows.iter().find(|row| row.id == "replay-001").unwrap();
            assert_eq!(row.sign, Sign::Regraded);
            assert_eq!(row.note, Some(Note::MethodChanged));
            assert!(row.changed && row.before != row.after);
            let signs = tally(&rows);
            assert_eq!(signs[0], (Sign::Regraded, 1), "{signs:?}");
            assert!(!signs.iter().any(|(sign, _)| *sign == Sign::Lower));
            let cmp = analysis::compare(a, b, None, 0.05).unwrap();
            let moves = Moves::count(&cmp, &view);
            assert_eq!((moves.lower, moves.higher, moves.regraded), (0, 0, 1));
        }
    }
}
