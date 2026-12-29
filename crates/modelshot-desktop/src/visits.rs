//! The way back and forward between screens, like in a browser. It lasts as
//! long as the window.
//!
//! No page says that it was left. `note_visit` looks at the window after each frame
//! and compares it with the last stop, so every way to another screen counts,
//! also one that is added later.
//!
//! Going back shows a screen again and does nothing else. What was written stays
//! where it is, a permission never comes back, and nothing is sent. The review
//! before a run is no stop. It counts as its form, so a run is always reviewed
//! anew. Only a check that is repeated without its form has nothing else to go
//! back to, and it asks for every permission again.
use super::*;
use crate::{book, community, library, results::Tab, shell::Part, steps::Step};
use eframe::egui::{Context, Id, Key, KeyboardShortcut, Modifiers, PointerButton, Popup};
use modelshot_core::listing::Entry as Item;
use modelshot_engine::view::Filter;
use std::collections::BTreeSet;
use std::mem::{discriminant, replace, take};

/// How many stops are kept in each direction.
const MOST: usize = 50;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Way {
    Back,
    Forward,
}

/// The snapshot on screen and how far its reader got.
struct Read {
    open: Option<Arc<Opened>>,
    /// The first run of the example, or the baseline of a run that ended after
    /// another program chose a new one. The saved baseline is not kept here,
    /// because going back never pins another one.
    example: Option<Arc<Opened>>,
    comparing: bool,
    tab: Tab,
    filter: Option<Filter>,
    selected: Option<(String, u8)>,
    search: String,
}

/// A screen, as far as going back to it is a step.
enum Spot {
    /// One that keeps everything itself, such as the settings.
    Page(Page),
    /// A step of the form for a new check.
    New(Step),
    /// The form that repeats this snapshot, or its review where that was opened
    /// without the form.
    Recheck(Arc<Opened>),
    Results(Read),
    Library(library::Visit),
    /// The benchmark that is open, and the page of the account above it.
    Market(Option<Box<Item>>, Option<community::Visit>),
    Manual(book::Visit),
}

/// The form of a recheck or of a schedule as it was left, with the snapshot that
/// it repeats.
struct Form {
    editor: Editor,
    base: Arc<Opened>,
    recheck: bool,
}

struct Stop {
    spot: Spot,
    /// The number of the form of a recheck or a schedule.
    form: Option<usize>,
    /// Which opening of a form this was. Each one scrolls on its own.
    opening: u32,
    /// The same for a window that shows only a part of a page.
    part: (Option<Part>, u32),
}

fn same(a: Option<&Arc<Opened>>, b: Option<&Arc<Opened>>) -> bool {
    a.map(|o| &o.entry.id) == b.map(|o| &o.entry.id)
}

impl Stop {
    /// Whether the window has stayed at this stop. Another filter, answer or
    /// search is no step of its own.
    fn is(&self, now: &Self) -> bool {
        match (&self.spot, &now.spot) {
            (Spot::Page(a), Spot::Page(b)) => a == b,
            (Spot::New(a), Spot::New(b)) => a == b,
            (Spot::Recheck(a), Spot::Recheck(b)) => same(Some(a), Some(b)),
            (Spot::Results(a), Spot::Results(b)) => {
                (a.comparing, a.tab) == (b.comparing, b.tab)
                    && same(a.open.as_ref(), b.open.as_ref())
                    && same(a.example.as_ref(), b.example.as_ref())
            }
            (Spot::Library(a), Spot::Library(b)) => a.is(b),
            (Spot::Market(a, x), Spot::Market(b, y)) => {
                let (x, y) = (x.as_ref().map(|v| v.view), y.as_ref().map(|v| v.view));
                let entry = |item: &Option<Box<Item>>| item.as_ref().map(|i| i.sha256.clone());
                x == y && (x.is_some() || entry(a) == entry(b))
            }
            (Spot::Manual(a), Spot::Manual(b)) => a.is(b),
            _ => false,
        }
    }
}

#[derive(Default)]
pub(super) struct Visits {
    here: Option<Stop>,
    /// The nearest one last, in both directions.
    back: Vec<Stop>,
    ahead: Vec<Stop>,
    /// Every form that is not on the screen, the one that was left last at the
    /// end. Some have no stop any more.
    forms: Vec<Form>,
}

impl Visits {
    /// Keep the form of a recheck or a schedule for whoever comes back to it.
    pub fn put_away(&mut self, mut editor: Editor, base: Option<Arc<Opened>>) {
        editor.clear_permissions();
        let own = |stop: &mut Stop| {
            stop.form == Some(editor.number) && matches!(stop.spot, Spot::Recheck(_))
        };
        let recheck = self.stops().any(own);
        if let Some(base) = base.filter(|_| editor.paired) {
            self.forms.push(Form {
                editor,
                base,
                recheck,
            });
            let extra = self.forms.len().saturating_sub(2 * MOST);
            self.forms.drain(..extra);
        }
    }

    /// The forms that are not on the screen.
    pub fn forms(&mut self) -> impl Iterator<Item = &mut Editor> {
        self.forms.iter_mut().map(|form| &mut form.editor)
    }

    /// The form of a stop, unless it repeats another snapshot.
    fn take(&mut self, number: Option<usize>, base: &Arc<Opened>) -> Option<Editor> {
        let own =
            |form: &Form| Some(form.editor.number) == number && form.base.entry.id == base.entry.id;
        let at = self.forms.iter().position(own)?;
        Some(self.forms.remove(at).editor)
    }

    /// The form that somebody left by going back, to go on with it where the
    /// same one is opened anew. One that a step back leads to stays there.
    fn waiting(&mut self, recheck: bool, base: &Arc<Opened>) -> Option<Editor> {
        let at = self.forms.iter().rposition(|form| {
            let number = Some(form.editor.number);
            form.recheck == recheck
                && form.base.entry.id == base.entry.id
                && !self.back.iter().any(|stop| stop.form == number)
        })?;
        Some(self.forms.remove(at).editor)
    }

    /// A review was saved in a new snapshot, which is what its reader comes back
    /// to from now on.
    pub fn reviewed(&mut self, before: &str, now: &Arc<Opened>) {
        for stop in self.stops() {
            match &mut stop.spot {
                Spot::Results(Read { open: Some(o), .. }) | Spot::Recheck(o)
                    if o.entry.id == before =>
                {
                    *o = now.clone();
                }
                _ => {}
            }
        }
        for form in self.forms.iter_mut().filter(|form| form.recheck) {
            if form.base.entry.id == before {
                form.base = now.clone();
                // Its plan names the snapshot that it repeats.
                form.editor.renew();
            }
        }
    }

    /// Nothing leads back to a check that was deleted.
    pub fn forget(&mut self, ids: &BTreeSet<String>) {
        let gone = |open: &Arc<Opened>| ids.contains(&open.entry.id);
        let stays = |stop: &Stop| match &stop.spot {
            Spot::Results(read) => !read.open.iter().chain(&read.example).any(gone),
            Spot::Recheck(base) => !gone(base),
            _ => true,
        };
        self.here.take_if(|stop| !stays(stop));
        self.back.retain(stays);
        self.ahead.retain(stays);
        self.forms.retain(|form| !gone(&form.base));
    }

    /// Every stop, the nearest one first.
    fn stops(&mut self) -> impl Iterator<Item = &mut Stop> {
        let back = self.back.iter_mut().rev();
        let ahead = self.ahead.iter_mut().rev();
        self.here.iter_mut().chain(back).chain(ahead)
    }

    fn side(&mut self, way: Way) -> (&mut Vec<Stop>, &mut Vec<Stop>) {
        match way {
            Way::Back => (&mut self.back, &mut self.ahead),
            Way::Forward => (&mut self.ahead, &mut self.back),
        }
    }

    /// Go from here to a stop on one side. Those between change sides too.
    fn turn(&mut self, way: Way, at: usize) -> Option<Stop> {
        let here = self.here.take();
        let (from, to) = self.side(way);
        to.extend(here);
        to.extend(from.drain(at + 1..).rev());
        from.pop()
    }

    /// Take in what the window shows now. True if that is another stop.
    fn arrive(&mut self, now: Stop, returned: bool) -> bool {
        let before = match &self.here {
            Some(here) if !here.is(&now) => discriminant(&here.spot),
            _ => {
                self.here = Some(now);
                return false;
            }
        };
        // A page with a Back of its own leads to the one it was opened from. In
        // a browser that is no step ahead, or both would lead to each other.
        let mut nearest = None;
        for (at, stop) in self.back.iter().enumerate().rev().filter(|_| returned) {
            if stop.is(&now) {
                nearest = Some(at);
            }
            if nearest.is_some() || discriminant(&stop.spot) != before {
                break;
            }
        }
        if let Some(at) = nearest {
            self.turn(Way::Back, at);
        } else {
            self.ahead.clear();
            self.back.extend(self.here.take());
            self.share();
            let extra = self.back.len().saturating_sub(MOST);
            self.back.drain(..extra);
        }
        self.here = Some(now);
        true
    }

    /// The same snapshot can have been opened from its file more than once. The
    /// stops hold it once.
    fn share(&mut self) {
        if let Some((last, before)) = self.back.split_last_mut()
            && let Spot::Results(last) = &mut last.spot
            && let Some(open) = &mut last.open
        {
            let known = before.iter().filter_map(|stop| match &stop.spot {
                Spot::Results(read) => read.open.as_ref(),
                _ => None,
            });
            let mut known = known.filter(|o| o.entry.id == open.entry.id);
            if let Some(known) = known.find(|o| o.entry.path == open.entry.path) {
                *open = known.clone();
            }
        }
    }

    /// A draft that was saved or discarded is gone, and so is the question how to
    /// begin it.
    fn forget_drafts(&mut self, open: Option<usize>) {
        let waiting = self.stops().filter_map(|stop| match &stop.spot {
            Spot::Library(visit) => visit.waiting(),
            _ => None,
        });
        let known: Vec<usize> = waiting.chain(open).collect();
        let gone = |stop: &Stop| matches!(&stop.spot, Spot::Library(v) if v.gone(&known));
        while let Some(at) = self.back.iter().position(gone) {
            self.back.remove(at);
            let asked = at.checked_sub(1).filter(|before| {
                matches!(
                    &self.back[*before].spot,
                    Spot::Library(library::Visit::Begin)
                )
            });
            asked.map(|before| self.back.remove(before));
        }
        self.ahead.retain(|stop| !gone(stop));
    }
}

/// Where a page says that its own Back was pressed.
fn returned_id() -> Id {
    Id::unique("went back")
}

/// Somebody pressed the Back of a page.
pub(super) fn returned(ui: &egui::Ui) {
    ui.data_mut(|d| d.insert_temp(returned_id(), true));
}

/// The keys of a browser on this system. Every layout has the arrows.
pub(super) fn keys(ctx: &Context, way: Way) -> KeyboardShortcut {
    let held = match ctx.os().is_mac() {
        true => Modifiers::COMMAND,
        false => Modifiers::ALT,
    };
    let key = match way {
        Way::Back => Key::ArrowLeft,
        Way::Forward => Key::ArrowRight,
    };
    KeyboardShortcut::new(held, key)
}

/// The buttons at the side of the mouse.
pub(super) fn side_button(ctx: &Context) -> Option<Way> {
    let pressed = |button| ctx.input(|i| i.pointer.button_pressed(button));
    match (
        pressed(PointerButton::Extra1),
        pressed(PointerButton::Extra2),
    ) {
        (true, _) => Some(Way::Back),
        (_, true) => Some(Way::Forward),
        _ => None,
    }
}

/// The keys. In a text field the arrows move the cursor, and only the keys that
/// some keyboards have for this are left.
pub(super) fn keys_pressed(ctx: &Context) -> Option<Way> {
    let own = |way| match way {
        Way::Back => KeyboardShortcut::new(Modifiers::NONE, Key::BrowserBack),
        Way::Forward => KeyboardShortcut::new(Modifiers::NONE, Key::BrowserForward),
    };
    let typing = ctx.text_edit_focused();
    let mut ways = [Way::Back, Way::Forward].into_iter();
    ways.find(|way| {
        shell::pressed_once(ctx, &own(*way))
            || !typing && shell::pressed_once(ctx, &keys(ctx, *way))
    })
}

impl App {
    /// What the window shows, with everything that it takes to show it again.
    fn stop(&self) -> Stop {
        if self.shell.book.is_page() {
            return self.at(Spot::Manual(self.shell.book.visit()));
        }
        self.under()
    }

    /// The same below the manual, which can lie in the place of a page.
    fn under(&self) -> Stop {
        let spot = match (self.page.form(), &self.baseline) {
            (Page::New, Some(base)) if self.editor.paired => Spot::Recheck(base.clone()),
            (Page::New, _) => Spot::New(self.editor.step),
            (Page::Inspect | Page::Compare, _) => Spot::Results(Read {
                open: self.current.clone(),
                example: self.example(),
                comparing: self.page == Page::Compare,
                tab: self.reading.tab,
                filter: self.reading.filter,
                selected: self.reading.selected.clone(),
                search: self.filter.clone(),
            }),
            (Page::Library, _) => Spot::Library(self.library.visit()),
            (Page::Marketplace, _) => Spot::Market(
                self.market.open.clone().map(Box::new),
                self.market.desk.visit(),
            ),
            (page, _) => Spot::Page(page),
        };
        self.at(spot)
    }

    fn at(&self, spot: Spot) -> Stop {
        let form = matches!(spot, Spot::Recheck(_) | Spot::Page(Page::Schedule));
        Stop {
            spot,
            form: (form && self.editor.paired).then_some(self.editor.number),
            opening: self.shell.forms,
            part: (self.shell.part, self.shell.parts),
        }
    }

    /// A baseline that goes when its page is left, such as that of the example.
    fn example(&self) -> Option<Arc<Opened>> {
        let own = self.draft.is_some() || self.replaced.is_none();
        self.baseline.clone().filter(|_| !own)
    }

    /// Whether the window can show a stop, and shows something else now.
    fn leads_to(&self, stop: &Stop) -> bool {
        let shown = match &stop.spot {
            Spot::Results(read) => read.open.is_some() || self.current.is_none(),
            Spot::Library(visit) => {
                self.library.shows(visit) && (!visit.moderated() || self.market.desk.moderates())
            }
            Spot::Market(_, Some(visit)) => self.market.desk.shows(visit),
            Spot::Market(Some(entry), None) => self.market.lists(entry),
            _ => true,
        };
        shown && !stop.is(&self.stop())
    }

    /// The review of a run. The way back from it is its form, if there was one.
    fn in_review(&self) -> bool {
        let straight = self.editor.paired && self.editor.straight;
        self.page != self.page.form() && !straight && !self.shell.book.is_page()
    }

    fn next_stop(&self, way: Way) -> Option<usize> {
        let stops = match way {
            Way::Back => &self.visits.back,
            Way::Forward => &self.visits.ahead,
        };
        let mut at = stops.iter().rposition(|stop| self.leads_to(stop))?;
        // What lay between two of the same may be gone. The later one counts,
        // which is the nearest one only on the way back.
        let later = |at: usize| stops[at - 1].is(&stops[at]) && self.leads_to(&stops[at - 1]);
        while way == Way::Forward && at > 0 && later(at) {
            at -= 1;
        }
        Some(at)
    }

    /// Whether there is anywhere to go.
    pub(super) fn can_go(&self, way: Way) -> bool {
        way == Way::Back && self.in_review() || self.next_stop(way).is_some()
    }

    /// Notice whether the window shows another screen than in the last frame.
    pub(super) fn note_visit(&mut self, ctx: &Context) {
        let returned = ctx.data_mut(|d| d.remove_temp::<bool>(returned_id()));
        let returned = returned.is_some() | take(&mut self.shell.book.returned);
        // The tour turns the pages by itself and puts back what it found.
        if self.shell.tour.is_some() {
            return;
        }
        let now = self.stop();
        if self.visits.arrive(now, returned) {
            // The arrows are drawn already.
            ctx.request_repaint();
        }
        let draft = self.library.draft.as_ref();
        self.visits
            .forget_drafts(draft.map(writer::Writing::number));
    }

    /// Show the last screen again, or the one that this way back came from.
    pub(super) fn go(&mut self, ctx: &Context, way: Way) {
        // A run can have ended since the last frame.
        self.note_visit(ctx);
        if way == Way::Back && self.in_review() {
            self.status = None;
            self.page = self.page.form();
            return;
        }
        let Some(at) = self.next_stop(way) else {
            return;
        };
        self.status = None;
        Popup::close_all(ctx);
        let (from, _) = self.visits.side(way);
        // Only the manual opens or closes, and the page below stays in use. With
        // another answer or form the page is read as another one.
        let manual = matches!(from[at].spot, Spot::Manual(_));
        let over = self.shell.book.is_page() && {
            let below = self.under();
            let stop = &self.visits.side(way).0[at];
            stop.is(&below) && stop.form == below.form && !matches!(stop.spot, Spot::Results(_))
        };
        if !manual && !over {
            self.leave_for(way, at);
        }
        let Some(stop) = self.visits.turn(way, at) else {
            return;
        };
        (self.shell.part, self.shell.parts) = stop.part;
        match stop.spot {
            Spot::Manual(visit) => self.shell.book.return_to(visit),
            _ if over => self.shell.book.leave_page(),
            _ => self.show(stop),
        }
        self.visits.here = Some(self.stop());
    }

    /// Put away what the page keeps for itself, before it makes way for a stop.
    fn leave_for(&mut self, way: Way, at: usize) {
        self.editor.clear_permissions();
        self.connections.leave();
        let example = self.example();
        let stop = &self.visits.side(way).0[at];
        let stays = match &stop.spot {
            Spot::Results(read) => {
                example.is_some() && same(read.example.as_ref(), example.as_ref())
            }
            _ => false,
        };
        let empties = matches!(&stop.spot, Spot::Library(visit) if visit.before_draft());
        if !stays {
            self.restore_draft();
        }
        let draft = &mut self.library.draft;
        if empties && let Some(draft) = draft.take_if(|draft| !draft.changed()) {
            let mut stops = self.visits.stops();
            let kept = stops.find_map(|stop| match &mut stop.spot {
                Spot::Library(visit) => visit.keeps(draft.number()),
                _ => None,
            });
            if let Some(kept) = kept {
                *kept = Some(draft.into());
            }
        }
    }

    /// Bring a stop back to the window.
    fn show(&mut self, stop: Stop) {
        self.shell.book.leave_page();
        match stop.spot {
            Spot::Page(page) => {
                self.page = page;
                if let Some(pinned) = self.baseline.clone()
                    && let Some(form) = self.visits.take(stop.form, &pinned)
                {
                    self.take_up(form);
                }
            }
            Spot::New(step) => {
                self.page = Page::New;
                self.editor.step = step;
            }
            Spot::Recheck(base) => {
                match (self.visits.take(stop.form, &base), base.study()) {
                    (Some(form), _) => self.take_up(form),
                    (None, Some(record)) => self.edit_recheck(record),
                    (None, None) => {}
                }
                self.page = match self.editor.straight {
                    true => Page::Confirm { schedule: false },
                    false => Page::New,
                };
                let before = self.baseline.replace(base);
                self.replaced.get_or_insert(before);
                self.update_comparison();
            }
            Spot::Results(read) => self.show_results(read),
            Spot::Library(visit) => {
                self.page = Page::Library;
                self.library.return_to(visit);
            }
            Spot::Market(entry, visit) => {
                self.page = Page::Marketplace;
                self.market.return_to(entry.map(|item| *item));
                match visit {
                    Some(visit) => self.market.desk.return_to(&visit, &self.home),
                    None => self.market.desk.leave_page(),
                }
            }
            Spot::Manual(visit) => self.shell.book.return_to(visit),
        }
        self.shell.return_to(self.page, stop.opening);
    }

    /// Go on with the form that was left by going back, in place of a new one.
    pub(super) fn go_on(&mut self) {
        if let Some(base) = self.baseline.clone()
            && let Some(form) = self.visits.waiting(self.page == Page::New, &base)
        {
            self.editor = form;
        }
    }

    /// Go on with a form that was put away, and put the one for a new snapshot
    /// aside again.
    fn take_up(&mut self, form: Editor) {
        self.editor.clear_permissions();
        self.draft = Some(replace(&mut self.editor, form));
    }

    fn show_results(&mut self, read: Read) {
        self.page = match read.comparing {
            true => Page::Compare,
            false => Page::Inspect,
        };
        let moved = !same(self.current.as_ref(), read.open.as_ref());
        if moved {
            self.current = read.open;
            self.review = None;
        }
        let example = !same(self.example().as_ref(), read.example.as_ref());
        if let Some(example) = read.example.filter(|_| example) {
            self.replaced = Some(self.baseline.replace(example));
        }
        if moved || example {
            self.update_comparison();
            self.reading.restart();
        }
        self.filter = read.search;
        self.reading.tab = read.tab;
        self.reading.filter = read.filter;
        self.reading.selected = read.selected;
        self.reading.reveal = true;
        self.reading.choosing = false;
    }
}
