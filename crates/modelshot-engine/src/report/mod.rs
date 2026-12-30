// People may use what this file writes into theirs on any terms. See NOTICE.
//! Explicit export only. Data enters the HTML through an inert, escaped JSON script.
//! The program uses text nodes for every untrusted value and never loads remote assets.
use crate::{
    Error, billing_note, ensure_private,
    storage::{Document, Entry, utc},
    told, view,
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use modelshot_core::{
    Snapshot, analysis,
    bench::Track,
    study::{Method, Record},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

#[derive(Default, Clone, Copy)]
pub struct Options {
    pub redact: bool,
    pub method: Option<Method>,
    pub json: bool,
}

fn payload(r: &Record, options: Options) -> Result<Value, Error> {
    let run = r.run();
    let mut summary = analysis::summarize(r, options.method);
    if options.redact {
        // Explicit allowlist. New provider, judge and spending fields must
        // never appear in a public aggregate just because they were added.
        if run.plan.settings.pack.is_some() {
            summary.groups.retain(|g| g.category.is_none());
        }
        let op = summary.operations;
        return Ok(json!({
            "simulated": run.simulated, "legacy": false,
            "summary": {
                "groups": summary.groups,
                "operations": {"responses": op.responses, "status": op.status, "retries": op.retries}
            }
        }));
    }
    let mut data = json!({"simulated":run.simulated,"summary":summary,
        "billing":billing_note(run.model.provider),"legacy":false,
        "judge_billing":summary.judging.iter().map(|j| billing_note(j.provider)).collect::<Vec<_>>()
    });
    data["name"] = json!(run.model.requested);
    data["provider"] = json!(run.model.provider.name());
    data["time"] = json!(utc(run.created_ms));
    data["meta"] = json!({"snapshot":r.id(),"parent":run.parent_id,"kind":run.kind,"model":run.model,
            "replay_seed":run.plan.replay_seed.to_string(),"fresh_seed":run.plan.fresh_seed.to_string(),
            "generator":run.plan.generator,"grader":run.grader,"app_version":run.app_version,
            "pack":run.plan.settings.pack.as_ref().map(|p|(&p.name,&p.version)),
            "manifest":run.plan.settings.pack.as_ref().and_then(|p|p.manifest.as_ref())});
    data["tasks"] = json!(run.plan.tasks);
    data["answers"] = Value::Array(
        run.rows()
            .filter_map(|(t, o)| {
                let effective = o.effective(t, options.method)?;
                let mut answer = json!({"task":t.id,"attempt":o.attempt,"response":o.response,"unscored":o.unscored(&effective),"grade":effective,
                    "format_only":o.format_only(t,options.method), "diagnostic":o.diagnostic(t,options.method),
                    "original":if o.reviews.is_empty(){None}else{Some(&o.original)},
                    "reviews":o.reviews,"failed_judgments":o.failed_judgments,"execution":o.execution,
                    "counterexample":o.execution.as_ref().and_then(|e|e.smallest_failure())});
                if !options.json {
                    // A page shows the words for people. The recorded ones stay beside them.
                    let told: Vec<_> = effective.criteria.iter().map(told::criterion).collect();
                    answer["told"] = json!(told);
                    answer["waiting"] = json!(view::waits(t, o));
                }
                Some(answer)
            })
            .collect(),
    );
    Ok(data)
}

fn demo(s: &Snapshot, redact: bool) -> Value {
    let run = s.run();
    let count = run.evaluations.len();
    let passed = run
        .evaluations
        .iter()
        .map(|e| usize::from(e.score.awarded))
        .sum::<usize>();
    let mean = passed as f64 / count as f64;
    let mut data = json!({"simulated":true,"legacy":true,
        "summary":{"operations":{"responses":count,"status":{"complete":count},"retries":0,"identities":[]},
            "groups":[{"track":"replay","category":null,"skill":null,"tasks":count,"scored_tasks":count,"scored_responses":count,"responses":count,"mean":mean,"pass_rate":mean}]}});
    if !redact {
        data["billing"] = json!("Simulated demo. No inference calls.");
        data["provider"] = json!("mock");
        data["name"] = json!(format!("{:?}", run.model));
        data["time"] = json!(utc((run.created_unix_ns / 1_000_000)
            .try_into()
            .unwrap_or_default()));
        data["meta"] = json!({"snapshot":s.id(),"parent":run.parent_id,"seed":run.seed.to_string(),"generator":run.generator,"grader":run.grader});
        let mut tasks = Vec::new();
        let mut answers = Vec::new();
        for e in &run.evaluations {
            let c = &e.challenge;
            let (category, skill) = c.id.split_once('/').unwrap_or((&c.id, "demo"));
            tasks.push(json!({"id":c.id,"track":"replay","category":category,"skill":skill,"prompt":c.prompt,
                "reference":c.expected,"rationale":c.rationale}));
            answers.push(json!({"task":c.id,"attempt":1,"response":{"status":"complete","raw":e.raw_response},
                "grade":{"method":"deterministic","criteria":[{"name":"Exact match","expected":c.expected,
                    "actual":e.raw_response,"awarded":e.score.awarded,"maximum":1,"explanation":e.score.explanation}]},"reviews":[]}));
        }
        data["tasks"] = Value::Array(tasks);
        data["answers"] = Value::Array(answers);
    }
    data
}

/// The answers of a snapshot in a report by one kind of grade.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Held {
    pub all: usize,
    /// Those that the report holds. An automatic grade can be recorded
    /// without points, so that its answer is there and has no score.
    pub held: usize,
    pub graded: usize,
}

impl Held {
    pub fn of(current: &Document, method: Option<Method>) -> Self {
        match current {
            Document::Study(r) => {
                let grades = || r.run().rows().filter_map(|(t, o)| o.effective(t, method));
                Self {
                    all: r.run().rows().count(),
                    held: grades().count(),
                    graded: grades().filter(|g| g.points().is_some()).count(),
                }
            }
            Document::Demo(s) => {
                let all = s.run().evaluations.len();
                Self {
                    all,
                    held: all,
                    graded: all,
                }
            }
        }
    }
}

/// What a report without enough runs for a chart has to say.
pub const NO_HISTORY: &str = "The report has no history chart. It needs two complete runs of the same model and questions in the personal history, up to this one.";

/// The runs of the same series up to this one, in the order given.
pub fn comparable<'a>(current: &Document, history: &'a [Entry]) -> Result<Vec<&'a Entry>, Error> {
    let Document::Study(record) = current else {
        return Ok(Vec::new());
    };
    let this = Entry::from_record(record, Default::default())?;
    Ok(this.trend(history).collect())
}

/// JSON.parse uses IEEE 754 doubles for all numbers. A 64-bit diagnostic seed
/// can otherwise appear to have changed in the browser's evidence panel.
/// Apply this transformation only to the embedded HTML payload.
fn protect_browser_integers(value: &mut Value) {
    const MAX_SAFE: u64 = (1 << 53) - 1;
    match value {
        Value::Array(values) => values.iter_mut().for_each(protect_browser_integers),
        Value::Object(map) => map.values_mut().for_each(protect_browser_integers),
        Value::Number(n)
            if n.as_u64().is_some_and(|v| v > MAX_SAFE)
                || n.as_i64().is_some_and(|v| v.unsigned_abs() > MAX_SAFE) =>
        {
            *value = Value::String(n.to_string());
        }
        _ => {}
    }
}

pub fn render(
    current: &Document,
    baseline: Option<&Document>,
    history: &[Entry],
    options: Options,
) -> Result<Vec<u8>, Error> {
    let mut bundle = json!({"redacted":options.redact,"method":options.method,"history":[]});
    match current {
        Document::Study(r) => {
            bundle["latest"] = payload(r, options)?;
            if let Some(b) = baseline {
                let Document::Study(old) = b else {
                    return Err(Error::FirstFormat);
                };
                let mut comparison = analysis::compare(old, r, options.method, 0.05)
                    .map_err(|_| Error::Incompatible)?;
                if options.redact {
                    if r.run().plan.settings.pack.is_some() {
                        comparison.groups.retain(|g| g.category.is_none());
                    }
                    // What changed is named without its values.
                    bundle["comparison"] = json!({
                        "groups":comparison.groups, "warnings":comparison.warnings,
                        "changed":comparison.changed, "regraded_copy":comparison.regraded_copy,
                        "old_gap":comparison.old_gap,"new_gap":comparison.new_gap,
                        "threshold":comparison.threshold
                    });
                } else {
                    bundle["comparison"] = json!(comparison);
                    if !options.json {
                        // A page shows sentences. The numbers stay beside them.
                        let other = comparison.other_model.as_ref().map(told::other_model);
                        let reasoned = comparison.reasoning.as_ref().and_then(told::reasoning);
                        let clues: Vec<_> = other.into_iter().chain(reasoned).collect();
                        bundle["comparison"]["told"] = json!(clues);
                    }
                }
                bundle["baseline"] = payload(old, options)?;
            }
            if !options.redact && options.method.is_none() && !history.is_empty() {
                bundle["history"] = Value::Array(
                    comparable(current, history)?
                        .into_iter()
                        .map(|h| json!({"date":utc(h.time_ms),"replay":h.replay,"fresh":h.fresh,"replay_coverage":h.replay_coverage,"fresh_coverage":h.fresh_coverage}))
                        .collect(),
                );
            }
        }
        Document::Demo(r) => {
            if options.method.is_some_and(|m| m != Method::Deterministic) {
                return Err(Error::FirstFormat);
            }
            bundle["latest"] = demo(r, options.redact);
            if let Some(b) = baseline {
                let Document::Demo(old) = b else {
                    return Err(Error::FirstFormat);
                };
                modelshot_core::compare(old, r)?;
                bundle["baseline"] = demo(old, options.redact);
            }
        }
    }
    ensure_private(&bundle)?;
    if options.json {
        return Ok(serde_json::to_vec_pretty(&bundle)?);
    }
    protect_browser_integers(&mut bundle);
    let data = serde_json::to_string(&bundle)?
        .replace('&', "\\u0026")
        .replace('<', "\\u003c")
        .replace('>', "\\u003e")
        .replace('\u{2028}', "\\u2028")
        .replace('\u{2029}', "\\u2029");
    let script = include_str!("report.js").replace("\r\n", "\n");
    let hash = STANDARD.encode(Sha256::digest(script.as_bytes()));
    let template = include_str!("report.html")
        .replace("{{CSP_HASH}}", &hash)
        .replace("{{STYLE}}", include_str!("report.css"))
        .replace("{{SCRIPT}}", &script)
        .replace("{{DATA}}", &data);
    Ok(template.into_bytes())
}

/// A compact score for history plots. Absent observations remain gaps.
pub fn score(r: &Record, track: Track) -> Option<f64> {
    analysis::summarize(r, None).track(track)?.mean
}
