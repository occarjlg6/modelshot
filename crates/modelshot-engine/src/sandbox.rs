//! Optional Linux container backend. Never spawn a host compiler or a submitted binary.
//! The application is the oracle: a candidate receives inputs but never expected outputs.

use modelshot_core::{
    bench::{Case, Program, Task, cases},
    study::{Execution, ExecutionStatus, case_seed},
};
use std::io;
use std::sync::atomic::{AtomicU64, Ordering};
use std::{
    io::{Read, Write},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

pub const IMAGE: &str =
    "rust@sha256:996ea1f6b13cbc7c6af06cca5e109a178aadc9717bfcd58ca64240f9bbc15e7c";
const LIMIT: usize = 16 * 1024;
static SERIAL: AtomicU64 = AtomicU64::new(0);

/// Eligibility is checked again inside each container. An accepted CLI flag
/// alone does not demonstrate that a rootless daemon enforces cgroup quotas.
pub struct Sandbox {
    host: Option<String>,
    disabled_reason: &'static str,
}

impl Sandbox {
    pub fn detect(requested: bool) -> Self {
        if !requested {
            return Self {
                host: None,
                disabled_reason: "Code execution disabled. Opt in with --execute-code on a supported Docker host.",
            };
        }
        let host = local_host().ok().filter(|h| supported(h));
        Self {
            host,
            disabled_reason: "Requires local Linux Docker with cgroup v2 CPU, RAM, swap and PID controls, seccomp and the pinned Rust image. No code ran.",
        }
    }

    pub fn available(&self) -> bool {
        self.host.is_some()
    }

    pub fn evaluate(
        &self,
        task: &Task,
        problem: &Program,
        track_seed: u64,
        answer: &str,
        requested: bool,
    ) -> Execution {
        let seed = case_seed(task, track_seed);
        let tests = cases(problem, seed);
        let mut result = Execution {
            backend: format!("docker/{IMAGE}"),
            seed,
            cases: tests,
            stdout: String::new(),
            diagnostics: self.disabled_reason.into(),
            elapsed_ms: None,
            status: if requested {
                ExecutionStatus::Unavailable
            } else {
                ExecutionStatus::Disabled
            },
        };
        let Some(host) = &self.host else {
            return result;
        };
        let now = Instant::now();
        match run(host, answer, &result.cases) {
            Ok((code, stdout, stderr)) => {
                result.status = match code {
                    0 => ExecutionStatus::Ran,
                    41 => ExecutionStatus::CompileFailed,
                    42 => ExecutionStatus::RuntimeFailed,
                    43 => ExecutionStatus::TimedOut,
                    _ => ExecutionStatus::Unavailable,
                };
                if result.status != ExecutionStatus::Unavailable {
                    result.stdout = stdout;
                    result.diagnostics = stderr;
                } else {
                    result.diagnostics="Container failed, resource limits could not be verified or output exceeded the limit.".into();
                }
            }
            Err(_) => result.diagnostics = "Sandbox I/O failed. No score.".into(),
        }
        result.elapsed_ms = Some(now.elapsed().as_millis() as u64);
        result
    }
}

fn local_host() -> io::Result<String> {
    let host = if let Ok(host) = std::env::var("DOCKER_HOST") {
        host
    } else {
        let output = Command::new("docker")
            .args([
                "context",
                "inspect",
                "--format",
                "{{.Endpoints.docker.Host}}",
            ])
            .output()?;
        String::from_utf8_lossy(&output.stdout).trim().to_owned()
    };
    if host.starts_with("unix:///") || host.starts_with("npipe://") {
        Ok(host)
    } else {
        Err(io::Error::other("a local Docker socket is required"))
    }
}

fn docker(host: &str) -> Command {
    let mut cmd = Command::new("docker");
    cmd.env_remove("DOCKER_CONTEXT").args(["--host", host]);
    cmd
}

fn supported(host: &str) -> bool {
    let Ok(result) = docker(host)
        .args(["info", "--format", "{{json .}}"])
        .output()
    else {
        return false;
    };
    let Ok(info) = serde_json::from_slice::<serde_json::Value>(&result.stdout) else {
        return false;
    };
    if !result.status.success()
        || info["OSType"] != "linux"
        || info["CgroupVersion"] != "2"
        || ["CpuCfsQuota", "PidsLimit", "MemoryLimit", "SwapLimit"]
            .iter()
            .any(|k| info[*k] != true)
    {
        return false;
    }
    docker(host)
        .args(["image", "inspect", IMAGE])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

fn input(tests: &[Case]) -> String {
    let mut text = String::new();
    for case in tests {
        text.push_str(
            &case
                .input
                .iter()
                .map(i32::to_string)
                .collect::<Vec<_>>()
                .join(" "),
        );
        text.push('\n');
    }
    text
}

const FLAGS: &[&str] = &[
    "run",
    "--rm",
    "--pull=never",
    "-i",
    "--network=none",
    "--read-only",
    "--user=65534:65534",
    "--cap-drop=ALL",
    "--security-opt=no-new-privileges",
    "--memory=768m",
    "--memory-swap=768m",
    "--cpus=1",
    "--pids-limit=64",
    "--ulimit=nofile=64:64",
    "--ulimit=fsize=33554432:33554432",
    "--ulimit=core=0:0",
    "--tmpfs=/work:rw,exec,nosuid,nodev,size=128m,mode=1777",
    "--workdir=/work",
    "--env=HOME=/work",
    "--env=TMPDIR=/work",
    "--log-driver=none",
];

fn capture(mut pipe: impl Read) -> io::Result<Option<String>> {
    let mut bytes = Vec::new();
    (&mut pipe).take(LIMIT as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > LIMIT {
        return Ok(None);
    }
    let text = String::from_utf8_lossy(&bytes);
    Ok((text.len() <= LIMIT).then(|| text.into_owned()))
}

fn run(host: &str, answer: &str, tests: &[Case]) -> io::Result<(i32, String, String)> {
    let name = format!(
        "modelshot-{}-{}-{}",
        std::process::id(),
        modelshot_core::study::now_ms().map_err(io::Error::other)?,
        SERIAL.fetch_add(1, Ordering::Relaxed)
    );
    let mut child = docker(host)
        .args(FLAGS)
        .args([
            "--name",
            &name,
            IMAGE,
            "/bin/sh",
            "-c",
            include_str!("runner.sh"),
            "modelshot",
            &input(tests),
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let Some(mut stdin) = child.stdin.take() else {
        return Err(io::Error::other("missing input pipe"));
    };
    let Some(stdout) = child.stdout.take() else {
        return Err(io::Error::other("missing output pipe"));
    };
    let Some(stderr) = child.stderr.take() else {
        return Err(io::Error::other("missing error pipe"));
    };
    let source = answer.to_owned();
    let writer = thread::spawn(move || stdin.write_all(source.as_bytes()));
    let out = thread::spawn(move || capture(stdout));
    let err = thread::spawn(move || capture(stderr));
    let start = Instant::now();
    let code = loop {
        if let Some(status) = child.try_wait()? {
            break status.code().unwrap_or(70);
        }
        if start.elapsed() > Duration::from_secs(30) {
            let _ = child.kill();
            let _ = child.wait();
            let _ = docker(host)
                .args(["rm", "-f", &name])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
            break 43;
        }
        thread::sleep(Duration::from_millis(25));
    };
    if !matches!(writer.join(), Ok(Ok(()))) {
        return Ok((70, String::new(), String::new()));
    }
    let join_error = |_| io::Error::other("sandbox output error");
    match (
        out.join().map_err(join_error)??,
        err.join().map_err(join_error)??,
    ) {
        (Some(stdout), Some(stderr)) => Ok((code, stdout, stderr)),
        _ => Ok((70, String::new(), String::new())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn safety_profile_and_bounded_output() {
        for flag in [
            "--pull=never",
            "--network=none",
            "--read-only",
            "--user=65534:65534",
            "--cap-drop=ALL",
            "--security-opt=no-new-privileges",
            "--memory=768m",
            "--memory-swap=768m",
            "--cpus=1",
            "--pids-limit=64",
        ] {
            assert!(FLAGS.contains(&flag));
        }
        assert!(capture(io::repeat(b'a')).unwrap().is_none());
        assert_eq!(
            input(&[Case {
                input: vec![-2, 5],
                expected: 999,
                property: "hidden".into()
            }]),
            "-2 5\n"
        );
    }
}
