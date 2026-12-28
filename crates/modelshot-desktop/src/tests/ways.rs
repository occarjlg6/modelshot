//! Random ways through the window. As many steps forward as back have to show
//! the same screens again, and no step may lose, allow or start anything.
use super::*;
use crate::{library::Visit, results::Tab, steps::Step, visits::Way};
use modelshot_engine::view::Filter;

/// A small generator, so that a walk can be repeated by its number.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 33) as usize % sides
    }

    fn pick<'a, T>(&mut self, all: &'a [T]) -> &'a T {
        &all[self.roll(all.len())]
    }
}

struct Walk {
    app: App,
    ctx: Context,
    dice: Dice,
    files: Vec<PathBuf>,
    /// The saved baseline of the person.
    pinned: Option<String>,
    names: usize,
    log: Vec<String>,
}

impl Walk {
    fn new(number: u64, w: &Workspace) -> Self {
        let mut app = w.app();
        let runs = [17, 18].map(|seed| modelshot_engine::simulated(seed).unwrap());
        let runs = runs.iter().flat_map(|(first, last)| [first, last]);
        let files: Vec<PathBuf> = runs.map(|run| app.home.save(run, None).unwrap()).collect();
        app.perform(Action::Refresh).unwrap();
        app.perform(Action::Pin(files[0].clone())).unwrap();
        let mut walk = Self {
            pinned: app.home.pinned_id(),
            app,
            ctx: test_context(),
            dice: Dice(number.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1),
            files,
            names: 0,
            log: Vec::new(),
        };
        walk.settle();
        walk
    }

    fn settle(&mut self) {
        for _ in 0..3 {
            frame(&mut self.app, &self.ctx, vec![]);
        }
    }

    /// What a way back has to bring again.
    fn shown(&self) -> String {
        let app = &self.app;
        if app.shell.book.is_page() {
            return format!("the manual at {}", app.shell.book.place.chapter);
        }
        let id = |open: &Option<Arc<Opened>>| open.as_ref().map(|o| o.entry.id[..6].to_owned());
        let base = id(&app.baseline);
        // The review before a run counts as its form.
        match app.page.form() {
            Page::New | Page::Schedule => {
                let form = &app.editor;
                let base = base.filter(|_| form.paired);
                let step = (!form.paired).then_some(form.step);
                let page = app.page.form();
                format!("{page:?} {base:?} {step:?} {} {}", form.straight, form.name)
            }
            Page::Inspect | Page::Compare => {
                let r = &app.reading;
                let answer = r.selected.as_ref().filter(|_| r.tab == Tab::Answers);
                let base = base.filter(|_| app.page == Page::Compare);
                format!(
                    "{:?} {:?} {base:?} {:?} {:?} {answer:?} {}",
                    app.page,
                    id(&app.current),
                    r.tab,
                    r.filter,
                    app.filter
                )
            }
            Page::Library => match app.library.visit() {
                Visit::List => "the list of benchmarks".into(),
                Visit::Begin => "how to begin a benchmark".into(),
                Visit::Draft(number, sheet, _) => {
                    let name = &app.library.draft.as_ref().unwrap().content.name;
                    format!("draft {number} {name} {sheet}")
                }
                Visit::Preview(pack, ..) => format!("benchmark {}", pack.name),
            },
            page => format!("{page:?}"),
        }
    }

    /// The name of a model or of a benchmark, typed by hand.
    fn typed(&mut self) -> String {
        self.names += 1;
        format!("typed {}", self.names)
    }

    fn press(&mut self, text: &str) {
        let page = visible(&mut self.app, &self.ctx);
        if page.lines().any(|line| line == text) {
            click(&mut self.app, &self.ctx, text);
        }
    }

    /// Something that a person can do on the page of now.
    fn act(&mut self) {
        let (page, manual) = (self.app.page, self.app.shell.book.is_page());
        let results = matches!(page, Page::Inspect | Page::Compare) && self.app.current.is_some();
        let what = self.dice.roll(12);
        match what {
            0..=2 => {
                let pages = [
                    Page::Home,
                    Page::Snapshots,
                    Page::New,
                    Page::Library,
                    Page::Settings,
                    Page::Schedule,
                    Page::Compare,
                ];
                self.app.navigate(*self.dice.pick(&pages));
                // The window does this with every page that it opens.
                self.app.editor.clear_permissions();
            }
            3 => {
                let file = self.dice.pick(&self.files).clone();
                self.app.action = Some(match page {
                    Page::Compare => Action::CompareWith(file),
                    Page::Home => Action::Result(file),
                    _ => Action::Open(file),
                });
            }
            4 => {
                let topics = [Topic::Schedule, Topic::Settings, Topic::Recheck];
                let topic = *self.dice.pick(&topics);
                if !manual {
                    self.app.shell.book.toggle_page();
                }
                self.app.shell.book.read(topic.place().unwrap());
            }
            5 => self.app.action = Some(Action::Demo),
            _ if manual => self.app.shell.book.toggle_page(),
            6 if results => self.app.action = Some(Action::Recheck),
            7 if results => {
                let current = self.app.current.clone().unwrap();
                self.app.another_model(&current);
            }
            8 if results => {
                let tabs = [Tab::Result, Tab::Statistics, Tab::Answers, Tab::Details];
                self.app.reading.tab = *self.dice.pick(&tabs);
            }
            _ if results => {
                let Some(view) = self.app.view() else { return };
                let row = self.dice.pick(&view.rows);
                let answer = (row.id.clone(), row.attempt);
                self.app.read(Some(Filter::All), Some(answer));
                self.app.filter = (*self.dice.pick(&["", "replay"])).into();
            }
            6 if page == Page::New => {
                self.app.page = Page::Confirm { schedule: false };
                self.settle();
                self.app.editor.consent = true;
                self.app.editor.execute = true;
            }
            7 if page == Page::New && !self.app.editor.paired => {
                self.app.editor.step = *self.dice.pick(&[Step::Model, Step::Questions]);
            }
            _ if matches!(page, Page::New | Page::Schedule) => {
                self.app.editor.name = self.typed();
            }
            _ if page == Page::Library => self.write(),
            _ => {}
        }
    }

    fn write(&mut self) {
        let name = self.typed();
        let library = &mut self.app.library;
        let choices: &[&str] = match (&library.review, &mut library.draft) {
            (Some(_), _) => &["Back", "Edit"],
            (_, Some(draft)) if self.dice.roll(2) == 0 => {
                draft.content.name = name;
                return;
            }
            (_, Some(_)) => &["Back", "Discard draft"],
            _ => &[
                "New question set",
                "Edit an example",
                "BIG-Bench Extra Hard",
            ],
        };
        let choice = *self.dice.pick(choices);
        self.press(choice);
    }

    /// The review before a run, which is no stop when its form was open.
    fn reviewing(&self) -> bool {
        let review = matches!(self.app.page, Page::Confirm { .. });
        review && !self.app.editor.straight && !self.app.shell.book.is_page()
    }

    /// One step, and what must hold after it.
    fn step(&mut self, way: Way) {
        let before = self.shown();
        let offered = self.app.can_go(way);
        let review = |app: &App| matches!(app.page, Page::Confirm { .. });
        let reviewing = self.reviewing();
        let manual = self.app.shell.book.is_page();
        let draft = |app: &App| {
            let changed = app.library.draft.as_ref().filter(|draft| draft.changed());
            changed.map(|draft| (draft.number(), draft.content.name.clone()))
        };
        let written = draft(&self.app);
        let button = match way {
            Way::Back => PointerButton::Extra1,
            Way::Forward => PointerButton::Extra2,
        };
        for pressed in [true, false] {
            let press = Input::PointerButton {
                pos: Pos2::new(600., 400.),
                button,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            frame(&mut self.app, &self.ctx, vec![press]);
        }
        self.settle();
        let after = self.shown();
        self.log.push(format!("{way:?}: {after}"));
        // The manual can come back over it, and be closed again.
        let led = self.reviewing() && offered && !manual;
        assert!(!led, "led to a review");
        let app = &self.app;
        // Without a form the review is the stop, and it asks for everything again.
        let allowed = app.editor.consent || app.editor.execute;
        assert!(!allowed || !offered, "a permission came back");
        // Another section of a chapter of the manual is a step too.
        let sections = manual && app.shell.book.is_page();
        let moved = before != after || reviewing && way == Way::Back;
        assert!(offered == moved || sections, "{before}");
        assert!(app.job.is_none(), "a run started");
        assert!(review(app) || !allowed);
        assert!(written.is_none() || draft(app) == written, "{written:?}");
        assert_eq!(app.home.pinned_id(), self.pinned);
    }

    /// Some steps back and as many forward.
    fn there_and_back(&mut self) {
        let mut seen = vec![self.shown()];
        for _ in 0..=self.dice.roll(12) {
            if self.reviewing() {
                self.step(Way::Back);
            }
            if self.app.can_go(Way::Back) {
                self.step(Way::Back);
                seen.push(self.shown());
            }
        }
        seen.pop();
        while let Some(screen) = seen.pop() {
            self.step(Way::Forward);
            assert_eq!(self.shown(), screen);
        }
    }

    fn go(&mut self) {
        for _ in 0..60 {
            match self.dice.roll(10) {
                0 | 1 => self.step(Way::Back),
                2 => self.step(Way::Forward),
                3 => self.there_and_back(),
                _ => {
                    self.act();
                    self.settle();
                    self.log.push(self.shown());
                }
            }
        }
    }
}

/// What a walk has done, for the one that fails.
impl Drop for Walk {
    fn drop(&mut self) {
        if std::thread::panicking() {
            let from = self.log.len().saturating_sub(12);
            eprintln!("{}", self.log[from..].join("\n"));
        }
    }
}

#[test]
fn any_way_through_the_window_leads_back_and_loses_nothing() {
    // MODELSHOT_WALKS=500 walks longer.
    let walks = std::env::var("MODELSHOT_WALKS").map_or(6, |n| n.parse().unwrap());
    for number in 1..=walks {
        eprintln!("walk {number}");
        let w = Workspace::new(&format!("walk-{number}"));
        Walk::new(number, &w).go();
    }
}
