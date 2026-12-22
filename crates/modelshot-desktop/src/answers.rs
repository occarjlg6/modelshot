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
    bench::Task,
    study::{Criterion, Diagnostic, Grade, Method, Observation, Status},
};
use modelshot_engine::{
    diff::{self, Line},
    display::{self, outcome},
    storage::utc,
    view::{Filter, Note, Row, View},
};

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
        let listed = view.listed(filter, &self.filter);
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
                let all = view.listed(Filter::All, &self.filter).len();
                if all > 0 {
                    let detail = match all {
                        1 => "The filter hides 1 answer that matches.".to_owned(),
                        n => format!("The filter hides {n} answers that match."),
                    };
                    empty(ui, Icon::Search, "No matching answers here", &detail);
                    if help::about(ui, Topic::Answers, |ui| way_out(ui, "Search all answers")) {
                        self.reading.filter = Some(Filter::All);
                    }
                    return;
                }
                empty(
                    ui,
                    Icon::Search,
                    "No matching answers",
                    "Search looks at question IDs, categories and skills.",
                );
                if help::about(ui, Topic::Answers, |ui| way_out(ui, "Clear search")) {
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
                .hint_text("Search answers")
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
                (Filter::Changed, "Changed"),
                (Filter::Below, "Below full credit"),
                (Filter::Ungraded, "Ungraded"),
                (Filter::All, "All"),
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
                                    &row.title,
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
                                detail.push_str(&format!("  ·  attempt {}", row.attempt));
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
                        small(ui, format!("{} of {count}", active + 1));
                        if (!view.pair() || row.waiting) && self.reviewable(row) {
                            ui.add_space(6.);
                            let judge = if row.waiting {
                                primary(ui, "Judge this answer")
                                    .on_hover_text("Say whether it meets each criterion, and why.")
                            } else {
                                secondary(ui, "Review answer").on_hover_text(
                                    "Record a human verdict with evidence. The original grade is kept.",
                                )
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
        let width = ui.available_width();
        let gap = 20.;
        let Some((a, before)) = a.as_ref().filter(|_| view.pair()).and_then(|a| {
            let (_, observation) = a.study()?.run().rows().nth(row.index)?;
            Some((a, observation))
        }) else {
            // One answer: the question and the response face each other.
            let side = Side::new(None, &b.entry, task, after, None);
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
        let difference = self.difference(row, &view.key, before, after);
        let marks =
            |side: fn(&diff::Diff) -> &Vec<Line>| difference.as_deref().map(|d| side(d).as_slice());
        let left = Side::new(Some("Before"), &a.entry, task, before, marks(|d| &d.before));
        let right = Side::new(Some("After"), &b.entry, task, after, marks(|d| &d.after));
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
                    "The words are identical. Only line breaks differ, such as one at the end.",
                );
            }
        } else if before.response.raw.is_some() && before.response.raw == after.response.raw {
            hint(ui, "Both responses are identical, character by character.");
        }
    }

    /// The textual difference of the pair on screen, computed once.
    fn difference(
        &mut self,
        row: &Row,
        view: &(Option<String>, String),
        before: &Observation,
        after: &Observation,
    ) -> Option<Arc<diff::Diff>> {
        let (Some(left), Some(right)) = (&before.response.raw, &after.response.raw) else {
            return None;
        };
        if left == right {
            return None;
        }
        let key = format!("{view:?}/{}/{}", row.id, row.attempt);
        if let Some((known, difference)) = &self.reading.difference
            && *known == key
        {
            return Some(difference.clone());
        }
        let difference = Arc::new(diff::compare(left, right));
        self.reading.difference = Some((key, difference.clone()));
        Some(difference)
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
        ("Next answer  (↓ or J)", 1.)
    } else {
        ("Previous answer  (↑ or K)", -1.)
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
    handle.widget_info(|| WidgetInfo::slider(true, width.into(), "Width of the answer list"));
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
                let name = listed.get(active).map_or("Answers".to_owned(), |row| {
                    format!("Answers, {}, {}", row.id, row.sign.label())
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
pub(super) fn noted(note: Note) -> &'static str {
    match note {
        Note::Unanswered(status) => outcome(status).0,
        Note::ToJudge => "To judge",
        Note::Ungraded => "Ungraded",
        Note::FormatOnly => "Format-only",
        Note::NewlyUngraded => "Newly ungraded",
        Note::NewlyGraded => "Newly graded",
        Note::MethodChanged => "Grading method changed",
    }
}

fn list_row(ui: &Ui, view: &View, row: &Row, rect: Rect, c: &Palette) {
    let painter = ui.painter();
    let sign = Rect::from_center_size(pos2(rect.left() + 20., rect.center().y), vec2(20., 20.));
    row.sign.paint(painter, sign, c);
    let (upper, lower) = (rect.top() + 16., rect.top() + 33.);
    let right = rect.right() - 10.;
    let score = if row.ungraded {
        "No grade".to_owned()
    } else {
        pct(row.after)
    };
    let ink = if row.ungraded { c.warn } else { c.ink };
    let score = figures(ui, &score, &medium(size::SMALL), ink);
    let taken = score.size().x;
    painter.galley(pos2(right - taken, upper - score.size().y / 2.), score, ink);
    let (note, tint) = match row.note {
        Some(note) if row.ungraded => (noted(note).to_owned(), c.warn),
        Some(note) => (noted(note).to_owned(), c.muted),
        None if view.pair() && row.changed => (format!("was {}", pct(row.before)), c.muted),
        None => (String::new(), c.muted),
    };
    let note = truncated(ui, &note, regular(size::TINY), tint, rect.width() * 0.46);
    let width = note.size().x;
    painter.galley(pos2(right - width, lower - note.size().y / 2.), note, tint);
    let left = rect.left() + 40.;
    let name = truncated(
        ui,
        &row.title,
        medium(size::BODY),
        c.ink,
        right - taken - 10. - left,
    );
    painter.galley(pos2(left, upper - name.size().y / 2.), name, c.ink);
    // The attempt is all that tells two rows of one question apart, so it
    // gets shorter first, and then the ID gives it the room.
    let room = right - width - 10. - left;
    let fit = |text: &str, room| truncated(ui, text, regular(size::TINY), c.muted, room);
    let ends = if view.repeats > 1 {
        let attempt = row.attempt;
        vec![
            format!(" · attempt {attempt}"),
            format!(" · {attempt}/{}", view.repeats),
        ]
    } else {
        vec![String::new()]
    };
    let ends = ends.iter().map(|end| fit(end, f32::INFINITY));
    let ends: Vec<_> = ends.collect();
    let id = fit(&row.id, f32::INFINITY).size().x;
    let whole = ends.iter().find(|end| id + end.size().x <= room);
    if let Some(end) = whole.or(ends.last()).cloned() {
        let id = fit(&row.id, room - end.size().x);
        let at = pos2(left, lower - id.size().y / 2.);
        let next = at + vec2(id.size().x, 0.);
        painter.galley(at, id, c.muted);
        painter.galley(next, end, c.muted);
    }
}

fn question(ui: &mut Ui, id: Id, task: &Task) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 10.;
        passage(ui, id.with("prompt"), "Question", &task.prompt, None);
        passage(
            ui,
            id.with("reference"),
            "Expected answer",
            &task.reference,
            None,
        );
        if !task.rationale.is_empty() {
            selectable(ui, |ui| hint(ui, &task.rationale));
        }
    });
}

/// What a reviewer needs to see while judging one answer.
pub(super) fn judged(ui: &mut Ui, task: &Task, observation: &Observation) {
    let id = Id::unique(("judged", &task.id, observation.attempt));
    let response = observation.response.raw.as_deref().unwrap_or_default();
    passage(ui, id.with("response"), "Model response", response, None);
    question(ui, id, task);
}

/// Who or what gave a grade, and what that means.
fn grader(method: Method) -> (&'static str, &'static str) {
    match method {
        Method::Deterministic => (
            "Automatic check",
            "Deterministic. The same answer always gets the same score.",
        ),
        Method::Human => ("Human review", "A person judged this answer."),
        Method::Ai => ("AI judge", "Another model judged this answer."),
    }
}

/// One recorded response with the reasons for its score.
struct Side<'a> {
    role: Option<&'static str>,
    entry: &'a Entry,
    observation: &'a Observation,
    grade: Option<std::borrow::Cow<'a, Grade>>,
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
        marks: Option<&'a [Line]>,
    ) -> Self {
        Self {
            role,
            entry,
            observation,
            grade: observation.effective(task, None),
            diagnostic: observation.diagnostic(task, None),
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
            Some(raw) => passage(ui, id.with("response"), "Model response", raw, self.marks),
            None => {
                ui.vertical(|ui| {
                    // As tall as the row of a passage, so both sides line up.
                    ui.spacing_mut().item_spacing.y = 5.;
                    let status = self.observation.response.status;
                    line(ui, 22., |ui| {
                        caption(ui, "No response");
                        small(ui, status.label());
                        help::sign(ui, Topic::Statuses);
                    });
                    callout(ui, Tone::Neutral, outcome(status).1);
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
                let name = ("No score", Topic::Grading);
                help::named(ui, name.into(), 18., |ui, name| caption(ui, name));
            } else {
                line(ui, 18., |ui| {
                    let (name, meaning) = grader(g.method);
                    caption(ui, "Why this score");
                    small(ui, name).on_hover_text(meaning);
                    help::sign(ui, Topic::Grading);
                });
            }
            if let Some(d) = &self.diagnostic {
                ui.label(words(d.label(), Weight::Medium, size::BODY, c.ink));
            }
            let response = &self.observation.response;
            match self.observation.unscored(g) {
                None => {}
                Some(reason) if response.status == Status::Complete => {
                    callout(ui, Tone::Warn, reason);
                }
                // The text of an unfinished answer is shown but never graded.
                Some(_) if response.raw.is_some() => {
                    let (_, what) = outcome(response.status);
                    callout(
                        ui,
                        Tone::Warn,
                        &format!("{what} It is left out of the score."),
                    );
                }
                Some(_) => hint(
                    ui,
                    "Left out of the score. A missing answer does not count as wrong.",
                ),
            }
            let criterion = |ui: &mut Ui, index: usize| {
                let rule = &g.criteria[index];
                let full = rule.awarded == rule.maximum;
                ui.horizontal_top(|ui| {
                    mark_sized(ui, if full { Sign::Full } else { Sign::Below }, 18.);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 3.;
                        let (name, explanation) = plain_words(rule);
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
                    let text = format!("Expected {:?}\nActual   {:?}", rule.expected, rule.actual);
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
                let more = format!("{} more criteria lost points", lost.len() - first);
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
                    &match kept.len() {
                        1 => "1 criterion earned full points".to_owned(),
                        n => format!("{n} criteria earned full points"),
                    },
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
                        "Smallest observed failure, diagnostic"
                    } else {
                        "Smallest observed failure, scored"
                    };
                    let text = format!(
                        "{:?} -> expected {}, got {:?}",
                        ex.input, ex.expected, ex.actual
                    );
                    passage(ui, id.with("smallest"), name, &text, None);
                }
                let name = ("Tests and diagnostics", Topic::CodeExecution);
                disclosure(ui, ("execution", id), name, |ui| {
                    let text = serde_json::to_string_pretty(exec).unwrap_or_default();
                    code(ui, id.with("execution"), &text, None);
                });
            }
            if !o.failed_judgments.is_empty() {
                let name = ("Unusable judge responses (grade unchanged)", Topic::AiJudge);
                disclosure(ui, ("judgments", id), name, |ui| {
                    let text =
                        serde_json::to_string_pretty(&o.failed_judgments).unwrap_or_default();
                    code(ui, id.with("judgments"), &text, None);
                });
            }
            if !o.reviews.is_empty() {
                let name = ("Original and review history", Topic::HumanReview);
                disclosure(ui, ("reviews", id), name, |ui| {
                    let history = serde_json::json!({"original":o.original,"reviews":o.reviews});
                    let text = serde_json::to_string_pretty(&history).unwrap_or_default();
                    code(ui, id.with("reviews"), &text, None);
                });
            }
            let name = ("Response metadata", Topic::Evidence);
            disclosure(ui, ("metadata", id), name, |ui| {
                selectable(ui, |ui| {
                    for row in display::metadata(&o.response) {
                        ui.label(words(row, Weight::Regular, size::BODY, c.secondary));
                    }
                });
            });
        });
    }
}

/// The name and the reason of a grade for people. Records keep the wording of
/// the grader, which names its method.
fn plain_words(rule: &Criterion) -> (&str, &str) {
    if rule.name != "BBEH v1 final answer" {
        return (&rule.name, &rule.explanation);
    }
    let reason = if rule.awarded == rule.maximum {
        "The final answer is the expected one."
    } else {
        "The final answer is not the expected one."
    };
    ("Final answer", reason)
}
