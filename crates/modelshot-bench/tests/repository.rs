use modelshot_bench::{Error, Plan, Settings};
use serde_json::{Value, json};
use std::collections::BTreeSet;

// Reconstruct both traces from the visible repository and its reproduction.
// This test has no access to the private generator structs or trace code.
fn trace(text: &str, window: &str, load: &str) -> (Vec<usize>, u16) {
    let line = text
        .lines()
        .find_map(|s| s.strip_prefix("route(&"))
        .unwrap();
    let (jobs, tail) = line.split_once("], ").unwrap();
    let jobs: Vec<(u16, u16, bool)> =
        serde_json::from_str(&format!("{jobs}]").replace('(', "[").replace(')', "]")).unwrap();
    let (limit, space) = tail.trim_end_matches(')').split_once(", ").unwrap();
    let limit: u16 = limit.parse().unwrap();
    let mut free: u16 = space.parse().unwrap();
    let mut order: Vec<_> = jobs.into_iter().enumerate().collect();
    if text.contains(".enumerate().rev()") {
        order.reverse();
    }
    let mut ids = Vec::new();
    for (i, (age, size, priority)) in order {
        let eligible = match window {
            "age > limit" => age > limit,
            "age < limit" => age < limit,
            "age >= limit" => age >= limit,
            "age <= limit" => age <= limit,
            _ => panic!("unknown age requirement"),
        };
        if !eligible {
            continue;
        }
        let weight = match (priority, load) {
            (false, _) => size,
            (_, "size + 2") => size + 2,
            (_, "size * 2") => size + size,
            (_, "size - 1") => size - 1,
            (_, "size.div_ceil(2)") => size / 2 + size % 2,
            _ => panic!("unknown priority rule"),
        };
        if weight <= free {
            free -= weight;
            ids.push(i);
        } else if text.contains("if n > free { break; }") {
            break;
        }
    }
    (ids, free)
}

#[test]
fn repository_reference_matches_both_versions_of_the_public_program() {
    let mut edits = BTreeSet::new();
    let mut traversals = BTreeSet::new();
    for level in 1..=3 {
        for seed in 0..32 {
            let plan = Plan::new(
                Settings {
                    repository: true,
                    difficulty: Some(level),
                    ..Default::default()
                },
                seed,
                1,
            )
            .unwrap();
            for task in plan
                .tasks
                .iter()
                .filter(|t| t.skill == "rust-repository-repair")
            {
                let p = task.prompt.as_str();
                let window = [
                    ("strictly below", "age < limit"),
                    ("at most", "age <= limit"),
                    ("strictly above", "age > limit"),
                    ("at least", "age >= limit"),
                ]
                .into_iter()
                .find(|(s, _)| p.contains(s))
                .unwrap()
                .1;
                let load = [
                    ("twice", "size * 2"),
                    ("plus two", "size + 2"),
                    ("rounded up", "size.div_ceil(2)"),
                    ("one unit less", "size - 1"),
                ]
                .into_iter()
                .find(|(s, _)| p.contains(s))
                .unwrap()
                .1;
                let old: Vec<_> = p
                    .lines()
                    .filter_map(|s| s.trim().strip_suffix(" // FIX"))
                    .collect();
                assert_eq!(old.len(), 2);
                assert_ne!(old[0], window);
                assert_ne!(old[1], load);
                let before = trace(p, old[0], old[1]).0;
                let (after, free) = trace(p, window, load);
                assert_eq!(
                    serde_json::from_str::<Value>(&task.reference).unwrap(),
                    json!({"window":window,"load":load,"before":before,"after":after,"free":free})
                );
                edits.insert((window, load));
                traversals.insert((p.contains(".rev()"), p.contains("break;")));
            }
        }
    }
    assert_eq!(edits.len(), 16);
    assert_eq!(traversals.len(), 4);
}

#[test]
fn optional_repository_suite_preserves_earlier_slots_and_checks_its_own_version() {
    for code in [false, true] {
        for writing in [false, true] {
            let settings = Settings {
                code,
                writing,
                ..Default::default()
            };
            let old = Plan::new(settings.clone(), 42, 1).unwrap();
            let mut extended = Plan::new(
                Settings {
                    repository: true,
                    ..settings
                },
                42,
                1,
            )
            .unwrap();
            assert_eq!(extended.requests(), old.requests() + 2);
            for task in &old.tasks {
                assert!(extended.tasks.contains(task));
            }
            let again = extended.recheck(43).unwrap();
            assert_eq!(
                extended.tasks[6 + usize::from(code) + usize::from(writing)],
                again.tasks[6 + usize::from(code) + usize::from(writing)]
            );
            assert_ne!(extended.tasks.last(), again.tasks.last());
            extended.generator = old.generator;
            assert_eq!(extended.validate(), Err(Error::Version));
        }
    }
}
