// BBEH evaluation rules adapted to Rust from Google LLC (2025), Apache-2.0.
// See examples/BBEH-APACHE-2.0.txt and examples/BBEH.md.
//! Deterministic Modelshot BBEH v1 adapter. See examples/BBEH.md for provenance.
//! The forgiving rules are specific to this benchmark, never to exact answers.
fn extract(raw: &str) -> String {
    let mut s = raw.trim();
    for marker in [
        "The answer is:",
        "The final answer is ",
        "The final answer is: ",
        "The answer is ",
    ] {
        if let Some((_, tail)) = s.rsplit_once(marker) {
            s = tail.trim();
        }
    }
    s = s.strip_suffix('.').unwrap_or(s);
    if let Some(v) = s.strip_prefix('$').and_then(|v| v.strip_suffix('$')) {
        s = v;
    }
    for wrapper in ["boxed{", "text{", "texttt{"] {
        if let Some((_, inner)) = s.strip_suffix('}').and_then(|v| v.split_once(wrapper)) {
            s = inner;
        }
    }
    let text = s.to_lowercase().replace(", ", ",").replace("**", "");
    let line = text.split('\n').next().unwrap_or_default();
    line.strip_suffix('.').unwrap_or(line).to_owned()
}

pub(super) fn matches(raw: &str, reference: &str) -> bool {
    let a = extract(raw);
    let b = reference.trim().to_lowercase().replace(", ", ",");
    let single = |x: &str, y: &str| y.chars().count() == 1 && x == format!("({y})");
    a == b
        || single(&a, &b)
        || single(&b, &a)
        || matches!((a.parse::<f64>(),b.parse::<f64>()),(Ok(x),Ok(y)) if x==y)
        || a.replace('\'', "") == b.replace('\'', "")
        || a == format!("[{b}]")
        || b == format!("[{a}]")
        || a.strip_suffix('?') == Some(b.as_str())
}

#[test]
fn reference_cases() {
    for (response, expected, pass) in [
        (r"Ok The final answer is: \boxed{4}.", "4", true),
        ("The final answer is: 2, 3, 4", "2,3,4", true),
        ("The answer is: (A)", "b", false),
        ("The answer is: **25**\nHere's why.", "25.0", true),
        ("The answer is: **25**\nHere's why.", "26.0", false),
    ] {
        assert_eq!(matches(response, expected), pass);
    }
}
