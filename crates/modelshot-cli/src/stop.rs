//! Stopping in order. The first Ctrl+C lets the request in progress end, so
//! that the answers already paid for are saved. The second ends at once.
use crate::reader;
use std::error::Error;
use std::fmt;
use std::io::Write;
use std::process::ExitCode;
use std::sync::{Condvar, Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};

/// What a shell reports for a program that Ctrl+C ended.
const INTERRUPTED: u8 = 130;

struct State {
    asked: bool,
    /// Nothing is in progress, so nothing has to end first.
    waiting: bool,
}

static STATE: Mutex<State> = Mutex::new(State {
    asked: false,
    waiting: false,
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

/// Listen from now on. A signal that whoever started Modelshot had already
/// taken over, as `nohup` does, stays theirs.
pub fn listen() {
    static LISTENING: OnceLock<bool> = OnceLock::new();
    LISTENING.get_or_init(|| ctrlc::try_set_handler(signal).is_ok());
}

fn signal() {
    let mut state = STATE.lock().unwrap_or_else(PoisonError::into_inner);
    if state.asked {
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
            "modelshot: stopping after this request and saving. It can still finish and cost money. Press Ctrl+C again to quit now."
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
