//! Stopping in order. The first Ctrl+C lets the request in progress end, so
//! that the answers already paid for are saved. The second ends at once.
use crate::reader;
use modelshot_engine::display::{path as shown, typed_path};
use std::error::Error;
use std::fmt;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::{Condvar, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

/// What a shell reports for a program that Ctrl+C ended.
const INTERRUPTED: u8 = 130;

struct State {
    asked: bool,
    /// Nothing is in progress, so nothing has to end first.
    waiting: bool,
    /// The same until this moment, because the provider limits requests.
    paused: Option<Instant>,
    work: Work,
    /// The last snapshot of this command.
    saved: Option<PathBuf>,
}

/// What a program that is ended at once leaves behind.
enum Work {
    None,
    /// The file with the answers of the last run, until a snapshot takes its
    /// place, and how many answers in it are complete.
    Run(PathBuf, usize),
    /// A request to a judge. No file holds the verdict yet.
    Judge,
}

static STATE: Mutex<State> = Mutex::new(State {
    asked: false,
    waiting: false,
    paused: None,
    work: Work::None,
    saved: None,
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

fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Remember which file gets the answers from now on, for the last words of a
/// program that is ended at once.
pub fn remember(checkpoint: &Path) {
    state().work = Work::Run(checkpoint.to_owned(), 0);
}

/// One more answer is in that file.
pub fn answered() {
    if let Work::Run(_, answers) = &mut state().work {
        *answers += 1;
    }
}

/// A judge is asked from now on.
pub fn judging() {
    state().work = Work::Judge;
}

/// Remember where the snapshot is. Nothing in progress can be lost any more.
pub fn saved(snapshot: &Path) {
    let mut state = state();
    state.work = Work::None;
    state.saved = Some(snapshot.to_owned());
}

/// What an error says. Where only the output took no more text, a snapshot can
/// be there all the same, and nobody should pay for it twice.
pub fn told(error: &(dyn Error + 'static)) -> String {
    match state().saved.as_ref().filter(|_| error.is::<io::Error>()) {
        Some(snapshot) => format!("{error}. The snapshot is saved in {}", shown(snapshot)),
        None => error.to_string(),
    }
}

/// The last words of a program that is ended at once.
fn left(state: &State) -> String {
    match (&state.work, &state.saved) {
        (Work::Run(file, 0), _) if file.exists() => format!(
            " No answer had arrived, so you can delete {}. The last request can still have cost money.",
            shown(file)
        ),
        (Work::Run(file, _), _) if file.exists() => format!(
            " The answers so far are kept. To save them, run modelshot recover {}",
            typed_path(file)
        ),
        (Work::Judge, _) => {
            " Nothing was saved. The request to the judge can still have cost money.".into()
        }
        (_, Some(snapshot)) => format!(" The snapshot is saved in {}", shown(snapshot)),
        _ => String::new(),
    }
}

fn signal() {
    let mut state = state();
    if state.asked {
        let _ = writeln!(io::stderr(), "modelshot: ended at once.{}", left(&state));
        std::process::exit(INTERRUPTED.into());
    }
    state.asked = true;
    let paused = state.paused.is_some_and(|until| Instant::now() < until);
    let waiting = state.waiting || paused;
    CHANGED.notify_all();
    drop(state);
    if !waiting {
        // The terminal may be gone, and that is no reason to fail.
        let _ = writeln!(
            io::stderr(),
            "modelshot: stopping after this request and saving. It can still finish and cost money. {} again to quit now.",
            if off() { "Use kill" } else { "Press Ctrl+C" }
        );
    }
}

/// Say that the provider limits requests, so nothing is sent for this time.
pub fn pause(time: Duration) {
    state().paused = Instant::now().checked_add(time);
    let _ = writeln!(
        io::stderr(),
        "  The provider limits requests. Resuming in {} s.",
        time.as_millis().div_ceil(1000)
    );
}

pub fn asked() -> bool {
    state().asked
}

/// Whether the next request should stay unsent: somebody asked to stop, or
/// nobody reads the output any more. That counts as the first Ctrl+C.
pub fn before_request() -> bool {
    if !asked() && reader::gone() {
        state().asked = true;
        let _ = writeln!(
            io::stderr(),
            "modelshot: the reader of this output closed it. Stopping before the next request and saving."
        );
    }
    asked()
}

/// Wait, and say whether somebody asked to stop.
pub fn sleep(time: Duration) -> bool {
    let end = Instant::now().checked_add(time);
    let mut state = state();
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
