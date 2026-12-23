//! What a second look finds in answers that got no points.
use modelshot_core::{
    bench::{Plan, Preset, Rubric, Settings, Task},
    study::*,
};

/// The right answer in another form, another answer, or no clear answer.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Is {
    Right,
    Wrong,
    Unclear,
}
use Is::{Right, Unclear, Wrong};

fn plan() -> Plan {
    let settings = Settings {
        preset: Preset::Standard,
        repository: true,
        ..Settings::default()
    };
    Plan::new(settings, 4242, 1).unwrap()
}

fn question(skill: &str, reference: &str) -> Task {
    let task = plan().tasks.into_iter().find(|t| t.skill == skill).unwrap();
    Task {
        reference: reference.into(),
        ..task
    }
}

fn answer(task: &Task, raw: &str) -> Observation {
    Observation::new(task, 1, Response::answer(raw.into()), None).unwrap()
}

fn check(skill: &str, reference: &str, cases: &[(&str, Is)]) {
    let task = question(skill, reference);
    let mut odd = Vec::new();
    for (raw, is) in cases {
        let given = answer(&task, raw);
        // None of this changes a grade.
        assert_eq!(given.original.passed(), Some(false), "{raw:?}");
        let found = given.diagnostic(&task, None).unwrap();
        let content = match is {
            Right => Some(true),
            Wrong => Some(false),
            Unclear => None,
        };
        let as_told = (found.content, found.format) == (content, Some(false))
            && given.format_only(&task, None) == (*is == Right)
            && found.unclear() == (*is == Unclear);
        if !as_told {
            odd.push(format!("{raw:?} is {is:?}, not {}", found.label()));
        }
    }
    assert!(odd.is_empty(), "{skill}\n{}", odd.join("\n"));
}

#[test]
fn an_integer_is_found_among_other_text() {
    let cases = [
        ("**42**", Right),
        ("42.", Right),
        ("42.0", Right),
        ("+42", Right),
        ("042", Right),
        (" 42\n", Right),
        ("```\n42\n```", Right),
        ("$\\boxed{42}$", Right),
        ("42 (the fourth of seven)", Right),
        ("x = 42", Right),
        ("The answer is 42.", Right),
        ("The answer is:\n\n42", Right),
        ("The median is **42**.", Right),
        ("Sorted: 1, 42, 77.\n\n**Answer:** 42", Right),
        ("I sort the list.\nThe middle value is 42.\n\n42", Right),
        ("The value 41 is not in the list, so:\n42", Right),
        ("The value 41 is not in the list.\n\n**42**", Right),
        ("<think>41? No.</think>\n**42**", Right),
        ("**41**", Wrong),
        ("The answer is 41.", Wrong),
        ("42.5", Wrong),
        ("**-42**", Wrong),
        ("42 or 43", Unclear),
        ("41 and 42", Unclear),
        ("41/42", Unclear),
        ("The answer is 42 or 43.", Unclear),
        ("The answer is 42. Actually, 41.", Unclear),
        ("The answer is 41. Actually, 42.", Unclear),
        ("**Answer:** 41\n\nThe answer is 42", Unclear),
        ("not 42", Unclear),
        ("The answer is not 42", Unclear),
        ("Perhaps:\n42", Unclear),
        ("The answer is not\n42", Unclear),
        ("**This is not the answer:**\n\n42", Unclear),
        ("The wrong answer would be 42", Unclear),
        ("42 (or 43)", Unclear),
        ("42 (not certain)", Unclear),
        ("42 milliseconds", Unclear),
        ("The answer is 42 milliseconds.", Unclear),
        ("42 %", Unclear),
        ("4 2", Unclear),
        ("forty", Unclear),
        ("It is between 40 and 45.", Unclear),
        ("I cannot tell.", Unclear),
        ("", Unclear),
    ];
    check("integer-reasoning", "42", &cases);
}

#[test]
fn units_belong_to_the_inventory_and_grouped_digits_to_a_number() {
    let cases = [
        ("14 units", Right),
        ("**Total lost demand: 14 units**", Right),
        ("The total lost demand is **14** units.", Right),
        ("0 + 14 = **14**", Right),
        ("13 units", Wrong),
        ("14 boxes", Unclear),
        ("14 units or 15 units", Unclear),
    ];
    check("inventory-flow", "14", &cases);
    let cases = [
        ("**243776**", Right),
        ("243,776", Right),
        ("The access number for unit-28 is 243776.", Right),
        ("unit-28 is in vault-145, and vault-145 = 243776", Right),
        ("243776243776", Wrong),
        ("**194582**", Wrong),
        ("243776 or 194582", Unclear),
        ("243 or 776", Unclear),
        ("vault-145", Unclear),
    ];
    check("two-hop-retrieval", "243776", &cases);
}

#[test]
fn a_vector_is_the_same_with_other_spaces() {
    let cases = [
        ("[40,54]", Right),
        ("[ 40, 54 ]", Right),
        ("`[40, 54]`", Right),
        ("vec![40, 54]", Right),
        ("The output is `[40, 54]`.", Right),
        ("The output is:\n\n```\n[40, 54]\n```", Right),
        ("- 21 + 19 = 40\n- 35 + 19 = 54\n\n[40, 54]", Right),
        ("- 250 + 19 = 269, not included\n\n**[40, 54]**", Right),
        ("[41,54]", Wrong),
        ("[54,40]", Wrong),
        ("**[]**", Wrong),
        ("[40, 54, 54].", Wrong),
        ("[41, 54] or\n[40, 54]", Unclear),
        ("Maybe [40, 54] or [80, 90]", Unclear),
        ("The answer is not\n[40, 54]", Unclear),
        ("The answer is **not**:\n```\n[40, 54]\n```", Unclear),
        ("[40, 54", Unclear),
        ("It panics.", Unclear),
    ];
    check("rust-iterators", "[40, 54]", &cases);
}

#[test]
fn letters_are_the_same_with_signs_between_them() {
    let cases = [
        ("**DACB**", Right),
        ("D A C B", Right),
        ("D, A, C, B", Right),
        ("D → A → C → B", Right),
        ("dacb", Right),
        ("The order is **DACB**.", Right),
        ("A follows D, and B is last.\n\n**DACB**", Right),
        ("**DABC**", Wrong),
        ("D-A-B-C", Wrong),
        ("**DAC**", Wrong),
        ("DACB or DABC", Unclear),
        ("not DACB", Unclear),
        ("It is impossible.", Unclear),
        ("none", Unclear),
    ];
    check("precedence", "DACB", &cases);
}

#[test]
fn an_object_is_found_around_text() {
    let right = r#"{"items": [3, 2], "count": 2}"#;
    let wrong = r#"{"items": [3], "count": 1}"#;
    let cases = [
        (format!("```json\n{right}\n```"), Right),
        (format!("Here it is:\n{right}"), Right),
        (format!("{right}\nThe list has no duplicates."), Right),
        (format!("{right}\n\nAgain:\n{right}"), Right),
        (
            format!("The duplicate 3 is not kept, so:\n```json\n{right}\n```"),
            Right,
        ),
        (r#"{"items": [3, 2], "count": 2, "more": 1}"#.into(), Right),
        (
            format!(r#"First {{"items": [3, 3, 2]}} and then {right}"#),
            Right,
        ),
        (format!("```json\n{wrong}\n```"), Wrong),
        (r#"{"items": [3, 2]}"#.into(), Wrong),
        (format!("{wrong} or {right}"), Unclear),
        (format!("{right} or something else"), Unclear),
        (format!("Maybe {right}"), Unclear),
        (format!("{wrong}\n\nWait, it is:\n{right}"), Unclear),
        (format!("{right}\nActually, that is wrong."), Unclear),
        (format!("The answer is not {right}"), Unclear),
        (r#"{"items": [3, 2], "count": "#.into(), Unclear),
        ("[3, 2]".into(), Unclear),
        ("There are two.".into(), Unclear),
    ];
    let cases: Vec<_> = cases.iter().map(|(raw, is)| (&**raw, *is)).collect();
    check("json-constraints", r#"{"items":[3,2],"count":2}"#, &cases);
}

#[test]
fn every_built_in_question_is_covered() {
    let plan = plan();
    let mut skills: Vec<_> = plan.tasks.iter().map(|t| &*t.skill).collect();
    skills.sort_unstable();
    skills.dedup();
    assert_eq!(skills.len(), 8);
    for task in &plan.tasks {
        let strict = answer(task, &task.reference);
        let found = strict.diagnostic(task, None).unwrap();
        assert_eq!((found.content, found.format), (Some(true), Some(true)));
        assert!(strict.missed(task, None).is_none());
        for raw in [
            format!("```\n{}\n```", task.reference),
            format!("I worked it out.\n\n{}", task.reference),
        ] {
            let given = answer(task, &raw);
            assert_eq!(given.original.passed(), Some(false));
            assert!(given.format_only(task, None), "{}: {raw}", task.skill);
        }
        let missed = answer(task, "I do not know.").missed(task, None);
        assert!(missed.unwrap().unclear(), "{}", task.skill);
    }
}

#[test]
fn the_form_of_another_benchmark_stays_unknown() {
    // Its author can give a skill the name of a built-in one.
    for (skill, reference) in [("capitals", "Paris"), ("precedence", "Paris")] {
        let task = Task {
            skill: skill.into(),
            rubric: Rubric::Exact,
            ..question("precedence", reference)
        };
        let given = answer(&task, "**Paris**");
        assert!(given.format_only(&task, None));
        let given = answer(&task, "London");
        let found = given.diagnostic(&task, None).unwrap();
        assert_eq!((found.content, found.format), (None, None));
        assert!(!found.unclear());
    }
}

#[test]
fn a_long_answer_is_cut_where_it_is_told() {
    let task = question("rust-iterators", "[40, 54]");
    let long = format!("**{:?}**", vec![200; 90]);
    let found = answer(&task, &long).diagnostic(&task, None).unwrap();
    assert_eq!(found.content, Some(false));
    let told = found.answer.unwrap();
    assert!(told.ends_with('…') && told.chars().count() == 161);
}

#[test]
fn the_answer_that_was_read_is_told() {
    let read = |skill, reference, raw| {
        let task = question(skill, reference);
        let found = answer(&task, raw).diagnostic(&task, None).unwrap();
        found.answer
    };
    let said = |raw| read("integer-reasoning", "42", raw);
    assert_eq!(said("The median is **42**.").as_deref(), Some("42"));
    assert_eq!(said("42 or 43").as_deref(), Some("42 or 43"));
    // The whole answer is on the page already.
    assert_eq!(said("41"), None);
    assert_eq!(said("```\n42\n```"), None);
    let object = "The list is:\n{\n  \"items\": [3],\n  \"count\": 1\n}";
    let told = read("json-constraints", r#"{"count":1,"items":[3]}"#, object);
    assert_eq!(told.as_deref(), Some(r#"{"count":1,"items":[3]}"#));
}
