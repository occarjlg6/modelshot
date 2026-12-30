//! Construct billing and judge evidence locally. These tests never need a
//! key or an endpoint, and the synthetic records are never distributed.
use modelshot_core::{
    analysis::{self, Calibration},
    bench::{Plan, Settings},
    study::*,
};
use modelshot_engine::{
    display::amount,
    report,
    storage::{Document, Entry},
};
use serde_json::Value;

fn fixture(plan: Plan, threshold: &str) -> Record {
    let mut model = Model::new(Provider::Openrouter, "private-model-id".into());
    model.stop_at_usd = Some(threshold.parse().unwrap());
    let obs = plan
        .tasks
        .iter()
        .map(|t| {
            let mut r = Response::answer(t.reference.clone());
            r.model_version = Some("private-version".into());
            r.usage.charge = Some(Charge {
                usd: "0.00123456".parse().unwrap(),
                source: ChargeSource::OpenRouterUsageCost,
                upstream_byok: Some(true),
            });
            Observation::new(t, 1, r, None).unwrap()
        })
        .collect();
    Record::new(model, plan, None, obs).unwrap()
}

#[test]
fn remaining_balance_does_not_split_comparable_series_or_hide_reported_charges() {
    let a = fixture(Plan::new(Settings::default(), 45, 1).unwrap(), "5");
    let b = fixture(a.run().plan.recheck(5).unwrap(), "4.4");
    let series = |r| Entry::from_record(r, Default::default()).unwrap().series;
    assert!(series(&a).is_some());
    assert_eq!(series(&a), series(&b));
    let cmp = analysis::compare(&a, &b, None, 0.05).unwrap();
    assert!(cmp.configuration_changes.is_empty());
    assert_ne!(a.run().model.stop_at_usd, b.run().model.stop_at_usd);
    Calibration::new(&a, Method::Deterministic)
        .unwrap()
        .add(&b)
        .unwrap();
    let op = analysis::summarize(&b, None).operations;
    assert_eq!(op.known_usd.unwrap().to_string(), "0.01481472");
    let text = amount(&op, b.run().model.provider);
    assert!(text.contains("linked") && !text.contains("0 unreported"));
}

/// The first answer of a run with this charge, and nothing after it.
fn stopped(charge: Option<Charge>) -> Option<String> {
    stopped_after(1, charge)
}

/// The same with a request that failed behind that many answers.
fn stopped_after(answered: usize, charge: Option<Charge>) -> Option<String> {
    let whole = fixture(Plan::new(Settings::default(), 45, 1).unwrap(), "5");
    let run = whole.run();
    let answers = run.plan.tasks.iter().enumerate().map(|(i, task)| {
        let mut response = Response::unavailable(Status::BudgetSkipped);
        if i < answered {
            response = Response::answer(task.reference.clone());
            response.usage.charge = charge;
        } else if i == answered && answered > 1 {
            response = Response::unavailable(Status::RateLimited);
        }
        Observation::new(task, 1, response, None).unwrap()
    });
    let answers = answers.collect();
    let record = Record::new(run.model.clone(), run.plan.clone(), None, answers).unwrap();
    modelshot_engine::gave_up(&record)
}

#[test]
fn a_limit_in_money_that_could_not_be_watched_says_so() {
    let charge = |linked| Charge {
        usd: "0".parse().unwrap(),
        source: ChargeSource::OpenRouterUsageCost,
        upstream_byok: Some(linked),
    };
    let linked = stopped(Some(charge(true))).unwrap();
    assert!(
        linked.contains("11 of 12 requests were not sent"),
        "{linked}"
    );
    assert!(linked.contains("your own account"), "{linked}");
    let missing = stopped(None).unwrap();
    assert!(
        missing.contains("did not report the whole cost"),
        "{missing}"
    );
    // A limit that was reached did what it is for.
    assert_eq!(stopped(Some(charge(false))), None);
    // A failed request has no cost either, but the failure is the reason.
    let failed = stopped_after(4, Some(charge(false))).unwrap();
    assert!(
        failed.contains("7 of 12 requests were not sent"),
        "{failed}"
    );
    assert!(failed.contains("rate limit"), "{failed}");
    assert!(failed.starts_with("The last request failed"), "{failed}");
}

#[test]
fn private_billing_and_judge_evidence_never_reach_redacted_html_or_json() {
    let a = fixture(
        Plan::new(
            Settings {
                writing: true,
                ..Default::default()
            },
            45,
            1,
        )
        .unwrap(),
        "5",
    );
    let (t, o) = a.run().find("replay-007", 1).unwrap();
    let verdict = Verdict {
        marks: review_criteria(t)
            .iter()
            .map(|_| Mark {
                pass: true,
                evidence: "private-verdict".into(),
            })
            .collect(),
    };
    let raw = format!(
        "\x60\x60\x60json\n{}\n\x60\x60\x60",
        serde_json::to_string(&verdict).unwrap()
    );
    let evidence = JudgeEvidence {
        model: Model::new(Provider::Anthropic, "private-judge".into()),
        prompt: judge_prompt(t, o.response.raw.as_ref().unwrap()),
        response: Response::answer(raw.clone()),
    };
    let reviewed = a.record_judgment("replay-007", 1, evidence).unwrap();
    assert_eq!(reviewed.run().kind, Kind::Review);
    let b = Record::decode(&reviewed.encode().unwrap())
        .unwrap()
        .regrade()
        .unwrap();
    let (_, o) = b.run().find("replay-007", 1).unwrap();
    assert_eq!(
        o.reviews[0].judge.as_ref().unwrap().response.raw.as_ref(),
        Some(&raw)
    );
    let baseline = Document::Study(Box::new(a));
    let latest = Document::Study(Box::new(b));
    for json in [true, false] {
        let export = |redact| {
            String::from_utf8(
                report::render(
                    &latest,
                    Some(&baseline),
                    &[],
                    report::Options {
                        redact,
                        json,
                        method: None,
                    },
                )
                .unwrap(),
            )
            .unwrap()
        };
        let full = export(false);
        let redacted = export(true);
        for secret in [
            "openrouter",
            "anthropic",
            "private-model-id",
            "private-version",
            "private-verdict",
            "private-judge",
            "0.00123456",
        ] {
            assert!(full.contains(secret));
            assert!(!redacted.to_lowercase().contains(secret));
        }
        let payload = if json {
            redacted.as_str()
        } else {
            redacted
                .split_once("id=\"data\">")
                .unwrap()
                .1
                .split_once("</script>")
                .unwrap()
                .0
        };
        // As names of fields, because a warning can use the words.
        for field in [
            "known_usd",
            "linked_billing",
            "provider",
            "judging",
            "billing",
            "configuration_changes",
            "other_model",
            "told",
            "model_version",
            "answers",
            "replay_seed",
        ] {
            assert!(!payload.contains(&format!("\"{field}\"")), "{field}");
        }
        let obj: Value = serde_json::from_str(payload).unwrap();
        assert_eq!(obj["latest"]["summary"]["operations"]["responses"], 14);
        assert!(obj["comparison"]["groups"].as_array().unwrap().len() > 1);
        assert_eq!(obj["comparison"].get("reasoning"), None);
    }
}

#[test]
fn a_redacted_comparison_names_what_changed_and_no_value() {
    let first = fixture(Plan::new(Settings::default(), 45, 1).unwrap(), "5");
    let plan = first.run().plan.recheck(5).unwrap();
    let changed = |change: &dyn Fn(&mut Model, &mut Response)| {
        let mut model = first.run().model.clone();
        let rows = plan.tasks.iter().map(|task| {
            let mut answer = Response::answer(task.reference.clone());
            answer.system_fingerprint = Some("private-setup".into());
            change(&mut model, &mut answer);
            Observation::new(task, 1, answer, None).unwrap()
        });
        let rows = rows.collect();
        Document::Study(Box::new(
            Record::new(model, plan.clone(), None, rows).unwrap(),
        ))
    };
    let redacted = |first: &Document, second: &Document| -> Value {
        let options = report::Options {
            redact: true,
            json: true,
            method: None,
        };
        let text = report::render(second, Some(first), &[], options).unwrap();
        assert!(!String::from_utf8_lossy(&text).contains("private"));
        serde_json::from_slice(&text).unwrap()
    };
    let plain = changed(&|_, _| {});
    let named = |second: &Document| redacted(&plain, second)["comparison"]["changed"].clone();
    assert_eq!(named(&plain), serde_json::json!([]));
    let prompted = changed(&|model, _| model.system_prompt = Some("Be private.".into()));
    assert_eq!(named(&prompted), serde_json::json!(["the system prompt"]));
    let moved = changed(&|_, answer| answer.system_fingerprint = Some("private-too".into()));
    assert_eq!(
        named(&moved),
        serde_json::json!(["what the server reports about the model"])
    );
    // With only new grades nothing about the model can have changed.
    let Document::Study(record) = &plain else {
        unreachable!()
    };
    let copy = Document::Study(Box::new(record.regrade().unwrap()));
    assert_eq!(redacted(&plain, &copy)["comparison"]["regraded_copy"], true);
}
