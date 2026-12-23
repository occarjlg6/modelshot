//! Derived explanations only. The original rubric and points remain authoritative.
use super::{ExecutionStatus, Grade, Method, Observation, Status, fenced_body};
use crate::bench::{Rubric, Task, json_object};
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Diagnostic {
    pub content: Option<bool>,
    pub format: Option<bool>,
    pub reason: &'static str,
}

impl Diagnostic {
    pub fn label(self) -> String {
        let word = |v| match v {
            Some(true) => "match",
            Some(false) => "mismatch",
            None => "unverified",
        };
        format!(
            "Content {} · Format {} · {}",
            word(self.content),
            word(self.format),
            self.reason
        )
    }
}

impl Observation {
    pub fn diagnostic(&self, task: &Task, method: Option<Method>) -> Option<Diagnostic> {
        if self.response.status != Status::Complete
            || !matches!(task.rubric, Rubric::Exact | Rubric::JsonFields)
            || self.effective(task, method)?.method != Method::Deterministic
        {
            return None;
        }
        let raw = self.response.raw.as_deref()?;
        let body =
            fenced_body(raw, &["json", "text", "plaintext", "rust", "rs", "txt"]).unwrap_or(raw);
        let reference = &task.reference;
        let result = |content, format, reason| {
            Some(Diagnostic {
                content,
                format,
                reason,
            })
        };
        if task.rubric == Rubric::JsonFields {
            let expected = json_object(reference)?;
            let Some(actual) = json_object(body) else {
                return result(None, Some(false), "No single valid JSON object.");
            };
            let shape = actual.keys().eq(expected.keys()) && body == raw;
            let fields = expected.iter().all(|(k, v)| actual.get(k) == Some(v));
            return result(
                Some(fields),
                Some(shape),
                "Compared required field values separately from the top-level keys and wrapper.",
            );
        }
        if raw == reference {
            return result(Some(true), Some(true), "Exact answer.");
        }
        if body == reference || body.trim() == reference {
            return result(
                Some(true),
                Some(false),
                "Only outer whitespace or a code fence differs.",
            );
        }
        let text = body.trim();
        // Never look for the expected substring. Decode a complete answer in the
        // task's language. With prose, accept a single final vector only when
        // there is no competing vector or explicit negation in the explanation.
        if task.skill == "rust-iterators" {
            let expected = serde_json::from_str::<Vec<u8>>(reference).ok()?;
            let (prefix, last) = text.rsplit_once('\n').unwrap_or(("", text));
            let intro = prefix.to_ascii_lowercase();
            let explicit = [
                "output is:",
                "answer is:",
                "result is:",
                "output:",
                "answer:",
                "result:",
            ]
            .iter()
            .any(|cue| intro.trim_end().ends_with(cue));
            if intro.is_empty() || (explicit && !intro.contains(['[', ']', '?'])) {
                let excluded = intro.split(|c: char| !c.is_alphabetic()).any(|s| {
                    matches!(
                        s,
                        "not"
                            | "incorrect"
                            | "wrong"
                            | "instead"
                            | "either"
                            | "or"
                            | "never"
                            | "no"
                    )
                });
                if !excluded && let Ok(v) = serde_json::from_str::<Vec<u8>>(last.trim()) {
                    return result(
                        Some(v == expected),
                        Some(raw == format!("{v:?}")),
                        "Compared the single final u8 vector. The strict answer must contain only the canonical vector.",
                    );
                }
            }
        } else if matches!(
            task.skill.as_str(),
            "integer-reasoning" | "inventory-flow" | "two-hop-retrieval" | "fictional-policy"
        ) && let Ok(expected) = reference.parse::<i128>()
            && let Ok(v) = text.parse::<i128>()
        {
            let shape = if task.skill == "two-hop-retrieval" {
                raw.len() == 6 && raw.bytes().all(|b| b.is_ascii_digit())
            } else {
                raw == v.to_string()
            };
            return result(
                Some(expected == v),
                Some(shape),
                "Compared a standalone integer and its required representation.",
            );
        } else if task.skill == "precedence" && text.bytes().all(|b| b.is_ascii_uppercase()) {
            let sorted = |s: &str| {
                let mut bs = s.as_bytes().to_vec();
                bs.sort_unstable();
                bs
            };
            return result(
                Some(text == reference),
                Some(raw == text && sorted(text) == sorted(reference)),
                "Compared order and required letters.",
            );
        }
        result(
            None,
            None,
            "Exact comparison failed. Content and format cannot be isolated reliably.",
        )
    }

    /// Why this answer has no score under `grade`. The grader records one
    /// sentence for every program that was not run. The recorded execution
    /// tells a permission that was not given from a sandbox that is missing. For
    /// a question that was not sent it names only two of the possible reasons.
    pub fn unscored<'a>(&self, grade: &'a Grade) -> Option<&'a str> {
        let recorded = grade.unscored.as_deref()?;
        Some(match self.execution.as_ref().map(|e| e.status) {
            Some(ExecutionStatus::Disabled) => {
                "Running code was not allowed for this run, so this program was saved and not run."
            }
            Some(ExecutionStatus::Unavailable) => {
                "The sandbox was not available or failed, so this program has no score. The diagnostics say why."
            }
            _ if self.response.status == Status::NotSent => Status::NotSent.label(),
            _ => recorded,
        })
    }

    pub fn format_only(&self, task: &Task, method: Option<Method>) -> bool {
        self.original.passed() == Some(false)
            && self
                .diagnostic(task, method)
                .is_some_and(|d| d.content == Some(true) && d.format == Some(false))
    }
}
