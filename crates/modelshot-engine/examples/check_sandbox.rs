//! Opt-in smoke test of the actual Docker backend. Uses only fixed, reviewed
//! test programs and the project's generated reference, with no external input.
//! Run on a dedicated test host with the prerequisites in docs/THREAT_MODEL.md.

use modelshot_core::{
    bench::{Plan, Rubric, Settings},
    study::{ExecutionStatus, Response, grade},
};
use modelshot_engine::sandbox::Sandbox;

const WRONG: &str = r#"
fn main() {
    // These are positive assertions about the test environment. Docker is
    // still a shared-kernel boundary even when they all pass.
    for name in ["OPENAI_API_KEY","GEMINI_API_KEY","OPENROUTER_API_KEY","ANTHROPIC_API_KEY"] {
        assert!(std::env::var_os(name).is_none());
    }
    assert!(std::fs::write("/etc/modelshot-check","test").is_err());
    assert!(std::fs::metadata("/var/run/docker.sock").is_err());
    assert_eq!(std::fs::read_dir("/sys/class/net").unwrap().count(),1);
    for _ in std::io::stdin().lines() { println!("0"); }
}"#;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sandbox = Sandbox::detect(true);
    if let Some(why) = sandbox.unready() {
        return Err(format!("No code ran. {why}").into());
    }
    let plan = Plan::new(
        Settings {
            code: true,
            ..Default::default()
        },
        42,
        1,
    )?;
    let task = plan
        .tasks
        .iter()
        .find(|t| t.id == "replay-007")
        .ok_or("missing fixture")?;
    let Rubric::Rust { problem } = &task.rubric else {
        return Err("unexpected fixture".into());
    };
    let run = |source| sandbox.evaluate(task, problem, plan.replay_seed, source, true);
    let fenced = format!("```rust\n{}\n```", task.reference);
    // Every unknown name is an error of its own.
    let unknown: String = (0..400).map(|i| format!("unknown_{i};")).collect();
    let unknown = format!("fn main() {{ {unknown} }}");
    for (name, source, expected) in [
        ("reference", task.reference.as_str(), ExecutionStatus::Ran),
        ("fenced reference", fenced.as_str(), ExecutionStatus::Ran),
        ("isolation and counterexample", WRONG, ExecutionStatus::Ran),
        (
            "compiler diagnostic",
            "invalid fixture",
            ExecutionStatus::CompileFailed,
        ),
        (
            "long compiler diagnostic",
            unknown.as_str(),
            ExecutionStatus::CompileFailed,
        ),
        (
            "process failure",
            "fn main() { std::process::exit(5); }",
            ExecutionStatus::RuntimeFailed,
        ),
        (
            "deadline",
            "fn main() { std::thread::sleep(std::time::Duration::from_secs(8)); }",
            ExecutionStatus::TimedOut,
        ),
        (
            "bounded output",
            r#"fn main() { println!("{}", "x".repeat(20000)); }"#,
            ExecutionStatus::RuntimeFailed,
        ),
    ] {
        let evidence = run(source);
        if evidence.status != expected {
            return Err(format!(
                "{name}: expected {expected:?}, saw {:?}. Check the runtime and limits.",
                evidence.status
            )
            .into());
        }
        let score = grade(task, &Response::answer(source.to_string()), Some(&evidence))?;
        let correct = match expected {
            ExecutionStatus::Ran => {
                let reference = source == task.reference || source == fenced;
                score.passed() == Some(reference)
                    && evidence
                        .reductions
                        .as_ref()
                        .is_some_and(|r| r.status == ExecutionStatus::Ran)
                    && evidence.smallest_failure().is_none() == reference
            }
            ExecutionStatus::TimedOut => score.fraction().is_none(),
            _ => {
                score.fraction() == Some(0.0)
                    && (expected != ExecutionStatus::CompileFailed
                        || !evidence.diagnostics.is_empty())
            }
        };
        if !correct {
            return Err(format!("{name}: unexpected diagnostic or score").into());
        }
        println!("Passed {name} ({expected:?})");
    }
    Ok(())
}
