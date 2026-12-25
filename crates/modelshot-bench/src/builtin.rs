// People may use what this file writes into theirs on any terms. See NOTICE.
use crate::{Rubric, Settings, Task, Track, Version, code, stream::Stream};
use serde_json::json;
use std::fmt::Write;

pub(crate) fn generate(
    settings: &Settings,
    index: usize,
    rng: &mut Stream,
    version: Version,
    design: Option<u64>,
) -> Task {
    let extra = index.checked_sub(settings.preset.per_track());
    let level = settings.difficulty.unwrap_or_else(|| {
        if extra.is_some() {
            match settings.preset {
                crate::Preset::Quick => 1,
                crate::Preset::Standard => 2,
                crate::Preset::Thorough => 3,
            }
        } else {
            // Rotate within each skill. Quick contains two tasks per level per track.
            let offset = if design.is_some() {
                [0, 1, 0, 2, 1, 2][index % 6]
            } else {
                0
            };
            (1 + (offset + index / 6) % 3) as u8
        }
    });
    let mut task = if extra == Some(0) && settings.code {
        code::generate(level, rng)
    } else if settings.repository
        && extra == Some(usize::from(settings.code) + usize::from(settings.writing))
    {
        crate::repository::generate(level, rng)
    } else if extra.is_some() {
        policy(level, rng, true)
    } else {
        // The baseline seed assigns the operation independently of the prompt seed.
        // Rotate occurrences within level so rechecks preserve subtype counts.
        let variant = |n| {
            design.map(|seed| {
                let occurrence = if settings.difficulty.is_some() {
                    index / 6
                } else {
                    index / 18
                };
                (Stream::new(seed, &format!("operation-{}-{level}", index % 6)).below(n)
                    + occurrence)
                    % n
            })
        };
        match index % 6 {
            0 => rust_trace(level, rng, variant(4)),
            1 => math(level, rng, version, variant(3)),
            2 => order(level, rng),
            3 => instructions(level, rng, variant(4)),
            4 => registry(level, rng),
            _ => policy(level, rng, false),
        }
    };
    task.difficulty = level;
    task
}

pub(crate) fn task(
    category: &str,
    skill: &str,
    prompt: String,
    reference: String,
    rationale: String,
    rubric: Rubric,
) -> Task {
    Task {
        id: String::new(),
        track: Track::Replay,
        difficulty: 1,
        category: category.into(),
        skill: skill.into(),
        prompt,
        reference,
        rationale,
        rubric,
    }
}

/// Construct a unique order by chaining blocks. Within a block adjacency is mandatory.
/// Shuffle the clues, not just the labels. Non-overlapping blocks exhaust the alphabet.
fn order(level: u8, rng: &mut Stream) -> Task {
    let n = 3 + usize::from(level) * 2;
    let mut alphabet: Vec<_> = "ABCDEFGHIJKLMNOPQRST".chars().collect();
    rng.shuffle(&mut alphabet);
    let mut seq = alphabet[..n].to_vec();
    let mut labels = seq.clone();
    labels.sort_unstable();
    rng.shuffle(&mut seq);
    let mut clues = Vec::new();
    let mut first = 0;
    for i in 1..n {
        if rng.below(3) == 0 {
            clues.push(format!("{} immediately follows {}", seq[i], seq[i - 1]));
        } else {
            let from = seq[first + rng.below(i - first)];
            clues.push(if rng.below(2) == 0 {
                format!("{from} precedes {}", seq[i])
            } else {
                format!("{} comes after {from}", seq[i])
            });
            first = i;
        }
    }
    for _ in 1..level {
        let start = rng.below(n - 2);
        clues.push(format!(
            "{} is not adjacent to {}",
            seq[start],
            seq[start + 2]
        ));
    }
    rng.shuffle(&mut clues);
    let reference = seq.iter().collect::<String>();
    task(
        "reasoning",
        "precedence",
        format!(
            "Order the letters {} from left to right, each exactly once. Reply with the ordered letters only, without separators.\n{}",
            labels.iter().collect::<String>(),
            clues.join(".\n")
        ),
        reference,
        format!(
            "Bind each immediate pair into a block, then follow the precedence links. The order is {}.",
            seq.iter()
                .map(char::to_string)
                .collect::<Vec<_>>()
                .join(" → ")
        ),
        Rubric::Exact,
    )
}

fn math(level: u8, rng: &mut Stream, version: Version, variant: Option<usize>) -> Task {
    if level == 3 && variant.is_some() {
        return inventory(rng, version, variant == Some(1), variant == Some(2));
    }
    let len = usize::from(level) * 2 + 5;
    let mut xs: Vec<_> = (0..len).map(|_| rng.below(99) as i32 - 40).collect();
    let (question, answer, explanation) = match variant.unwrap_or_else(|| rng.below(3)) {
        0 => {
            let a = 2 + rng.below(8 * level as usize) as i32;
            let x = xs[0];
            let b = xs[1];
            let c = xs[2];
            let target = a * (x + b) - c;
            (
                format!("Solve {a} * (x + ({b})) - ({c}) = {target} for x."),
                x,
                format!("Add {c}, divide by {a}, then subtract {b}. Substitution yields {target}."),
            )
        }
        1 => {
            let q = format!("What is the median of {xs:?}?");
            xs.sort_unstable();
            (
                q,
                xs[len / 2],
                format!(
                    "Sorted values {xs:?}. Select the middle element at zero-based index {}.",
                    len / 2
                ),
            )
        }
        _ => {
            let target = rng.below(6) + 2;
            let d = target as i32;
            let q = format!(
                "For {xs:?}, how many index pairs i < j have a sum divisible by {d}? Count repeated values at distinct indices separately."
            );
            let mut seen = vec![0; target];
            let mut count = 0;
            for x in xs {
                count += seen[(-x).rem_euclid(d) as usize];
                seen[x.rem_euclid(d) as usize] += 1;
            }
            (
                q,
                count,
                format!(
                    "For each remainder r, add the earlier count of (-r) modulo {d}. Final remainder counts {seen:?}."
                ),
            )
        }
    };
    task(
        "math",
        "integer-reasoning",
        format!("{question} Reply with a single decimal integer, without any extra text."),
        answer.to_string(),
        explanation,
        Rubric::Exact,
    )
}

fn rust_trace(level: u8, rng: &mut Stream, variant: Option<usize>) -> Task {
    let mut xs: Vec<u8> = (0..(4 + 2 * level)).map(|_| rng.below(256) as u8).collect();
    let k = 2 + rng.below(48) as u8;
    let i = rng.below(xs.len());
    xs[i] = 255 - rng.below(k as usize) as u8;
    let n = 2 + rng.below(xs.len() - 2);
    let (ops, result, why) = match variant.unwrap_or_else(|| rng.below(4)) {
        0 => (
            format!("filter_map(|x| x.checked_add({k})).take({n})"),
            xs.iter()
                .copied()
                .filter(|x| *x <= 255 - k)
                .take(n)
                .map(|x| x + k)
                .collect::<Vec<_>>(),
            "Discard overflowing additions before taking the prefix.",
        ),
        1 => (
            format!("take({n}).filter_map(|x| x.checked_add({k}))"),
            xs[..n].iter().filter_map(|x| x.checked_add(k)).collect(),
            "Take the prefix first, then drop overflowing additions.",
        ),
        2 => (
            format!("rev().map(|x| x.saturating_add({k})).skip(1)"),
            xs[..xs.len() - 1]
                .iter()
                .rev()
                .map(|x| (u16::from(*x) + u16::from(k)).min(255) as u8)
                .collect(),
            "Reverse the order and cap at 255. Skip the first reversed result.",
        ),
        _ => (
            format!("enumerate().filter(|(i, _)| i % 2 == 0).map(|(_, x)| x.wrapping_add({k}))"),
            xs.iter().step_by(2).map(|x| x.wrapping_add(k)).collect(),
            "Use zero-based even indices. Reduce the sums modulo 256.",
        ),
    };
    let source = format!(
        "let xs: Vec<u8> = vec!{xs:?};\nlet result: Vec<_> = xs.into_iter().{ops}.collect();\nprintln!(\"{{result:?}}\");"
    );
    task(
        "programming",
        "rust-iterators",
        format!(
            "In Rust 2024, what does the following code print? Reply with only the vector in Rust debug format, with one space after each comma and no trailing newline.\n{source}"
        ),
        format!("{result:?}"),
        why.into(),
        Rubric::Exact,
    )
}

fn instructions(level: u8, rng: &mut Stream, variant: Option<usize>) -> Task {
    let mut values: Vec<i32> = (0..(5 + 3 * level))
        .map(|_| rng.below(50) as i32 - 12)
        .collect();
    let min = rng.below(15) as i32;
    let parity = variant.map_or_else(|| rng.below(2), |x| x % 2) as i32;
    let ascending = variant.map_or_else(|| rng.below(2), |x| x / 2) == 1;
    let label = if parity == 0 { "even" } else { "odd" };
    let direction = if ascending { "ascending" } else { "descending" };
    let prompt = format!(
        "From {values:?} retain only {label} numbers strictly greater than {min}. Remove duplicates. Sort in {direction} order. Return a JSON object with exactly two keys: \"items\" for the resulting array and \"count\" for its length. No prose or markdown."
    );
    values.retain(|v| *v > min && v.rem_euclid(2) == parity);
    values.sort_unstable();
    values.dedup();
    if !ascending {
        values.reverse();
    }
    let reference = json!({"items":values, "count":values.len()}).to_string();
    task(
        "instructions",
        "json-constraints",
        prompt,
        reference,
        format!(
            "Apply parity and strict threshold before deduplication. The final {direction} list has {} items.",
            values.len()
        ),
        Rubric::JsonFields,
    )
}

fn registry(level: u8, rng: &mut Stream) -> Task {
    let n = match level {
        1 => 32,
        2 => 256,
        _ => 1200,
    };
    let mut links: Vec<usize> = (0..n).collect();
    rng.shuffle(&mut links);
    let values: Vec<_> = (0..n).map(|_| rng.below(900000) + 100000).collect();
    let mut rows: Vec<usize> = (0..n).collect();
    rng.shuffle(&mut rows);
    let mut prompt = String::from(
        "Fictional registry. The first table maps a unit to a vault. The second gives vault access numbers. Ignore unrelated entries.\nUnits\n",
    );
    for &i in &rows {
        let _ = writeln!(prompt, "unit-{i} -> vault-{}", links[i]);
    }
    rng.shuffle(&mut rows);
    prompt.push_str("Vaults\n");
    for &i in &rows {
        let _ = writeln!(prompt, "vault-{i} = {}", values[i]);
    }
    let unit = rng.below(n);
    let vault = links[unit];
    let _ = write!(
        prompt,
        "What is the access number for unit-{unit}? Return only its six digits."
    );
    task(
        "context",
        "two-hop-retrieval",
        prompt,
        values[vault].to_string(),
        format!(
            "unit-{unit} maps to vault-{vault}, whose entry gives {}.",
            values[vault]
        ),
        Rubric::Exact,
    )
}

fn policy(level: u8, rng: &mut Stream, writing: bool) -> Task {
    let tier = 1 + rng.below(4);
    let minimum = 1 + rng.below(4);
    let exception = rng.below(2) == 1;
    let hold = level >= 2 && rng.below(4) == 0;
    let waiver = level >= 3 && rng.below(2) == 1;
    let limit = 3 + rng.below(48);
    let requested = 1 + rng.below(60);
    let qualified = tier >= minimum || exception;
    let allowed = qualified && (!hold || waiver);
    let units = if allowed { requested.min(limit) } else { 0 };
    let policy = format!(
        "Use only this fictional guild's policy.\n[R1] A member qualifies if their tier is at least {minimum} or they have a sponsor.\n[R2] A hold blocks even a qualified member unless a waiver cancels the hold. A waiver never grants qualification.\n[R3] An unblocked qualified member receives the requested units up to a cap of {limit}. Everyone else receives zero.\nCase: tier {tier}, sponsor {exception}, hold {hold}, waiver {waiver}, {requested} units requested."
    );
    let rationale = format!(
        "R1 gives qualification={qualified}. Under R2 the effective hold is {}. R3 awards {units} units.",
        hold && !waiver
    );
    if writing {
        let reference = format!(
            "The member {} qualify under R1. The hold {} block authorization under R2. Under R3 the allocation is {units} units.",
            if qualified { "does" } else { "does not" },
            if hold && !waiver { "does" } else { "does not" }
        );
        task(
            "writing",
            "grounded-explanation",
            format!(
                "{policy}\nWrite a short explanation of the allocation, citing R1, R2 and R3. Do not invent other rules."
            ),
            reference,
            rationale,
            Rubric::Written {
                criteria: vec![
                    "Correctly explain qualification using R1 and the member's facts.".into(),
                    "Explain R2 and any hold or waiver accurately.".into(),
                    "State the correct allocation under R3 without unsupported claims.".into(),
                ],
            },
        )
    } else {
        task(
            "reasoning",
            "fictional-policy",
            format!(
                "{policy}\nReturn only a JSON object with the keys \"qualified\" (boolean under R1), \"allowed\" (boolean after R2), and \"units\" (integer)."
            ),
            json!({"qualified":qualified,"allowed":allowed,"units":units}).to_string(),
            rationale,
            Rubric::JsonFields,
        )
    }
}

/// Compute the reference forward in time. Tests reconstruct it from the prompt.
fn inventory(rng: &mut Stream, version: Version, expire: bool, reorder: bool) -> Task {
    let capacity = 40 + rng.below(31) as i32;
    let initial = 10 + rng.below(21) as i32;
    let arrivals: Vec<_> = (0..8).map(|_| rng.below(29) as i32).collect();
    let demand: Vec<_> = (0..8).map(|_| rng.below(34) as i32).collect();
    let (mut stock, mut lost, mut bonus) = (initial, 0, 0);
    let mut trace = Vec::new();
    for (day, (&delivery, &order)) in arrivals.iter().zip(&demand).enumerate() {
        stock = (stock + delivery + bonus).min(capacity);
        lost += (order - stock).max(0);
        stock = (stock - order).max(0);
        if expire && (day + 1) % 3 == 0 {
            stock -= stock / 2;
        }
        bonus = if reorder && stock < 12 { 10 } else { 0 };
        trace.push((stock, lost));
    }
    let rule = if expire {
        "Expiry: after serving demand on days 3 and 6 discard half the remaining inventory, rounding the discarded amount down."
    } else if reorder {
        "Replenishment: if closing inventory is below 12, add 10 bonus units to the next day's arrivals before applying capacity."
    } else {
        "Standard: carry all remaining inventory forward."
    };
    // Without the second sentence most models show their calculation.
    let form = match version {
        Version::One | Version::Two => " as a single decimal integer.",
        Version::Three => ". Reply with a single decimal integer, without any extra text.",
    };
    task(
        "math",
        "inventory-flow",
        format!(
            "A warehouse starts with {initial} units and capacity {capacity}. Days 1 through 8 have arrivals {arrivals:?} and demand {demand:?}. Each day receive arrivals, discard excess above capacity, then satisfy as much demand as possible. Unserved demand is lost. {rule} Report the sum of all lost units of demand over the eight days{form}"
        ),
        lost.to_string(),
        format!("Daily (closing inventory, cumulative unmet demand) pairs: {trace:?}."),
        Rubric::Exact,
    )
}
