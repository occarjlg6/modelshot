//! Response-level descriptive metrics and challenge-level inference.
//! Individual assertions never contribute independent statistical samples.

mod calibration;
mod clues;
mod compare;
mod stats;
use crate::{
    bench::{Task, Track},
    study::{Method, Observation, Provider, Record, Response, Status},
};
pub use calibration::{Calibration, CalibrationError, Item as CalibrationItem, Level, Profile};
pub use clues::{OtherModel, Reasoning, Shift};
pub use compare::{Comparison, Content, Delta, Pair, Regraders, compare, regraded_copy};
use serde::{Deserialize, Serialize};
pub use stats::power;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Interval {
    pub low: f64,
    pub high: f64,
}

#[derive(Default, Debug, Clone, Serialize)]
pub struct Meter {
    pub known: usize,
    pub total: u128,
}
impl Meter {
    fn add(&mut self, n: Option<u64>) {
        if let Some(n) = n {
            self.known += 1;
            self.total += u128::from(n);
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, PartialOrd, Ord, PartialEq, Eq)]
pub struct Identity {
    pub returned: Option<String>,
    pub version: Option<String>,
    pub fingerprint: Option<String>,
    pub host: Option<String>,
    pub local_digest: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantization: Option<String>,
}

impl Identity {
    /// What the server said with this answer, if it said anything.
    fn of(r: &Response) -> Option<Self> {
        let said = Self {
            returned: r.returned_model.clone(),
            version: r.model_version.clone(),
            fingerprint: r.system_fingerprint.clone(),
            host: r.serving_provider.clone(),
            local_digest: r.local_digest.clone(),
            quantization: r.quantization.clone(),
        };
        (r.status == Status::Complete && said != Self::default()).then_some(said)
    }
}

fn identities<'a>(responses: impl Iterator<Item = &'a Response>) -> BTreeSet<Identity> {
    responses.filter_map(Identity::of).collect()
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Operations {
    pub responses: usize,
    pub status: BTreeMap<Status, usize>,
    pub retries: usize,
    pub identities: BTreeSet<Identity>,
    pub input: Meter,
    pub output: Meter,
    pub reasoning: Meter,
    pub known_usd: Option<crate::study::Usd>,
    pub charges: usize,
    pub unreported: usize,
    pub linked_billing: bool,
    pub latency_ms: Meter,
    pub median_ms: Option<u64>,
    pub p95_ms: Option<u64>,
    pub output_tokens_per_second: Option<f64>,
}

fn operations(record: &Record) -> Operations {
    response_metrics(record.run().observations.iter().map(|o| &o.response))
}

fn response_metrics<'a>(responses: impl Iterator<Item = &'a Response>) -> Operations {
    let mut op = Operations::default();
    let mut latency = Vec::new();
    let (mut output, mut duration) = (0u128, 0u128);
    for r in responses {
        op.responses += 1;
        *op.status.entry(r.status).or_default() += 1;
        op.retries += r.prior_failures.len();
        op.identities.extend(Identity::of(r));
        op.input.add(r.usage.input);
        op.output.add(r.usage.output);
        op.reasoning.add(r.usage.reasoning);
        op.unreported += r.prior_failures.len();
        if let Some(charge) = r.usage.charge {
            op.charges += 1;
            op.known_usd = op.known_usd.unwrap_or_default().checked_add(charge.usd);
            op.linked_billing |= charge.upstream_byok == Some(true);
        } else if !matches!(
            r.status,
            Status::BudgetSkipped | Status::Missing | Status::Cancelled | Status::NotSent
        ) {
            op.unreported += 1;
        }
        op.latency_ms.add(r.latency_ms);
        if let Some(ms) = r.latency_ms {
            latency.push(ms);
            if let Some(tokens) = r.usage.output {
                duration += u128::from(ms);
                output += u128::from(tokens);
            }
        }
    }
    latency.sort_unstable();
    if !latency.is_empty() {
        op.median_ms = Some(latency[(latency.len() - 1) / 2]);
        op.p95_ms = Some(latency[(95 * latency.len()).div_ceil(100) - 1]);
    }
    if duration > 0 {
        op.output_tokens_per_second = Some(output as f64 * 1000. / duration as f64);
    }
    op
}

#[derive(Debug, Clone, Serialize)]
pub struct Summary {
    pub groups: Vec<Aggregate>,
    pub operations: Operations,
    pub judging: Vec<JudgeUsage>,
}

#[derive(Debug, Clone, Serialize)]
pub struct JudgeUsage {
    pub provider: Provider,
    pub operations: Operations,
    pub failed_verdicts: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct Aggregate {
    pub track: Track,
    pub category: Option<String>,
    pub skill: Option<String>,
    pub tasks: usize,
    pub scored_tasks: usize,
    pub responses: usize,
    pub scored_responses: usize,
    pub format_only: usize,
    pub unclear: usize,
    pub mean: Option<f64>,
    pub pass_rate: Option<f64>,
    pub repeat_variation: Option<f64>,
    pub saturation: Option<&'static str>,
}

/// Counts attempts, including unavailable and ungraded ones. The score
/// itself is still weighted by challenge, not by attempt.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Coverage {
    pub graded: usize,
    pub total: usize,
    /// Answers with the right content that lost points for their format.
    pub format_only: usize,
    /// Answers without points that give no clear final answer to check.
    pub unclear: usize,
}

impl Coverage {
    fn of(task: &Task, answers: &[Observation], method: Option<Method>) -> Self {
        let graded = |o: &&Observation| {
            let grade = o.effective(task, method);
            grade.is_some_and(|grade| grade.fraction().is_some())
        };
        let mut found = Self {
            graded: answers.iter().filter(graded).count(),
            total: answers.len(),
            ..Self::default()
        };
        for missed in answers.iter().filter_map(|o| o.missed(task, method)) {
            found.format_only += usize::from(missed.format_only());
            found.unclear += usize::from(missed.unclear());
        }
        found
    }

    pub fn include(&mut self, other: Self) {
        self.graded += other.graded;
        self.total += other.total;
        self.format_only += other.format_only;
        self.unclear += other.unclear;
    }

    pub fn partial(self) -> bool {
        self.graded < self.total
    }
    /// What a second look found in the answers that lost points.
    pub fn missed(self) -> Vec<String> {
        let format = match self.format_only {
            0 => None,
            1 => Some("1 format-only miss".into()),
            n => Some(format!("{n} format-only misses")),
        };
        let unclear = (self.unclear > 0).then(|| format!("{} unclear", self.unclear));
        format.into_iter().chain(unclear).collect()
    }
    pub fn label(self) -> String {
        if self.total == 0 {
            return "N/A".into();
        }
        let marker = if self.partial() { "PARTIAL " } else { "" };
        let mut parts = vec![format!("{marker}{}/{} graded", self.graded, self.total)];
        parts.extend(self.missed());
        parts.join(", ")
    }
}

impl Aggregate {
    pub fn coverage(&self) -> Coverage {
        Coverage {
            graded: self.scored_responses,
            total: self.responses,
            format_only: self.format_only,
            unclear: self.unclear,
        }
    }
}

impl Summary {
    pub fn coverage(&self) -> Coverage {
        self.groups
            .iter()
            .filter(|g| g.category.is_none())
            .fold(Coverage::default(), |mut c, g| {
                c.include(g.coverage());
                c
            })
    }

    pub fn track(&self, track: Track) -> Option<&Aggregate> {
        self.groups
            .iter()
            .find(|g| g.category.is_none() && g.track == track)
    }
}

pub(super) fn mean(sum: f64, n: usize) -> Option<f64> {
    (n > 0).then_some(sum / n as f64)
}

// Both the regular summary and the difficulty profile weight each task
// equally. Missing attempts affect coverage, never the number of failures.
fn task_scores(
    task: &Task,
    attempts: &[Observation],
    method: Option<Method>,
) -> (usize, Option<f64>, Option<f64>) {
    let mut sum = 0.0;
    let mut passed = 0;
    let mut count = 0;
    for g in attempts.iter().filter_map(|o| o.effective(task, method)) {
        if let Some(score) = g.fraction() {
            sum += score;
            passed += usize::from(g.passed() == Some(true));
            count += 1;
        }
    }
    (count, mean(sum, count), mean(passed as f64, count))
}

pub fn summarize(record: &Record, method: Option<Method>) -> Summary {
    let run = record.run();
    let mut groups = BTreeMap::new();
    let mut ranges = BTreeMap::<_, (f64, usize)>::new();
    let repeats = usize::from(run.plan.repeats);
    for (task, attempts) in run.plan.tasks.iter().zip(run.observations.chunks(repeats)) {
        let (count, score, pass_rate) = task_scores(task, attempts, method);
        let coverage = Coverage::of(task, attempts, method);
        let cat = Some(task.category.clone());
        if count >= 2 {
            let (lo, hi) = attempts
                .iter()
                .filter_map(|o| o.effective(task, method)?.fraction())
                .fold((1.0_f64, 0.0_f64), |(lo, hi), v| (lo.min(v), hi.max(v)));
            let entry = ranges
                .entry((task.track, cat.clone(), Some(task.skill.clone())))
                .or_default();
            entry.0 += hi - lo;
            entry.1 += 1;
        }
        for key in [
            (task.track, None, None),
            (task.track, cat.clone(), None),
            (task.track, cat, Some(task.skill.clone())),
        ] {
            let entry =
                groups
                    .entry(key)
                    .or_insert((0usize, 0usize, 0.0, 0.0, Coverage::default()));
            entry.0 += 1;
            entry.4.include(coverage);
            if let (Some(score), Some(rate)) = (score, pass_rate) {
                entry.1 += 1;
                entry.2 += score;
                entry.3 += rate;
            }
        }
    }
    let groups = groups
        .into_iter()
        .map(
            |((track, category, skill), (tasks, scored_tasks, score, pass, coverage))| {
                let repeat_variation = ranges
                    .get(&(track, category.clone(), skill.clone()))
                    .map(|(sum, n)| sum / *n as f64);
                let saturation =
                    if skill.is_some() && !run.simulated && tasks >= 12 && !coverage.partial() {
                        if score == 0.0 {
                            Some("Possible floor · all zero")
                        } else if score == tasks as f64 {
                            Some("Possible ceiling · all perfect")
                        } else {
                            None
                        }
                    } else {
                        None
                    };
                Aggregate {
                    repeat_variation,
                    saturation,
                    track,
                    category,
                    skill,
                    tasks,
                    scored_tasks,
                    scored_responses: coverage.graded,
                    format_only: coverage.format_only,
                    unclear: coverage.unclear,
                    responses: coverage.total,
                    mean: mean(score, scored_tasks),
                    pass_rate: mean(pass, scored_tasks),
                }
            },
        )
        .collect();
    // Reviews persist across derived snapshots. Keep their history separate
    // from candidate generation and never sum these totals across files.
    let mut judges = BTreeMap::<Provider, (Vec<&Response>, usize)>::new();
    for obs in &run.observations {
        for judge in obs.reviews.iter().filter_map(|r| r.judge.as_ref()) {
            judges
                .entry(judge.model.provider)
                .or_default()
                .0
                .push(&judge.response);
        }
        for event in &obs.failed_judgments {
            let (attempts, failures) = judges.entry(event.judge.model.provider).or_default();
            attempts.push(&event.judge.response);
            *failures += 1;
        }
    }
    let judging = judges
        .into_iter()
        .map(|(provider, (requests, failed_verdicts))| JudgeUsage {
            provider,
            operations: response_metrics(requests.into_iter()),
            failed_verdicts,
        })
        .collect();
    Summary {
        groups,
        operations: operations(record),
        judging,
    }
}

/// The share of right answers above which a weaker model can score the same.
/// In a trial, two models both had 99%, one nine times as expensive as the other.
const EASY: f64 = 0.85;

/// Whether the questions are too easy for the model. This counts the content
/// and not the form: a model that explains every answer loses points and still
/// knows them all. Few answers say nothing about it, and simulated ones never.
pub fn too_easy(record: &Record, method: Option<Method>) -> bool {
    let run = record.run();
    let (mut graded, mut right) = (0, 0);
    for (task, answer) in run.rows() {
        let grade = answer.effective(task, method);
        if let Some(score) = grade.and_then(|grade| grade.fraction()) {
            graded += 1;
            right += usize::from(score == 1. || answer.format_only(task, method));
        }
    }
    !run.simulated && graded >= stats::MIN_TASKS && right as f64 > EASY * graded as f64
}

/// Numbers that describe comparable runs. None of them is an alarm: with ten
/// runs, a step of five points is usual also when nothing changed.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Trend {
    pub slope_per_run: f64,
    pub largest_step: f64,
    pub step_to_index: usize,
    pub max_drawdown: f64,
}

pub fn trend(values: &[f64]) -> Option<Trend> {
    if values.len() < 3 || !values.iter().all(|v| (0.0..=1.0).contains(v)) {
        return None;
    }
    let center = (values.len() - 1) as f64 / 2.0;
    let (mut xy, mut xx, mut step, mut index) = (0.0, 0.0, 0.0_f64, 1);
    let (mut peak, mut max_drawdown) = (values[0], 0.0_f64);
    for (i, &y) in values.iter().enumerate() {
        peak = peak.max(y);
        max_drawdown = max_drawdown.max(peak - y);
        let x = i as f64 - center;
        // Subtract a constant to cancel floating-point noise for a flat series.
        xy += x * (y - values[0]);
        xx += x * x;
        if i > 0 && (y - values[i - 1]).abs() > step.abs() {
            step = y - values[i - 1];
            index = i;
        }
    }
    Some(Trend {
        slope_per_run: xy / xx,
        largest_step: step,
        step_to_index: index,
        max_drawdown,
    })
}
