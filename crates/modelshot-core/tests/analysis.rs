use modelshot_core::{
    analysis::*,
    bench::{Plan, Rubric, Settings, Task, Track},
    study::*,
};

fn capture(plan: Plan, bad: bool) -> Record {
    let mut observations = Vec::new();
    for (i, t) in plan.tasks.iter().enumerate() {
        for attempt in 1..=plan.repeats {
            let answer = if bad && t.track == Track::Replay && attempt == 1 {
                if i == 0 {
                    Response::unavailable(Status::Timeout)
                } else {
                    Response::answer("wrong".into())
                }
            } else {
                Response::answer(t.reference.clone())
            };
            observations.push(Observation::new(t, attempt, answer, None).unwrap());
        }
    }
    Record::new(
        Model::new(Provider::Manual, "external".into()),
        plan,
        None,
        observations,
    )
    .unwrap()
}

#[test]
fn paired_statistics_are_per_challenge_even_with_repetitions() {
    for repeats in [1, 3] {
        let plan = Plan::new(Settings::default(), 91, repeats).unwrap();
        let other = plan.recheck(785).unwrap();
        let a = capture(plan, false);
        let b = capture(other, true);
        let report = compare(&a, &b, None, 0.05).unwrap();
        assert_eq!(report.paired.len(), 6);
        assert!(report.paired.iter().all(|p| p.id.starts_with("replay-")));
        let primary = &report.groups[0];
        assert_eq!(primary.tasks, 6);
        if repeats == 1 {
            assert_eq!(primary.exact_p, Some(0.0625));
            assert_eq!(primary.usable, 5);
            assert_eq!(primary.newly_failed, Some(5));
        } else {
            assert!(primary.exact_p.is_none());
            assert_eq!(primary.usable, 6);
            assert_eq!(report.paired[0].matched_attempts, 2);
        }
        let fresh = report
            .groups
            .iter()
            .find(|g| g.category.is_none() && g.track == Track::Fresh)
            .unwrap();
        assert_eq!(fresh.before, fresh.after);
        assert_eq!(fresh.effect, Some(0.0));
        assert!(fresh.exact_p.is_none());
        // The gap between the tracks moves by chance, so it is shown and is no warning.
        assert!(!report.warnings.iter().any(|w| w.contains("diverged")));
        let summary = summarize(&b, None);
        assert_eq!(summary.operations.status.get(&Status::Timeout), Some(&1));
        assert_eq!(summary.operations.known_usd, None);
    }
}

#[test]
fn descriptive_trends_measure_steps_and_slopes() {
    let slow = trend(&[0.95, 0.92, 0.89, 0.86]).unwrap();
    assert!((slow.slope_per_run + 0.03).abs() < 1e-12);
    let sudden = trend(&[0.95, 0.96, 0.71, 0.71]).unwrap();
    assert!((sudden.largest_step + 0.25).abs() < 1e-12);
    assert_eq!(sudden.step_to_index, 2);
}

#[test]
fn a_constant_history_has_no_step() {
    for value in [0.0, 0.1, 0.33, 1.0] {
        let signal = trend(&[value; 17]).unwrap();
        assert_eq!(signal.slope_per_run, 0.0);
        assert_eq!((signal.largest_step, signal.max_drawdown), (0.0, 0.0));
    }
}

#[test]
fn reject_mismatched_seeds_and_mark_shared_fresh_prompts() {
    let a = capture(Plan::new(Settings::default(), 1, 1).unwrap(), false);
    let b = capture(Plan::new(Settings::default(), 2, 1).unwrap(), true);
    assert!(compare(&a, &b, None, 0.05).is_err());
    assert!(
        compare(&a, &a, None, 0.05)
            .unwrap()
            .warnings
            .iter()
            .any(|w| w.contains("overlap"))
    );
}

#[test]
fn evaluation_methods_do_not_silently_change_the_fresh_estimand() {
    let a = capture(Plan::new(Settings::default(), 42, 1).unwrap(), false);
    let b = capture(a.run().plan.recheck(43).unwrap(), false);
    let reviewed = b
        .review(
            "fresh-001",
            1,
            Review {
                reviewer: "fixture".into(),
                recorded_ms: 200,
                judge: None,
                verdict: Verdict {
                    marks: vec![Mark {
                        pass: false,
                        evidence: "Reviewer disagreement".into(),
                    }],
                },
            },
        )
        .unwrap();
    let result = compare(&a, &reviewed, None, 0.05).unwrap();
    let fresh = |result: &Comparison| {
        result
            .groups
            .iter()
            .find(|g| g.category.is_none() && g.track == Track::Fresh)
            .unwrap()
            .usable
    };
    assert_eq!(fresh(&result), 5);
    assert!(
        result
            .warnings
            .iter()
            .any(|w| w.contains("mixed grading methods"))
    );
    let filtered = compare(&a, &reviewed, Some(Method::Deterministic), 0.05).unwrap();
    assert_eq!(fresh(&filtered), 6);
}

#[test]
fn a_calibration_takes_snapshots_from_before_the_quantization_was_recorded() {
    let run = |seed, level: Option<&str>| {
        let plan = Plan::new(Settings::default(), seed, 1).unwrap();
        let row = |task: &Task| {
            let mut answer = Response::answer(task.reference.clone());
            answer.local_digest = Some(format!("sha256:{}", "a".repeat(64)));
            answer.quantization = level.map(str::to_owned);
            Observation::new(task, 1, answer, None).unwrap()
        };
        let rows = plan.tasks.iter().map(row).collect();
        let model = Model::new(Provider::Ollama, "local".into());
        Record::new(model, plan, None, rows).unwrap()
    };
    let mut group = Calibration::new(&run(1, None), Method::Deterministic).unwrap();
    group.add(&run(2, Some("Q4_K_M"))).unwrap();
}

#[test]
fn fresh_calibration_counts_prompts_once_and_preserves_partial_coverage() {
    fn trial(seed: u64, version: &str, mixed: bool) -> Record {
        let plan = Plan::new(Settings::default(), seed, 3).unwrap();
        let mut observations = Vec::new();
        for t in &plan.tasks {
            for attempt in 1..=plan.repeats {
                let mut answer = match attempt {
                    1 => Response::unavailable(Status::Timeout),
                    2 if seed.is_multiple_of(2) => Response::answer("wrong".into()),
                    _ => Response::answer(t.reference.clone()),
                };
                if attempt > 1 {
                    answer.model_version = Some(
                        if mixed && attempt == 2 {
                            "mixed"
                        } else {
                            version
                        }
                        .into(),
                    );
                }
                observations.push(Observation::new(t, attempt, answer, None).unwrap());
            }
        }
        Record::new(
            Model::new(Provider::Manual, "external".into()),
            plan,
            None,
            observations,
        )
        .unwrap()
    }
    let one = trial(0, "v1", false);
    let mut group = Calibration::new(&one, Method::Deterministic).unwrap();
    group.add(&one.regrade().unwrap()).unwrap();
    for seed in 1..12 {
        group.add(&trial(seed, "v1", false)).unwrap();
    }
    assert!(matches!(
        group.add(&trial(10, "v2", false)),
        Err(CalibrationError::Mismatch)
    ));
    assert!(matches!(
        group.add(&trial(10, "v1", true)),
        Err(CalibrationError::Mixed)
    ));
    let report = group.finish();
    assert_eq!(report.levels.len(), 6);
    assert!(report.duplicates >= 6);
    let math = report
        .levels
        .iter()
        .find(|row| row.category == "math")
        .unwrap();
    assert_eq!(math.graded_tasks, 12);
    assert_eq!(math.mean, Some(0.75));
    assert_eq!(math.pass_rate, Some(0.75));
    assert!(
        math.items
            .iter()
            .all(|i| i.graded == 2 && i.attempts == 3 && i.task == "fresh-002")
    );
    assert!(math.interval.is_some());
    let human = Calibration::new(&one, Method::Human).unwrap().finish();
    assert!(
        human
            .levels
            .iter()
            .all(|level| level.mean.is_none() && level.interval.is_none())
    );
}
#[test]
fn dip_and_recovery_shows_drawdown_despite_a_flat_slope() {
    let t = trend(&[1., 0.96, 0.92, 0.96, 1.]).unwrap();
    assert!(t.slope_per_run.abs() < 1e-12);
    assert!((t.max_drawdown - 0.08).abs() < 1e-12);
}

#[test]
fn coverage_counts_attempts_but_an_outage_never_changes_identity_or_counts_as_wrong() {
    let plan = Plan::new(Settings::default(), 11, 3).unwrap();
    let make = |plan: Plan, version: Option<&str>, missing: bool| {
        let mut obs = vec![];
        for t in &plan.tasks {
            for attempt in 1..=plan.repeats {
                let mut r = if missing && attempt != 1 {
                    Response::unavailable(Status::Timeout)
                } else {
                    Response::answer(t.reference.clone())
                };
                if r.status == Status::Complete {
                    r.model_version = version.map(str::to_string);
                    r.returned_model = Some("stable".into());
                }
                obs.push(Observation::new(t, attempt, r, None).unwrap());
            }
        }
        Record::new(
            Model::new(Provider::Manual, "external".into()),
            plan,
            None,
            obs,
        )
        .unwrap()
    };
    let a = make(plan.clone(), Some("1"), false);
    for version in [Some("1"), None, Some("2")] {
        let b = make(plan.recheck(33).unwrap(), version, true);
        let s = summarize(&b, None);
        assert_eq!(s.operations.identities.len(), 1);
        assert_eq!(
            s.coverage(),
            Coverage {
                graded: 12,
                total: 36,
                ..Coverage::default()
            }
        );
        let c = compare(&a, &b, None, 0.05).unwrap();
        assert_eq!(
            c.configuration_changes
                .iter()
                .any(|m| m.contains("identity")),
            version == Some("2")
        );
        let replay = &c.groups[0];
        assert_eq!(replay.usable, 6);
        assert_eq!(replay.after, Some(1.0));
        assert_eq!(replay.matched_attempts, Some(6));
        assert_eq!(replay.before_coverage.graded, 18);
        assert_eq!(replay.after_coverage.graded, 6);
        assert!(c.paired.iter().all(|p| p.lost_attempts == [2, 3]));
        assert!(
            c.groups
                .iter()
                .filter(|g| g.track == Track::Fresh)
                .all(|g| g.interval_reason.is_some())
        );
    }
}

#[test]
fn format_diagnostic_is_separate_from_scoring() {
    let first = capture(Plan::new(Settings::default(), 49, 1).unwrap(), false);
    let plan = first.run().plan.recheck(89).unwrap();
    let items = plan
        .tasks
        .iter()
        .map(|t| {
            let response = Response::answer(format!(
                "\x60\x60\x60json\r\n{}\r\n\x60\x60\x60\n",
                t.reference
            ));
            let o = Observation::new(t, 1, response, None).unwrap();
            assert!(o.format_only(t, None));
            assert_eq!(o.original.passed(), Some(false));
            o
        })
        .collect();
    let second = Record::new(
        first.run().model.clone(),
        plan,
        Some(first.id().to_owned()),
        items,
    )
    .unwrap();
    let result = compare(&first, &second, None, 0.05).unwrap();
    assert!(
        result
            .warnings
            .iter()
            .any(|w| w.contains("Most replay drops are format-only"))
    );
    // Every point was lost and no answer got worse.
    assert!(result.paired.iter().all(|pair| pair.format_only));
    let replay = &result.groups[0];
    assert_eq!(
        (replay.newly_failed, replay.failed_by_format),
        (Some(6), Some(6))
    );
    let content = replay.content.unwrap();
    assert_eq!((content.before, content.after, content.matched), (6, 6, 6));
    assert!(content.differs);
    // The other way round nothing was lost.
    let back = compare(&second, &first, None, 0.05).unwrap();
    assert!(!back.paired.iter().any(|pair| pair.format_only));
    assert_eq!(result.groups[0].after_coverage.format_only, 6);
    assert_eq!(result.groups[0].after, Some(0.0));
    assert_eq!(summarize(&second, None).coverage().format_only, 12);
    assert!(
        compare(&second, &first, None, 0.05)
            .unwrap()
            .warnings
            .iter()
            .any(|w| w.contains("Reversed lineage"))
    );
    assert!(
        compare(&first, &first, None, 0.05)
            .unwrap()
            .warnings
            .iter()
            .any(|w| w.contains("Self-comparison"))
    );
}

/// Twelve answers of a model that is no simulation. The first `wrong` are
/// wrong and the next `wrapped` are right in the wrong format.
fn answered(parent: Option<&Record>, wrong: usize, wrapped: usize) -> Record {
    let plan = match parent {
        Some(parent) => parent.run().plan.recheck(89).unwrap(),
        None => Plan::new(Settings::default(), 49, 1).unwrap(),
    };
    let answers = plan.tasks.iter().enumerate().map(|(i, t)| {
        let text = match i {
            _ if i < wrong => "nothing".into(),
            _ if i < wrong + wrapped => format!("The answer is: {}", t.reference),
            _ => t.reference.clone(),
        };
        Observation::new(t, 1, Response::answer(text), None).unwrap()
    });
    let answers = answers.collect();
    let model = Model::new(Provider::Openai, "one".into());
    Record::new(model, plan, parent.map(|p| p.id().into()), answers).unwrap()
}

#[test]
fn questions_are_too_easy_by_their_content_and_only_with_enough_real_answers() {
    // 11 of 12 are 92% and 10 of 12 are 83%.
    for (wrong, wrapped, easy) in [(0, 0, true), (1, 0, true), (2, 0, false), (1, 9, true)] {
        let run = answered(None, wrong, wrapped);
        assert_eq!(too_easy(&run, None), easy, "{wrong} {wrapped}");
    }
    let first = answered(None, 0, 0);
    // A simulation is always perfect.
    let mut run = first.run().clone();
    run.model = Model::new(Provider::Mock, "perfect".into());
    let answers = run.observations.clone();
    let simulated = Record::new(run.model, run.plan, None, answers).unwrap();
    assert!(!too_easy(&simulated, None));
    // Nobody graded these by hand.
    assert!(!too_easy(&first, Some(Method::Human)));
    // A second run that falls shows that there was room.
    for (wrong, told) in [(0, true), (1, true), (4, false)] {
        let second = answered(Some(&first), wrong, 0);
        let warnings = compare(&first, &second, None, 0.05).unwrap().warnings;
        let found = warnings.iter().any(|w| w.starts_with("More than 85%"));
        assert_eq!(found, told, "{wrong}: {warnings:?}");
    }
}

#[test]
fn a_question_with_a_wrong_answer_did_not_fall_for_its_format_alone() {
    let first = answered(None, 0, 0);
    // Replay comes first: two wrong ones and three in the wrong format.
    let second = answered(Some(&first), 2, 3);
    let result = compare(&first, &second, None, 0.05).unwrap();
    let format: Vec<_> = result.paired.iter().map(|pair| pair.format_only).collect();
    assert_eq!(format, [false, false, true, true, true, false]);
    let replay = &result.groups[0];
    assert_eq!(
        (replay.newly_failed, replay.failed_by_format),
        (Some(5), Some(3))
    );
    let content = replay.content.unwrap();
    assert_eq!((content.before, content.after), (6, 4));
}

#[test]
fn one_answer_is_not_counted_as_several() {
    let first = capture(Plan::new(Settings::default(), 49, 1).unwrap(), false);
    let plan = first.run().plan.recheck(89).unwrap();
    let answers = plan.tasks.iter().enumerate().map(|(i, t)| {
        let answer = match i {
            0 => Response::unavailable(Status::Timeout),
            1 => Response::answer(format!("{}\n", t.reference)),
            _ => Response::answer(t.reference.clone()),
        };
        Observation::new(t, 1, answer, None).unwrap()
    });
    let answers = answers.collect();
    let model = first.run().model.clone();
    let second = Record::new(model, plan, Some(first.id().into()), answers).unwrap();
    let told = compare(&first, &second, None, 0.05).unwrap();
    for part in [
        "1/1 lower-scoring replay attempt has matching content",
        "1 previously graded replay attempt is now ungraded.",
        "Excluded 1 unmatched or unscored replay pair or fresh response.",
    ] {
        let found = told.warnings.iter().any(|w| w.contains(part));
        assert!(found, "{part}: {:?}", told.warnings);
    }
    let label = told.groups[0].after_coverage.label();
    assert_eq!(label, "PARTIAL 5/6 graded, 1 format-only miss");
}

#[test]
fn each_category_counts_its_answers_with_the_right_content_and_the_unclear_ones() {
    let first = capture(Plan::new(Settings::default(), 49, 1).unwrap(), false);
    let plan = first.run().plan.recheck(89).unwrap();
    let answer = |i: usize, reference: &str| match i % 3 {
        0 => format!("**{reference}**"),
        1 => format!("**{reference}** or something else?"),
        _ => reference.to_owned(),
    };
    let answers = plan.tasks.iter().enumerate().map(|(i, t)| {
        let raw = match t.rubric {
            Rubric::JsonFields if i % 3 == 1 => "It depends.".to_owned(),
            Rubric::JsonFields if i % 3 == 0 => format!("Here:\n{}", t.reference),
            _ => answer(i, &t.reference),
        };
        Observation::new(t, 1, Response::answer(raw), None).unwrap()
    });
    let answers = answers.collect();
    let model = first.run().model.clone();
    let second = Record::new(model, plan, Some(first.id().into()), answers).unwrap();
    let whole = summarize(&second, None);
    let coverage = whole.coverage();
    assert_eq!((coverage.format_only, coverage.unclear), (4, 4));
    assert_eq!(
        coverage.label(),
        "12/12 graded, 4 format-only misses, 4 unclear"
    );
    let by_category = whole.groups.iter().filter(|g| g.skill.is_none());
    let by_category = by_category.filter(|g| g.category.is_some());
    let sum = by_category.fold((0, 0), |(format, unclear), g| {
        (format + g.format_only, unclear + g.unclear)
    });
    assert_eq!(sum, (4, 4));
    let compared = compare(&first, &second, None, 0.05).unwrap();
    let after = compared.groups[0].after_coverage;
    assert_eq!((after.format_only, after.unclear), (2, 2));
    // The score is the strict one.
    assert!(compared.groups[0].after.unwrap() < 0.5);
}

#[test]
fn vector_content_and_format_are_distinct_and_never_rescore() {
    let mut t = Plan::new(Settings::default(), 42, 1)
        .unwrap()
        .tasks
        .remove(0);
    t.reference = "[40, 54]".into();
    for (raw, content, format, strict) in [
        ("[40, 54]", Some(true), Some(true), true),
        ("[40, 54]\n", Some(true), Some(false), false),
        ("[40,54]", Some(true), Some(false), false),
        ("[41, 54]", Some(false), Some(true), false),
        (
            "Adding 19 to each element:\n- 21 + 19 = 40, fits in u8.\n- 35 + 19 = 54, fits in u8.\n\n`take(2)` stops after these two items, so the output is:\n\n[40, 54]",
            Some(true),
            Some(false),
            false,
        ),
        ("[41, 54] or\n[40, 54]", None, Some(false), false),
        ("The answer is not\n[40, 54]", None, Some(false), false),
        ("Maybe [40, 54] or [80, 90]", None, Some(false), false),
    ] {
        let o = Observation::new(&t, 1, Response::answer(raw.into()), None).unwrap();
        let d = o.diagnostic(&t, None).unwrap();
        assert_eq!((d.content, d.format), (content, format));
        assert_eq!(o.original.passed(), Some(strict));
        assert_eq!(o.format_only(&t, None), !strict && content == Some(true));
    }
    for status in [Status::Truncated, Status::Missing, Status::Timeout] {
        let mut r = Response::unavailable(status);
        if status == Status::Truncated {
            r.raw = Some(t.reference.clone());
        }
        let o = Observation::new(&t, 1, r, None).unwrap();
        assert!(o.diagnostic(&t, None).is_none());
        assert_eq!(o.original.passed(), None);
    }
}

#[test]
fn fresh_mix_detects_legacy_drift_and_stays_fixed_for_v2() {
    let mut legacy: Plan =
        serde_json::from_str(include_str!("../../modelshot-bench/tests/legacy-plan.json")).unwrap();
    // Use the fixture to exercise a generator-1 resample including extensions.
    legacy.validate().unwrap();
    let mix = legacy.fresh_mix();
    legacy = legacy.recheck(497).unwrap();
    assert_ne!(mix, legacy.fresh_mix());
    let a = capture(Plan::new(Settings::default(), 42, 1).unwrap(), false);
    let b = capture(a.run().plan.recheck(497).unwrap(), false);
    let result = compare(&a, &b, None, 0.05).unwrap();
    assert!(!result.fresh_mix.is_empty());
    assert!(result.fresh_mix.values().all(|(a, b)| a == b));
}

/// The same answers with a grade from a person for each repeated question.
fn by_hand(record: &Record, name: &str, pass: bool) -> Record {
    let graded = |record: &Record, i: usize| {
        let review = Review {
            reviewer: name.into(),
            recorded_ms: 200,
            judge: None,
            verdict: Verdict {
                marks: vec![Mark {
                    pass,
                    evidence: "Read by a person".into(),
                }],
            },
        };
        record.review(&format!("replay-{i:03}"), 1, review).unwrap()
    };
    (2..=6).fold(graded(record, 1), |record, i| graded(&record, i))
}

fn says(result: &Comparison, words: &str) -> bool {
    result.warnings.iter().any(|w| w.contains(words))
}

#[test]
fn new_grades_for_the_same_answers_are_no_evidence_about_the_model() {
    let first = capture(Plan::new(Settings::default(), 42, 1).unwrap(), false);
    let (kind, strict) = (by_hand(&first, "Ana", true), by_hand(&first, "Bea", false));
    // As full credit lost by six questions, this would be p = 0.03.
    for (a, b) in [(&kind, &strict), (&strict, &kind)] {
        let result = compare(a, b, None, 0.05).unwrap();
        assert!(result.regraded_copy && says(&result, "hold the same answers"));
        for group in &result.groups {
            assert_eq!((group.exact_p, group.adjusted_p), (None, None));
            assert_eq!((group.interval, group.material), (None, None));
            let reason = group.interval_reason;
            assert_eq!(reason, Some("both snapshots hold the same answers"));
        }
        let replay = &result.groups[0];
        assert!(replay.usable == 6 && replay.effect.unwrap().abs() == 1.);
        // Every question is asked again in a copy, and that is no surprise.
        for other in ["overlap", "diverged", "direct child"] {
            assert!(!says(&result, other), "{other}");
        }
        assert!(says(&result, "Not the same person"));
    }
    assert!(regraded_copy(&first, &first.regrade().unwrap()));

    // The model answered twice here, however alike the answers are.
    let again = capture(first.run().plan.clone(), false);
    let result = compare(&first, &again, None, 0.05).unwrap();
    assert!(!result.regraded_copy && result.groups[0].exact_p == Some(1.));
    assert!(!regraded_copy(&first, &first));
    let other = capture(first.run().plan.recheck(9).unwrap(), false);
    assert!(!regraded_copy(&first, &by_hand(&other, "Ana", true)));
}

#[test]
fn a_recheck_can_repeat_every_answer_of_a_regraded_snapshot() {
    let pack = include_str!("../../../examples/shop-inbox.modelshot-pack");
    let settings = Settings {
        pack: Some(serde_json::from_str(pack).unwrap()),
        ..Default::default()
    };
    let first = capture(Plan::new(settings, 0, 1).unwrap(), false);
    let copy = first.regrade().unwrap();
    assert!(regraded_copy(&first, &copy));
    for parent in [&first, &copy] {
        let run = parent.run();
        let again = Record::new(
            run.model.clone(),
            run.plan.recheck(1).unwrap(),
            Some(parent.id().into()),
            run.observations.clone(),
        )
        .unwrap();
        for (a, b) in [(&again, &copy), (&copy, &again)] {
            let result = compare(a, b, None, 0.05).unwrap();
            assert!(!result.regraded_copy);
            assert_eq!(result.groups[0].exact_p, Some(1.));
        }
        assert!(regraded_copy(&again, &again.regrade().unwrap()));
    }
}

#[test]
fn scores_are_complete_only_when_every_answer_has_a_counterpart() {
    let plan = Plan::new(Settings::default(), 42, 3).unwrap();
    let first = capture(plan.clone(), false);
    let second = capture(plan.recheck(9).unwrap(), false);
    let replay = |a: &Record, b: &Record| {
        let result = compare(a, b, None, 0.05).unwrap();
        result.groups.into_iter().next().unwrap()
    };
    let whole = replay(&first, &second);
    assert!(whole.complete() && whole.several_attempts());
    // A person graded one attempt of each question in one run alone. No grade
    // is missing and every question counts, but a third of the answers do not.
    let part = replay(&first, &by_hand(&second, "Ana", false));
    assert_eq!((part.usable, part.tasks), (6, 6));
    assert!(!part.before_coverage.partial() && !part.after_coverage.partial());
    assert_eq!(part.matched_attempts, Some(12));
    assert!(!part.complete());
    let missing = replay(&first, &capture(plan.recheck(9).unwrap(), true));
    assert!(!missing.complete());
}

#[test]
fn fresh_grader_changes_follow_strata_instead_of_attempt_numbers() {
    let first = capture(Plan::new(Settings::default(), 42, 2).unwrap(), false);
    let second = capture(first.run().plan.recheck(9).unwrap(), false);
    let mark = |record: &Record, attempt, name: &str, pass| {
        let review = Review {
            reviewer: name.into(),
            recorded_ms: 200,
            judge: None,
            verdict: Verdict {
                marks: vec![Mark {
                    pass,
                    evidence: "Read by a person".into(),
                }],
            },
        };
        record.review("fresh-001", attempt, review).unwrap()
    };
    let ana = mark(&first, 1, "Ana", true);
    let bea = mark(&second, 2, "Bea", false);
    let method = Some(Method::Human);
    let result = compare(&ana, &bea, method, 0.05).unwrap();
    let fresh = result
        .groups
        .iter()
        .find(|g| g.track == Track::Fresh)
        .unwrap();
    assert_eq!(fresh.effect, Some(-1.));
    assert!(says(&result, "Not the same person"));
    let both = mark(&ana, 2, "Bea", false);
    let swapped = mark(&mark(&second, 1, "Bea", false), 2, "Ana", true);
    assert!(!Regraders::between(&both, &swapped, method).person);
}

#[test]
fn another_grader_is_told_from_the_same_one() {
    let settings = Settings {
        writing: true,
        ..Default::default()
    };
    let first = capture(Plan::new(settings, 42, 1).unwrap(), false);
    let second = capture(first.run().plan.recheck(9).unwrap(), false);
    let judged = |record: &Record, change: &dyn Fn(&mut JudgeEvidence)| {
        let written = |t: &&Task| matches!(t.rubric, Rubric::Written { .. });
        let task = record.run().plan.tasks.iter().find(written).unwrap();
        let mark = |_: &_| r#"{"pass":true,"evidence":"right"}"#;
        let marks: Vec<_> = review_criteria(task).iter().map(mark).collect();
        let verdict = format!(r#"{{"marks":[{}]}}"#, marks.join(","));
        let mut evidence = JudgeEvidence {
            model: Model::new(Provider::Compatible, "judge".into()),
            prompt: judge_prompt(task, &task.reference),
            response: Response::answer(verdict),
        };
        change(&mut evidence);
        let judged = record.record_judgment(&task.id, 1, evidence).unwrap();
        assert_eq!(judged.run().kind, Kind::Review);
        judged
    };
    let at = |address: &'static str| {
        move |judge: &mut JudgeEvidence| judge.model.endpoint = Some(address.into())
    };
    let one = judged(&first, &at("http://127.0.0.1:1"));
    let same = Regraders::default();
    let by = |record: &Record| Regraders::between(&one, record, None);
    assert_eq!(by(&judged(&second, &at("http://127.0.0.1:1"))), same);
    assert!(by(&judged(&second, &at("http://127.0.0.1:2"))).judge);
    // An address that was not kept is not another one.
    assert_eq!(by(&judged(&second, &|_| {})), same);
    let strict = |judge: &mut JudgeEvidence| judge.model.reasoning_effort = Some("high".into());
    assert!(by(&judged(&second, &strict)).judge);
    let result = compare(&one, &judged(&second, &strict), None, 0.05).unwrap();
    assert!(says(&result, "The AI judge or its settings"));

    let ana = by_hand(&first, "Ana", true);
    let person =
        |name: &str, method| Regraders::between(&ana, &by_hand(&second, name, true), method).person;
    assert!(person("Bea", None) && person("Bea", Some(Method::Human)));
    assert!(!person(" ana ", None) && !person("Bea", Some(Method::Deterministic)));
    // A judge and a person are two methods, and those are never compared.
    assert_eq!(by(&by_hand(&second, "Ana", true)), same);
}

#[test]
fn what_changed_is_also_named_without_its_value() {
    let first = capture(Plan::new(Settings::default(), 42, 1).unwrap(), false);
    let plan = first.run().plan.recheck(9).unwrap();
    let mut model = first.run().model.clone();
    model.requested = "secret-model".into();
    model.subject = Subject::Api;
    model.temperature = Some(0.5);
    model.max_output_tokens = Some(900);
    model.system_prompt = Some("secret prompt".into());
    let answers = plan.tasks.iter().map(|task| {
        let answer = Response::answer(task.reference.clone());
        Observation::new(task, 1, answer, None).unwrap()
    });
    let second = Record::new(model, plan.clone(), None, answers.collect()).unwrap();
    let result = compare(&first, &second, None, 0.05).unwrap();
    assert_eq!(
        result.changed,
        ["the model", "the settings", "the system prompt"]
    );
    assert_eq!(result.configuration_changes.len(), 5);
    assert!(result.configuration_changes[0].contains("secret-model"));
    let same = compare(&first, &capture(plan, false), None, 0.05).unwrap();
    assert!(same.changed.is_empty() && same.configuration_changes.is_empty());
}
