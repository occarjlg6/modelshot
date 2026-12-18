//! A miniature Rust repository. The candidate must repair two modules and
//! trace their interaction with a third. The submitted edits are data only.

use crate::{Rubric, Task, builtin::task, stream::Stream};
use serde_json::json;

type Job = (u16, u16, bool);

struct Rule<T> {
    requirement: &'static str,
    expression: &'static str,
    apply: T,
}

type Window = Rule<fn(u16, u16) -> bool>;
type Weight = Rule<fn(u16) -> u16>;

const WINDOWS: [Window; 4] = [
    Rule {
        requirement: "strictly below",
        expression: "age < limit",
        apply: |a, b| a < b,
    },
    Rule {
        requirement: "at most",
        expression: "age <= limit",
        apply: |a, b| a <= b,
    },
    Rule {
        requirement: "strictly above",
        expression: "age > limit",
        apply: |a, b| a > b,
    },
    Rule {
        requirement: "at least",
        expression: "age >= limit",
        apply: |a, b| a >= b,
    },
];

const WEIGHTS: [Weight; 4] = [
    Rule {
        requirement: "their size plus two units",
        expression: "size + 2",
        apply: |s| s + 2,
    },
    Rule {
        requirement: "twice their size",
        expression: "size * 2",
        apply: |s| s * 2,
    },
    Rule {
        requirement: "half their size rounded up",
        expression: "size.div_ceil(2)",
        apply: |s| s.div_ceil(2),
    },
    Rule {
        requirement: "one unit less than their size",
        expression: "size - 1",
        apply: |s| s - 1,
    },
];

/// The requirements determine a unique edit over the full input domain,
/// even if two incorrect fragments happen to agree on a single example.
fn pair<'a, T>(rules: &'a [Rule<T>; 4], rng: &mut Stream) -> (&'a Rule<T>, &'a Rule<T>) {
    let desired = rng.below(4);
    let broken = (desired + 1 + rng.below(3)) % 4;
    (&rules[desired], &rules[broken])
}

struct Queue {
    limit: u16,
    capacity: u16,
    jobs: Vec<Job>,
    reverse: bool,
    stop: bool,
}

impl Queue {
    fn trace(&self, window: &Window, weight: &Weight) -> (Vec<usize>, u16) {
        let mut free = self.capacity;
        let mut admitted = Vec::new();
        for offset in 0..self.jobs.len() {
            let i = if self.reverse {
                self.jobs.len() - 1 - offset
            } else {
                offset
            };
            let (age, size, priority) = self.jobs[i];
            if !(window.apply)(age, self.limit) {
                continue;
            }
            let units = if priority { (weight.apply)(size) } else { size };
            if let Some(left) = free.checked_sub(units) {
                admitted.push(i);
                free = left;
            } else if self.stop {
                break;
            }
        }
        (admitted, free)
    }
}

pub(crate) fn generate(level: u8, rng: &mut Stream) -> Task {
    let (window, old_window) = pair(&WINDOWS, rng);
    let (weight, old_weight) = pair(&WEIGHTS, rng);
    let limit = 2 + rng.below(20) as u16;
    let mut jobs = vec![(limit, 3, true), (limit - 1, 5, true), (limit + 1, 4, true)];
    for _ in 0..(2 * level) {
        jobs.push((
            rng.below(2 * limit as usize) as u16,
            1 + rng.below(9) as u16,
            rng.below(2) == 1,
        ));
    }
    rng.shuffle(&mut jobs);
    let queue = Queue {
        limit,
        jobs,
        capacity: 8 + rng.below(9) as u16,
        reverse: level >= 2 && rng.below(2) == 1,
        stop: level >= 3 && rng.below(2) == 1,
    };
    let (before, _) = queue.trace(old_window, old_weight);
    let (after, free) = queue.trace(window, weight);
    let prompt = format!(
        r#"Repair this small Rust 2024 repository. Two expressions marked FIX are wrong. Preserve all other behavior.

README.md
A job is (age, size, priority). Ages and limits are in 0..=50, sizes in 1..=10. Admit only jobs whose age is {age_rule} the supplied limit. Ordinary jobs consume their size in units. Priority jobs consume {weight_rule}. Both rules must hold for all valid inputs.

src/window.rs
pub fn eligible(age: u16, limit: u16) -> bool {{
    {old_age} // FIX
}}

src/load.rs
pub fn units(size: u16, priority: bool) -> u16 {{
    if !priority {{ return size; }}
    {old_units} // FIX
}}

src/lib.rs
mod window;
mod load;

pub fn route(jobs: &[(u16, u16, bool)], limit: u16, mut free: u16) -> (Vec<usize>, u16) {{
    let mut ids = Vec::new();
    for (i, &(age, size, priority)) in jobs.iter().enumerate(){order} {{
        if !window::eligible(age, limit) {{ continue; }}
        let n = load::units(size, priority);
        if n > free {{ {overflow}; }}
        free -= n;
        ids.push(i);
    }}
    (ids, free)
}}

Reproduction
route(&{jobs:?}, {limit}, {capacity})

Reply with a single JSON object with exactly these five fields.
"window": the corrected expression from ["age < limit", "age <= limit", "age > limit", "age >= limit"].
"load": the corrected expression from ["size + 2", "size * 2", "size.div_ceil(2)", "size - 1"].
"before": the returned array of zero-based indices in admission order before either fix.
"after": the returned array of indices after both fixes.
"free": the integer capacity remaining after both fixes."#,
        age_rule = window.requirement,
        weight_rule = weight.requirement,
        old_age = old_window.expression,
        old_units = old_weight.expression,
        order = if queue.reverse { ".rev()" } else { "" },
        overflow = if queue.stop { "break" } else { "continue" },
        jobs = queue.jobs,
        capacity = queue.capacity
    );
    let reference = json!({
        "window": window.expression,
        "load": weight.expression,
        "before": before,
        "after": after,
        "free": free
    })
    .to_string();
    let rationale = format!(
        "In src/window.rs replace `{}` with `{}`. In src/load.rs replace `{}` with `{}`. Traverse {}. Skip ineligible jobs and {} if a job exceeds available capacity. Accepted indices change from {before:?} to {after:?}, leaving {free} units.",
        old_window.expression,
        window.expression,
        old_weight.expression,
        weight.expression,
        if queue.reverse {
            "last to first"
        } else {
            "first to last"
        },
        if queue.stop { "stop" } else { "continue" }
    );
    task(
        "programming",
        "rust-repository-repair",
        prompt,
        reference,
        rationale,
        Rubric::JsonFields,
    )
}
