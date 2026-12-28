//! The screens where a benchmark is written: how to begin, the questions,
//! and a paste from a spreadsheet. They show a `Draft` of the engine and ask
//! it what is missing. Saving and leaving belong to the library.
use super::*;
use crate::help::Label;
use crate::icons::{self, Icon};
use crate::shell::{Edges, page_bar_back, page_notice, scroll_page};
use egui::{Id, Role, Ui, WidgetInfo};
use modelshot_core::bench::short;
use modelshot_engine::{draft::*, names::first_line};
use std::{
    borrow::Cow,
    ops::{Deref, DerefMut},
};

const WIDTH: f32 = 760.;
const START_WIDTH: f32 = FORM_WIDTH;

/// A draft on the screen.
pub(super) struct Writing {
    draft: Draft,
    view: View,
}

impl From<Draft> for Writing {
    fn from(draft: Draft) -> Self {
        Self {
            draft,
            view: View::default(),
        }
    }
}

impl Deref for Writing {
    type Target = Draft;

    fn deref(&self) -> &Draft {
        &self.draft
    }
}

impl DerefMut for Writing {
    fn deref_mut(&mut self) -> &mut Draft {
        &mut self.draft
    }
}

/// Presentation state of one draft. It never reaches the file.
struct View {
    /// Separates the controls of this draft from those of an earlier one.
    token: usize,
    /// The author asked to leave and has not confirmed yet.
    leaving: bool,
    /// The author asked to save, so what is missing is shown from now on.
    tried: bool,
    /// The control to take the author to.
    go: Option<Place>,
    paste: Option<Paste>,
    /// How often something moved up into the place of a text that was
    /// removed. Undo in a text box must not bring back that other text.
    turn: usize,
    /// Show the list of questions with all of them closed.
    closed: bool,
}

impl Default for View {
    fn default() -> Self {
        static DRAFTS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);
        Self {
            token: DRAFTS.fetch_add(1, Ordering::Relaxed),
            leaving: false,
            tried: false,
            go: None,
            paste: None,
            turn: 0,
            closed: false,
        }
    }
}

struct Paste {
    text: String,
    /// The same as it is in the file it came from. Nothing of that is lost.
    file: String,
    rows: rows::Rows,
    finish: bool,
    /// The draft was opened for this, so the way back leaves it.
    first: bool,
    /// Its page is on the screen. The way back keeps the text for later.
    open: bool,
    /// The name of the file it came from, and whether that is a CSV file.
    name: String,
    csv: bool,
}

impl Paste {
    /// Take the questions and answers out of the text.
    fn read(&mut self) {
        self.rows = match self.csv {
            true => rows::read_csv(&self.text),
            false => rows::read(&self.text),
        };
    }

    /// Whether it would be lost with this page.
    fn changed(&self) -> bool {
        !self.text.trim().is_empty() && self.text != self.file
    }

    /// Whether somebody still expects it in the benchmark.
    fn waiting(&self) -> bool {
        self.changed() || !self.rows.found.is_empty()
    }
}

/// How a new benchmark begins.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Begin {
    Write(Grading),
    Paste,
    Example,
    Back,
}

pub(super) enum Outcome {
    Stay,
    Save,
    Leave,
    /// Choose a file with questions.
    File,
}

/// One question decides how the benchmark is written: who can tell a right
/// answer from a wrong one.
pub(super) fn begin(ui: &mut Ui) -> Option<Begin> {
    let mut chosen = None;
    let back = page_bar_back(
        ui,
        Edges::column(ui, START_WIDTH),
        (t!("New question set"), Topic::NewBenchmark),
        |_| {},
    );
    scroll_page(ui, "begin", START_WIDTH, |ui| {
        ui.spacing_mut().item_spacing.y = space::S;
        headline(ui, t!("Grading method"));
        hint(
            ui,
            t!("Select how most answers are graded. You can change the method for each question."),
        );
        ui.add_space(space::S);
        let mut offer = |ui: &mut Ui, choices: &[(Icon, &str, &str, Begin)]| {
            list(ui, |ui| {
                for (i, (icon, name, detail, begin)) in choices.iter().enumerate() {
                    if i > 0 {
                        list_divider(ui);
                    }
                    let topic = match begin {
                        Begin::Paste => Topic::Paste,
                        _ => Topic::NewBenchmark,
                    };
                    if option_row(ui, *icon, name, detail, topic) {
                        chosen = Some(*begin);
                    }
                }
            });
        };
        offer(
            ui,
            &[
                (
                    Icon::Check,
                    t!("Short answers"),
                    t!("A word, a number or a letter, graded automatically."),
                    Begin::Write(Grading::Final),
                ),
                (
                    Icon::Sheet,
                    t!("Written answers"),
                    t!(
                        "Essays, summaries or translations. You or a judge model grade them by criteria."
                    ),
                    Begin::Write(Grading::Written),
                ),
                (
                    Icon::Format,
                    t!("JSON answers"),
                    t!("Every field is graded automatically."),
                    Begin::Write(Grading::Fields),
                ),
            ],
        );
        section(ui, t!("Import or example"));
        offer(
            ui,
            &[
                (
                    Icon::Copy,
                    t!("Paste questions from a spreadsheet"),
                    t!("Two columns, the question and its answer. A CSV file works too."),
                    Begin::Paste,
                ),
                (
                    Icon::Benchmarks,
                    t!("Edit an example"),
                    t!("Three short questions with their answers."),
                    Begin::Example,
                ),
            ],
        );
    });
    if back { Some(Begin::Back) } else { chosen }
}

/// A choice that leads on, with one line about what it means.
fn option_row(ui: &mut Ui, icon: Icon, name: &str, detail: &str, topic: Topic) -> bool {
    let c = colors(ui);
    row(ui, Id::unique(("option", name)), name, |ui| {
        icons::icon(ui, icon, 16., c.secondary);
        egui::Sides::new().shrink_left().show(
            ui,
            |ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.;
                    ui.label(words(name, Weight::Medium, size::BODY, c.ink));
                    ui.label(words(detail, Weight::Regular, size::SMALL, c.muted));
                });
            },
            |ui| {
                icons::icon(ui, Icon::Forward, 14., c.muted);
            },
        );
    })
    .about(ui, topic)
    .on_hover_cursor(egui::CursorIcon::PointingHand)
    .clicked()
}

/// Shows what is missing under each control and takes the author there.
struct Guide<'a> {
    gaps: &'a [Gap],
    go: &'a mut Option<Place>,
}

impl Guide<'_> {
    fn gap(&self, place: Place) -> Option<&Gap> {
        self.gaps.iter().find(|gap| gap.place == place)
    }

    /// A text control with its name above and its problem below.
    fn text<'a>(
        &mut self,
        ui: &mut Ui,
        place: Place,
        name: impl Into<Label<'a>>,
        edit: egui::TextEdit,
    ) {
        // The versions of a question have controls of the same name.
        fixed(ui, ui.scope_id().with(place), |ui| {
            field(ui, name, |ui| self.control(ui, place, edit));
        });
    }

    fn control(&mut self, ui: &mut Ui, place: Place, edit: egui::TextEdit) {
        let gap = self.gap(place);
        let response = checked(ui, gap.is_none(), |ui| ui.add(edit));
        if let Some(gap) = gap {
            problem(ui, &lacking(&gap.problem));
        }
        if *self.go == Some(place) {
            *self.go = None;
            response.request_focus();
            let now = ui.input(|i| i.time);
            ui.data_mut(|d| d.insert_temp(arriving(), (response.id, now)));
        }
        // The questions above fold away in steps, which moves this one. It
        // stays in view until they have come to rest.
        let arrived = ui.data(|d| d.get_temp::<(Id, f64)>(arriving()));
        if arrived.is_some_and(|(id, at)| id == response.id && ui.input(|i| i.time) < at + 0.4) {
            response.scroll_to_me(None);
            ui.ctx().request_repaint();
        }
    }

    /// Whether the author is on the way to a control under More options.
    fn heads(&self, wanted: impl Fn(Place) -> bool) -> bool {
        self.go.is_some_and(wanted)
    }
}

/// Which control the author was led to, and when.
fn arriving() -> Id {
    Id::unique("draft-arriving")
}

pub(super) fn grading_name(grading: Grading) -> &'static str {
    match grading {
        Grading::Final => t!("Short answer"),
        Grading::Exact => t!("Exact text"),
        Grading::Fields => t!("JSON fields"),
        Grading::Written => t!("Written answer"),
    }
}

fn grading_hint(grading: Grading) -> &'static str {
    match grading {
        Grading::Final => {
            t!(
                "Modelshot reads the final answer of the reply, as in “The answer is: 42”, also in bold or LaTeX. Capital letters, a final dot and the format of a number do not matter. Accents and extra words do. A unit that the question names can be left out, and an option can be given by its letter or its text."
            )
        }
        Grading::Exact => {
            t!("The whole reply must be this text, with the same spaces and capital letters.")
        }
        Grading::Fields => {
            t!(
                "The reply must be one JSON object with the same fields and values. Their order does not matter."
            )
        }
        Grading::Written => {
            t!("You or a judge model score each answer against the criteria below.")
        }
    }
}

/// What a gap is about.
fn whose(whose: Whose) -> Cow<'static, str> {
    match whose {
        Whose::Question(number) => t!("Question {number}", number).into(),
        Whose::Variant(number, version) => {
            t!("Question {number}, version {version}", number, version).into()
        }
        other => say(&other.to_string()).into_owned().into(),
    }
}

/// What to do about a gap.
pub(super) fn lacking(problem: &Problem) -> String {
    match problem {
        Problem::File(detail) => sentence(detail),
        other => say(&other.to_string()).into_owned(),
    }
}

/// What a tried answer got, and why that is not everything.
fn shortfall(given: &Shortfall) -> String {
    let lost = given.lost.iter();
    let why: Vec<_> = lost.map(|why| say(&why.to_string()).into_owned()).collect();
    let reason = why.join(" ");
    match given.got {
        0 => t!("No credit. {reason}", reason),
        got => t!(
            "{got} of {most} points. {reason}",
            got,
            most = given.most,
            reason
        ),
    }
}

impl Writing {
    /// Open the paste page, with what was left on it.
    pub fn pasting(&mut self, first: bool) {
        let paste = self.view.paste.get_or_insert_with(|| Paste {
            text: String::new(),
            file: String::new(),
            rows: Default::default(),
            finish: true,
            first,
            open: true,
            name: String::new(),
            csv: false,
        });
        paste.open = true;
    }

    /// Tells it from every other draft of this window.
    pub fn number(&self) -> usize {
        self.view.token
    }

    /// Whether the spreadsheet page is on the screen.
    pub fn importing(&self) -> bool {
        self.view.paste.as_ref().is_some_and(|paste| paste.open)
    }

    /// Whether there is a spreadsheet page to go back to.
    pub fn can_import(&self) -> bool {
        self.view.paste.is_some()
    }

    /// Show that page again, or the questions. The text on it stays.
    pub fn import(&mut self, open: bool) {
        self.view.leaving = false;
        if let Some(paste) = &mut self.view.paste {
            paste.open = open;
        }
    }

    /// Whether leaving would lose anything.
    pub fn changed(&self) -> bool {
        self.typed() || self.written()
    }

    /// Whether the spreadsheet page holds text that stands nowhere else, also
    /// while that page is closed.
    pub fn typed(&self) -> bool {
        self.view.paste.as_ref().is_some_and(Paste::changed)
    }

    /// Whether questions of that page were not added yet.
    fn pending(&self) -> bool {
        self.view.paste.as_ref().is_some_and(Paste::waiting)
    }

    /// What was left on the spreadsheet page, and what can be done with it.
    fn waiting(&mut self, ui: &mut Ui, edges: Edges) {
        let paste = self.view.paste.as_ref();
        // Other lines in place of those of the file are in no file.
        let pasted = paste.is_none_or(Paste::changed);
        let mut text = match paste.map_or(0, |paste| paste.rows.found.len()) {
            0 => t!("The text you pasted is not added yet.").to_owned(),
            n if pasted => plural!(
                n,
                "1 pasted question is not added yet.",
                "{n} pasted questions are not added yet."
            ),
            n => plural!(
                n,
                "1 question of the file is not added yet.",
                "{n} questions of the file are not added yet."
            ),
        };
        let mut tone = Tone::Neutral;
        if self.view.tried {
            tone = Tone::Warn;
            text = t!("1 problem to fix before saving. {reason}", reason = text);
        }
        let rotating = self.draft.content.rotating;
        if rotating {
            text += " ";
            text += t!("To add them, turn off “Write several versions of each question”.");
        }
        page_notice(ui, edges, |ui| {
            let answer = |ui: &mut Ui| {
                ui.horizontal(|ui| {
                    if !rotating && secondary(ui, t!("Show")).clicked() {
                        self.pasting(false);
                    }
                    if quiet(ui, t!("Discard")).clicked() {
                        self.view.paste = None;
                    }
                });
            };
            help::about(ui, Topic::Paste, |ui| callout_with(ui, tone, &text, answer));
        });
    }

    /// The contents of a file, to look at before anything is added.
    pub fn pasted(&mut self, name: &str, csv: bool, text: String) {
        self.pasting(false);
        self.view.leaving = false;
        if let Some(paste) = &mut self.view.paste {
            paste.text.clone_from(&text);
            paste.file = text;
            paste.name = name.into();
            paste.csv = csv;
            paste.read();
        }
    }

    /// What only the spreadsheet page holds.
    pub fn waits(&self) -> Option<Pasted> {
        let paste = self.view.paste.as_ref().filter(|p| p.changed())?;
        Some(Pasted {
            text: paste.text.clone(),
            csv: paste.csv,
            finish: paste.finish,
            name: paste.name.clone(),
        })
    }

    /// Put it back there. It is in no file, so closing still asks.
    pub fn waits_again(&mut self, pasted: Pasted) {
        self.pasting(false);
        if let Some(paste) = &mut self.view.paste {
            paste.text = pasted.text;
            paste.csv = pasted.csv;
            paste.finish = pasted.finish;
            paste.name = pasted.name;
            // A benchmark with several versions takes no rows.
            paste.open = !self.draft.content.rotating;
            paste.read();
        }
    }

    /// The first thing to write is the name.
    pub fn start(&mut self) {
        self.view.go = Some(Place::Name);
    }

    /// What the button that finishes it says.
    pub fn save_label(&self) -> &'static str {
        if self.draft.existing {
            t!("Save new version")
        } else {
            t!("Save question set")
        }
    }

    /// Show what is missing and go to the first gap. True if there is none.
    pub fn check(&mut self) -> bool {
        self.view.tried = true;
        self.view.leaving = false;
        self.view.go = self.gaps().first().map(|gap| gap.place);
        self.view.go.is_none() && !self.pending()
    }

    /// Show the question whether to leave this draft.
    pub fn ask(&mut self) {
        self.view.leaving = true;
    }

    /// That question, where it was asked.
    fn leaving(&mut self, ui: &mut Ui, edges: Edges, outcome: &mut Outcome) {
        page_notice(ui, edges, |ui| {
            let text = t!("Discard unsaved changes?");
            let answer = |ui: &mut Ui| {
                ui.horizontal(|ui| {
                    if secondary(ui, t!("Discard draft")).clicked() {
                        *outcome = Outcome::Leave;
                    }
                    if quiet(ui, t!("Keep editing")).clicked() {
                        self.view.leaving = false;
                    }
                });
            };
            help::about(ui, Topic::SavePack, |ui| {
                callout_with(ui, Tone::Warn, text, answer);
            });
        });
    }

    pub fn show(&mut self, ui: &mut Ui) -> Outcome {
        if self.view.paste.as_ref().is_some_and(|paste| paste.open) {
            return self.paste_page(ui);
        }
        let mut outcome = Outcome::Stay;
        let edges = Edges::column(ui, WIDTH);
        let name = if self.draft.existing {
            t!("Edit question set")
        } else {
            t!("New question set")
        };
        let save = self.save_label();
        let back = page_bar_back(ui, edges, (name, Topic::Editor), |ui| {
            if primary(ui, save).about(ui, Topic::SavePack).clicked() {
                outcome = Outcome::Save;
            }
        });
        if back {
            if !self.changed() {
                return Outcome::Leave;
            }
            self.view.leaving = true;
        }
        let gaps = if self.view.tried {
            self.gaps()
        } else {
            Vec::new()
        };
        // Both stay in sight while the page scrolls.
        if self.view.leaving {
            self.leaving(ui, edges, &mut outcome);
        } else if let Some(next) = gaps.first() {
            page_notice(ui, edges, |ui| {
                let text = plural!(
                    gaps.len(),
                    "1 problem to fix before saving. {place}: {problem}",
                    "{n} problems to fix before saving. {place}: {problem}",
                    place = whose(next.whose),
                    problem = lacking(&next.problem)
                );
                let ink = colors(ui).ink;
                callout_frame(ui, Tone::Warn, |ui| {
                    egui::Sides::new().shrink_left().wrap().show(
                        ui,
                        |ui| ui.label(words(text, Weight::Regular, size::BODY, ink)),
                        |ui| {
                            let go = secondary(ui, t!("Go to problem"));
                            if go.about(ui, Topic::SavePack).clicked() {
                                self.view.go = Some(next.place);
                            }
                        },
                    );
                });
            });
        } else if self.pending() {
            self.waiting(ui, edges);
        } else if self.view.tried {
            // It stays, so that the page does not move below the pointer of
            // somebody who chooses the next question.
            page_notice(ui, edges, |ui| {
                let ink = colors(ui).ink;
                let text = t!("Nothing is missing now. Choose {save} to keep it.", save);
                callout_frame(ui, Tone::Good, |ui| {
                    egui::Sides::new().shrink_left().wrap().show(
                        ui,
                        |ui| ui.label(words(text, Weight::Regular, size::BODY, ink)),
                        |ui| {
                            let hide = secondary(ui, t!("Hide")).about(ui, Topic::SavePack);
                            self.view.tried &= !hide.clicked();
                        },
                    );
                });
            });
        }
        scroll_page(ui, ("draft", self.view.token), WIDTH, |ui| {
            ui.spacing_mut().item_spacing.y = space::S;
            self.form(ui, &gaps);
        });
        outcome
    }

    fn form(&mut self, ui: &mut Ui, gaps: &[Gap]) {
        let c = colors(ui);
        let mut go = self.view.go;
        let mut guide = Guide { gaps, go: &mut go };
        let name = input(&mut self.draft.content.name)
            .hint_text(t!("History quiz"))
            .desired_width(f32::INFINITY);
        let width = 360_f32.min(ui.available_width());
        cell(ui, width, (t!("Name"), Topic::Editor), |ui| {
            guide.control(ui, Place::Name, name);
        });
        let shown = label(&self.draft.content.name);
        if !shown.is_empty() && shown != self.draft.content.name.trim() {
            small(ui, t!("It will be shown as “{name}”.", name = shown));
        }

        section(ui, (t!("Questions"), Topic::Editor));
        if guide.heads(|place| place == Place::Questions) {
            ui.scroll_to_cursor(None);
            *guide.go = None;
        }
        hint(
            ui,
            if self.draft.content.rotating {
                t!(
                    "Each check repeats one version of every question and adds another that changes."
                )
            } else {
                t!("Each check asks every question again, so you can compare the answers.")
            },
        );
        let count = self.draft.content.questions.len();
        let chosen = self
            .draft
            .content
            .questions
            .iter()
            .filter(|q| q.selected)
            .count();
        // The last one may be left without its mark, and needs a way back.
        let choose = self.draft.existing && (count > 1 || chosen < count);
        if choose {
            ui.horizontal_wrapped(|ui| {
                ui.label(words(
                    plural!(
                        chosen,
                        "{n} of {questions} selected",
                        "{n} of {questions} selected",
                        questions = count
                    ),
                    Weight::Medium,
                    size::BODY,
                    c.secondary,
                ));
                for (name, selected) in [
                    (t!("Select all" as question), true),
                    (t!("Clear selection"), false),
                ] {
                    if quiet(ui, name).clicked() {
                        for question in &mut self.draft.content.questions {
                            question.selected = selected;
                        }
                    }
                }
            })
            .response
            .about(ui, Topic::Editor);
            // Always one line, so the list stays where it is while its marks
            // change.
            let (text, ink) = if (1..count).contains(&chosen) {
                (
                    plural!(
                        count - chosen,
                        "The new version leaves out 1 question. The earlier version keeps every one.",
                        "The new version leaves out {n} questions. The earlier version keeps every one."
                    ),
                    c.warn,
                )
            } else {
                (
                    t!("The new version keeps the questions with a mark.").into(),
                    c.secondary,
                )
            };
            ui.label(words(text, Weight::Regular, size::SMALL, ink));
            if self.draft.regraded {
                let text = t!(
                    "The new version grades its short answers by the present rule. The earlier version keeps BBEH v1."
                );
                ui.label(words(text, Weight::Regular, size::SMALL, c.secondary));
            }
        }
        let mut remove = None;
        let mut up = None;
        if count > 0 {
            let rotating = self.draft.content.rotating;
            let options = Listed {
                token: self.view.token,
                turn: self.view.turn,
                choose,
                rotating,
                first_open: !self.draft.existing && !self.view.closed,
            };
            let rows = |ui: &mut Ui| {
                for (i, question) in self.draft.content.questions.iter_mut().enumerate() {
                    if i > 0 {
                        list_divider(ui);
                    }
                    match question_row(ui, i, question, &options, &mut guide) {
                        Some(Move::Remove) => remove = Some(i),
                        Some(Move::Up) => up = Some(i),
                        Some(Move::Cut) => self.view.turn += 1,
                        None => {}
                    }
                }
            };
            help::about(ui, Topic::Editor, |ui| list(ui, rows));
        }
        // A button that was pressed with the keyboard is gone with its question,
        // so the cursor goes to the way back.
        let goes_on = remove.is_some() && !ui.input(|i| i.pointer.any_released());
        if let Some(i) = remove {
            self.remove(i);
        } else if let Some(i) = up {
            self.draft.content.questions.swap(i, i - 1);
        }
        if let Some((_, question)) = self.draft.removed.last() {
            let mut undo = false;
            let line = |ui: &mut Ui| {
                let name = short(first_line(&question.versions[0].prompt), 40);
                small(
                    ui,
                    if name.is_empty() {
                        t!("Removed an empty question.").into()
                    } else {
                        t!("Removed “{question}”.", question = name)
                    },
                );
                let back = quiet(ui, t!("Undo")).about(ui, Topic::Editor);
                if goes_on {
                    back.request_focus();
                }
                undo = back.clicked();
            };
            let own = Id::unique(("draft-undo", self.view.token));
            fixed(ui, own, |ui| ui.horizontal(line));
            if undo {
                self.draft.restore();
            }
        }
        self.view.go = go;
        // The lines above come and go, and none of them hands its cursor on.
        let own = Id::unique(("draft-add", self.view.token));
        fixed(ui, own, |ui| self.adding(ui));
        self.options(ui, gaps);
    }

    fn adding(&mut self, ui: &mut Ui) {
        ui.add_space(space::XS);
        if self.draft.content.questions.len() >= QUESTIONS {
            hint(ui, t!("A question set holds up to 50 questions."));
            return;
        }
        ui.horizontal(|ui| {
            let add = Push::new(Look::Secondary, t!("Add question")).icon(Icon::Plus);
            if add.show(ui).about(ui, Topic::Editor).clicked() {
                // Close the others, so the list stays a list.
                for question in &self.draft.content.questions {
                    fold_away(ui.ctx(), question_id(self.view.token, question.key));
                }
                let grading = self.draft.grading();
                let key = self.draft.add(grading).key;
                self.view.go = Some(Place::Question(key, 0, Part::Ask));
            }
            if !self.draft.content.rotating
                && quiet(ui, t!("Paste from a spreadsheet"))
                    .about(ui, Topic::Paste)
                    .clicked()
            {
                self.pasting(false);
            }
        });
    }

    /// What few people need to touch.
    fn options(&mut self, ui: &mut Ui, gaps: &[Gap]) {
        let salt = ("draft-options", self.view.token);
        let mut go = self.view.go;
        let mut guide = Guide { gaps, go: &mut go };
        ui.add_space(space::S);
        if guide.heads(|place| matches!(place, Place::Version | Place::Credits)) {
            unfold(ui.ctx(), disclosure_id(salt));
        }
        let mut vary = self.draft.content.rotating;
        disclosure(ui, salt, (t!("More options"), Topic::PackOptions), |ui| {
            ui.spacing_mut().item_spacing.y = space::S;
            let version = input(&mut self.draft.content.version).desired_width(120.);
            help::about(ui, Topic::PackOptions, |ui| {
                guide.text(ui, Place::Version, t!("Version"), version);
            });
            let saved = label(&self.draft.content.version);
            if !saved.is_empty() && saved != self.draft.content.version.trim() {
                small(ui, t!("Written as {version}.", version = saved));
            }
            ui.add_space(space::XS);
            help::about(ui, Topic::Versions, |ui| {
                line(ui, 18., |ui| {
                    ui.checkbox(&mut vary, t!("Write several versions of each question"));
                    help::sign(ui, Topic::Versions);
                });
                small(
                    ui,
                    t!(
                        "Each check also asks a version that changes, which shows whether the score holds for different wording."
                    ),
                );
            });
            ui.add_space(space::S);
            let credits = &mut self.draft.content.credits;
            let first = *guide.go == Some(Place::Credits);
            for (i, (name, value)) in [
                (t!("Author"), &mut credits.author),
                (t!("Question source"), &mut credits.source),
                (t!("License"), &mut credits.license),
                (t!("Selection method"), &mut credits.selection),
            ]
            .into_iter()
            .enumerate()
            {
                field(ui, name, |ui| {
                    // One paragraph that wraps, because the end of a source or
                    // of a checksum matters as much as its start.
                    let width = 460_f32.min(ui.available_width());
                    let area = text_area(value, 1).desired_width(width).return_key(None);
                    let response = ui.add(area).about(ui, Topic::PackOptions);
                    if response.changed() {
                        *value = value.replace(['\n', '\r', '\t'], " ");
                    }
                    if first && i == 0 {
                        response.request_focus();
                        *guide.go = None;
                    }
                });
            }
            if let Some(gap) = guide.gap(Place::Credits) {
                problem(ui, &lacking(&gap.problem));
            }
        });
        self.view.go = go;
        if vary != self.draft.content.rotating {
            self.vary(vary);
        }
    }

    fn paste_page(&mut self, ui: &mut Ui) -> Outcome {
        let mut outcome = Outcome::Stay;
        let written = self
            .draft
            .content
            .questions
            .iter()
            .filter(|q| !q.untouched());
        let room = QUESTIONS.saturating_sub(written.count());
        let grading = self.grading();
        let Some(paste) = &mut self.view.paste else {
            return outcome;
        };
        let found = paste.rows.found.len();
        let mut add = false;
        let edges = Edges::column(ui, WIDTH);
        let back = page_bar_back(
            ui,
            edges,
            (t!("Import from a spreadsheet"), Topic::Paste),
            |ui| {
                ui.add_enabled_ui(found > 0 && room > 0, |ui| {
                    let name = match found.min(room) {
                        0 => t!("Add questions").into(),
                        n => plural!(n, "Add 1 question", "Add {n} questions"),
                    };
                    add = primary(ui, &name).about(ui, Topic::Paste).clicked();
                });
            },
        );
        if self.view.leaving {
            self.leaving(ui, edges, &mut outcome);
        }
        let Some(paste) = &mut self.view.paste else {
            return outcome;
        };
        let id = Id::unique(("paste", self.view.token));
        scroll_page(ui, id, WIDTH, |ui| {
            let c = colors(ui);
            ui.spacing_mut().item_spacing.y = space::S;
            hint(
                ui,
                if grading == Grading::Written {
                    t!(
                        "Copy two columns from your spreadsheet and paste them here: the question and a criterion for its answer. You or a judge model grade the answers."
                    )
                } else {
                    t!(
                        "Copy two columns from your spreadsheet and paste them here: the question and its correct answer. A third column can say why."
                    )
                },
            );
            let area = text_area(&mut paste.text, 8).id(id).hint_text(t!(
                "Capital of France?\tParis\nHow many days are in a week?\t7"
            ));
            let area = ui.add(area).about(ui, Topic::Paste);
            if area.changed() {
                paste.read();
            }
            if paste.text.is_empty() && ui.memory(|m| m.focused().is_none()) {
                area.request_focus();
            }
            if secondary(ui, t!("Choose a CSV file…"))
                .about(ui, Topic::Paste)
                .clicked()
            {
                outcome = Outcome::File;
            }
            ui.add_space(space::XS);
            if found > 0 {
                heading(
                    ui,
                    plural!(found, "1 question found", "{n} questions found"),
                );
                list(ui, |ui| {
                    for (i, row) in paste.rows.found.iter().take(5).enumerate() {
                        if i > 0 {
                            list_divider(ui);
                        }
                        egui::Frame::new().inner_margin(8).show(ui, |ui| {
                            beside(ui, 2, space::L, |ui, column| {
                                let (text, ink) = if column == 0 {
                                    (&row.question, c.ink)
                                } else {
                                    (&row.answer, c.secondary)
                                };
                                let text =
                                    words(first_line(text), Weight::Regular, size::BODY, ink);
                                ui.add(egui::Label::new(text).truncate());
                            });
                        });
                    }
                });
                if found > 5 {
                    small(ui, plural!(found - 5, "And 1 more.", "And {n} more."));
                }
                if grading == Grading::Final {
                    ui.checkbox(
                        &mut paste.finish,
                        t!("Ask the model to end with “The answer is: …”"),
                    )
                    .about(ui, Topic::Checking);
                    small(
                        ui,
                        t!(
                            "Modelshot then finds the answer in a long reply. Leave it out if your questions already ask for it."
                        ),
                    );
                }
            }
            if let Some(heading) = &paste.rows.numbers {
                let heading = short(first_line(heading), 40);
                let text = if heading.is_empty() {
                    t!(
                        "The first column is left out. If the questions need it, write it into them."
                    )
                    .into()
                } else {
                    t!(
                        "The first column, “{heading}”, is left out. If the questions need it, write it into them.",
                        heading
                    )
                };
                callout(ui, Tone::Neutral, &text);
            }
            if let Some(heading) = &paste.rows.other {
                let heading = short(first_line(heading), 40);
                callout(
                    ui,
                    Tone::Neutral,
                    &t!(
                        "The column “{heading}” is read as the reason and not sent to the model. If the questions need it, write it into them.",
                        heading
                    ),
                );
            }
            if paste.rows.wide > 0 {
                callout(
                    ui,
                    Tone::Warn,
                    &plural!(
                        paste.rows.wide,
                        "1 line with too many columns left out. Copy only the question, the answer and the reason.",
                        "{n} lines with too many columns left out. Copy only the question, the answer and the reason."
                    ),
                );
            }
            if found > room {
                callout(
                    ui,
                    Tone::Warn,
                    &plural!(
                        room,
                        "A question set holds up to 50 questions. The first one is added.",
                        "A question set holds up to 50 questions. The first {n} are added."
                    ),
                );
            }
            match (paste.rows.incomplete, found) {
                (0, _) => {}
                (_, 0) => callout(
                    ui,
                    Tone::Neutral,
                    t!("Every line needs a question and its answer. Copy both columns at once."),
                ),
                (n, _) => callout(
                    ui,
                    Tone::Warn,
                    &plural!(
                        n,
                        "1 line without a question or an answer is left out: “{line}”.",
                        "{n} lines without a question or an answer are left out. The first one: “{line}”.",
                        line = short(first_line(&paste.rows.first), 60)
                    ),
                ),
            }
        });
        if add && let Some(paste) = self.view.paste.take() {
            self.view.leaving = false;
            self.filled(paste.rows.found, paste.finish);
            // The first number can name another question from now on.
            self.view.turn += 1;
            self.view.closed = true;
            if self.draft.content.name.trim().is_empty() {
                self.draft.content.name = paste.name;
                self.view.go = Some(Place::Name);
            }
        } else if back {
            let written = self.written();
            match &mut self.view.paste {
                Some(paste) if !paste.first || written => {
                    paste.open = false;
                    self.view.leaving = false;
                }
                Some(paste) if paste.changed() => self.view.leaving = true,
                _ => return Outcome::Leave,
            }
        }
        outcome
    }
}

enum Move {
    Up,
    Remove,
    /// A version or a point of this question was taken out.
    Cut,
}

struct Listed {
    token: usize,
    turn: usize,
    /// Offer a checkbox, to take part of a benchmark.
    choose: bool,
    rotating: bool,
    first_open: bool,
}

fn question_id(token: usize, key: usize) -> Id {
    Id::unique(("question", token, key))
}

fn question_row(
    ui: &mut Ui,
    index: usize,
    q: &mut Question,
    options: &Listed,
    guide: &mut Guide,
) -> Option<Move> {
    let c = colors(ui);
    let id = question_id(options.token, q.key);
    if guide.heads(|place| matches!(place, Place::Question(key, ..) if key == q.key)) {
        unfold(ui.ctx(), id);
    }
    let number = index + 1;
    let line = first_line(q.versions.first().map_or("", |v| &v.prompt)).to_owned();
    let (name, ink) = if line.is_empty() {
        (t!("New question"), c.muted)
    } else {
        (line.as_str(), c.ink)
    };
    let spoken = t!("Question {number}", number);
    let unfinished = guide
        .gaps
        .iter()
        .any(|gap| matches!(gap.place, Place::Question(key, ..) if key == q.key));
    let mut moved = None;
    let mut cut = false;
    let grading = q.grading;
    let selected = &mut q.selected;
    // The header borrows the check mark and the body the rest.
    let mut chosen = *selected;
    ui.push_id(id, |ui| {
        fold(
            ui,
            id,
            &spoken,
            options.first_open && index == 0,
            |ui| {
                if options.choose {
                    let include = ui
                        .checkbox(&mut chosen, "")
                        .on_hover_text(t!("Keep this question in the new version"));
                    let on = chosen;
                    include.widget_info(|| {
                        let name = t!("Include question {number}", number);
                        WidgetInfo::selected(Role::CheckBox, true, on, name)
                    });
                }
                egui::Sides::new().shrink_left().truncate().show(
                    ui,
                    |ui| {
                        let number = number.to_string();
                        ui.label(words(number, Weight::Medium, size::BODY, c.muted));
                        yielding(ui, words(name, Weight::Medium, size::BODY, ink), 0.);
                    },
                    |ui| {
                        // The next question moves under the pointer, so the
                        // second half of a double click is not meant for it.
                        let remove = icon_button(ui, Icon::Close, t!("Remove"));
                        if remove.clicked() && !remove.double_clicked() {
                            moved = Some(Move::Remove);
                        }
                        if index > 0 && icon_button(ui, Icon::Up, t!("Move up")).clicked() {
                            moved = Some(Move::Up);
                        }
                        small(ui, grading_name(grading));
                        if unfinished {
                            icons::icon(ui, Icon::Warning, 14., c.warn)
                                .on_hover_text(t!("Incomplete"));
                        }
                    },
                );
            },
            |ui| {
                list_detail(ui, |ui| {
                    let fields =
                        ui.push_id(options.turn, |ui| question_fields(ui, q, options, guide));
                    cut = fields.inner;
                });
            },
        );
    });
    q.selected = chosen;
    moved.or(cut.then_some(Move::Cut))
}

/// True when a version or a point was taken out.
fn question_fields(ui: &mut Ui, q: &mut Question, options: &Listed, guide: &mut Guide) -> bool {
    ui.spacing_mut().item_spacing.y = space::M;
    let mut cut = false;
    let key = q.key;
    let at = |version, part| Place::Question(key, version, part);
    let mut delete = None;
    let several = options.rotating;
    if several {
        cut |= checking(ui, q, guide);
        if let Some(gap) = guide.gap(at(0, Part::Versions)) {
            problem(ui, &lacking(&gap.problem));
        }
    }
    let shown = if several {
        q.versions.len()
    } else {
        q.versions.len().min(1)
    };
    for j in 0..shown {
        if several {
            ui.add_space(space::XS);
            ui.horizontal(|ui| {
                heading(ui, t!("Version {number}", number = j + 1));
                if q.versions.len() > *VERSIONS.start()
                    && quiet(ui, t!("Remove version"))
                        .about(ui, Topic::Versions)
                        .clicked()
                {
                    delete = Some(j);
                }
            });
        }
        let ask = text_area(&mut q.versions[j].prompt, 2).hint_text(t!("Prompt"));
        guide.text(ui, at(j, Part::Ask), (t!("Question"), Topic::Question), ask);
        if !several {
            cut |= checking(ui, q, guide);
        }
        let (name, rows, prompt) = match q.grading {
            Grading::Final => (t!("Correct answer"), 1, t!("Paris")),
            Grading::Exact => (t!("Exact reply"), 1, t!("Paris")),
            Grading::Fields => (t!("Correct answer, as JSON"), 2, t!(r#"{"city": "Paris"}"#)),
            Grading::Written => (t!("Reference answer (optional)"), 2, ""),
        };
        let answer = text_area(&mut q.versions[j].reference, rows).hint_text(prompt);
        guide.text(ui, at(j, Part::Answer), (name, Topic::Question), answer);
        let answer = &q.versions[j].reference;
        if q.grading == Grading::Exact && !answer.is_empty() && answer.trim() != answer {
            problem(
                ui,
                t!(
                    "This text begins or ends with a space or an empty line. The reply must have it too."
                ),
            );
        }
        if q.grading == Grading::Final && short::decimal(answer) {
            small(
                ui,
                t!(
                    "This is read as a decimal number. For more than a thousand, write it without the point."
                ),
            );
        }
        let why = text_area(&mut q.versions[j].rationale, 1)
            .hint_text(t!("A note for you. The model never reads it."));
        let name = (t!("Explanation (optional)"), Topic::Question);
        guide.text(ui, at(j, Part::Why), name, why);
    }
    if let Some(j) = delete {
        q.versions.remove(j);
        cut = true;
        // The button that was pressed with the keyboard is gone.
        if !ui.input(|i| i.pointer.any_released()) {
            *guide.go = Some(at(j.min(q.versions.len() - 1), Part::Ask));
        }
    }
    if several
        && q.versions.len() < *VERSIONS.end()
        && secondary(ui, t!("Add version"))
            .about(ui, Topic::Versions)
            .clicked()
    {
        q.add_version();
        *guide.go = Some(at(q.versions.len() - 1, Part::Ask));
    }
    if q.grading != Grading::Written {
        field(ui, (t!("Test an answer"), Topic::TryAnswer), |ui| {
            let given = text_area(&mut q.trial, 1).hint_text(t!("Example of a model’s answer"));
            ui.add(given);
        });
        match q.try_out() {
            Some(Ok(())) => verdict(ui, Icon::Check, Tone::Good, t!("Correct. Every point.")),
            Some(Err(why)) => verdict(ui, Icon::Cross, Tone::Bad, &shortfall(&why)),
            None => {}
        }
    }
    let salt = ("question-options", options.token, key);
    if guide.heads(|place| {
        matches!(place, Place::Question(k, _, Part::Id | Part::Topic | Part::Skill) if k == key)
    }) {
        unfold(ui.ctx(), disclosure_id(salt));
    }
    disclosure(ui, salt, (t!("Topic, level and ID"), Topic::Labels), |ui| {
        ui.spacing_mut().item_spacing.y = space::S;
        small(
            ui,
            t!("Results are grouped by topic. The ID identifies the question in files."),
        );
        // A note below one of them leaves the others where they are.
        let row = egui::Layout::left_to_right(egui::Align::TOP).with_main_wrap(true);
        ui.with_layout(row, |ui| {
            ui.spacing_mut().item_spacing.x = space::M;
            for (part, name, value) in [
                (Part::Topic, t!("Topic"), &mut q.topic),
                (Part::Skill, t!("Skill"), &mut q.skill),
                (Part::Id, t!("ID"), &mut q.id),
            ] {
                cell(ui, 160., name, |ui| {
                    let edit = input(value).desired_width(f32::INFINITY);
                    guide.control(ui, at(0, part), edit);
                    let saved = label(value);
                    if !saved.is_empty() && saved != value.trim() {
                        small(ui, t!("Saved as {name}.", name = saved));
                    }
                });
            }
            cell(ui, 100., t!("Level"), |ui| {
                number(ui, &mut q.difficulty, 1..=3, 1.);
            });
        });
    });
    cut
}

/// How a reply is checked, with what each way needs beyond the answer. True
/// when a point was taken out.
fn checking(ui: &mut Ui, q: &mut Question, guide: &mut Guide) -> bool {
    field(ui, (t!("Grading method"), Topic::Checking), |ui| {
        let all = [
            Grading::Final,
            Grading::Exact,
            Grading::Fields,
            Grading::Written,
        ];
        let options = all.map(|grading| (grading, grading_name(grading).to_owned()));
        segmented(ui, &mut q.grading, &options);
        hint(ui, grading_hint(q.grading));
    });
    if q.grading == Grading::Final {
        ui.checkbox(
            &mut q.finish,
            t!("Ask the model to end with “The answer is: …”"),
        )
        .about(ui, Topic::Checking)
        .on_hover_text(t!(
            "This line is added after your question, so the answer is easy to find."
        ));
    }
    if q.grading != Grading::Written {
        return false;
    }
    field(ui, (t!("Criteria"), Topic::Checking), |ui| {
        let mut delete = None;
        let count = q.criteria.len();
        for (j, criterion) in q.criteria.iter_mut().enumerate() {
            let place = Place::Question(q.key, 0, Part::Criterion(j));
            let side = if count > 1 { CONTROL + space::S } else { 0. };
            let width = ui.available_width() - side;
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(width);
                    let edit = input(criterion)
                        .hint_text(t!("Names the two causes"))
                        .desired_width(f32::INFINITY);
                    guide.control(ui, place, edit);
                });
                if count > 1 && icon_button(ui, Icon::Close, t!("Remove criterion")).clicked() {
                    delete = Some(j);
                }
            });
        }
        if let Some(j) = delete {
            q.criteria.remove(j);
        }
        if q.criteria.len() < CRITERIA && quiet(ui, t!("Add criterion")).clicked() {
            q.criteria.push(String::new());
            let place = Part::Criterion(q.criteria.len() - 1);
            *guide.go = Some(Place::Question(q.key, 0, place));
        }
        delete.is_some()
    })
}

/// What the grader says, in a word and a sign.
fn verdict(ui: &mut Ui, icon: Icon, tone: Tone, text: &str) {
    let ink = tone.ink(colors(ui));
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 6.;
        icons::icon(ui, icon, 14., ink);
        ui.add(egui::Label::new(words(text, Weight::Medium, size::BODY, ink)).wrap());
    });
}
