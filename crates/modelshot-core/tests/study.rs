use modelshot_core::{
    bench::{Plan, Rubric, Settings, Task, Track},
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
fn an_answer_that_never_came_keeps_the_reason_that_older_files_hold() {
    let plan = Plan::new(Settings::default(), 7, 1).unwrap();
    // The digest covers these words, so another text would damage old files.
    // What the application shows for a status is free to change.
    for (status, recorded) in [
        (
            Status::NotSent,
            "Not sent after endpoint or credential failure",
        ),
        (
            Status::UnknownFinish,
            "Unknown finish reason (completion unconfirmed)",
        ),
        (
            Status::CredentialBlocked,
            "Credential echo blocked (response discarded)",
        ),
        (Status::BudgetSkipped, "No score for BudgetSkipped."),
    ] {
        let response = Response::unavailable(status);
        let o = Observation::new(&plan.tasks[0], 1, response, None).unwrap();
        assert_eq!(o.original.unscored.as_deref(), Some(recorded));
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
    assert!(matches!(
        obs.effective(task, None),
        Some(std::borrow::Cow::Owned(_))
    ));
    assert!(matches!(
        obs.effective(task, Some(Method::Deterministic)),
        Some(std::borrow::Cow::Borrowed(_))
    ));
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

/// The words of a grade are part of the record, which is graded again when it
/// is opened. No line of this table can change.
#[test]
fn a_short_answer_records_what_was_read_and_why_it_lost_the_point() {
    let task = Task {
        id: "question-1".into(),
        track: Track::Replay,
        category: "math".into(),
        skill: "products".into(),
        difficulty: 1,
        prompt: "How much is 6 × 7?".into(),
        reference: "42".into(),
        rationale: "Six sevens are 42.".into(),
        rubric: Rubric::ShortV1,
    };
    let right = "The final answer is the expected one.";
    let wrong = "The final answer is not the expected one.";
    let none = "The reply announces no final answer, and this line is not the expected one.";
    let long = "I would count them one by one.";
    for (reply, actual, awarded, explanation) in [
        ("42", "42", 1, right),
        ("I multiply.\n\n**Answer:** 42.0", "42.0", 1, right),
        ("41", "41", 0, wrong),
        (
            "The answer is: 41, or so I think",
            "41, or so I think",
            0,
            wrong,
        ),
        (long, long, 0, none),
        (
            "The answer is 42. Actually, 41.",
            "42. … Actually, 41.",
            0,
            "The reply gives more than one final answer.",
        ),
        (
            "<think>6 × 7 = 42",
            "<missing>",
            0,
            "The reply gives no final answer.",
        ),
    ] {
        let given = grade(&task, &Response::answer(reply.into()), None).unwrap();
        let expected = Criterion {
            name: "Final answer".into(),
            expected: "42".into(),
            actual: actual.into(),
            awarded,
            maximum: 1,
            explanation: explanation.into(),
        };
        assert_eq!(given.criteria, [expected], "{reply:?}");
        assert_eq!(given.method, Method::Deterministic);
    }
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
fn failed_judge_attempt_preserves_evidence_and_never_earns_or_removes_points() {
    let source = manual();
    let (task, obs) = source.run().find("replay-007", 1).unwrap();
    let prompt = judge_prompt(task, obs.response.raw.as_ref().unwrap());
    let charged = |raw: String, amount: &str| {
        let mut response = Response::answer(raw);
        response.usage.charge = Some(Charge {
            usd: amount.parse().unwrap(),
            source: ChargeSource::OpenRouterUsageCost,
            upstream_byok: Some(false),
        });
        JudgeEvidence {
            model: Model::new(Provider::Openrouter, "fixture-judge".into()),
            prompt: prompt.clone(),
            response,
        }
    };
    let verdict = Verdict {
        marks: vec![
            Mark {
                pass: true,
                evidence: "Specific fixture citation".into(),
            };
            review_criteria(task).len()
        ],
    };
    let accepted = source
        .record_judgment(
            &task.id,
            1,
            charged(serde_json::to_string(&verdict).unwrap(), "0.001"),
        )
        .unwrap();
    let updated = accepted
        .record_judgment(
            &task.id,
            1,
            charged("invalid verdict".into(), "0.000000000000000001"),
        )
        .unwrap();
    let restored = Record::decode(&updated.encode().unwrap()).unwrap();
    let (task, obs) = restored.run().find(&task.id, 1).unwrap();
    assert_eq!(restored.run().kind, Kind::FailedJudgment);
    assert_eq!(obs.effective(task, None).unwrap().passed(), Some(true));
    assert_eq!(obs.failed_judgments.len(), 1);
    assert_eq!(obs.reviews.len(), 1);
    let summary = modelshot_core::analysis::summarize(&restored, None);
    assert_eq!(summary.operations.known_usd, None);
    let judge = &summary.judging[0];
    assert_eq!(judge.provider, Provider::Openrouter);
    assert_eq!(judge.failed_verdicts, 1);
    assert_eq!(judge.operations.charges, 2);
    assert_eq!(
        judge.operations.known_usd.unwrap().to_string(),
        "0.001000000000000001"
    );
    let mut bad = charged("invalid".into(), "1");
    bad.prompt = "replaced".into();
    assert!(matches!(
        source.record_judgment(&task.id, 1, bad),
        Err(Error::Review)
    ));
}

#[test]
fn shrunk_failures_are_diagnostics_only_and_regrade_never_executes() {
    use modelshot_core::bench::{cases, reductions};
    let plan = Plan::new(
        Settings {
            code: true,
            ..Default::default()
        },
        17,
        1,
    )
    .unwrap();
    let mut observations = Vec::new();
    for task in &plan.tasks {
        let response = Response::answer("fixture, never compiled".into());
        let execution = if let Rubric::Rust { problem } = &task.rubric {
            let seed = case_seed(
                task,
                if task.track == modelshot_core::bench::Track::Replay {
                    plan.replay_seed
                } else {
                    plan.fresh_seed
                },
            );
            let cases = cases(problem, seed);
            let shortened = reductions(problem, seed);
            let output = |tests: &[modelshot_core::bench::Case], fail_at: usize| {
                tests
                    .iter()
                    .enumerate()
                    .map(|(i, c)| {
                        if i == fail_at {
                            "wrong".into()
                        } else {
                            c.expected.to_string()
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            let short_index = shortened.iter().position(|c| c.input.len() == 1).unwrap();
            let mut exec = Execution {
                backend: "trusted mock".into(),
                status: ExecutionStatus::Ran,
                stdout: output(&cases, cases.len() - 1),
                diagnostics: String::new(),
                elapsed_ms: None,
                seed,
                cases,
                reductions: None,
            };
            let original = grade(task, &response, Some(&exec)).unwrap();
            assert_eq!(original.points(), Some((30, 31)));
            assert_eq!(exec.smallest_failure().unwrap().input.len(), 256);
            exec.reductions = Some(Diagnostics {
                status: ExecutionStatus::Ran,
                stdout: output(&shortened, short_index),
                diagnostics: String::new(),
                elapsed_ms: 1,
                cases: shortened,
            });
            assert_eq!(grade(task, &response, Some(&exec)).unwrap(), original);
            let small = exec.smallest_failure().unwrap();
            assert!(small.diagnostic);
            assert_eq!(small.input.len(), 1);
            assert_eq!(small.actual, "wrong");
            Some(exec)
        } else {
            None
        };
        observations.push(Observation::new(task, 1, response, execution).unwrap());
    }
    let record = Record::new(
        Model::new(Provider::Manual, "test".into()),
        plan,
        None,
        observations,
    )
    .unwrap();
    let copy = Record::decode(&record.encode().unwrap())
        .unwrap()
        .regrade()
        .unwrap();
    assert_eq!(copy.run().observations, record.run().observations);
    let mut altered = record.run().clone();
    let tests = altered.observations[6]
        .execution
        .as_mut()
        .unwrap()
        .reductions
        .as_mut()
        .unwrap();
    tests.cases[0].expected += 1;
    let bytes =
        serde_json::to_vec(&serde_json::json!({"run":altered,"sha256":digest(&altered).unwrap()}))
            .unwrap();
    assert!(matches!(Record::decode(&bytes), Err(Error::Inconsistent)));
}

#[test]
fn charges_and_local_digests_must_match_their_source() {
    let model = Model::new(Provider::Openrouter, "adapter-test".into());
    let charge = Charge {
        usd: "0.001".parse().unwrap(),
        source: ChargeSource::OpenRouterGenerationTotalCost,
        upstream_byok: Some(false),
    };
    for status in [
        Status::Missing,
        Status::BudgetSkipped,
        Status::Cancelled,
        Status::Interrupted,
    ] {
        let mut r = Response::unavailable(status);
        r.validate(&model).unwrap();
        r.request_id = Some("fixture-generation".into());
        r.usage.charge = Some(charge);
        assert!(r.validate(&model).is_err());
    }
    let mut r = Response::answer("1".into());
    r.usage.charge = Some(charge);
    r.request_id = Some(" ".into());
    assert!(r.validate(&model).is_err());
    r.request_id = Some("fixture-generation".into());
    r.validate(&model).unwrap();
    let local = Model::new(Provider::Ollama, "local".into());
    assert!(r.validate(&local).is_err());
    r.usage.charge = None;
    r.local_digest = Some("tag:latest".into());
    assert!(r.validate(&local).is_err());
    r.local_digest = Some(format!("sha256:{}", "a".repeat(64)));
    r.validate(&local).unwrap();
    assert!(r.validate(&model).is_err());
    // How it is compressed says nothing without the digest that it belongs to.
    r.quantization = Some("Q4_K_M".into());
    r.validate(&local).unwrap();
    // It goes into pictures, so a file cannot hold just any text there.
    for no in ["", " ", "/home/ana/model", "10.0.0.7:80", &"Q".repeat(33)] {
        let mut r = r.clone();
        r.quantization = Some(no.into());
        assert!(r.validate(&local).is_err(), "{no:?}");
    }
    r.local_digest = None;
    assert!(r.validate(&local).is_err());
}

#[test]
fn an_answer_without_a_known_quantization_is_written_as_before() {
    let mut r = Response::answer("1".into());
    let before = serde_json::to_string(&r).unwrap();
    assert!(!before.contains("quantization"));
    assert_eq!(serde_json::from_str::<Response>(&before).unwrap(), r);
    r.quantization = Some("MXFP4".into());
    let after = serde_json::to_string(&r).unwrap();
    assert_eq!(serde_json::from_str::<Response>(&after).unwrap(), r);
}
#[test]
fn fenced_program_extraction_preserves_body_and_rejects_prose_or_multiple_blocks() {
    let source = "    fn main() {}";
    let parse = |s: &str| fenced_body(s, &["rust", "rs"]).map(str::to_string);
    for marker in ["", "RUST", "rs"] {
        let wrapped = format!("  \x60\x60\x60{marker}\r\n{source}\r\n\x60\x60\x60\n");
        assert_eq!(parse(&wrapped).as_deref(), Some(source));
        assert!(parse(&format!("Notes\n{wrapped}")).is_none());
        assert!(parse(&format!("{wrapped}\nMore notes")).is_none());
        assert!(parse(&format!("{wrapped}{wrapped}")).is_none());
    }
    assert!(parse("\x60\x60\x60json\n{}\n\x60\x60\x60").is_none());
}

#[test]
fn an_old_fenced_judge_failure_keeps_its_original_verdict_and_digest() {
    let record = manual();
    let (task, obs) = record.run().find("replay-007", 1).unwrap();
    let verdict = Verdict {
        marks: vec![
            Mark {
                pass: true,
                evidence: "fixture".into()
            };
            review_criteria(task).len()
        ],
    };
    let fenced = format!(
        "\x60\x60\x60json\n{}\n\x60\x60\x60",
        serde_json::to_string(&verdict).unwrap()
    );
    let mut judge = JudgeEvidence {
        model: Model::new(Provider::Compatible, "fixture".into()),
        prompt: judge_prompt(task, obs.response.raw.as_ref().unwrap()),
        response: Response::answer(fenced),
    };
    let current = record.record_judgment(&task.id, 1, judge.clone()).unwrap();
    assert_eq!(current.run().kind, Kind::Review);
    let mut run = record.run().clone();
    run.app_version = "0.2.0".into();
    run.kind = Kind::FailedJudgment;
    run.parent_id = Some(record.id().to_owned());
    let row = run
        .observations
        .iter_mut()
        .find(|r| r.id == task.id && r.attempt == 1)
        .unwrap();
    row.failed_judgments.push(FailedJudgment {
        recorded_ms: run.created_ms,
        judge: judge.clone(),
        accept_fence: false,
    });
    let id = digest(&run).unwrap();
    let bytes = serde_json::to_vec(&serde_json::json!({"run":run,"sha256":id})).unwrap();
    assert!(!String::from_utf8_lossy(&bytes).contains("accept_fence"));
    let old = Record::decode(&bytes).unwrap();
    assert_eq!(old.id(), id);
    let (q, o) = old.run().find("replay-007", 1).unwrap();
    assert_eq!(o.effective(q, None).unwrap().points(), None);
    judge
        .response
        .raw
        .as_mut()
        .unwrap()
        .push_str("\nMore notes");
    let refused = record.record_judgment(&task.id, 1, judge).unwrap();
    assert_eq!(refused.run().kind, Kind::FailedJudgment);
    assert!(Record::decode(&refused.encode().unwrap()).is_ok());
}

#[test]
fn a_snapshot_of_a_newer_version_is_told_from_a_damaged_one() {
    let mut run = manual().run().clone();
    // Signs that end a text, or look as if they did, and spaces inside it.
    let answer = "\"a \\\" b\\\\\" c\n\t d\\";
    for (task, obs) in run
        .plan
        .tasks
        .iter()
        .zip(run.observations.iter_mut().step_by(2))
    {
        *obs = Observation::new(task, 1, Response::answer(answer.into()), None).unwrap();
    }
    let record = Record::new(run.model, run.plan, None, run.observations).unwrap();
    let text = String::from_utf8(record.encode().unwrap()).unwrap();
    let run = serde_json::to_string(record.run()).unwrap();
    for (old, new) in [
        (r#""type":"exact""#, r#""type":"exact_v9""#),
        (r#""provider":"manual""#, r#""provider":"later""#),
        (r#""simulated":false"#, r#""simulated":false,"later":1"#),
    ] {
        assert!(run.contains(old), "{old}");
        let later = serde_json::value::RawValue::from_string(run.replace(old, new)).unwrap();
        let id = digest(&later).unwrap();
        let spaced = |text: &str| text.replace("\":", "\": ");
        // The file has other spaces than the text of the digest.
        let whole = match new.contains(',') {
            true => format!("{{\"sha256\": \"{id}\",\n\"run\": {later}\n}}"),
            false => text
                .replace(&spaced(old), &spaced(new))
                .replace(record.id(), &id),
        };
        let read = |text: &str| Record::decode(text.as_bytes()).unwrap_err();
        assert!(matches!(read(&whole), Error::Version), "{new}");
        let changed = whole.replace(" b", " B");
        assert_ne!(changed, whole);
        assert!(matches!(read(&changed), Error::Json(_)), "{new}");
    }
    // A note that somebody added beside the run says nothing about its version.
    let noted = text.replacen('{', "{\"note\": 1,", 1);
    let error = Record::decode(noted.as_bytes()).unwrap_err();
    assert!(matches!(error, Error::Json(_)));
}
