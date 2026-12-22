//! Verbatim evidence: prompts, references, model responses and test output.
//!
//! Text is shown exactly as recorded. It wraps inside its block, can be
//! selected or copied whole, and long content opens on request.
use crate::diff::Line;
use crate::icons::{self, Icon};
use crate::style::*;
use crate::widgets::*;
use eframe::egui::{
    self, Color32, Id, Margin, Rect, Role, Sense, Stroke, TextFormat, Ui, WidgetInfo,
    text::LayoutJob, vec2,
};

const PREVIEW_LINES: usize = 18;
const PREVIEW_BYTES: usize = 2400;
/// Height of one line of code, which gives wrapped lines room to breathe.
const LEADING: f32 = 18.;

/// A named block of evidence with a button that copies all of it.
pub fn passage(ui: &mut Ui, id: Id, name: &str, text: &str, marks: Option<&[Line]>) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 5.;
        egui::Sides::new().height(22.).show(
            ui,
            |ui| caption(ui, name),
            |ui| copy_button(ui, id, name, text),
        );
        code(ui, id, text, marks);
    });
}

fn copy_button(ui: &mut Ui, id: Id, name: &str, text: &str) {
    let c = colors(ui);
    let (rect, response) = ui.allocate_exact_size(vec2(24., 22.), Sense::click());
    let label = format!("Copy {}", name.to_lowercase());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &label));
    let stamp = id.with("copied");
    let now = ui.input(|i| i.time);
    if response.clicked() {
        ui.ctx().copy_text(text.to_owned());
        ui.data_mut(|d| d.insert_temp(stamp, now));
    }
    let done = ui
        .data(|d| d.get_temp::<f64>(stamp))
        .is_some_and(|at| now - at < 1.6);
    if done {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(400));
    }
    let near = hover_fade(ui, &response);
    let painter = ui.painter();
    painter.rect_filled(rect, 5, c.hover.gamma_multiply(near));
    if response.has_focus() {
        focus_ring(painter, rect, 5, c);
    }
    let (icon, ink) = if done {
        (Icon::Check, c.good)
    } else {
        (Icon::Copy, c.muted.lerp_to_gamma(c.ink, near))
    };
    icons::paint_at(painter, rect.center(), 14., icon, ink);
    response.on_hover_text(if done { "Copied".to_owned() } else { label });
}

/// Lay out the visible text, with the differing words of each line tinted.
fn layout(text: &str, marks: Option<&[Line]>, font: egui::FontId, c: &Palette) -> LayoutJob {
    let plain = TextFormat {
        font_id: font,
        color: c.ink,
        line_height: Some(LEADING),
        ..Default::default()
    };
    let marked = TextFormat {
        background: c.differs_words,
        ..plain.clone()
    };
    let mut job = LayoutJob::default();
    let Some(marks) = marks else {
        job.append(text, 0., plain);
        return job;
    };
    for (i, line) in text.split_inclusive('\n').enumerate() {
        let mut at = 0;
        for range in marks.get(i).map_or(&[][..], |mark| &mark.words) {
            // A preview may end in the middle of a marked line.
            let end = range.end.min(line.len());
            if let (Some(before), Some(differs)) =
                (line.get(at..range.start), line.get(range.start..end))
            {
                job.append(before, 0., plain.clone());
                job.append(differs, 0., marked.clone());
                at = end;
            }
        }
        job.append(&line[at..], 0., plain.clone());
    }
    job
}

/// Evidence without a name of its own. `marks` tints lines, and the words in
/// them, that differ from the answer beside it.
pub fn code(ui: &mut Ui, id: Id, text: &str, marks: Option<&[Line]>) {
    let c = colors(ui);
    let lines = text.lines().count();
    let long = lines > PREVIEW_LINES + 6 || text.len() > PREVIEW_BYTES + 800;
    let mut expanded = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    let shown = if long && !expanded {
        let mut end = text
            .match_indices('\n')
            .nth(PREVIEW_LINES - 1)
            .map_or(text.len(), |(i, _)| i)
            .min(PREVIEW_BYTES);
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        &text[..end]
    } else {
        text
    };
    egui::Frame::new()
        .fill(c.sunken)
        .stroke(Stroke::new(1.0_f32, c.line))
        .corner_radius(8)
        .inner_margin(Margin::symmetric(13, 10))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            if shown.is_empty() {
                hint(ui, "Empty text");
                return;
            }
            let font = egui::TextStyle::Monospace.resolve(ui.style());
            let bounds = ui.max_rect();
            let (origin, galley, response) = egui::Label::new(layout(shown, marks, font, c))
                .wrap()
                .selectable(true)
                .layout_in_ui(ui);
            if let Some(marks) = marks
                && ui.is_rect_visible(response.rect)
            {
                let mut line = 0;
                for placed in &galley.rows {
                    if marks.get(line).is_some_and(|mark| mark.changed) {
                        let top = origin.y + placed.pos.y;
                        let band = Rect::from_x_y_ranges(
                            bounds.left() - 12.0..=bounds.right() + 12.,
                            top..=top + placed.row.size.y,
                        );
                        ui.painter().rect_filled(band, 0, c.differs);
                        ui.painter().rect_filled(
                            Rect::from_min_size(band.min, vec2(3., band.height())),
                            0,
                            c.warn_mark,
                        );
                    }
                    line += usize::from(placed.ends_with_newline);
                }
            }
            if ui.is_rect_visible(response.rect) {
                egui::text_selection::LabelSelectionState::label_text_selection(
                    ui,
                    &response,
                    origin,
                    galley,
                    c.ink,
                    Stroke::NONE,
                );
            }
            if long {
                let below = marks.is_some_and(|marks| {
                    let seen = shown.lines().count();
                    marks.iter().skip(seen).any(|line| line.changed)
                });
                let mut label = if expanded {
                    "Show less".to_owned()
                } else if lines > PREVIEW_LINES {
                    format!("Show all {lines} lines")
                } else {
                    "Show the whole text".to_owned()
                };
                if below {
                    label.push_str("  ·  more differences below");
                }
                if ui
                    .link(words(label, Weight::Medium, size::SMALL, c.accent))
                    .clicked()
                {
                    expanded = !expanded;
                    ui.data_mut(|d| d.insert_temp(id, expanded));
                }
            }
        });
}

/// The key to the tint used by `code`, shown once under a pair of answers.
pub fn difference_key(ui: &mut Ui) {
    let c = colors(ui);
    ui.horizontal_wrapped(|ui| {
        let (swatch, _) = ui.allocate_exact_size(vec2(16., 14.), Sense::hover());
        ui.painter().rect_filled(swatch, 0, c.differs);
        ui.painter().rect_filled(
            Rect::from_min_size(swatch.min, vec2(3., swatch.height())),
            0,
            c.warn_mark,
        );
        ui.painter().rect_filled(
            Rect::from_center_size(swatch.center() + vec2(2., 0.), vec2(7., 8.)),
            1,
            c.differs_words,
        );
        small(
            ui,
            "Tinted text differs between the two responses. The comparison is textual and does not affect any score.",
        );
    });
}

/// Text that names a recorded value, for the few places outside a block.
pub fn recorded(text: impl Into<String>, color: Color32) -> egui::RichText {
    words(text, Weight::Regular, size::BODY, color)
}
