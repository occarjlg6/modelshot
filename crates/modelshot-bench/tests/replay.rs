use modelshot_bench::*;
use std::collections::BTreeSet;

#[test]
fn repeatable_instances_matched_fresh_families() {
    for seed in [0, 1, 42, 100, u64::MAX] {
        for preset in [Preset::Quick, Preset::Standard, Preset::Thorough] {
            let settings = Settings {
                preset,
                writing: true,
                code: true,
                ..Default::default()
            };
            let first = Plan::new(settings.clone(), seed, 3).unwrap();
            assert_eq!(first, Plan::new(settings, seed, 3).unwrap());
            assert_eq!(first.requests(), (preset.per_track() + 2) * 2 * 3);
            let second = first.recheck(first.fresh_seed).unwrap();
            second.validate().unwrap();
            let prompts = first
                .tasks
                .iter()
                .map(|t| &t.prompt)
                .collect::<BTreeSet<_>>();
            assert_eq!(prompts.len(), first.tasks.len());
            for (a, b) in first.tasks.iter().zip(&second.tasks) {
                assert_eq!(
                    (&a.category, &a.skill, a.difficulty),
                    (&b.category, &b.skill, b.difficulty)
                );
                match a.track {
                    Track::Replay => assert_eq!(a, b),
                    Track::Fresh => assert!(!prompts.contains(&b.prompt)),
                }
                assert!(a.prompt.len() <= MAX_PROMPT);
                assert!(!a.reference.is_empty());
            }
        }
    }
}

#[test]
fn reject_tampered_and_invalid_plans() {
    let mut plan = Plan::new(Settings::default(), 42, 1).unwrap();
    plan.tasks[3].reference.push('!');
    assert_eq!(plan.validate(), Err(Error::Mismatch));
    for n in [0, MAX_REPEATS + 1] {
        assert_eq!(Plan::new(Settings::default(), 0, n), Err(Error::Settings));
    }
}

#[test]
fn data_pack_rotates_fresh_prompt_and_validates_references() {
    let mut pack = Pack {
        name: "local".into(),
        version: "2".into(),
        families: vec![Family {
            category: "legal".into(),
            skill: "expiry".into(),
            difficulty: 2,
            rubric: Rubric::Exact,
            variants: (1..=3)
                .map(|i| Example {
                    prompt: format!("A permit lasts {i} days. How many days does it last?"),
                    reference: i.to_string(),
                    rationale: "Use stated duration.".into(),
                })
                .collect(),
        }],
    };
    let settings = Settings {
        pack: Some(pack.clone()),
        ..Default::default()
    };
    let first = Plan::new(settings, 42, 1).unwrap();
    let next = first.recheck(first.fresh_seed).unwrap();
    assert_eq!(next.tasks[0], first.tasks[0]);
    assert_ne!(next.tasks[1], first.tasks[1]);
    pack.families[0].rubric = Rubric::JsonFields;
    assert!(matches!(pack.validate(), Err(Error::Pack(_))));
    pack.families[0].rubric = Rubric::Exact;
    pack.families[0].variants[1] = pack.families[0].variants[0].clone();
    assert!(pack.validate().is_err());
}

/// Independent exhaustive solver for all low-difficulty order prompts.
#[test]
fn public_order_constraints_have_a_unique_solution() {
    fn solve(xs: &mut [u8], at: usize, clues: &[&str], out: &mut Vec<String>) {
        if at == xs.len() {
            let order = std::str::from_utf8(xs).unwrap();
            let valid = clues.iter().all(|clue| {
                let mut words = clue.trim_end_matches('.').split_whitespace();
                let a = order.find(words.next().unwrap()).unwrap();
                let b = order.find(words.next_back().unwrap()).unwrap();
                match words.collect::<Vec<_>>().as_slice() {
                    ["precedes"] => a < b,
                    ["comes", "after"] => a > b,
                    ["immediately", "follows"] => a == b + 1,
                    ["is", "not", "adjacent", "to"] => a.abs_diff(b) > 1,
                    _ => false,
                }
            });
            if valid {
                out.push(order.to_owned());
            }
        } else {
            for j in at..xs.len() {
                xs.swap(at, j);
                solve(xs, at + 1, clues, out);
                xs.swap(at, j);
            }
        }
    }
    for seed in 0..50 {
        let p = Plan::new(Settings::default(), seed, 1).unwrap();
        for t in p.tasks.iter().filter(|t| t.skill == "precedence") {
            let mut lines = t.prompt.lines();
            let mut letters = lines
                .next()
                .unwrap()
                .split_whitespace()
                .nth(3)
                .unwrap()
                .as_bytes()
                .to_vec();
            let mut solutions = vec![];
            solve(&mut letters, 0, &lines.collect::<Vec<_>>(), &mut solutions);
            assert_eq!(solutions, [t.reference.as_str()]);
        }
    }
}
