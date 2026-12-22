//! Optional Linux container backend. Never spawn a host compiler or a submitted binary.
//! The application is the oracle: a candidate receives inputs but never expected outputs.

use modelshot_core::{
    bench::{Case, Program, Task, cases, reductions},
    study::{Diagnostics, Execution, ExecutionStatus, case_seed},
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
// "docker save" does not preserve the registry index digest on every
// installation. The Linux/amd64 image config also commits to the filesystem
// layer digests. Accept exactly this ID from the pinned release for air gaps.
const AMD64_IMAGE: &str = "sha256:bec52fbde938488546f305a43ec70cac665ac8c057c681038cbf1934af3d8fb2";
const LIMIT: usize = 16 * 1024;
static SERIAL: AtomicU64 = AtomicU64::new(0);

/// Eligibility is checked again inside each container. An accepted CLI flag
/// alone does not demonstrate that a rootless daemon enforces cgroup quotas.
pub struct Sandbox {
    target: Option<Target>,
    disabled_reason: &'static str,
}

struct Target {
    host: String,
    image: &'static str,
}

impl Sandbox {
    pub fn detect(requested: bool) -> Self {
        if !requested {
            return Self {
                target: None,
                disabled_reason: "Running code was not allowed. Allow it in the form, or with --execute-code on the command line. It needs a supported Docker host.",
            };
        }
        let target = local_host().ok().and_then(|host| {
            let image = supported_image(&host)?;
            Some(Target { host, image })
        });
        Self {
            target,
            disabled_reason: "Requires local Linux Docker with cgroup v2 CPU, RAM, swap and PID controls, seccomp and the pinned Rust image. No code ran.",
        }
    }

    pub fn available(&self) -> bool {
        self.target.is_some()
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
            reductions: None,
            status: if requested {
                ExecutionStatus::Unavailable
            } else {
                ExecutionStatus::Disabled
            },
        };
        let Some(target) = &self.target else {
            return result;
        };
        // Keep the original answer in Response. Both scored and diagnostic
        // cases compile the same extracted body inside the verified sandbox.
        let body = modelshot_core::study::fenced_body(answer, &["rust", "rs"]);
        result.backend = format!(
            "docker/{}{}",
            target.image,
            if body.is_some() {
                " + single-fence/1"
            } else {
                ""
            }
        );
        let answer = body.unwrap_or(answer);
        let (status, stdout, diagnostics, elapsed) = execute(target, answer, &result.cases);
        result.status = status;
        result.stdout = stdout;
        result.diagnostics = diagnostics;
        result.elapsed_ms = Some(elapsed);
        if status == ExecutionStatus::Ran {
            // Use a fresh container. A failure during diagnostic probes must
            // never change the grade assigned to the original batch.
            let cases = reductions(problem, seed);
            let (status, stdout, diagnostics, elapsed_ms) = execute(target, answer, &cases);
            result.reductions = Some(Diagnostics {
                status,
                stdout,
                diagnostics,
                elapsed_ms,
                cases,
            });
        }
        result
    }
}

fn execute(
    target: &Target,
    answer: &str,
    tests: &[Case],
) -> (ExecutionStatus, String, String, u64) {
    let now = Instant::now();
    let (status, stdout, diagnostics) = match run(target, answer, tests) {
        Ok((code, stdout, stderr)) => {
            let status = match code {
                0 => ExecutionStatus::Ran,
                41 => ExecutionStatus::CompileFailed,
                42 => ExecutionStatus::RuntimeFailed,
                43 => ExecutionStatus::TimedOut,
                _ => ExecutionStatus::Unavailable,
            };
            if status == ExecutionStatus::Unavailable {
                (status, String::new(), "Container failed, resource limits could not be verified or output exceeded the limit.".into())
            } else {
                (status, stdout, stderr)
            }
        }
        Err(_) => (
            ExecutionStatus::Unavailable,
            String::new(),
            "Sandbox I/O failed. No score.".into(),
        ),
    };
    (
        status,
        stdout,
        diagnostics,
        now.elapsed().as_millis() as u64,
    )
}

fn docker_cli() -> Command {
    let mut cmd = Command::new("docker");
    for key in [
        "OPENAI_API_KEY",
        "ANTHROPIC_API_KEY",
        "GEMINI_API_KEY",
        "OPENROUTER_API_KEY",
    ] {
        cmd.env_remove(key);
    }
    cmd
}

fn local_host() -> io::Result<String> {
    let host = if let Ok(host) = std::env::var("DOCKER_HOST") {
        host
    } else {
        let output = docker_cli()
            .args([
                "context",
                "inspect",
                "--format",
                "{{.Endpoints.docker.Host}}",
            ])
            .output()?;
        String::from_utf8_lossy(&output.stdout).trim().to_owned()
    };
    if host.starts_with("unix:///") || host.starts_with("npipe:////./pipe/") {
        Ok(host)
    } else {
        Err(io::Error::other("a local Docker socket is required"))
    }
}

fn docker(host: &str) -> Command {
    let mut cmd = docker_cli();
    cmd.env_remove("DOCKER_CONTEXT").args(["--host", host]);
    cmd
}

fn supported_image(host: &str) -> Option<&'static str> {
    let result = docker(host)
        .args(["info", "--format", "{{json .}}"])
        .output()
        .ok()?;
    let info = serde_json::from_slice::<serde_json::Value>(&result.stdout).ok()?;
    if !result.status.success() || !has_controls(&info) {
        return None;
    }
    for image in [IMAGE, AMD64_IMAGE] {
        let output = docker(host)
            .args(["image", "inspect", "--format", "{{.Id}}", image])
            .output()
            .ok()?;
        if output.status.success()
            && (image == IMAGE || output.stdout.trim_ascii() == AMD64_IMAGE.as_bytes())
        {
            return Some(image);
        }
    }
    None
}

fn has_controls(info: &serde_json::Value) -> bool {
    info["OSType"] == "linux"
        && info["CgroupVersion"] == "2"
        && ["CpuCfsQuota", "PidsLimit", "MemoryLimit", "SwapLimit"]
            .iter()
            .all(|k| info[*k] == true)
        && info["SecurityOptions"].as_array().is_some_and(|options| {
            options.iter().any(|entry| {
                matches!(
                    entry.as_str(),
                    Some("name=seccomp,profile=builtin" | "name=seccomp,profile=default")
                )
            })
        })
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
    "--ipc=private",
    "--cgroupns=private",
    // The Docker client may otherwise inject proxies from the local config.
    "--env=HTTP_PROXY=",
    "--env=http_proxy=",
    "--env=HTTPS_PROXY=",
    "--env=https_proxy=",
    "--env=ALL_PROXY=",
    "--env=all_proxy=",
    "--env=FTP_PROXY=",
    "--env=ftp_proxy=",
    "--env=NO_PROXY=",
    "--env=no_proxy=",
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

fn run(target: &Target, answer: &str, tests: &[Case]) -> io::Result<(i32, String, String)> {
    let name = format!(
        "modelshot-{}-{}-{}",
        std::process::id(),
        modelshot_core::study::now_ms().map_err(io::Error::other)?,
        SERIAL.fetch_add(1, Ordering::Relaxed)
    );
    let mut child = docker(&target.host)
        .args(FLAGS)
        .args([
            "--name",
            &name,
            target.image,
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
            let _ = docker(&target.host)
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
    fn preflight_requires_every_limit_and_default_seccomp() {
        let ready = serde_json::json!({
            "OSType": "linux", "CgroupVersion": "2", "CpuCfsQuota": true,
            "MemoryLimit": true, "SwapLimit": true, "PidsLimit": true,
            "SecurityOptions": ["name=seccomp,profile=builtin","name=cgroupns"]
        });
        assert!(has_controls(&ready));
        for key in ready.as_object().unwrap().keys() {
            let mut missing = ready.clone();
            missing.as_object_mut().unwrap().remove(key);
            assert!(!has_controls(&missing));
        }
        let mut disabled = ready;
        disabled["SecurityOptions"] = serde_json::json!(["name=seccomp,profile=unconfined"]);
        assert!(!has_controls(&disabled));
    }

    #[test]
    fn safety_profile_and_bounded_output() {
        for flag in [
            "--pull=never",
            "--network=none",
            "--env=HTTP_PROXY=",
            "--env=https_proxy=",
            "--env=ALL_PROXY=",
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
