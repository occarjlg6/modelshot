use super::{Coverage, Identity, Interval, OtherModel, Reasoning, clues, identities, mean, stats};
use crate::bench::{Rubric, Track};
use crate::study::{JudgeEvidence, Kind, Method, Observation, Record, Response, Status};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, thiserror::Error)]
#[error("incompatible runs: {0}")]
pub struct Incompatible(pub &'static str);

#[derive(Clone, Debug, Serialize)]
pub struct Comparison {
    /// One snapshot holds the answers of the other with new grades. The model
    /// answered only once, so nothing here is evidence about it.
    pub regraded_copy: bool,
    pub paired: Vec<Pair>,
    pub groups: Vec<Delta>,
    pub configuration_changes: Vec<String>,
    /// What those are about, without a name or a value, for a summary that
    /// anybody may read.
    pub changed: Vec<&'static str>,
    /// Those of `configuration_changes` that `other_model` does not tell.
    #[serde(skip)]
    pub other_changes: usize,
    /// How much the model reasoned, if the request was the same.
    pub reasoning: Option<Reasoning>,
    /// Set when the server named another model for some of the answers.
    pub other_model: Option<OtherModel>,
    pub warnings: Vec<String>,
    pub fresh_mix: BTreeMap<String, (usize, usize)>,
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
    /// Attempt numbers with a prior grade but no current grade.
    pub lost_attempts: Vec<u8>,
    /// The score fell, and every answer that scored lower has the right
    /// content. Only the form cost the points.
    pub format_only: bool,
}

/// Matched Replay answers with the right content, whatever their form. The
/// strict score can fall without these, and these without the strict score.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Content {
    pub before: usize,
    pub after: usize,
    pub matched: usize,
    /// Whether the form cost any of these answers its points.
    pub differs: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct Delta {
    pub track: Track,
    pub category: Option<String>,
    pub before: Option<f64>,
    pub after: Option<f64>,
    pub effect: Option<f64>,
    pub interval: Option<Interval>,
    pub interval_reason: Option<&'static str>,
    pub before_coverage: Coverage,
    pub after_coverage: Coverage,
    pub matched_attempts: Option<usize>,
    pub tasks: usize,
    pub usable: usize,
    pub newly_solved: Option<usize>,
    pub newly_failed: Option<usize>,
    /// Those of `newly_failed` with the right content in the wrong form.
    pub failed_by_format: Option<usize>,
    /// Only for Replay, where the same questions meet.
    pub content: Option<Content>,
    /// Tests full-credit transitions, not differences in partial points.
    pub exact_p: Option<f64>,
    pub adjusted_p: Option<f64>,
    pub material: Option<bool>,
}

impl Delta {
    /// Whether each question was asked several times.
    pub fn several_attempts(&self) -> bool {
        self.before_coverage.total > self.tasks
    }

    /// Whether both scores rest on every planned answer. Only then are they
    /// the scores of the two whole runs. An answer that a person graded in one
    /// run alone has no counterpart, although no grade is missing.
    pub fn complete(&self) -> bool {
        self.usable == self.tasks
            && !self.before_coverage.partial()
            && !self.after_coverage.partial()
            && self
                .matched_attempts
                .is_none_or(|matched| matched == self.before_coverage.total)
    }
}

#[derive(Default)]
struct Counts {
    before: Coverage,
    after: Coverage,
}

impl Counts {
    fn include(&mut self, other: &Self) {
        self.before.include(other.before);
        self.after.include(other.after);
    }
}

#[derive(Default)]
struct Paired {
    counts: Counts,
    matched: usize,
    n: usize,
    old: Vec<f64>,
    new: Vec<f64>,
    solved: usize,
    failed: usize,
    failed_by_format: usize,
    content: Content,
}

/// Why the grades of a copy are not tested.
const COPY: &str = "both snapshots hold the same answers";

fn paired_result(
    category: Option<String>,
    pairs: Paired,
    single: bool,
    copy: bool,
    threshold: f64,
) -> Delta {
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
    let interval = stats::task_mean(&diffs).filter(|_| !copy);
    let interval_reason = interval.is_none().then_some(if copy {
        COPY
    } else if usable < stats::MIN_TASKS {
        "need at least 12 paired, graded tasks"
    } else {
        "too little variation in paired differences"
    });
    Delta {
        track: Track::Replay,
        category,
        before,
        after,
        effect,
        interval,
        interval_reason,
        before_coverage: pairs.counts.before,
        after_coverage: pairs.counts.after,
        matched_attempts: Some(pairs.matched),
        tasks: pairs.n,
        usable,
        newly_solved: binary.then_some(pairs.solved),
        newly_failed: binary.then_some(pairs.failed),
        failed_by_format: binary.then_some(pairs.failed_by_format),
        content: Some(Content {
            matched: pairs.matched,
            ..pairs.content
        }),
        exact_p: (binary && !copy).then(|| stats::mcnemar(pairs.failed, pairs.solved)),
        adjusted_p: None,
        material: effect.filter(|_| !copy).map(|v| is_material(v, threshold)),
    }
}

fn is_material(effect: f64, threshold: f64) -> bool {
    effect.abs() > 1e-12 && effect.abs() + 1e-12 >= threshold
}

#[derive(Default)]
struct Stratum {
    counts: Counts,
    n: usize,
    methods: BTreeSet<&'static str>,
    old: Vec<f64>,
    new: Vec<f64>,
}

type Strata = BTreeMap<(String, String, u8), Stratum>;

fn fresh_result(
    category: Option<String>,
    strata: Strata,
    overlap: bool,
    copy: bool,
    threshold: f64,
) -> Delta {
    let tasks = strata.values().map(|g| g.n).sum();
    let mut groups = Vec::new();
    let (mut old, mut new, mut usable) = (0.0, 0.0, 0);
    let mut counts = Counts::default();
    for (_, s) in strata {
        counts.include(&s.counts);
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
    let interval = if copy {
        Err(COPY)
    } else if overlap {
        Err("fresh prompts overlap")
    } else {
        stats::independent(&groups)
    };
    Delta {
        track: Track::Fresh,
        category,
        before: mean(old, usable),
        after: mean(new, usable),
        effect,
        interval: interval.ok(),
        interval_reason: interval.err(),
        before_coverage: counts.before,
        after_coverage: counts.after,
        matched_attempts: None,
        tasks,
        usable,
        newly_failed: None,
        failed_by_format: None,
        content: None,
        newly_solved: None,
        exact_p: None,
        adjusted_p: None,
        material: effect.filter(|_| !copy).map(|v| is_material(v, threshold)),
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

type Field = fn(&Identity) -> &Option<String>;

/// The model that answered, as far as a server says.
const MODEL: [Field; 3] = [|i| &i.returned, |i| &i.version, |i| &i.local_digest];
/// The rest: the file of a local model, and where and how it ran. The last two
/// change more often, also with one model.
const REST: [Field; 3] = [|i| &i.local_digest, |i| &i.fingerprint, |i| &i.host];

// An absent revision or a failed request is no evidence of an identity change.
fn differ(a: &BTreeSet<Identity>, b: &BTreeSet<Identity>, fields: &[Field]) -> bool {
    fields.iter().any(|field| {
        let known = |ids: &BTreeSet<Identity>| -> BTreeSet<String> {
            let said = ids.iter().filter_map(|i| field(i).clone());
            said.filter(|s| !s.trim().is_empty()).collect()
        };
        let (old, new) = (known(a), known(b));
        !old.is_empty() && !new.is_empty() && old != new
    })
}

fn answers(record: &Record) -> impl Iterator<Item = &Response> {
    record.run().observations.iter().map(|o| &o.response)
}

/// Whether one snapshot is a copy of the other with new grades, and not a
/// second run that happens to say the same.
pub fn regraded_copy(a: &Record, b: &Record) -> bool {
    let (old, new) = (a.run(), b.run());
    let later = |kind| matches!(kind, Kind::Review | Kind::Regrade | Kind::FailedJudgment);
    // On a fixed benchmark a recheck of either the copy or its source can
    // have the very same replies. Its parent still shows a separate run.
    let rechecked = |child: &Record, other: &Record| {
        matches!(child.run().kind, Kind::Recheck | Kind::Recovery)
            && child.run().parent_id.as_deref().is_some_and(|parent| {
                parent == other.id() || Some(parent) == other.run().parent_id.as_deref()
            })
    };
    a.id() != b.id()
        && (later(old.kind) || later(new.kind))
        && !rechecked(a, b)
        && !rechecked(b, a)
        && (&old.model, &old.plan) == (&new.model, &new.plan)
        && answers(a).eq(answers(b))
}

/// Who gave the grades that count, where it is known to be somebody else in
/// the second run. A score can move with the strictness of a grader alone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Regraders {
    /// Another judge, or the same one with other settings or instructions.
    pub judge: bool,
    pub person: bool,
}

impl Regraders {
    pub fn between(a: &Record, b: &Record, method: Option<Method>) -> Self {
        #[derive(Default)]
        struct Graders<'a> {
            people: BTreeSet<String>,
            judges: BTreeMap<String, BTreeSet<&'a str>>,
            identities: BTreeSet<Identity>,
        }
        let mut groups = BTreeMap::<_, [Graders; 2]>::new();
        for (side, record) in [a, b].into_iter().enumerate() {
            for (task, answer) in record.run().rows() {
                let Some(review) = answer.effective_review(method) else {
                    continue;
                };
                // Replay pairs individual attempts. Fresh compares independent
                // sets of answers in each stratum.
                let pair = (task.track == Track::Replay).then_some((&task.id, answer.attempt));
                let key = (&task.category, &task.skill, task.difficulty, pair);
                let graders = &mut groups.entry(key).or_default()[side];
                if let Some(judge) = &review.judge {
                    let addresses = graders.judges.entry(asked(judge)).or_default();
                    addresses.extend(judge.model.endpoint.as_deref());
                    graders.identities.extend(Identity::of(&judge.response));
                } else {
                    graders.people.insert(review.reviewer.trim().to_lowercase());
                }
            }
        }
        let mut changed = Self::default();
        for [old, new] in groups.values() {
            changed.person |=
                !old.people.is_empty() && !new.people.is_empty() && old.people != new.people;
            if old.judges.is_empty() || new.judges.is_empty() {
                continue;
            }
            changed.judge |= old.judges.len() != new.judges.len()
                || old.judges.iter().any(|(model, a)| {
                    new.judges
                        .get(model)
                        .is_none_or(|b| !a.is_empty() && !b.is_empty() && a != b)
                })
                || differ(&old.identities, &new.identities, &MODEL);
        }
        changed
    }
}

/// What a judge was asked with. Known addresses are compared separately,
/// because older snapshots can omit them.
fn asked(judge: &JudgeEvidence) -> String {
    setting(&clues::request(&judge.model))
}

fn setting(value: &impl Serialize) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(s)) => format!("{s:?}"),
        Ok(serde_json::Value::Null) | Err(_) => "unset".into(),
        Ok(value) => value.to_string(),
    }
}

/// Whether the server says something else about the answers of the second run.
fn reported(a: &Record, b: &Record, fields: &[Field]) -> bool {
    let (old, new) = (identities(answers(a)), identities(answers(b)));
    differ(&old, &new, fields)
}

/// What is different, each with a name for it that tells no value.
fn config(a: &Record, b: &Record) -> Vec<(&'static str, String)> {
    let (old, new) = (&a.run().model, &b.run().model);
    let mut changes = Vec::new();
    macro_rules! field {
        ($what:literal, $($name:ident)+) => {$(
            if old.$name != new.$name {
                changes.push(($what, format!(
                    "{} from {} to {}",
                    stringify!($name).replace('_', " "),
                    setting(&old.$name),
                    setting(&new.$name)
                )));
            }
        )+};
    }
    field!("the model", provider requested subject);
    field!("the server address", endpoint);
    field!(
        "the settings",
        temperature
        top_p
        max_output_tokens
        tools_enabled
        reasoning_effort
        timeout_seconds
        retries
        max_requests
    );
    let mut told = |what, detail: &str| changes.push((what, detail.to_owned()));
    if old.system_prompt != new.system_prompt {
        told(
            "the system prompt",
            "System prompt changed. Inspect each snapshot for details.",
        );
    }
    if a.run().app_version != b.run().app_version {
        told(
            "the version of Modelshot",
            "Modelshot application versions differ.",
        );
    }
    if reported(a, b, &MODEL) || reported(a, b, &REST) {
        told(
            "what the server reports about the model",
            "Returned model identity, version, host, fingerprint or local digest changed. See per-answer metadata.",
        );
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
    let mut fresh_mix = BTreeMap::<String, (usize, usize)>::new();
    for (name, n) in left.plan.fresh_mix() {
        fresh_mix.entry(name).or_default().0 = n;
    }
    for (name, n) in right.plan.fresh_mix() {
        fresh_mix.entry(name).or_default().1 = n;
    }
    if fresh_mix.values().any(|(a, b)| a != b) {
        warnings.push("Fresh operation counts differ within design levels. Inspect the mix before attributing changes to model behavior.".into());
    }
    let copy = regraded_copy(a, b);
    if copy {
        warnings.push("Both snapshots hold the same answers, and only the grades can differ. A change of the score says nothing about the model.".into());
    } else if a.id() == b.id() {
        warnings.push("Self-comparison. Both files contain the same snapshot.".into());
    } else if left.parent_id.as_deref() == Some(b.id()) {
        warnings.push("Reversed lineage. The first snapshot is a child of the second. Swap them for chronological changes.".into());
    } else if right.parent_id.as_deref() != Some(a.id()) {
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
    let regraders = Regraders::between(a, b, method);
    if regraders.judge {
        warnings.push("The AI judge or its settings are not the same in both runs. The score can change because of that alone.".into());
    }
    if regraders.person {
        warnings.push(
            "Not the same person graded both runs. The score can change because of that alone."
                .into(),
        );
    }
    let prompts: BTreeSet<_> = left.plan.tasks.iter().map(|t| t.prompt.as_str()).collect();
    let overlap = right
        .plan
        .tasks
        .iter()
        .any(|t| t.track == Track::Fresh && prompts.contains(t.prompt.as_str()));
    if overlap && !copy {
        warnings.push("Fresh prompts overlap. Fresh values are descriptive only.".into());
    }
    if !copy && a.id() != b.id() && super::too_easy(a, method) && super::too_easy(b, method) {
        warnings.push("More than 85% of the answers of both runs are right, whatever their format. A weaker model could score the same, so a change can go unnoticed.".into());
    }
    let mut paired = Vec::new();
    let mut by_replay = BTreeMap::<Option<String>, Paired>::new();
    let mut by_fresh = BTreeMap::<Option<String>, Strata>::new();
    let n = usize::from(left.plan.repeats);
    let mut excluded = 0;
    let (mut scored_drops, mut format_drops, mut waiting) = (0, 0, 0);
    for (i, (task, other)) in left.plan.tasks.iter().zip(&right.plan.tasks).enumerate() {
        let aa = &left.observations[i * n..(i + 1) * n];
        let bb = &right.observations[i * n..(i + 1) * n];
        let categories = [None, Some(task.category.clone())];
        let counts = Counts {
            before: Coverage::of(task, aa, method),
            after: Coverage::of(other, bb, method),
        };
        match task.track {
            Track::Replay => {
                if task != other {
                    return Err(Incompatible("replay prompts or scoring conditions differ"));
                }
                let (mut old, mut new, mut matches) = (0.0, 0.0, 0);
                let mut lost_attempts = Vec::new();
                let (mut drops, mut drops_by_format) = (0, 0);
                let mut content = Content::default();
                for (x, y) in aa.iter().zip(bb) {
                    let scores = (score(task, x, method), score(task, y, method));
                    if let (Some((xm, xs)), Some((ym, ys))) = scores
                        && xm == ym
                    {
                        old += xs;
                        new += ys;
                        matches += 1;
                        let form = [x, y].map(|o| o.format_only(task, method));
                        content.before += usize::from(xs == 1. || form[0]);
                        content.after += usize::from(ys == 1. || form[1]);
                        content.differs |= form[0] || form[1];
                        if ys < xs {
                            drops += 1;
                            drops_by_format += usize::from(form[1]);
                        }
                    } else {
                        if matches!(scores, (Some(_), None)) {
                            lost_attempts.push(y.attempt);
                            // An answer that only a judgment can grade did not
                            // lose the one of another answer.
                            let written = matches!(task.rubric, Rubric::Written { .. });
                            let arrived = y.response.status == Status::Complete;
                            let judged = score(task, y, None).is_some();
                            waiting += usize::from(written && arrived && !judged);
                        }
                        excluded += 1;
                    }
                }
                scored_drops += drops;
                format_drops += drops_by_format;
                let before = mean(old, matches);
                let after = mean(new, matches);
                let fell = before.zip(after).is_some_and(|(x, y)| y < x - 1e-12);
                let format_only = fell && drops == drops_by_format;
                for category in categories {
                    let p = by_replay.entry(category).or_default();
                    p.n += 1;
                    p.counts.include(&counts);
                    p.matched += matches;
                    p.content.before += content.before;
                    p.content.after += content.after;
                    p.content.differs |= content.differs;
                    if let (Some(x), Some(y)) = (before, after) {
                        p.old.push(x);
                        p.new.push(y);
                        p.solved += usize::from(x < 1. && y == 1.);
                        let failed = x == 1. && y < 1.;
                        p.failed += usize::from(failed);
                        p.failed_by_format += usize::from(failed && format_only);
                    }
                }
                paired.push(Pair {
                    id: task.id.clone(),
                    before,
                    after,
                    matched_attempts: matches,
                    lost_attempts,
                    format_only,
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
                    s.counts.include(&counts);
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
    if format_drops > 0 {
        let emphasis = if format_drops * 2 > scored_drops {
            " Most replay drops are format-only."
        } else {
            ""
        };
        let attempts = if scored_drops == 1 {
            "attempt has"
        } else {
            "attempts have"
        };
        warnings.push(format!("{format_drops}/{scored_drops} lower-scoring replay {attempts} matching content with a format violation.{emphasis} Strict scores are unchanged."));
    }
    if waiting > 0 {
        let (answers, them) = if waiting == 1 {
            ("answer that had a grade waits", "it")
        } else {
            ("answers that had a grade wait", "them")
        };
        warnings.push(format!("PARTIAL. {waiting} replay {answers} for a judgment now. Judge {them} before interpreting the score."));
    }
    let lost = paired.iter().map(|p| p.lost_attempts.len()).sum::<usize>() - waiting;
    if lost > 0 {
        let gone = match lost {
            1 => "1 previously graded replay attempt is".to_owned(),
            n => format!("{n} previously graded replay attempts are"),
        };
        warnings.push(format!("PARTIAL. {gone} now ungraded. Inspect availability and grading before interpreting the score."));
    }
    if excluded > 0 {
        let left_out = match excluded {
            1 => "1 unmatched or unscored replay pair or fresh response".to_owned(),
            n => format!("{n} unmatched or unscored replay pairs and/or fresh responses"),
        };
        warnings.push(format!(
            "Excluded {left_out}. Missing data can bias results."
        ));
    }
    let mut groups = by_replay
        .into_iter()
        .map(|(category, p)| paired_result(category, p, n == 1, copy, threshold))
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
        warnings.push("Fresh groups with mixed grading methods were left out. To count a single method, use modelshot compare with --method.".into());
    }
    groups.extend(
        by_fresh
            .into_iter()
            .map(|(category, s)| fresh_result(category, s, overlap, copy, threshold)),
    );
    let replay = groups
        .iter()
        .find(|g| g.track == Track::Replay && g.category.is_none());
    let fresh = groups
        .iter()
        .find(|g| g.track == Track::Fresh && g.category.is_none());
    let old_gap = replay.and_then(|r| Some(r.before? - fresh?.before?));
    let new_gap = replay.and_then(|r| Some(r.after? - fresh?.after?));
    let mut changed = Vec::new();
    let mut configuration_changes = Vec::new();
    for (what, detail) in config(a, b) {
        if !changed.contains(&what) {
            changed.push(what);
        }
        configuration_changes.push(detail);
    }
    let other_model = clues::other_model(a, b);
    // The note about the server also stands for the names.
    let told = other_model.is_some() && reported(a, b, &MODEL) && !reported(a, b, &REST);
    Ok(Comparison {
        regraded_copy: copy,
        paired,
        groups,
        other_changes: configuration_changes.len() - usize::from(told),
        configuration_changes,
        changed,
        reasoning: clues::reasoning(a, b),
        other_model,
        warnings,
        fresh_mix,
        old_gap,
        new_gap,
        threshold,
    })
}
