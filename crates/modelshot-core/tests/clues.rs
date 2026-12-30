//! What two runs say about the model besides the grades.
use modelshot_core::{
    analysis::*,
    bench::{Plan, Preset, Settings, Task, Track},
    study::*,
};

const ASKED: &str = "asked";

fn plan(repeats: u8) -> Plan {
    let plan = Plan::new(Settings::default(), 49, repeats).unwrap();
    let replay = plan.tasks.iter().filter(|t| t.track == Track::Replay);
    assert_eq!(replay.count(), 6);
    plan
}

/// The second run repeats the Replay questions of the first one.
fn again(first: &Record) -> Plan {
    first.run().plan.recheck(89).unwrap()
}

fn model() -> Model {
    Model::new(Provider::Openai, ASKED.into())
}

/// A run with right answers. `with` sets what the server says about each one,
/// given its position among the answers to its track.
fn run(model: Model, plan: Plan, with: impl Fn(&Task, usize, &mut Response)) -> Record {
    let mut seen = [0, 0];
    let mut observations = Vec::new();
    for task in &plan.tasks {
        for attempt in 1..=plan.repeats {
            let position = &mut seen[usize::from(task.track == Track::Fresh)];
            let mut answer = Response::answer(task.reference.clone());
            with(task, *position, &mut answer);
            *position += 1;
            observations.push(Observation::new(task, attempt, answer, None).unwrap());
        }
    }
    Record::new(model, plan, None, observations).unwrap()
}

/// A run in which each Replay answer took so many reasoning tokens. Those of
/// the other track are far off, and nothing may count them.
fn thinking(plan: Plan, tokens: &[Option<u64>]) -> Record {
    run(model(), plan, |task, i, answer| {
        answer.usage.reasoning = match task.track {
            Track::Replay => tokens[i],
            Track::Fresh => Some(1_000_000 * (i as u64 + 1)),
        }
    })
}

fn known(tokens: [u64; 6]) -> [Option<u64>; 6] {
    tokens.map(Some)
}

fn compared(first: &Record, second: &Record) -> Comparison {
    compare(first, second, None, 0.05).unwrap()
}

fn reasoned(before: &[Option<u64>], after: &[Option<u64>]) -> Option<Reasoning> {
    let first = thinking(plan(1), before);
    let second = thinking(again(&first), after);
    compared(&first, &second).reasoning
}

#[test]
fn reasoning_is_told_when_most_questions_and_their_sum_moved_the_same_way() {
    let before = known([100; 6]);
    for (after, shift, change) in [
        (known([50; 6]), Some(Shift::Less), 0.5),
        (known([200; 6]), Some(Shift::More), 1.),
        // A tenth is enough and a little less is not.
        (known([90; 6]), Some(Shift::Less), 0.1),
        (known([91; 6]), None, 0.09),
        (known([109; 6]), None, 0.09),
        // Five against one can be chance, however large.
        (known([10, 10, 10, 10, 10, 101]), None, 0.7483),
        // One question of six says nothing about the rest.
        (known([5_000, 100, 100, 100, 100, 100]), None, 8.1667),
        (before, None, 0.),
    ] {
        let found = reasoned(&before, &after).unwrap();
        assert_eq!(found.shift, shift, "{after:?}");
        assert!((found.change().unwrap() - change).abs() < 1e-4, "{found:?}");
        assert_eq!((found.questions, found.before), (6, 600));
    }
}

#[test]
fn a_few_long_answers_do_not_turn_the_direction() {
    // With six questions the exact test does not allow for one that goes the
    // other way.
    let settings = Settings {
        preset: Preset::Standard,
        ..Settings::default()
    };
    let first = Plan::new(settings, 49, 1).unwrap();
    let count = first.tasks.iter().filter(|t| t.track == Track::Replay);
    let count = count.count();
    assert!(count >= 9, "{count}");
    let before = vec![Some(100); count];
    let mut after = vec![Some(50); count];
    after[0] = Some(50_000);
    let first = thinking(first, &before);
    let second = thinking(again(&first), &after);
    let found = compared(&first, &second).reasoning.unwrap();
    assert!(found.p <= 0.05 && found.less == count - 1 && found.after > found.before);
    assert_eq!(found.shift, None);
}

#[test]
fn a_model_that_did_not_reason_before_has_no_percentage() {
    let found = reasoned(&known([0; 6]), &known([40; 6])).unwrap();
    assert_eq!((found.shift, found.change()), (Some(Shift::More), None));
    let found = reasoned(&known([40; 6]), &known([0; 6])).unwrap();
    assert_eq!((found.shift, found.change()), (Some(Shift::Less), Some(1.)));
    let found = reasoned(&known([0; 6]), &known([0; 6])).unwrap();
    assert_eq!((found.shift, found.change()), (None, None));
}

#[test]
fn an_unknown_count_is_left_out_and_is_no_zero() {
    assert_eq!(reasoned(&known([100; 6]), &[None; 6]), None);
    let mut after = known([10; 6]);
    after[2] = None;
    let found = reasoned(&known([100; 6]), &after).unwrap();
    assert_eq!((found.questions, found.before, found.after), (5, 500, 50));
    // Five questions are too few for the exact test.
    assert_eq!(found.shift, None);

    // Neither is an answer that never arrived or was cut off.
    let first = thinking(plan(1), &known([100; 6]));
    let second = run(model(), again(&first), |_, i, answer| {
        if i == 0 {
            *answer = Response::unavailable(Status::Timeout);
        } else if i == 1 {
            answer.status = Status::Truncated;
        }
        answer.usage.reasoning = Some(10);
    });
    let found = compared(&first, &second).reasoning.unwrap();
    assert_eq!((found.questions, found.before, found.after), (4, 400, 40));
}

#[test]
fn several_attempts_count_as_one_question() {
    let first = thinking(plan(3), &[Some(100); 18]);
    let mut after = [Some(50); 18];
    // An attempt that went the other way, and one without a count.
    after[0] = Some(120);
    after[17] = None;
    let second = thinking(again(&first), &after);
    let found = compared(&first, &second).reasoning.unwrap();
    assert_eq!((found.questions, found.less, found.more), (6, 6, 0));
    assert_eq!((found.before, found.after), (1_700, 920));
    assert_eq!(found.shift, Some(Shift::Less));
}

#[test]
fn reasoning_is_compared_for_the_same_request_alone() {
    let first = thinking(plan(1), &known([100; 6]));
    let with = |change: &dyn Fn(&mut Model)| {
        let mut asked = model();
        change(&mut asked);
        let second = run(asked, again(&first), |_, _, answer| {
            answer.usage.reasoning = Some(10);
        });
        compared(&first, &second).reasoning
    };
    let request: [&dyn Fn(&mut Model); 5] = [
        &|m| m.requested = "another".into(),
        &|m| m.provider = Provider::Openrouter,
        &|m| m.reasoning_effort = Some("low".into()),
        &|m| m.max_output_tokens = Some(900),
        &|m| m.system_prompt = Some("Be brief.".into()),
    ];
    for change in request {
        assert_eq!(with(change), None);
    }
    // How long to wait does not reach the model, and an older file can lack
    // the address.
    let around: [&dyn Fn(&mut Model); 3] =
        [&|m| m.timeout_seconds += 1, &|m| m.retries += 1, &|m| {
            m.endpoint = None
        }];
    for change in around {
        assert_eq!(with(change).unwrap().shift, Some(Shift::Less));
    }
}

/// Two runs in which the server says a name and a version for each answer.
fn named(
    before: impl Fn(usize) -> (Option<&'static str>, Option<&'static str>),
    after: impl Fn(usize) -> (Option<&'static str>, Option<&'static str>),
) -> Comparison {
    let says = |of: &dyn Fn(usize) -> (Option<&'static str>, Option<&'static str>), plan: Plan| {
        run(model(), plan, |task, i, answer| {
            let i = i + if task.track == Track::Fresh { 6 } else { 0 };
            let (name, version) = of(i);
            answer.returned_model = name.map(Into::into);
            answer.model_version = version.map(Into::into);
        })
    };
    let first = says(&before, plan(1));
    let second = says(&after, again(&first));
    compared(&first, &second)
}

fn names(of: &std::collections::BTreeSet<String>) -> Vec<&str> {
    of.iter().map(String::as_str).collect()
}

#[test]
fn another_model_is_counted_and_named() {
    let result = named(
        |_| (Some("old"), None),
        |i| (Some(if i < 5 { "new" } else { "old" }), None),
    );
    let found = result.other_model.unwrap();
    assert_eq!((found.answers, found.known), (5, 12));
    assert_eq!(names(&found.before), ["old"]);
    assert_eq!(names(&found.after), ["new"]);
    // One note says it. The changed settings leave it out.
    assert_eq!(result.configuration_changes.len(), 1);
    assert_eq!(result.other_changes, 0);
}

#[test]
fn a_version_is_named_with_its_model() {
    let result = named(|_| (Some("m"), Some("1")), |_| (Some("m"), Some("2")));
    let found = result.other_model.unwrap();
    assert_eq!((found.answers, found.known), (12, 12));
    assert_eq!(names(&found.before), ["m 1"]);
    assert_eq!(names(&found.after), ["m 2"]);
    let result = named(|_| (None, Some("1")), |_| (None, Some("2")));
    let found = result.other_model.unwrap();
    assert_eq!(names(&found.before), ["1"]);
}

#[test]
fn an_absent_or_equal_name_is_no_other_model() {
    let same = |_| (Some("m"), Some("1"));
    assert_eq!(named(same, same).other_model, None);
    assert_eq!(named(same, |_| (None, None)).other_model, None);
    assert_eq!(named(|_| (None, None), same).other_model, None);
    assert_eq!(named(same, |_| (Some(" "), None)).other_model, None);
    // The count is of the answers with a name in both runs.
    let result = named(
        |_| (Some("old"), None),
        |i| ((i % 2 == 0).then_some("new"), None),
    );
    let found = result.other_model.unwrap();
    assert_eq!((found.answers, found.known), (6, 6));
}

#[test]
fn a_model_that_somebody_chose_is_not_reported_as_another_one() {
    let says = |asked: &str, plan| {
        run(
            Model::new(Provider::Openai, asked.into()),
            plan,
            |_, _, answer| {
                answer.returned_model = Some(asked.into());
            },
        )
    };
    let first = says("one", plan(1));
    let result = compared(&first, &says("two", again(&first)));
    assert_eq!(result.other_model, None);
    // The model that was asked for, and what the server says.
    assert_eq!(result.configuration_changes.len(), 2);
    assert_eq!(result.other_changes, 2);
}

/// The note on the names must not hide another change of the server.
#[test]
fn what_else_the_server_reports_is_still_counted() {
    let says = |name: &str, setup: &str, plan| {
        run(model(), plan, |_, _, answer| {
            answer.returned_model = Some(name.into());
            answer.system_fingerprint = Some(setup.into());
        })
    };
    let first = says("old", "a", plan(1));
    let both = compared(&first, &says("new", "b", again(&first)));
    assert!(both.other_model.is_some());
    assert_eq!(both.other_changes, 1);
    let setup = compared(&first, &says("old", "b", again(&first)));
    assert_eq!((setup.other_model, setup.other_changes), (None, 1));
}

#[test]
fn a_copy_with_new_grades_has_neither_clue() {
    let first = run(model(), plan(1), |_, _, answer| {
        answer.returned_model = Some("m".into());
        answer.usage.reasoning = Some(100);
    });
    let grade = Review {
        reviewer: "fixture".into(),
        recorded_ms: 200,
        judge: None,
        verdict: Verdict {
            marks: vec![Mark {
                pass: false,
                evidence: "Another reading".into(),
            }],
        },
    };
    let copy = first.review("replay-001", 1, grade).unwrap();
    let result = compared(&first, &copy);
    assert!(result.regraded_copy);
    assert_eq!(result.other_model, None);
    assert_eq!(result.reasoning.unwrap().shift, None);
}
