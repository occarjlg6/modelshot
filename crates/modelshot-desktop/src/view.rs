//! What the result screens show about each answer, derived once when a
//! snapshot or a pair is opened instead of on every frame.
//!
//! This only reads grades the engine already recorded. It computes no score.
use crate::{style::readable, widgets::Sign, writer::first_line};
use modelshot_core::{
    bench::{Rubric, Task, Track},
    study::{Record, Status},
};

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
    /// Why there is no score, or what is unusual about it.
    pub note: Option<String>,
}

impl Row {
    fn matches(&self, filter: Filter) -> bool {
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
                        Some(outcome(new.response.status).0.to_string())
                    }
                    None if waiting => Some("To judge".into()),
                    None => Some("Ungraded".into()),
                    Some(_) => format.then(|| "Format-only".into()),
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
                    (Some(_), None) if !waiting => Sign::Lost,
                    (None, Some(_)) => Sign::Gained,
                    _ => plain,
                };
                if row.before.is_some() && after.is_none() && !waiting {
                    row.note = Some("Newly ungraded".into());
                } else if row.before.is_none() && after.is_some() {
                    row.note = Some("Newly graded".into());
                } else if another && !waiting {
                    row.note = Some("Grading method changed".into());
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

/// Why there is no answer to grade: a few words for the list, and a sentence
/// for the evidence. The recorded status stands beside the sentence.
pub fn outcome(status: Status) -> (&'static str, &'static str) {
    match status {
        Status::Complete => ("Complete", "The answer arrived in full."),
        Status::Missing => ("Missing", "No answer was recorded."),
        Status::Timeout => ("Timeout", "The model did not answer in time."),
        Status::RateLimited => (
            "Rate limited",
            "The provider turned the request away because of its rate limit.",
        ),
        Status::TransportError => (
            "Transport error",
            "The request failed before an answer arrived.",
        ),
        Status::ProviderError => ("Provider error", "The provider returned an error."),
        Status::Refused => ("Refused", "The provider reported a refusal."),
        Status::Truncated => ("Truncated", "The answer was cut off at the output limit."),
        Status::BudgetSkipped => (
            "Over the limit",
            "Not sent, because the run reached its request or spending limit, or an earlier charge was not reported.",
        ),
        Status::Cancelled => ("Cancelled", "The run was stopped before this question."),
        Status::Interrupted => (
            "Interrupted",
            "The run stopped before this answer was saved. The request may have been billed.",
        ),
        Status::NotSent => (
            "Not sent",
            "Not sent, because the run was given up after the failures before it.",
        ),
        Status::CredentialBlocked => (
            "Discarded",
            "The reply repeated a credential, so it was discarded.",
        ),
        Status::UnknownFinish => (
            "Unconfirmed",
            "The provider did not confirm that the answer is complete.",
        ),
        Status::InvalidResponse => (
            "Invalid response",
            "The provider's reply could not be read as an answer.",
        ),
    }
}
