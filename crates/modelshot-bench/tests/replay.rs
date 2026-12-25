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
        manifest: None,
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
    assert!(matches!(pack.validate(), Err(Error::Question(_, _))));
    pack.families[0].rubric = Rubric::Exact;
    pack.families[0].variants[1] = pack.families[0].variants[0].clone();
    assert!(pack.validate().is_err());
}

#[test]
fn rechecks_of_a_pack_with_other_seeds_ask_other_questions() {
    let family = |versions: usize| Family {
        category: "own".into(),
        skill: format!("skill-{versions}"),
        difficulty: 1,
        rubric: Rubric::Exact,
        variants: (1..=versions)
            .map(|n| Example {
                prompt: format!("What is {versions} plus {n}?"),
                reference: (versions + n).to_string(),
                rationale: "Addition.".into(),
            })
            .collect(),
    };
    let pack = |versions: &[usize]| Settings {
        pack: Some(Pack {
            manifest: None,
            name: "local".into(),
            version: "1".into(),
            families: versions.iter().copied().map(family).collect(),
        }),
        ..Default::default()
    };
    let fresh = |plan: &Plan| -> Vec<String> {
        let tasks = plan.tasks.iter().filter(|t| t.track == Track::Fresh);
        tasks.map(|t| t.prompt.clone()).collect()
    };
    let first = Plan::new(pack(&[3, 4, 5, 6]), 1, 1).unwrap();
    let mut asked = BTreeSet::new();
    for seed in 1..=20 {
        let next = first.recheck(seed).unwrap();
        next.validate().unwrap();
        assert_eq!(next, first.recheck(seed).unwrap());
        let prompts = fresh(&next);
        for (now, before) in prompts.iter().zip(fresh(&first)) {
            assert_ne!(*now, before);
        }
        asked.insert(prompts);
    }
    // Sixteen sets have no question of the first run in common.
    assert!(asked.len() >= 10, "only {} sets", asked.len());

    // With this many different lengths most seeds repeat some question.
    let many: Vec<usize> = (3..=20).collect();
    let mut plan = Plan::new(pack(&many), 1, 1).unwrap();
    for seed in 0..40 {
        plan = plan.recheck(seed).unwrap();
    }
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

#[test]
fn documented_pack_is_usable_and_ambiguous_reference_keys_are_rejected() {
    let mut pack: Pack =
        serde_json::from_str(include_str!("../../../examples/dispatch.json")).unwrap();
    pack.validate().unwrap();
    let mut routes = BTreeSet::new();
    for variant in &pack.families[0].variants {
        let answer = json_object(&variant.reference).unwrap();
        routes.insert(answer["route"].as_str().unwrap().to_string());
        let north = if variant.prompt.contains("Rush hour is true") {
            18
        } else {
            11
        };
        let south = if variant.prompt.contains("Permit present = true") {
            12
        } else {
            15
        };
        let closed = variant
            .prompt
            .split_once("The ")
            .unwrap()
            .1
            .split_once(" route")
            .unwrap()
            .0;
        let mut open = [(north, "north"), (south, "south"), (14, "direct")];
        open.sort_unstable();
        let (duration, winner) = open.into_iter().find(|(_, name)| *name != closed).unwrap();
        assert_eq!(answer["route"], winner);
        assert_eq!(answer["minutes"], duration);
    }
    assert_eq!(routes.len(), 3);
    pack.families[0].variants[0].reference = r#"{"route":"direct","duration":14}"#.into();
    assert!(
        matches!(pack.validate(), Err(Error::Question(which, what)) if which == "1" && what.contains("same field names"))
    );
    assert!(
        Plan::new(
            Settings {
                pack: Some(pack.clone()),
                ..Default::default()
            },
            45,
            1
        )
        .is_err()
    );
    pack.families[0].variants[0].reference = r#"{"route":"direct","route":"north"}"#.into();
    assert!(pack.validate().is_err());
}

#[test]
fn generator_v1_plan_has_a_stable_cross_platform_digest() {
    use sha2::{Digest, Sha256};
    let plan: Plan = serde_json::from_str(include_str!("legacy-plan.json")).unwrap();
    plan.validate().unwrap();
    assert_eq!(plan.recheck(100).unwrap().generator, "modelshot/1");
    let hash = Sha256::digest(serde_json::to_vec(&plan).unwrap());
    // Changing this contract requires retaining the old generator for import.
    assert_eq!(
        format!("{hash:x}"),
        "0a364f0b51d91a87f72ec7f0c4657079221b551a82c59aa5488c084b6df275e7"
    );
}

#[test]
fn generator_v2_plan_keeps_its_digest_and_its_wording() {
    use sha2::{Digest, Sha256};
    const OLD: &str = "over the eight days as a single decimal integer.";
    const NEW: &str =
        "over the eight days. Reply with a single decimal integer, without any extra text.";
    let settings = Settings {
        preset: Preset::Thorough,
        repository: true,
        code: true,
        ..Default::default()
    };
    let inventory = |plan: &Plan, end: &str| {
        let tasks = plan.tasks.iter().filter(|t| t.skill == "inventory-flow");
        assert!(tasks.clone().count() > 0);
        assert!(tasks.clone().all(|t| t.prompt.ends_with(end)));
    };
    let mut plan = Plan::new(settings, 7, 1).unwrap();
    assert_eq!(plan.generator, "modelshot/3+repository/1");
    inventory(&plan, NEW);
    plan.generator = "modelshot/2+repository/1".into();
    assert!(plan.validate().is_err());
    for task in &mut plan.tasks {
        task.prompt = task.prompt.replace(NEW, OLD);
    }
    plan.validate().unwrap();
    // Made by the last commit whose generator was version 2.
    let hash = Sha256::digest(serde_json::to_vec(&plan).unwrap());
    assert_eq!(
        format!("{hash:x}"),
        "eaf88a3e898884303d145ca3ae5b1121502e127626dc485de680727a4ab83f81"
    );
    let next = plan.recheck(100).unwrap();
    assert_eq!(next.generator, plan.generator);
    inventory(&next, OLD);
}

#[test]
fn mixed_quick_covers_every_level_and_rechecks_preserve_the_design() {
    for seed in 0..15 {
        let plan = Plan::new(Settings::default(), seed, 1).unwrap();
        assert_eq!(plan.generator, "modelshot/3");
        for track in plan.tasks.as_chunks::<6>().0 {
            for level in 1..=3 {
                assert_eq!(track.iter().filter(|t| t.difficulty == level).count(), 2);
            }
        }
        let plan = Plan::new(
            Settings {
                preset: Preset::Thorough,
                ..Default::default()
            },
            seed,
            1,
        )
        .unwrap();
        let other = plan.recheck(1337).unwrap();
        assert_eq!(plan.fresh_mix(), other.fresh_mix());
    }
}

#[test]
fn a_question_that_cannot_be_used_is_named_with_what_is_wrong() {
    let dispatch: Pack =
        serde_json::from_str(include_str!("../../../examples/dispatch.json")).unwrap();
    let told = |change: fn(&mut Family)| {
        let mut pack = dispatch.clone();
        change(pack.families.last_mut().unwrap());
        pack.validate().unwrap_err().to_string()
    };
    // Without an ID it is known by its place.
    let place = format!("invalid benchmark: question {}: ", dispatch.families.len());
    for (message, what) in [
        (told(|f| f.category = "two words".into()), "the category"),
        (told(|f| f.skill.clear()), "the skill"),
        (told(|f| f.difficulty = 4), "difficulty must be 1, 2 or 3"),
        (told(|f| f.variants.truncate(2)), "3 to 128 variants"),
    ] {
        assert!(message.starts_with(&place), "{message}");
        assert!(message.contains(what), "{message}");
    }
    let mut fixed: Pack =
        serde_json::from_str(include_str!("../../../examples/bbeh-30.modelshot-pack")).unwrap();
    let last = fixed.families.last_mut().unwrap();
    last.variants.push(last.variants[0].clone());
    let message = fixed.seal().unwrap_err().to_string();
    let id = fixed.manifest.unwrap().ids.pop().unwrap();
    assert!(message.contains(&format!("question {id}: ")), "{message}");
    assert!(message.contains("exactly 1 variant"), "{message}");
}

#[test]
fn a_new_benchmark_has_short_answers_that_a_reply_can_match() {
    let mut pack: Pack =
        serde_json::from_str(include_str!("../../../examples/bbeh-30.modelshot-pack")).unwrap();
    pack.families.truncate(2);
    pack.manifest.as_mut().unwrap().ids.truncate(2);
    let answer = |pack: &mut Pack, text: &str| {
        let family = &mut pack.families[1];
        family.rubric = Rubric::ShortV1;
        family.variants[0].reference = text.into();
        pack.seal()
    };
    for (text, what) in [
        ("Paris\nLyon", "one line"),
        (&*"word ".repeat(101), "up to 500 characters"),
        ("1,234", "can mean thousands or decimals"),
        ("The answer is 42", "no reply could match"),
    ] {
        let message = answer(&mut pack, text).unwrap_err().to_string();
        assert!(message.contains(what), "{message}");
    }
    answer(&mut pack, "1234").unwrap();
    let settings = Settings {
        pack: Some(pack.clone()),
        ..Default::default()
    };
    let mut plan = Plan::new(settings, 0, 1).unwrap();
    // A saved plan stays readable, whatever a new benchmark is refused for.
    answer(&mut pack, "1,234").unwrap_err();
    plan.tasks[1].reference = "1,234".into();
    plan.settings.pack = Some(pack.clone());
    plan.validate().unwrap();
    assert!(Plan::new(plan.settings, 0, 1).is_err());
}

#[test]
fn a_later_schema_needs_a_newer_version() {
    let mut pack: Pack =
        serde_json::from_str(include_str!("../../../examples/bbeh-30.modelshot-pack")).unwrap();
    pack.validate().unwrap();
    for (schema, error) in [(2, true), (0, false)] {
        pack.manifest.as_mut().unwrap().schema = schema;
        assert_eq!(pack.validate() == Err(Error::Version), error, "{schema}");
    }
}
