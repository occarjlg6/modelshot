use super::*;
use messages::{Template, translated};

fn in_each(check: impl Fn(Language) -> String) -> [String; 6] {
    let before = HERE.get();
    let said = Language::ALL.map(|language| {
        speak_here(language);
        check(language)
    });
    HERE.set(before);
    said
}

#[test]
fn tags_of_systems_lead_to_a_language() {
    for (tag, language) in [
        ("en-US", Some(Language::English)),
        ("es", Some(Language::Spanish)),
        ("es_MX.UTF-8", Some(Language::Spanish)),
        ("fr-CA", Some(Language::French)),
        ("de_AT@euro", Some(Language::German)),
        ("PT-br", Some(Language::Portuguese)),
        ("it", Some(Language::Italian)),
        ("ita", None),
        ("ja-JP", None),
        ("C", None),
        ("", None),
    ] {
        assert_eq!(Language::from_tag(tag), language, "{tag}");
    }
    let first = |tags: &[&str]| Language::first_of(tags.iter().map(|t| t.to_string()));
    assert_eq!(first(&["ca-ES", "es-ES", "en"]), Language::Spanish);
    assert_eq!(first(&["ja-JP", "zh-CN"]), Language::English);
    assert_eq!(first(&[]), Language::English);
}

#[test]
fn english_is_what_the_code_says() {
    speak_here(Language::English);
    let name = "gpt-5-mini";
    assert_eq!(t!("New snapshot"), "New snapshot");
    assert_eq!(t!("Open" as verb), "Open");
    assert_eq!(t!("Open {name}", name), "Open gpt-5-mini");
    assert_eq!(
        t!("{done} of {total}, {done} done", done = 1 + 1, total = 5),
        "2 of 5, 2 done"
    );
    // A value may hold braces. It is never read as a text.
    assert_eq!(t!("Open {name}", name = "{name}"), "Open {name}");
    let runs = |n: usize| plural!(n, "1 run is left.", "{n} runs are left.");
    assert_eq!(
        [runs(0), runs(1), runs(2)],
        ["0 runs are left.", "1 run is left.", "2 runs are left."]
    );
    assert_eq!(
        plural!(
            3_u8,
            "{n} answer of {who}",
            "{n} answers of {who}",
            who = name
        ),
        "3 answers of gpt-5-mini"
    );
    assert_eq!(sentence("no plan"), "No plan.");
    assert_eq!(sentence("Really?"), "Really?");
}

#[test]
fn values_and_places_have_to_agree() {
    const {
        assert!(fits("{a} and {b}", &["b", "a"]));
        assert!(!fits("{a} and {b}", &["a"]));
        assert!(!fits("{a}", &["a", "b"]));
        assert!(!fits("{a}", &["ab"]));
        assert!(covers("One answer", &["n"]));
        assert!(fits(r#"Write {"city": "Paris"} or {} or {"#, &[]));
    };
    assert_eq!(fill("{a}{b} {", &[("a", &1), ("b", &"é")]), "1é {");
}

#[test]
fn figures_follow_the_language() {
    assert_eq!(
        in_each(|_| percent(0.6666, 1)),
        [
            "66.7%",
            "66,7\u{a0}%",
            "66,7\u{202f}%",
            "66,7\u{a0}%",
            "66,7%",
            "66,7%"
        ]
    );
    assert_eq!(
        in_each(|_| whole(1_204_u32)),
        ["1,204", "1204", "1\u{202f}204", "1.204", "1.204", "1.204"]
    );
    assert_eq!(
        in_each(|_| whole(1_234_567_u64)),
        [
            "1,234,567",
            "1.234.567",
            "1\u{202f}234\u{202f}567",
            "1.234.567",
            "1.234.567",
            "1.234.567"
        ]
    );
    assert_eq!(in_each(|_| whole(7_u8)), ["7"; 6]);
}

#[test]
fn a_message_is_recognized_by_its_words() {
    let templates: Vec<_> = [
        r#"could not read "{path}". {detail}"#,
        r#"could not read "{path}". {detail} at line {line}, column {column}"#,
        "input exceeds the {limit} MiB limit",
    ]
    .into_iter()
    .filter_map(Template::read)
    .collect();
    let known = |english: &str| match english {
        r#"could not read "{path}". {detail}"# => Some("no se pudo leer {path}. {detail}"),
        r#"could not read "{path}". {detail} at line {line}, column {column}"# => {
            Some("no se pudo leer {path}, línea {line}, columna {column}: {detail}")
        }
        "input exceeds the {limit} MiB limit" => Some("el archivo supera {limit} MiB"),
        "unknown field" => Some("campo desconocido"),
        _ => None,
    };
    let say = |message| translated(message, &templates, &known, 0);
    assert_eq!(
        say(r#"could not read "/a. b/c.json". input exceeds the 4 MiB limit"#).unwrap(),
        "no se pudo leer /a. b/c.json. el archivo supera 4 MiB"
    );
    assert_eq!(
        say(r#"could not read "x". unknown field at line 3, column 14"#).unwrap(),
        "no se pudo leer x, línea 3, columna 14: campo desconocido"
    );
    // The reason of the operating system stays as the system gave it.
    assert_eq!(
        say(r#"could not read "x". Permission denied (os error 13)"#).unwrap(),
        "no se pudo leer x. Permission denied (os error 13)"
    );
    // A name that happens to be a message is still a name.
    assert_eq!(
        say(r#"could not read "unknown field". nothing"#).unwrap(),
        "no se pudo leer unknown field. nothing"
    );
    assert_eq!(say("something else"), None);
}

#[test]
fn a_search_does_not_need_accents() {
    assert_eq!(folded("Información ÑANDÚ"), "informacion nandu");
    assert_eq!(folded("Größe Cœur Ação"), "grosse coeur acao");
    assert_eq!(folded("e\u{301}"), "e");
    assert_eq!(folded("L’exécution\u{a0}: 3\u{202f}%"), "l'execution : 3 %");
}
