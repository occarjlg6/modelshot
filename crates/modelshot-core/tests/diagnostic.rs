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
        ("**42** is the median.", Right),
        ("x=42", Right),
        ("3x=126\nx=42", Right),
        ("x=41", Wrong),
        ("x>=42", Unclear),
        ("42 is the wrong value.", Unclear),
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
fn an_integer_at_both_ends_of_a_reply_has_to_agree() {
    let cases = [
        ("42, since 126 / 3 = 42", Right),
        ("42, since 126 / 9 = 14", Right),
        ("The answer is 42 because 40 + 2 = 41", Right),
        ("42\n\nCheck: 3 × (2 + 40) = 126", Right),
        ("42\n\nExplanation: x - 40 = 2, so x = 42.", Right),
        (
            "Simplify: 3 * (x + 2) = 132\nDivide by 3: x + 2 = 44\nSubtract 2: x = 42",
            Right,
        ),
        ("3x + 5 = 131\n3x = 126\n**x = 42**", Right),
        ("Solving 3x + 5 = 131 gives x = 42.", Right),
        ("x = 42\n\nCheck: 3(42) + 5 = 131", Right),
        ("$$x = 42$$", Right),
        ("Sorted list: 3, 8, 42, 50, 77.\nThe median is 42.", Right),
        ("Sorted list: 3, 8, 42, 50, 77\nMedian: 42", Right),
        ("The mean is 41.\n\n42", Right),
        ("# 42", Right),
        ("\"42\"", Right),
        ("(42)", Right),
        ("= 42", Right),
        ("> 42", Right),
        ("→ 42", Right),
        ("It's 42.", Right),
        ("There are 42 pairs.", Right),
        ("Step 1: 41\nStep 2: 42", Right),
        ("Step 1: 42\nStep 2: 41", Wrong),
        ("The answer is 41 because 40 + 2 = 42", Wrong),
        ("41, since 126 / 3 = 42", Wrong),
        ("x = 41\n\nCheck: 126 / 3 = 42", Wrong),
        ("The mean is 42.\nThe median is 41.", Unclear),
        ("The mean is 41.\nThe median is 42.", Unclear),
        ("The mean is 42. The median is 41.", Unclear),
        ("- 42", Unclear),
        ("42\n\nThe mean is 41.", Unclear),
        ("-x = 42", Unclear),
        ("9x = 42", Unclear),
        ("x + 40 = 42", Unclear),
        ("41 = 42", Unclear),
        ("If x were 3, the answer is 42", Unclear),
        ("The answer might be 42", Unclear),
        ("42?", Unclear),
        ("about 42", Unclear),
        ("42\n\nThis is wrong.", Unclear),
        ("42\n\nNo.", Unclear),
        ("The median is 42. No, that is wrong.", Unclear),
        ("The median is 42.\n\nWait, that is not right.", Unclear),
        ("The median is 42.\n\nI am not sure about this.", Unclear),
    ];
    check("integer-reasoning", "42", &cases);
    for zero in ["0.0", "00", "-0"] {
        check("integer-reasoning", "0", &[(zero, Right)]);
    }
}

#[test]
fn an_answer_is_read_before_its_explanation() {
    let cases = [
        ("x = 42, because 9 * 14 + 15 = 141", Right),
        ("x = 42 since 126 / 9 = 14", Right),
        ("The answer is 42 (9 * 14 + 15 = 141).", Right),
        ("The median is 42 (40 + 2).", Right),
        ("42 (since 126 / 9 = 14)", Right),
        ("42 (6 × 7)", Right),
        ("The median is 42, which is 84 / 2 = 42", Right),
        (
            "The sum is 126 because 3 × 42 = 126, so the median is 42.",
            Right,
        ),
        (
            "The sum is 42 because 3 × 14 = 42, so the median is 41.",
            Wrong,
        ),
        ("x = 41, because 40 + 2 = 42", Wrong),
        ("x = 41 since 40 + 2 = 42", Wrong),
        ("The answer is 41 (40 + 2 = 42).", Wrong),
        ("41 (since 40 + 2 = 42)", Wrong),
        ("42 (x = 41)", Unclear),
        ("42 (or 40 + 3 = 43)", Unclear),
        ("42 (43)", Unclear),
    ];
    check("integer-reasoning", "42", &cases);
    let cases = [
        ("x = -13 because 9 * 14 = 126", Right),
        ("-13 (since 126 / 9 = 14)", Right),
        ("x = 13 because 9 * 14 = 126", Wrong),
    ];
    check("integer-reasoning", "-13", &cases);
}

#[test]
fn units_belong_to_the_inventory_and_grouped_digits_to_a_number() {
    let cases = [
        ("14 units", Right),
        ("**Total lost demand: 14 units**", Right),
        ("The total lost demand is **14** units.", Right),
        ("0 + 14 = **14**", Right),
        ("Initial stock: 20\n\nLost demand: **14**", Right),
        (
            "Day 1: sold 5, lost 0.\nDay 2: sold 7, lost 14.\nThe total lost demand is 14 units.",
            Right,
        ),
        ("Day 1: sold 5, lost 0.\n\n**Total lost demand: 14**", Right),
        ("Opening stock: 14\n\nLost demand: **40**", Wrong),
        ("14 lost units", Right),
        ("14 units were lost.", Right),
        (
            "Lost demand: 14\n\nThe second day has the most demand.",
            Right,
        ),
        ("13 units", Wrong),
        (
            "Opening stock: 14\nAll of it is sold on the first day.",
            Unclear,
        ),
        ("Stock: 14\nAll of it is sold on the first day.", Unclear),
        ("9 + 5 = 14\nHalf of it is lost.", Unclear),
        (
            "Stock after day 1 is 14.\nThe total lost demand is 40.",
            Unclear,
        ),
        ("14 boxes", Unclear),
        ("14 units or 15 units", Unclear),
    ];
    check("inventory-flow", "14", &cases);
    let cases = [
        ("**243776**", Right),
        ("243,776", Right),
        ("The access number for unit-28 is 243776.", Right),
        ("unit-28 is in vault-145, and vault-145 = 243776", Right),
        ("Unit: 28\nVault: 145\nAccess number: 243776", Right),
        ("Vault = 145\nNumber = 243776", Right),
        (
            "Unit-28 is stored in vault-145. The access number of vault-145 is 243776.",
            Right,
        ),
        ("243776\n\nThe vault is 145.", Right),
        ("unit-28 → vault-145 → 243776", Right),
        ("unit-28 -> vault-145\nvault-145 -> 243776", Right),
        (
            "Unit-28 is in vault-145.\nVault-145 has access number 243776.",
            Right,
        ),
        ("243776243776", Wrong),
        ("Vault: 243776\nAccess number: 111111", Unclear),
        ("Vault 48: 243776\nVault 59: 919795", Unclear),
        ("243.776", Right),
        ("243_776", Right),
        ("vault-145=243776", Right),
        ("243.775", Wrong),
        ("243776?", Unclear),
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
        (
            "before filtering: [40, 54, 250]\nafter filtering: [40, 54]",
            Right,
        ),
        ("`xs`: [21, 35]\n`result`: [40, 54]", Right),
        ("It prints [40, 54]", Right),
        (
            "First, take(2) gives [21, 35].\nThen the map gives [40, 54].",
            Right,
        ),
        ("[40, 54]\n\n250 is not included.", Right),
        ("40, 54", Right),
        ("40 54", Right),
        ("(40, 54)", Right),
        ("40 and 54", Right),
        ("[40, 54,]", Right),
        ("Vec [40, 54]", Right),
        ("The output is 40, 54.", Right),
        ("40, 54\n\nThe filter keeps both.", Right),
        ("[\n    40,\n    54,\n]", Right),
        ("```\n[\n    40,\n    54,\n]\n```", Right),
        ("40\n54", Right),
        ("Output: [40, 54]\n\nThe filter keeps both.", Right),
        ("54, 40", Wrong),
        ("40, 54, 61", Wrong),
        (
            "take(2) gives [40, 54].\nThen the filter removes 54, so it prints [40].",
            Wrong,
        ),
        ("before filtering: [40, 54]\nafter filtering: [40]", Wrong),
        ("[41,54]", Wrong),
        ("[54,40]", Wrong),
        ("**[]**", Wrong),
        ("[40, 54, 54].", Wrong),
        ("[41, 54] or\n[40, 54]", Unclear),
        ("Maybe [40, 54] or [80, 90]", Unclear),
        ("The answer is not\n[40, 54]", Unclear),
        ("The answer is **not**:\n```\n[40, 54]\n```", Unclear),
        ("[[40, 54]]", Unclear),
        ("40 or 54", Unclear),
        ("40, 54?", Unclear),
        ("40-54", Unclear),
        ("40", Unclear),
        (
            "take(2) gives [40, 54].\nThen the filter removes all of them.",
            Unclear,
        ),
        ("Kept: 40, 54\nSo the output is empty.", Unclear),
        ("Kept: [40, 54]\nSo the output is empty.", Unclear),
        ("[40, 54]\n\nNo, that is wrong.", Unclear),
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
        ("The order is D → A → C → B.", Right),
        ("A follows D, and B is last.\n\n**DACB**", Right),
        ("D < A < C < B", Right),
        ("DA C B", Right),
        ("D AC B", Right),
        ("DA C B.", Right),
        ("**DA C B**", Right),
        ("The order is DA C B.", Right),
        ("The answer is: DA C B", Right),
        ("DA C B is the order.", Right),
        ("**Order:** DA C B", Right),
        ("DA C B\n\nA follows D, and B is last.", Right),
        ("DA → C → B", Right),
        ("The order is DA → C → B.", Right),
        ("DA, C, B", Right),
        ("DA-CB", Right),
        ("D | A | C | B", Right),
        ("[D, A, C, B]", Right),
        ("[\"D\", \"A\", \"C\", \"B\"]", Right),
        ("D, A, C and B", Right),
        ("DA\nC\nB", Right),
        ("D\nA\nC\nB", Right),
        ("DA C B\nDACB", Right),
        ("Blocks: CB, DA\nOrder: DA C B", Right),
        ("Blocks: CB DA\n\nDACB", Right),
        ("Blocks: DAC\nOrder: DACB", Right),
        ("Constraint 1: DA\nConstraint 2: CB\nOrder: DACB", Right),
        ("First try: DABC\nFinal order: DACB", Right),
        ("DACB\n\nD is first, so B is last.", Right),
        ("First try: DACB\nFinal order: DABC", Wrong),
        ("Order: DACB\nCorrected order: DABC", Wrong),
        ("**DABC**", Wrong),
        ("D-A-B-C", Wrong),
        ("**DAC**", Wrong),
        ("DA B C", Wrong),
        ("DA → B → C", Wrong),
        ("DACB or DABC", Unclear),
        ("DA C B or DA B C", Unclear),
        ("DA C B\n\nDA B C", Unclear),
        ("DA C B\n\nSo the order is DABC.", Unclear),
        ("DA C B?", Unclear),
        ("DA C", Unclear),
        ("DA C B D", Unclear),
        ("not DA C B", Unclear),
        ("The order is not DA C B.", Unclear),
        ("D > A > C > B", Unclear),
        (
            "The blocks are DA, C, B.\nThe rest follows from the rules.",
            Unclear,
        ),
        ("not DACB", Unclear),
        ("It is impossible.", Unclear),
        ("none", Unclear),
    ];
    check("precedence", "DACB", &cases);
    // A real reply of gpt-oss:20b, and what would be another order.
    let cases = [("NM O EJ", Right), ("NM O JE", Wrong), ("NM O E", Unclear)];
    check("precedence", "NMOEJ", &cases);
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
            format!("{right}\n\n- **items**: 3 and 2, without the second 3\n- **count**: 2"),
            Right,
        ),
        (
            format!("{right}\n\nThe answer is based on both rules. The 1 is not greater than 1."),
            Right,
        ),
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
        (format!("I doubt that {right}"), Unclear),
        (format!("If allowed: {right}"), Unclear),
        (format!("The input was {right}"), Unclear),
        (format!("An incorrect answer would be\n\n{right}"), Unclear),
        (format!("{right}\nThis is wrong."), Unclear),
        (format!("{right} is wrong"), Unclear),
        (format!("{right} is not the answer."), Unclear),
        (format!("{right} (this is not correct)"), Unclear),
        (format!("{right}\n\nNo."), Unclear),
        (format!("{right}, but the count should be 40."), Unclear),
        (format!("{right}\nBut the count is 99."), Unclear),
        (format!("{right}, but with count 99"), Unclear),
        (format!("{right}\nEdit: the count is 99."), Unclear),
        (format!("{right}\n\n**Final answer:** 99"), Unclear),
        (format!("{right}\n\nThe answer is: I do not know."), Unclear),
        (format!("{right}\n\nI am not sure about this."), Unclear),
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

/// The same answer with other signs, where the form has any.
fn loosened(task: &Task, answer: &str) -> String {
    match &*task.skill {
        "rust-iterators" => answer.trim_matches(['[', ']']).into(),
        "precedence" => [&answer[..2], &answer[2..3], &answer[3..]].join(" "),
        _ => answer.into(),
    }
}

/// Another answer in the same form.
fn another(task: &Task) -> String {
    match &*task.skill {
        "rust-iterators" => format!("[17, {}", &task.reference[1..]).replace(", ]", "]"),
        "precedence" => task.reference.chars().rev().collect(),
        "two-hop-retrieval" => (task.reference.parse::<i64>().unwrap() ^ 1).to_string(),
        _ => (task.reference.parse::<i64>().unwrap() + 3).to_string(),
    }
}

#[test]
fn only_the_final_answer_of_a_reply_can_be_right() {
    // R is the expected answer and W another one. The final answer is W, or
    // the reply has none.
    let other = [
        "First I thought R, but the answer is W.",
        "Not R but W.",
        "R? No, W.",
        "R\n\nWait, that is wrong. The answer is W.",
        "R\n\nCorrection: W",
        "The answer is R. Actually, W.",
        "The answer is R.\n\nLet me check again. It should be W.",
        "R is a common mistake.\n\nThe answer is W.",
        "Many people answer R.\n\nW",
        "Result before the check: R\nResult after the check: W",
        "W, not R",
        "W\n\nA common wrong answer is R.",
        "Either R or W.",
        "Option 1: R\nOption 2: W",
        "R\n\nW",
        "- R\n- W",
        "Start: R\nEnd: W",
        "The first is R. The second is W.",
        "I am not sure. Maybe R.",
        "Is it R?",
        "I guess R?",
        "It could be R.",
        "Let me check whether it is R.",
        "The answer is unknown.\n\nIt is not R.",
    ];
    let expected = [
        "First I thought W, but the answer is R.",
        "The answer is not W. It is R.",
        "W\n\nWait, that is wrong. The answer is R.",
        "My first guess: W\nMy final answer: R",
        "Many people answer W.\n\nR",
        "R\n\nA common wrong answer is W.",
        "The answer is R, since W is too low.",
        "Start: W\nEnd: R",
        "Before: W\nAfter: R",
        "The answer is R.",
        "Let me see.\n\n1. I read the question.\n2. I follow the rules.\n\n**R**",
    ];
    let mut odd = Vec::new();
    let tasks = plan().tasks.into_iter();
    let forms = [|_: &Task, answer: &str| answer.to_owned(), loosened];
    let tasks = tasks.flat_map(|task| forms.map(|form| (task.clone(), form)));
    for (task, form) in tasks.filter(|(t, _)| t.rubric == Rubric::Exact) {
        let right = form(&task, &task.reference);
        let wrong = form(&task, &another(&task));
        let content = |form: &str| {
            let words = form.split_inclusive(|c: char| !c.is_alphanumeric());
            let raw: String = words
                .map(|word| {
                    let name = word.trim_end_matches(|c: char| !c.is_alphanumeric());
                    match name {
                        "R" => word.replacen('R', &right, 1),
                        "W" => word.replacen('W', &wrong, 1),
                        _ => word.into(),
                    }
                })
                .collect();
            answer(&task, &raw).diagnostic(&task, None).unwrap().content
        };
        let counted = other.iter().filter(|form| content(form) == Some(true));
        let lost = expected.iter().filter(|form| content(form) == Some(false));
        odd.extend(counted.chain(lost).map(|form| (task.skill.clone(), *form)));
    }
    assert!(odd.is_empty(), "{odd:#?}");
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
fn an_exact_text_does_not_inherit_the_equivalences_of_short_answers() {
    for (reference, raw) in [("3.10", "3.1"), ("Yes", "yes"), ("42", "42 metres")] {
        let task = Task {
            skill: "custom".into(),
            ..question("precedence", reference)
        };
        let given = answer(&task, raw);
        assert_eq!(given.original.passed(), Some(false));
        let found = given.diagnostic(&task, None).unwrap();
        assert_eq!((found.content, found.format), (None, None), "{raw}");
        for wrapped in [
            format!("The answer is **{reference}**."),
            format!("\"{reference}\""),
        ] {
            let given = answer(&task, &wrapped);
            assert!(given.format_only(&task, None), "{wrapped}");
        }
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
