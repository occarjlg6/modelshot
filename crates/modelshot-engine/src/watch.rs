//! What other programs change in the data folder while this one is open. The
//! terminal, a second window or a file manager can add, replace or delete a
//! benchmark or a snapshot at any moment.
use crate::storage::{History, Home};
use crate::{checkpoint, library};
use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fs::{self, Metadata};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant, SystemTime};

/// Often enough to look immediate.
const EVERY: Duration = Duration::from_millis(500);

/// Size and time of the last change.
type Mark = (u64, Option<SystemTime>);

/// The files of a folder by name, or nothing when it cannot be read. None of
/// them is opened, so a look never disturbs whoever is writing one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Seen(Option<BTreeMap<OsString, Mark>>);

/// What the lists of a client are made from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sight {
    pub benchmarks: Seen,
    pub snapshots: Seen,
    /// Checkpoints of runs that were interrupted, as in `History`.
    pub pending: Vec<PathBuf>,
    /// The saved models and profiles, which are one file.
    pub saved: Seen,
    /// The ID of the baseline.
    pub pinned: Option<String>,
    /// Its file. The same ID saved once more is news for a window that has
    /// pinned another one meanwhile.
    pub pin: Seen,
}

pub enum News {
    /// Something in the data folder is different now.
    Folder(Sight),
    /// The snapshots that `Watch::read` asked for, and the look from just
    /// before they were read.
    Snapshots(Seen, History),
}

fn mark(metadata: &Metadata) -> Mark {
    (metadata.len(), metadata.modified().ok())
}

/// A single file.
fn one(path: PathBuf) -> Seen {
    let found = path.symlink_metadata().ok();
    Seen(found.map(|m| [(path.into_os_string(), mark(&m))].into()))
}

/// The files with this ending. `other` gets the rest.
fn look(folder: &Path, ending: &str, mut other: impl FnMut(PathBuf)) -> Seen {
    let mut read = || {
        let mut files = BTreeMap::new();
        for entry in fs::read_dir(folder)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(OsStr::to_str) != Some(ending) {
                other(path);
                continue;
            }
            // It can be gone since the folder was read.
            if let Ok(metadata) = entry.metadata() {
                files.insert(entry.file_name(), mark(&metadata));
            }
        }
        Ok::<_, std::io::Error>(files)
    };
    Seen(read().ok())
}

impl Home {
    /// The files that `benchmarks` reads.
    pub fn see_benchmarks(&self) -> Seen {
        look(&self.0.join("benchmarks"), library::PACK, |_| {})
    }

    /// The files that `history` reads.
    pub fn see_snapshots(&self) -> Seen {
        look(&self.snapshots(), "modelshot", |_| {})
    }

    pub fn see(&self) -> Sight {
        let mut pending = Vec::new();
        let snapshots = look(&self.snapshots(), "modelshot", |path| {
            if path.extension().is_some_and(|e| e == "pending")
                && path.symlink_metadata().is_ok_and(|m| m.is_file())
                && !checkpoint::in_use(&path)
            {
                pending.push(path);
            }
        });
        pending.sort();
        Sight {
            benchmarks: self.see_benchmarks(),
            snapshots,
            pending,
            saved: one(self.saved_path()),
            pin: one(self.pin_path()),
            pinned: self.pinned_id(),
        }
    }
}

enum Ask {
    Read,
    Tell,
}

/// Looks at the data folder on a thread of its own until it is dropped.
pub struct Watch {
    news: Receiver<(Instant, News)>,
    /// The thread ends when this is gone.
    ask: Sender<Ask>,
}

impl Watch {
    /// `changed` is called on that thread whenever there is something to take
    /// in, first with what is there now.
    pub fn new(home: &Home, changed: impl Fn() + Send + 'static) -> Self {
        let home = home.clone();
        let (ask, asked) = mpsc::channel();
        let (sender, news) = mpsc::channel();
        std::thread::spawn(move || {
            let (mut last, mut told) = (None, None);
            loop {
                let waited = asked.recv_timeout(EVERY);
                let at = Instant::now();
                let found = match waited {
                    Err(RecvTimeoutError::Disconnected) => break,
                    Ok(ask) => {
                        // Whoever reads a folder can find a file that no look
                        // has seen yet, and that is gone before the next one.
                        told = None;
                        if !std::iter::once(ask)
                            .chain(asked.try_iter())
                            .any(|ask| matches!(ask, Ask::Read))
                        {
                            continue;
                        }
                        let seen = home.see_snapshots();
                        let history = home.history(false).ok();
                        history.map(|history| News::Snapshots(seen, history))
                    }
                    Err(RecvTimeoutError::Timeout) => {
                        let now = home.see();
                        // Half a file is no news. What is still being written
                        // looks different the next time.
                        let settled = last.as_ref() == Some(&now) && told.as_ref() != Some(&now);
                        if settled {
                            told = Some(now.clone());
                        }
                        last = Some(now.clone());
                        settled.then_some(News::Folder(now))
                    }
                };
                if let Some(found) = found {
                    if sender.send((at, found)).is_err() {
                        break;
                    }
                    changed();
                }
            }
        });
        Self { news, ask }
    }

    /// Have the snapshots read on that thread, because many of them take a
    /// moment. They arrive as news.
    pub fn read(&self) {
        let _ = self.ask.send(Ask::Read);
    }

    /// Have the next look told also when nothing changed since the last one,
    /// for an owner that has read a part of the folder itself.
    pub fn tell(&self) {
        let _ = self.ask.send(Ask::Tell);
    }

    /// What arrived since the last time, and when the thread began to look.
    pub fn news(&self) -> impl Iterator<Item = (Instant, News)> {
        self.news.try_iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::sync::Arc;

    fn home(name: &str) -> Home {
        let time = modelshot_core::study::now_ms().unwrap();
        let name = format!("modelshot-watch-{name}-{}-{time}", std::process::id());
        let home = Home(std::env::temp_dir().join(name));
        for folder in ["snapshots", "benchmarks"] {
            fs::create_dir_all(home.0.join(folder)).unwrap();
        }
        home
    }

    fn wait(mut done: impl FnMut() -> bool) {
        let end = Instant::now() + Duration::from_secs(30);
        while !done() {
            assert!(Instant::now() < end, "nothing happened");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    #[test]
    fn only_what_a_list_shows_is_news() {
        let home = home("sight");
        let put = |file: &str, text: &str| fs::write(home.0.join(file), text).unwrap();
        let mut before = home.see();
        let mut changed = || {
            let now = home.see();
            let parts = [
                now.benchmarks != before.benchmarks,
                now.snapshots != before.snapshots || now.pending != before.pending,
                now.saved != before.saved,
            ];
            before = now;
            parts
        };
        assert_eq!(changed(), [false; 3]);
        put("benchmarks/a.modelshot-pack", "1");
        assert_eq!(changed(), [true, false, false]);
        put("benchmarks/a.modelshot-pack", "longer");
        assert_eq!(changed(), [true, false, false]);
        put("snapshots/a.modelshot", "1");
        assert_eq!(changed(), [false, true, false]);
        put("saved.json", "{}");
        assert_eq!(changed(), [false, false, true]);
        // A run that begins, goes on and dies. Nobody has to know before that.
        let run = home.0.join("snapshots/run.pending");
        let mut file = fs::File::create_new(&run).unwrap();
        assert_eq!(changed(), [false; 3]);
        // The look above has left the lock to the run.
        file.try_lock().unwrap();
        for answer in ["one", "two"] {
            file.write_all(answer.as_bytes()).unwrap();
            assert_eq!(changed(), [false; 3]);
        }
        drop(file);
        assert_eq!(changed(), [false, true, false]);
        assert_eq!(home.see().pending, [run.as_path()]);
        assert_eq!(home.history(false).unwrap().pending, [run.as_path()]);
        fs::remove_file(&run).unwrap();
        assert_eq!(changed(), [false, true, false]);
        // The baseline, also when the same one is saved again after another.
        let id = "a".repeat(64);
        home.pin(Some(&id)).unwrap();
        let first = home.see();
        assert_eq!(first.pinned, Some(id.clone()));
        std::thread::sleep(Duration::from_millis(50));
        home.pin(Some(&id)).unwrap();
        assert_ne!(home.see(), first);
        // Files of others, and those that every list leaves out.
        for file in ["snapshots/a.tmp", "benchmarks/a.damaged", "notes.txt"] {
            put(file, "1");
        }
        assert_eq!(changed(), [false; 3]);
        // A folder that is gone holds something else than an empty one.
        fs::remove_dir_all(home.0.join("benchmarks")).unwrap();
        assert_eq!(changed(), [true, false, false]);
        fs::remove_dir_all(&home.0).unwrap();
    }

    #[test]
    fn a_change_arrives_once_and_the_thread_ends_with_its_owner() {
        let home = home("thread");
        let calls = Arc::new(());
        let held = calls.clone();
        let watch = Watch::new(&home, move || {
            let _ = &held;
        });
        let news = || {
            let mut found = None;
            wait(|| {
                found = watch.news().last();
                found.is_some()
            });
            found.unwrap().1
        };
        let folder = |news| matches!(news, News::Folder(sight) if sight == home.see());
        assert!(folder(news()));
        fs::write(home.0.join("benchmarks/a.modelshot-pack"), "1").unwrap();
        assert!(folder(news()));
        std::thread::sleep(3 * EVERY);
        assert!(watch.news().next().is_none());
        let (run, _) = crate::simulated(42).unwrap();
        home.save(&run, None).unwrap();
        assert!(folder(news()));
        watch.read();
        let News::Snapshots(seen, history) = news() else {
            panic!("a look instead of the snapshots");
        };
        assert_eq!(seen, home.see_snapshots());
        assert_eq!(history.entries.len(), 1);
        for ask in [|_: &Watch| {}, Watch::tell] {
            ask(&watch);
            assert!(folder(news()));
            std::thread::sleep(3 * EVERY);
            assert!(watch.news().next().is_none());
        }
        drop(watch);
        wait(|| Arc::strong_count(&calls) == 1);
        fs::remove_dir_all(&home.0).unwrap();
    }
}
