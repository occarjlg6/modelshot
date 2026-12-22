//! Stopping in order. The first Ctrl+C lets the request in progress end, so
//! that the answers already paid for are saved. The second ends at once.
use crate::reader;
use modelshot_engine::display::typed_path;
use std::error::Error;
use std::fmt;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::{Condvar, Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};

/// What a shell reports for a program that Ctrl+C ended.
const INTERRUPTED: u8 = 130;

struct State {
    asked: bool,
    /// Nothing is in progress, so nothing has to end first.
    waiting: bool,
    /// The file with the answers of the last run. A snapshot takes its place.
    checkpoint: Option<PathBuf>,
}

static STATE: Mutex<State> = Mutex::new(State {
    asked: false,
    waiting: false,
    checkpoint: None,
});
static CHANGED: Condvar = Condvar::new();

/// A run that somebody stopped, after its answers were saved.
#[derive(Debug)]
pub struct Stopped(pub String);

impl fmt::Display for Stopped {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Error for Stopped {}

/// The exit code for an error, so that a script can tell a stop from a failure.
pub fn exit_code(error: &(dyn Error + 'static)) -> ExitCode {
    if error.is::<Stopped>() {
        ExitCode::from(INTERRUPTED)
    } else {
        ExitCode::FAILURE
    }
}

/// Whether Ctrl+C was switched off by whoever started Modelshot, or nothing
/// when that is not known.
static OFF: OnceLock<Option<bool>> = OnceLock::new();

/// Leave the signals that somebody switched off as they are, as `nohup` does
/// with the one of a closed terminal. `ctrlc` takes all of them or none, so
/// these are blocked before it does. Every thread copies that from the one
/// that starts it, so this comes before the first.
pub fn prepare() {
    OFF.get_or_init(keep_off);
}

#[cfg(target_os = "linux")]
fn keep_off() -> Option<bool> {
    use nix::sys::signal::{SigSet, Signal};
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let ignored = status.lines().find_map(|l| l.strip_prefix("SigIgn:"))?;
    let ignored = u64::from_str_radix(ignored.trim(), 16).ok()?;
    let off = [Signal::SIGINT, Signal::SIGTERM, Signal::SIGHUP]
        .into_iter()
        .filter(|signal| ignored >> (*signal as i32 - 1) & 1 == 1)
        .collect::<SigSet>();
    off.thread_block().ok()?;
    Some(off.contains(Signal::SIGINT))
}

/// Elsewhere nothing tells which signals are switched off.
#[cfg(not(target_os = "linux"))]
fn keep_off() -> Option<bool> {
    None
}

/// What to say where nothing can listen to Ctrl+C.
pub const AT_ONCE: &str = "Ctrl+C ends this at once.";

/// Whether only `kill` reaches Modelshot here.
fn off() -> bool {
    OFF.get().copied().flatten() == Some(true)
}

/// How a run ends early.
pub fn ending() -> &'static str {
    if off() {
        "Ctrl+C is switched off here. The command kill stops and saves."
    } else {
        "Ctrl+C stops and saves."
    }
}

/// Listen from now on, and say how a run ends early.
pub fn listen() -> &'static str {
    static LISTENING: OnceLock<&str> = OnceLock::new();
    LISTENING.get_or_init(|| {
        let heard = match OFF.get().copied().flatten() {
            Some(_) => ctrlc::set_handler(signal),
            None => ctrlc::try_set_handler(signal),
        };
        heard.map_or(AT_ONCE, |()| ending())
    })
}

/// Remember which file gets the answers from now on, for the last words of a
/// program that is ended at once.
pub fn remember(checkpoint: &Path) {
    let mut state = STATE.lock().unwrap_or_else(PoisonError::into_inner);
    state.checkpoint = Some(checkpoint.to_owned());
}

fn signal() {
    let mut state = STATE.lock().unwrap_or_else(PoisonError::into_inner);
    if state.asked {
        if let Some(file) = state.checkpoint.as_ref().filter(|file| file.exists()) {
            let _ = writeln!(
                std::io::stderr(),
                "modelshot: ended at once. The answers so far are kept. To save them, run modelshot recover {}",
                typed_path(file)
            );
        }
        std::process::exit(INTERRUPTED.into());
    }
    state.asked = true;
    let waiting = state.waiting;
    CHANGED.notify_all();
    drop(state);
    if !waiting {
        // The terminal may be gone, and that is no reason to fail.
        let _ = writeln!(
            std::io::stderr(),
            "modelshot: stopping after this request and saving. It can still finish and cost money. {} again to quit now.",
            if off() { "Use kill" } else { "Press Ctrl+C" }
        );
    }
}

pub fn asked() -> bool {
    STATE.lock().unwrap_or_else(PoisonError::into_inner).asked
}

/// Whether the next request should stay unsent: somebody asked to stop, or
/// nobody reads the output any more. That counts as the first Ctrl+C.
pub fn before_request() -> bool {
    if !asked() && reader::gone() {
        STATE.lock().unwrap_or_else(PoisonError::into_inner).asked = true;
        let _ = writeln!(
            std::io::stderr(),
            "modelshot: the reader of this output closed it. Stopping before the next request and saving."
        );
    }
    asked()
}

/// Wait, and say whether somebody asked to stop.
pub fn sleep(time: Duration) -> bool {
    let end = Instant::now().checked_add(time);
    let mut state = STATE.lock().unwrap_or_else(PoisonError::into_inner);
    state.waiting = true;
    while !state.asked {
        let left = end.map_or(Duration::from_secs(3600), |end| {
            end.saturating_duration_since(Instant::now())
        });
        if left.is_zero() {
            break;
        }
        state = CHANGED
            .wait_timeout(state, left)
            .unwrap_or_else(PoisonError::into_inner)
            .0;
    }
    state.waiting = false;
    state.asked
}
