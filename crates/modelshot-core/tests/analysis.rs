use modelshot_core::{
    analysis::*,
    bench::{Plan, Settings, Track},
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
        assert!(report.warnings.iter().any(|w| w.contains("diverged")));
        let summary = summarize(&b, None);
        assert_eq!(summary.operations.status.get(&Status::Timeout), Some(&1));
        assert_eq!(summary.operations.known_usd, None);
    }
}

#[test]
fn descriptive_trends_distinguish_steps_and_slopes() {
    let slow = trend(&[0.95, 0.92, 0.89, 0.86], 0.05).unwrap();
    assert!(slow.gradual && !slow.abrupt);
    let sudden = trend(&[0.95, 0.96, 0.71, 0.71], 0.05).unwrap();
    assert!(sudden.abrupt && !sudden.gradual);
    assert_eq!(sudden.step_to_index, 2);
}

#[test]
fn zero_threshold_does_not_flag_constant_history() {
    for value in [0.0, 0.1, 0.33, 1.0] {
        let signal = trend(&[value; 17], 0.0).unwrap();
        assert_eq!(signal.slope_per_run, 0.0);
        assert!(!signal.gradual && !signal.abrupt);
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
            .any(|w| w.contains("mixed evaluation methods"))
    );
    let filtered = compare(&a, &reviewed, Some(Method::Deterministic), 0.05).unwrap();
    assert_eq!(fresh(&filtered), 6);
}
