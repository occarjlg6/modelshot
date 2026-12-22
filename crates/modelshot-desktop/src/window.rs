//! What ties the interface to its window and to the person in front of it:
//! the size of text, the theme, the window itself, and keeping all of them.
//!
//! The choices live in `App::interface` and are applied from there once a
//! frame, so a control only has to change a value. They are written a moment
//! after the last change, never while a wheel or a window edge still moves.
use super::*;
use eframe::egui::{
    self, Align2, Event as Input, Id, Margin, MouseWheelUnit, Stroke, Vec2, ViewportCommand,
    gui_zoom::kb_shortcuts, vec2,
};
use modelshot_engine::interface::{Interface, Theme, Window};

/// The window before anything is known about the display. In points of the
/// display, like every size that is kept.
pub(super) const OPENING: Vec2 = vec2(1400., 900.);
/// The least room every page is made for, in points of the interface.
pub(super) const LEAST: Vec2 = vec2(774., 544.);
/// The room a first window aims for, in points of the interface.
const ROOMY: Vec2 = vec2(1160., 815.);

const STEP: u16 = 10;
/// How long a value has to rest before it is written.
const REST: Duration = Duration::from_millis(700);
/// How long the new size stays on screen after a change.
const BADGE: Duration = Duration::from_millis(1400);

/// The size of text a display asks for, from its height in points.
///
/// Lines on a display with more points are smaller and read from further
/// away. Without a known display the middle one is a safe start.
pub(super) fn suited(height: Option<f32>) -> u16 {
    match height.unwrap_or(1080.) {
        ..800. => 110,
        ..1300. => 120,
        ..1900. => 140,
        _ => 160,
    }
}

/// The next round size in one direction.
pub(super) fn stepped(size: u16, steps: i32) -> u16 {
    let (least, most) = Interface::TEXT_SIZES.into_inner();
    let mut size = size;
    for _ in 0..steps.unsigned_abs() {
        size = if steps > 0 {
            size - size % STEP + STEP
        } else {
            size.saturating_sub(1) / STEP * STEP
        };
    }
    size.clamp(least, most)
}

/// The window of a first start: roomy, and clear of the bars of the desktop.
fn opening(display: Vec2, scale: f32) -> Vec2 {
    (ROOMY * scale).min(display * vec2(0.94, 0.85)).round()
}

/// What is known about the window. Nothing here is a choice.
#[derive(Default)]
pub(super) struct Keeper {
    /// What the file holds.
    saved: Interface,
    /// The choices of the last frame, and when they last changed.
    seen: Interface,
    changed: Option<Instant>,
    /// The size of the display in its own points, once it is known.
    display: Option<Vec2>,
    /// The size the window was last fitted to.
    fitted: Option<u16>,
    /// Turns of the wheel that have not made a whole step yet.
    wheel: f32,
    /// When the size of text last changed by wheel or keyboard.
    badge: Option<Instant>,
    /// Why the choices could not be kept.
    pub problem: Option<String>,
}

impl Keeper {
    pub fn new(saved: Interface) -> Self {
        Self {
            seen: saved.clone(),
            saved,
            ..Self::default()
        }
    }
}

/// How many steps the wheel and the keyboard asked for in this frame.
fn steps(ctx: &egui::Context, wheel: &mut f32) -> i32 {
    let (command, line) = ctx.options(|o| {
        let input = &o.input_options;
        (input.zoom_modifier, input.line_scroll_speed)
    });
    ctx.input_mut(|i| {
        for event in &i.events {
            *wheel += match event {
                Input::MouseWheel {
                    unit,
                    delta,
                    modifiers,
                    ..
                } if modifiers.matches_any(command) => match unit {
                    MouseWheelUnit::Line | MouseWheelUnit::Page => delta.y,
                    MouseWheelUnit::Point => delta.y / line,
                },
                // Two fingers on a touchpad that move apart or together.
                Input::Zoom(factor) => factor.ln() / 0.1,
                _ => 0.,
            };
        }
        let mut steps = wheel.trunc();
        *wheel -= steps;
        for (shortcut, step) in [
            (kb_shortcuts::ZOOM_IN, 1.),
            (kb_shortcuts::ZOOM_IN_SECONDARY, 1.),
            (kb_shortcuts::ZOOM_OUT, -1.),
        ] {
            if i.consume_shortcut(&shortcut) {
                steps += step;
            }
        }
        steps as i32
    })
}

impl App {
    /// The size of text and controls in percent.
    pub(super) fn text_size(&self) -> u16 {
        let chosen = self.interface.text_size;
        chosen.unwrap_or_else(|| suited(self.window.display.map(|d| d.y)))
    }

    /// Apply the choices to the window and keep them. Called once a frame.
    pub(super) fn adapt(&mut self, ctx: &egui::Context) {
        self.resize_text(ctx);
        let ready = self.apply(ctx);
        if ready {
            self.fit_window(ctx);
        }
        self.keep(ctx);
    }

    fn resize_text(&mut self, ctx: &egui::Context) {
        let steps = steps(ctx, &mut self.window.wheel);
        let before = self.text_size();
        if steps != 0 {
            self.interface.text_size = Some(stepped(before, steps));
        } else if ctx.input_mut(|i| i.consume_shortcut(&kb_shortcuts::ZOOM_RESET)) {
            self.interface.text_size = None;
        } else {
            return;
        }
        // Also at either end, where nothing else would answer.
        self.window.badge = Some(Instant::now());
    }

    /// True once the interface has the size it should have.
    fn apply(&mut self, ctx: &egui::Context) -> bool {
        let scale = ctx.zoom_factor();
        if self.window.display.is_none() {
            // The first display counts. A window that is moved to another one
            // must not change its text halfway.
            let display = ctx.input(|i| i.viewport().monitor_size);
            self.window.display = display.map(|size| size * scale).filter(|d| d.y > 1.);
        }
        let wanted = f32::from(self.text_size()) / 100.;
        let theme = match self.interface.theme {
            Theme::System => egui::ThemePreference::System,
            Theme::Light => egui::ThemePreference::Light,
            Theme::Dark => egui::ThemePreference::Dark,
        };
        if ctx.options(|o| o.theme_preference) != theme {
            ctx.set_theme(theme);
        }
        let time = if self.interface.reduce_motion {
            0.
        } else {
            ANIMATION
        };
        if ctx.global_style().animation_time != time {
            ctx.all_styles_mut(|s| s.animation_time = time);
        }
        if scale == wanted {
            return true;
        }
        ctx.set_zoom_factor(wanted);
        if self.window.fitted.is_none() {
            // The first picture already has the right size.
            ctx.request_discard("text size");
        }
        false
    }

    /// Keep the pages whole at the new size, and open the first window with
    /// enough room for them.
    fn fit_window(&mut self, ctx: &egui::Context) {
        let size = self.text_size();
        if self.window.fitted == Some(size) {
            return;
        }
        let first = self.window.fitted.is_none();
        let scale = ctx.zoom_factor();
        let mut least = LEAST;
        if let Some(display) = self.window.display {
            // Large text on a small display still has to leave the window whole.
            least = least.min(display * 0.8 / scale);
            if first && self.interface.window.is_none() {
                let size = opening(display, scale) / scale;
                ctx.send_viewport_cmd(ViewportCommand::InnerSize(size));
            }
        } else if first {
            // Some systems name the display only after the first frame.
            ctx.request_repaint();
            return;
        }
        self.window.fitted = Some(size);
        ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(least));
    }

    /// Notice how the window was left, and write what changed once it rests.
    fn keep(&mut self, ctx: &egui::Context) {
        if self.interface.forget_window {
            self.interface.window = None;
        } else if self.window.fitted.is_some() {
            let scale = ctx.zoom_factor();
            let window = ctx.input(|i| window_now(i.viewport(), scale, self.interface.window));
            self.interface.window = window.or(self.interface.window);
        }
        if self.interface != self.window.seen {
            self.window.seen = self.interface.clone();
            self.window.changed = Some(Instant::now());
        }
        let Some(changed) = self.window.changed else {
            return;
        };
        let rested = changed.elapsed() >= REST;
        if !rested && !ctx.input(|i| i.viewport().close_requested()) {
            ctx.request_repaint_after(REST);
            return;
        }
        self.window.changed = None;
        if self.interface != self.window.saved {
            let result = self.home.save_interface(&self.interface);
            self.window.problem = result.err().map(|error| error.to_string());
            if self.window.problem.is_none() {
                self.window.saved = self.interface.clone();
            }
        }
    }

    /// The new size of text for a moment, as browsers show it.
    pub(super) fn size_badge(&mut self, ctx: &egui::Context) {
        let Some(since) = self.window.badge else {
            return;
        };
        let Some(left) = BADGE.checked_sub(since.elapsed()) else {
            self.window.badge = None;
            return;
        };
        ctx.request_repaint_after(left);
        let reset = ctx.format_shortcut(&kb_shortcuts::ZOOM_RESET);
        let text = match self.interface.text_size {
            Some(size) => format!("Text size {size}%"),
            None => format!("Text size {}%, automatic", self.text_size()),
        };
        egui::Area::new(Id::unique("text-size"))
            .order(egui::Order::Tooltip)
            .anchor(Align2::CENTER_TOP, vec2(0., 20.))
            .interactable(false)
            .show(ctx, |ui| {
                let c = colors(ui);
                egui::Frame::new()
                    .fill(c.raised)
                    .stroke(Stroke::new(1.0_f32, c.line_strong))
                    .corner_radius(RADIUS_LARGE)
                    .shadow(ui.visuals().popup_shadow)
                    .inner_margin(Margin::symmetric(16, 10))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(words(text, Weight::Semibold, size::BODY, c.ink));
                            if self.interface.text_size.is_some() {
                                small(ui, format!("{reset} for automatic"));
                            }
                        });
                    });
            });
    }
}

/// The size to come back to. A maximized window keeps the one it had before.
fn window_now(viewport: &egui::ViewportInfo, scale: f32, before: Option<Window>) -> Option<Window> {
    if viewport.minimized == Some(true) || viewport.fullscreen == Some(true) {
        return None;
    }
    let maximized = viewport.maximized == Some(true);
    if maximized && let Some(before) = before {
        return Some(Window {
            maximized,
            ..before
        });
    }
    let size = (viewport.inner_rect?.size() * scale).round();
    let kept = |x: f32| (200. ..=16_000.).contains(&x).then_some(x as u16);
    Some(Window {
        width: kept(size.x)?,
        height: kept(size.y)?,
        maximized,
    })
}
