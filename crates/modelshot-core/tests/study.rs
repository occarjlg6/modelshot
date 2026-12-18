use modelshot_core::{
    bench::{Plan, Rubric, Settings},
    study::*,
};

fn manual() -> Record {
    let plan = Plan::new(
        Settings {
            writing: true,
            ..Default::default()
        },
        700,
        2,
    )
    .unwrap();
    let mut obs = Vec::new();
    for task in &plan.tasks {
        for attempt in 1..=plan.repeats {
            let response = if attempt == 1 {
                Response::answer(task.reference.clone())
            } else {
                Response::unavailable(Status::Timeout)
            };
            obs.push(Observation::new(task, attempt, response, None).unwrap());
        }
    }
    Record::new(
        Model::new(Provider::Manual, "external".into()),
        plan,
        None,
        obs,
    )
    .unwrap()
}

#[test]
fn an_unavailable_answer_never_earns_zero() {
    let record = manual();
    for (task, obs) in record.run().rows() {
        let expected = if obs.attempt == 2 || matches!(task.rubric, Rubric::Written { .. }) {
            None
        } else {
            Some(1.0)
        };
        assert_eq!(obs.original.fraction(), expected);
    }
}

#[test]
fn review_and_regrade_retain_the_original() {
    let record = manual();
    let review = Review {
        reviewer: "qa".into(),
        recorded_ms: 200,
        verdict: Verdict {
            marks: vec![Mark {
                pass: false,
                evidence: "wrong format".into(),
            }],
        },
        judge: None,
    };
    assert!(matches!(
        record.review("replay-001", 2, review.clone()),
        Err(Error::Review)
    ));
    let updated = record.review("replay-001", 1, review).unwrap();
    assert_eq!(updated.run().parent_id.as_deref(), Some(record.id()));
    assert!(record.run().observations[0].reviews.is_empty());
    let saved = Record::decode(&updated.encode().unwrap()).unwrap();
    let copy = saved.regrade().unwrap();
    assert_eq!(copy.run().parent_id.as_deref(), Some(saved.id()));
    let (task, obs) = copy.run().find("replay-001", 1).unwrap();
    assert_eq!(obs.effective(task, None).unwrap().passed(), Some(false));
    assert_eq!(
        obs.effective(task, Some(Method::Deterministic))
            .unwrap()
            .passed(),
        Some(true)
    );
    assert!(obs.effective(task, Some(Method::Ai)).is_none());
    assert_eq!(obs.reviews.len(), 1);
}

#[test]
fn derived_grades_cannot_be_forged_by_rehashing() {
    let record = manual();
    let mut run = record.run().clone();
    run.observations[0].original.criteria[0].awarded = 9;
    let bytes =
        serde_json::to_vec(&serde_json::json!({"run":run,"sha256":digest(&run).unwrap()})).unwrap();
    assert!(matches!(Record::decode(&bytes), Err(Error::Inconsistent)));
}

#[test]
fn partial_credit_rejects_duplicate_fields_and_extra_prose() {
    let plan = Plan::new(Settings::default(), 42, 1).unwrap();
    let task = &plan.tasks[3];
    let score = |text: &str| {
        grade(task, &Response::answer(text.into()), None)
            .unwrap()
            .points()
    };
    assert_eq!(score(&task.reference), Some((3, 3)));
    let mut changed = serde_json::from_str::<serde_json::Value>(&task.reference).unwrap();
    changed["count"] = serde_json::json!(-1);
    assert_eq!(score(&changed.to_string()), Some((2, 3)));
    assert_eq!(score(r#"{"count":1,"count":3,"items":[]}"#), Some((0, 3)));
    assert_eq!(score(&format!("{}!", task.reference)), Some((0, 3)));
}

#[test]
fn endpoint_validation_does_not_allow_redirecting_credentials() {
    for origin in [
        "http://localhost:80@offsite.example",
        "https://other.invalid",
        "http://127.0.0.1:8000?key=oops",
        "file:///tmp",
    ] {
        let mut model = Model::new(Provider::Compatible, "test".into());
        model.endpoint = Some(origin.into());
        assert!(model.validate().is_err());
    }
}

#[test]
fn price_rounds_up_and_refuses_overflow() {
    assert_eq!(
        Prices {
            input_per_million: 100,
            output_per_million: 1
        }
        .quote(1, 1),
        Some(1)
    );
    assert_eq!(
        Prices {
            input_per_million: u64::MAX,
            output_per_million: u64::MAX
        }
        .quote(u64::MAX, u64::MAX),
        None
    );
}
