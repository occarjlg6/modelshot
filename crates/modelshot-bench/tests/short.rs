//! What the short-answer rule reads and accepts. A snapshot is graded again
//! when it is opened, so no line of the two tables may ever change its result.
use modelshot_bench::short::{Reading, decimal, read};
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
            "A) Paris\nB) London",
            Reading::Several("A) Paris … B) London".into()),
        ),
        ("<think>The answer is 42", Reading::None),
        (" \n", Reading::None),
    ] {
        assert_eq!(read(reply), expected, "{reply:?}");
    }
}
