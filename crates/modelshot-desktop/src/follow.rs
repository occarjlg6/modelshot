//! Keeps the lists in step with the data folder while the window is open. The
//! terminal and other windows add to the same folder.
use super::*;
use modelshot_engine::watch::{Seen, Sight, Watch};

/// What the lists were read from, to tell news from what the window wrote.
#[derive(Default)]
pub(super) struct Follower {
    watch: Option<Watch>,
    /// News that arrived while a list had to stay as it is.
    waiting: Option<Sight>,
    benchmarks: Seen,
    snapshots: Seen,
    saved: Seen,
}

impl Follower {
    /// For the lists that are read right after this.
    pub fn new(home: &Home) -> Self {
        Self {
            snapshots: home.see_snapshots(),
            ..Default::default()
        }
    }

    /// As if a look at the folder had just arrived.
    #[cfg(test)]
    pub fn tell(&mut self, home: &Home) {
        self.waiting = Some(home.see());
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
    pub(super) fn keep_up(&mut self) {
        let news = self.follower.watch.as_ref().and_then(Watch::news);
        self.follower.waiting = news.or(self.follower.waiting.take());
        // The search counts its rows, and Enter must open the one that is lit.
        if self.shell.jump.is_some() {
            return;
        }
        let Some(now) = self.follower.waiting.take() else {
            return;
        };
        if now.benchmarks != self.follower.benchmarks {
            self.library.reread();
        }
        if now.saved != self.follower.saved {
            self.shelf.refresh(&self.home);
            self.follower.saved = now.saved;
        }
        if now.snapshots != self.follower.snapshots {
            let known = self.history.pending.clone();
            if self.read_history(false).is_ok() && self.job.is_some() {
                // The checkpoint of a run in this window is not interrupted.
                self.history.pending = known;
            }
        }
    }

    /// Read the list of snapshots again.
    pub(super) fn read_history(&mut self, rebuild: bool) -> Result<()> {
        // Looked at first, so that a later change is still news.
        let seen = self.home.see_snapshots();
        self.history = self.home.history(rebuild)?;
        self.follower.snapshots = seen;
        Ok(())
    }

    /// The library is about to be read.
    pub(super) fn note_library(&mut self) {
        self.follower.benchmarks = self.home.see_benchmarks();
    }
}
