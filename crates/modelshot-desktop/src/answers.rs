//! The evidence: a list of answers beside the one being read.
//!
//! The list stays in place while the reader moves with the arrow keys, J and
//! K or the pointer, so ten answers take ten key presses and no scrolling
//! back and forth.
use super::*;
use crate::guide::{self, Anchor};
use crate::icons::{self, Icon};
use crate::reader::{code, difference_key, passage};
use eframe::egui::{
    self, CursorIcon, EventFilter, Id, Key, Margin, Modifiers, Rect, Role, ScrollArea, Sense,
    Stroke, Ui, WidgetInfo, pos2, vec2,
};
use modelshot_core::{
    bench::{Rubric, Task},
    study::{
        ChargeSource, Criterion, Diagnostic, ExecutionStatus, Grade, Method, Observation, Response,
        Status,
    },
};
use modelshot_engine::{
    diff::{self, Line},
    display::{outcome, unfinished},
    names,
    storage::utc,
    view::{Filter, Note, Row, View},
};
use modelshot_lang::folded;
use std::borrow::Cow;

const ROW: f32 = 50.;

impl App {
    /// The chosen filter, or the one that the list opens with.
    pub(super) fn shown_filter(&self, view: &View) -> Filter {
        self.reading
            .filter
            .filter(|f| *f == Filter::All || view.count(*f) > 0)
            .unwrap_or_else(|| view.opening())
    }

    pub(super) fn answers_tab(&mut self, ui: &mut Ui, view: &View) {
        let filter = self.shown_filter(view);
        let listed = listed(view, filter, &self.filter);
        let is_selected = |row: &&Row| {
            self.reading
                .selected
                .as_ref()
                .is_some_and(|(id, attempt)| *id == row.id && *attempt == row.attempt)
        };
        let mut active = listed.iter().position(is_selected).unwrap_or(0);
        let search = Id::unique("answer-search");
        let list = Id::unique("answer-list");
        if let Some(moved) = self.moved(ui, active, listed.len(), search, list) {
            active = moved;
            self.reading.reveal = true;
        }

        let c = colors(ui);
        let room = ui.available_width();
        let mut picked = None;
        let first = (room * 0.31).clamp(236., 330.).round();
        let width = self.interface.answer_list.map_or(first, f32::from);
        let width = width.clamp(210., (room * 0.48).max(240.).round());
        let panel = egui::Panel::left("answer-list-panel")
            .resizable(false)
            .exact_size(width)
            .show_separator_line(false)
            .frame(egui::Frame::new().inner_margin(Margin {
                left: 14,
                right: 10,
                top: 12,
                bottom: 4,
            }))
            .show(ui, |ui| {
                help::explains(ui, ui.max_rect().expand(10.), Topic::Answers);
                ui.spacing_mut().item_spacing.y = space::S;
                let edge = ui.max_rect().right() + 10.;
                ui.painter().vline(
                    edge - 0.5,
                    ui.clip_rect().y_range(),
                    Stroke::new(1.0_f32, c.line),
                );
                self.list_controls(ui, view, filter, search);
                picked = answer_list(ui, view, &listed, active, list, self.reading.reveal);
                self.reading.reveal = false;
            });
        if let Some(changed) = divide(ui, panel.response.rect) {
            self.interface.answer_list = changed.map(|width| width.round() as u16);
        }
        if let Some(index) = picked {
            active = index;
        }
        let Some(row) = listed.get(active) else {
            let shown = ui.available_rect_before_wrap();
            ui.scope_builder(egui::UiBuilder::new().max_rect(shown), |ui| {
                // A filter without answers is never offered, so only the
                // search can leave this list empty.
                let all = self::listed(view, Filter::All, &self.filter).len();
                if all > 0 {
                    let detail = plural!(
                        all,
                        "The filter hides 1 answer that matches.",
                        "The filter hides {n} answers that match."
                    );
                    empty(ui, Icon::Search, t!("No matching answers here"), &detail);
                    if help::about(ui, Topic::Answers, |ui| {
                        way_out(ui, t!("Search all answers"))
                    }) {
                        self.reading.filter = Some(Filter::All);
                    }
                    return;
                }
                empty(
                    ui,
                    Icon::Search,
                    t!("No matching answers"),
                    t!("Search looks at question IDs, categories and skills."),
                );
                if help::about(ui, Topic::Answers, |ui| way_out(ui, t!("Clear search"))) {
                    self.filter.clear();
                }
            });
            return;
        };
        self.reading.selected = Some((row.id.clone(), row.attempt));
        let step = self.evidence_header(ui, view, row, (active, listed.len()));
        if let Some(next) = step.and_then(|index| listed.get(index)) {
            self.reading.selected = Some((next.id.clone(), next.attempt));
            self.reading.reveal = true;
        }
        guide::mark(ui, Anchor::Evidence, ui.available_rect_before_wrap());
        ScrollArea::vertical()
            .id_salt(("evidence", &view.key, &row.id, row.attempt))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                shell::page_keys(ui);
                egui::Frame::new()
                    .inner_margin(Margin {
                        left: 22,
                        right: 22,
                        top: 14,
                        bottom: 28,
                    })
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = space::M;
                        follow_focus(ui, |ui| {
                            help::about(ui, Topic::Evidence, |ui| self.evidence(ui, view, row));
                        });
                    });
            });
    }

    /// Keyboard movement through the list. Letters stay with the search
    /// field while it is being typed in, arrows always move the list.
    fn moved(&self, ui: &Ui, active: usize, count: usize, search: Id, list: Id) -> Option<usize> {
        let ctx = ui.ctx();
        if count == 0 || self.occupied(ctx) {
            return None;
        }
        let focused = ctx.memory(|m| m.focused());
        let typing = ctx.text_edit_focused();
        if typing && focused != Some(search) {
            return None;
        }
        if focused == Some(list) {
            ctx.memory_mut(|m| {
                m.set_focus_lock_filter(
                    list,
                    EventFilter {
                        vertical_arrows: true,
                        ..Default::default()
                    },
                );
            });
        }
        let pressed = |key| ctx.input_mut(|i| i.consume_key(Modifiers::NONE, key));
        let down = pressed(Key::ArrowDown) || !typing && pressed(Key::J);
        let up = pressed(Key::ArrowUp) || !typing && pressed(Key::K);
        match (down, up) {
            (true, _) => Some((active + 1).min(count - 1)),
            (_, true) => Some(active.saturating_sub(1)),
            _ => None,
        }
    }

    fn list_controls(&mut self, ui: &mut Ui, view: &View, filter: Filter, search: Id) {
        let c = colors(ui);
        let field = ui.add(
            egui::TextEdit::singleline(&mut self.filter)
                .id(search)
                .hint_text(t!("Search answers"))
                .desired_width(f32::INFINITY)
                .margin(Margin {
                    left: 29,
                    right: 9,
                    top: 7,
                    bottom: 7,
                }),
        );
        icons::paint_at(
            ui.painter(),
            pos2(field.rect.left() + 16., field.rect.center().y),
            14.,
            Icon::Search,
            c.muted,
        );
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(5., 5.);
            for (option, name) in [
                (Filter::Changed, t!("Changed" as answers)),
                (Filter::Below, t!("Wrong" as answer)),
                (Filter::Ungraded, t!("Ungraded" as answers)),
                (Filter::All, t!("All" as answers)),
            ] {
                let count = view.count(option);
                let offered = match option {
                    Filter::All => true,
                    Filter::Changed => view.pair(),
                    _ => count > 0,
                };
                if offered && chip(ui, name, count, filter == option) {
                    self.reading.filter = Some(option);
                    self.reading.reveal = true;
                }
            }
        });
    }

    /// Which answer this is, where it sits in the list and what can be done.
    fn evidence_header(
        &mut self,
        ui: &mut Ui,
        view: &View,
        row: &Row,
        (active, count): (usize, usize),
    ) -> Option<usize> {
        let c = colors(ui);
        let mut step = None;
        // A search can end at the name of an answer instead of its text.
        let spot = find::spot(ui, &row.id);
        let head = egui::Frame::new()
            .inner_margin(Margin {
                left: 22,
                right: 14,
                top: 10,
                bottom: 9,
            })
            .show(ui, |ui| {
                egui::Sides::new().height(38.).shrink_left().show(
                    ui,
                    |ui| {
                        mark_sized(ui, row.sign, 24.);
                        ui.add_space(3.);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.;
                            ui.add(
                                egui::Label::new(words(
                                    question_name(row),
                                    Weight::Semibold,
                                    size::HEADING,
                                    c.ink,
                                ))
                                .truncate(),
                            );
                            // What tells the answers apart comes first,
                            // because a narrow window cuts off the end.
                            let mut detail = row.id.clone();
                            if view.repeats > 1 {
                                detail.push_str("  ·  ");
                                detail.push_str(&t!("attempt {attempt}", attempt = row.attempt));
                            }
                            detail.push_str("  ·  ");
                            detail.push_str(&readable(&row.category));
                            // Built-in identifiers already name their track.
                            if !row.id.starts_with(row.track.label()) {
                                detail.push_str("  ·  ");
                                detail.push_str(track_name(row.track));
                            }
                            ui.add(
                                egui::Label::new(words(
                                    detail,
                                    Weight::Regular,
                                    size::SMALL,
                                    c.muted,
                                ))
                                .truncate(),
                            );
                        });
                    },
                    |ui| {
                        ui.spacing_mut().item_spacing.x = 3.;
                        ui.add_enabled_ui(active + 1 < count, |ui| {
                            if arrow_button(ui, true).clicked() {
                                step = Some(active + 1);
                            }
                        });
                        ui.add_enabled_ui(active > 0, |ui| {
                            if arrow_button(ui, false).clicked() {
                                step = Some(active - 1);
                            }
                        });
                        ui.add_space(space::XS);
                        small(
                            ui,
                            t!("{position} of {total}", position = active + 1, total = count),
                        );
                        if (!view.pair() || row.waiting) && self.reviewable(row) {
                            ui.add_space(6.);
                            let judge = if row.waiting {
                                primary(ui, t!("Judge this answer")).on_hover_text(t!(
                                    "Mark each criterion as passed or failed and give a reason."
                                ))
                            } else {
                                secondary(ui, t!("Review answer")).on_hover_text(t!(
                                    "Record a human verdict with evidence. The original grade is kept."
                                ))
                            };
                            if judge.about(ui, Topic::HumanReview).clicked() {
                                self.action =
                                    Some(Action::PrepareReview(row.id.clone(), row.attempt));
                            }
                        }
                    },
                );
            });
        find::reach(ui, spot, head.response.rect.shrink(8.));
        head.response.about(ui, Topic::Answers);
        divider(ui);
        step
    }

    fn reviewable(&self, row: &Row) -> bool {
        self.current
            .as_deref()
            .and_then(Opened::study)
            .and_then(|record| record.run().rows().nth(row.index))
            .is_some_and(|(_, o)| o.response.status == Status::Complete)
    }

    fn evidence(&mut self, ui: &mut Ui, view: &View, row: &Row) {
        let (Some(b), a) = (self.current.clone(), self.baseline.clone()) else {
            return;
        };
        let Some((task, after)) = b.study().and_then(|r| r.run().rows().nth(row.index)) else {
            return;
        };
        let id = Id::unique(("answer", &view.key, &row.id, row.attempt));
        let key = format!("{:?}/{}/{}", view.key, row.id, row.attempt);
        let width = ui.available_width();
        let gap = 20.;
        let Some((a, before)) = a.as_ref().filter(|_| view.pair()).and_then(|a| {
            let (_, observation) = a.study()?.run().rows().nth(row.index)?;
            Some((a, observation))
        }) else {
            // One answer: the question and the response face each other.
            let [_, found] = self.second_look(&key, task, [None, Some(after)]);
            let side = Side::new(None, &b.entry, task, after, found, None);
            if width >= 680. {
                beside(ui, 2, gap, |ui, i| match i {
                    0 => question(ui, id, task),
                    _ => side.show(ui, id),
                });
            } else {
                question(ui, id, task);
                side.show(ui, id);
            }
            return;
        };
        let difference = self.difference(&key, before, after);
        let [earlier, later] = self.second_look(&key, task, [Some(before), Some(after)]);
        let marks =
            |side: fn(&diff::Diff) -> &Vec<Line>| difference.as_deref().map(|d| side(d).as_slice());
        let left = Side::new(
            Some(t!("Before")),
            &a.entry,
            task,
            before,
            earlier,
            marks(|d| &d.before),
        );
        let right = Side::new(
            Some(t!("Now" as check)),
            &b.entry,
            task,
            after,
            later,
            marks(|d| &d.after),
        );
        if width >= 1080. {
            beside(ui, 3, gap, |ui, i| match i {
                0 => question(ui, id, task),
                1 => left.show(ui, id.with("before")),
                _ => right.show(ui, id.with("after")),
            });
        } else {
            question(ui, id, task);
            ui.add_space(2.);
            if width >= 480. {
                beside(ui, 2, gap, |ui, i| match i {
                    0 => left.show(ui, id.with("before")),
                    _ => right.show(ui, id.with("after")),
                });
            } else {
                left.show(ui, id.with("before"));
                ui.add_space(space::S);
                right.show(ui, id.with("after"));
            }
        }
        if let Some(difference) = &difference {
            if difference.visible() {
                difference_key(ui);
            } else {
                hint(
                    ui,
                    t!("The words are identical. Only line breaks differ, such as one at the end."),
                );
            }
        } else if before.response.raw.is_some() && before.response.raw == after.response.raw {
            hint(
                ui,
                t!("Both responses are identical, character by character."),
            );
        }
    }

    /// The textual difference of the pair on screen, computed once.
    fn difference(
        &mut self,
        key: &str,
        before: &Observation,
        after: &Observation,
    ) -> Option<Arc<diff::Diff>> {
        let (Some(left), Some(right)) = (&before.response.raw, &after.response.raw) else {
            return None;
        };
        if left == right {
            return None;
        }
        if let Some((known, difference)) = &self.reading.difference
            && known == key
        {
            return Some(difference.clone());
        }
        let difference = Arc::new(diff::compare(left, right));
        self.reading.difference = Some((key.into(), difference.clone()));
        Some(difference)
    }

    /// What a second look finds in the answers on screen, computed once. A long
    /// answer takes too much time to read it for every frame.
    fn second_look(
        &mut self,
        key: &str,
        task: &Task,
        answers: [Option<&Observation>; 2],
    ) -> [Option<Diagnostic>; 2] {
        if let Some((known, found)) = &self.reading.second_look
            && known == key
        {
            return found.clone();
        }
        let found = answers.map(|answer| answer.and_then(|o| o.diagnostic(task, None)));
        self.reading.second_look = Some((key.into(), found.clone()));
        found
    }
}

/// The answers that the filter and the search leave. The engine searches the
/// recorded names, which are English. The names on screen count as well.
fn listed<'a>(view: &'a View, filter: Filter, search: &str) -> Vec<&'a Row> {
    let mut rows = view.listed(filter, "");
    if search.trim().is_empty() {
        return rows;
    }
    rows.retain(|row| {
        let shown = [readable(&row.category), readable(&row.skill)].join(" ");
        let shown = folded(&shown);
        let holds = |word: &str| row.named(word) || shown.contains(&folded(word));
        search.split_whitespace().all(holds)
    });
    rows
}

/// What names a question in a list. A built-in one is known by its skill,
/// which has a translation. The first words of the others are a person's own.
pub(super) fn question_name(row: &Row) -> String {
    if row.title == names::readable(&row.skill) {
        readable(&row.skill)
    } else {
        row.title.clone()
    }
}

/// A filter with its count. The chosen one carries a tint and an outline.
fn chip(ui: &mut Ui, name: &str, count: usize, on: bool) -> bool {
    let c = colors(ui);
    let mut job = egui::text::LayoutJob::default();
    let format = |font, color| egui::TextFormat::simple(font, color);
    let (ink, faint) = if on {
        (c.ink, c.secondary)
    } else {
        (c.secondary, c.muted)
    };
    job.append(name, 0., format(medium(size::SMALL), ink));
    job.append(
        &format!(" {count}"),
        1.,
        format(regular(size::SMALL), faint),
    );
    let galley = ui.painter().layout_job(job);
    let (rect, response) = ui.allocate_exact_size(galley.size() + vec2(18., 10.), Sense::click());
    response.widget_info(|| {
        WidgetInfo::selected(Role::RadioButton, true, on, format!("{name}, {count}"))
    });
    let near = hover_fade(ui, &response);
    let radius = (rect.height() / 2.) as u8;
    let (fill, stroke) = if on {
        (c.accent_soft, Stroke::new(1.0_f32, c.accent))
    } else {
        (
            c.hover.gamma_multiply(near),
            Stroke::new(1.0_f32, c.line_strong),
        )
    };
    let painter = ui.painter();
    painter.rect(rect, radius, fill, stroke, egui::StrokeKind::Inside);
    if response.has_focus() {
        focus_ring(painter, rect, radius, c);
    }
    painter.galley(rect.center() - galley.size() / 2., galley, ink);
    response.clicked()
}

fn arrow_button(ui: &mut Ui, next: bool) -> egui::Response {
    let c = colors(ui);
    let (rect, response) = ui.allocate_exact_size(vec2(28., 28.), Sense::click());
    let (name, turn) = if next {
        (t!("Next answer  (↓ or J)"), 1.)
    } else {
        (t!("Previous answer  (↑ or K)"), -1.)
    };
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, name));
    let near = hover_fade(ui, &response);
    let painter = ui.painter();
    painter.rect_filled(rect, RADIUS, c.hover.gamma_multiply(near));
    if response.has_focus() {
        focus_ring(painter, rect, RADIUS, c);
    }
    let ink = if enabled { c.secondary } else { c.line_strong };
    icons::chevron(painter, rect.center(), turn, ink);
    response.on_hover_text(name)
}

/// The line between the list and the evidence sets how they share the room.
/// Drag it, or reach it with Tab and press the arrow keys. A double click goes
/// back to the first width, which is what `None` stands for.
fn divide(ui: &mut Ui, list: Rect) -> Option<Option<f32>> {
    const STEP: f32 = 16.;
    let c = colors(ui);
    let line = Rect::from_x_y_ranges(list.right() - 1.0..=list.right() + 1.0, list.y_range());
    let handle = ui
        .interact(
            line.expand2(vec2(3., 0.)),
            Id::unique("answer-divide"),
            Sense::click_and_drag(),
        )
        .on_hover_and_drag_cursor(CursorIcon::ResizeHorizontal);
    let width = list.width();
    handle.widget_info(|| WidgetInfo::slider(true, width.into(), t!("Width of the answer list")));
    let mut wanted = None;
    if handle.has_focus() {
        let sideways = EventFilter {
            horizontal_arrows: true,
            ..Default::default()
        };
        ui.memory_mut(|m| m.set_focus_lock_filter(handle.id, sideways));
        for (key, step) in [(Key::ArrowLeft, -STEP), (Key::ArrowRight, STEP)] {
            if ui.input_mut(|i| i.consume_key(Modifiers::NONE, key)) {
                wanted = Some(Some(width + step));
            }
        }
        ui.painter().rect_filled(line, 0, c.accent);
    } else if handle.hovered() || handle.dragged() {
        ui.painter().rect_filled(line, 0, c.line_strong);
    }
    if handle.double_clicked() {
        return Some(None);
    }
    if let Some(at) = handle.interact_pointer_pos().filter(|_| handle.dragged()) {
        wanted = Some(Some(at.x - list.left()));
    }
    wanted
}

/// The list paints only the rows in view, which keeps a thousand answers as
/// quick as ten. It is one stop for the Tab key, like a native list.
fn answer_list(
    ui: &mut Ui,
    view: &View,
    listed: &[&Row],
    active: usize,
    id: Id,
    reveal: bool,
) -> Option<usize> {
    let c = colors(ui);
    let mut picked = None;
    ScrollArea::vertical()
        .id_salt(("answer-rows", &view.key))
        .auto_shrink([false, false])
        .show_viewport(ui, |ui, viewport| {
            let height = listed.len() as f32 * ROW;
            ui.set_height(height.max(viewport.height()));
            let origin = ui.max_rect().min;
            let width = ui.available_width();
            let slot = |i: usize| {
                Rect::from_min_size(origin + vec2(0., i as f32 * ROW), vec2(width, ROW - 2.))
            };
            if reveal {
                ui.scroll_to_rect(slot(active).expand2(vec2(0., ROW * 0.6)), None);
            }
            let whole = ui.interact(ui.max_rect(), id, Sense::focusable_noninteractive());
            whole.widget_info(|| {
                let list = t!("Answers");
                let name = listed.get(active).map_or(list.to_owned(), |row| {
                    format!("{list}, {}, {}", row.id, row.sign.label())
                });
                WidgetInfo::labeled(Role::ListBox, true, name)
            });
            let first = (viewport.top() / ROW).floor().max(0.) as usize;
            let last = ((viewport.bottom() / ROW).ceil() as usize).min(listed.len());
            for (i, row) in listed.iter().enumerate().take(last).skip(first) {
                let rect = slot(i);
                let response = ui.interact(rect, id.with(i), Sense::CLICK);
                let selected = i == active;
                response.widget_info(|| {
                    WidgetInfo::selected(Role::ListBoxOption, true, selected, &row.id)
                });
                if response.clicked() {
                    picked = Some(i);
                }
                let near = ui.ctx().animate_bool_with_time(
                    response.id.with("hover"),
                    response.hovered(),
                    ui.style().animation_time,
                );
                let painter = ui.painter();
                if selected {
                    painter.rect_filled(rect, 8, c.accent_soft);
                } else {
                    painter.rect_filled(rect, 8, c.hover.gamma_multiply(near * 0.8));
                }
                list_row(ui, view, row, rect, c);
            }
            if whole.has_focus() && !listed.is_empty() {
                focus_ring(ui.painter(), slot(active).shrink(1.5), 7, c);
            }
        });
    picked
}

/// The note beside an answer, in a few words.
pub(super) fn noted(note: Note) -> Cow<'static, str> {
    match note {
        Note::Unanswered(status) => return say(outcome(status).0),
        Note::ToJudge => t!("To judge" as answer),
        Note::Ungraded => t!("Ungraded" as answer),
        Note::FormatOnly => t!("Format-only" as answer),
        Note::Unclear => t!("Unclear" as answer),
        Note::NewlyUngraded => t!("Newly ungraded" as answer),
        Note::NewlyGraded => t!("Newly graded" as answer),
        Note::MethodChanged => t!("Grading method changed"),
    }
    .into()
}

fn list_row(ui: &Ui, view: &View, row: &Row, rect: Rect, c: &Palette) {
    let painter = ui.painter();
    let sign = Rect::from_center_size(pos2(rect.left() + 20., rect.center().y), vec2(20., 20.));
    row.sign.paint(painter, sign, c);
    let (upper, lower) = (rect.top() + 16., rect.top() + 33.);
    let right = rect.right() - 10.;
    let score = if row.ungraded {
        t!("No grade").to_owned()
    } else {
        pct(row.after)
    };
    let ink = if row.ungraded { c.warn } else { c.ink };
    let score = figures(ui, &score, &medium(size::SMALL), ink);
    let taken = score.size().x;
    painter.galley(pos2(right - taken, upper - score.size().y / 2.), score, ink);
    let (note, tint) = match row.note {
        // The place of the score says it already.
        Some(Note::Ungraded) if row.ungraded => ("".into(), c.warn),
        Some(note) if row.ungraded => (noted(note), c.warn),
        Some(note) => (noted(note), c.muted),
        None if view.pair() && row.changed => {
            let was = t!("was {score}", score = pct(row.before));
            (was.into(), c.muted)
        }
        None => ("".into(), c.muted),
    };
    let left = rect.left() + 40.;
    let ends = if view.repeats > 1 {
        vec![
            format!(" · {}", t!("attempt {attempt}", attempt = row.attempt)),
            format!(" · {}/{}", row.attempt, view.repeats),
        ]
    } else {
        vec![String::new()]
    };
    let small = |text: &str, tint, room| truncated(ui, text, regular(size::TINY), tint, room);
    // The note takes what the detail does not need.
    let detail = format!("{}{}", row.id, ends[ends.len() - 1]);
    let spare = right - left - 10. - small(&detail, c.muted, f32::INFINITY).size().x;
    let note = small(&note, tint, spare.max(rect.width() * 0.6));
    let width = note.size().x;
    painter.galley(pos2(right - width, lower - note.size().y / 2.), note, tint);
    let name = truncated(
        ui,
        &question_name(row),
        medium(size::BODY),
        c.ink,
        right - taken - 10. - left,
    );
    painter.galley(pos2(left, upper - name.size().y / 2.), name, c.ink);
    // The attempt is all that tells two rows of one question apart, so it
    // gets shorter first, and then the ID gives it the room.
    let room = right - width - 10. - left;
    let ends = ends.iter().map(|end| small(end, c.muted, f32::INFINITY));
    let ends: Vec<_> = ends.collect();
    let mut id = small(&row.id, c.muted, f32::INFINITY);
    let whole = ends.iter().find(|end| id.size().x + end.size().x <= room);
    if let Some(end) = whole.or(ends.last()).cloned() {
        // Its number at the end is what differs from the row above. A
        // built-in ID starts with its track, so its first letter stays.
        let track = row.id.starts_with(row.track.label());
        let (start, rest) = row.id.split_at(if track { 1 } else { 0 });
        let mut rest = rest.chars();
        while id.size().x + end.size().x > room && rest.next().is_some() {
            let cut = format!("{start}…{}", rest.as_str().trim_start_matches('-'));
            id = small(&cut, c.muted, f32::INFINITY);
        }
        let at = pos2(left, lower - id.size().y / 2.);
        let next = at + vec2(id.size().x, 0.);
        painter.galley(at, id, c.muted);
        painter.galley(next, end, c.muted);
    }
}

fn question(ui: &mut Ui, id: Id, task: &Task) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 10.;
        passage(ui, id.with("prompt"), t!("Question"), &task.prompt, None);
        passage(
            ui,
            id.with("reference"),
            t!("Expected answer"),
            &authored(&task.reference),
            None,
        );
        if !task.rationale.is_empty() {
            selectable(ui, |ui| hint(ui, authored(&task.rationale)));
        }
    });
}

/// What a reviewer needs to see while judging one answer.
pub(super) fn judged(ui: &mut Ui, task: &Task, observation: &Observation) {
    let id = Id::unique(("judged", &task.id, observation.attempt));
    let response = observation.response.raw.as_deref().unwrap_or_default();
    let name = t!("Model response");
    passage(ui, id.with("response"), name, response, None);
    question(ui, id, task);
}

/// Who or what gave a grade, and what that means.
fn grader(method: Method) -> (&'static str, &'static str) {
    match method {
        Method::Deterministic => (
            t!("Automatic check"),
            t!("Deterministic. The same answer always gets the same score."),
        ),
        Method::Human => (t!("Human review"), t!("A person judged this answer.")),
        Method::Ai => (t!("AI judge"), t!("Another model judged this answer.")),
    }
}

/// One recorded response with the reasons for its score.
struct Side<'a> {
    role: Option<&'static str>,
    entry: &'a Entry,
    task: &'a Task,
    observation: &'a Observation,
    grade: Option<Cow<'a, Grade>>,
    diagnostic: Option<Diagnostic>,
    marks: Option<&'a [Line]>,
}

/// Which run a side shows. The time tells two runs of one model apart, so
/// the name gives way before it does.
fn run_label(ui: &mut Ui, entry: &Entry, time: &str) {
    let muted = colors(ui).muted;
    let part = |text: String| words(text, Weight::Regular, size::SMALL, muted);
    let shown = (part(model_name(entry).into()), part(format!("  ·  {time}")));
    let response = egui::WidgetAtom::new(shown)
        .gap(0.)
        .wrap_mode(egui::TextWrapMode::Truncate)
        .show(ui)
        .response;
    let whole = format!("{}\n{}", model_name(entry), utc(entry.time_ms));
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &whole));
    response.on_hover_text(whole);
}

impl<'a> Side<'a> {
    fn new(
        role: Option<&'static str>,
        entry: &'a Entry,
        task: &'a Task,
        observation: &'a Observation,
        diagnostic: Option<Diagnostic>,
        marks: Option<&'a [Line]>,
    ) -> Self {
        Self {
            role,
            entry,
            task,
            observation,
            grade: observation.effective(task, None),
            diagnostic,
            marks,
        }
    }

    fn show(&self, ui: &mut Ui, id: Id) {
        let c = colors(ui);
        let score = self.grade.as_ref().and_then(|g| g.fraction());
        if let Some(role) = self.role {
            // Both sides are equally wide, so both dates read the same way.
            let time = if ui.available_width() < 300. {
                when_short(self.entry.time_ms)
            } else {
                when(self.entry.time_ms)
            };
            egui::Sides::new().height(34.).shrink_left().show(
                ui,
                |ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.;
                        ui.label(words(role, Weight::Semibold, size::HEADING, c.ink));
                        run_label(ui, self.entry, &time);
                    });
                },
                |ui| {
                    ui.label(words(pct(score), Weight::Semibold, size::TITLE, c.ink));
                },
            );
        }
        match self.observation.response.raw.as_deref() {
            Some(raw) => {
                let name = t!("Model response");
                passage(ui, id.with("response"), name, raw, self.marks);
            }
            None => {
                ui.vertical(|ui| {
                    // As tall as the row of a passage, so both sides line up.
                    ui.spacing_mut().item_spacing.y = 5.;
                    let status = self.observation.response.status;
                    overview::flowing(ui, 22., |ui| {
                        caption(ui, t!("No response"));
                        help::sign(ui, Topic::Statuses);
                        whole_words(ui, &say(status.label()));
                    });
                    callout(
                        ui,
                        Tone::Neutral,
                        &say(unfinished(&self.observation.response)),
                    );
                    help::explains(ui, ui.min_rect(), Topic::Statuses);
                });
            }
        }
        if let Some(grade) = &self.grade {
            self.scoring(ui, id, grade);
        }
        self.records(ui, id);
    }

    fn scoring(&self, ui: &mut Ui, id: Id, g: &Grade) {
        let c = colors(ui);
        let shown = ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = space::S;
            if g.unscored.is_some() {
                let name = (t!("No score"), Topic::Grading);
                help::named(ui, name.into(), 18., |ui, name| caption(ui, name));
            } else {
                overview::flowing(ui, 18., |ui| {
                    let (name, meaning) = grader(g.method);
                    caption(ui, t!("Why this score"));
                    // Before the name, which can go on below.
                    help::sign(ui, Topic::Grading);
                    whole_words(ui, name).on_hover_text(meaning);
                });
            }
            if let Some(d) = &self.diagnostic {
                ui.label(words(diagnosis(d), Weight::Medium, size::BODY, c.ink));
            }
            let response = &self.observation.response;
            match self.observation.unscored(g) {
                None => {}
                Some(reason) if response.status == Status::Complete => {
                    callout(ui, Tone::Warn, &say(reason));
                }
                // The text of an unfinished answer is shown but never graded.
                Some(_) if response.raw.is_some() => {
                    let reason = say(unfinished(response));
                    callout(
                        ui,
                        Tone::Warn,
                        &t!("{reason} It is left out of the score.", reason),
                    );
                }
                Some(_) => hint(
                    ui,
                    t!("Left out of the score. A missing answer does not count as wrong."),
                ),
            }
            let criterion = |ui: &mut Ui, index: usize| {
                let rule = &g.criteria[index];
                let full = rule.awarded == rule.maximum;
                ui.horizontal_top(|ui| {
                    mark_sized(ui, if full { Sign::Full } else { Sign::Below }, 18.);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 3.;
                        let (name, explanation) = plain_words(self.task, g.method, rule);
                        ui.label(words(
                            format!("{}/{}  {name}", rule.awarded, rule.maximum),
                            Weight::Medium,
                            size::BODY,
                            c.ink,
                        ));
                        hint(ui, explanation);
                    });
                });
                if !full {
                    // As wide as the response above it, so short values fit
                    // on one line.
                    let shown = |value| format!("{:?}", checked(g.method, rule, value));
                    let text = t!(
                        "Expected {expected}\nActual   {actual}",
                        expected = shown(&rule.expected),
                        actual = shown(&rule.actual)
                    );
                    code(ui, id.with(("criterion", index)), &text, None);
                }
            };
            let (lost, kept): (Vec<_>, Vec<_>) = (0..g.criteria.len())
                .partition(|&i| g.criteria[i].awarded != g.criteria[i].maximum);
            // A program that never ran loses every case for one reason. The
            // first ones tell it, and a short list is shown whole.
            let first = if lost.len() > 6 { 3 } else { lost.len() };
            for &index in &lost[..first] {
                criterion(ui, index);
            }
            if first < lost.len() {
                // At least four, because a short list is shown whole.
                let more = plural!(
                    lost.len() - first,
                    "1 more criterion lost points",
                    "{n} more criteria lost points"
                );
                disclosure(ui, ("lost", id), &more, |ui| {
                    ui.spacing_mut().item_spacing.y = space::S;
                    for &index in &lost[first..] {
                        criterion(ui, index);
                    }
                });
            }
            // Long rubrics lead with the deductions. Full marks stay one click away.
            if g.criteria.len() > 6 && !kept.is_empty() {
                disclosure(
                    ui,
                    ("kept", id),
                    &plural!(
                        kept.len(),
                        "1 criterion earned full points",
                        "{n} criteria earned full points"
                    ),
                    |ui| {
                        for &index in &kept {
                            criterion(ui, index);
                        }
                    },
                );
            } else {
                for &index in &kept {
                    criterion(ui, index);
                }
            }
        });
        shown.response.about(ui, Topic::Grading);
    }

    /// Everything else that was recorded, closed by default.
    fn records(&self, ui: &mut Ui, id: Id) {
        let c = colors(ui);
        let o = self.observation;
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = space::XS;
            if let Some(exec) = &o.execution {
                if let Some(ex) = exec.smallest_failure() {
                    let name = if ex.diagnostic {
                        t!("Smallest observed failure, diagnostic")
                    } else {
                        t!("Smallest observed failure, scored")
                    };
                    let text = t!(
                        "{input} -> expected {expected}, got {actual}",
                        input = format!("{:?}", ex.input),
                        expected = ex.expected,
                        actual = format!("{:?}", ex.actual)
                    );
                    passage(ui, id.with("smallest"), name, &text, None);
                }
                let name = (t!("Tests and diagnostics"), Topic::CodeExecution);
                disclosure(ui, ("execution", id), name, |ui| {
                    // For a program that ran these are its own words.
                    if matches!(
                        exec.status,
                        ExecutionStatus::Disabled | ExecutionStatus::Unavailable
                    ) {
                        hint(ui, say(&exec.diagnostics));
                    }
                    let text = serde_json::to_string_pretty(exec).unwrap_or_default();
                    code(ui, id.with("execution"), &text, None);
                });
            }
            if !o.failed_judgments.is_empty() {
                let name = (
                    t!("Unusable judge responses (grade unchanged)"),
                    Topic::AiJudge,
                );
                disclosure(ui, ("judgments", id), name, |ui| {
                    let text =
                        serde_json::to_string_pretty(&o.failed_judgments).unwrap_or_default();
                    code(ui, id.with("judgments"), &text, None);
                });
            }
            if !o.reviews.is_empty() {
                let name = (t!("Original and review history"), Topic::HumanReview);
                disclosure(ui, ("reviews", id), name, |ui| {
                    let history = serde_json::json!({"original":o.original,"reviews":o.reviews});
                    let text = serde_json::to_string_pretty(&history).unwrap_or_default();
                    code(ui, id.with("reviews"), &text, None);
                });
            }
            let name = (t!("Response metadata"), Topic::Evidence);
            disclosure(ui, ("metadata", id), name, |ui| {
                selectable(ui, |ui| {
                    for row in metadata(&o.response) {
                        ui.label(words(row, Weight::Regular, size::BODY, c.secondary));
                    }
                });
            });
        });
    }
}

/// What a second look at a missed answer found: the content, its format and
/// how the two were told apart.
fn diagnosis(d: &Diagnostic) -> String {
    let content = match d.content {
        Some(true) => t!("Content match"),
        Some(false) => t!("Content mismatch"),
        None if d.unclear() => t!("Content unclear"),
        None => t!("Content unverified"),
    };
    let format = match d.format {
        Some(true) => t!("Format match"),
        Some(false) => t!("Format mismatch"),
        None => t!("Format unverified"),
    };
    let read = d.answer.as_deref();
    let read = read.map_or_else(String::new, |answer| {
        format!("{} · ", t!("Read as {answer}", answer))
    });
    format!("{content} · {format} · {read}{}", say(d.reason))
}

/// What came back with an answer, as `modelshot_engine::display::metadata`
/// says it in English.
fn metadata(r: &Response) -> Vec<String> {
    /// A fact with its value, or the text for a value that nobody gave.
    fn fact<T>(value: Option<T>, known: impl Fn(T) -> String, unknown: &str) -> String {
        value.map_or_else(|| unknown.to_owned(), known)
    }
    let quoted = |text: &Option<String>| text.as_ref().map(|text| format!("{text:?}"));
    let line = |facts: [String; 4]| facts.join(" · ");
    let mut digest = fact(
        quoted(&r.local_digest),
        |digest| t!("local digest {digest}", digest),
        t!("local digest unknown"),
    );
    // Only Ollama says it, so nothing is missing from the others.
    if let Some(level) = quoted(&r.quantization) {
        digest += &format!(" · {}", t!("quantization {level}", level));
    }
    let mut rows = vec![
        line([
            say(r.status.label()).into_owned(),
            fact(
                quoted(&r.returned_model),
                |model| t!("returned {model}", model),
                t!("returned unknown"),
            ),
            fact(
                quoted(&r.model_version),
                |version| t!("version {version}", version),
                t!("version unknown"),
            ),
            fact(
                quoted(&r.request_id),
                |id| t!("request ID {id}", id),
                t!("request ID unknown"),
            ),
        ]),
        line([
            fact(
                quoted(&r.system_fingerprint),
                |fingerprint| t!("Fingerprint {fingerprint}", fingerprint),
                t!("Fingerprint unknown"),
            ),
            digest,
            fact(
                quoted(&r.serving_provider),
                |host| t!("host {host}", host),
                t!("host unknown"),
            ),
            fact(
                quoted(&r.finish_reason),
                |reason| t!("finish {reason}", reason),
                t!("finish unknown"),
            ),
        ]),
        line([
            fact(
                r.latency_ms,
                |ms| t!("Latency {ms} ms", ms = modelshot_lang::whole(ms)),
                t!("Latency unknown"),
            ),
            fact(
                r.usage.input,
                |tokens| t!("tokens in {tokens}", tokens),
                t!("tokens in unknown"),
            ),
            fact(
                r.usage.output,
                |tokens| t!("out {tokens}" as tokens, tokens),
                t!("out unknown" as tokens),
            ),
            fact(
                r.usage.reasoning,
                |tokens| t!("reasoning {tokens}" as tokens, tokens),
                t!("reasoning unknown" as tokens),
            ),
        ]),
    ];
    if !r.prior_failures.is_empty() {
        let failures = r.prior_failures.iter().map(|status| say(status.label()));
        let failures = failures.collect::<Vec<_>>().join(", ");
        rows.push(format!("{} · {failures}", t!("Prior failures")));
    }
    if let Some(charge) = r.usage.charge {
        let source = match charge.source {
            ChargeSource::OpenRouterUsageCost => same!("OpenRouter usage.cost"),
            ChargeSource::OpenRouterGenerationTotalCost => {
                same!("OpenRouter generation total_cost")
            }
        };
        let amount = figure(&charge.usd.to_string());
        let linked = match charge.upstream_byok {
            Some(true) => t!("linked upstream account true"),
            Some(false) => t!("linked upstream account false"),
            None => t!("linked upstream account unknown"),
        };
        rows.push(format!(
            "{} · {linked}",
            t!("USD {amount} via {source}", amount, source)
        ));
    }
    rows
}

/// What a criterion wanted or got. The values of an answer stay as they are,
/// and the grader has words of its own for the rest.
fn checked<'a>(method: Method, rule: &Criterion, value: &'a str) -> Cow<'a, str> {
    let shape = [same!("JSON shape"), same!("Execution and output shape")];
    let none = [same!("<missing>"), same!("<no successful execution>")];
    if method != Method::Deterministic
        || shape.contains(&rule.name.as_str())
        || none.contains(&value)
    {
        say(value)
    } else {
        value.into()
    }
}

/// The name and the reason of a grade for people. Records keep the wording of
/// the grader, which names its method. What a question or a reviewer says
/// about a criterion is shown as it was written.
fn plain_words<'a>(
    task: &Task,
    method: Method,
    rule: &'a Criterion,
) -> (Cow<'a, str>, Cow<'a, str>) {
    let automatic = method == Method::Deterministic;
    if rule.name == same!("BBEH v1 final answer") {
        let reason = if rule.awarded == rule.maximum {
            t!("The final answer is the expected one.")
        } else {
            t!("The final answer is not the expected one.")
        };
        return (t!("Final answer").into(), reason.into());
    }
    let own = match task.rubric {
        Rubric::Written { .. } => true,
        // The others are named after the fields of the object.
        Rubric::JsonFields => automatic && rule.name != same!("JSON shape"),
        _ => false,
    };
    let shown = |text: &'a str, own: bool| if own { text.into() } else { say(text) };
    (shown(&rule.name, own), shown(&rule.explanation, !automatic))
}

/// Small words in a row that flows. They go on below as one piece.
fn whole_words(ui: &mut Ui, text: &str) -> egui::Response {
    let text = words(text, Weight::Regular, size::SMALL, colors(ui).muted);
    ui.add(egui::Label::new(text).extend())
}
