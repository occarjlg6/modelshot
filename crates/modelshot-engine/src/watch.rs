//! What other programs change in the data folder while this one is open. The
//! terminal, a second window or a file manager can add, replace or delete a
//! benchmark or a snapshot at any moment.
use crate::{library, storage::Home};
use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fs::{self, Metadata};
use std::path::Path;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, SystemTime};

/// Often enough to look immediate. A look at a thousand files takes one or two
/// thousandths of a second.
const EVERY: Duration = Duration::from_millis(500);

/// The ending of the checkpoint of a run.
const PENDING: &str = "pending";

/// Size and time of the last change.
type Mark = Option<(u64, Option<SystemTime>)>;

/// The files of a folder by name, or nothing when it cannot be read. No file
/// is opened, so a look never disturbs whoever is writing one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Seen(Option<BTreeMap<OsString, Mark>>);

/// What the lists of a client are made from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sight {
    pub benchmarks: Seen,
    pub snapshots: Seen,
    /// The saved models and profiles, which are one file.
    pub saved: Seen,
}

fn mark(metadata: &Metadata) -> Mark {
    Some((metadata.len(), metadata.modified().ok()))
}

/// The files with one of these endings.
fn look(folder: &Path, endings: &[&str]) -> Seen {
    let read = || {
        let mut files = BTreeMap::new();
        for entry in fs::read_dir(folder)? {
            let entry = entry?;
            let path = entry.path();
            let ending = path.extension().and_then(OsStr::to_str);
            let Some(ending) = ending.filter(|own| endings.contains(own)) else {
                continue;
            };
            // It can be gone since the folder was read.
            let Ok(metadata) = entry.metadata() else {
                continue;
            };
            // A checkpoint grows with every answer, and no list shows that.
            let mark = (ending != PENDING).then(|| mark(&metadata)).flatten();
            files.insert(entry.file_name(), mark);
        }
        Ok::<_, std::io::Error>(files)
    };
    Seen(read().ok())
}

impl Home {
    /// The files that `benchmarks` reads.
    pub fn see_benchmarks(&self) -> Seen {
        look(&self.0.join("benchmarks"), &[library::PACK])
    }

    /// The files that `history` reads.
    pub fn see_snapshots(&self) -> Seen {
        look(&self.snapshots(), &["modelshot", PENDING])
    }

    pub fn see(&self) -> Sight {
        let path = self.saved_path();
        let saved = path.symlink_metadata().ok();
        Sight {
            benchmarks: self.see_benchmarks(),
            snapshots: self.see_snapshots(),
            saved: Seen(saved.map(|m| [(path.into_os_string(), mark(&m))].into())),
        }
    }
}

/// Looks at the data folder on a thread of its own until it is dropped.
pub struct Watch {
    news: Receiver<Sight>,
    /// The thread ends when this is gone.
    _stop: Sender<()>,
}

impl Watch {
    /// `changed` is called on that thread whenever there is something to take
    /// in, first with what is there now.
    pub fn new(home: &Home, changed: impl Fn() + Send + 'static) -> Self {
        let home = home.clone();
        let (stop, stopped) = mpsc::channel();
        let (sender, news) = mpsc::channel();
        std::thread::spawn(move || {
            let (mut last, mut told) = (None, None);
            while stopped.recv_timeout(EVERY) == Err(RecvTimeoutError::Timeout) {
                let now = Some(home.see());
                // Half a file is no news. What is still being written looks
                // different the next time.
                if now == last
                    && now != told
                    && let Some(sight) = now.clone()
                {
                    if sender.send(sight).is_err() {
                        break;
                    }
                    told.clone_from(&now);
                    changed();
                }
                last = now;
            }
        });
        Self { news, _stop: stop }
    }

    /// The data folder as it is now, if it changed since the last time.
    pub fn news(&self) -> Option<Sight> {
        self.news.try_iter().last()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::time::Instant;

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
                now.snapshots != before.snapshots,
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
        // A run that begins, goes on and ends.
        put("snapshots/run.pending", "1");
        assert_eq!(changed(), [false, true, false]);
        put("snapshots/run.pending", "one more answer");
        assert_eq!(changed(), [false; 3]);
        fs::remove_file(home.0.join("snapshots/run.pending")).unwrap();
        assert_eq!(changed(), [false, true, false]);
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
        let mut sight = None;
        let mut news = || {
            wait(|| {
                sight = watch.news();
                sight.is_some()
            });
            sight.take().unwrap()
        };
        assert_eq!(news(), home.see());
        fs::write(home.0.join("benchmarks/a.modelshot-pack"), "1").unwrap();
        assert_eq!(news(), home.see());
        std::thread::sleep(3 * EVERY);
        assert_eq!(watch.news(), None);
        drop(watch);
        wait(|| Arc::strong_count(&calls) == 1);
        fs::remove_dir_all(&home.0).unwrap();
    }
}
