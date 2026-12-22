//! Stopping in order. The first Ctrl+C lets the request in progress end, so
//! that the answers already paid for are saved. The second ends at once.
use std::io::Write;
use std::sync::{Condvar, Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};

static ASKED: Mutex<bool> = Mutex::new(false);
static CHANGED: Condvar = Condvar::new();

/// Listen from now on. A signal that whoever started Modelshot had already
/// taken over, as `nohup` does, stays theirs.
pub fn listen() {
    static LISTENING: OnceLock<bool> = OnceLock::new();
    LISTENING.get_or_init(|| ctrlc::try_set_handler(signal).is_ok());
}

fn signal() {
    let mut asked = ASKED.lock().unwrap_or_else(PoisonError::into_inner);
    if *asked {
        // What a shell reports for a program that Ctrl+C ended.
        std::process::exit(130);
    }
    *asked = true;
    CHANGED.notify_all();
    drop(asked);
    // The terminal may be gone, and that is no reason to fail.
    let _ = writeln!(
        std::io::stderr(),
        "modelshot: stopping after this request and saving. It can still finish and cost money. Press Ctrl+C again to quit now."
    );
}

pub fn asked() -> bool {
    *ASKED.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Wait, and say whether somebody asked to stop.
pub fn sleep(time: Duration) -> bool {
    let end = Instant::now().checked_add(time);
    let mut asked = ASKED.lock().unwrap_or_else(PoisonError::into_inner);
    while !*asked {
        let left = end.map_or(Duration::from_secs(3600), |end| {
            end.saturating_duration_since(Instant::now())
        });
        if left.is_zero() {
            break;
        }
        asked = CHANGED
            .wait_timeout(asked, left)
            .unwrap_or_else(PoisonError::into_inner)
            .0;
    }
    *asked
}
