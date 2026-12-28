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
    /// The saved baseline that the window took over, and the one that the last
    /// look found.
    pinned: Option<String>,
    elsewhere: Option<String>,
    /// When the window itself saved or read it.
    pinned_at: Option<Instant>,
    /// The one that could not be opened where the list of now has it.
    unopened: Option<String>,
    /// The window has another baseline, and nobody was told yet.
    untold: bool,
    /// The form that was open at the last look.
    form: Option<Page>,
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

    /// The window has read a part of the folder itself.
    fn look_again(&self) {
        if let Some(watch) = &self.watch {
            watch.tell();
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
        let other = self.follower.elsewhere != self.follower.pinned || self.follower.untold;
        if self.follower.waiting.is_none() && self.follower.history.is_none() && !other {
            self.follower.form = self.open_form();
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
            self.board.forget();
            self.follower.snapshots = seen;
            self.follower.read = Some(at);
            self.follower.unopened = None;
        }
        if let Some((at, now)) = self.follower.waiting.take() {
            self.take_in(at, now);
        }
        self.follow_baseline();
        // What a run or a file dialog said a moment ago is read first. While a
        // page has a baseline of its own, nothing changed on the screen yet.
        if self.follower.untold && self.status.is_none() && self.replaced.is_none() {
            self.follower.untold = false;
            let text = t!(
                "The check that new ones are compared with was changed in the terminal or in another window."
            );
            self.status = Some((text.into(), false));
        }
    }

    fn take_in(&mut self, at: Instant, now: Sight) {
        if now.benchmarks != self.follower.benchmarks {
            self.library.reread();
        }
        if now.saved != self.follower.saved {
            self.shelf.refresh(&self.home);
            self.follower.saved = now.saved;
            self.follower.look_again();
        }
        // A look from before a change in this window knows less than it does.
        if Some(at) >= self.follower.pinned_at {
            self.follower.elsewhere = now.pinned;
        }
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

    /// The form that can repeat the baseline, also while it is reviewed.
    fn open_form(&self) -> Option<Page> {
        Some(self.page.form()).filter(|page| matches!(page, Page::New | Page::Schedule))
    }

    /// Compare with what the terminal or another window pinned. A form that
    /// repeats the baseline keeps the one that it shows until another page
    /// opens, and so do a run from it, the tour and the report whose name is
    /// being chosen.
    fn follow_baseline(&mut self) {
        let form = self.open_form();
        let before = std::mem::replace(&mut self.follower.form, form);
        if self.follower.elsewhere == self.follower.pinned
            || form.is_some() && form == before
            || self.shell.tour.is_some()
            || self.picker.is_some()
            || self.job.as_ref().is_some_and(|job| !job.scheduled)
        {
            return;
        }
        let next = match &self.follower.elsewhere {
            None => None,
            Some(id) => {
                // It can be newer than the list, or have another name since
                // then. The next list is on its way.
                let found = self.history.entries.iter().find(|e| e.id == *id);
                let Some(entry) = found.filter(|_| self.follower.unopened.as_ref() != Some(id))
                else {
                    return;
                };
                match Opened::load(entry.path.clone()) {
                    Ok(opened) if opened.entry.id == *id => Some(Arc::new(opened)),
                    _ => {
                        self.follower.unopened = Some(id.clone());
                        return;
                    }
                }
            }
        };
        self.follower.pinned.clone_from(&self.follower.elsewhere);
        self.follower.untold = true;
        // The example and the form of a recheck have a baseline of their own,
        // and the saved one comes back after them.
        if let Some(own) = &mut self.replaced {
            *own = next;
            return;
        }
        self.baseline = next;
        self.editor.paired = false;
        self.editor.clear_permissions();
        self.update_comparison();
    }

    /// Save the ID of the baseline, or that there is none.
    pub(super) fn pin(&mut self, id: Option<&str>) -> Result<()> {
        self.home.pin(id)?;
        self.note_pin(id.map(Into::into));
        Ok(())
    }

    /// The saved baseline that the window has from now on.
    pub(super) fn note_pin(&mut self, id: Option<String>) {
        self.follower.pinned.clone_from(&id);
        self.follower.elsewhere = id;
        self.follower.pinned_at = Some(Instant::now());
        self.follower.untold = false;
    }

    /// The file of an open snapshot. Its name can have changed since it was
    /// opened, and then the list knows the present one.
    pub(super) fn file_of<'a>(&'a self, open: &'a Entry) -> &'a std::path::Path {
        let entries = &self.history.entries;
        if entries.iter().any(|e| e.path == open.path) {
            return &open.path;
        }
        &entries
            .iter()
            .find(|e| e.id == open.id)
            .unwrap_or(open)
            .path
    }

    /// Whether another program has saved a baseline that the window does not
    /// have yet.
    pub(super) fn newer_pin(&self) -> Option<Option<String>> {
        let saved = self.home.pinned_id();
        (saved != self.follower.pinned).then_some(saved)
    }

    /// Let go of the baseline of this window. What another program pinned
    /// since then stays, and the window takes it over.
    pub(super) fn unpin(&mut self) -> Result<()> {
        match self.newer_pin() {
            None => self.pin(None)?,
            Some(saved) => self.follower.elsewhere = saved,
        }
        Ok(())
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
        self.board.forget();
        self.follower.snapshots = seen;
        self.follower.read = Some(at);
        self.follower.unopened = None;
        self.follower.look_again();
        Ok(())
    }

    /// The library is about to be read.
    pub(super) fn note_library(&mut self) {
        self.follower.benchmarks = self.home.see_benchmarks();
        self.follower.look_again();
    }
}
