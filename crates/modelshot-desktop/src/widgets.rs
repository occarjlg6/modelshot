//! Reusable presentation components built from the tokens in `style`.
//!
//! Pages compose these instead of styling egui widgets inline, which keeps
//! sizes, radii, states and feedback consistent across the application.
use crate::icons::{self, Icon};
use crate::style::*;
use eframe::egui::{
    self, Color32, Id, Margin, Rect, Response, RichText, Sense, Shape, Stroke, StrokeKind, Ui,
    collapsing_header::CollapsingState, pos2, vec2,
};

/// A semantic tone. Components pair it with an icon or a word.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    Neutral,
    Accent,
    Good,
    Warn,
    Bad,
}

impl Tone {
    pub fn ink(self) -> Color32 {
        match self {
            Self::Neutral => SECONDARY,
            Self::Accent => ACCENT,
            Self::Good => GOOD,
            Self::Warn => WARN,
            Self::Bad => BAD,
        }
    }

    pub fn soft(self) -> Color32 {
        match self {
            Self::Neutral => SUNKEN,
            Self::Accent => ACCENT_SOFT,
            Self::Good => GOOD_SOFT,
            Self::Warn => WARN_SOFT,
            Self::Bad => BAD_SOFT,
        }
    }
}

/// The one filled button on a screen. It names the next step.
///
/// While disabled it turns gray instead of a faded accent, so the label stays
/// readable and the button does not look ready.
pub fn primary(ui: &mut Ui, text: &str) -> Response {
    ui.scope(|ui| {
        let enabled = ui.is_enabled();
        if !enabled {
            ui.set_opacity(0.85);
        }
        let w = &mut ui.visuals_mut().widgets;
        for (state, fill) in [
            (&mut w.inactive, ACCENT),
            (&mut w.hovered, ACCENT_HOVER),
            (&mut w.active, ACCENT_HOVER),
        ] {
            state.weak_bg_fill = fill;
            state.bg_stroke = Stroke::NONE;
            state.fg_stroke.color = WHITE;
        }
        // On a filled button the focus outline needs a darker color.
        w.active.bg_stroke = Stroke::new(2.0_f32, INK);
        if !enabled {
            for state in [&mut w.inactive, &mut w.noninteractive] {
                state.weak_bg_fill = LINE;
                state.bg_stroke = Stroke::NONE;
                state.fg_stroke.color = MUTED;
            }
        }
        ui.add(egui::Button::new(text).min_size(vec2(96., CONTROL + 2.)))
    })
    .inner
}

/// A bordered button for ordinary actions. Its label identifies it, so the
/// outline stays lighter than that of a field.
pub fn secondary(ui: &mut Ui, text: &str) -> Response {
    outlined(ui, text, CONTROL)
}

/// A bordered button that sits beside a `primary` one and matches its height.
pub fn companion(ui: &mut Ui, text: &str) -> Response {
    outlined(ui, text, CONTROL + 2.)
}

fn outlined(ui: &mut Ui, text: &str, height: f32) -> Response {
    ui.scope(|ui| {
        ui.visuals_mut().widgets.inactive.bg_stroke.color = LINE_STRONG;
        ui.add(egui::Button::new(text).min_size(vec2(0., height)))
    })
    .inner
}

/// A borderless button for low priority actions beside content.
pub fn quiet(ui: &mut Ui, text: &str) -> Response {
    ui.scope(|ui| {
        let w = &mut ui.visuals_mut().widgets;
        w.inactive.weak_bg_fill = Color32::TRANSPARENT;
        w.inactive.bg_stroke = Stroke::NONE;
        w.inactive.fg_stroke.color = SECONDARY;
        w.hovered.weak_bg_fill = HOVER;
        w.hovered.bg_stroke = Stroke::NONE;
        ui.add(egui::Button::new(text))
    })
    .inner
}

/// A button with a leading line icon. `framed` draws the ordinary border.
pub fn icon_button(ui: &mut Ui, icon: Icon, text: &str, framed: bool) -> Response {
    let font = egui::TextStyle::Button.resolve(ui.style());
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, INK);
    let pad = ui.spacing().button_padding.x;
    let width = pad * 2. + 16. + 7. + galley.size().x;
    let (rect, response) = ui.allocate_exact_size(vec2(width, CONTROL), Sense::click());
    if ui.is_rect_visible(rect) {
        let visuals = ui.style().interact(&response);
        let focused = response.has_focus();
        let idle = !focused && !response.hovered();
        let (fill, stroke) = if framed && idle {
            (visuals.weak_bg_fill, Stroke::new(1.0_f32, LINE_STRONG))
        } else if framed {
            (visuals.weak_bg_fill, visuals.bg_stroke)
        } else if focused {
            (HOVER, visuals.bg_stroke)
        } else if response.hovered() {
            (HOVER, Stroke::NONE)
        } else {
            (Color32::TRANSPARENT, Stroke::NONE)
        };
        let painter = ui.painter();
        painter.rect(rect, RADIUS, fill, stroke, StrokeKind::Inside);
        let slot = Rect::from_center_size(
            pos2(rect.left() + pad + 8., rect.center().y),
            vec2(16., 16.),
        );
        icons::paint(painter, slot, icon, SECONDARY);
        painter.galley(
            pos2(slot.right() + 7., rect.center().y - galley.size().y / 2.),
            galley,
            INK,
        );
    }
    response
}

/// A short state label. The word carries the meaning, the tint supports it.
pub fn tag(ui: &mut Ui, text: &str, tone: Tone) -> Response {
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        egui::FontId::proportional(11.5),
        tone.ink(),
    );
    let (rect, response) = ui.allocate_exact_size(vec2(galley.size().x + 12., 20.), Sense::hover());
    if ui.is_rect_visible(rect) {
        let stroke = if tone == Tone::Neutral {
            Stroke::new(1.0_f32, LINE)
        } else {
            Stroke::NONE
        };
        ui.painter()
            .rect(rect, 4, tone.soft(), stroke, StrokeKind::Inside);
        ui.painter().galley(
            pos2(rect.left() + 6., rect.center().y - galley.size().y / 2.),
            galley,
            tone.ink(),
        );
    }
    response
}

/// A full width notice with an icon. Use for states that need attention.
pub fn callout(ui: &mut Ui, tone: Tone, text: &str) {
    callout_with(ui, tone, text, |_| {});
}

pub fn callout_with(ui: &mut Ui, tone: Tone, text: &str, actions: impl FnOnce(&mut Ui)) {
    let icon = match tone {
        Tone::Warn | Tone::Bad => Icon::Warning,
        Tone::Good => Icon::Check,
        Tone::Neutral | Tone::Accent => Icon::Info,
    };
    egui::Frame::new()
        .fill(tone.soft())
        .corner_radius(8)
        .inner_margin(Margin::symmetric(12, 9))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_top(|ui| {
                ui.add_space(1.);
                icons::icon(ui, icon, 16., tone.ink());
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 6.;
                    ui.label(RichText::new(text).color(INK));
                    actions(ui);
                });
            });
        });
}

/// Mutually exclusive views of the same content.
pub fn segmented<T: Copy + PartialEq>(ui: &mut Ui, value: &mut T, options: &[(T, String)]) {
    egui::Frame::new()
        .fill(HOVER)
        .corner_radius(8)
        .inner_margin(2)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.;
                for (option, label) in options {
                    let selected = value == option;
                    let text = RichText::new(label).size(13.).color(if selected {
                        INK
                    } else {
                        SECONDARY
                    });
                    let button = egui::Button::new(text)
                        .fill(if selected {
                            SURFACE
                        } else {
                            Color32::TRANSPARENT
                        })
                        .stroke(if selected {
                            Stroke::new(1.0_f32, LINE_STRONG)
                        } else {
                            Stroke::NONE
                        })
                        .corner_radius(6)
                        .min_size(vec2(0., CONTROL - 4.));
                    if ui.add(button).clicked() {
                        *value = *option;
                    }
                }
            });
        });
}

/// A white surface for one self-contained group. Use sparingly.
pub fn card<R>(ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(SURFACE)
        .stroke(Stroke::new(1.0_f32, LINE))
        .corner_radius(RADIUS_LARGE)
        .inner_margin(16)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            contents(ui)
        })
        .inner
}

/// A caption stacked above a control.
pub fn field<R>(ui: &mut Ui, label: &str, contents: impl FnOnce(&mut Ui) -> R) -> R {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 5.;
        field_label(ui, label);
        contents(ui)
    })
    .inner
}

/// A title on the left and that page's actions on the right.
pub fn page_header(ui: &mut Ui, text: &str, actions: impl FnOnce(&mut Ui)) {
    egui::Sides::new()
        .height(CONTROL + 4.)
        .show(ui, |ui| title(ui, text), actions);
}

/// A small circle with an information icon that explains a term on hover.
pub fn explain(ui: &mut Ui, text: &str) {
    icons::icon(ui, Icon::Info, 14., MUTED).on_hover_text(text);
}

/// A full width row that reacts to the pointer and keyboard as one target.
/// Labels inside stay non-selectable so a click anywhere reaches the row.
pub fn row(ui: &mut Ui, id: Id, contents: impl FnOnce(&mut Ui)) -> Response {
    let background = ui.painter().add(Shape::Noop);
    let response = ui
        .scope_builder(
            egui::UiBuilder::new().scope_id(id).sense(Sense::click()),
            |ui| {
                egui::Frame::new()
                    .inner_margin(Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.set_min_height(24.);
                            contents(ui);
                        });
                    });
            },
        )
        .response;
    let fill = if response.is_pointer_button_down_on() {
        HOVER
    } else if response.hovered() {
        SUNKEN
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().set(
        background,
        egui::epaint::RectShape::filled(response.rect, RADIUS, fill),
    );
    if response.has_focus() {
        ui.painter().rect_stroke(
            response.rect,
            RADIUS,
            Stroke::new(2.0_f32, ACCENT),
            StrokeKind::Inside,
        );
    }
    response
}

/// A row that opens its details in place. The whole row is the target.
pub fn fold<R>(
    ui: &mut Ui,
    id: Id,
    default_open: bool,
    header: impl FnOnce(&mut Ui),
    body: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    let mut state = CollapsingState::load_with_default_open(ui.ctx(), id, default_open);
    let openness = state.openness(ui.ctx());
    let response = row(ui, id.with("row"), |ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(12., 18.), Sense::hover());
        icons::chevron(ui.painter(), rect.center(), openness, MUTED);
        header(ui);
    });
    if response.clicked() {
        state.toggle(ui);
    }
    state.show_body_unindented(ui, body).map(|r| r.inner)
}

/// A quiet text toggle for optional detail. Closed by default, so the
/// ordinary path stays short and the advanced path stays one click away.
pub fn disclosure<R>(
    ui: &mut Ui,
    salt: impl std::hash::Hash + std::fmt::Debug,
    text: &str,
    body: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    let id = Id::unique(("disclosure", salt));
    let mut state = CollapsingState::load_with_default_open(ui.ctx(), id, false);
    let openness = state.openness(ui.ctx());
    let font = egui::FontId::proportional(13.5);
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font, SECONDARY);
    let size = vec2(18. + galley.size().x + 6., CONTROL - 4.);
    let (_, rect) = ui.allocate_space(size);
    let response = ui.interact(rect, id.with("toggle"), Sense::click());
    if response.clicked() {
        state.toggle(ui);
    }
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        if response.hovered() || response.has_focus() {
            painter.rect_filled(rect.expand2(vec2(4., 0.)), RADIUS, HOVER);
        }
        if response.has_focus() {
            painter.rect_stroke(
                rect.expand2(vec2(4., 0.)),
                RADIUS,
                Stroke::new(2.0_f32, ACCENT),
                StrokeKind::Inside,
            );
        }
        icons::chevron(
            painter,
            pos2(rect.left() + 6., rect.center().y),
            openness,
            SECONDARY,
        );
        painter.galley(
            pos2(rect.left() + 18., rect.center().y - galley.size().y / 2.),
            galley,
            SECONDARY,
        );
    }
    state
        .show_body_unindented(ui, |ui| {
            ui.indent(id.with("body"), |ui| {
                ui.add_space(2.);
                let inner = body(ui);
                ui.add_space(4.);
                inner
            })
            .inner
        })
        .map(|r| r.inner)
}

/// A thin horizontal score meter. `reference` marks an earlier value.
pub fn meter(ui: &mut Ui, width: f32, value: Option<f64>, reference: Option<f64>, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 10.), Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let track = Rect::from_center_size(rect.center(), vec2(rect.width(), 4.));
    let painter = ui.painter();
    painter.rect_filled(track, 2, LINE);
    if let Some(value) = value {
        let mut fill = track;
        fill.set_width((track.width() * value.clamp(0., 1.) as f32).max(2.));
        painter.rect_filled(fill, 2, color);
    }
    if let Some(reference) = reference {
        let x = track.left() + track.width() * reference.clamp(0., 1.) as f32;
        painter.line_segment(
            [pos2(x, rect.top()), pos2(x, rect.bottom())],
            Stroke::new(1.5, SECONDARY),
        );
    }
}

/// What happened to one answer. Drawn as a tinted disc with a line icon,
/// and always accompanied by a word in the same row.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sign {
    Full,
    Below,
    Ungraded,
    Lower,
    Higher,
    Same,
}

impl Sign {
    pub fn label(self) -> &'static str {
        match self {
            Self::Full => "Full credit",
            Self::Below => "Below full credit",
            Self::Ungraded => "Ungraded",
            Self::Lower => "Scored lower",
            Self::Higher => "Scored higher",
            Self::Same => "Unchanged score",
        }
    }
}

pub fn mark(ui: &mut Ui, mark: Sign) -> Response {
    let (icon, tone) = match mark {
        Sign::Full => (Icon::Check, Tone::Good),
        Sign::Below => (Icon::Cross, Tone::Bad),
        Sign::Ungraded => (Icon::Dash, Tone::Warn),
        Sign::Lower => (Icon::Down, Tone::Bad),
        Sign::Higher => (Icon::Up, Tone::Good),
        Sign::Same => (Icon::Equal, Tone::Neutral),
    };
    let (rect, response) = ui.allocate_exact_size(vec2(20., 20.), Sense::hover());
    if ui.is_rect_visible(rect) {
        let fill = if tone == Tone::Neutral {
            HOVER
        } else {
            tone.soft()
        };
        ui.painter().circle_filled(rect.center(), 10., fill);
        icons::paint(ui.painter(), rect.shrink(4.), icon, tone.ink());
    }
    response.on_hover_text(mark.label())
}

/// Allow selecting and copying text inside evidence blocks.
pub fn selectable<R>(ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> R {
    ui.scope(|ui| {
        ui.style_mut().interaction.selectable_labels = true;
        contents(ui)
    })
    .inner
}

const PREVIEW_LINES: usize = 18;
const PREVIEW_BYTES: usize = 2400;

/// Verbatim text such as a prompt, a reference or a model response.
///
/// The text wraps inside the block, can be selected and copied, and long
/// content opens on request. `changed` marks lines that differ from the
/// answer beside it, with a tint and a bar in the margin.
pub fn code(ui: &mut Ui, id: Id, text: &str, changed: Option<&[bool]>) {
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
        .fill(SUNKEN)
        .corner_radius(RADIUS)
        .inner_margin(Margin::symmetric(12, 9))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let job = egui::text::LayoutJob::simple(
                shown.to_owned(),
                egui::TextStyle::Monospace.resolve(ui.style()),
                INK,
                ui.available_width(),
            );
            let bounds = ui.max_rect();
            let (origin, galley, response) = egui::Label::new(job)
                .wrap()
                .selectable(true)
                .layout_in_ui(ui);
            if let Some(changed) = changed
                && ui.is_rect_visible(response.rect)
            {
                let mut line = 0;
                for placed in &galley.rows {
                    if changed.get(line).copied().unwrap_or(false) {
                        let band = Rect::from_x_y_ranges(
                            bounds.left() - 9.0..=bounds.right() + 9.,
                            origin.y + placed.pos.y..=origin.y + placed.pos.y + placed.row.size.y,
                        );
                        ui.painter().rect_filled(band, 2, WARN_SOFT);
                        ui.painter().rect_filled(
                            Rect::from_min_size(band.min, vec2(3., band.height())),
                            1,
                            WARN,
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
                    INK,
                    Stroke::NONE,
                );
            }
            if long {
                let label = if expanded {
                    "Show less".to_owned()
                } else {
                    format!("Show all {lines} lines")
                };
                if ui.link(RichText::new(label).size(size::SMALL)).clicked() {
                    expanded = !expanded;
                    ui.data_mut(|d| d.insert_temp(id, expanded));
                }
            }
        });
}

/// One line of text cut with an ellipsis at `width`, for custom painting.
pub fn truncated(
    ui: &Ui,
    text: &str,
    font: egui::FontId,
    color: Color32,
    width: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap.max_width = width.max(8.);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    ui.fonts_mut(|fonts| fonts.layout_job(job))
}

/// A centered message for a screen with nothing to list yet.
pub fn empty(ui: &mut Ui, title: &str, detail: &str) {
    ui.add_space(space::XXL);
    ui.vertical_centered(|ui| {
        ui.label(RichText::new(title).size(size::HEADING).color(INK));
        hint(ui, detail);
    });
}

/// A hairline between rows of a list.
pub fn divider(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.), Sense::hover());
    ui.painter().rect_filled(rect, 0, LINE);
}

/// A single line input with the shared control height.
pub fn input(text: &mut dyn egui::TextBuffer) -> egui::TextEdit<'_> {
    egui::TextEdit::singleline(text).margin(Margin::symmetric(8, 7))
}

/// A multiline input with the same padding as `input`.
pub fn text_area(text: &mut dyn egui::TextBuffer, rows: usize) -> egui::TextEdit<'_> {
    egui::TextEdit::multiline(text)
        .margin(Margin::symmetric(8, 6))
        .desired_rows(rows)
        .desired_width(f32::INFINITY)
}

/// A labelled control of fixed width. Several of these flow and wrap inside
/// `ui.horizontal_wrapped`, which keeps a form aligned at every window size.
pub fn cell<R>(ui: &mut Ui, width: f32, label: &str, contents: impl FnOnce(&mut Ui) -> R) -> R {
    ui.allocate_ui_with_layout(
        vec2(width, 52.),
        egui::Layout::top_down(egui::Align::Min),
        |ui| {
            ui.set_width(width);
            ui.spacing_mut().item_spacing.y = 5.;
            field_label(ui, label);
            contents(ui)
        },
    )
    .inner
}

/// The name of a group of controls on a form.
pub fn section(ui: &mut Ui, text: &str) {
    ui.add_space(space::M);
    ui.label(RichText::new(text).size(size::HEADING).color(INK));
    ui.add_space(2.);
}

/// One choice in a small set of mutually exclusive options. The selected
/// tile carries a check mark as well as the accent outline.
pub fn tile(ui: &mut Ui, width: f32, selected: bool, name: &str, detail: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(width, 56.), Sense::click());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let (fill, stroke) = if selected {
            (ACCENT_SOFT, Stroke::new(1.5, ACCENT))
        } else if response.hovered() {
            (SUNKEN, Stroke::new(1.0_f32, MUTED))
        } else {
            (SURFACE, Stroke::new(1.0_f32, LINE_STRONG))
        };
        painter.rect(rect, 8, fill, stroke, StrokeKind::Inside);
        if response.has_focus() {
            painter.rect_stroke(rect, 8, Stroke::new(2.0_f32, ACCENT), StrokeKind::Inside);
        }
        let room = rect.width() - 24. - if selected { 22. } else { 0. };
        let title = truncated(ui, name, egui::FontId::proportional(14.5), INK, room);
        let note = truncated(
            ui,
            detail,
            egui::FontId::proportional(size::SMALL),
            SECONDARY,
            room,
        );
        painter.galley(pos2(rect.left() + 12., rect.top() + 9.), title, INK);
        painter.galley(pos2(rect.left() + 12., rect.top() + 30.), note, SECONDARY);
        if selected {
            let slot =
                Rect::from_center_size(pos2(rect.right() - 18., rect.center().y), vec2(14., 14.));
            icons::paint(painter, slot, Icon::Check, ACCENT);
        }
    }
    response
}

/// A key and its value on one line, for review sheets.
pub fn fact(ui: &mut Ui, key: &str, value: impl Into<egui::WidgetText>) {
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            vec2(112., 18.),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.set_width(112.);
                ui.label(RichText::new(key).size(13.).color(MUTED));
            },
        );
        let room = ui.available_width();
        ui.allocate_ui_with_layout(
            vec2(room, 18.),
            egui::Layout::top_down(egui::Align::Min),
            |ui| ui.add(egui::Label::new(value).wrap()),
        );
    });
}

/// A white container for rows that belong together, separated by hairlines.
pub fn list<R>(ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(SURFACE)
        .stroke(Stroke::new(1.0_f32, LINE))
        .corner_radius(RADIUS_LARGE)
        .inner_margin(4)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.;
            contents(ui)
        })
        .inner
}

/// The hairline between two rows of a `list`.
pub fn list_divider(ui: &mut Ui) {
    ui.add_space(1.);
    divider(ui);
    ui.add_space(1.);
}

/// The opened content of a row in a `list`, set in under the row's label.
pub fn list_detail(ui: &mut Ui, contents: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .inner_margin(Margin {
            left: 32,
            right: 12,
            top: 4,
            bottom: 14,
        })
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 8.;
            contents(ui);
        });
}

/// A dropdown with the shared chevron instead of the default filled arrow.
pub fn combo(salt: impl std::hash::Hash + std::fmt::Debug) -> egui::ComboBox<'static> {
    egui::ComboBox::from_id_salt(salt).icon(|ui, rect, _, open| {
        icons::chevron(
            ui.painter(),
            rect.center(),
            if open { -1. } else { 1. },
            SECONDARY,
        );
    })
}

/// A numeric stepper that fills its form cell like the text inputs beside it.
pub fn number<N: egui::emath::Numeric>(
    ui: &mut Ui,
    value: &mut N,
    range: std::ops::RangeInclusive<N>,
) -> Response {
    ui.add_sized(
        vec2(ui.available_width(), CONTROL),
        egui::DragValue::new(value).range(range),
    )
    .on_hover_text("Drag to change, or click to type a value.")
}
