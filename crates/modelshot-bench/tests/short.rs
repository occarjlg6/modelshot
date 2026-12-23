//! What the short-answer rule reads and accepts. A snapshot is graded again
//! when it is opened, so no line of the tables may ever change its result.
use modelshot_bench::short::{
    Flaw, Reading, decimal, flaw, read, read_for, retracted, unexplained,
};
use std::{
    collections::BTreeMap,
    time::{Duration, Instant},
};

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

/// A question with a reference and the replies that get credit for it or not.
#[derive(serde::Deserialize)]
struct Asked {
    question: String,
    reference: String,
    right: Vec<String>,
    wrong: Vec<String>,
}

#[test]
fn the_question_tells_which_units_and_options_count() {
    let table = include_str!("short/asked.json");
    let table: BTreeMap<String, Vec<Asked>> = serde_json::from_str(table).unwrap();
    let mut wrong = Vec::new();
    for (theme, cases) in &table {
        for case in cases {
            let right = case.right.iter().map(|reply| (reply, true));
            for (reply, right) in right.chain(case.wrong.iter().map(|reply| (reply, false))) {
                let reading = read_for(&case.question, reply);
                if reading.answers(&case.reference, &case.question) != right {
                    wrong.push(format!(
                        "{theme}: {:?}: {reply:?} for {:?} is {reading:?}",
                        case.question, case.reference
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn an_answer_is_told_from_a_line_that_is_none() {
    for (reference, reply, answer) in [
        ("85 minutes", "1 hour 25 minutes", true),
        ("2.5", "2 euros and 50 cents", true),
        ("85", "The answer is: about an hour and a half", true),
        ("85", "It takes a while.", false),
        ("Paris", "Lyon", true),
        ("Paris", "The capital is Paris", false),
        ("Paris", "", false),
    ] {
        assert_eq!(read(reply).brief(reference), answer, "{reply:?}");
    }
}

#[test]
fn an_answer_with_a_unit_that_the_question_does_not_name_is_told_apart() {
    for (reference, reply) in [
        ("85", "The answer is: 85 minutes"),
        ("85 minutes", "85"),
        ("42", "It is 42 €."),
        ("12.5", "$12.50"),
        ("7", "The answer is: 7 red apples"),
        ("30 km/h", "**30**"),
    ] {
        let reading = read(reply);
        assert!(!reading.matches(reference), "{reply:?} for {reference:?}");
        assert!(reading.unnamed(reference), "{reply:?} for {reference:?}");
    }
    for (reference, reply) in [
        ("85", "The answer is: 86 minutes"),
        ("85 minutes", "85 hours"),
        ("85", "85 or 86 minutes"),
        ("Paris", "London"),
        ("B", "5 minutes"),
    ] {
        let reading = read(reply);
        assert!(!reading.unnamed(reference), "{reply:?} for {reference:?}");
    }
}

#[test]
fn long_questions_and_replies_take_little_time() {
    let long = |piece: &str| piece.repeat((1 << 16) / piece.len());
    let options = "(A) red (B) green ";
    // Every list was compared with the whole text after it, which took minutes.
    let questions = [
        "1) x 2) y ",
        options,
        "a a a ",
        "in km ",
        "5 h ",
        "5 kW to W? ",
    ];
    let mut texts = questions
        .map(|piece| (piece, "The answer is: 2) y".to_owned()))
        .to_vec();
    let replies = [
        "It is the green one. ",
        "B) Blue: a color.\n",
        "A\n",
        "A > ",
    ];
    texts.extend(replies.map(|piece| (options, format!("A\n\n{}", long(piece)))));
    for (piece, reply) in texts {
        let question = long(piece);
        let start = Instant::now();
        read_for(&question, &reply).answers("2", &question);
        let time = start.elapsed();
        assert!(
            time < Duration::from_secs(20),
            "{reply:.40?} to {piece:?} took {time:?}"
        );
    }
}

/// The texts of strangers are read again whenever a snapshot is opened, so none of them
/// may stop the program.
#[test]
fn strange_texts_never_stop_the_reading() {
    let pieces = [
        "\u{1680}",
        "\u{3000}",
        "\u{2028}",
        "\u{85}",
        "\u{200b}",
        "\u{e000}",
        "\u{e003}",
        "\u{301}",
        "İ",
        "ẞ",
        "ﬁ",
        "ª",
        "½",
        "漢字。",
        "😀",
        "\\frac{",
        "\\boxed{",
        "$",
        "**",
        "```",
        "(",
        "]",
        "-",
        "/",
        ":",
        "%",
        "^",
        "1e400",
        "1/0",
        "4294967295",
        "150000000 h",
        "99:99",
        "170141183460469231731687303715884105728",
        "31/02/2024",
        "0000-00-00",
        "24:00",
        "8 PM",
        "March 15, 2024",
        "A)",
        "\n",
        "or",
        "not",
        "Actually, ",
        "The answer is: ",
    ];
    let table = include_str!("short/asked.json");
    let table: BTreeMap<String, Vec<Asked>> = serde_json::from_str(table).unwrap();
    let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
    let mut below = |size: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        usize::try_from(seed % size as u64).unwrap()
    };
    let mut strange = |text: &str| {
        let mut words: Vec<_> = text.split(' ').collect();
        for _ in 0..below(4) {
            words.insert(below(words.len() + 1), pieces[below(pieces.len())]);
        }
        words.join([" ", "", "\u{1680}"][below(8).min(2)])
    };
    for case in table.values().flatten() {
        let question = strange(&case.question);
        for reply in case.right.iter().chain(&case.wrong).take(1) {
            let reading = read_for(&question, &strange(reply));
            for reference in [case.reference.as_str(), "150000000"] {
                reading.answers(reference, &question);
            }
        }
    }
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
        also: None,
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
                also: Some("42".into()),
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
