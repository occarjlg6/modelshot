//! A data folder and a terminal of its own for each test. No test reaches the
//! keys, the settings or the password store of whoever runs it.
#![allow(dead_code)]
pub mod server;

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// What stands around a name with a space in a command that is printed.
pub const QUOTE: char = if cfg!(windows) { '"' } else { '\'' };

pub struct Workspace(pub PathBuf);

impl Workspace {
    pub fn new() -> Self {
        // Some clocks, such as the one of macOS, give two tests the same time.
        static MADE: AtomicUsize = AtomicUsize::new(0);
        let count = MADE.fetch_add(1, Ordering::Relaxed);
        let ns = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir =
            std::env::temp_dir().join(format!("modelshot-{}-{ns}-{count}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }

    /// The program, with nothing of the person who runs the tests: no key, no
    /// data folder and no way to their password store.
    pub fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_modelshot"));
        for name in [
            "ANTHROPIC_API_KEY",
            "GEMINI_API_KEY",
            "OPENROUTER_API_KEY",
            "MODELSHOT_MARKETPLACE",
        ] {
            command.env_remove(name);
        }
        command
            .current_dir(&self.0)
            .env("MODELSHOT_HOME", self.0.join("personal"))
            .env("OPENAI_API_KEY", "synthetic-credential-canary")
            .env("DBUS_SESSION_BUS_ADDRESS", "unix:path=/nonexistent")
            .args(args);
        command
    }

    /// What a command says on standard output, or on standard error when it
    /// has to fail.
    pub fn cli(&self, args: &[&str], success: bool) -> String {
        let output = self.command(args).output().unwrap();
        assert_eq!(output.status.success(), success, "{args:?}: {output:?}");
        String::from_utf8(if success {
            output.stdout
        } else {
            output.stderr
        })
        .unwrap()
    }

    /// Two simulated snapshots of the built-in benchmark in the folder `pair`,
    /// named like those of the offline example. They have Fresh questions too.
    pub fn built_in_pair(&self) {
        fs::create_dir(self.0.join("pair")).unwrap();
        let (a, b) = ("pair/baseline.modelshot", "pair/latest.modelshot");
        let first = ["snapshot", "--model", "mock:perfect", "--seed", "42"];
        self.cli(&[&first[..], &["--out", a]].concat(), true);
        let again = ["recheck", a, "--model", "mock:regressed"];
        self.cli(
            &[&again[..], &["--fresh-seed", "43", "--out", b]].concat(),
            true,
        );
    }

    /// The same with text on standard input.
    pub fn typed(&self, args: &[&str], input: &str, success: bool) -> String {
        let mut child = self
            .command(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        // A command that refuses early closes its input, which is no failure.
        let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
        let output = child.wait_with_output().unwrap();
        assert_eq!(output.status.success(), success, "{args:?}: {output:?}");
        String::from_utf8(if success {
            output.stdout
        } else {
            output.stderr
        })
        .unwrap()
    }
}

/// The same command, started by a shell. In `script` it is "$0" "$@".
pub fn by_shell(script: &str, run: &Command) -> Command {
    let mut shell = Command::new("sh");
    shell
        .args(["-c", script])
        .arg(run.get_program())
        .args(run.get_args())
        .current_dir(run.get_current_dir().unwrap());
    for (name, value) in run.get_envs() {
        match value {
            Some(value) => shell.env(name, value),
            None => shell.env_remove(name),
        };
    }
    shell
}

impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
