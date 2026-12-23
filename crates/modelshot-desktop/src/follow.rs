//! Keeps the lists in step with the data folder while the window is open. The
//! terminal and other windows add to the same folder.
use super::*;
use modelshot_engine::watch::{News, Seen, Sight, Watch};

/// What the lists were read from, to tell news from what the window wrote.
#[derive(Default)]
pub(super) struct Follower {
    watch: Option<Watch>,
    /// News that arrived while the lists had to stay as they are.
    waiting: Option<(Instant, Sight)>,
    history: Option<(Instant, Seen, History)>,
    benchmarks: Seen,
    snapshots: Seen,
    saved: Seen,
    /// When the snapshots in the window were read.
    read: Option<Instant>,
}

impl Follower {
    /// For the lists that are read right after this.
    pub fn new(home: &Home) -> Self {
        Self {
            read: Some(Instant::now()),
            snapshots: home.see_snapshots(),
            ..Default::default()
        }
    }

    /// As if a look at the folder had just arrived.
    #[cfg(test)]
    pub fn tell(&mut self, home: &Home) {
        self.waiting = Some((Instant::now(), home.see()));
    }
}

impl App {
    /// Follow the data folder from now on.
    pub(super) fn follow(&mut self, ctx: &egui::Context) {
        let ctx = ctx.clone();
        let changed = move || ctx.request_repaint();
        self.follower.watch = Some(Watch::new(&self.home, changed));
    }

    /// Take in what another program changed. A list that cannot be read stays
    /// as it was, because nobody asked for it here.
    pub(super) fn keep_up(&mut self, ctx: &egui::Context) {
        for (at, news) in self.follower.watch.iter().flat_map(Watch::news) {
            match news {
                News::Folder(now) => self.follower.waiting = Some((at, now)),
                News::Snapshots(seen, list) => self.follower.history = Some((at, seen, list)),
            }
        }
        if self.follower.waiting.is_none() && self.follower.history.is_none() {
            return;
        }
        // The search and the open lists count their rows, and Enter must take
        // the one that is lit.
        if self.shell.jump.is_some() || egui::Popup::is_any_open(ctx) {
            ctx.request_repaint_after(Duration::from_millis(500));
            return;
        }
        if let Some((at, seen, history)) = self.follower.history.take()
            && Some(at) >= self.follower.read
        {
            let known = std::mem::replace(&mut self.history, history).pending;
            self.note_interrupted(&known);
            self.follower.snapshots = seen;
            self.follower.read = Some(at);
        }
        let Some((at, now)) = self.follower.waiting.take() else {
            return;
        };
        if now.benchmarks != self.follower.benchmarks {
            self.library.reread();
        }
        if now.saved != self.follower.saved {
            self.shelf.refresh(&self.home);
            self.follower.saved = now.saved;
        }
        // A look from before the snapshots were read knows less than the list.
        if Some(at) < self.follower.read {
            return;
        }
        let known = std::mem::replace(&mut self.history.pending, now.pending);
        self.note_interrupted(&known);
        if now.snapshots != self.follower.snapshots {
            match &self.follower.watch {
                Some(watch) => watch.read(),
                None => drop(self.read_history(false)),
            }
        }
    }

    /// A run of this window has let go of its answers a moment before their
    /// snapshot is saved. If that fails, the end of the run says so.
    fn note_interrupted(&mut self, known: &[PathBuf]) {
        if self.job.is_some() {
            self.history.pending.retain(|file| known.contains(file));
        }
    }

    /// Read the list of snapshots again.
    pub(super) fn read_history(&mut self, rebuild: bool) -> Result<()> {
        // Looked at first, so that a later change is still news.
        let (at, seen) = (Instant::now(), self.home.see_snapshots());
        self.history = self.home.history(rebuild)?;
        self.follower.snapshots = seen;
        self.follower.read = Some(at);
        Ok(())
    }

    /// The library is about to be read.
    pub(super) fn note_library(&mut self) {
        self.follower.benchmarks = self.home.see_benchmarks();
    }
}
