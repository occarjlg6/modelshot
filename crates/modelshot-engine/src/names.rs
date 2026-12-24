//! What people call the providers, the benchmarks and their parts, in both
//! clients. The recorded names stay as they are in every file.
use modelshot_core::{
    bench::{Plan, Preset},
    study::Provider,
};

pub fn provider(provider: Provider) -> &'static str {
    match provider {
        Provider::Mock => "Simulation (offline)",
        Provider::Manual => "Manual import",
        Provider::Compatible => "Local OpenAI-compatible",
        Provider::Ollama => "Ollama",
        Provider::Openai => "OpenAI",
        Provider::Gemini => "Google Gemini",
        Provider::Openrouter => "OpenRouter",
        Provider::Anthropic => "Anthropic",
    }
}

/// Where a server on this computer listens unless it was told otherwise.
pub fn usual_address(provider: Provider) -> &'static str {
    match provider {
        Provider::Ollama => "http://127.0.0.1:11434",
        _ => "http://127.0.0.1:8080",
    }
}

/// The scripted answers of the simulation. Their recorded names say nothing
/// to a person.
pub fn simulation(name: &str) -> &str {
    match name {
        // The first two were called otherwise in the first format.
        "perfect" | "Baseline" => "All correct",
        "regressed" | "Regressed" => "Some incorrect",
        "flaky" => "Some unavailable",
        "example" => "Example model",
        _ => name,
    }
}

pub fn preset(preset: Preset) -> &'static str {
    match preset {
        Preset::Quick => "Quick",
        Preset::Standard => "Standard",
        Preset::Thorough => "Thorough",
    }
}

/// What made a snapshot, by its recorded name. The first run of a model is
/// recorded as a baseline, but that word now means the snapshot that is pinned.
pub fn kind(recorded: &str) -> &str {
    match recorded {
        "Baseline" => "First run",
        "FailedJudgment" => "Failed judgment",
        other => other,
    }
}

/// A version as people write it, once with its v.
pub fn version(version: &str) -> String {
    let mut signs = version.chars();
    let marked =
        matches!(signs.next(), Some('v' | 'V')) && signs.next().is_some_and(|c| c.is_ascii_digit());
    if marked {
        version.to_owned()
    } else {
        format!("v{version}")
    }
}

/// The name of a benchmark, as its author or the form calls it.
pub fn benchmark(plan: &Plan) -> String {
    match &plan.settings.pack {
        Some(pack) => format!("{} {}", pack.name, version(&pack.version)),
        None => preset(plan.settings.preset).into(),
    }
}

/// A category or skill key as words: "multistep_arithmetic" reads as
/// "Multistep arithmetic". The recorded key stays in tooltips and exports.
pub fn readable(key: &str) -> String {
    let words: Vec<String> = key
        .split(['_', '-', ' '])
        .enumerate()
        .map(|(i, word)| {
            let mut letters = word.chars();
            match word {
                "api" | "css" | "csv" | "html" | "json" | "sql" | "xml" => word.to_uppercase(),
                _ if i > 0 => word.to_owned(),
                _ => letters
                    .next()
                    .map(|first| first.to_uppercase().chain(letters).collect())
                    .unwrap_or_default(),
            }
        })
        .collect();
    words.join(" ")
}

/// Keys without the first word that all of them share. The skills of a
/// benchmark about SQL need not say so each time.
pub fn apart(keys: &[String]) -> Vec<&str> {
    let first = keys.first().and_then(|key| key.split_once('-'));
    let short = |word: &str| {
        let rest = |key| str::strip_prefix(key, word)?.strip_prefix('-');
        keys.iter().map(|key| rest(key)).collect::<Option<Vec<_>>>()
    };
    first
        .filter(|_| keys.len() > 1)
        .and_then(|(word, _)| short(word))
        .unwrap_or_else(|| keys.iter().map(String::as_str).collect())
}

/// The first line of a question names it in every list.
pub fn first_line(text: &str) -> &str {
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or_default()
}

/// A message that begins a sentence.
pub fn capital(message: &str) -> String {
    let mut letters = message.trim().chars();
    let first = letters.next().map(char::to_uppercase);
    first.into_iter().flatten().chain(letters).collect()
}

/// A message about a setting, as a sentence of its own.
pub fn sentence(message: &str) -> String {
    let mut text = capital(message);
    if !text.ends_with(['.', '!', '?']) {
        text.push('.');
    }
    text
}

/// A whole number with its thousands apart, for amounts that are read once.
pub fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut text = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skills_lose_only_a_first_word_that_all_of_them_have() {
        let short = |keys: &[&str]| {
            let keys: Vec<_> = keys.iter().map(|key| key.to_string()).collect();
            apart(&keys).join(" ")
        };
        assert_eq!(short(&["sql-join", "sql-left-join"]), "join left-join");
        assert_eq!(short(&["sql-join", "sqlite-join"]), "sql-join sqlite-join");
        assert_eq!(short(&["sql-join", "sql"]), "sql-join sql");
        assert_eq!(short(&["sql-join"]), "sql-join");
        assert_eq!(short(&["join", "filter"]), "join filter");
        assert_eq!(short(&[]), "");
    }
}
