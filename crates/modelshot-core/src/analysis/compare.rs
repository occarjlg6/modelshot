use super::{Interval, mean, operations, stats};
use crate::bench::Track;
use crate::study::{Method, Observation, Record};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, thiserror::Error)]
#[error("incompatible runs: {0}")]
pub struct Incompatible(pub &'static str);

#[derive(Clone, Debug, Serialize)]
pub struct Comparison {
    pub paired: Vec<Pair>,
    pub groups: Vec<Delta>,
    pub configuration_changes: Vec<String>,
    pub warnings: Vec<String>,
    pub old_gap: Option<f64>,
    pub new_gap: Option<f64>,
    pub threshold: f64,
}

#[derive(Clone, Debug, Serialize)]
pub struct Pair {
    pub id: String,
    pub before: Option<f64>,
    pub after: Option<f64>,
    pub matched_attempts: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct Delta {
    pub track: Track,
    pub category: Option<String>,
    pub before: Option<f64>,
    pub after: Option<f64>,
    pub effect: Option<f64>,
    pub interval: Option<Interval>,
    pub tasks: usize,
    pub usable: usize,
    pub newly_solved: Option<usize>,
    pub newly_failed: Option<usize>,
    /// Tests full-credit transitions, not differences in partial points.
    pub exact_p: Option<f64>,
    pub adjusted_p: Option<f64>,
    pub material: Option<bool>,
}

#[derive(Default)]
struct Paired {
    n: usize,
    old: Vec<f64>,
    new: Vec<f64>,
    solved: usize,
    failed: usize,
}

fn paired_result(category: Option<String>, pairs: Paired, single: bool, threshold: f64) -> Delta {
    let usable = pairs.new.len();
    let before = mean(pairs.old.iter().sum(), usable);
    let after = mean(pairs.new.iter().sum(), usable);
    let diffs = pairs
        .old
        .iter()
        .zip(pairs.new)
        .map(|(a, b)| b - a)
        .collect::<Vec<_>>();
    let effect = mean(diffs.iter().sum(), usable);
    let binary = single && usable > 0;
    Delta {
        track: Track::Replay,
        category,
        before,
        after,
        effect,
        interval: stats::task_mean(&diffs),
        tasks: pairs.n,
        usable,
        newly_solved: binary.then_some(pairs.solved),
        newly_failed: binary.then_some(pairs.failed),
        exact_p: binary.then(|| stats::mcnemar(pairs.failed, pairs.solved)),
        adjusted_p: None,
        material: effect.map(|v| is_material(v, threshold)),
    }
}

fn is_material(effect: f64, threshold: f64) -> bool {
    effect.abs() > 1e-12 && effect.abs() + 1e-12 >= threshold
}

#[derive(Default)]
struct Stratum {
    n: usize,
    methods: BTreeSet<&'static str>,
    old: Vec<f64>,
    new: Vec<f64>,
}

type Strata = BTreeMap<(String, String, u8), Stratum>;

fn fresh_result(category: Option<String>, strata: Strata, overlap: bool, threshold: f64) -> Delta {
    let tasks = strata.values().map(|g| g.n).sum();
    let mut groups = Vec::new();
    let (mut old, mut new, mut usable) = (0.0, 0.0, 0);
    for (_, s) in strata {
        if s.old.is_empty() || s.new.is_empty() || s.methods.len() != 1 {
            continue;
        }
        // Weight by planned slots. Do not equate two prompts within the stratum.
        old += s.old.iter().sum::<f64>() * s.n as f64 / s.old.len() as f64;
        new += s.new.iter().sum::<f64>() * s.n as f64 / s.new.len() as f64;
        usable += s.n;
        groups.push(stats::Group {
            old: s.old,
            new: s.new,
            weight: s.n,
        });
    }
    let effect = mean(new - old, usable);
    Delta {
        track: Track::Fresh,
        category,
        before: mean(old, usable),
        after: mean(new, usable),
        effect,
        interval: if overlap {
            None
        } else {
            stats::independent(&groups)
        },
        tasks,
        usable,
        newly_failed: None,
        newly_solved: None,
        exact_p: None,
        adjusted_p: None,
        material: effect.map(|v| is_material(v, threshold)),
    }
}

fn score(
    task: &crate::bench::Task,
    obs: &Observation,
    method: Option<Method>,
) -> Option<(Method, f64)> {
    let g = obs.effective(task, method)?;
    Some((g.method, g.fraction()?))
}

fn config(a: &Record, b: &Record) -> Vec<String> {
    let (old, new) = (&a.run().model, &b.run().model);
    let mut changes = Vec::new();
    macro_rules! field {
        ($name:ident) => {
            if old.$name != new.$name {
                changes.push(format!(
                    "{}: {:?} → {:?}",
                    stringify!($name),
                    old.$name,
                    new.$name
                ));
            }
        };
    }
    field!(provider);
    field!(requested);
    field!(subject);
    field!(endpoint);
    field!(temperature);
    field!(top_p);
    field!(max_output_tokens);
    field!(tools_enabled);
    field!(reasoning_effort);
    field!(timeout_seconds);
    field!(retries);
    field!(max_requests);
    field!(stop_at_usd);
    if old.system_prompt != new.system_prompt {
        changes.push("System prompt changed. Inspect each snapshot for details.".into());
    }
    if a.run().app_version != b.run().app_version {
        changes.push("Modelshot application versions differ.".into());
    }
    if operations(a).identities != operations(b).identities {
        changes.push("Returned model identity, version, host, fingerprint or local digest changed. See per-answer metadata.".into());
    }
    changes
}

pub fn compare(
    a: &Record,
    b: &Record,
    method: Option<Method>,
    threshold: f64,
) -> Result<Comparison, Incompatible> {
    let (left, right) = (a.run(), b.run());
    if !(0.0..=1.0).contains(&threshold) {
        return Err(Incompatible("practical threshold must be in [0, 1]"));
    }
    if left.simulated != right.simulated {
        return Err(Incompatible(
            "simulation and real results cannot be combined",
        ));
    }
    if left.plan.settings != right.plan.settings
        || left.plan.replay_seed != right.plan.replay_seed
        || left.plan.generator != right.plan.generator
        || left.grader != right.grader
        || left.plan.repeats != right.plan.repeats
    {
        return Err(Incompatible(
            "use recheck to preserve replay seed, suite, repetitions and grader",
        ));
    }
    let mut warnings = Vec::new();
    if right.parent_id.as_deref() != Some(a.id()) {
        warnings.push("The second run is not a direct child of the first.".into());
    }
    if left.simulated {
        warnings.push("SIMULATED. Statistical results illustrate the method only.".into());
    }
    if left
        .observations
        .iter()
        .chain(&right.observations)
        .any(|o| !o.reviews.is_empty())
    {
        warnings
            .push("Review history is present. Inspect method, reviewer and rubric changes.".into());
    }
    let prompts: BTreeSet<_> = left.plan.tasks.iter().map(|t| t.prompt.as_str()).collect();
    let overlap = right
        .plan
        .tasks
        .iter()
        .any(|t| t.track == Track::Fresh && prompts.contains(t.prompt.as_str()));
    if overlap {
        warnings.push("Fresh prompts overlap. Fresh values are descriptive only.".into());
    }
    let mut paired = Vec::new();
    let mut by_replay = BTreeMap::<Option<String>, Paired>::new();
    let mut by_fresh = BTreeMap::<Option<String>, Strata>::new();
    let n = usize::from(left.plan.repeats);
    let mut excluded = 0;
    for (i, (task, other)) in left.plan.tasks.iter().zip(&right.plan.tasks).enumerate() {
        let aa = &left.observations[i * n..(i + 1) * n];
        let bb = &right.observations[i * n..(i + 1) * n];
        let categories = [None, Some(task.category.clone())];
        match task.track {
            Track::Replay => {
                if task != other {
                    return Err(Incompatible("replay prompts or scoring conditions differ"));
                }
                let (mut old, mut new, mut matches) = (0.0, 0.0, 0);
                for (x, y) in aa.iter().zip(bb) {
                    if let (Some((xm, xs)), Some((ym, ys))) =
                        (score(task, x, method), score(task, y, method))
                        && xm == ym
                    {
                        old += xs;
                        new += ys;
                        matches += 1;
                    } else {
                        excluded += 1;
                    }
                }
                let before = mean(old, matches);
                let after = mean(new, matches);
                for category in categories {
                    let p = by_replay.entry(category).or_default();
                    p.n += 1;
                    if let (Some(x), Some(y)) = (before, after) {
                        p.old.push(x);
                        p.new.push(y);
                        p.solved += usize::from(x < 1. && y == 1.);
                        p.failed += usize::from(x == 1. && y < 1.);
                    }
                }
                paired.push(Pair {
                    id: task.id.clone(),
                    before,
                    after,
                    matched_attempts: matches,
                });
            }
            Track::Fresh => {
                let mut first = Vec::new();
                let mut second = Vec::new();
                let mut methods = BTreeSet::new();
                for (t, answers, values) in [(task, aa, &mut first), (other, bb, &mut second)] {
                    for obs in answers {
                        if let Some((m, s)) = score(t, obs, method) {
                            methods.insert(m.label());
                            values.push(s);
                        } else {
                            excluded += 1;
                        }
                    }
                }
                for category in categories {
                    let s = by_fresh
                        .entry(category)
                        .or_default()
                        .entry((task.category.clone(), task.skill.clone(), task.difficulty))
                        .or_default();
                    s.n += 1;
                    s.methods.extend(methods.iter().copied());
                    if let Some(x) = mean(first.iter().sum(), first.len()) {
                        s.old.push(x);
                    }
                    if let Some(y) = mean(second.iter().sum(), second.len()) {
                        s.new.push(y);
                    }
                }
            }
        }
    }
    if excluded > 0 {
        warnings.push(format!("Excluded {excluded} unmatched or unscored replay pairs and/or fresh responses. Missing data can bias results."));
    }
    let mut groups = by_replay
        .into_iter()
        .map(|(category, p)| paired_result(category, p, n == 1, threshold))
        .collect::<Vec<_>>();
    let pvalues: Vec<_> = groups
        .iter()
        .filter(|g| g.category.is_some())
        .filter_map(|g| g.exact_p)
        .collect();
    let mut holm = stats::holm(&pvalues).into_iter();
    for g in &mut groups {
        if g.category.is_some() && g.exact_p.is_some() {
            g.adjusted_p = holm.next();
        }
    }
    if by_fresh
        .get(&None)
        .is_some_and(|strata| strata.values().any(|s| s.methods.len() > 1))
    {
        warnings.push("Fresh groups with mixed evaluation methods were excluded. Select one grading method for a comparable analysis.".into());
    }
    groups.extend(
        by_fresh
            .into_iter()
            .map(|(category, s)| fresh_result(category, s, overlap, threshold)),
    );
    let replay = groups
        .iter()
        .find(|g| g.track == Track::Replay && g.category.is_none());
    let fresh = groups
        .iter()
        .find(|g| g.track == Track::Fresh && g.category.is_none());
    let old_gap = replay.and_then(|r| Some(r.before? - fresh?.before?));
    let new_gap = replay.and_then(|r| Some(r.after? - fresh?.after?));
    if let (Some(x), Some(y)) = (old_gap, new_gap)
        && y.abs() - x.abs() >= threshold
        && y.abs() > x.abs()
    {
        warnings.push("Replay and fresh scores diverged further. Investigate sampling and difficulty before inferring contamination.".into());
    }
    Ok(Comparison {
        paired,
        groups,
        configuration_changes: config(a, b),
        warnings,
        old_gap,
        new_gap,
        threshold,
    })
}
