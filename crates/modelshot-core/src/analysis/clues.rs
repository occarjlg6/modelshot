//! What two runs say about the model besides the grades. A model can reason
//! less, or another one can answer, before any score shows it. None of this
//! enters the exact test or the score. See docs/METHODOLOGY.md.
use super::stats;
use crate::{
    bench::Track,
    study::{Model, Record, Response, Status},
};
use serde::Serialize;
use std::collections::BTreeSet;

/// The reasoning has to change by one part in so many before anybody is told.
/// Without a least change, a model compared with itself was reported about
/// twice as often.
const NOTABLE: u128 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Shift {
    Less,
    More,
}

/// The reasoning tokens for the same questions in both runs.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Reasoning {
    /// Replay questions with complete answers and a known count in both.
    pub questions: usize,
    pub less: usize,
    pub more: usize,
    pub before: u128,
    pub after: u128,
    /// The exact test of `less` against `more`.
    pub p: f64,
    /// Set when the difference is larger than chance usually explains and is
    /// at least a tenth of the tokens.
    pub shift: Option<Shift>,
}

impl Reasoning {
    /// The change as a part of the tokens before, without its sign. There is
    /// none if the model did not reason before.
    pub fn change(&self) -> Option<f64> {
        (self.before > 0).then(|| (self.after as f64 / self.before as f64 - 1.).abs())
    }
}

/// Answers for which the server named another model than in the first run.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct OtherModel {
    pub answers: usize,
    /// Answers with a name in both runs.
    pub known: usize,
    pub before: BTreeSet<String>,
    pub after: BTreeSet<String>,
}

/// The reasoning in two runs with the same request. With another model or
/// other settings a difference is what somebody asked for.
pub(super) fn reasoning(a: &Record, b: &Record) -> Option<Reasoning> {
    let (left, right) = (a.run(), b.run());
    if !same_request(&left.model, &right.model) {
        return None;
    }
    let repeats = usize::from(left.plan.repeats);
    let attempts = left.observations.chunks(repeats);
    let attempts = attempts.zip(right.observations.chunks(repeats));
    let mut found = Reasoning {
        questions: 0,
        less: 0,
        more: 0,
        before: 0,
        after: 0,
        p: 1.,
        shift: None,
    };
    for (task, (old, new)) in left.plan.tasks.iter().zip(attempts) {
        if task.track != Track::Replay {
            continue;
        }
        let pairs = old.iter().zip(new).filter_map(|(x, y)| {
            let (x, y) = both_complete(&x.response, &y.response)?;
            Some((x.usage.reasoning?, y.usage.reasoning?))
        });
        // Several attempts of one question are not independent.
        let sums = pairs.fold(None, |sums: Option<(u128, u128)>, (x, y)| {
            let (before, after) = sums.unwrap_or_default();
            Some((before + u128::from(x), after + u128::from(y)))
        });
        let Some((before, after)) = sums else {
            continue;
        };
        found.questions += 1;
        found.before += before;
        found.after += after;
        found.less += usize::from(after < before);
        found.more += usize::from(after > before);
    }
    if found.questions == 0 {
        return None;
    }
    found.p = stats::mcnemar(found.less, found.more);
    let shift = match found.less > found.more {
        true => Shift::Less,
        false => Shift::More,
    };
    // A few long answers can turn the sum against most of the questions.
    let agrees = match shift {
        Shift::Less => found.after < found.before,
        Shift::More => found.after > found.before,
    };
    // In whole tokens, because 0.9 - 1 is not quite a tenth.
    let notable = found.before.abs_diff(found.after) * NOTABLE >= found.before;
    found.shift = (found.p <= 0.05 && agrees && notable).then_some(shift);
    Some(found)
}

/// The answers that another model gave, as far as the server says, when the
/// same one was asked for.
pub(super) fn other_model(a: &Record, b: &Record) -> Option<OtherModel> {
    let (left, right) = (a.run(), b.run());
    let asked = |model: &Model| (model.provider, model.requested.clone());
    if asked(&left.model) != asked(&right.model) {
        return None;
    }
    let mut found = OtherModel {
        answers: 0,
        known: 0,
        before: BTreeSet::new(),
        after: BTreeSet::new(),
    };
    for (x, y) in left.observations.iter().zip(&right.observations) {
        let Some((x, y)) = both_complete(&x.response, &y.response) else {
            continue;
        };
        let names = both(&x.returned_model, &y.returned_model);
        let versions = both(&x.model_version, &y.model_version);
        found.known += usize::from(names.or(versions).is_some());
        let named = names.filter(|(old, new)| old != new);
        let named = named.map(|(old, new)| (old.to_owned(), new.to_owned()));
        let (old, new) = match (named, versions) {
            (Some(named), _) => named,
            // The version alone says little without its model.
            (None, Some((old, new))) if old != new => match names {
                Some((name, _)) => (format!("{name} {old}"), format!("{name} {new}")),
                None => (old.to_owned(), new.to_owned()),
            },
            _ => continue,
        };
        found.answers += 1;
        found.before.insert(old);
        found.after.insert(new);
    }
    (found.answers > 0).then_some(found)
}

/// Whether the model received the same request in both runs. Known addresses
/// are compared apart, because older snapshots can omit them.
fn same_request(a: &Model, b: &Model) -> bool {
    let addresses = both(&a.endpoint, &b.endpoint);
    request(a) == request(b) && addresses.is_none_or(|(old, new)| old == new)
}

/// What reaches a model wherever it runs. How long and how often to try
/// leaves an answer as it is.
pub(super) fn request(model: &Model) -> Model {
    Model {
        endpoint: None,
        timeout_seconds: 0,
        retries: 0,
        max_requests: None,
        stop_at_usd: None,
        ..model.clone()
    }
}

fn both_complete<'a>(x: &'a Response, y: &'a Response) -> Option<(&'a Response, &'a Response)> {
    let complete = |r: &Response| r.status == Status::Complete;
    (complete(x) && complete(y)).then_some((x, y))
}

/// Two values that are both known. An absent one is no evidence of a change.
fn both<'a>(x: &'a Option<String>, y: &'a Option<String>) -> Option<(&'a str, &'a str)> {
    let said = |value: &'a Option<String>| value.as_deref().filter(|s| !s.trim().is_empty());
    said(x).zip(said(y))
}
