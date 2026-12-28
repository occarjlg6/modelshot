//! Adding a model in three steps: which one it is, what to ask it, and the
//! check. What has a good default waits under "More options". The last step is
//! the review that every run passes through, also one that asks the questions of
//! an earlier check again.
use super::*;
use crate::editor::Own;
use crate::guide::{self, Anchor};
use crate::icons::{self, Icon};
use crate::shell::{Edges, acting_page, page_bar, page_bar_back};
use crate::writer::lacking;
use eframe::egui::{self, Align2, Id, Role, Sense, Ui, WidgetInfo, pos2, vec2};
use modelshot_core::bench::Pack;
use modelshot_engine::{
    draft::{Draft, Gap, Grading, Part, Place, Problem},
    library::{Saved, same as kept_already, taken},
    rows::{self, Row},
    view::TESTABLE,
};
use std::{
    cell::{Cell, RefCell},
    sync::atomic::AtomicUsize,
};

/// The most questions of an own benchmark.
const MOST: usize = 50;
/// How many empty lines the table begins with.
const BLANK: usize = 3;

/// The step of the form that is on the screen. The third one is the review.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Hash)]
pub(super) enum Step {
    #[default]
    Model,
    Questions,
}

/// A question typed into the form, with its right answer.
#[derive(Clone, Default)]
struct Line {
    /// Tells it from the others while they come and go.
    key: usize,
    /// The question of the benchmark that it was taken from.
    from: Option<usize>,
    ask: String,
    answer: String,
}

impl Line {
    fn blank(&self) -> bool {
        self.ask.trim().is_empty() && self.answer.trim().is_empty()
    }

    fn whole(&self) -> bool {
        !self.ask.trim().is_empty() && !self.answer.trim().is_empty()
    }
}

/// The questions that somebody types into the form. They become a benchmark
/// when the check is made, and are saved with it.
pub(super) struct Sheet {
    /// Tells its fields from those of an earlier sheet.
    token: usize,
    lines: Vec<Line>,
    next: usize,
    /// Empty for the usual one.
    pub name: String,
    /// The benchmark that they were taken from, to change it.
    origin: Option<Box<Pack>>,
    /// Somebody wanted to go on, so what is missing is shown from now on.
    tried: bool,
}

impl Default for Sheet {
    fn default() -> Self {
        static SHEETS: AtomicUsize = AtomicUsize::new(1);
        let mut sheet = Self {
            token: SHEETS.fetch_add(1, Ordering::Relaxed),
            lines: Vec::new(),
            next: 1,
            name: String::new(),
            origin: None,
            tried: false,
        };
        sheet.fill_up();
        sheet
    }
}

impl Sheet {
    /// The questions of a benchmark to change some of them, if a table with two
    /// columns can hold all that there is to say about each one.
    pub fn of(pack: &Pack) -> Option<Self> {
        let draft = Draft::edit(pack.clone());
        let content = &draft.content;
        let plain = |grading| grading != Grading::Written;
        if content.rotating || !content.questions.iter().all(|q| plain(q.grading)) {
            return None;
        }
        let mut sheet = Self {
            lines: Vec::new(),
            name: content.name.clone(),
            origin: Some(Box::new(pack.clone())),
            ..Default::default()
        };
        for (i, question) in content.questions.iter().enumerate() {
            let version = question.versions.first()?;
            let line = sheet.add();
            line.from = Some(i);
            line.ask.clone_from(&version.prompt);
            line.answer.clone_from(&version.reference);
        }
        Some(sheet)
    }

    fn add(&mut self) -> &mut Line {
        let key = self.next;
        self.next += 1;
        let at = self.lines.len();
        self.lines.push(Line {
            key,
            ..Default::default()
        });
        &mut self.lines[at]
    }

    fn fill_up(&mut self) {
        while self.lines.len() < BLANK {
            self.add();
        }
    }

    /// The questions with a right answer.
    fn count(&self) -> usize {
        self.lines.iter().filter(|line| line.whole()).count()
    }

    /// Whether these are the questions that they were taken from, unchanged.
    fn unchanged(&self) -> bool {
        let Some(before) = self.origin.as_deref().and_then(Self::of) else {
            return false;
        };
        let read = |sheet: &Self| -> Vec<(Option<usize>, String, String)> {
            let lines = sheet.lines.iter().filter(|line| !line.blank());
            let read = |l: &Line| (l.from, l.ask.clone(), l.answer.clone());
            lines.map(read).collect()
        };
        read(self) == read(&before) && self.name == before.name
    }

    /// Whether something was typed that is nowhere else yet.
    pub fn unsaved(&self) -> bool {
        !self.lines.iter().all(Line::blank) && !self.unchanged()
    }

    /// What was typed as a draft of the editor, and the line of each question.
    pub fn draft(&self, saved: &[Saved]) -> (Draft, Vec<usize>) {
        let lines: Vec<&Line> = self.lines.iter().filter(|line| !line.blank()).collect();
        let names = taken(saved);
        let mut draft = match &self.origin {
            Some(pack) => Draft::edit((**pack).clone()).beside(names.clone()),
            None => Draft::new(Grading::Final).beside(names.clone()),
        };
        if self.origin.is_none() {
            let row = |line: &&Line| Row {
                question: line.ask.clone(),
                answer: line.answer.clone(),
                why: String::new(),
            };
            draft.filled(lines.iter().map(row).collect(), true);
        } else {
            let known = std::mem::take(&mut draft.content.questions);
            let mut known: Vec<_> = known.into_iter().map(Some).collect();
            for line in &lines {
                let from = line.from.and_then(|i| known.get_mut(i)?.take());
                match from {
                    Some(question) => draft.content.questions.push(question),
                    None => _ = draft.add(Grading::Final),
                }
                let question = draft.content.questions.last_mut();
                if let Some(version) = question.and_then(|q| q.versions.first_mut()) {
                    version.prompt.clone_from(&line.ask);
                    version.reference.clone_from(&line.answer);
                }
            }
        }
        let name = match self.name.trim() {
            "" => usual_name(&names),
            name => name.to_owned(),
        };
        let other = !draft.content.name.eq_ignore_ascii_case(&name);
        draft.content.name = name;
        if other {
            // Another name begins to count anew.
            let free = |version: &usize| {
                let version = version.to_string();
                let name = draft.content.name.trim();
                let known = |(n, _): &(String, String)| n.eq_ignore_ascii_case(name);
                !names.iter().any(|one| known(one) && one.1 == version)
            };
            let version = (1..=names.len() + 1).find(free).unwrap_or(1);
            draft.content.version = version.to_string();
        }
        (draft, lines.iter().map(|line| line.key).collect())
    }

    /// The benchmark that these questions make, or what is missing.
    fn pack(&self, saved: &[Saved]) -> std::result::Result<Pack, Missing> {
        if let Some(origin) = self.origin.as_deref().filter(|_| self.unchanged()) {
            return Ok(origin.clone());
        }
        let (draft, keys) = self.draft(saved);
        let count = keys.len();
        if count > MOST {
            return Err(Missing::table(&Problem::TooMany));
        }
        if count == 0 {
            return Err(Missing::table(&Problem::NoQuestions));
        }
        let of = |key: usize| draft.content.questions.iter().position(|q| q.key == key);
        draft.pack().map_err(|gaps| {
            let mut missing = Missing::default();
            for Gap { place, problem, .. } in gaps {
                match place {
                    Place::Question(key, _, part) => {
                        if let Some(line) = of(key).and_then(|at| keys.get(at)) {
                            missing.lines.push((*line, part, lacking(&problem)));
                        }
                    }
                    _ => missing.rest.push(lacking(&problem)),
                }
            }
            missing
        })
    }

    /// Put copied lines in place of the empty ones from `at` on.
    fn paste(&mut self, at: usize, found: Vec<Row>) {
        let mut at = at.min(self.lines.len());
        for row in found {
            if self.lines.get(at).is_none_or(|line| !line.blank()) {
                let key = self.next;
                self.next += 1;
                let line = Line {
                    key,
                    ..Default::default()
                };
                self.lines.insert(at, line);
            }
            let line = &mut self.lines[at];
            line.ask = row.question;
            line.answer = row.answer;
            at += 1;
        }
    }

    #[cfg(test)]
    pub fn type_for_a_test(&mut self, lines: &[(&str, &str)]) {
        self.lines.retain(|line| !line.blank());
        for (ask, answer) in lines {
            let line = self.add();
            line.ask = (*ask).into();
            line.answer = (*answer).into();
        }
    }

    /// Whether these can be asked.
    pub fn whole(&self, saved: &[Saved]) -> bool {
        self.pack(saved).is_ok()
    }

    fn field(&self, key: usize, name: &str) -> Id {
        Id::unique(("own question", self.token, key, name))
    }
}

/// What keeps the lines of a table from being a benchmark.
#[derive(Default)]
struct Missing {
    /// By the key of the line.
    lines: Vec<(usize, Part, String)>,
    rest: Vec<String>,
}

impl Missing {
    fn table(problem: &Problem) -> Self {
        Self {
            lines: Vec::new(),
            rest: vec![lacking(problem)],
        }
    }
}

/// A name for questions that nobody named, and that no other set has.
fn usual_name(names: &[(String, String)]) -> String {
    let usual = t!("My questions");
    let free = |name: &String| !names.iter().any(|(n, _)| n.eq_ignore_ascii_case(name));
    let first = std::iter::once(usual.to_owned());
    let more = (2..names.len() + 3).map(|n| format!("{usual} {n}"));
    first.chain(more).find(free).unwrap_or(usual.to_owned())
}

/// The identifier of "More options" on a step.
pub(super) fn more_id(step: Step) -> Id {
    disclosure_id((same!("more options"), step))
}

/// The same on the review.
pub(super) fn review_more_id() -> Id {
    disclosure_id(same!("more options of the review"))
}

/// The button that leads to the next step. A double click on the one before it
/// goes only one step.
fn go_on(ui: &mut Ui, enabled: bool) -> bool {
    ui.add_enabled_ui(enabled, |ui| {
        let button = Push::new(Look::Primary, t!("Continue"))
            .height(36.)
            .show(ui)
            .about(ui, Topic::NewSnapshot);
        button.clicked() && !hasty(ui)
    })
    .inner
}

impl App {
    /// The form of a new check. The own one also while that of a repeated check
    /// is on the screen.
    pub(super) fn own_form(&self) -> &Editor {
        self.draft.as_ref().unwrap_or(&self.editor)
    }

    /// The three steps by name. Each one that can be reached is a way there.
    fn step_strip(&mut self, ui: &mut Ui) {
        let here = match self.page {
            Page::Confirm { .. } => 2,
            _ if self.editor.step == Step::Questions => 1,
            _ => 0,
        };
        let ready = self.model_gap().is_none();
        let names = [t!("Model"), t!("Questions"), t!("Check" as step)];
        let mut go = None;
        // Drawn from the right, where the strip stands.
        for (i, name) in names.into_iter().enumerate().rev() {
            let reached = i <= here || i == 1 && ready;
            let clicked = ui.add_enabled_ui(reached, |ui| {
                step_name(ui, i + 1, name, i == here, i < here).about(ui, Topic::NewSnapshot)
            });
            if clicked.inner.clicked() && i != here {
                go = Some(i);
            }
            if i > 0 {
                let (rect, _) = ui.allocate_exact_size(vec2(10., 18.), Sense::hover());
                let c = colors(ui);
                icons::paint_at(ui.painter(), rect.center(), 11., Icon::Forward, c.muted);
            }
        }
        if let Some(step) = go {
            self.status = None;
            self.page = Page::New;
            self.editor.step = match step {
                0 => Step::Model,
                _ => Step::Questions,
            };
        }
    }

    /// The strip above every step, with a way back from the later ones.
    fn steps_bar(&mut self, ui: &mut Ui) {
        let edges = Edges::column(ui, FORM_WIDTH);
        let (page, step) = (self.page, self.editor.step);
        let name = (t!("Add a model"), Topic::NewSnapshot);
        if page == Page::New && step == Step::Model {
            page_bar(
                ui,
                edges,
                |ui| titled(ui, name.0, name.1),
                |ui| self.step_strip(ui),
            );
            return;
        }
        let bar = |ui: &mut Ui| page_bar_back(ui, edges, name, |ui| self.step_strip(ui));
        // The Back of each step is a control of its own, so a double click
        // goes back only once.
        if ui.push_id((page, step), bar).inner {
            self.status = None;
            match page {
                Page::New => self.editor.step = Step::Model,
                _ => self.page = Page::New,
            }
        }
    }

    pub(super) fn steps_page(&mut self, ui: &mut Ui) {
        self.steps_bar(ui);
        // Another step begins at its top.
        let salt = (same!("add a model"), self.editor.step, self.shell.forms);
        let form = |ui: &mut Ui, contents: &mut dyn FnMut(&mut Ui)| {
            ui.add_space(space::XS);
            guide::around(ui, Anchor::Form, contents);
        };
        match self.editor.step {
            Step::Model => acting_page(
                self,
                ui,
                salt,
                |app, ui| form(ui, &mut |ui| app.model_step(ui)),
                Self::leave_model,
            ),
            Step::Questions => {
                let missing = RefCell::new(Missing::default());
                acting_page(
                    self,
                    ui,
                    salt,
                    |app, ui| form(ui, &mut |ui| *missing.borrow_mut() = app.questions_step(ui)),
                    |app, ui| app.leave_questions(ui, &missing.borrow()),
                );
            }
        }
    }

    /// Why the model cannot be asked yet, in words.
    fn model_gap(&self) -> Option<String> {
        let editor = &self.editor;
        let manual = editor.provider == Provider::Manual;
        let gap = if !editor.chosen {
            t!("Choose where your model runs.")
        } else if keys::is_key(&editor.name) {
            t!("Type the name of a model instead of an API key to continue.")
        } else if editor.name.trim().is_empty() {
            match manual {
                true => t!("Enter a model name to import answers."),
                false => t!("Enter a model identifier to continue."),
            }
        } else {
            return editor.refusal();
        };
        Some(gap.into())
    }

    /// Which model it is, and the key that it needs.
    fn model_step(&mut self, ui: &mut Ui) {
        headed_large(ui, t!("Which model do you use?"), Topic::Provider);
        ui.add_space(space::XS);
        self.saved_models(ui);
        let provider = self.editor.provider;
        let mut chosen = self.editor.provider_ui(ui, &self.connections, false);
        if self.editor.chosen {
            self.model_ui(ui, chosen);
            self.prompt_left_behind(ui);
        }
        ui.add_space(space::XS);
        disclosure(
            ui,
            (same!("more options"), Step::Model),
            (t!("More options"), Topic::Advanced),
            |ui| {
                chosen |= self.editor.offline_ui(ui, &self.connections);
                ui.spacing_mut().item_spacing.x = space::M;
                if self.editor.chosen {
                    self.editor.address_ui(ui);
                    self.profile_ui(ui, false, None);
                    self.editor.request_ui(ui);
                    self.keep_model(ui);
                    self.save_defaults_ui(ui);
                }
            },
        );
        if provider != self.editor.provider {
            self.status = None;
            self.connections.leave();
        }
    }

    /// The button that leads to the questions, or what the model still needs.
    fn leave_model(&mut self, ui: &mut Ui) {
        let gap = self.model_gap();
        if go_on(ui, gap.is_none()) {
            self.status = None;
            self.connections.leave();
            self.editor.step = Step::Questions;
        }
        if let Some(gap) = gap {
            // A field that was left empty is no mistake yet.
            match self.editor.chosen && !self.editor.name.trim().is_empty() {
                true => problem(ui, &gap),
                false => _ = small(ui, gap),
            }
        }
    }

    /// What the next new form begins with.
    fn save_defaults_ui(&mut self, ui: &mut Ui) {
        if self.preferences_issue || self.editor.settings.pack.is_some() {
            return;
        }
        ui.add_space(space::XS);
        let kept = t!(
            "Keeps the model, server address, question set, extra tasks, attempts and token cap."
        );
        let part = ui.vertical(|ui| {
            let mut beside = false;
            ui.horizontal(|ui| {
                if secondary(ui, t!("Save defaults")).clicked() {
                    self.action = Some(Action::SaveDefaults);
                }
                help::sign(ui, Topic::SaveDefaults);
                // In its own column, so a second line stays beside the button.
                // A long name leaves no room for one.
                beside = ui.available_width() > 240.;
                if beside {
                    ui.vertical(|ui| {
                        ui.add_space(6.);
                        hint(ui, kept);
                    });
                }
            });
            if !beside {
                hint(ui, kept);
            }
        });
        part.response.about(ui, Topic::SaveDefaults);
    }

    /// What it is asked. Returns what the questions lack once somebody wanted
    /// to go on.
    fn questions_step(&mut self, ui: &mut Ui) -> Missing {
        self.saved_benchmarks();
        headed_large(ui, t!("What do you want to ask it?"), Topic::OwnQuestions);
        let mut pick = None;
        let mut missing = Missing::default();
        if self.editor.table {
            hint(
                ui,
                t!(
                    "Write each question with its right answer, or paste two columns of your spreadsheet."
                ),
            );
            ui.add_space(space::XS);
            if self.editor.sheet.tried {
                let found = self.editor.sheet.pack(self.library.saved());
                missing = found.err().unwrap_or_default();
            }
            let table = |ui: &mut Ui| self.table(ui, &missing);
            pick = help::about(ui, Topic::OwnQuestions, table);
        } else {
            self.chosen_questions(ui, &mut pick);
        }
        ui.add_space(space::XS);
        disclosure(
            ui,
            (same!("more options"), Step::Questions),
            (t!("More options"), Topic::Advanced),
            |ui| {
                let sized = |ui: &mut Ui| self.editor.benchmark_ui(ui);
                help::about(ui, Topic::BenchmarkSize, sized);
                let fixed = self.editor.table;
                let pack = self.editor.settings.pack.as_ref();
                let fixed = fixed || pack.is_some_and(Pack::fixed);
                self.editor.plan_ui(ui, fixed);
                if self.editor.table {
                    let usual = usual_name(&taken(self.library.saved()));
                    let name = &mut self.editor.sheet.name;
                    ui.horizontal_wrapped(|ui| {
                        let label = (t!("Name of these questions"), Topic::OwnQuestions);
                        cell(ui, 300., label, |ui| {
                            editor::setting(ui, name, &usual, true);
                        });
                    });
                }
            },
        );
        match pick {
            Some(Own::Saved(path)) => {
                if let Err(e) = self.editor.select_pack(path) {
                    self.fail(&*e);
                }
            }
            Some(Own::Write) => self.write_benchmark(),
            Some(Own::File) => self.action = Some(Action::Dialog(Picker::SelectPack)),
            None => {}
        }
        missing
    }

    /// The button that leads to the check, or what the questions still need.
    fn leave_questions(&mut self, ui: &mut Ui, missing: &Missing) {
        for problem in &missing.rest {
            widgets::problem(ui, problem);
        }
        let empty = self.editor.table && self.editor.sheet.lines.iter().all(Line::blank);
        let seeded = self.editor.seeded();
        if go_on(ui, !empty && seeded) {
            self.go_to_check();
        }
        if !seeded {
            problem(ui, t!("Correct the seed to continue."));
        } else if empty {
            small(ui, t!("Write at least one question with its right answer."));
        }
    }

    /// Make the benchmark of what was typed and go to the last step.
    pub(super) fn go_to_check(&mut self) {
        self.status = None;
        if self.editor.table {
            let pack = match self.editor.sheet.pack(self.library.saved()) {
                Ok(pack) => pack,
                Err(_) => {
                    self.editor.sheet.tried = true;
                    return;
                }
            };
            if let Err(e) = self.guard_pack(&pack) {
                self.fail(&*e);
                return;
            }
            self.editor.use_pack(pack);
            self.editor.table = true;
        }
        if let Err(e) = self.editor.preview(None) {
            self.fail(&*e);
            return;
        }
        self.page = Page::Confirm { schedule: false };
    }

    /// Save the questions that were typed for the check that is made now, so
    /// that they can be used again.
    pub(super) fn keep_questions(&mut self) -> Result<()> {
        let Some(pack) = self.editor.settings.pack.clone() else {
            return Ok(());
        };
        if !self.editor.table || self.editor.paired {
            return Ok(());
        }
        if kept_already(self.saved_benchmarks(), &pack).is_none() {
            self.keep_pack(&pack)?;
            self.interface.benchmark_written = true;
            let saved = t!(
                "Your questions are saved in Question sets as “{name}”.",
                name = pack.name
            );
            self.status = Some((saved, false));
        }
        // From now on they are a set like any other.
        self.editor.table = false;
        self.editor.sheet = Sheet::default();
        Ok(())
    }

    /// The lines with the questions, and other ways to choose some.
    fn table(&mut self, ui: &mut Ui, missing: &Missing) -> Option<Own> {
        self.paste_lines(ui);
        let sheet = &mut self.editor.sheet;
        let c = colors(ui);
        let width = ui.available_width();
        const NUMBER: f32 = 22.;
        const GAP: f32 = 8.;
        const REMOVE: f32 = 26.;
        let room = width - NUMBER - REMOVE - 3. * GAP;
        let ask = (room * 0.64).floor();
        let answer = room - ask;
        ui.spacing_mut().item_spacing = vec2(GAP, 6.);
        let names = ui.horizontal(|ui| {
            ui.allocate_exact_size(vec2(NUMBER, 16.), Sense::hover());
            let name = |ui: &mut Ui, text: &str, width: f32| {
                let at = ui.allocate_ui(vec2(width, 16.), |ui| {
                    ui.set_width(width);
                    let text = words(text, Weight::Medium, size::SMALL, c.secondary);
                    ui.label(text).id
                });
                at.inner
            };
            let ask = name(ui, t!("Question"), ask);
            (ask, name(ui, t!("Right answer"), answer))
        });
        let (ask_name, answer_name) = names.inner;
        let mut remove = None;
        let mut after = None;
        let last = sheet.lines.len() - 1;
        let (token, count) = (sheet.token, sheet.lines.len());
        let field = |key: usize, name: &str| Id::unique(("own question", token, key, name));
        for (i, line) in sheet.lines.iter_mut().enumerate() {
            let (ask_id, answer_id) = (field(line.key, "ask"), field(line.key, "answer"));
            let wrong = missing.lines.iter().filter(|(key, ..)| *key == line.key);
            let lacks = |part: Part| wrong.clone().any(|(_, at, _)| *at == part);
            ui.horizontal_top(|ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(NUMBER, CONTROL), Sense::hover());
                let number = (i + 1).to_string();
                let at = rect.left_center();
                let painter = ui.painter();
                painter.text(
                    at,
                    Align2::LEFT_CENTER,
                    number,
                    medium(size::SMALL),
                    c.muted,
                );
                let (example, right) = match i {
                    0 => (t!("How much VAT is in 121 euros at 21%?"), "21"),
                    _ => ("", ""),
                };
                ui.allocate_ui(vec2(ask, CONTROL), |ui| {
                    checked(ui, !lacks(Part::Ask), |ui| {
                        let text = text_area(&mut line.ask, 1).id(ask_id).hint_text(example);
                        ui.add(text).labelled_by(ask_name);
                    });
                });
                // Enter goes on with the next question, as in a spreadsheet.
                if enter_in(ui, answer_id) {
                    after = Some(i + 1);
                }
                ui.allocate_ui(vec2(answer, CONTROL), |ui| {
                    checked(ui, !lacks(Part::Answer), |ui| {
                        let text = input(&mut line.answer).id(answer_id).hint_text(right);
                        let text = ui.add(text.desired_width(f32::INFINITY));
                        let text = text.labelled_by(answer_name);
                        tell_whole(ui, &text, &line.answer, 18.);
                    });
                });
                if count > 1 {
                    let name = t!("Remove question {number}", number = i + 1);
                    let size = vec2(REMOVE, CONTROL);
                    let push = |ui: &mut Ui| small_icon(ui, Icon::Close, &name, size);
                    if ui.push_id(ask_id, push).inner.clicked() {
                        remove = Some(i);
                    }
                }
            });
            for (_, _, text) in wrong {
                ui.horizontal(|ui| {
                    ui.add_space(NUMBER + GAP);
                    problem(ui, text);
                });
            }
        }
        if let Some(i) = remove {
            sheet.lines.remove(i);
        }
        let mut pick = None;
        let mut ready_made = None;
        ui.horizontal_wrapped(|ui| {
            ui.add_space(NUMBER + GAP);
            if quiet(ui, t!("Add another")).clicked() {
                after = Some(last + 1);
            }
            let example = modelshot_engine::example::pack();
            let count = example.as_ref().map_or(0, |pack| pack.families.len());
            if count > 0 {
                let name = plural!(count, "Use 1 example question", "Use {n} example questions");
                if quiet(ui, &name).clicked() {
                    ready_made = example.ok();
                }
            }
            pick = own_sets(ui, self.library.saved());
        });
        let sheet = &mut self.editor.sheet;
        if let Some(i) = after {
            if i >= sheet.lines.len() {
                sheet.add();
            }
            let key = sheet.lines[i.min(sheet.lines.len() - 1)].key;
            let field = sheet.field(key, "ask");
            ui.memory_mut(|m| m.request_focus(field));
        }
        let ready = sheet.count();
        if ready > 0 {
            let count = plural!(ready, "1 question.", "{n} questions.");
            let note = if ready < TESTABLE {
                t!(
                    "{count} With fewer than {least}, any change can be chance.",
                    count,
                    least = TESTABLE
                )
            } else if ready < MOST {
                t!(
                    "{count} With few questions only large drops are noticed.",
                    count
                )
            } else {
                count
            };
            // The buttons above it already stand apart by their own padding.
            ui.add_space(-6.);
            ui.horizontal(|ui| {
                ui.add_space(NUMBER + GAP);
                small(ui, note);
            });
        }
        if let Some(pack) = ready_made {
            self.editor.use_pack(pack);
        }
        pick
    }

    /// Lines copied from a spreadsheet, whose cells a tab separates, go into
    /// lines of their own. Any other text stays in its field.
    fn paste_lines(&mut self, ui: &mut Ui) {
        let sheet = &mut self.editor.sheet;
        let Some(focused) = ui.memory(|m| m.focused()) else {
            return;
        };
        let here = |line: &Line| {
            [
                sheet.field(line.key, "ask"),
                sheet.field(line.key, "answer"),
            ]
            .contains(&focused)
        };
        let Some(at) = sheet.lines.iter().position(here) else {
            return;
        };
        let mut pasted = None;
        ui.input_mut(|i| {
            i.events.retain(|event| match event {
                egui::Event::Paste(text) if text.contains('\t') => {
                    pasted = Some(text.clone());
                    false
                }
                _ => true,
            });
        });
        let Some(text) = pasted else { return };
        let rows::Rows {
            mut found,
            incomplete,
            ..
        } = rows::read(&text);
        let full = MOST.saturating_sub(sheet.lines.iter().filter(|l| !l.blank()).count());
        let extra = found.len().saturating_sub(full);
        found.truncate(full);
        sheet.paste(at, found);
        let mut news = Vec::new();
        if incomplete > 0 {
            news.push(plural!(
                incomplete,
                "1 line had no question or no answer and was left out.",
                "{n} lines had no question or no answer and were left out."
            ));
        }
        if extra > 0 {
            news.push(plural!(
                extra,
                "There is room for {most} questions, so 1 was left out.",
                "There is room for {most} questions, so {n} were left out.",
                most = MOST
            ));
        }
        self.status = (!news.is_empty()).then(|| (news.join(" "), false));
    }

    /// The set that was chosen, in place of the table.
    fn chosen_questions(&mut self, ui: &mut Ui, pick: &mut Option<Own>) {
        let mut change = false;
        let mut write = false;
        let pack = self.editor.settings.pack.as_ref();
        let (name, detail) = match pack {
            Some(pack) => (
                pack.name.clone(),
                plural!(pack.families.len(), "1 question", "{n} questions"),
            ),
            None => {
                let settings = &self.editor.settings;
                let extras = [settings.code, settings.writing, settings.repository];
                let extras = extras.into_iter().filter(|on| *on).count() * 2;
                let (name, count) = editor::preset_label(settings.preset, extras);
                (t!("Built-in questions, {size}", size = name), count)
            }
        };
        let hinted = match pack {
            Some(pack) if pack.fixed() => {
                t!("Every check asks the same questions, so the answers can be compared.")
            }
            _ => t!("Half of them are the same in every check. The others are new each time."),
        };
        help::about(ui, Topic::OwnQuestions, |ui| {
            card(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.;
                let ink = colors(ui).ink;
                ui.label(words(&name, Weight::Semibold, size::HEADING, ink));
                small(ui, detail);
                hint(ui, hinted);
                ui.add_space(2.);
                ui.horizontal_wrapped(|ui| {
                    if pack.is_some() {
                        change = secondary(ui, t!("Change the questions")).clicked();
                    }
                    write = secondary(ui, t!("Write my own")).clicked();
                    *pick = own_sets(ui, self.library.saved());
                });
            });
        });
        if let Ok(plan) = self.editor.preview(None) {
            capture::prompts(ui, plan, false);
        }
        if write {
            self.editor.table = true;
        } else if change && let Some(pack) = self.editor.settings.pack.clone() {
            self.change_set(&pack);
        }
    }

    /// Show the questions that were chosen in another place in the form of a new
    /// check. Whoever has not said which model yet does that first.
    pub(super) fn ask_these(&mut self) {
        self.page = Page::New;
        self.editor.step = match self.model_gap() {
            Some(_) => Step::Model,
            None => Step::Questions,
        };
    }

    /// Bring the questions of a set into the table, or into the editor when
    /// the table is too simple for them.
    fn change_set(&mut self, pack: &Pack) {
        if self.editor.sheet.unsaved() {
            self.editor.table = true;
            self.status = Some((
                t!("These questions are not saved yet. Check them or remove them first.").into(),
                false,
            ));
            return;
        }
        match Sheet::of(pack) {
            Some(sheet) => {
                self.editor.sheet = sheet;
                self.editor.table = true;
            }
            None => self.edit_pack(pack.clone()),
        }
    }

    /// The form of a new check, filled in with the model of this one, at the
    /// step with its questions.
    pub(super) fn change_questions(&mut self, current: &Arc<Opened>) {
        let Some(record) = current.study() else {
            return;
        };
        self.navigate(Page::New);
        let run = record.run();
        self.editor.like(&run.model);
        self.editor.repeats = run.plan.repeats;
        self.editor.step = Step::Questions;
        match &run.plan.settings.pack {
            Some(pack) => {
                self.editor.use_pack(pack.clone());
                self.change_set(pack);
            }
            None => {
                self.editor.settings = run.plan.settings.clone();
                self.editor.table = false;
            }
        }
    }

    /// The form that asks these questions of another model. The result compares
    /// both.
    pub(super) fn another_model(&mut self, current: &Arc<Opened>) {
        self.status = None;
        match self.recheck(current.clone()) {
            Ok(()) => {
                self.editor.other = true;
                self.editor.straight = false;
            }
            Err(e) => self.fail(&*e),
        }
    }

    /// Whether the form of a repeated check has everything that its review
    /// needs, so nobody has to look at it first.
    pub(super) fn complete(&mut self) -> bool {
        let baseline = self.baseline.clone();
        let base = baseline.as_deref().and_then(Opened::study);
        self.editor.provider != Provider::Manual
            && self.model_gap().is_none()
            && !self.mixed(base)
            && self.editor.preview(base).is_ok()
    }

    /// The last step: how much is asked, where it goes, and the button that
    /// starts it. Nothing was sent before.
    pub(super) fn check_page(&mut self, ui: &mut Ui) {
        let baseline = self.baseline.clone();
        let paired = self.editor.paired;
        let base = baseline.as_deref().and_then(Opened::study);
        if paired {
            let mut form = false;
            let edges = Edges::column(ui, FORM_WIDTH);
            let name = match self.editor.other {
                true => t!("Try another model"),
                false => t!("Check again"),
            };
            let name = (name, Topic::Recheck);
            let back = page_bar_back(ui, edges, name, |ui| {
                form = self.editor.straight
                    && quiet(ui, t!("Change model or settings"))
                        .about(ui, Topic::Recheck)
                        .clicked();
            });
            if form || back && !self.editor.straight {
                self.status = None;
                self.editor.straight = false;
                self.page = Page::New;
                return;
            }
            if back {
                self.go(ui.ctx(), visits::Way::Back);
                return;
            }
        } else {
            self.steps_bar(ui);
        }
        if self.page != (Page::Confirm { schedule: false }) {
            return;
        }
        let ready = Cell::new(false);
        acting_page(
            self,
            ui,
            ("check", self.shell.reviews),
            |app, ui| {
                ui.add_space(space::XS);
                // A notice comes and goes with what is typed. A place of their
                // own lets the fields keep the keyboard.
                fixed(ui, Id::unique("check step"), |ui| {
                    ready.set(app.check_step(ui, base));
                });
            },
            |app, ui| {
                if ready.get() {
                    app.start_step(ui);
                }
            },
        );
    }

    /// What is asked, where it goes and what it can cost. Tells whether it can
    /// be asked like this.
    fn check_step(&mut self, ui: &mut Ui, base: Option<&Record>) -> bool {
        let provider = self.editor.provider;
        let (manual, paired) = (provider == Provider::Manual, self.editor.paired);
        let model = editor::chosen_name(provider, self.editor.name.trim()).to_owned();
        let asked = self
            .editor
            .preview(base)
            .map(|plan| (plan.tasks.len(), plan.repeats));
        let (count, repeats) = asked.unwrap_or((0, 1));
        let before = self.baseline.as_ref().map(|base| &base.entry);
        let title = match before {
            Some(before) if paired && model_name(before) == model => plural!(
                count,
                "Ask {model} the same question again",
                "Ask {model} the same {n} questions again",
                model
            ),
            // The questions were asked before, but to another model.
            Some(_) if paired => plural!(
                count,
                "Ask {model} the same question",
                "Ask {model} the same {n} questions",
                model
            ),
            _ => plural!(
                count,
                "Ask {model} 1 question",
                "Ask {model} {n} questions",
                model
            ),
        };
        headed_large(ui, &title, Topic::Review);
        if repeats > 1 {
            small(
                ui,
                plural!(
                    count * usize::from(repeats),
                    "{attempts} attempts per question, 1 answer in total.",
                    "{attempts} attempts per question, {n} answers in total.",
                    attempts = repeats
                ),
            );
        }
        ui.add_space(space::XS);
        let shown = self.reviewed(false, base).map(|(model, plan)| {
            let code = plan.settings.code;
            (model, code)
        });
        capture::destination(ui, provider);
        ui.add_space(space::S);
        // An invalid plan offers no way to authorize it.
        let code = match shown {
            Ok((_, code)) => code || manual,
            Err(e) => {
                self.editor.clear_permissions();
                callout(ui, Tone::Bad, &sentence(&e.to_string()));
                self.review_options(ui, base, true);
                return false;
            }
        };
        if self.mixed(base) {
            // A single run can still be made and read.
            callout(
                ui,
                Tone::Warn,
                t!("A simulation cannot be compared with a real check."),
            );
        }
        if provider.remote() {
            // What it can cost stands above the button that starts it.
            self.review_numbers(ui, base);
            self.key_ui(ui, false);
        } else if provider.local() {
            let note = say(modelshot_engine::billing_note(provider));
            callout(ui, Tone::Neutral, &note);
        }
        if code {
            capture::sandbox(ui, manual, &mut self.editor.execute);
        }
        ui.add_space(space::XS);
        self.review_options(ui, base, false);
        true
    }

    /// The permission and the button that starts it, which stay in view
    /// together.
    fn start_step(&mut self, ui: &mut Ui) {
        let provider = self.editor.provider;
        self.editor.authorize(ui, false);
        if provider == Provider::Manual {
            self.answer_sheet(ui);
        } else {
            let keyed = self.connections.ready(provider);
            let missing = self.editor.missing(keyed);
            ui.add_enabled_ui(missing.is_none(), |ui| {
                let start = Push::new(Look::Primary, t!("Check now"))
                    .height(38.)
                    .show(ui)
                    .about(
                        ui,
                        match provider.remote() {
                            true => Topic::Authorize,
                            false => Topic::Review,
                        },
                    );
                // This button can appear right under the one that opened the
                // page. A double click there must not send anything.
                if start.clicked() && !hasty(ui) {
                    self.action = Some(Action::Capture);
                }
            });
            if let Some(missing) = missing {
                small(ui, missing);
            }
        }
    }

    /// The limits and what exactly is sent. A limit that is set is in view, and
    /// so are the limits of a plan that they made impossible.
    fn review_options(&mut self, ui: &mut Ui, base: Option<&Record>, broken: bool) {
        let provider = self.editor.provider;
        let sends = provider.remote() || provider.local();
        // Decided once for each visit, so a field stays where it is while
        // somebody types a limit into it.
        let seen = Id::unique(("limits in view", self.shell.reviews));
        let limited = broken || self.editor.limited();
        let open = ui.data_mut(|d| *d.get_temp_mut_or_insert_with(seen, || limited));
        let open = sends && open;
        let limits = |app: &mut Self, ui: &mut Ui| {
            help::named(
                ui,
                (t!("Limits"), Topic::MaxRequests).into(),
                20.,
                |ui, t| {
                    heading(ui, t);
                },
            );
            fixed(ui, Id::unique("limits"), |ui| app.editor.limits(ui));
            hint(
                ui,
                match provider.remote() {
                    true => t!("Retries count toward the request limit. Charges can vary."),
                    false => t!("Retries count toward the request limit."),
                },
            );
        };
        if open {
            limits(self, ui);
        }
        disclosure(
            ui,
            same!("more options of the review"),
            (t!("More options"), Topic::RequestDetails),
            |ui| {
                if sends && !open {
                    limits(self, ui);
                }
                if provider.local() {
                    self.review_numbers(ui, base);
                }
                if let Ok((model, plan)) = self.reviewed(false, base) {
                    capture::review_details(ui, plan, &model, false);
                }
            },
        );
    }

    /// The most that this check can send, which is what it can cost.
    fn review_numbers(&mut self, ui: &mut Ui, base: Option<&Record>) {
        let shown = self.reviewed(false, base).and_then(|(model, plan)| {
            help::about(ui, Topic::Review, |ui| {
                capture::review_amounts(ui, plan, &model, None)
            })
        });
        if let Err(e) = shown {
            callout(ui, Tone::Bad, &sentence(&e.to_string()));
        }
    }

    /// Answers that somebody collects by hand leave in one file and come back
    /// in another.
    fn answer_sheet(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            let prepare = Push::new(Look::Secondary, t!("Prepare answer sheet…")).height(38.);
            if prepare.show(ui).about(ui, Topic::ManualImport).clicked() {
                self.action = Some(Action::Dialog(Picker::Prepare));
            }
            let import = Push::new(Look::Primary, t!("Import answers…")).height(38.);
            if import.show(ui).about(ui, Topic::ManualImport).clicked() {
                self.action = Some(Action::Dialog(Picker::Import));
            }
        });
        small(
            ui,
            t!("Keep the private companion file beside the filled sheet."),
        );
    }
}

/// The question that a step asks, with its "?".
fn headed_large(ui: &mut Ui, text: &str, topic: Topic) {
    help::named(ui, (text, topic).into(), 30., |ui, text| headline(ui, text));
}

/// The button with the saved sets, a new one and one from a file.
fn own_sets(ui: &mut Ui, saved: &[Saved]) -> Option<Own> {
    let button = quiet(ui, t!("Other questions…")).about(ui, Topic::OwnQuestions);
    let mut pick = None;
    egui::Popup::menu(&button).show(|ui| pick = editor::own_menu(ui, saved));
    pick
}

/// One step of the strip: its number, or a check mark when it is done, and its
/// name.
fn step_name(ui: &mut Ui, number: usize, name: &str, here: bool, done: bool) -> egui::Response {
    let c = colors(ui);
    let ink = if here { c.ink } else { c.secondary };
    let weight = if here {
        semibold(size::BODY)
    } else {
        medium(size::BODY)
    };
    let text = figures(ui, name, &weight, ink);
    let size = vec2(text.size().x + 27., 26.);
    let (rect, response) = ui.allocate_exact_size(size + vec2(8., 0.), Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(Role::Button, enabled, here, name));
    let near = hover_fade(ui, &response);
    let painter = ui.painter();
    painter.rect_filled(rect, RADIUS, c.hover.gamma_multiply(near));
    if response.has_focus() {
        focus_ring(painter, rect, RADIUS, c);
    }
    let badge = pos2(rect.left() + 13., rect.center().y);
    let (fill, on) = match (here, done) {
        (true, _) => (c.accent, c.on_primary),
        (_, true) => (c.good_soft, c.good),
        _ => (c.pressed, c.secondary),
    };
    let around = egui::Rect::from_center_size(badge, vec2(18., 18.));
    painter.rect_filled(around, 9, fill);
    if done && !here {
        icons::paint_at(painter, badge, 11., Icon::Check, on);
    } else {
        let number = number.to_string();
        painter.text(
            badge,
            Align2::CENTER_CENTER,
            number,
            semibold(size::TINY),
            on,
        );
    }
    let at = pos2(rect.left() + 27., rect.center().y - text.size().y / 2.);
    painter.galley(at, text, ink);
    response
}
