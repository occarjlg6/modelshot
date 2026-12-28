//! The results workspace. The first tab has the finding and the questions, with
//! a header of its own (`outcome.rs`). The others share one header with the
//! identity and actions of what is open: Statistics has the scores and how sure
//! they are, Answers holds the evidence, and the last tab the numbers.
//!
//! All numbers come from `modelshot_core::analysis`. Nothing here computes a
//! score.
use super::*;
use crate::guide::{self, Anchor};
use crate::icons::{self, Icon};
use eframe::egui::{
    self, Align, Id, IntoAtoms, Layout, Margin, Rect, Response, Role, Sense, Ui, WidgetInfo, pos2,
    vec2,
};
use modelshot_core::{bench::Plan, study::Diagnostic};
use modelshot_engine::storage::utc;
use modelshot_engine::told::rubrics;
use modelshot_engine::view::{Filter, Row, View};

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Tab {
    #[default]
    Result,
    Statistics,
    Answers,
    Details,
}

/// What the reader has open. Presentation state only, never saved.
#[derive(Default)]
pub(super) struct Reading {
    pub tab: Tab,
    /// `None` until the reader picks one, so the most useful list opens first.
    pub filter: Option<Filter>,
    /// Task and attempt of the answer on screen.
    pub selected: Option<(String, u8)>,
    /// Bring the selection into view in the list on the next frame.
    pub reveal: bool,
    /// What is open in the list of questions of the result.
    pub shown: outcome::Shown,
    /// Whether there is a check before the one on the screen to compare with.
    pub earlier: Option<bool>,
    /// The panel with both snapshots of a comparison is open.
    pub choosing: bool,
    /// Whether the header has room for the names and times of both snapshots.
    pub both_named: bool,
    view: Option<Arc<View>>,
    pub difference: Option<(String, Arc<modelshot_engine::diff::Diff>)>,
    /// What a second look found in the answers on screen, the earlier first.
    pub second_look: Option<(String, [Option<Diagnostic>; 2])>,
}

impl Reading {
    /// Forget choices that belong to the previous pair of snapshots.
    pub fn restart(&mut self) {
        self.filter = None;
        self.selected = None;
        self.shown = Default::default();
        self.earlier = None;
        self.view = None;
        self.difference = None;
        self.second_look = None;
    }

    pub fn open(&mut self, filter: Option<Filter>, selected: Option<(String, u8)>) {
        self.tab = Tab::Answers;
        self.filter = filter;
        self.reveal = selected.is_some();
        self.selected = selected;
    }
}

/// The minute of a snapshot, as exact as it takes to tell it from the others
/// of that minute with the same names. A review can be saved in the same
/// second as its answers, and then only the ID is left.
pub(super) fn told_apart<'a>(
    minute: String,
    entry: &Entry,
    alike: impl Iterator<Item = &'a Entry>,
) -> String {
    let mut alike = alike.peekable();
    if alike.peek().is_none() {
        return minute;
    }
    let time = to_the_second(&minute, entry.time_ms);
    if alike.any(|other| other.time_ms / 1000 == entry.time_ms / 1000) {
        return format!("{time}  ·  {}", entry.short());
    }
    time
}

impl App {
    /// Go to a list of answers, or to one of them. A search typed earlier
    /// must not hide what was asked for.
    pub(super) fn read(&mut self, filter: Option<Filter>, selected: Option<(String, u8)>) {
        self.filter.clear();
        self.reading.open(filter, selected);
    }

    /// Show the snapshot that a review was saved to, where the reviewer left
    /// the last one. When its answer has left the list, the next one opens.
    pub(super) fn resume(&mut self, saved: Arc<Opened>, (task, attempt): (String, u8)) {
        let alone = self.page == Page::Inspect;
        let judged = |row: &&Row| (&row.id, row.attempt) == (&task, attempt);
        let filter = self.view().and_then(|view| {
            // The list may still show the filter that it opened with. From a
            // comparison only the answers that wait go on.
            let waited = view.rows.iter().find(judged).is_some_and(|r| r.waiting);
            if alone {
                Some(self.shown_filter(&view))
            } else {
                waited.then_some(Filter::Ungraded)
            }
        });
        let search = std::mem::take(&mut self.filter);
        if let Some(before) = &self.current {
            self.visits.reviewed(&before.entry.id, &saved);
        }
        self.set_current(saved);
        self.filter = search;
        self.reading.open(filter.or(Some(Filter::All)), None);
        let Some(view) = self.view() else { return };
        let at = view.rows.iter().find(judged).map(|row| row.index);
        let filter = self.shown_filter(&view);
        let shown = view.listed(filter, &self.filter);
        // Nobody has to judge a program that did not run, for example.
        let mut waiting = shown.iter().filter(|row| row.waiting);
        let waiting = (filter == Filter::Ungraded).then(|| {
            let first = waiting.clone().next();
            waiting.find(|row| Some(row.index) >= at).or(first)
        });
        let next = waiting
            .flatten()
            .or_else(|| shown.iter().find(|row| Some(row.index) >= at))
            .or(shown.last());
        self.reading.selected = next.map(|row| (row.id.clone(), row.attempt));
        self.reading.reveal = true;
    }

    /// Everything the open snapshot, or pair, shows about its answers.
    pub(super) fn view(&mut self) -> Option<Arc<View>> {
        let current = self.current.clone()?;
        let latest = current.study()?;
        let baseline = self
            .baseline
            .clone()
            .filter(|_| self.page == Page::Compare && self.comparison.is_some());
        let base = baseline.as_deref().and_then(Opened::study);
        let key = (base.map(|r| r.id().to_owned()), latest.id().to_owned());
        if let Some(view) = &self.reading.view
            && view.key == key
        {
            return Some(view.clone());
        }
        let view = Arc::new(View::new(base, latest));
        self.reading.view = Some(view.clone());
        Some(view)
    }

    pub(super) fn results(&mut self, ui: &mut Ui) {
        let Some(current) = self.current.clone() else {
            shell::scroll_page(ui, "results-empty", PAGE_WIDTH, |ui| {
                if self.page == Page::Compare {
                    self.choose_page(ui);
                } else {
                    empty(
                        ui,
                        Icon::Snapshots,
                        t!("No snapshot is open"),
                        &t!(
                            "Choose one in {snapshots}, or open a snapshot file from {tools}.",
                            snapshots = t!("Snapshots"),
                            tools = t!("Tools")
                        ),
                    );
                    let show = |ui: &mut Ui| way_out(ui, t!("Show snapshots"));
                    if help::about(ui, Topic::Snapshots, show) {
                        self.navigate(Page::Snapshots);
                    }
                }
            });
            return;
        };
        let comparing = self.page == Page::Compare;
        let ready = !comparing || self.comparison.is_some();
        let view = if ready { self.view() } else { None };
        if let Some(view) = view.as_ref().filter(|_| self.reading.tab == Tab::Result) {
            self.outcome_page(ui, &current, view);
            return;
        }
        // The header and every tab share the same edges at any width.
        let mut area = ui.available_rect_before_wrap();
        let edge = inset(area.width() - 2. * PAGE_MARGIN, RESULTS_WIDTH);
        area = area.shrink2(vec2(edge, 0.));
        let header = egui::UiBuilder::new().max_rect(area);
        ui.scope_builder(header, |ui| {
            self.results_header(ui, &current, view.as_deref())
        });
        let bottom = ui.cursor().min.y;
        ui.painter().hline(
            ui.max_rect().x_range(),
            bottom - 0.5,
            egui::Stroke::new(1.0_f32, colors(ui).line),
        );
        // Buttons in the header may have moved on to another page.
        if comparing != (self.page == Page::Compare) {
            return;
        }
        let Some(view) = view else {
            shell::scroll_page(
                ui,
                ("results-other", &current.entry.id),
                RESULTS_WIDTH,
                |ui| {
                    ui.set_max_width(PAGE_WIDTH.min(ui.available_width()));
                    if comparing {
                        self.choose_page(ui);
                    } else {
                        self.legacy(ui, &current);
                    }
                },
            );
            return;
        };
        self.tab_keys(ui);
        let salt = (self.reading.tab as u8, view.key.clone());
        match self.reading.tab {
            // Its page was drawn above.
            Tab::Result => {}
            Tab::Statistics => {
                shell::scroll_page(ui, salt, RESULTS_WIDTH, |ui| self.overview(ui, &view));
            }
            Tab::Answers => {
                let mut area = area;
                area.min.y = bottom;
                let workspace = egui::UiBuilder::new().max_rect(area);
                ui.scope_builder(workspace, |ui| self.answers_tab(ui, &view));
            }
            Tab::Details => {
                shell::scroll_page(ui, salt, RESULTS_WIDTH, |ui| self.details_tab(ui, &current));
            }
        }
    }

    /// A dialog, list or menu above the page owns the keyboard.
    pub(super) fn occupied(&self, ctx: &egui::Context) -> bool {
        self.review.is_some()
            || self.picker.is_some()
            || self.shell.covers()
            || self.book_covers(ctx)
            || self.reading.choosing
            || egui::Popup::is_any_open(ctx)
    }

    /// 1 to 4 open the tabs unless something is being typed.
    pub(super) fn tab_keys(&mut self, ui: &Ui) {
        let ctx = ui.ctx();
        if self.occupied(ctx) || ctx.text_edit_focused() {
            return;
        }
        for (key, tab) in [
            (egui::Key::Num1, Tab::Result),
            (egui::Key::Num2, Tab::Statistics),
            (egui::Key::Num3, Tab::Answers),
            (egui::Key::Num4, Tab::Details),
        ] {
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, key)) {
                self.reading.tab = tab;
                ctx.request_repaint();
            }
        }
    }

    fn results_header(&mut self, ui: &mut Ui, current: &Arc<Opened>, view: Option<&View>) {
        let comparing = self.page == Page::Compare;
        let frame = Margin {
            left: PAGE_MARGIN as i8,
            right: PAGE_MARGIN as i8,
            top: 13,
            bottom: 0,
        };
        egui::Frame::new().inner_margin(frame).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 2.;
            // What the names and dates leave for the buttons.
            let tagged = if current.entry.gaps() { 80. } else { 0. };
            let room = ui.available_width() - tagged;
            let mut report = (self.redact, self.include_history);
            let mut choosing = self.reading.choosing && comparing;
            let mut title = None;
            let mut both_named = true;
            let (chosen, wanted) = egui::Sides::new().height(42.).shrink_left().show(
                ui,
                |ui| self.identity(ui, current, &mut choosing, &mut title, &mut both_named),
                |ui| self.result_actions(ui, current, &mut report, room),
            );
            (self.redact, self.include_history) = report;
            self.reading.choosing = choosing;
            self.reading.both_named = both_named;
            self.shell.title = title;
            if let Some(action) = chosen.or(wanted) {
                self.action = Some(action);
            }
            egui::Sides::new().height(40.).show(
                ui,
                |ui| {
                    if let Some(view) = view {
                        // Without a change the number would read as no answers.
                        let listed = if view.pair() {
                            Some(view.count(Filter::Changed)).filter(|n| *n > 0)
                        } else {
                            Some(view.rows.len())
                        };
                        let last = if comparing {
                            t!("Analysis")
                        } else {
                            t!("Details")
                        };
                        let choices = [
                            (Tab::Result, t!("Result"), None),
                            (Tab::Statistics, t!("Statistics"), None),
                            (Tab::Answers, t!("Answers"), listed),
                            (Tab::Details, last, None),
                        ];
                        let names = help::about(ui, Topic::Results, |ui| {
                            tabs(ui, &mut self.reading.tab, 40., &choices);
                            ui.min_rect()
                        });
                        // Level with the names, which stand lower than the row.
                        let side = vec2(help::SIDE, help::SIDE);
                        let (_, mut mark) = ui.allocate_space(side);
                        mark =
                            Rect::from_center_size(pos2(mark.center().x, names.center().y), side);
                        help::sign_in(ui, mark, Topic::Results);
                    }
                },
                |ui| {
                    let scope = ui.push_id("scope", |ui| {
                        segmented(
                            ui,
                            &mut self.page,
                            &[
                                (Page::Inspect, t!("This snapshot").into()),
                                (Page::Compare, t!("Compare" as action).into()),
                            ],
                        );
                    });
                    scope.response.about(ui, Topic::Compare);
                },
            );
        });
    }

    /// What is open. In a comparison the name is also the way to change
    /// either snapshot.
    fn identity(
        &self,
        ui: &mut Ui,
        current: &Arc<Opened>,
        choosing: &mut bool,
        title: &mut Option<Id>,
        both_named: &mut bool,
    ) -> Option<Action> {
        let mut action = None;
        let pair = self
            .baseline
            .clone()
            .filter(|_| self.page == Page::Compare && self.comparison.is_some());
        let entries = [Some(current), pair.as_ref()].into_iter().flatten();
        let mut tags = Vec::new();
        if entries.clone().any(|o| o.entry.simulated) {
            let meaning = t!("Scripted answers. They do not measure a real model.");
            tags.push((t!("Simulated" as snapshot), Tone::Neutral, meaning));
        }
        if entries.clone().any(|o| o.entry.gaps()) {
            let meaning = t!("Some planned answers are missing or ungraded.");
            tags.push((t!("Partial" as snapshot), Tone::Warn, meaning));
        } else if entries.clone().any(|o| o.entry.partial()) {
            let meaning = t!(
                "Put together from an interrupted run, with every answer graded. Trends leave it out."
            );
            tags.push((t!("Recovered" as snapshot), Tone::Neutral, meaning));
        }
        // The name and the time get all the room the tags leave.
        let gap = ui.spacing().item_spacing.x;
        let taken = tags.iter().map(|(name, ..)| tag_width(ui, name) + gap);
        let room = ui.available_width() - taken.sum::<f32>();
        let (name, details) = match &pair {
            Some(base) => {
                let (a, b) = (&base.entry, &current.entry);
                let name = if a.model == b.model {
                    model_name(b).to_owned()
                } else {
                    format!("{} → {}", model_name(a), model_name(b))
                };
                let times = vec![
                    t!(
                        "Comparing two snapshots · Baseline: {baseline}  →  This snapshot: {this}",
                        baseline = when(a.time_ms),
                        this = when(b.time_ms)
                    ),
                    t!(
                        "Baseline: {baseline}  →  This snapshot: {this}",
                        baseline = when(a.time_ms),
                        this = when(b.time_ms)
                    ),
                    t!(
                        "Baseline: {baseline}  →  This snapshot: {this}",
                        baseline = when_short(a.time_ms),
                        this = when_short(b.time_ms)
                    ),
                    between(a.time_ms, b.time_ms),
                    t!("Compared with the baseline").into(),
                    t!("Two snapshots").into(),
                ];
                (name, times)
            }
            None => {
                let ms = current.entry.time_ms;
                let provider = provider_name(&current.entry.provider);
                let name = model_name(&current.entry).to_owned();
                let full = format!("{provider}  ·  {}", when(ms));
                (name, vec![full, when(ms), when_short(ms)])
            }
        };
        // Half a time would read as another one, so what stands before it
        // goes first. The tooltip has all of it.
        let fits = |detail: &&String| {
            let font = regular(size::SMALL);
            let whole = truncated(ui, detail, font, egui::Color32::PLACEHOLDER, f32::INFINITY);
            whole.size().x <= room
        };
        let place = details.iter().position(|detail| fits(&detail));
        let detail = place.map_or(details.last(), |place| details.get(place));
        let detail = detail.map_or("", String::as_str);
        *both_named = pair.is_none() || place.is_some_and(|place| place < BOTH_NAMED);
        let topic = if pair.is_some() {
            Topic::Compare
        } else {
            Topic::Results
        };
        let shown = match &pair {
            Some(base) if base.entry.model != current.entry.model => {
                let names = [model_name(&base.entry), model_name(&current.entry)];
                both_names(ui, names, room)
            }
            _ => name.clone(),
        };
        let response = nameplate(ui, (&name, &shown), detail, pair.is_some(), room);
        let response = response.about(ui, topic);
        if let Some(base) = &pair {
            *title = Some(response.id);
            if response.clicked() {
                *choosing = !*choosing;
            }
            // Its lists are popups too, and egui remembers only one popup at
            // a time. So this panel keeps its own state, and a click that
            // closes one of its lists leaves the panel open.
            let closes = if egui::Popup::is_any_open(ui.ctx()) {
                egui::PopupCloseBehavior::IgnoreClicks
            } else {
                egui::PopupCloseBehavior::CloseOnClickOutside
            };
            egui::Popup::from_response(&response)
                .open_bool(choosing)
                .align(egui::RectAlign::BOTTOM_START)
                .gap(4.)
                .close_behavior(closes)
                .show(|ui| {
                    egui::Frame::new().inner_margin(10).show(ui, |ui| {
                        // Room for a model, its benchmark and the whole date.
                        let window = ui.ctx().content_rect().width();
                        ui.set_width(560_f32.min(window - 60.));
                        ui.with_layout(Layout::top_down(Align::Min), |ui| {
                            action = self.choose_pair(ui);
                            help::explains(ui, ui.min_rect(), Topic::Compare);
                        });
                        if action.is_some() {
                            ui.close();
                        }
                    });
                });
            let of = |entry: &Entry| format!("{}  ·  {}", model_name(entry), utc(entry.time_ms));
            response.on_hover_text(format!(
                "{}  {}\n{}  {}\n{}",
                t!("Baseline"),
                of(&base.entry),
                t!("This snapshot"),
                of(&current.entry),
                t!("Select other snapshots.")
            ));
        } else {
            response.on_hover_text(format!("{name}\n{}", utc(current.entry.time_ms)));
        }
        for (name, tone, meaning) in tags {
            tag(ui, name, tone)
                .about(ui, Topic::Tags)
                .on_hover_text(meaning);
        }
        action
    }

    fn result_actions(
        &self,
        ui: &mut Ui,
        current: &Arc<Opened>,
        report: &mut (bool, bool),
        room: f32,
    ) -> Option<Action> {
        let mut action = None;
        let push = |text, icon| match Push::new(Look::Secondary, text) {
            button if room > 800. => button.icon(icon),
            button => button,
        };
        ui.spacing_mut().item_spacing.x = 7.;
        if current.study().is_some() {
            let recheck = push(t!("Recheck" as action), Icon::Recheck)
                .show(ui)
                .about(ui, Topic::Recheck)
                .on_hover_text(t!(
                    "Ask the same questions again and compare the answers with this snapshot."
                ));
            guide::mark(ui, Anchor::Recheck, recheck.rect);
            if recheck.clicked() {
                action = Some(Action::Recheck);
            }
        }
        if self.sharable() {
            let share = if room > 640. {
                push(t!("Share"), Icon::Share).show(ui)
            } else {
                bordered_icon(ui, Icon::Share, t!("Share"))
            };
            let share = share.about(ui, Topic::Share);
            if share
                .on_hover_text(t!("Make an image of this result for a post."))
                .clicked()
            {
                action = Some(Action::Share);
            }
        }
        let legacy_pair = self.baseline.as_ref().is_some_and(|o| o.study().is_none())
            && current.study().is_none();
        if self.page == Page::Inspect || self.comparison.is_some() || legacy_pair {
            let export = push(t!("Export report"), Icon::Export)
                .show(ui)
                .about(ui, Topic::Export);
            // A plain popup, not a menu: menus draw their controls without
            // frames, which would hide the checkboxes.
            egui::Popup::from_toggle_button_response(&export)
                .align(egui::RectAlign::BOTTOM_END)
                .gap(6.)
                .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                .show(|ui| {
                    egui::Frame::new().inner_margin(10).show(ui, |ui| {
                        ui.set_width(360.);
                        ui.with_layout(Layout::top_down(Align::Min), |ui| {
                            if self.export_controls(ui, report) {
                                action = Some(Action::Dialog(Picker::Export));
                            }
                        });
                    });
                });
        }
        let pinned = self
            .baseline
            .as_ref()
            .is_some_and(|b| b.entry.id == current.entry.id);
        if pinned {
            toggle_icon(
                ui,
                Icon::BaselineSet,
                t!("This snapshot is the baseline. New comparisons start from it."),
                true,
            )
            .about(ui, Topic::Baseline);
        } else if icon_button(ui, Icon::Baseline, t!("Pin this snapshot as the baseline"))
            .about(ui, Topic::Baseline)
            .clicked()
        {
            action = Some(Action::Pin(self.file_of(&current.entry).into()));
        }
        action
    }

    /// What goes into a report. True when the reader wants to save it.
    pub(super) fn export_controls(&self, ui: &mut Ui, (redact, history): &mut (bool, bool)) -> bool {
        let comparison = self.page == Page::Compare;
        ui.spacing_mut().item_spacing.y = 9.;
        let name = if comparison {
            t!("Comparison report")
        } else {
            t!("Snapshot report")
        };
        headed(ui, name, Topic::Export);
        segmented(
            ui,
            redact,
            &[
                (false, t!("Full evidence").into()),
                (true, t!("Aggregate only").into()),
            ],
        );
        if *redact {
            callout(
                ui,
                Tone::Neutral,
                t!(
                    "Only aggregate results will be exported. Identity, billing and source text are omitted."
                ),
            );
        } else {
            callout(
                ui,
                Tone::Warn,
                t!(
                    "Full reports contain private prompts, responses, settings and review evidence."
                ),
            );
            let points = self
                .current
                .as_ref()
                .map_or(0, |o| o.entry.trend(&self.history.entries).count());
            ui.add_enabled(
                points > 1,
                egui::Checkbox::new(history, t!("Include history")),
            );
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing.y = 2.;
                hint(
                    ui,
                    if points > 1 {
                        t!("History adds trend values only. It does not add other snapshots’ answers.")
                    } else {
                        t!("There is no history to add yet. It needs two complete snapshots of the same questions and settings. One with a review does not count.")
                    },
                );
            });
        }
        disclosure(ui, "export-selection", t!("Selected snapshots"), |ui| {
            let chosen = |ui: &mut Ui, role: &str, opened: &Opened| {
                let c = colors(ui);
                let entry = &opened.entry;
                let id: String = entry.id.chars().take(10).collect();
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.;
                    line(ui, 18., |ui| {
                        ui.label(words(role, Weight::Regular, size::BODY, c.muted));
                        let name = words(model_name(entry), Weight::Medium, size::BODY, c.ink);
                        ui.add(egui::Label::new(name).truncate());
                    });
                    small(ui, format!("{}  ·  {id}", when(entry.time_ms)));
                });
            };
            if let Some(current) = &self.current {
                if comparison && let Some(base) = &self.baseline {
                    chosen(ui, t!("Before"), base);
                    chosen(ui, t!("After"), current);
                } else {
                    chosen(ui, t!("Snapshot"), current);
                }
            }
        });
        let text = if comparison {
            t!("Export comparison HTML…")
        } else {
            t!("Export snapshot HTML…")
        };
        let wanted = Push::new(Look::Primary, text)
            .height(CONTROL + 2.)
            .width(ui.available_width())
            .show(ui)
            .clicked();
        help::explains(ui, ui.min_rect(), Topic::Export);
        if wanted {
            ui.close();
        }
        wanted
    }

    /// Two saved snapshots, or files from elsewhere.
    fn choose_pair(&self, ui: &mut Ui) -> Option<Action> {
        let c = colors(ui);
        let mut action = None;
        ui.spacing_mut().item_spacing.y = 6.;
        for (i, (role, item)) in [
            (t!("Baseline"), &self.baseline),
            (t!("This snapshot"), &self.current),
        ]
        .into_iter()
        .enumerate()
        {
            if i > 0 {
                ui.add_space(space::S);
            }
            caption(ui, role);
            ui.horizontal(|ui| {
                // Two pieces, because only the first one is shortened. The
                // time that tells two runs of one model apart always stays.
                // Only runs of the same questions can be compared.
                let name = |e: &Entry| match &e.benchmark {
                    Some(name) => {
                        format!("{}  ·  {}", model_name(e), editor::benchmark_label(name))
                    }
                    None => model_name(e).to_owned(),
                };
                let moment = |e: &Entry| {
                    let alike = self.history.entries.iter().filter(|o| {
                        o.time_ms / 60_000 == e.time_ms / 60_000
                            && o.id != e.id
                            && (model_name(o), &o.benchmark) == (model_name(e), &e.benchmark)
                    });
                    let time = told_apart(when(e.time_ms), e, alike);
                    if e.simulated {
                        format!("·  {time}  ·  {}", t!("Simulated" as snapshot))
                    } else {
                        format!("·  {time}")
                    }
                };
                let label = |e: &Entry| (name(e), moment(e)).into_atoms();
                // A long model name makes room for the benchmark after it.
                let font = egui::TextStyle::Button.resolve(ui.style());
                let wide = |text: &str| {
                    truncated(ui, text, font.clone(), c.ink, f32::INFINITY)
                        .size()
                        .x
                };
                let other = [&self.current, &self.baseline][i];
                let other = other.iter().map(|o| model_name(&o.entry).to_owned());
                let other: Vec<String> = other.collect();
                let chosen = |e: &Entry, room: f32| {
                    let left = room - wide(&moment(e)) - 60.;
                    let name = match &e.benchmark {
                        Some(benchmark) if wide(&name(e)) > left => {
                            let rest = format!("  ·  {}", editor::benchmark_label(benchmark));
                            let left = (left - wide(&rest)).max(60.);
                            let (model, font) = (model_name(e), font.clone());
                            let model = ends_apart(ui, model, &other, font, c.ink, left);
                            format!("{}{rest}", model.text())
                        }
                        _ => name(e),
                    };
                    (name, moment(e)).into_atoms()
                };
                // A picker shortens its text to the room around it, whatever
                // its own width is, so it gets a room of that width.
                let room = ui.available_width() - CONTROL - 8.;
                let chosen = item.as_ref().map(|o| chosen(&o.entry, room));
                let picker = ui.allocate_ui(vec2(room, CONTROL), |ui| {
                    combo(("select", i))
                        .width(room)
                        .height(320.)
                        .truncate()
                        .selected_text(chosen.unwrap_or(t!("Select a saved snapshot").into_atoms()))
                        .show_list(ui, |ui| {
                            let entries = &self.history.entries;
                            if entries.is_empty() {
                                hint(ui, t!("No saved snapshots yet."));
                            }
                            // As wide as the longest name while the window has
                            // the room. After that the names are shortened.
                            let font = egui::TextStyle::Button.resolve(ui.style());
                            let widest = entries.iter().map(|e| {
                                let text = format!("{}  {}", name(e), moment(e));
                                truncated(ui, &text, font.clone(), c.ink, f32::INFINITY)
                                    .size()
                                    .x
                            });
                            let widest = widest.fold(0., f32::max) + 48.;
                            let window = ui.ctx().content_rect().width() - 40.;
                            ui.set_max_width(widest.max(room).min(window));
                            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
                            for e in entries.iter().rev() {
                                let selected = item.as_ref().is_some_and(|o| o.entry.id == e.id);
                                if ui.selectable_label(selected, label(e)).clicked() {
                                    action = Some(if i == 0 {
                                        Action::Pin(e.path.clone())
                                    } else {
                                        Action::CompareWith(e.path.clone())
                                    });
                                    ui.close();
                                }
                            }
                            help::explains(ui, ui.min_rect(), Topic::Compare);
                        })
                });
                if let Some(opened) = item {
                    // The whole name, also where only a part of it is shown.
                    let whole = format!("{}  {}", name(&opened.entry), moment(&opened.entry));
                    let picker = picker.inner.on_hover_text(&whole);
                    picker.widget_info(|| WidgetInfo {
                        current_text_value: Some(whole.clone()),
                        ..WidgetInfo::new(Role::ComboBox)
                    });
                }
                let name = if i == 0 {
                    t!("Choose baseline file…")
                } else {
                    t!("Choose latest file…")
                };
                if icon_button(ui, Icon::Folder, name).clicked() {
                    action = Some(Action::Dialog(if i == 0 {
                        Picker::Pin
                    } else {
                        Picker::Open
                    }));
                }
            });
            // Only a file from elsewhere needs its path to be recognized.
            let elsewhere = item
                .as_ref()
                .filter(|o| !self.history.entries.iter().any(|e| e.path == o.entry.path));
            if let Some(opened) = elsewhere {
                let path = opened.entry.path.display().to_string();
                ui.add(
                    egui::Label::new(words(path, Weight::Regular, size::SMALL, c.muted)).truncate(),
                );
            }
        }
        action
    }

    /// The comparison page before there is a comparison to show.
    fn choose_page(&mut self, ui: &mut Ui) {
        ui.add_space(space::S);
        line(ui, 32., |ui| {
            headline(ui, t!("Compare snapshots"));
            help::sign(ui, Topic::Compare);
        });
        hint(
            ui,
            t!(
                "Choose two snapshots of the same benchmark. Recheck a saved snapshot to repeat its questions."
            ),
        );
        ui.add_space(space::S);
        ui.scope(|ui| {
            ui.set_max_width(520_f32.min(ui.available_width()));
            let choose = |ui: &mut Ui| card(ui, |ui| self.choose_pair(ui));
            if let Some(action) = help::about(ui, Topic::Compare, choose) {
                self.action = Some(action);
            }
            let (Some(a), Some(b)) = (&self.baseline, &self.current) else {
                return;
            };
            ui.add_space(space::S);
            if matches!(a.document, Document::Demo(_)) && matches!(b.document, Document::Demo(_)) {
                callout(
                    ui,
                    Tone::Neutral,
                    &t!(
                        "Open {export_report} to compare both legacy examples offline.",
                        export_report = t!("Export report")
                    ),
                );
            } else {
                callout(
                    ui,
                    Tone::Warn,
                    t!("These snapshots cannot be paired, because they did not ask the same questions in the same way."),
                );
                if let (Some(a), Some(b)) = (a.study(), b.study()) {
                    ui.add_space(space::S);
                    requirements(ui, a, b);
                }
            }
        });
    }

    /// Snapshots written by the first version keep their own simple view.
    fn legacy(&mut self, ui: &mut Ui, opened: &Opened) {
        let Document::Demo(record) = &opened.document else {
            return;
        };
        let c = colors(ui);
        let row = &opened.entry;
        let answers = &record.run().evaluations;
        let full = |e: &modelshot_core::Evaluation| e.score.awarded == e.score.maximum;
        let earned = answers.iter().filter(|e| full(e)).count();
        ui.spacing_mut().item_spacing.y = 10.;
        headline(
            ui,
            plural!(
                earned,
                "1 of {total} answers earned full credit",
                "{n} of {total} answers earned full credit",
                total = answers.len()
            ),
        );
        hint(
            ui,
            t!(
                "Written by the first version of Modelshot. It has no {replay} and {fresh} scores, and it can be read and exported but not rechecked.",
                replay = t!("Replay"),
                fresh = t!("Fresh")
            ),
        );
        help::about(ui, Topic::Evidence, |ui| {
            for (i, e) in answers.iter().enumerate() {
                card(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 10.;
                    line(ui, 22., |ui| {
                        let sign = if full(e) { Sign::Full } else { Sign::Below };
                        mark_sized(ui, sign, 20.);
                        ui.label(words(&e.challenge.id, Weight::Semibold, size::BODY, c.ink));
                        small(ui, format!("{}/{}", e.score.awarded, e.score.maximum));
                    });
                    let id = Id::unique(("legacy", &row.id, i));
                    let challenge = &e.challenge;
                    reader::passage(
                        ui,
                        id.with("question"),
                        t!("Question"),
                        &challenge.prompt,
                        None,
                    );
                    let wide = ui.available_width() >= 560.;
                    beside(ui, if wide { 2 } else { 1 }, 16., |ui, side| {
                        if side == 0 {
                            let name = t!("Expected answer");
                            reader::passage(
                                ui,
                                id.with("expected"),
                                name,
                                &challenge.expected,
                                None,
                            );
                        }
                        if side == 1 || !wide {
                            let name = t!("Model response");
                            reader::passage(ui, id.with("actual"), name, &e.raw_response, None);
                        }
                    });
                    hint(ui, &challenge.rationale);
                });
            }
        });
        section(ui, (t!("Record"), Topic::Record));
        stats::facts(
            ui,
            &[
                (t!("Kind"), stats::kind(&row.kind).to_owned()),
                (t!("Integrity"), t!("SHA-256 verified").into()),
                (t!("File"), self.file_of(row).display().to_string()),
            ],
        );
    }
}

/// What two snapshots must share to be paired, with the parts that differ
/// marked. The engine decides, this only shows the recorded facts it reads.
fn requirements(ui: &mut Ui, a: &Record, b: &Record) {
    let c = colors(ui);
    let (left, right) = (a.run(), b.run());
    let (p, q) = (&left.plan, &right.plan);
    let origin = |simulated: bool| {
        if simulated {
            t!("Simulated" as answers).to_owned()
        } else {
            t!("Real" as answers).to_owned()
        }
    };
    let questions = |plan: &Plan| {
        let benchmark = stats::benchmark(plan);
        let questions = plan.tasks.len();
        match plan.settings.difficulty {
            None => plural!(
                questions,
                "{benchmark}, 1 question",
                "{benchmark}, {n} questions",
                benchmark
            ),
            Some(level) => plural!(
                questions,
                "{benchmark}, 1 question, level {level}",
                "{benchmark}, {n} questions, level {level}",
                benchmark,
                level
            ),
        }
    };
    // The version of the rules, and which ones the questions use when that differs.
    let rules = [p, q].map(|plan| {
        let rubrics = rubrics(plan).into_iter();
        let mut names: Vec<_> = rubrics.map(library::rubric_name).collect();
        names.sort_unstable();
        names.join(", ")
    });
    let alike = rules[0] == rules[1];
    let graded = |grader: &str, rules: &str| match alike {
        true => grader.to_owned(),
        false => format!("{grader} · {rules}"),
    };
    let rows = [
        (
            t!("Answers"),
            origin(left.simulated),
            origin(right.simulated),
            left.simulated == right.simulated,
        ),
        (
            t!("Benchmark"),
            questions(p),
            questions(q),
            p.settings == q.settings && p.generator == q.generator,
        ),
        (
            t!("Replay seed"),
            p.replay_seed.to_string(),
            q.replay_seed.to_string(),
            p.replay_seed == q.replay_seed,
        ),
        (
            t!("Attempts"),
            p.repeats.to_string(),
            q.repeats.to_string(),
            p.repeats == q.repeats,
        ),
        (
            t!("Grader"),
            graded(&left.grader, &rules[0]),
            graded(&right.grader, &rules[1]),
            left.grader == right.grader && alike,
        ),
    ];
    let width = ui.available_width();
    let names = rows.iter().map(|(name, ..)| {
        let font = regular(size::BODY);
        truncated(ui, name, font, c.ink, f32::INFINITY).size().x + 14.
    });
    let names = names.fold(92., f32::max).min(width * 0.42);
    let verdicts = (tag_width(ui, t!("Differs")) + 10.).max(66.);
    let each = ((width - names - verdicts) / 2.).max(80.);
    let row = |ui: &mut Ui, height: f32, cells: [(&str, Weight, egui::Color32); 3]| {
        let (row, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        let mut left = row.left();
        for ((text, weight, color), room) in cells.into_iter().zip([names, each, each]) {
            let place = egui::Rect::from_min_size(pos2(left, row.top()), vec2(room - 10., height));
            let builder = egui::UiBuilder::new()
                .max_rect(place)
                .layout(Layout::left_to_right(Align::Center));
            ui.new_child(builder)
                .add(egui::Label::new(words(text, weight, size::BODY, color)).wrap());
            left += room;
        }
        egui::Rect::from_min_max(pos2(left, row.top()), row.right_bottom())
    };
    ui.spacing_mut().item_spacing.y = 0.;
    let role = |text| (text, Weight::Medium, c.secondary);
    row(
        ui,
        26.,
        [role(""), role(t!("Baseline")), role(t!("This snapshot"))],
    );
    for (name, before, after, same) in rows {
        divider(ui);
        let ink = if same { c.muted } else { c.ink };
        let cells = [
            (name, Weight::Regular, c.secondary),
            (before.as_str(), Weight::Regular, ink),
            (after.as_str(), Weight::Regular, ink),
        ];
        let height = cells.iter().zip([names, each, each]).map(|(cell, room)| {
            let (text, font) = (cell.0.to_owned(), regular(size::BODY));
            ui.painter().layout(text, font, ink, room - 10.).size().y
        });
        let height = height.fold(0., f32::max).max(18.) + 14.;
        let verdict = egui::UiBuilder::new()
            .max_rect(row(ui, height, cells))
            .layout(Layout::right_to_left(Align::Center));
        let ui = &mut ui.new_child(verdict);
        if same {
            small(ui, t!("Same" as setting));
        } else {
            tag(ui, t!("Differs"), Tone::Warn);
        }
    }
}

/// So many of the lines for a comparison name both snapshots, the longest first.
const BOTH_NAMED: usize = 3;
/// Two names in the title of a comparison. Where both do not fit, each of them
/// gets shorter, so the second one never disappears, and keeps the part in
/// which it differs from the other.
fn both_names(ui: &Ui, [a, b]: [&str; 2], room: f32) -> String {
    const ARROW: &str = " → ";
    let c = colors(ui);
    let font = semibold(size::HEADING);
    let wide = |text: &str| {
        truncated(ui, text, font.clone(), c.ink, f32::INFINITY)
            .size()
            .x
    };
    let room = room.max(140.) - 20. - wide(ARROW);
    let (first, second) = (wide(a), wide(b));
    let short = |text: &str, other: &str, taken: f32| {
        let most = (room / 2.).max(room - taken);
        let others = [other.to_owned()];
        let short = ends_apart(ui, text, &others, font.clone(), c.ink, most);
        short.text().to_owned()
    };
    format!("{}{ARROW}{}", short(a, b, second), short(b, a, first))
}

/// A name over a line of detail, both cut to the room there is. As a menu it
/// reacts like a button and shows an arrow. The name comes as it is `shown`,
/// and whole for a screen reader.
fn nameplate(
    ui: &mut Ui,
    (name, shown): (&str, &str),
    detail: &str,
    menu: bool,
    room: f32,
) -> Response {
    let c = colors(ui);
    let arrow = if menu { 20. } else { 0. };
    let room = room.max(140.);
    let name_galley = truncated(ui, shown, semibold(size::HEADING), c.ink, room - arrow);
    let detail_galley = truncated(ui, detail, regular(size::SMALL), c.muted, room);
    let width = (name_galley.size().x + arrow).max(detail_galley.size().x);
    let sense = if menu { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(vec2(width, 40.), sense);
    if menu {
        response.widget_info(|| {
            WidgetInfo::labeled(
                Role::Button,
                true,
                t!("Change snapshots, {model}", model = name),
            )
        });
    }
    let around = rect.expand2(vec2(7., 2.));
    if menu {
        let near = hover_fade(ui, &response);
        ui.painter()
            .rect_filled(around, RADIUS, c.hover.gamma_multiply(near));
        if response.has_focus() {
            focus_ring(ui.painter(), around, RADIUS, c);
        }
    }
    let painter = ui.painter();
    let line = rect.top() + 11.;
    if menu {
        let at = pos2(rect.left() + name_galley.size().x + 12., line + 1.);
        icons::chevron(painter, at, 1., c.secondary);
    }
    painter.galley(
        pos2(rect.left(), line - name_galley.size().y / 2.),
        name_galley,
        c.ink,
    );
    painter.galley(
        pos2(rect.left(), rect.top() + 30. - detail_galley.size().y / 2.),
        detail_galley,
        c.muted,
    );
    response
}
