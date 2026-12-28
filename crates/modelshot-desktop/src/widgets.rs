//! Reusable presentation components built from the tokens in `style`.
//!
//! Pages compose these instead of styling egui widgets inline, which keeps
//! sizes, radii, states and feedback consistent across the application.
//! Every custom control reports its role, name and state, reacts to Tab,
//! Space and Enter like a native one, and shows the same focus ring.
use crate::brands::Mark;
use crate::find;
use crate::help::{self, Label, Topic, named};
use crate::icons::{self, Icon};
use crate::style::*;
use eframe::egui::{
    self, Color32, Id, Margin, Painter, Rect, Response, Role, Sense, Shape, Stroke, StrokeKind, Ui,
    Vec2, WidgetInfo, collapsing_header::CollapsingState, pos2, vec2,
};
pub use modelshot_engine::numbers::ungrouped;
pub use modelshot_engine::view::Sign;
use modelshot_lang::{plural, same, t};
use std::collections::BTreeSet;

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
    pub fn ink(self, c: &Palette) -> Color32 {
        match self {
            Self::Neutral => c.secondary,
            Self::Accent => c.accent,
            Self::Good => c.good,
            Self::Warn => c.warn,
            Self::Bad => c.bad,
        }
    }

    pub fn soft(self, c: &Palette) -> Color32 {
        match self {
            Self::Neutral => c.hover,
            Self::Accent => c.accent_soft,
            Self::Good => c.good_soft,
            Self::Warn => c.warn_soft,
            Self::Bad => c.bad_soft,
        }
    }
}

/// The outline of whatever the keyboard is on, just outside the control.
pub fn focus_ring(painter: &Painter, rect: Rect, radius: u8, c: &Palette) {
    painter.rect_stroke(
        rect.expand(1.5),
        radius.saturating_add(1),
        Stroke::new(2.0_f32, c.accent),
        StrokeKind::Inside,
    );
}

/// How many controls this layer has already in this frame.
pub fn controls_so_far(ui: &Ui) -> usize {
    let layer = ui.layer_id();
    let count = |v: &egui::ViewportState| v.this_pass.widgets.get_layer(layer).count();
    ui.ctx().viewport(count)
}

/// The control with the cursor, if it is one of those after the first ones.
pub fn focus_since(ui: &Ui, first: usize) -> Option<(Id, Rect)> {
    let id = ui.memory(|m| m.focused())?;
    ui.ctx().viewport(|v| {
        let widgets = &v.this_pass.widgets;
        let (at, order) = widgets.order(id)?;
        let rect = widgets.get(id)?.rect;
        (at == ui.layer_id() && order >= first).then_some((id, rect))
    })
}

/// Draw the contents of a scroll area and keep the keyboard in sight. The
/// toolkit moves the focus to a control that has scrolled away without
/// showing it, so this scrolls there once, when the focus arrives.
pub fn follow_focus<R>(ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> R {
    follow_focus_from(ui, f32::NEG_INFINITY, contents)
}

/// The same for a long text. **Tab** enters it below `top`, where somebody is
/// reading, and not at the first control of all.
pub fn follow_focus_from<R>(ui: &mut Ui, top: f32, contents: impl FnOnce(&mut Ui) -> R) -> R {
    let layer = ui.layer_id();
    let key = ui.scope_id().with(same!("focus inside"));
    // Controls beside the area share its layer. Only later ones belong to it.
    let first = controls_so_far(ui);
    let result = contents(ui);
    let inside = focus_since(ui, first);
    let now = inside.map(|(id, _)| id);
    let before = ui.data_mut(|d| {
        let before = d.get_temp::<Option<Id>>(key).flatten();
        d.insert_temp(key, now);
        before
    });
    let tab = ui.input(|i| i.key_pressed(egui::Key::Tab) && !i.modifiers.shift);
    if tab && before.is_none() && inside.is_some_and(|(_, rect)| rect.bottom() < top) {
        let below = ui.ctx().viewport(|v| {
            let mut all = v.this_pass.widgets.get_layer(layer).skip(first);
            let next = all.find(|w| w.sense.is_focusable() && w.rect.bottom() >= top);
            next.map(|w| w.id)
        });
        if let Some(id) = below {
            // It counts as arriving in the next frame, which shows it.
            ui.data_mut(|d| d.insert_temp::<Option<Id>>(key, None));
            ui.memory_mut(|m| m.request_focus(id));
            ui.ctx().request_repaint();
            return result;
        }
    }
    if let Some((_, rect)) = inside.filter(|_| now != before) {
        // Clear of the edge, where the content fades out.
        ui.scroll_to_rect(rect.expand2(vec2(0., space::XXL)), None);
    }
    result
}

/// A short fade between resting and hovered, so lists feel calm under a
/// moving pointer. Immediate when the style turns animation off.
pub fn hover_fade(ui: &Ui, response: &Response) -> f32 {
    ui.ctx().animate_bool_with_time(
        response.id.with("hover"),
        response.hovered() || response.has_focus(),
        ui.style().animation_time,
    )
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Look {
    /// The one filled button on a screen. It names the next step.
    Primary,
    Secondary,
    /// Borderless, for low priority actions beside content.
    Quiet,
}

/// A push button. All buttons in the application are this component.
pub struct Push<'a> {
    text: &'a str,
    look: Look,
    icon: Option<Icon>,
    height: f32,
    width: f32,
}

impl<'a> Push<'a> {
    pub fn new(look: Look, text: &'a str) -> Self {
        Self {
            text,
            look,
            icon: None,
            height: CONTROL,
            width: 0.,
        }
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// At least this wide.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let c = colors(ui);
        let enabled = ui.is_enabled();
        let ink = match (enabled, self.look) {
            // The toolkit fades it further. It still has to be legible.
            (false, _) => c.secondary,
            (true, Look::Primary) => c.on_primary,
            (true, Look::Secondary) => c.ink,
            (true, Look::Quiet) => c.secondary,
        };
        let galley = ui
            .painter()
            .layout_no_wrap(self.text.to_owned(), medium(size::BODY), ink);
        let pad = if self.look == Look::Quiet { 9. } else { 13. };
        let lead = if self.icon.is_some() { 22. } else { 0. };
        let content = lead + galley.size().x;
        let desired = vec2((content + 2. * pad).max(self.width), self.height);
        let spot = find::spot(ui, self.text);
        let (rect, response) = ui.allocate_exact_size(desired, Sense::click());
        find::reach(ui, spot, rect);
        response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, self.text));
        if ui.is_rect_visible(rect) {
            let near = hover_fade(ui, &response);
            let held = response.is_pointer_button_down_on();
            let (fill, stroke) = match self.look {
                Look::Primary if !enabled => (c.pressed, Stroke::NONE),
                Look::Primary => (c.primary.lerp_to_gamma(c.primary_hover, near), Stroke::NONE),
                Look::Secondary => (
                    if held {
                        c.pressed
                    } else {
                        c.raised.lerp_to_gamma(c.hover, near)
                    },
                    Stroke::new(1.0_f32, c.line_strong.lerp_to_gamma(c.control, near)),
                ),
                Look::Quiet => (
                    if held {
                        c.pressed
                    } else {
                        c.hover.gamma_multiply(near)
                    },
                    Stroke::NONE,
                ),
            };
            let painter = ui.painter();
            painter.rect(rect, RADIUS, fill, stroke, StrokeKind::Inside);
            if response.has_focus() {
                // A filled button is close to the color of the ring, so a gap
                // keeps the two apart.
                let gap = if self.look == Look::Primary { 2. } else { 0. };
                focus_ring(painter, rect.expand(gap), RADIUS + gap as u8, c);
            }
            let mut x = rect.center().x - content / 2.;
            if let Some(icon) = self.icon {
                let tint = if enabled && self.look == Look::Secondary {
                    c.secondary
                } else {
                    ink
                };
                icons::paint_at(painter, pos2(x + 8., rect.center().y), 16., icon, tint);
                x += lead;
            }
            painter.galley(pos2(x, rect.center().y - galley.size().y / 2.), galley, ink);
        }
        response
    }
}

pub fn primary(ui: &mut Ui, text: &str) -> Response {
    Push::new(Look::Primary, text).height(CONTROL + 2.).show(ui)
}

pub fn secondary(ui: &mut Ui, text: &str) -> Response {
    Push::new(Look::Secondary, text).show(ui)
}

/// A bordered button that sits beside a `primary` one and matches its height.
pub fn companion(ui: &mut Ui, text: &str) -> Response {
    Push::new(Look::Secondary, text)
        .height(CONTROL + 2.)
        .show(ui)
}

pub fn quiet(ui: &mut Ui, text: &str) -> Response {
    Push::new(Look::Quiet, text).show(ui)
}

/// A few words in a line of small text that do something when pressed.
pub fn action(ui: &mut Ui, text: &str) -> Response {
    let c = colors(ui);
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), medium(size::SMALL), c.accent);
    let (rect, response) = ui.allocate_exact_size(vec2(galley.size().x, 18.), Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, text));
    if ui.is_rect_visible(rect) {
        let at = pos2(rect.left(), rect.center().y - galley.size().y / 2.);
        let painter = ui.painter();
        if response.hovered() {
            let below = at.y + galley.size().y - 1.;
            painter.hline(rect.x_range(), below, Stroke::new(1.0_f32, c.accent));
        }
        if response.has_focus() {
            focus_ring(painter, rect.expand2(vec2(4., 1.)), 5, c);
        }
        painter.galley(at, galley, c.accent);
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// The outline that shows the cursor on a link of the toolkit, which has none.
pub fn ringed(ui: &Ui, link: Response) -> Response {
    if link.has_focus() {
        let around = link.rect.expand2(vec2(4., 1.));
        focus_ring(ui.painter(), around, 5, colors(ui));
    }
    link
}

/// The same for an address, which opens in the browser of the person.
pub fn link(ui: &mut Ui, text: &str, address: &str) -> Response {
    let response = action(ui, text);
    if response.clicked() {
        ui.ctx().open_url(egui::OpenUrl::new_tab(address));
    }
    response
}

/// A square button with only an icon. The name appears as a tooltip and is
/// what assistive technology reads.
pub fn icon_button(ui: &mut Ui, icon: Icon, name: &str) -> Response {
    toggle_icon(ui, icon, name, false)
}

/// The same where there is less room.
pub fn small_icon(ui: &mut Ui, icon: Icon, name: &str, size: Vec2) -> Response {
    icon_of(ui, icon, name, size, false)
}

/// An icon button that can be on. When on it also gets a tinted background.
pub fn toggle_icon(ui: &mut Ui, icon: Icon, name: &str, on: bool) -> Response {
    icon_of(ui, icon, name, vec2(CONTROL, CONTROL), on)
}

fn icon_of(ui: &mut Ui, icon: Icon, name: &str, size: Vec2, on: bool) -> Response {
    let c = colors(ui);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(Role::Button, enabled, on, name));
    if ui.is_rect_visible(rect) {
        let near = hover_fade(ui, &response);
        let painter = ui.painter();
        if on {
            painter.rect_filled(rect, RADIUS, c.accent_soft);
        } else if near > 0. {
            painter.rect_filled(rect, RADIUS, c.hover.gamma_multiply(near));
        }
        if response.has_focus() {
            focus_ring(painter, rect, RADIUS, c);
        }
        let ink = if on {
            c.accent
        } else {
            c.muted.lerp_to_gamma(c.ink, near)
        };
        icons::paint_at(painter, rect.center(), 16., icon, ink);
    }
    response.on_hover_text(name)
}

/// Five stars, of which the nearest whole number is filled.
pub fn stars(ui: &mut Ui, value: f32) -> Response {
    let c = colors(ui);
    let full = value.round() as usize;
    let (rect, response) = ui.allocate_exact_size(vec2(5. * 15., 16.), Sense::hover());
    response.widget_info(|| {
        WidgetInfo::labeled(Role::Label, true, t!("{stars} of 5 stars", stars = full))
    });
    for i in 0..5 {
        let (icon, ink) = if i < full {
            (Icon::StarSet, c.accent)
        } else {
            (Icon::Star, c.control)
        };
        let center = pos2(rect.left() + 15. * (i as f32 + 0.5), rect.center().y);
        icons::paint_at(ui.painter(), center, 14., icon, ink);
    }
    response
}

/// Five stars to choose from. Pointing at one shows what a click gives.
pub fn choose_stars(ui: &mut Ui, value: &mut u8) {
    let c = colors(ui);
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.x = 0.;
        let found: [Response; 5] =
            std::array::from_fn(|_| ui.allocate_exact_size(vec2(28., CONTROL), Sense::click()).1);
        let near = found.iter().position(|r| r.hovered() && ui.is_enabled());
        for (i, response) in found.into_iter().enumerate() {
            let stars = i as u8 + 1;
            let name = plural!(stars, "1 star", "{n} stars");
            let (enabled, chosen) = (ui.is_enabled(), *value == stars);
            response
                .widget_info(|| WidgetInfo::selected(Role::RadioButton, enabled, chosen, &name));
            let (icon, ink) = if near.map_or(i < usize::from(*value), |near| i <= near) {
                (Icon::StarSet, c.accent)
            } else {
                (Icon::Star, c.secondary)
            };
            icons::paint_at(ui.painter(), response.rect.center(), 19., icon, ink);
            if response.has_focus() {
                focus_ring(ui.painter(), response.rect, RADIUS, c);
            }
            if response.on_hover_text(name).clicked() {
                *value = stars;
            }
        }
    });
}

/// The width of a text on one line, for whatever shares the line or has to
/// hold it.
pub fn text_width(ui: &Ui, text: &str, font: egui::FontId) -> f32 {
    truncated(ui, text, font, Color32::PLACEHOLDER, f32::INFINITY)
        .size()
        .x
}

/// The width of a tag, for a name that shares its line.
pub fn tag_width(ui: &Ui, text: &str) -> f32 {
    text_width(ui, text, medium(size::TINY)) + 12.
}

/// A short state label. The word carries the meaning, the tint supports it.
pub fn tag(ui: &mut Ui, text: &str, tone: Tone) -> Response {
    let c = colors(ui);
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), medium(size::TINY), tone.ink(c));
    let size = vec2(tag_width(ui, text), 20.);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter().rect_filled(rect, 5, tone.soft(c));
        ui.painter().galley(
            pos2(rect.left() + 6., rect.center().y - galley.size().y / 2.),
            galley,
            tone.ink(c),
        );
    }
    response
}

/// A full width notice with an icon. Use for states that need attention.
pub fn callout(ui: &mut Ui, tone: Tone, text: &str) {
    callout_with(ui, tone, text, |_| {});
}

pub fn callout_with(ui: &mut Ui, tone: Tone, text: &str, actions: impl FnOnce(&mut Ui)) {
    let ink = colors(ui).ink;
    callout_frame(ui, tone, |ui| {
        ui.label(words(text, Weight::Regular, size::BODY, ink));
        actions(ui);
    });
}

/// A callout with room for more than one sentence.
pub fn callout_frame(ui: &mut Ui, tone: Tone, contents: impl FnOnce(&mut Ui)) {
    let c = colors(ui);
    egui::Frame::new()
        .fill(if tone == Tone::Neutral {
            c.sunken
        } else {
            tone.soft(c)
        })
        .corner_radius(9)
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_top(|ui| {
                ui.add_space(1.);
                icons::icon(ui, tone_icon(tone), 16., tone.ink(c));
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 7.;
                    contents(ui);
                });
            });
        });
}

pub fn tone_icon(tone: Tone) -> Icon {
    match tone {
        Tone::Warn | Tone::Bad => Icon::Warning,
        Tone::Good => Icon::Check,
        Tone::Neutral | Tone::Accent => Icon::Info,
    }
}

/// Mutually exclusive views of the same content. The highlight slides to
/// the chosen option, which shows that both belong to one control. Options
/// that do not fit beside the others go on another line.
pub fn segmented<T: Copy + PartialEq>(ui: &mut Ui, value: &mut T, options: &[(T, String)]) {
    let c = colors(ui);
    const PAD: f32 = 11.;
    let galleys = options
        .iter()
        .map(|(_, label)| {
            ui.painter()
                .layout_no_wrap(label.clone(), medium(size::BODY), c.secondary)
        })
        .collect::<Vec<_>>();
    let room = ui.available_width() + 0.5;
    let (mut at, mut end) = (vec2(2., 2.), 0_f32);
    let mut slots = Vec::new();
    for galley in &galleys {
        let size = vec2(galley.size().x + 2. * PAD, CONTROL - 4.);
        if at.x > 2. && at.x + size.x + 2. > room {
            at = vec2(2., at.y + size.y);
        }
        slots.push(Rect::from_min_size(at.to_pos2(), size));
        at.x += size.x;
        end = end.max(at.x);
    }
    let (id, bounds) = ui.allocate_space(vec2(end + 2., at.y + CONTROL - 2.));
    for slot in &mut slots {
        *slot = slot.translate(bounds.min.to_vec2());
    }
    let painter = ui.painter().clone();
    painter.rect_filled(bounds, RADIUS + 1, c.hover);
    if let Some(slot) = options
        .iter()
        .position(|(option, _)| option == value)
        .map(|i| slots[i])
    {
        let time = ui.style().animation_time;
        let left =
            ui.ctx()
                .animate_value_with_time(id.with("left"), slot.left() - bounds.left(), time)
                + bounds.left();
        let top = ui
            .ctx()
            .animate_value_with_time(id.with("top"), slot.top() - bounds.top(), time)
            + bounds.top();
        let width = ui
            .ctx()
            .animate_value_with_time(id.with("width"), slot.width(), time);
        painter.rect(
            Rect::from_min_size(pos2(left, top), vec2(width, slot.height())),
            RADIUS - 1,
            c.raised,
            Stroke::new(1.0_f32, c.line_strong),
            StrokeKind::Inside,
        );
    }
    let enabled = ui.is_enabled();
    for (i, ((option, label), (slot, galley))) in
        options.iter().zip(slots.iter().zip(galleys)).enumerate()
    {
        let response = ui.interact(*slot, id.with(i), Sense::click());
        let selected = option == value;
        response.widget_info(|| WidgetInfo::selected(Role::Tab, enabled, selected, label));
        if response.clicked() {
            *value = *option;
        }
        if response.has_focus() {
            focus_ring(&painter, *slot, RADIUS - 1, c);
        }
        let ink = if selected || response.hovered() {
            c.ink
        } else {
            c.secondary
        };
        painter.galley_with_override_text_color(slot.center() - galley.size() / 2., galley, ink);
    }
}

/// The sections of one page, with an optional count beside the name.
pub fn tabs<T: Copy + PartialEq>(
    ui: &mut Ui,
    value: &mut T,
    height: f32,
    options: &[(T, &str, Option<usize>)],
) {
    let c = colors(ui);
    let enabled = ui.is_enabled();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 18.;
        let id = ui.scope_id().with("tabs");
        let mut line = None;
        for (option, name, count) in options {
            let selected = value == option;
            let name_galley = ui.painter().layout_no_wrap(
                (*name).to_owned(),
                medium(size::BODY),
                Color32::PLACEHOLDER,
            );
            let count_galley = count.map(|n| {
                ui.painter()
                    .layout_no_wrap(n.to_string(), medium(size::TINY), c.muted)
            });
            let extra = count_galley.as_ref().map_or(0., |g| g.size().x + 6.);
            let width = name_galley.size().x + extra;
            let spot = find::spot(ui, name);
            let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
            find::reach(ui, spot, rect.shrink2(vec2(-3., 9.)));
            response.widget_info(|| WidgetInfo::selected(Role::Tab, enabled, selected, name));
            if response.clicked() {
                *value = *option;
            }
            let near = hover_fade(ui, &response);
            let painter = ui.painter();
            let ink = if selected {
                c.ink
            } else {
                c.muted.lerp_to_gamma(c.ink, near)
            };
            if response.has_focus() {
                focus_ring(painter, rect.shrink2(vec2(-5., 5.)), RADIUS, c);
            }
            let baseline = rect.center().y + name_galley.size().y / 2.;
            if let Some(galley) = count_galley {
                let at = pos2(
                    rect.left() + name_galley.size().x + 6.,
                    baseline - galley.size().y - 0.5,
                );
                painter.galley(at, galley, c.muted);
            }
            painter.galley(
                pos2(rect.left(), rect.center().y - name_galley.size().y / 2.),
                name_galley,
                ink,
            );
            if selected {
                line = Some(rect);
            }
        }
        if let Some(rect) = line {
            let origin = ui.min_rect().left();
            let time = ui.style().animation_time;
            let left =
                ui.ctx()
                    .animate_value_with_time(id.with("left"), rect.left() - origin, time)
                    + origin;
            let width = ui
                .ctx()
                .animate_value_with_time(id.with("width"), rect.width(), time);
            ui.painter().rect_filled(
                Rect::from_min_size(pos2(left, rect.bottom() - 2.), vec2(width, 2.)),
                1,
                c.accent,
            );
        }
    });
}

/// A raised panel for one self-contained group. Use sparingly.
pub fn card<R>(ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> R {
    let c = colors(ui);
    egui::Frame::new()
        .fill(c.raised)
        .stroke(Stroke::new(1.0_f32, c.line))
        .corner_radius(RADIUS_LARGE)
        .inner_margin(16)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            contents(ui)
        })
        .inner
}

/// Columns of equal width. Returns the area they took and the middle of
/// every gap. `ui.columns` would justify them, which stretches the spaces of
/// wrapped text.
pub fn beside(
    ui: &mut Ui,
    count: usize,
    gap: f32,
    contents: impl FnMut(&mut Ui, usize),
) -> (Rect, Vec<f32>) {
    let widths = shares(ui.available_width(), count, gap);
    arranged(ui, &widths, gap, contents)
}

/// The widths of `count` equal pieces, `gap` apart. They are whole points, and
/// the first ones take what is left over, so that the last one ends exactly
/// where the other content of a page does.
pub fn shares(room: f32, count: usize, gap: f32) -> Vec<f32> {
    let room = room - gap * count.saturating_sub(1) as f32;
    let each = (room / count.max(1) as f32).floor();
    let spare = (room - each * count as f32) as usize;
    (0..count)
        .map(|i| each + if i < spare { 1. } else { 0. })
        .collect()
}

/// Columns of the given widths, `gap` apart.
pub fn arranged(
    ui: &mut Ui,
    widths: &[f32],
    gap: f32,
    mut contents: impl FnMut(&mut Ui, usize),
) -> (Rect, Vec<f32>) {
    let spacing = ui.spacing().item_spacing;
    let mut gaps = Vec::new();
    let row = ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.;
        for (i, &width) in widths.iter().enumerate() {
            if i > 0 {
                gaps.push(ui.cursor().min.x + gap / 2.);
                ui.add_space(gap);
            }
            ui.allocate_ui_with_layout(
                vec2(width, 0.),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.spacing_mut().item_spacing = spacing;
                    ui.set_width(width);
                    ui.push_id(i, |ui| contents(ui, i));
                },
            );
        }
    });
    (row.response.rect, gaps)
}

/// Columns of equal width with a hairline between them.
pub fn columns(ui: &mut Ui, count: usize, gap: f32, contents: impl FnMut(&mut Ui, usize)) {
    let stroke = Stroke::new(1.0_f32, colors(ui).line);
    let (area, gaps) = beside(ui, count, gap, contents);
    for x in gaps {
        ui.painter().vline(x, area.y_range(), stroke);
    }
}

/// Controls that stay themselves whatever is drawn before them. egui tells
/// the controls of a page apart by counting them, so one more row above a text
/// box would hand its cursor to the control that now has its number.
pub fn fixed<R>(ui: &mut Ui, id: Id, contents: impl FnOnce(&mut Ui) -> R) -> R {
    ui.scope_builder(egui::UiBuilder::new().scope_id(id), contents)
        .inner
}

/// A caption stacked above a control. With a topic it gets a "?" that opens
/// the manual, and the manual answers for the control as well.
pub fn field<'a, R>(
    ui: &mut Ui,
    label: impl Into<Label<'a>>,
    contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    let label = label.into();
    let spot = find::spot(ui, label.text);
    let drawn = ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 5.;
        named(ui, label, 16., |ui, text| caption(ui, text));
        fixed(ui, ui.scope_id().with(label.text), contents)
    });
    find::reach(ui, spot, drawn.response.rect);
    if let Some(topic) = label.topic {
        help::explains(ui, drawn.response.rect, topic);
    }
    drawn.inner
}

/// A checkbox with its name beside it.
pub fn tick(ui: &mut Ui, on: &mut bool, text: &str) -> Response {
    let spot = find::spot(ui, text);
    let response = ui.checkbox(on, text);
    find::reach(ui, spot, response.rect);
    response
}

/// A full width row that reacts to the pointer and keyboard as one target.
/// Labels inside stay non-selectable so a click anywhere reaches the row.
pub fn row(ui: &mut Ui, id: Id, name: &str, contents: impl FnOnce(&mut Ui)) -> Response {
    let c = colors(ui);
    let spot = find::spot(ui, name);
    let background = ui.painter().add(Shape::Noop);
    let response = ui
        .scope_builder(
            egui::UiBuilder::new().scope_id(id).sense(Sense::click()),
            |ui| {
                egui::Frame::new()
                    .inner_margin(Margin::symmetric(10, 7))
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
    find::reach(ui, spot, response.rect.shrink(4.));
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, name));
    let near = hover_fade(ui, &response);
    let fill = if response.is_pointer_button_down_on() {
        c.pressed
    } else {
        c.hover.gamma_multiply(near * 0.8)
    };
    ui.painter().set(
        background,
        egui::epaint::RectShape::filled(response.rect, RADIUS + 1, fill),
    );
    if response.has_focus() {
        focus_ring(ui.painter(), response.rect.shrink(1.5), RADIUS, c);
    }
    response
}

/// A row that opens its details in place. The whole row is the target.
pub fn fold<R>(
    ui: &mut Ui,
    id: Id,
    name: &str,
    default_open: bool,
    header: impl FnOnce(&mut Ui),
    body: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    let muted = colors(ui).muted;
    let mut state = CollapsingState::load_with_default_open(ui.ctx(), id, default_open);
    let openness = state.openness(ui.ctx());
    let response = row(ui, id.with("row"), name, |ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(12., 18.), Sense::hover());
        icons::chevron(ui.painter(), rect.center(), openness, muted);
        header(ui);
    });
    if response.clicked() {
        state.toggle(ui);
    }
    state.show_body_unindented(ui, body).map(|r| r.inner)
}

/// Open what a `fold` or a `disclosure` keeps closed, to show something in it.
pub fn unfold(ctx: &egui::Context, id: Id) {
    let mut state = CollapsingState::load_with_default_open(ctx, id, true);
    state.set_open(true);
    state.store(ctx);
}

/// Close it again.
pub fn fold_away(ctx: &egui::Context, id: Id) {
    let mut state = CollapsingState::load_with_default_open(ctx, id, false);
    state.set_open(false);
    state.store(ctx);
}

/// The identity of a `disclosure`, for `unfold`.
pub fn disclosure_id(salt: impl std::hash::Hash + std::fmt::Debug) -> Id {
    Id::unique(("disclosure", salt))
}

/// A quiet text toggle for optional detail. Closed by default, so the
/// ordinary path stays short and the advanced path stays one click away.
pub fn disclosure<'a, R>(
    ui: &mut Ui,
    salt: impl std::hash::Hash + std::fmt::Debug,
    label: impl Into<Label<'a>>,
    body: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    let c = colors(ui);
    let Label { text, topic } = label.into();
    let id = disclosure_id(salt);
    let mut state = CollapsingState::load_with_default_open(ui.ctx(), id, false);
    let openness = state.openness(ui.ctx());
    // A long name goes on below and leaves the sign its room.
    let aside = topic.map_or(0., |_| ui.spacing().item_spacing.x + help::SIDE);
    let room = (ui.available_width() - 26. - aside).max(60.);
    let galley = ui
        .painter()
        .layout(text.to_owned(), medium(size::BODY), c.secondary, room);
    let spot = find::spot(ui, text);
    let size = vec2(
        18. + galley.size().x + 8.,
        (galley.size().y + 10.).max(CONTROL - 2.),
    );
    let toggle = |ui: &mut Ui| {
        let (_, rect) = ui.allocate_space(size);
        find::reach(ui, spot, rect);
        (rect, ui.interact(rect, id.with("toggle"), Sense::click()))
    };
    let (rect, response) = match topic {
        None => toggle(ui),
        Some(topic) => line(ui, size.y, |ui| {
            let toggled = toggle(ui);
            help::explains(ui, toggled.0, topic);
            help::sign(ui, topic);
            toggled
        }),
    };
    let open = state.is_open();
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, open, text));
    if response.clicked() {
        state.toggle(ui);
    }
    if ui.is_rect_visible(rect) {
        let near = hover_fade(ui, &response);
        let painter = ui.painter();
        let around = rect.expand2(vec2(5., 0.));
        painter.rect_filled(around, RADIUS, c.hover.gamma_multiply(near));
        if response.has_focus() {
            focus_ring(painter, around, RADIUS, c);
        }
        let center = pos2(rect.left() + 6., rect.center().y);
        icons::chevron(painter, center, openness, c.secondary);
        painter.galley(
            pos2(rect.left() + 18., rect.center().y - galley.size().y / 2.),
            galley,
            c.secondary,
        );
    }
    state
        .show_body_unindented(ui, |ui| {
            ui.indent(id.with("body"), |ui| {
                ui.add_space(2.);
                let inner = body(ui);
                ui.add_space(space::XS);
                inner
            })
            .inner
        })
        .map(|r| r.inner)
}

/// How a sign of an answer looks and what it is called. A solid one means the
/// score changed and a soft one that it did not, so changes stand out before
/// any color is read.
pub trait Drawn {
    fn label(self) -> &'static str;
    fn tone(self) -> Tone;
    fn paint(self, painter: &Painter, rect: Rect, c: &Palette);
}

impl Drawn for Sign {
    fn label(self) -> &'static str {
        match self {
            Self::Lower => t!("Scored lower" as answer),
            Self::Higher => t!("Scored higher" as answer),
            Self::Full => t!("Right" as answer),
            Self::Below => t!("Wrong" as answer),
            Self::Format => t!("Format-only" as answer),
            Self::Ungraded => t!("Ungraded" as answer),
            Self::Lost => t!("Lost its grade"),
            Self::Gained => t!("Newly graded" as answer),
            Self::Regraded => t!("Grading method changed"),
            Self::Same => t!("Unchanged score"),
        }
    }

    fn tone(self) -> Tone {
        match self {
            Self::Lower | Self::Below | Self::Format => Tone::Bad,
            Self::Higher | Self::Full => Tone::Good,
            Self::Ungraded | Self::Lost => Tone::Warn,
            Self::Gained | Self::Regraded | Self::Same => Tone::Neutral,
        }
    }

    /// Paint the sign to fill `rect`. Small signs drop the icon and keep a
    /// distinct silhouette, so they never depend on color alone.
    fn paint(self, painter: &Painter, rect: Rect, c: &Palette) {
        let side = rect.width();
        let radius = (side * 0.26).round() as u8;
        let large = side >= 14.;
        let icon = |icon, color| {
            icons::paint(painter, rect.shrink(side * 0.2), icon, color);
        };
        let outline = |color: Color32| {
            painter.rect_stroke(
                rect,
                radius,
                Stroke::new(if large { 1.3 } else { 1.1 }, color),
                StrokeKind::Inside,
            );
        };
        let triangle = |up: bool, color: Color32| {
            let r = rect.shrink(side * 0.06);
            let points = if up {
                vec![r.left_bottom(), r.center_top(), r.right_bottom()]
            } else {
                vec![r.left_top(), r.right_top(), r.center_bottom()]
            };
            painter.add(Shape::convex_polygon(points, color, Stroke::NONE));
        };
        match self {
            Self::Lower if large => {
                painter.rect_filled(rect, radius, c.bad_mark);
                icon(Icon::Down, c.on_mark);
            }
            Self::Lower => triangle(false, c.bad_mark),
            Self::Higher if large => {
                painter.rect_filled(rect, radius, c.good_mark);
                icon(Icon::Up, c.on_mark);
            }
            Self::Higher => triangle(true, c.good_mark),
            Self::Full => {
                painter.rect_filled(rect, radius, c.good_soft);
                if large {
                    icon(Icon::Check, c.good);
                }
            }
            Self::Below => {
                painter.rect_filled(rect, radius, c.bad_soft);
                if large {
                    icon(Icon::Cross, c.bad);
                } else {
                    outline(c.bad);
                }
            }
            Self::Format => {
                outline(c.bad);
                if large {
                    icon(Icon::Format, c.bad);
                } else {
                    painter.hline(
                        rect.shrink(side * 0.2).x_range(),
                        rect.center().y,
                        Stroke::new(1.1_f32, c.bad),
                    );
                }
            }
            Self::Ungraded => {
                let r = rect.shrink(0.6);
                let corners = [
                    r.left_top(),
                    r.right_top(),
                    r.right_bottom(),
                    r.left_bottom(),
                    r.left_top(),
                ];
                let dash = if large { 2.6 } else { 1.8 };
                painter.extend(Shape::dashed_line(
                    &corners,
                    Stroke::new(if large { 1.3 } else { 1. }, c.warn_mark),
                    dash,
                    dash * 0.8,
                ));
                if large {
                    icon(Icon::Dash, c.warn);
                }
            }
            Self::Lost if large => {
                painter.rect_filled(rect, radius, c.warn_mark);
                icon(Icon::Dash, c.on_mark);
            }
            Self::Lost => {
                painter.circle_filled(rect.center(), side / 2., c.warn_mark);
            }
            Self::Gained if large => {
                painter.rect_filled(rect, radius, c.secondary);
                icon(Icon::Plus, c.sheet);
            }
            Self::Gained => {
                let stroke = Stroke::new(side * 0.22, c.secondary);
                painter.circle_stroke(rect.center(), side * 0.39, stroke);
            }
            Self::Regraded if large => {
                painter.rect_filled(rect, radius, c.secondary);
                icon(Icon::Compare, c.sheet);
            }
            Self::Regraded => {
                let r = rect;
                let points = vec![
                    r.center_top(),
                    r.right_center(),
                    r.center_bottom(),
                    r.left_center(),
                ];
                painter.add(Shape::convex_polygon(points, c.secondary, Stroke::NONE));
            }
            Self::Same => {
                painter.rect_filled(rect, radius, c.pressed);
                icon(Icon::Equal, c.secondary);
            }
        }
    }
}

pub fn mark_sized(ui: &mut Ui, sign: Sign, side: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(side, side), Sense::hover());
    if ui.is_rect_visible(rect) {
        sign.paint(ui.painter(), rect, colors(ui));
    }
    response.on_hover_text(sign.label())
}

/// Allow selecting and copying text inside evidence blocks.
pub fn selectable<R>(ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> R {
    ui.scope(|ui| {
        ui.style_mut().interaction.selectable_labels = true;
        contents(ui)
    })
    .inner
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

/// Put the cursor into a field, behind the text that is in it already.
pub fn cursor_behind(field: &Response, text: &str) {
    let mut state = egui::text_edit::TextEditState::load(&field.ctx, field.id).unwrap_or_default();
    let end = egui::text::CCursor::new(text.chars().count());
    let range = egui::text::CCursorRange::one(end);
    state.cursor.set_char_range(Some(range));
    state.store(&field.ctx, field.id);
    field.request_focus();
}

/// Whether Enter is pressed in this field of one line, asked before the field
/// is shown. The Enter that opened a form can still be held down when its first
/// field gets the cursor. What it repeats neither sends the form nor takes the
/// cursor away.
pub fn enter_in(ui: &Ui, field: Id) -> bool {
    let held = |event: &egui::Event| {
        let egui::Event::Key { key, repeat, .. } = event else {
            return false;
        };
        *key == egui::Key::Enter && *repeat
    };
    ui.memory(|m| m.has_focus(field))
        && ui.input_mut(|i| {
            i.events.retain(|event| !held(event));
            i.key_pressed(egui::Key::Enter)
        })
}

/// The whole text of a field that shows only a part of it, while nobody types
/// there. The `rest` of its width is not for the text.
pub fn tell_whole(ui: &Ui, field: &Response, text: &str, rest: f32) {
    if field.has_focus() {
        return;
    }
    let font = egui::TextStyle::Body.resolve(ui.style());
    let whole = truncated(ui, text, font, Color32::PLACEHOLDER, f32::INFINITY);
    if whole.size().x > field.rect.width() - rest {
        // The field itself tells its text to a screen reader, as its value.
        field.clone().on_hover_ui(|ui| {
            ui.set_max_width(ui.spacing().tooltip_width);
            ui.label(text);
        });
    }
}

/// One line that keeps the start and the end of a name that is too long. Names
/// of models often differ only in how they end.
pub fn ends(
    ui: &Ui,
    text: &str,
    font: egui::FontId,
    color: Color32,
    width: f32,
) -> std::sync::Arc<egui::Galley> {
    ends_apart(ui, text, &[], font, color, width)
}

/// The same for a name beside `others`. What is left out is not the part in
/// which they differ, as long as there is room for it. In a narrow place that
/// part can be all that is left.
pub fn ends_apart(
    ui: &Ui,
    text: &str,
    others: &[String],
    font: egui::FontId,
    color: Color32,
    width: f32,
) -> std::sync::Arc<egui::Galley> {
    let lay = |text: String| ui.fonts_mut(|fonts| fonts.layout_no_wrap(text, font.clone(), color));
    let whole = lay(text.to_owned());
    if whole.size().x <= width {
        return whole;
    }
    let all: Vec<char> = text.chars().collect();
    // Nothing in a name tells it from another one that is the same.
    let others: Vec<&String> = others.iter().filter(|other| *other != text).collect();
    // How much each of the others shares with it, at its start and at its end.
    let shared: Vec<(usize, usize)> = others
        .iter()
        .map(|other| {
            let same = |(a, b): &(char, char)| a == b;
            let start = text.chars().zip(other.chars()).take_while(same).count();
            let end = text.chars().rev().zip(other.chars().rev());
            (start, end.take_while(same).count())
        })
        .collect();
    // The words where one of them starts to differ, with the place of the first
    // letter that does. The nearest name comes first.
    let mut words: Vec<(usize, usize)> = shared
        .iter()
        .map(|(first, _)| {
            let mut before = all[..*first].iter();
            let word = before.rposition(|c| matches!(c, '-' | '/' | ':' | '_' | ' '));
            (word.map_or(0, |at| at + 1), *first)
        })
        .collect();
    words.sort_unstable();
    words.dedup();
    words.reverse();
    // The start and the end, when they show enough of what differs.
    let both = |keep: usize, more: usize| {
        let apart = |tail: &usize| {
            let clear =
                |(start, end): &(usize, usize)| keep - tail > *start + more || *tail > *end + more;
            shared.iter().all(clear)
        };
        let tails = (0..=keep).filter(apart);
        let tail = tails.min_by_key(|tail| tail.abs_diff(keep * 2 / 5))?;
        Some(ends_of(&all, keep, tail))
    };
    // Too far from both ends, so only the word that differs is left.
    let word = |keep: usize, more: usize| {
        words.iter().find_map(|(from, first)| {
            let from = (*from).min(all.len() - keep);
            let part: String = all[from..from + keep].iter().collect();
            let clear = from + keep > (first + more).min(all.len() - 1);
            let clear = clear && !others.iter().any(|other| other.contains(&part));
            let rest = if from + keep < all.len() { "…" } else { "" };
            clear.then(|| format!("…{part}{rest}"))
        })
    };
    let cut = |keep: usize| {
        // Some letters more than the first one that differs, if they fit.
        let mut ways = [3, 0].into_iter();
        let told = ways.find_map(|more| both(keep, more).or_else(|| word(keep, more)));
        lay(told.unwrap_or_else(|| ends_of(&all, keep, keep * 2 / 5)))
    };
    // The longest one that fits.
    let (mut fits, mut least, mut most) = (cut(0), 1, all.len());
    while least < most {
        let keep = (least + most) / 2;
        let line = cut(keep);
        if line.size().x <= width {
            fits = line;
            least = keep + 1;
        } else {
            most = keep;
        }
    }
    fits
}

/// So many letters of a name, the last ones from its end.
fn ends_of(all: &[char], keep: usize, tail: usize) -> String {
    let start: String = all[..keep - tail].iter().collect();
    let end: String = all[all.len() - tail..].iter().collect();
    format!("{start}…{end}")
}

/// A name in a list of `names`, with the part that tells it from the others.
pub fn told_from(
    ui: &Ui,
    name: &str,
    names: &BTreeSet<&str>,
    ink: Color32,
    room: f32,
) -> std::sync::Arc<egui::Galley> {
    let whole = truncated(ui, name, medium(size::BODY), ink, room);
    if !whole.elided {
        return whole;
    }
    let others = names.iter().filter(|other| **other != name);
    let others: Vec<String> = others.map(|other| (*other).to_owned()).collect();
    ends_apart(ui, name, &others, medium(size::BODY), ink, room)
}

/// One entry of a list. The toolkit closes the list after a click of the
/// mouse only, and Enter is a choice as well.
pub fn option<T: PartialEq>(ui: &mut Ui, chosen: &mut T, value: T, text: impl Into<String>) {
    if ui.selectable_value(chosen, value, text.into()).clicked() {
        ui.close();
    }
}

/// A name in a line. It is cut where what follows it would lose its room,
/// because that tells entries with the same name apart.
pub fn yielding(ui: &mut Ui, name: egui::RichText, follows: f32) {
    let most = ui.available_width() - follows - ui.spacing().item_spacing.x;
    ui.scope(|ui| {
        ui.set_max_width(most.max(80.));
        ui.add(egui::Label::new(name).truncate());
    });
}

/// The start of a text that may be long, for use inside a sentence.
pub fn short(text: &str, most: usize) -> String {
    match text.char_indices().nth(most) {
        Some((end, _)) => format!("{}…", text[..end].trim_end()),
        None => text.to_owned(),
    }
}

/// A centered message for a screen with nothing to list yet.
pub fn empty(ui: &mut Ui, icon: Icon, title: &str, detail: &str) {
    let c = colors(ui);
    ui.add_space((ui.available_height() * 0.22).clamp(space::XXL, 160.));
    ui.vertical_centered(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(44., 44.), Sense::hover());
        ui.painter().rect_filled(rect, 12, c.hover);
        icons::paint_at(ui.painter(), rect.center(), 20., icon, c.muted);
        ui.add_space(space::XS);
        heading(ui, title);
        ui.scope(|ui| {
            ui.set_max_width(420.);
            hint(ui, detail);
        });
    });
}

/// The way out of an empty screen, under its message. True when it was taken.
pub fn way_out(ui: &mut Ui, text: &str) -> bool {
    ui.add_space(space::S);
    ui.vertical_centered(|ui| secondary(ui, text).clicked())
        .inner
}

/// How many cells to put on a line: the most that fit, or down to half of
/// that when it completes every line. A full block is counted at a glance.
pub fn whole_lines(count: usize, most: usize) -> usize {
    let most = most.clamp(1, count.max(1));
    (most.div_ceil(2)..=most)
        .rev()
        .find(|n| count.is_multiple_of(*n))
        .unwrap_or(most)
}

/// A row of text and small signs. The toolkit makes other rows as tall as a
/// button, which pushes lines of text apart.
pub fn line<R>(ui: &mut Ui, height: f32, contents: impl FnOnce(&mut Ui) -> R) -> R {
    ui.scope(|ui| {
        ui.spacing_mut().interact_size.y = height;
        ui.horizontal(contents).inner
    })
    .inner
}

/// One entry of a menu, with its shortcut at the right.
pub fn menu_item(ui: &mut Ui, text: &str, shortcut: &str) -> Response {
    let c = colors(ui);
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), CONTROL), Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::labeled(Role::MenuItem, enabled, text));
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        if response.hovered() || response.has_focus() {
            painter.rect_filled(rect, 6, c.hover);
        }
        if response.has_focus() {
            focus_ring(painter, rect.shrink(1.), 6, c);
        }
        let mut room = rect.width() - 20.;
        if !shortcut.is_empty() {
            let font = regular(size::SMALL);
            let note = truncated(ui, shortcut, font, c.muted, room * 0.7);
            let size = note.size();
            let at = pos2(rect.right() - 10. - size.x, rect.center().y - size.y / 2.);
            painter.galley(at, note, c.muted);
            room -= size.x + 12.;
        }
        let name = truncated(ui, text, medium(size::BODY), c.ink, room);
        let at = pos2(rect.left() + 10., rect.center().y - name.size().y / 2.);
        painter.galley(at, name, c.ink);
    }
    response
}

/// A hairline across the available width.
pub fn divider(ui: &mut Ui) {
    let line = colors(ui).line;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.), Sense::hover());
    ui.painter().rect_filled(rect, 0, line);
}

/// A single line input with the shared control height.
pub fn input(text: &mut dyn egui::TextBuffer) -> egui::TextEdit<'_> {
    egui::TextEdit::singleline(text).margin(Margin::symmetric(9, 7))
}

/// Controls whose value cannot be used keep a red outline until it can.
pub fn checked<R>(ui: &mut Ui, valid: bool, contents: impl FnOnce(&mut Ui) -> R) -> R {
    let bad = Stroke::new(1.5_f32, colors(ui).bad);
    ui.scope(|ui| {
        if !valid {
            let v = ui.visuals_mut();
            for state in [&mut v.widgets.inactive, &mut v.widgets.hovered] {
                state.bg_stroke = bad;
            }
            // Wider with the keyboard on it, because the color is the same.
            v.selection.stroke = Stroke::new(3.0_f32, bad.color);
        }
        contents(ui)
    })
    .inner
}

/// What is wrong with a value, right under the control that holds it.
pub fn problem(ui: &mut Ui, text: &str) {
    let bad = colors(ui).bad;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 6.;
        let (rect, _) = ui.allocate_exact_size(vec2(14., 16.), Sense::hover());
        icons::paint_at(ui.painter(), rect.center(), 14., Icon::Warning, bad);
        ui.add(egui::Label::new(words(text, Weight::Medium, size::BODY, bad)).wrap());
    });
}

/// A search field with a leading icon.
pub fn search(ui: &mut Ui, text: &mut String, prompt: &str, width: f32) -> Response {
    let c = colors(ui);
    let response = ui.add(
        egui::TextEdit::singleline(text)
            .id_salt(prompt)
            .hint_text(prompt)
            .desired_width(width)
            .margin(Margin {
                left: 29,
                right: 9,
                top: 7,
                bottom: 7,
            }),
    );
    icons::paint_at(
        ui.painter(),
        pos2(response.rect.left() + 16., response.rect.center().y),
        14.,
        Icon::Search,
        c.muted,
    );
    response
}

/// A multiline input with the same padding as `input`.
pub fn text_area(text: &mut dyn egui::TextBuffer, rows: usize) -> egui::TextEdit<'_> {
    egui::TextEdit::multiline(text)
        .margin(Margin::symmetric(9, 7))
        .desired_rows(rows)
        .desired_width(f32::INFINITY)
}

/// A labelled control of fixed width. Several of these flow and wrap inside
/// `ui.horizontal_wrapped`, which keeps a form aligned at every window size.
/// A label that needs more room gets it, because on a second line it would
/// push its control below the others.
pub fn cell<'a, R>(
    ui: &mut Ui,
    width: f32,
    label: impl Into<Label<'a>>,
    contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    let label = label.into();
    let sign = label.topic.map_or(0., |_| help::SIDE + help::GAP);
    let needed = text_width(ui, label.text, medium(size::SMALL)).ceil() + sign;
    let width = width.max(needed.min(ui.available_width()));
    let spot = find::spot(ui, label.text);
    let drawn = ui.allocate_ui_with_layout(
        vec2(width, 52.),
        egui::Layout::top_down(egui::Align::Min),
        |ui| {
            ui.set_width(width);
            ui.spacing_mut().item_spacing.y = 5.;
            named(ui, label, 16., |ui, text| caption(ui, text));
            fixed(ui, ui.scope_id().with(label.text), contents)
        },
    );
    find::reach(ui, spot, drawn.response.rect);
    if let Some(topic) = label.topic {
        help::explains(ui, drawn.response.rect, topic);
    }
    drawn.inner
}

/// The title of a page or a dialog, with the "?" for all of it.
pub fn titled(ui: &mut Ui, text: &str, topic: Topic) {
    title(ui, text);
    help::sign(ui, topic);
}

/// A heading with its "?".
pub fn headed(ui: &mut Ui, text: &str, topic: Topic) {
    named(ui, (text, topic).into(), 20., |ui, text| heading(ui, text));
}

/// The name of a group of controls on a form.
pub fn section<'a>(ui: &mut Ui, label: impl Into<Label<'a>>) {
    ui.add_space(space::L);
    named(ui, label.into(), 20., |ui, text| heading(ui, text));
    ui.add_space(2.);
}

/// One choice in a small set of mutually exclusive options. The selected
/// tile carries a check mark as well as the accent outline. Without a detail
/// it is one line high.
pub struct Tile<'a> {
    /// Names it by the choice, because a narrow page has more rows of them.
    pub id: Id,
    pub width: f32,
    pub selected: bool,
    /// Whose choice this is. It leaves the check mark to the corner.
    pub mark: Option<Mark>,
    pub name: &'a str,
    pub detail: &'a str,
    /// What is already there for this choice, at the end of its line, and the
    /// words for it.
    pub sign: Option<(Icon, &'a str)>,
}

impl Tile<'_> {
    pub fn show(self, ui: &mut Ui) -> Response {
        let c = colors(ui);
        let (height, middle) = if self.detail.is_empty() {
            (38., 19.)
        } else {
            (58., 20.)
        };
        let (_, rect) = ui.allocate_space(vec2(self.width, height));
        let response = ui.interact(rect, self.id, Sense::click());
        let enabled = ui.is_enabled();
        response.widget_info(|| {
            let mut info =
                WidgetInfo::selected(Role::RadioButton, enabled, self.selected, self.name);
            info.current_text_value = self.sign.map(|(_, words)| words.to_owned());
            info
        });
        if ui.is_rect_visible(rect) {
            let near = hover_fade(ui, &response);
            let (fill, stroke) = if self.selected {
                (c.accent_soft, Stroke::new(1.5, c.accent))
            } else {
                (
                    c.raised.lerp_to_gamma(c.sunken, near),
                    Stroke::new(1.0_f32, c.line_strong.lerp_to_gamma(c.control, near)),
                )
            };
            let painter = ui.painter();
            painter.rect(rect, 9, fill, stroke, StrokeKind::Inside);
            if response.has_focus() {
                focus_ring(painter, rect, 9, c);
            }
            let upper = rect.top() + middle;
            let mut left = rect.left() + 12.;
            let mut right = rect.right() - 10.;
            if let Some(mark) = self.mark {
                let tint = if self.selected { c.accent } else { c.secondary };
                mark.paint_at(painter, pos2(rect.left() + 18., upper), tint);
                left = rect.left() + 34.;
                right = rect.right() - 6.;
            } else if self.selected {
                right -= 17.;
            }
            if let Some((icon, _)) = self.sign {
                let tint = if self.selected { c.accent } else { c.ink };
                icons::paint_at(painter, pos2(rect.right() - 17., upper), 16., icon, tint);
                right = rect.right() - 27.;
            }
            let room = right - left;
            let mut name = truncated(ui, self.name, medium(size::BODY), c.ink, room);
            let font = medium(size::SMALL);
            let fits = |word| text_width(ui, word, font.clone()) <= room;
            if name.elided && self.detail.is_empty() && self.name.split(' ').all(fits) {
                // Two lines of small text have room for more of it.
                let mut job =
                    egui::text::LayoutJob::simple(self.name.to_owned(), font, c.ink, room);
                job.wrap.max_rows = 2;
                name = ui.fonts_mut(|fonts| fonts.layout_job(job));
            }
            painter.galley(pos2(left, upper - name.size().y / 2.), name, c.ink);
            if !self.detail.is_empty() {
                let below = rect.width() - 22.;
                let detail = truncated(ui, self.detail, regular(size::SMALL), c.muted, below);
                let at = pos2(rect.left() + 12., rect.top() + 40. - detail.size().y / 2.);
                painter.galley(at, detail, c.muted);
            }
            if self.selected && self.mark.is_some() {
                let at = pos2(rect.right() - 4., rect.top() + 4.);
                painter.circle_filled(at, 8.5, c.sheet);
                painter.circle_filled(at, 7., c.accent);
                icons::paint_at(painter, at, 9., Icon::Check, c.sheet);
            } else if self.selected {
                let at = pos2(rect.right() - 15., upper);
                icons::paint_at(painter, at, 13., Icon::Check, c.accent);
            }
        }
        response
    }
}

/// One line of a settings page: what it is about at the left, the control at
/// the right. The control is laid out from the right edge.
pub fn setting<'a>(
    ui: &mut Ui,
    label: impl Into<Label<'a>>,
    detail: &str,
    control: impl FnOnce(&mut Ui),
) {
    let c = colors(ui);
    let label = label.into();
    let name = label.text;
    let spot = find::spot(ui, name);
    let whole = ui.scope(|ui| {
        egui::Sides::new()
            .height(CONTROL + 8.)
            .spacing(space::XXL)
            .shrink_left()
            .wrap()
            .show(
                ui,
                |ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.;
                        named(ui, label, 18., |ui, name| {
                            ui.label(words(name, Weight::Medium, size::BODY, c.ink));
                        });
                        ui.label(words(detail, Weight::Regular, size::SMALL, c.muted));
                    });
                },
                |ui| ui.push_id(name, control),
            );
    });
    find::reach(ui, spot, whole.response.rect);
    if let Some(topic) = label.topic {
        help::explains(ui, whole.response.rect, topic);
    }
}

/// The hairline between two settings.
pub fn setting_divider(ui: &mut Ui) {
    ui.add_space(2.);
    divider(ui);
    ui.add_space(2.);
}

/// On or off, for a choice that takes effect at once.
pub fn switch(ui: &mut Ui, name: &str, on: &mut bool) -> Response {
    let c = colors(ui);
    let (rect, mut response) = ui.allocate_exact_size(vec2(36., 22.), Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let (enabled, now) = (ui.is_enabled(), *on);
    response.widget_info(|| WidgetInfo::selected(Role::Switch, enabled, now, name));
    if ui.is_rect_visible(rect) {
        let turned = ui
            .ctx()
            .animate_bool_with_time(response.id, now, ui.style().animation_time);
        let painter = ui.painter();
        let track = c.control.lerp_to_gamma(c.accent, turned);
        painter.rect_filled(rect, 11, track);
        let x = egui::lerp(rect.left() + 11.0..=rect.right() - 11., turned);
        painter.circle_filled(pos2(x, rect.center().y), 7.5, c.sheet);
        if response.has_focus() {
            focus_ring(painter, rect.expand(2.), 13, c);
        }
    }
    response
}

/// A square button with an icon and an outline, for a pair that belongs to
/// one value.
pub fn bordered_icon(ui: &mut Ui, icon: Icon, name: &str) -> Response {
    let c = colors(ui);
    let response = icon_button(ui, icon, name);
    ui.painter().rect_stroke(
        response.rect,
        RADIUS,
        Stroke::new(1.0_f32, c.line_strong),
        StrokeKind::Inside,
    );
    response
}

/// The width of the keys in a list of facts, the same for all of them. A key
/// wraps between its words, so the longest word of the list has to fit.
fn key_column(ui: &Ui, key: &str) -> f32 {
    let longest = key
        .split_whitespace()
        .map(|word| text_width(ui, word, regular(size::BODY)).ceil())
        .fold(104., f32::max);
    // The keys below this one are known from the pass before.
    let id = ui.scope_id().with("key-column");
    let pass = ui.ctx().cumulative_pass_nr();
    let (now, before) = ui.data_mut(|data| {
        let (seen, now, before) = data.get_temp_mut_or(id, (pass, 104_f32, 104_f32));
        if *seen != pass {
            (*seen, *before, *now) = (pass, *now, 104.);
        }
        *now = now.max(longest);
        (*now, *before)
    });
    if now > before {
        ui.ctx().request_discard("key-column");
    }
    now.max(before)
}

/// A key and its value on one line, for review sheets and recorded facts.
pub fn fact(ui: &mut Ui, key: &str, value: impl Into<egui::WidgetText>) {
    let muted = colors(ui).muted;
    let width = key_column(ui, key);
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            vec2(width, 18.),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.set_width(width);
                ui.label(words(key, Weight::Regular, size::BODY, muted));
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

/// Rows that belong together, separated by hairlines.
pub fn list<R>(ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> R {
    let c = colors(ui);
    egui::Frame::new()
        .fill(c.raised)
        .stroke(Stroke::new(1.0_f32, c.line))
        .corner_radius(RADIUS_LARGE)
        .inner_margin(5)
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
    let line = colors(ui).line;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.), Sense::hover());
    ui.painter()
        .rect_filled(rect.shrink2(vec2(10., 0.)), 0, line);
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
            ui.spacing_mut().item_spacing.y = space::S;
            contents(ui);
        });
}

/// A dropdown with the shared chevron instead of the default filled arrow.
pub fn combo(salt: impl std::hash::Hash + std::fmt::Debug) -> egui::ComboBox<'static> {
    egui::ComboBox::from_id_salt(salt).icon(|ui, rect, _, open| {
        let tint = colors(ui).secondary;
        let openness = if open { -1. } else { 1. };
        icons::chevron(ui.painter(), rect.center(), openness, tint);
    })
}

/// For how many passes in a row something has been on the screen, 0 in its
/// first one.
pub fn passes_shown(ui: &Ui, id: Id) -> u64 {
    let now = ui.ctx().cumulative_pass_nr();
    ui.data_mut(|d| {
        let (first, last) = d.get_temp(id).unwrap_or((now, now));
        let first = if last + 1 < now { now } else { first };
        d.insert_temp(id, (first, now));
        now - first
    })
}

/// The button of a number that has the cursor. The number runs on while its
/// key is held.
pub fn runs_on(ctx: &egui::Context) -> bool {
    let button = ctx.data(|d| d.get_temp::<Id>(running_button()));
    button.is_some() && button == ctx.memory(|m| m.focused())
}

fn running_button() -> Id {
    Id::unique("button of a number")
}

/// A dropdown that shows the entry the keyboard is on.
pub trait Dropdown {
    fn show_list<R>(self, ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> Response;
}

impl Dropdown for egui::ComboBox<'_> {
    fn show_list<R>(self, ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> Response {
        let panel = ui.layer_id();
        self.show_ui(ui, |ui| {
            // Every press in a panel brings it to the front. Its list stays
            // right above it, and below whatever opens later.
            if panel.order == ui.layer_id().order {
                ui.ctx().set_sublayer(panel, ui.layer_id());
            }
            follow_focus(ui, contents)
        })
        .response
    }
}

/// A numeric field with a button at each end, so it needs no explanation.
/// The number in the middle can still be typed or dragged.
pub fn number<N: egui::emath::Numeric>(
    ui: &mut Ui,
    value: &mut N,
    range: std::ops::RangeInclusive<N>,
    step: f64,
) -> Response {
    let c = colors(ui);
    const SIDE: f32 = 28.;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), CONTROL), Sense::hover());
    let outline = ui.painter().add(egui::Shape::Noop);
    let around = ui.painter().clone();
    let fill = ui.visuals().text_edit_bg_color();
    let (low, high) = (range.start().to_f64(), range.end().to_f64());
    let edge = |x: f32| Rect::from_min_size(pos2(x, rect.top()), vec2(SIDE, rect.height()));
    let mut child = |area: Rect, name: &str| {
        ui.new_child(egui::UiBuilder::new().max_rect(area).id_salt(name).layout(
            egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
        ))
    };
    let mut middle = child(rect.shrink2(vec2(SIDE, 1.)), "value");
    middle.spacing_mut().button_padding.x = 2.;
    middle.spacing_mut().interact_size.x = 0.;
    // More digits than fit do not cover the buttons.
    middle.shrink_clip_rect(rect.shrink2(vec2(SIDE, 0.)));
    let widgets = &mut middle.visuals_mut().widgets;
    for look in [
        &mut widgets.inactive,
        &mut widgets.hovered,
        &mut widgets.active,
    ] {
        look.weak_bg_fill = Color32::TRANSPARENT;
        look.bg_fill = Color32::TRANSPARENT;
        look.bg_stroke = Stroke::NONE;
    }
    // A text such as `4k` or `1.5` is no whole number, and its first digit is
    // not one that somebody chose. The value from before the typing stays.
    let typing = middle.scope_id().with("typing");
    let (before, flawed) = middle
        .data(|d| d.get_temp::<(f64, bool)>(typing))
        .unwrap_or((value.to_f64(), false));
    let flawed = std::cell::Cell::new(flawed);
    let read = std::cell::Cell::new(false);
    let was = value.to_f64();
    let mut response = middle
        .add(
            egui::DragValue::new(value)
                .range(range)
                .speed(step / 10.)
                .custom_parser(|text| {
                    let number = ungrouped(text).trim().parse::<i64>().ok();
                    flawed.set(number.is_none());
                    read.set(true);
                    Some(number.map_or(before, |number| number as f64))
                }),
        )
        .on_hover_text(t!("Click to type a value, or drag to change it."));
    // The arrow keys change the value without a text to read.
    let stepped = !read.get() && value.to_f64() != was;
    let state = if response.has_focus() && !stepped {
        (before, flawed.get())
    } else {
        (value.to_f64(), false)
    };
    middle.data_mut(|d| d.insert_temp(typing, state));
    let edge_ink = if state.1 { c.bad } else { c.control };
    let stroke = Stroke::new(1.0_f32, edge_ink);
    let shape = egui::epaint::RectShape::new(rect, RADIUS, fill, stroke, StrokeKind::Inside);
    around.set(outline, shape);
    for (name, area, direction) in [
        (t!("Decrease" as action), edge(rect.left()), -1.),
        (t!("Increase" as action), edge(rect.right() - SIDE), 1.),
    ] {
        let now = value.to_f64();
        // Steps land on round values: 512, 640, 768 and never 513.
        let next = ((now / step + direction * 0.5).round() * step).clamp(low, high);
        let next = if (next - now) * direction <= 0. {
            (now + direction * step).clamp(low, high)
        } else {
            next
        };
        let mut side = child(area.shrink(3.), name);
        // At the end of the range the button keeps the cursor it has, so that
        // Tab goes on from there.
        let more = next != now;
        let kept = side.scope_id().with("cursor");
        let cursor = side.data(|d| d.get_temp(kept)).unwrap_or(false);
        side.add_enabled_ui(more || cursor, |ui| {
            let (area, button) = ui.allocate_exact_size(ui.available_size(), Sense::click());
            button.widget_info(|| WidgetInfo::labeled(Role::Button, more, name));
            let near = hover_fade(ui, &button);
            let painter = ui.painter();
            painter.rect_filled(area, RADIUS - 2, c.pressed.gamma_multiply(near));
            if button.has_focus() {
                focus_ring(painter, area, RADIUS - 2, c);
                ui.data_mut(|d| d.insert_temp(running_button(), button.id));
            }
            let cursor_now = button.has_focus();
            ui.data_mut(|d| d.insert_temp(kept, cursor_now));
            if !more && cursor {
                ui.multiply_opacity(ui.visuals().disabled_alpha);
            }
            let painter = ui.painter();
            let icon = if direction < 0. {
                Icon::Dash
            } else {
                Icon::Plus
            };
            icons::paint_at(painter, area.center(), 13., icon, c.secondary);
            if more && button.clicked() {
                *value = N::from_f64(next);
                response.mark_changed();
            }
        });
    }
    response
}

/// Whether the click of this frame is the second half of a double click. The
/// first half may have moved another control under the pointer.
pub fn hasty(ui: &Ui) -> bool {
    ui.input(|i| {
        let button = egui::PointerButton::Primary;
        i.pointer.button_double_clicked(button) || i.pointer.button_triple_clicked(button)
    })
}
