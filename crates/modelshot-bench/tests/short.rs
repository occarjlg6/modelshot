//! What the short-answer rule reads and accepts. A snapshot is graded again
//! when it is opened, so no line of the two tables may ever change its result.
use modelshot_bench::short::{Flaw, Reading, decimal, flaw, read, retracted, unexplained};
use std::collections::BTreeMap;

/// Pairs of a reply and a reference, by what they show.
type Table = BTreeMap<String, Vec<(String, String)>>;

fn all(table: &str, right: bool) {
    let table: Table = serde_json::from_str(table).unwrap();
    let mut wrong = Vec::new();
    for (theme, cases) in &table {
        for (reply, reference) in cases {
            let reading = read(reply);
            if reading.matches(reference) != right {
                wrong.push(format!(
                    "{theme}: {reply:?} for {reference:?} is {reading:?}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_right_answer_counts_in_every_usual_form() {
    all(include_str!("short/right.json"), true);
}

#[test]
fn another_answer_never_counts() {
    all(include_str!("short/wrong.json"), false);
}

#[test]
fn an_author_can_mean_thousands_by_a_point_before_three_digits() {
    for text in ["1.234", "-1.234", "12.500 €", "$999.000"] {
        assert!(decimal(text), "{text}");
    }
    for text in [
        "1234",
        "1,234",
        "3.14",
        "0.125",
        "1234.567",
        "1.234.567",
        "1.234,5",
        "192.168.0.100",
        "Paris",
    ] {
        assert!(!decimal(text), "{text}");
    }
}

#[test]
fn a_reading_shows_what_the_reply_answers() {
    let answer = |text: &str, announced| Reading::Answer {
        text: text.into(),
        announced,
        boxed: None,
    };
    for (reply, expected) in [
        (
            "So, 6 × 7 = 42.\n\n**The answer is: 42**",
            answer("42", true),
        ),
        (r"$\boxed{\text{42 minutes}}$", answer("42 minutes", true)),
        ("**42**\n\nThat is six times seven.", answer("42", false)),
        ("Six times seven is the answer.\n\n42", answer("42", false)),
        (
            "I cannot answer that.",
            answer("I cannot answer that.", false),
        ),
        (
            "The answer is 42. Actually, 41.",
            Reading::Several("42. … Actually, 41.".into()),
        ),
        (
            "The answer is: 42\n\nThis is wrong.",
            Reading::Several("42 … This is wrong.".into()),
        ),
        (
            "A) Paris\nB) London",
            Reading::Several("A) Paris … B) London".into()),
        ),
        ("The answer is:\n- Ana\n- Ben", answer("Ana, Ben", true)),
        ("~~41~~ 42", answer("42", false)),
        (
            "It arrives at 11:05, so it is 85 minutes.",
            answer("85 minutes", true),
        ),
        (
            r"$\boxed{42}\text{ km}$",
            Reading::Answer {
                text: "42 km".into(),
                announced: true,
                boxed: Some("42".into()),
            },
        ),
        ("<think>The answer is 42", Reading::None),
        (" \n", Reading::None),
    ] {
        assert_eq!(read(reply), expected, "{reply:?}");
    }
}

#[test]
fn an_answer_is_told_from_its_reason_and_from_what_takes_it_back() {
    for (text, answer) in [
        ("8, because 126 / 9 = 14", "8,"),
        ("= 8 since 126 / 9 = 14", "8"),
        ("# 42. It is the median.", "42."),
        ("[40, 54]", "[40, 54]"),
    ] {
        assert_eq!(unexplained(text), answer);
    }
    for after in [
        " is wrong",
        "\nThis is wrong.",
        "\n\nNo.",
        ". Wait, no.",
        "\nEdit: it is 43.",
    ] {
        assert!(retracted(after), "{after:?}");
    }
    for after in [
        "",
        " is right.",
        "\n\nThe list has no duplicates.",
        "\n\nNo other option fits.",
    ] {
        assert!(!retracted(after), "{after:?}");
    }
}

#[test]
fn an_answer_that_no_reply_can_match_is_refused() {
    let long = "Paris ".repeat(100);
    for (reference, why) in [
        ("Ana\nBen", Flaw::Lines),
        (&long, Flaw::Long),
        ("1,234", Flaw::Comma),
        ("1,234 m", Flaw::Comma),
        ("between 1,234 and 2,345", Flaw::Comma),
        ("**", Flaw::Unread),
    ] {
        assert_eq!(flaw(reference), Some(why), "{reference:?}");
    }
    for reference in [
        "42",
        "1.234",
        "1,234,567",
        "1.234,5",
        "Ana, Ben",
        "[1, 234]",
    ] {
        assert_eq!(flaw(reference), None, "{reference:?}");
    }
}
