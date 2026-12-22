//! What both clients show about each answer: whether it changed, whether it
//! got full credit and who still has to look at it. Derived once when a
//! snapshot or a pair is opened.
//!
//! This only reads grades the engine already recorded. It computes no score.
use crate::names::{first_line, readable};
use modelshot_core::{
    analysis::{Comparison, Delta},
    bench::{Rubric, Task, Track},
    study::{Record, Status},
};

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
    /// Both grades exist but came from different methods, so the comparison
    /// leaves the pair out.
    pub regraded: bool,
    pub note: Option<Note>,
}

impl Row {
    pub fn matches(&self, filter: Filter) -> bool {
        match filter {
            Filter::Changed => self.changed,
            Filter::Below => self.below,
            Filter::Ungraded => self.ungraded,
            Filter::All => true,
        }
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
        // Names are searched as they are shown and as the benchmark spells
        // them, such as "two hop" and "two-hop".
        let query = query.trim().to_lowercase();
        self.scope()
            .filter(|row| row.matches(filter))
            .filter(|row| {
                query.is_empty()
                    || [&row.id, &row.category, &row.skill, &row.title]
                        .iter()
                        .any(|name| {
                            name.to_lowercase().contains(&query)
                                || readable(name).to_lowercase().contains(&query)
                        })
            })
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

    pub fn new(baseline: Option<&Record>, latest: &Record) -> Self {
        let own = latest.run().plan.settings.pack.is_some();
        let mut previous = baseline.map(|record| record.run().rows());
        let mut rows = Vec::new();
        for (index, (task, new)) in latest.run().rows().enumerate() {
            let old = previous.as_mut().and_then(Iterator::next);
            let Some(grade) = new.effective(task, None) else {
                continue;
            };
            let after = grade.fraction();
            let below = grade.passed() == Some(false);
            let waiting = after.is_none()
                && new.response.status == Status::Complete
                && matches!(task.rubric, Rubric::Written { .. });
            let format = new.format_only(task, None);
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
                regraded: false,
                note: match after {
                    None if new.response.status != Status::Complete => {
                        Some(Note::Unanswered(new.response.status))
                    }
                    None if waiting => Some(Note::ToJudge),
                    None => Some(Note::Ungraded),
                    Some(_) => format.then_some(Note::FormatOnly),
                },
            };
            if task.track == Track::Replay
                && let Some((old_task, old)) = old
                && let Some(before) = old.effective(old_task, None)
            {
                row.before = before.fraction();
                let another = before.method != grade.method;
                row.regraded = another && row.before.is_some() && after.is_some();
                row.changed = another || row.before != after;
                row.sign = match (row.before, after) {
                    (Some(x), Some(y)) if y < x => Sign::Lower,
                    (Some(x), Some(y)) if y > x => Sign::Higher,
                    (Some(_), None) => Sign::Lost,
                    (None, Some(_)) => Sign::Gained,
                    _ => plain,
                };
                if row.before.is_some() && after.is_none() {
                    row.note = Some(Note::NewlyUngraded);
                } else if row.before.is_none() && after.is_some() {
                    row.note = Some(Note::NewlyGraded);
                } else if another {
                    row.note = Some(Note::MethodChanged);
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
    pub lower: usize,
    pub higher: usize,
    pub same: usize,
    pub matched: usize,
    /// Attempts that had a grade and no longer do.
    pub lost: usize,
    /// Attempts with two grades that came from different methods, such as a
    /// human review of one of them.
    pub regraded: usize,
}

impl Moves {
    pub fn count(cmp: &Comparison, view: &View) -> Self {
        let count = |test: fn(f64, f64) -> bool| {
            cmp.paired
                .iter()
                .filter(|p| matches!((p.before, p.after), (Some(x), Some(y)) if test(x, y)))
                .count()
        };
        Self {
            lower: count(|x, y| y < x),
            higher: count(|x, y| y > x),
            same: count(|x, y| x == y),
            matched: cmp.paired.iter().filter(|p| p.matched_attempts > 0).count(),
            lost: cmp.paired.iter().map(|p| p.lost_attempts.len()).sum(),
            regraded: view.rows.iter().filter(|row| row.regraded).count(),
        }
    }
}

/// How far a paired result can be trusted. An observed difference and an
/// exact test are kept apart.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Certainty {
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
        /// How often chance alone splits them at least this unevenly.
        p: f64,
        /// Unlikely if nothing changed, also after the other groups count.
        clear: bool,
    },
}

impl Certainty {
    pub fn of(d: &Delta, repeats: u8) -> Self {
        let (lost, gained) = (d.newly_failed.unwrap_or(0), d.newly_solved.unwrap_or(0));
        match d.exact_p {
            None if repeats > 1 => Self::SeveralAttempts,
            None => Self::NoPairs,
            Some(_) if lost + gained == 0 => Self::NoMoves,
            Some(p) => Self::Tested {
                lost,
                gained,
                p,
                clear: d.adjusted_p.unwrap_or(p) <= 0.05,
            },
        }
    }
}
