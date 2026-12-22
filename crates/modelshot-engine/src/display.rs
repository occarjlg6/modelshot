//! Shared human-readable labels. Quote untrusted text to make control
//! characters and exact answer boundaries visible on both clients.

use modelshot_core::{
    analysis::Operations,
    listing::unseen,
    study::{ChargeSource, Model, Response, Status, Subject},
};
use std::{fmt::Display, path::Path};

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
            m.retries,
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
            "Fingerprint {} · local digest {} · host {} · finish {}",
            value(r.system_fingerprint.as_deref()),
            value(r.local_digest.as_deref()),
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

pub fn amount(op: &Operations) -> String {
    let Some(usd) = op.known_usd else {
        return "Exact spending unavailable".into();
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
            "The provider turned the request away because of its rate limit.",
        ),
        Status::TransportError => (
            "Transport error",
            "The request failed before an answer arrived.",
        ),
        Status::ProviderError => ("Provider error", "The provider returned an error."),
        Status::Refused => ("Refused", "The provider reported a refusal."),
        Status::Truncated => ("Truncated", "The answer was cut off at the output limit."),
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
            "Not sent, because an earlier request failed at the endpoint or credentials.",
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
            "The provider's reply could not be read as an answer.",
        ),
    }
}
