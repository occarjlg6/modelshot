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
pub struct Sandbox(Result<Target, Unready>);

/// Why no program runs here, and what to do about it.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Unready {
    #[error(
        "Running code was not allowed. Allow it in the form, or with --execute-code on the command line. It needs a supported Docker host."
    )]
    NotAllowed,
    #[error("Docker was not found. Install it and start it.")]
    NoDocker,
    #[error(
        "Docker is set to use another computer. Programs run only with the Docker of this one."
    )]
    Elsewhere,
    #[error("Docker is not responding. Start it and try again.")]
    Silent,
    #[error("Docker works, but it cannot limit a program here. Missing: {0}.")]
    Limits(String),
    #[error("Docker works, but the Rust image is missing. Get it with docker pull {IMAGE}")]
    NoImage,
}

struct Target {
    host: String,
    image: &'static str,
}

impl Sandbox {
    pub fn detect(requested: bool) -> Self {
        Self(if requested {
            local_host().and_then(|host| {
                let image = supported_image(&host)?;
                Ok(Target { host, image })
            })
        } else {
            Err(Unready::NotAllowed)
        })
    }

    pub fn available(&self) -> bool {
        self.0.is_ok()
    }

    /// The first thing that is missing.
    pub fn unready(&self) -> Option<&Unready> {
        self.0.as_ref().err()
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
            diagnostics: match self.unready() {
                Some(why @ Unready::NotAllowed) => why.to_string(),
                Some(why) => format!("No code ran. {why}"),
                None => String::new(),
            },
            elapsed_ms: None,
            reductions: None,
            status: if requested {
                ExecutionStatus::Unavailable
            } else {
                ExecutionStatus::Disabled
            },
        };
        let Ok(target) = &self.0 else {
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
        Ok((code, stdout, stderr)) => outcome(code, stdout, stderr),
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

/// What the exit code of a container says about the program in it, with the
/// texts that a record keeps.
fn outcome(code: i32, stdout: Captured, stderr: Captured) -> (ExecutionStatus, String, String) {
    let status = match code {
        // The line that each case asks for never comes near the limit.
        0 if stdout.cut => ExecutionStatus::RuntimeFailed,
        0 => ExecutionStatus::Ran,
        41 => ExecutionStatus::CompileFailed,
        42 => ExecutionStatus::RuntimeFailed,
        43 => ExecutionStatus::TimedOut,
        _ => {
            return (
                ExecutionStatus::Unavailable,
                String::new(),
                "The container failed, or its resource limits could not be verified.".into(),
            );
        }
    };
    let parts = [
        stdout
            .cut
            .then_some("The output is longer than 16 KiB. Only its start is saved."),
        stderr
            .cut
            .then_some("The messages are longer than 16 KiB. Only their start is saved."),
        Some(stderr.text.as_str()).filter(|text| !text.is_empty()),
    ];
    let mut told = parts.into_iter().flatten().collect::<Vec<_>>().join("\n");
    told.truncate(told.floor_char_boundary(LIMIT));
    (status, stdout.text, told)
}

fn docker_cli() -> Command {
    let mut cmd = Command::new("docker");
    // The window has no console, and Windows would open one for each call.
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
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

fn local_host() -> Result<String, Unready> {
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
            .output()
            .map_err(|_| Unready::NoDocker)?;
        String::from_utf8_lossy(&output.stdout).trim().to_owned()
    };
    if host.starts_with("unix:///") || host.starts_with("npipe:////./pipe/") {
        Ok(host)
    } else if host.is_empty() {
        Err(Unready::Silent)
    } else {
        Err(Unready::Elsewhere)
    }
}

fn docker(host: &str) -> Command {
    let mut cmd = docker_cli();
    cmd.env_remove("DOCKER_CONTEXT").args(["--host", host]);
    cmd
}

fn supported_image(host: &str) -> Result<&'static str, Unready> {
    let result = docker(host)
        .args(["info", "--format", "{{json .}}"])
        .output()
        .map_err(|_| Unready::NoDocker)?;
    let info = serde_json::from_slice::<serde_json::Value>(&result.stdout)
        .ok()
        .filter(|_| result.status.success())
        .ok_or(Unready::Silent)?;
    let missing = missing_controls(&info);
    if !missing.is_empty() {
        return Err(Unready::Limits(missing.join(", ")));
    }
    for image in [IMAGE, AMD64_IMAGE] {
        let output = docker(host)
            .args(["image", "inspect", "--format", "{{.Id}}", image])
            .output()
            .map_err(|_| Unready::Silent)?;
        if output.status.success()
            && (image == IMAGE || output.stdout.trim_ascii() == AMD64_IMAGE.as_bytes())
        {
            return Ok(image);
        }
    }
    Err(Unready::NoImage)
}

/// What the container needs and Docker here does not offer.
fn missing_controls(info: &serde_json::Value) -> Vec<&'static str> {
    let seccomp = info["SecurityOptions"].as_array().is_some_and(|options| {
        options.iter().any(|entry| {
            matches!(
                entry.as_str(),
                Some("name=seccomp,profile=builtin" | "name=seccomp,profile=default")
            )
        })
    });
    let found = [
        ("Linux containers", info["OSType"] == "linux"),
        ("cgroup version 2", info["CgroupVersion"] == "2"),
        ("a processor limit", info["CpuCfsQuota"] == true),
        ("a process limit", info["PidsLimit"] == true),
        ("a memory limit", info["MemoryLimit"] == true),
        ("a swap limit", info["SwapLimit"] == true),
        ("the default seccomp profile", seccomp),
    ];
    let missing = found.into_iter().filter(|(_, found)| !found);
    missing.map(|(name, _)| name).collect()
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

/// The start of what came through a pipe.
#[derive(Default)]
struct Captured {
    text: String,
    /// There was more than a record holds.
    cut: bool,
}

/// The rest is read as well. A program that nobody listens to waits or fails
/// for that reason alone, and what it would have done is lost.
fn capture(mut pipe: impl Read) -> io::Result<Captured> {
    let mut bytes = Vec::new();
    (&mut pipe).take(LIMIT as u64 + 1).read_to_end(&mut bytes)?;
    io::copy(&mut pipe, &mut io::sink())?;
    let mut text = String::from_utf8_lossy(&bytes).into_owned();
    let cut = text.len() > LIMIT;
    text.truncate(text.floor_char_boundary(LIMIT));
    Ok(Captured { text, cut })
}

fn run(target: &Target, answer: &str, tests: &[Case]) -> io::Result<(i32, Captured, Captured)> {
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
        return Ok((70, Captured::default(), Captured::default()));
    }
    let join_error = |_| io::Error::other("sandbox output error");
    Ok((
        code,
        out.join().map_err(join_error)??,
        err.join().map_err(join_error)??,
    ))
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
        assert!(missing_controls(&ready).is_empty());
        for key in ready.as_object().unwrap().keys() {
            let mut missing = ready.clone();
            missing.as_object_mut().unwrap().remove(key);
            assert_eq!(missing_controls(&missing).len(), 1, "{key}");
        }
        let mut disabled = ready;
        disabled["SecurityOptions"] = serde_json::json!(["name=seccomp,profile=unconfined"]);
        let missing = missing_controls(&disabled);
        assert_eq!(missing, ["the default seccomp profile"]);
        assert_eq!(
            Unready::Limits(missing.join(", ")).to_string(),
            "Docker works, but it cannot limit a program here. Missing: the default seccomp profile."
        );
    }

    #[test]
    fn a_long_text_is_cut_and_never_hides_how_a_program_ended() {
        let said = |text: &str| capture(text.as_bytes()).unwrap();
        let short = said("one\ntwo\n");
        assert!(short.text == "one\ntwo\n" && !short.cut);
        let whole = said(&"a".repeat(LIMIT));
        assert!(whole.text.len() == LIMIT && !whole.cut);
        // Signs of several bytes stay whole, also those that replace a bad one.
        for long in ["a".repeat(LIMIT + 1), "é".repeat(LIMIT)] {
            let long = said(&long);
            assert!(long.cut && long.text.len() == LIMIT, "{}", long.text.len());
        }
        let bad = capture(&[0xff_u8; LIMIT][..]).unwrap();
        assert!(bad.cut && bad.text.len() <= LIMIT);
        let mut flood = io::repeat(b'a').take(1 << 20);
        assert!(capture(&mut flood).unwrap().cut && flood.limit() == 0);

        let long = "e".repeat(LIMIT + 1);
        for (code, output, messages, status, told) in [
            (0, "1\n", "a note", ExecutionStatus::Ran, "a note"),
            (
                0,
                "1\n",
                &long,
                ExecutionStatus::Ran,
                "The messages are longer",
            ),
            (
                0,
                &long,
                "",
                ExecutionStatus::RuntimeFailed,
                "The output is longer",
            ),
            (
                41,
                "",
                &long,
                ExecutionStatus::CompileFailed,
                "The messages are longer",
            ),
            (
                42,
                &long,
                &long,
                ExecutionStatus::RuntimeFailed,
                "The output is longer",
            ),
            (
                43,
                &long,
                "",
                ExecutionStatus::TimedOut,
                "The output is longer",
            ),
            (
                70,
                &long,
                &long,
                ExecutionStatus::Unavailable,
                "The container failed",
            ),
        ] {
            let (seen, stdout, diagnostics) = outcome(code, said(output), said(messages));
            assert_eq!(seen, status, "{code}");
            assert!(diagnostics.starts_with(told), "{code}: {diagnostics}");
            assert!(stdout.len() <= LIMIT && diagnostics.len() <= LIMIT);
        }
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
