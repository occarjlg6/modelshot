//! What a check says, for somebody who only wants to know whether the model
//! got worse: one sentence, how many answers were right before and now, whether
//! that can be chance, and the questions it got wrong. The other tabs hold the
//! statistics and the evidence behind it.
//!
//! The engine graded the answers and tested the difference. This counts them.
use super::*;
use crate::guide::{self, Anchor};
use crate::icons::{self, Icon};
use crate::overview::{by_chance, link};
use crate::reader::{passage, passage_of};
use crate::results::Tab;
use crate::shell::Edges;
use eframe::egui::{self, Align, Color32, Id, Layout, Rect, Sense, Ui, WidgetInfo, pos2, vec2};
use modelshot_core::bench::{Plan, Track};
use modelshot_engine::view::{Certainty, Filter, Note, Row, TESTABLE, View};
use std::collections::BTreeSet;

/// The room for the finding and the questions, about as wide as a line is read.
const COLUMN: f32 = 760.;
/// How many questions of one group are listed before a button shows the rest.
const FEW: usize = 8;

/// What somebody has to know first.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Finding {
    /// There is no earlier check to compare with.
    First,
    Worse,
    Better,
    /// The difference, if there is any, can be chance.
    Unclear,
    /// The exact test takes one answer to each question, and there are several.
    Untested,
    /// The same answers with other grades, so the model did not answer again.
    Regraded,
    /// No answer has a grade that can be counted.
    Nothing,
}

/// The answers that are right, in a check or in two that asked the same.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Outcome {
    pub finding: Finding,
    pub now: usize,
    pub before: Option<usize>,
    /// Answers with a grade, in both checks where there are two.
    pub total: usize,
    /// The others, which nothing here counts.
    pub left_out: usize,
    /// Those of them that wait for somebody's judgment.
    pub waiting: usize,
    /// Wrong answers with the right content. In a comparison, those that were
    /// right before.
    pub format: usize,
    /// Several answers to each question, so an answer is not a question.
    pub several: bool,
    /// How often chance alone makes a difference like this one.
    p: Option<f64>,
}

/// Whether an answer got all of its points.
fn right(score: f64) -> bool {
    score >= 1.
}

/// The scores of an answer before and now, or only now without an earlier check.
/// Nothing for one that cannot be counted.
fn scores(row: &Row, pair: bool) -> Option<(Option<f64>, f64)> {
    let after = row.after?;
    if !pair {
        return Some((None, after));
    }
    let before = row.before.filter(|_| row.sign != Sign::Regraded)?;
    Some((Some(before), after))
}

impl Outcome {
    /// Counts the questions that every check of the series asks. The new ones
    /// differ each time, and Statistics has their score.
    pub fn of(view: &View, cmp: Option<&Comparison>) -> Self {
        let pair = view.pair();
        let rows = || view.rows.iter().filter(|row| row.track == Track::Replay);
        let counted: Vec<_> = rows().filter_map(|row| scores(row, pair)).collect();
        let total = counted.len();
        let whole = |d: &&analysis::Delta| d.category.is_none() && d.track == Track::Replay;
        let certainty = cmp.and_then(|cmp| {
            let delta = cmp.groups.iter().find(whole)?;
            Some(Certainty::of(cmp, delta))
        });
        let (finding, p) = match certainty {
            _ if total == 0 => (Finding::Nothing, None),
            None => (Finding::First, None),
            Some(Certainty::SameAnswers) => (Finding::Regraded, None),
            Some(Certainty::SeveralAttempts) => (Finding::Untested, None),
            Some(Certainty::NoPairs) => (Finding::Nothing, None),
            Some(Certainty::NoMoves) => (Finding::Unclear, None),
            Some(Certainty::Tested {
                lost,
                gained,
                p,
                clear,
                ..
            }) => {
                let finding = match clear {
                    false => Finding::Unclear,
                    true if lost > gained => Finding::Worse,
                    true => Finding::Better,
                };
                (finding, Some(p))
            }
        };
        Self {
            finding,
            now: counted.iter().filter(|(_, now)| right(*now)).count(),
            before: pair.then(|| {
                let before = counted.iter().filter_map(|(before, _)| *before);
                before.filter(|score| right(*score)).count()
            }),
            total,
            left_out: rows().count() - total,
            waiting: rows().filter(|row| row.waiting).count(),
            format: rows()
                .filter(|row| matches!(Group::of(row, pair), Group::Lost | Group::Wrong))
                .filter(|row| row.note == Some(Note::FormatOnly))
                .count(),
            several: view.repeats > 1,
            p,
        }
    }

    pub fn tone(&self) -> Tone {
        match self.finding {
            Finding::Worse => Tone::Bad,
            Finding::Better => Tone::Good,
            _ => Tone::Neutral,
        }
    }

    /// The finding in two or three words, for a list of models.
    pub fn brief(&self) -> String {
        match self.finding {
            Finding::Worse => t!("It got worse").into(),
            Finding::Better => t!("It got better").into(),
            Finding::Unclear => t!("No clear change").into(),
            Finding::Regraded => t!("Graded again").into(),
            Finding::Nothing if self.waiting > 0 => t!("Waits for your judgment").into(),
            Finding::Nothing => t!("No grades yet").into(),
            Finding::First | Finding::Untested => self.score(),
        }
    }

    /// How many answers are right now.
    fn score(&self) -> String {
        t!(
            "{right} of {total} right",
            right = self.now,
            total = self.total
        )
    }

    /// The counts behind `brief`, in one short line.
    pub fn counts(&self) -> Option<String> {
        let before = self.before.filter(|_| self.total > 0)?;
        Some(t!(
            "Before {before} of {total}, now {now}",
            before,
            total = self.total,
            now = self.now
        ))
    }

    /// The headline of a result. Two models are not one that changed.
    fn headline(&self, other: Option<&str>) -> String {
        match (self.finding, other) {
            (Finding::Worse, Some(model)) => t!("Worse than {model}", model),
            (Finding::Better, Some(model)) => t!("Better than {model}", model),
            (Finding::Unclear, Some(model)) => t!("No clear difference from {model}", model),
            (Finding::Nothing, _) if self.waiting > 0 => plural!(
                self.waiting,
                "1 answer waits for your judgment",
                "{n} answers wait for your judgment"
            ),
            (Finding::Nothing, _) => t!("No answer has a grade yet").into(),
            (Finding::Regraded, _) => t!("The same answers, graded again").into(),
            _ => self.brief(),
        }
    }

    fn sentence(&self, other: Option<&str>) -> String {
        let (total, now) = (self.total, self.now);
        let Some(before) = self.before.filter(|_| total > 0) else {
            return match self.finding {
                Finding::Nothing if self.waiting > 0 => {
                    t!("Say which answers are right to see how many the model gets.").into()
                }
                Finding::Nothing => {
                    t!("Without a grade there is nothing to count or compare.").into()
                }
                _ => t!("Later checks are compared with this one.").into(),
            };
        };
        if self.several {
            return t!(
                "Before, {before} of {total} answers were right. Now {now} are.",
                before,
                total,
                now
            );
        }
        match other {
            Some(model) => plural!(
                total,
                "{model} got {before} of 1 question right. This one gets {now}.",
                "{model} got {before} of {n} questions right. This one gets {now}.",
                model,
                before,
                now
            ),
            None => plural!(
                total,
                "Before, it got {before} of 1 question right. Now it gets {now}.",
                "Before, it got {before} of {n} questions right. Now it gets {now}.",
                before,
                now
            ),
        }
    }

    /// Whether the difference can be chance, in a sentence or two.
    fn chance(&self) -> Option<String> {
        match (self.finding, self.p) {
            (Finding::Untested, _) => Some(
                t!("Each question was asked several times. Modelshot can only rule out chance with one answer to each question.")
                    .into(),
            ),
            (Finding::Unclear, None) => {
                Some(t!("No question went from right to wrong, or from wrong to right.").into())
            }
            (_, Some(_)) if self.total < TESTABLE => Some(t!(
                "With fewer than {least} questions, any difference can be chance. Add more questions to notice smaller changes.",
                least = TESTABLE
            )),
            (_, Some(p)) => Some(by_chance(p)),
            _ => None,
        }
    }
}

/// How the answers to a question are listed: what changed first, then what is
/// wrong, then what is right.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub(super) enum Group {
    Lost,
    Gained,
    StillWrong,
    StillRight,
    Wrong,
    Right,
    Uncounted,
}

impl Group {
    fn of(row: &Row, pair: bool) -> Self {
        match scores(row, pair) {
            None => Self::Uncounted,
            Some((None, now)) if right(now) => Self::Right,
            Some((None, _)) => Self::Wrong,
            Some((Some(before), now)) => match (right(before), right(now)) {
                (true, false) => Self::Lost,
                (false, true) => Self::Gained,
                (false, false) => Self::StillWrong,
                (true, true) => Self::StillRight,
            },
        }
    }

    /// Whether the group is what somebody came to see. The others open with a
    /// button.
    fn leads(self) -> bool {
        matches!(self, Self::Lost | Self::Gained | Self::Wrong)
    }

    /// The groups of one check, or of two, in the order they are shown.
    fn all(pair: bool) -> &'static [Self] {
        match pair {
            true => &[
                Self::Lost,
                Self::Gained,
                Self::StillWrong,
                Self::StillRight,
                Self::Uncounted,
            ],
            false => &[Self::Wrong, Self::Right, Self::Uncounted],
        }
    }

    fn title(self, n: usize, several: bool) -> String {
        if several {
            return match self {
                Self::Lost => plural!(
                    n,
                    "1 answer that was right and is wrong now",
                    "{n} answers that were right and are wrong now"
                ),
                Self::Gained => plural!(
                    n,
                    "1 answer that was wrong and is right now",
                    "{n} answers that were wrong and are right now"
                ),
                Self::StillWrong => plural!(
                    n,
                    "1 answer that is still wrong",
                    "{n} answers that are still wrong"
                ),
                Self::StillRight => plural!(
                    n,
                    "1 answer that is still right",
                    "{n} answers that are still right"
                ),
                Self::Wrong => plural!(n, "1 wrong answer", "{n} wrong answers"),
                Self::Right => plural!(n, "1 right answer", "{n} right answers"),
                Self::Uncounted => plural!(
                    n,
                    "1 answer that is not counted",
                    "{n} answers that are not counted"
                ),
            };
        }
        match self {
            Self::Lost => plural!(
                n,
                "1 question it got right before and gets wrong now",
                "{n} questions it got right before and gets wrong now"
            ),
            Self::Gained => plural!(
                n,
                "1 question it got wrong before and gets right now",
                "{n} questions it got wrong before and gets right now"
            ),
            Self::StillWrong => plural!(
                n,
                "1 question it still gets wrong",
                "{n} questions it still gets wrong"
            ),
            Self::StillRight => plural!(
                n,
                "1 question it still gets right",
                "{n} questions it still gets right"
            ),
            Self::Wrong => plural!(n, "1 question it gets wrong", "{n} questions it gets wrong"),
            Self::Right => plural!(n, "1 question it gets right", "{n} questions it gets right"),
            Self::Uncounted => plural!(
                n,
                "1 question that is not counted",
                "{n} questions that are not counted"
            ),
        }
    }
}

/// What the reader opened on this tab.
#[derive(Default)]
pub(super) struct Shown {
    /// The questions whose answers are open.
    pub answers: BTreeSet<(String, u8)>,
    /// The groups that nothing happened to are listed too.
    pub rest: bool,
    /// The groups that are listed whole.
    whole: Vec<Group>,
}

/// How many questions every check of a series asks.
pub(super) fn questions_asked(plan: &Plan) -> usize {
    let repeated = plan.tasks.iter().filter(|t| t.track == Track::Replay);
    repeated.count()
}

/// Two runs side by side in the words of the result.
struct Sides<'a> {
    before: Option<&'a Opened>,
    now: &'a Opened,
}

impl App {
    /// The check that this one repeats, when somebody looks at both.
    fn compared(&self) -> Option<Arc<Opened>> {
        let pair = self.page == Page::Compare && self.comparison.is_some();
        self.baseline.clone().filter(|_| pair)
    }

    /// The check that is asked again from this one. It is the earlier one of a
    /// comparison, so that every later check is compared with the same answers.
    /// Against the last one, a model that gets a little worse each time would
    /// never show a change. With another model or other settings it is this one.
    pub(super) fn repeats(&self, current: &Arc<Opened>) -> Arc<Opened> {
        let alike = |cmp: &Comparison| cmp.configuration_changes.is_empty();
        let alike = self.comparison.as_ref().is_some_and(alike);
        self.compared()
            .filter(|base| alike && home::group(&base.entry) == home::group(&current.entry))
            .unwrap_or_else(|| current.clone())
    }

    /// Open the form that asks the questions of a check again. It is the
    /// baseline of this form. Only the run makes it the one of the application.
    pub(super) fn recheck(&mut self, base: Arc<Opened>) -> Result<()> {
        let record = base
            .study()
            .ok_or(t!("Choose a check in the current format to repeat it."))?;
        self.edit_recheck(record);
        let before = self.baseline.replace(base);
        self.replaced.get_or_insert(before);
        self.page = Page::New;
        self.go_on();
        self.update_comparison();
        Ok(())
    }

    /// The form of a schedule that asks the questions of a check every day. An
    /// active schedule stays, and its page says so.
    fn schedule_checks(&mut self, repeated: &Arc<Opened>) {
        self.navigate(Page::Schedule);
        if self.timer.is_some() {
            return;
        }
        let known = self.baseline.as_ref().map(|b| &b.entry.id);
        if known != Some(&repeated.entry.id) {
            let path = self.file_of(&repeated.entry).to_owned();
            if let Err(e) = self.perform(Action::Pin(path)) {
                self.fail(&*e);
                return;
            }
            // Which check is repeated is the first thing on this page.
            self.status.take_if(|(_, error)| !*error);
        }
        self.every = "24h".into();
    }

    /// The first tab, a page of its own with a short strip above one column.
    pub(super) fn outcome_page(&mut self, ui: &mut Ui, current: &Arc<Opened>, view: &View) {
        self.tab_keys(ui);
        self.outcome_header(ui, current);
        let salt = ("outcome", view.key.clone());
        shell::scroll_page(ui, salt, COLUMN, |ui| self.outcome_tab(ui, view));
    }

    /// The strip above the result: the model, and what can be done next.
    fn outcome_header(&mut self, ui: &mut Ui, current: &Arc<Opened>) {
        let name = model_name(&current.entry).to_owned();
        let line = match current.study() {
            Some(record) => {
                let asked = questions_asked(&record.run().plan);
                let asked = plural!(asked, "1 question", "{n} questions");
                format!("{asked}  ·  {}", when(current.entry.time_ms))
            }
            None => when(current.entry.time_ms),
        };
        let mut back = false;
        let mut again = false;
        let mut chosen = None;
        ui.add_space(space::M);
        let area = ui.available_rect_before_wrap();
        let edges = Edges::column(ui, COLUMN);
        let mut row = Rect::from_min_size(area.min, vec2(area.width(), 62.));
        row.min.x += edges.left;
        row.max.x -= edges.right;
        let mut strip = ui.new_child(egui::UiBuilder::new().max_rect(row).id_salt("result-bar"));
        let strip = &mut strip;
        let (_, more) = egui::Sides::new().height(62.).shrink_left().show(
            strip,
            |ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.;
                    // Set out by its own padding, so it lines up with the name.
                    let mut room = ui.available_rect_before_wrap();
                    room.min.x -= 9.;
                    let room = egui::UiBuilder::new().max_rect(room).id_salt("back");
                    let mut out = ui.new_child(room);
                    let link = Push::new(Look::Quiet, t!("Your models"))
                        .icon(Icon::Back)
                        .height(24.)
                        .show(&mut out)
                        .about(&out, Topic::Home);
                    back = link.clicked();
                    ui.allocate_space(link.rect.size() - vec2(9., 0.));
                    let c = colors(ui);
                    let title = truncated(
                        ui,
                        &name,
                        semibold(size::TITLE),
                        c.ink,
                        ui.available_width(),
                    );
                    let (rect, shown) = ui.allocate_exact_size(title.size(), Sense::hover());
                    shown.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, &name));
                    ui.painter().galley(rect.min, title, c.ink);
                    shown.about(ui, Topic::Result).on_hover_text(&name);
                    let details = truncated(
                        ui,
                        &line,
                        regular(size::SMALL),
                        c.muted,
                        ui.available_width(),
                    );
                    ui.label(words(details.text(), Weight::Regular, size::SMALL, c.muted));
                });
            },
            |ui| {
                ui.spacing_mut().item_spacing.x = 7.;
                let more = Push::new(Look::Secondary, t!("More" as menu))
                    .height(CONTROL + 2.)
                    .show(ui)
                    .about(ui, Topic::Result);
                guide::mark(ui, Anchor::More, more.rect);
                if current.study().is_some() {
                    let button = primary(ui, t!("Check again")).about(ui, Topic::Recheck);
                    guide::mark(ui, Anchor::Recheck, button.rect);
                    again = button
                        .on_hover_text(t!("Ask the same questions again and compare the answers."))
                        .clicked();
                }
                more
            },
        );
        let mut report = (self.redact, self.include_history);
        egui::Popup::menu(&more).show(|ui| chosen = self.more_menu(ui, current));
        let exporting = Id::unique("export from the result");
        let mut open = ui.data(|d| d.get_temp::<bool>(exporting)).unwrap_or(false);
        if matches!(chosen, Some(More::Export)) {
            open = true;
        }
        let mut wanted = false;
        egui::Popup::from_response(&more)
            .id(exporting.with("popup"))
            .open_bool(&mut open)
            .align(egui::RectAlign::BOTTOM_END)
            .gap(6.)
            .close_behavior(if matches!(chosen, Some(More::Export)) {
                // The click that opened it is outside of it too.
                egui::PopupCloseBehavior::IgnoreClicks
            } else {
                egui::PopupCloseBehavior::CloseOnClickOutside
            })
            .show(|ui| {
                egui::Frame::new().inner_margin(10).show(ui, |ui| {
                    ui.set_width(360.);
                    ui.with_layout(Layout::top_down(Align::Min), |ui| {
                        wanted = self.export_controls(ui, &mut report);
                    });
                });
            });
        ui.data_mut(|d| d.insert_temp(exporting, open && !wanted));
        (self.redact, self.include_history) = report;
        ui.advance_cursor_after_rect(Rect::from_min_size(area.min, vec2(area.width(), 70.)));
        if back {
            visits::returned(ui);
            self.navigate(Page::Home);
        } else if again {
            self.action = Some(Action::Recheck);
        } else if wanted {
            self.action = Some(Action::Dialog(Picker::Export));
        } else if let Some(chosen) = chosen {
            self.more_chosen(chosen, current);
        }
    }

    /// Everything else that a result can be used for.
    fn more_menu(&self, ui: &mut Ui, current: &Arc<Opened>) -> Option<More> {
        let c = colors(ui);
        let repeatable = current.study().is_some();
        let groups: [Vec<(More, &str, Topic)>; 4] = [
            vec![
                (More::Daily, t!("Check every day"), Topic::Schedule),
                (More::Questions, t!("Change the questions"), Topic::Editor),
                (More::Model, t!("Try another model"), Topic::NewSnapshot),
            ],
            vec![
                (More::Share, t!("Share an image"), Topic::Share),
                (More::Export, t!("Export a report"), Topic::Export),
            ],
            vec![
                (More::Statistics, t!("Statistics"), Topic::Results),
                (More::Answers, t!("All answers"), Topic::Answers),
                (More::Details, t!("Technical details"), Topic::Record),
                (More::Earlier, t!("Earlier checks"), Topic::Snapshots),
            ],
            vec![(More::Delete, t!("Delete model…"), Topic::Delete)],
        ];
        let widest = groups.iter().flatten().map(|(_, name, _)| {
            truncated(ui, name, medium(size::BODY), c.ink, f32::INFINITY)
                .size()
                .x
        });
        ui.set_width((widest.fold(0., f32::max) + 28.).max(190.));
        ui.spacing_mut().item_spacing.y = 1.;
        let mut chosen = None;
        for (i, group) in groups.into_iter().enumerate() {
            if i > 0 {
                shell::separate(ui);
            }
            for (what, name, topic) in group {
                let works = match what {
                    More::Daily | More::Questions | More::Model => repeatable,
                    More::Share => self.sharable(),
                    // The example and a file from elsewhere have no row.
                    More::Delete => self.in_history(&current.entry.id),
                    _ => true,
                };
                let item = ui.add_enabled_ui(works, |ui| menu_item(ui, name, ""));
                if item.inner.about(ui, topic).clicked() {
                    chosen = Some(what);
                    ui.close();
                }
            }
        }
        help::page(ui, ui.min_rect(), Topic::Result);
        chosen
    }

    fn more_chosen(&mut self, chosen: More, current: &Arc<Opened>) {
        match chosen {
            More::Daily => self.schedule_checks(&self.repeats(current)),
            More::Questions => self.change_questions(current),
            More::Model => self.another_model(current),
            More::Share => self.action = Some(Action::Share),
            More::Export => {}
            More::Statistics => self.reading.tab = Tab::Statistics,
            More::Answers => self.read(None, None),
            More::Details => self.reading.tab = Tab::Details,
            More::Earlier => {
                let model = model_name(&current.entry).to_owned();
                self.navigate(Page::Snapshots);
                self.search = model;
            }
            More::Delete => {
                self.action = Some(Action::AskToDelete(current.entry.id.clone()));
            }
        }
    }

    /// The finding, what it rests on, and the questions behind it.
    fn outcome_tab(&mut self, ui: &mut Ui, view: &View) {
        let Some(current) = self.current.clone() else {
            return;
        };
        let Some(record) = current.study() else {
            return;
        };
        let base = self.compared();
        let cmp = self.comparison.take();
        let outcome = Outcome::of(view, cmp.as_ref().filter(|_| view.pair()));
        let sides = Sides {
            before: base.as_deref(),
            now: &current,
        };
        let earlier = base.as_ref().map(|b| model_name(&b.entry));
        let other = earlier.filter(|name| *name != model_name(&current.entry));
        ui.spacing_mut().item_spacing.y = space::M;
        ui.add_space(space::S);
        guide::around(ui, Anchor::Headline, |ui| {
            help::about(ui, Topic::Result, |ui| {
                ui.spacing_mut().item_spacing.y = 6.;
                let ink = match outcome.finding {
                    Finding::Worse | Finding::Better => outcome.tone().ink(colors(ui)),
                    _ => colors(ui).ink,
                };
                let title = outcome.headline(other);
                ui.label(words(title, Weight::Display, size::DISPLAY, ink));
                let sentence = outcome.sentence(other);
                let ink = colors(ui).secondary;
                ui.label(words(sentence, Weight::Regular, size::HEADING, ink));
            });
        });
        if outcome.total > 0 {
            guide::around(ui, Anchor::Scores, |ui| {
                help::about(ui, Topic::Result, |ui| bars(ui, &outcome, &sides));
            });
        }
        if let Some(chance) = outcome.chance() {
            guide::around(ui, Anchor::Certainty, |ui| {
                help::about(ui, Topic::Certainty, |ui| {
                    ui.spacing_mut().item_spacing.y = 2.;
                    let name = match outcome.finding {
                        Finding::Worse | Finding::Better => t!("Can it be chance?"),
                        _ => t!("Why no clear change?"),
                    };
                    if outcome.finding == Finding::Untested {
                        hint(ui, chance);
                        return;
                    }
                    headed(ui, name, Topic::Certainty);
                    hint(ui, chance);
                });
            });
        }
        self.outcome_notes(ui, &outcome, &sides, cmp.as_ref());
        self.comparison = cmp;
        if self.page == Page::Inspect && self.has_earlier(&current) {
            let mut compare = false;
            help::about(ui, Topic::Compare, |ui| {
                overview::flowing(ui, 18., |ui| {
                    let text = t!("There is an earlier check with these questions.");
                    let ink = colors(ui).secondary;
                    ui.label(words(text, Weight::Regular, size::BODY, ink));
                    compare = link(ui, t!("Compare with it")).clicked();
                });
            });
            if compare {
                let file = self.file_of(&current.entry).to_owned();
                self.action = Some(Action::Result(file));
            }
        }
        ui.add_space(space::XS);
        guide::around(ui, Anchor::Answers, |ui| {
            self.outcome_groups(ui, view, record, &sides, outcome.several);
        });
    }

    /// Open the question that the list begins with, for the tour.
    pub(super) fn open_first_question(&mut self) {
        let Some(view) = self.view() else {
            return;
        };
        let rows = view.rows.iter().filter(|row| row.track == Track::Replay);
        let place = |row: &&Row| {
            let group = Group::of(row, view.pair());
            let mut order = Group::all(view.pair()).iter();
            order.position(|known| *known == group)
        };
        // The first of those that are as good.
        if let Some(row) = rows.min_by_key(place) {
            let answers = &mut self.reading.shown.answers;
            answers.insert((row.id.clone(), row.attempt));
        }
    }

    /// Whether the check on the screen could be compared with one before it.
    /// That takes two files, so it is found out once.
    fn has_earlier(&mut self, current: &Opened) -> bool {
        if self.reading.earlier.is_none() {
            self.reading.earlier = Some(self.earlier(current).is_some());
        }
        self.reading.earlier == Some(true)
    }

    /// What can mislead a reader of the finding, and nothing else.
    fn outcome_notes(
        &mut self,
        ui: &mut Ui,
        outcome: &Outcome,
        sides: &Sides,
        cmp: Option<&Comparison>,
    ) {
        if outcome.waiting > 0 {
            let text = plural!(
                outcome.waiting,
                "1 answer waits for your judgment and is not counted.",
                "{n} answers wait for your judgment and are not counted."
            );
            let judge = plural!(outcome.waiting, "Judge 1 answer", "Judge {n} answers");
            let mut go = false;
            callout_with(ui, Tone::Warn, &text, |ui| {
                go = secondary(ui, &judge)
                    .about(ui, Topic::HumanReview)
                    .clicked();
            });
            if go {
                self.read(Some(Filter::Waiting), None);
            }
        }
        let missing = outcome.left_out.saturating_sub(outcome.waiting);
        if missing > 0 {
            let text = plural!(
                missing,
                "1 answer is missing or has no grade that can be compared. It is not counted, so the result can be off.",
                "{n} answers are missing or have no grade that can be compared. They are not counted, so the result can be off."
            );
            help::about(ui, Topic::Coverage, |ui| callout(ui, Tone::Warn, &text));
        }
        if outcome.format > 0 {
            // A model that only writes its answers in another way is not worse
            // at finding them.
            let text = match sides.before {
                Some(_) => plural!(
                    outcome.format,
                    "1 answer is wrong now only for the format. Its content is right.",
                    "{n} answers are wrong now only for the format. Their content is right."
                ),
                None => plural!(
                    outcome.format,
                    "1 answer is wrong only for the format. Its content is right.",
                    "{n} answers are wrong only for the format. Their content is right."
                ),
            };
            help::about(ui, Topic::WrongFormat, |ui| overview::bullet(ui, &text));
        }
        let mut notes = Vec::new();
        let simulated = |o: &Opened| o.entry.simulated;
        if simulated(sides.now) || sides.before.is_some_and(simulated) {
            notes.push(
                t!("Example with made-up answers. It does not measure a real model.").to_owned(),
            );
        }
        if matches!(outcome.finding, Finding::Worse | Finding::Better) && sides.before.is_some() {
            notes.push(
                t!("One result does not prove a lasting change. Check again to confirm it.").into(),
            );
        }
        for note in notes {
            help::about(ui, Topic::Conclude, |ui| overview::bullet(ui, &note));
        }
        for clue in cmp.map(overview::clues).unwrap_or_default() {
            help::about(ui, Topic::Clues, |ui| overview::bullet(ui, &clue));
        }
        let changed = cmp.map_or(0, |cmp| cmp.other_changes);
        if changed > 0 && sides.before.is_some() {
            let text = plural!(
                changed,
                "1 setting was different in the check before.",
                "{n} settings were different in the check before."
            );
            let mut follow = false;
            help::about(ui, Topic::Configuration, |ui| {
                overview::flowing(ui, 18., |ui| {
                    ui.label(words(
                        text,
                        Weight::Regular,
                        size::BODY,
                        colors(ui).secondary,
                    ));
                    follow = link(ui, t!("View settings")).clicked();
                });
            });
            if follow {
                self.reading.tab = Tab::Details;
            }
        }
    }

    fn outcome_groups(
        &mut self,
        ui: &mut Ui,
        view: &View,
        record: &Record,
        sides: &Sides,
        several: bool,
    ) {
        let pair = view.pair();
        let rows = view.rows.iter().filter(|row| row.track == Track::Replay);
        let mut found: Vec<(Group, Vec<&Row>)> = Group::all(pair)
            .iter()
            .map(|group| (*group, Vec::new()))
            .collect();
        for row in rows {
            let group = Group::of(row, pair);
            if let Some((_, rows)) = found.iter_mut().find(|(known, _)| *known == group) {
                rows.push(row);
            }
        }
        found.retain(|(_, rows)| !rows.is_empty());
        let rest: usize = found
            .iter()
            .filter(|(group, _)| !group.leads())
            .map(|(_, rows)| rows.len())
            .sum();
        let leading = found.iter().any(|(group, _)| group.leads());
        let mut shown = std::mem::take(&mut self.reading.shown);
        let mut why = None;
        let list_group = |ui: &mut Ui, group: Group, rows: &[&Row], shown: &mut Shown| {
            heading(ui, group.title(rows.len(), several));
            let most = match shown.whole.contains(&group) {
                true => rows.len(),
                // A button for a single one more would take as much room.
                false if rows.len() <= FEW + 1 => rows.len(),
                false => FEW,
            };
            let mut why = None;
            list(ui, |ui| {
                for (i, row) in rows[..most].iter().enumerate() {
                    if i > 0 {
                        list_divider(ui);
                    }
                    if question_row(ui, row, group, record, sides, &mut shown.answers) {
                        why = Some((row.id.clone(), row.attempt));
                    }
                }
            });
            if most < rows.len() {
                let name = plural!(rows.len() - most, "Show 1 more", "Show {n} more");
                let more = ui.push_id(group, |ui| quiet(ui, &name)).inner;
                if more.about(ui, Topic::Answers).clicked() {
                    shown.whole.push(group);
                }
            }
            ui.add_space(space::S);
            why
        };
        for (group, rows) in found.iter().filter(|(group, _)| group.leads()) {
            why = why.or(list_group(ui, *group, rows, &mut shown));
        }
        if rest > 0 {
            if leading {
                let name = match shown.rest {
                    true => t!("Show less").to_owned(),
                    false if several => {
                        plural!(rest, "Show the other answer", "Show the other {n} answers")
                    }
                    false => {
                        plural!(
                            rest,
                            "Show the other question",
                            "Show the other {n} questions"
                        )
                    }
                };
                let toggle = secondary(ui, &name).about(ui, Topic::Answers);
                if toggle.clicked() {
                    shown.rest = !shown.rest;
                }
            }
            if shown.rest || !leading {
                ui.add_space(space::XS);
                for (group, rows) in found.iter().filter(|(group, _)| !group.leads()) {
                    why = why.or(list_group(ui, *group, rows, &mut shown));
                }
            }
        }
        self.reading.shown = shown;
        let fresh = view.rows.iter().filter(|row| row.track == Track::Fresh);
        let fresh = fresh.count();
        if fresh > 0 {
            let mut follow = false;
            help::about(ui, Topic::FreshScore, |ui| {
                overview::flowing(ui, 18., |ui| {
                    let text = plural!(
                        fresh,
                        "The check also asked 1 question that is new each time.",
                        "The check also asked {n} questions that are new each time."
                    );
                    small(ui, text);
                    follow = link(ui, t!("View statistics")).clicked();
                });
            });
            if follow {
                self.reading.tab = Tab::Statistics;
            }
        }
        if let Some(answer) = why {
            self.read(Some(Filter::All), Some(answer));
        }
    }
}

/// An entry of the menu beside a result.
#[derive(Clone, Copy, PartialEq, Eq)]
enum More {
    Daily,
    Questions,
    Model,
    Share,
    Export,
    Statistics,
    Answers,
    Details,
    Earlier,
    Delete,
}

/// How many answers were right, one bar for each check.
fn bars(ui: &mut Ui, outcome: &Outcome, sides: &Sides) {
    let c = colors(ui);
    let tint = match outcome.finding {
        Finding::Worse => c.bad,
        Finding::Better => c.good,
        _ => c.accent,
    };
    let day = |opened: &Opened| when_short(opened.entry.time_ms);
    let mut rows = Vec::new();
    if let (Some(count), Some(base)) = (outcome.before, sides.before) {
        rows.push(Bar::new(t!("Before"), day(base), count, c.control));
    }
    let name = t!("Now" as check);
    rows.push(Bar::new(name, day(sides.now), outcome.now, tint));
    bar_rows(ui, &rows, outcome.total);
}

/// The right answers of one check.
pub(super) struct Bar {
    name: &'static str,
    date: String,
    right: usize,
    tint: Color32,
}

impl Bar {
    pub fn new(name: &'static str, date: impl Into<String>, right: usize, tint: Color32) -> Self {
        Self {
            name,
            date: date.into(),
            right,
            tint,
        }
    }
}

/// Bars of the same length for the same count, each with its name and its number.
pub(super) fn bar_rows(ui: &mut Ui, rows: &[Bar], total: usize) {
    let c = colors(ui);
    let width = ui.available_width();
    let count = |n: usize| t!("{right} of {total}", right = n, total);
    let names = rows.iter().map(|row| {
        let name = text_width(ui, row.name, semibold(size::BODY));
        name.max(text_width(ui, &row.date, regular(size::SMALL)))
    });
    let names = names.fold(0., f32::max) + 18.;
    let counts = rows
        .iter()
        .map(|row| text_width(ui, &count(row.right), semibold(size::HEADING)));
    let counts = counts.fold(0., f32::max) + 14.;
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 10.;
        for row in rows {
            let dated = !row.date.is_empty();
            let height = if dated { 36. } else { 24. };
            let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
            let text = count(row.right);
            let said = [row.name, &row.date, &text];
            let said: Vec<&str> = said.into_iter().filter(|part| !part.is_empty()).collect();
            let said = said.join(", ");
            response.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, &said));
            let painter = ui.painter();
            let level = if dated {
                rect.top() + 9.
            } else {
                rect.center().y
            };
            for (text, font, ink, y) in [
                (row.name, semibold(size::BODY), c.ink, level),
                (&row.date, regular(size::SMALL), c.muted, rect.top() + 27.),
            ] {
                let at = pos2(rect.left(), y);
                painter.text(at, egui::Align2::LEFT_CENTER, text, font, ink);
            }
            let track = Rect::from_x_y_ranges(
                rect.left() + names..=rect.right() - counts,
                rect.center().y - 9.0..=rect.center().y + 9.,
            );
            painter.rect_filled(track, 5, c.pressed);
            let mut bar = track;
            bar.set_width(track.width() * row.right as f32 / total.max(1) as f32);
            painter.rect_filled(bar, 5, row.tint);
            let text = figures(ui, &text, &semibold(size::HEADING), c.ink);
            let at = rect.right_center() - vec2(text.size().x, text.size().y / 2.);
            ui.painter().galley(at, text, c.ink);
        }
    });
}

/// One question, which opens to its answers. True for the reasons behind them.
fn question_row(
    ui: &mut Ui,
    row: &Row,
    group: Group,
    record: &Record,
    sides: &Sides,
    open: &mut BTreeSet<(String, u8)>,
) -> bool {
    let key = (row.id.clone(), row.attempt);
    let id = Id::unique(("outcome row", &record.run().created_ms, &key));
    let is_open = open.contains(&key);
    let name = match row.attempt {
        1 if record.run().plan.repeats == 1 => answers::question_name(row),
        attempt => format!(
            "{} · {}",
            answers::question_name(row),
            t!("attempt {attempt}", attempt)
        ),
    };
    let format = row.note == Some(Note::FormatOnly);
    let toggled = widgets::row(ui, id, &name, |ui| {
        let c = colors(ui);
        sign(ui, row, group);
        egui::Sides::new().shrink_left().truncate().show(
            ui,
            |ui| ui.label(words(&name, Weight::Medium, size::BODY, c.ink)),
            |ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(12., 18.), Sense::hover());
                let openness = ui.ctx().animate_bool_with_time(
                    id.with("open"),
                    is_open,
                    ui.style().animation_time,
                );
                icons::chevron(ui.painter(), rect.center(), openness, c.muted);
                small(ui, if is_open { t!("Close") } else { t!("View") });
                if format {
                    ui.add_space(space::S);
                    small(ui, answers::noted(Note::FormatOnly));
                }
            },
        );
    })
    .about(ui, Topic::Answers)
    .on_hover_cursor(egui::CursorIcon::PointingHand)
    .clicked();
    if toggled && !open.remove(&key) {
        open.insert(key);
    }
    if !is_open {
        return false;
    }
    let mut why = false;
    let body = |ui: &mut Ui| {
        let Ok((task, now)) = record.run().find(&row.id, row.attempt) else {
            return;
        };
        ui.spacing_mut().item_spacing.y = space::M;
        passage(ui, id.with("question"), t!("Question"), &task.prompt, None);
        let reference = authored(&task.reference);
        if !reference.trim().is_empty() {
            let name = t!("Right answer");
            passage(ui, id.with("reference"), name, &reference, None);
        }
        let earlier = sides.before.and_then(Opened::study);
        let earlier = earlier.and_then(|r| r.run().find(&row.id, row.attempt).ok());
        let verdict = |score: Option<f64>| match score {
            Some(score) if right(score) => t!("right" as answer),
            Some(score) if score > 0. => t!("partly right" as answer),
            Some(_) => t!("wrong" as answer),
            None => t!("no grade" as answer),
        };
        let mut boxes = Vec::new();
        if let Some((_, before)) = earlier {
            let name = t!("Before: {verdict}", verdict = verdict(row.before));
            boxes.push((name, before));
        }
        let last = match format {
            true => t!("wrong, only for the format" as answer),
            false => verdict(row.after),
        };
        let name = match boxes.is_empty() {
            true => t!("Its answer: {verdict}", verdict = last),
            false => t!("Now: {verdict}", verdict = last),
        };
        boxes.push((name, now));
        let across = if ui.available_width() >= 520. {
            boxes.len()
        } else {
            1
        };
        for (at, pair) in boxes.chunks(across).enumerate() {
            beside(ui, across, 16., |ui, i| {
                let (name, observation) = &pair[i];
                match observation.response.raw.as_deref() {
                    Some(raw) => {
                        let names = (&**name, t!("Model response"));
                        passage_of(ui, id.with(("answer", at, i)), names, raw, None);
                    }
                    None => {
                        caption(ui, name);
                        hint(ui, say(observation.response.status.label()));
                    }
                }
            });
        }
        ui.horizontal(|ui| {
            let name = match row.after {
                Some(score) if right(score) => t!("Why it counts as right"),
                Some(_) => t!("Why it counts as wrong"),
                None => t!("Why it has no grade"),
            };
            why = ui
                .push_id(id.with("why"), |ui| link(ui, name))
                .inner
                .about(ui, Topic::Grading)
                .clicked();
        });
    };
    let drawn = ui.scope(|ui| list_detail(ui, body));
    help::explains(ui, drawn.response.rect, Topic::Evidence);
    guide::mark(ui, Anchor::Evidence, drawn.response.rect);
    why
}

/// Right or wrong now, whatever it was before.
fn sign(ui: &mut Ui, row: &Row, group: Group) {
    let c = colors(ui);
    let (rect, response) = ui.allocate_exact_size(vec2(18., 18.), Sense::hover());
    let (icon, ink, soft, meaning) = match group {
        Group::Gained | Group::StillRight | Group::Right => {
            (Icon::Check, c.good, c.good_soft, t!("Right" as answer))
        }
        Group::Lost | Group::StillWrong | Group::Wrong => {
            (Icon::Cross, c.bad, c.bad_soft, t!("Wrong" as answer))
        }
        Group::Uncounted => (Icon::Dash, c.warn, c.warn_soft, t!("Not counted" as answer)),
    };
    let painter = ui.painter();
    painter.circle_filled(rect.center(), 9., soft);
    icons::paint_at(painter, rect.center(), 11., icon, ink);
    let detail = row.note.map(answers::noted);
    let text = match detail {
        Some(detail) => format!("{meaning}. {detail}"),
        None => meaning.to_owned(),
    };
    response.on_hover_text(text);
}
