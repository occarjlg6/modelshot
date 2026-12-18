//! Solve public prompts as an independent reader. These tests avoid using
//! generator state, hidden record fields or compilation of generated text.
use modelshot_bench::{Plan, Settings, Task};
use serde_json::{Value, json};
use std::collections::BTreeSet;

fn values(prompt: &str) -> Vec<i32> {
    let list = prompt.split_once('[').unwrap().1.split_once(']').unwrap().0;
    list.split(',').map(|s| s.trim().parse().unwrap()).collect()
}

fn integer_after(prompt: &str, marker: &str) -> i32 {
    prompt
        .split_once(marker)
        .unwrap()
        .1
        .split(|c: char| !c.is_ascii_digit() && c != '-')
        .next()
        .unwrap()
        .parse()
        .unwrap()
}

fn math(prompt: &str) -> i32 {
    if prompt.starts_with("Solve ") {
        let factor = integer_after(prompt, "Solve ");
        let shift = integer_after(prompt, "x + (");
        let delta = integer_after(prompt, " - (");
        let rhs = integer_after(prompt, " = ");
        let dividend = rhs + delta;
        assert_eq!(dividend % factor, 0);
        return dividend / factor - shift;
    }
    let mut xs = values(prompt);
    if prompt.contains("median") {
        let mid = xs.len() / 2;
        return *xs.select_nth_unstable(mid).1;
    }
    let m = integer_after(prompt, "divisible by ");
    let mut pairs = 0;
    for (i, x) in xs.iter().enumerate() {
        for y in &xs[i + 1..] {
            pairs += i32::from((x + y) % m == 0);
        }
    }
    pairs
}

fn trace(prompt: &str) -> String {
    let code = prompt.split_once("vec!").unwrap().1;
    let input = values(code);
    let k = integer_after(code, "_add(");
    let mut output = Vec::new();
    if code.contains("saturating_add") {
        for i in (0..input.len() - 1).rev() {
            output.push((input[i] + k).clamp(0, 255));
        }
    } else if code.contains("wrapping_add") {
        for i in (0..input.len()).step_by(2) {
            output.push((input[i] + k) % 256);
        }
    } else {
        let n = integer_after(code, "take(") as usize;
        let take_first = code.contains("into_iter().take");
        for (i, x) in input.into_iter().enumerate() {
            if (if take_first { i } else { output.len() }) >= n {
                break;
            }
            if x + k < 256 {
                output.push(x + k);
            }
        }
    }
    format!("{output:?}")
}

fn field(text: &str, name: &str) -> bool {
    text.split_once(name).unwrap().1.starts_with("true")
}

fn policy(task: &Task) {
    let s = &task.prompt;
    let case = s.split_once("Case: ").unwrap().1;
    let qualifies =
        field(case, "sponsor ") || integer_after(case, "tier ") >= integer_after(s, "at least ");
    let blocked = field(case, "hold ") && !field(case, "waiver ");
    let units = if blocked || !qualifies {
        0
    } else {
        let request = case
            .split_once(" units requested")
            .unwrap()
            .0
            .rsplit_once(", ")
            .unwrap()
            .1
            .parse::<i32>()
            .unwrap();
        request.min(integer_after(s, "cap of "))
    };
    if task.category == "writing" {
        assert!(
            task.reference
                .contains(&format!("allocation is {units} units."))
        );
        assert_eq!(task.reference.contains("does not qualify"), !qualifies);
        assert_eq!(task.reference.contains("does not block"), !blocked);
    } else {
        assert_eq!(
            serde_json::from_str::<Value>(&task.reference).unwrap(),
            json!({"qualified":qualifies,"allowed":qualifies&&!blocked,"units":units})
        );
    }
}

fn instruction(prompt: &str) -> Value {
    let min = integer_after(prompt, "greater than ");
    let even = prompt.contains("only even");
    let values: BTreeSet<_> = values(prompt)
        .into_iter()
        .filter(|x| *x > min && (*x % 2 == 0) == even)
        .collect();
    let mut items: Vec<_> = values.into_iter().collect();
    if prompt.contains("descending") {
        items.reverse();
    }
    json!({"count":items.len(),"items":items})
}

fn context(prompt: &str) -> &str {
    let query = prompt
        .lines()
        .last()
        .unwrap()
        .split_once("for ")
        .unwrap()
        .1
        .split_once('?')
        .unwrap()
        .0;
    let lookup = |pattern: &str| {
        let mut matches = prompt.lines().filter_map(|line| line.strip_prefix(pattern));
        let answer = matches.next().unwrap();
        assert!(matches.next().is_none());
        answer
    };
    let vault = lookup(&format!("{query} -> "));
    lookup(&format!("{vault} = "))
}

#[test]
fn public_rules_reconstruct_references_at_every_design_level() {
    for level in 1..=3 {
        for seed in 0..16 {
            let plan = Plan::new(
                Settings {
                    difficulty: Some(level),
                    writing: true,
                    ..Default::default()
                },
                seed,
                1,
            )
            .unwrap();
            for task in plan.tasks {
                let p = task.prompt.as_str();
                match task.skill.as_str() {
                    "inventory-flow" => {
                        let mut stock = integer_after(p, "starts with ");
                        let cap = integer_after(p, "capacity ");
                        let orders = values(p.split_once("and demand ").unwrap().1);
                        let mut supplied = 0;
                        for (day, delivery) in values(p).into_iter().enumerate() {
                            if day > 0 && stock < 12 && p.contains("Replenishment:") {
                                stock += 10;
                            }
                            stock = (stock + delivery).min(cap);
                            let sold = orders[day].min(stock);
                            supplied += sold;
                            stock -= sold;
                            if p.contains("Expiry:") && matches!(day, 2 | 5) {
                                stock = (stock + 1) / 2;
                            }
                        }
                        assert_eq!(
                            (orders.iter().sum::<i32>() - supplied).to_string(),
                            task.reference
                        );
                    }
                    "integer-reasoning" => assert_eq!(math(p).to_string(), task.reference),
                    "rust-iterators" => assert_eq!(trace(p), task.reference),
                    "fictional-policy" | "grounded-explanation" => policy(&task),
                    "json-constraints" => assert_eq!(
                        instruction(p),
                        serde_json::from_str::<Value>(&task.reference).unwrap()
                    ),
                    "two-hop-retrieval" => assert_eq!(context(p), task.reference),
                    "precedence" => {} // independently solved by replay.rs
                    _ => panic!("Missing reference check for {}", task.skill),
                }
            }
        }
    }
}
