//! Shared human-readable labels. Quote untrusted text to make control
//! characters and exact answer boundaries visible on both clients.

use crate::{asking, provider::TOO_LONG};
use modelshot_core::{
    analysis::Operations,
    listing::unseen,
    study::{ChargeSource, Model, Provider, Response, Status, Subject},
};
use std::{
    ffi::{OsStr, OsString},
    fmt::Display,
    path::Path,
};

/// A path to read or to copy, in quotes. A name with letters that a terminal
/// obeys is written with escapes.
pub fn path(path: &Path) -> String {
    let text = path.to_string_lossy();
    if path.to_str().is_none()
        || text
            .chars()
            .any(|c| c == '"' || c.is_control() || unseen(c))
    {
        format!("{path:?}")
    } else {
        format!("\"{text}\"")
    }
}

/// A name as somebody types it behind a command. Every command that is printed
/// to be copied uses this, so that it means this very name and a name that
/// came from somebody else is never read as a command of its own.
pub fn typed(name: impl AsRef<OsStr>) -> String {
    let name = name.as_ref();
    let bare = |c: char| c.is_ascii_alphanumeric() || "-_./:@+".contains(c);
    match name.to_str() {
        Some(text) if !text.is_empty() && !text.starts_with('@') && text.chars().all(bare) => {
            text.into()
        }
        _ if cfg!(windows) => for_windows(&name.to_string_lossy()),
        _ => for_unix(name.as_encoded_bytes()),
    }
}

/// A path as somebody types it behind a command. A command would read one that
/// starts with a hyphen as an option.
pub fn typed_path(path: impl AsRef<OsStr>) -> String {
    let path = path.as_ref();
    if !hyphen(path) {
        return typed(path);
    }
    let mut here = OsString::from("./");
    here.push(path);
    typed(here)
}

/// An option with a name behind it, as somebody types both. A name that starts
/// with a hyphen has to stand behind an equals sign.
pub fn typed_option(option: &str, name: &str) -> String {
    let between = if hyphen(name.as_ref()) { "=" } else { " " };
    format!("{option}{between}{}", typed(name))
}

fn hyphen(name: &OsStr) -> bool {
    name.as_encoded_bytes().starts_with(b"-")
}

/// Between single quotes a shell reads nothing but the closing quote. Letters
/// that a terminal obeys or that nobody sees are written with escapes. A shell
/// that does not know this second form still runs nothing of it.
fn for_unix(name: &[u8]) -> String {
    let text = std::str::from_utf8(name).ok();
    if let Some(text) = text.filter(|text| !text.chars().any(unseen)) {
        return format!("'{}'", text.replace('\'', "'\\''"));
    }
    let escaped =
        |bytes: &[u8]| -> String { bytes.iter().map(|b| format!("\\x{b:02x}")).collect() };
    let mut quoted = String::from("$'");
    for part in name.utf8_chunks() {
        for c in part.valid().chars() {
            if unseen(c) || c == '\'' || c == '\\' {
                quoted += &escaped(c.encode_utf8(&mut [0; 4]).as_bytes());
            } else {
                quoted.push(c);
            }
        }
        quoted += &escaped(part.invalid());
    }
    quoted + "'"
}

/// Double quotes are the only ones that PowerShell and cmd both read. Within
/// them PowerShell still obeys a dollar sign, its own backtick and curly
/// quotes, so each gets a backtick. A double quote and letters that nobody
/// sees have no form that is safe in both, so they are replaced and the name
/// leads nowhere. So are two percent signs, since cmd writes the value of a
/// variable in the place of %NAME%, and that can be a key.
fn for_windows(name: &str) -> String {
    let variable = name.matches('%').count() > 1;
    let mut quoted = String::from("\"");
    for c in name.chars() {
        match c {
            c if c == '"' || c == '%' && variable || unseen(c) => quoted.push('\u{fffd}'),
            '$' | '`' | '\u{201c}'..='\u{201e}' => quoted.extend(['`', c]),
            c => quoted.push(c),
        }
    }
    quoted + "\""
}

/// One thing or several, such as `1 answer` and `2 answers`.
pub fn counted(n: usize, thing: &str) -> String {
    format!("{n} {thing}{}", if n == 1 { "" } else { "s" })
}

pub fn value(s: Option<&str>) -> String {
    s.map_or_else(|| "unknown".into(), |v| format!("{v:?}"))
}

pub fn number(n: Option<impl Display>) -> String {
    n.map_or_else(|| "unknown".into(), |v| v.to_string())
}

pub fn settings(m: &Model) -> Vec<String> {
    let subject = match m.subject {
        Subject::Simulation => "simulation",
        Subject::Api => "API",
        Subject::Local => "local",
        Subject::Consumer => "consumer application",
        Subject::Agent => "agent",
        Subject::Unknown => "unknown",
    };
    let mut rows = vec![format!(
        "Subject {subject} · requested {:?} via {}",
        m.requested,
        m.provider.name()
    )];
    if let Some(endpoint) = &m.endpoint {
        rows.push(format!("Local endpoint {endpoint:?}"));
    }
    if m.provider.remote() || m.provider.local() {
        rows.push(format!(
            "Timeout {} s · retries {} · request limit {}",
            m.timeout_seconds,
            asking::retries(m),
            m.max_requests.map_or("none".into(), |n| n.to_string())
        ));
        if let Some(usd) = m.stop_at_usd {
            rows.push(format!("Stop after USD {usd} reported (post-call)"));
        }
    }
    if m.subject != Subject::Simulation {
        // Left out on purpose, so the provider decided. That is not the same
        // as a fact that the provider did not report.
        fn set(v: Option<impl Display>, unit: &str) -> String {
            v.map_or_else(|| "not set".into(), |v| format!("{v}{unit}"))
        }
        rows.push(format!(
            "Temperature {} · top-p {} · output limit {}",
            set(m.temperature, ""),
            set(m.top_p, ""),
            set(m.max_output_tokens, " tokens")
        ));
        rows.push(format!(
            "Reasoning effort {} · tools {}",
            set(m.reasoning_effort.as_ref().map(|s| format!("{s:?}")), ""),
            m.tools_enabled
                .map_or("unknown", |b| if b { "enabled" } else { "disabled" })
        ));
        if let Some(prompt) = &m.system_prompt {
            rows.push(format!("System prompt {prompt:?}"));
        }
    }
    rows
}

/// Only Ollama says it, so nothing is missing from the others.
pub fn compressed(level: Option<&str>) -> String {
    level.map_or_else(String::new, |level| {
        format!(" · quantization {}", value(Some(level)))
    })
}

pub fn metadata(r: &Response) -> Vec<String> {
    let mut rows = vec![
        format!(
            "{} · returned {} · version {} · request ID {}",
            r.status.label(),
            value(r.returned_model.as_deref()),
            value(r.model_version.as_deref()),
            value(r.request_id.as_deref())
        ),
        format!(
            "Fingerprint {} · local digest {}{} · host {} · finish {}",
            value(r.system_fingerprint.as_deref()),
            value(r.local_digest.as_deref()),
            compressed(r.quantization.as_deref()),
            value(r.serving_provider.as_deref()),
            value(r.finish_reason.as_deref())
        ),
        format!(
            "Latency {} · tokens in {} · out {} · reasoning {}",
            r.latency_ms
                .map_or_else(|| "unknown".into(), |ms| format!("{ms} ms")),
            number(r.usage.input),
            number(r.usage.output),
            number(r.usage.reasoning)
        ),
    ];
    if !r.prior_failures.is_empty() {
        rows.push(format!(
            "Prior failures · {}",
            r.prior_failures
                .iter()
                .map(|s| s.label())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    if let Some(c) = r.usage.charge {
        let source = match c.source {
            ChargeSource::OpenRouterUsageCost => "OpenRouter usage.cost",
            ChargeSource::OpenRouterGenerationTotalCost => "OpenRouter generation total_cost",
        };
        rows.push(format!(
            "USD {} via {source} · linked upstream account {}",
            c.usd,
            number(c.upstream_byok)
        ));
    }
    rows
}

pub fn statuses(op: &Operations) -> String {
    op.status
        .iter()
        .map(|(s, n)| format!("{}: {n}", s.label()))
        .collect::<Vec<_>>()
        .join(" · ")
}

pub fn amount(op: &Operations, provider: Provider) -> String {
    let Some(usd) = op.known_usd else {
        return if provider.local() {
            "The local server reports no charge".into()
        } else {
            "Exact spending unavailable".into()
        };
    };
    let mut reasons = Vec::new();
    if op.unreported != 0 {
        let plural = if op.unreported == 1 { "" } else { "s" };
        reasons.push(format!("{} unreported attempt{plural}", op.unreported));
    }
    if op.linked_billing {
        reasons.push("linked accounts may bill separately".into());
    }
    if reasons.is_empty() {
        let plural = if op.charges == 1 { "" } else { "s" };
        format!(
            "USD {usd} reported by OpenRouter for {} response{plural}",
            op.charges
        )
    } else {
        format!(
            "USD {usd} reported only ({} · total unavailable)",
            reasons.join(" · ")
        )
    }
}

pub fn design(plan: &modelshot_core::bench::Plan) -> String {
    use modelshot_core::bench::Track;
    let counts = |track| {
        let mut levels = [0; 3];
        let mut n = 0;
        for t in plan.tasks.iter().filter(|t| t.track == track) {
            if let Some(level) = levels.get_mut(usize::from(t.difficulty.saturating_sub(1))) {
                *level += 1;
            }
            n += 1;
        }
        (n, levels)
    };
    let (a, [i, j, k]) = counts(Track::Replay);
    let (b, [l, m, n]) = counts(Track::Fresh);
    let fresh = if b == 0 {
        "Fresh N/A · fixed collection".into()
    } else {
        format!("{b} Fresh ({l}/{m}/{n})")
    };
    let counted = |n: usize, what: &str| format!("{n} {what}{}", if n == 1 { "" } else { "s" });
    format!(
        "{} · design levels 1/2/3 · {a} Replay ({i}/{j}/{k}) · {fresh} · {}",
        counted(a + b, "task"),
        counted(plan.requests(), "planned attempt")
    )
}

/// Why there is no answer to grade: a few words for the list, and a sentence
/// for the evidence. The recorded status stands beside the sentence.
pub fn outcome(status: Status) -> (&'static str, &'static str) {
    match status {
        Status::Complete => ("Complete", "The answer arrived in full."),
        Status::Missing => ("Missing", "No answer was recorded."),
        Status::Timeout => ("Timeout", "The model did not answer in time."),
        Status::RateLimited => (
            "Rate limited",
            "The provider’s rate limit rejected the request.",
        ),
        Status::TransportError => (
            "Transport error",
            "The request failed before an answer arrived.",
        ),
        Status::ProviderError => ("Provider error", "The provider returned an error."),
        Status::Refused => ("Refused", "The provider reported a refusal."),
        Status::Truncated => (
            "Truncated",
            "The answer was cut off at the output token cap, or where the context of the model ended.",
        ),
        Status::BudgetSkipped => (
            "Over the limit",
            "Not sent, because the run reached its request or spending limit, or an earlier charge was not reported.",
        ),
        Status::Cancelled => ("Cancelled", "The run was stopped before this question."),
        Status::Interrupted => (
            "Interrupted",
            "The run stopped before this answer was saved. The request may have been billed.",
        ),
        Status::NotSent => (
            "Not sent",
            "Not sent, because the run stopped after earlier failures.",
        ),
        Status::CredentialBlocked => (
            "Discarded",
            "The reply repeated a credential, so it was discarded.",
        ),
        Status::UnknownFinish => (
            "Unconfirmed",
            "The provider did not confirm that the answer is complete.",
        ),
        Status::InvalidResponse => (
            "Invalid response",
            "The provider's reply could not be read as an answer, or it was longer than 32 KiB.",
        ),
    }
}

/// The sentence of `outcome` for one response, which can know more than its
/// status.
pub fn unfinished(response: &Response) -> &'static str {
    if response.finish_reason.as_deref() == Some(TOO_LONG) {
        return "The question and its answer do not fit in the context of the model.";
    }
    outcome(response.status).1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_in_a_command_is_never_read_as_a_command() {
        for bare in ["latest", "a/b-1_x.modelshot", "ollama:llama3@http://[1"] {
            assert_eq!(typed(bare) == bare, !bare.contains('['), "{bare}");
        }
        for (name, unix, windows) in [
            ("Every day", "'Every day'", "\"Every day\""),
            ("cost $5", "'cost $5'", "\"cost `$5\""),
            ("a `b` c", "'a `b` c'", "\"a ``b`` c\""),
            ("Jo's", r"'Jo'\''s'", "\"Jo's\""),
            ("a\"; b", "'a\"; b'", "\"a\u{fffd}; b\""),
            ("up 5%", "'up 5%'", "\"up 5%\""),
            ("%KEY% b", "'%KEY% b'", "\"\u{fffd}KEY\u{fffd} b\""),
            ("a\u{201d}; b", "'a\u{201d}; b'", "\"a`\u{201d}; b\""),
            ("", "''", "\"\""),
            (
                "it's\n\u{1b}[2J",
                r"$'it\x27s\x0a\x1b[2J'",
                "\"it's\u{fffd}\u{fffd}[2J\"",
            ),
        ] {
            assert_eq!(for_unix(name.as_bytes()), unix);
            assert_eq!(for_windows(name), windows);
        }
        assert_eq!(for_unix(b"a\xffb"), r"$'a\xffb'");
    }

    #[test]
    fn a_name_that_starts_with_a_hyphen_is_never_read_as_an_option() {
        assert_eq!(typed_path("-q.json"), "./-q.json");
        assert_eq!(typed_path("a/-q.json"), "a/-q.json");
        assert_eq!(typed_option("--saved-model", "-m"), "--saved-model=-m");
        assert_eq!(typed_option("--saved-model", "m-1"), "--saved-model m-1");
        let quoted = typed_path("- a");
        assert_eq!(quoted, typed("./- a"));
    }

    /// The names that others could give a file, through a real shell.
    #[cfg(unix)]
    #[test]
    fn a_shell_reads_a_name_back_as_it_was() {
        for name in [
            "cost $5",
            "a `touch x`",
            "Jo's $(id) \\ !!",
            "* ~ #",
            "--a b",
            "=x",
            "@x",
        ] {
            let script = format!("printf %s {}", typed(name));
            let output = std::process::Command::new("sh")
                .args(["-c", &script])
                .output()
                .unwrap();
            assert_eq!(String::from_utf8_lossy(&output.stdout), name);
        }
    }
}
