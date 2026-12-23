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
use modelshot_engine::interface::{Interface, TextSize, Theme, Window};
use modelshot_lang::{Language, current, speak, speak_here};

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
// A busy machine can take seconds between two pictures of a test.
const BADGE: Duration = Duration::from_millis(if cfg!(test) { 60_000 } else { 1400 });

/// Tests run side by side, so each of them has a language of its own.
pub(super) fn speak_from_now(language: Language) {
    if cfg!(test) {
        speak_here(language);
    } else {
        speak(language);
    }
}

/// The size of text that suits a display, from its height in points.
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
    (ROOMY * scale).min(inside(display)).round()
}

/// The size of text that applies on a display of this height.
fn size_of_text(chosen: Option<TextSize>, height: Option<f32>) -> u16 {
    match chosen {
        None => TextSize::USUAL,
        Some(TextSize::Percent(size)) => size,
        Some(TextSize::Automatic) => suited(height),
    }
}

/// The size a window opens with on a display, or none if the one it was left
/// with has room there.
fn fitting(left: Option<Window>, display: Vec2, scale: f32) -> Option<Vec2> {
    let Some(left) = left else {
        return Some(opening(display, scale));
    };
    let left = vec2(left.width.into(), left.height.into());
    // It was left on a larger display.
    let larger = left.x > display.x || left.y > display.y;
    larger.then(|| left.min(inside(display)))
}

/// The size to open with where the display is known before the window is there.
///
/// Elsewhere the first picture has to be drawn before the size can be right. On
/// a Mac without a graphics card, OpenGL draws some pictures slanted after such
/// a change, for as long as the window has that size.
pub(super) fn known_size(interface: &Interface) -> Option<Vec2> {
    let display = main_display()?;
    let scale = f32::from(size_of_text(interface.text_size, Some(display.y))) / 100.;
    fitting(interface.window, display, scale)
}

/// The display that a new window opens on, in points.
#[cfg(target_os = "macos")]
fn main_display() -> Option<Vec2> {
    let thread = objc2::MainThreadMarker::new()?;
    let size = objc2_app_kit::NSScreen::mainScreen(thread)?.frame().size;
    Some(vec2(size.width as f32, size.height as f32)).filter(|size| size.min_elem() > 1.)
}

#[cfg(not(target_os = "macos"))]
fn main_display() -> Option<Vec2> {
    None
}

/// The part of a display that a window covers without its frame or the bars
/// of the desktop getting in its way.
fn inside(display: Vec2) -> Vec2 {
    (display * vec2(0.94, 0.85)).round()
}

/// What is known about the window. Nothing here is a choice.
#[derive(Default)]
pub(super) struct Keeper {
    /// The choices when they were last written or read.
    saved: Interface,
    /// The choices of the last frame, and when they last changed.
    seen: Interface,
    changed: Option<Instant>,
    /// The size of the first display in its own points, once it is known.
    display: Option<Vec2>,
    /// The zoom of the last frame.
    scale: Option<f32>,
    /// It opened with the size of `known_size` and needs no other.
    pub sized: bool,
    /// What the window was last fitted to.
    fitted: Option<Fit>,
    /// Frames without a word about the display.
    waited: u8,
    /// Frames left in which the window becomes maximized, as it was left.
    maximizing: u8,
    /// Turns of the wheel that have not made a whole step yet.
    wheel: f32,
    /// When the size of text last changed by wheel or keyboard.
    badge: Option<Instant>,
    /// Why the choices could not be kept.
    pub problem: Option<String>,
}

/// The size of text, and the display the window is on.
#[derive(Clone, Copy, PartialEq)]
struct Fit {
    text: u16,
    /// Pixels in a point of the display. The system keeps the least size of a
    /// window in pixels, so it is told again on another display.
    pixels: Option<f32>,
    display: Option<Vec2>,
}

impl Keeper {
    /// Long enough for every window manager to answer.
    const MAXIMIZING: u8 = 40;
    const PATIENCE: u8 = 40;

    pub fn new(saved: Interface) -> Self {
        let maximized = saved.window.is_some_and(|w| w.maximized) && !saved.forget_window;
        Self {
            maximizing: if maximized { Self::MAXIMIZING } else { 0 },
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

/// What Command does with W and M in every window of a Mac. Elsewhere the
/// window takes these keys, but the menu that comes with ours has neither.
pub(super) fn mac_keys(ctx: &egui::Context) {
    for (key, command) in [
        (egui::Key::W, ViewportCommand::Close),
        (egui::Key::M, ViewportCommand::Minimized(true)),
    ] {
        let shortcut = egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, key);
        if ctx.input_mut(|i| i.consume_shortcut(&shortcut)) {
            ctx.send_viewport_cmd(command);
        }
    }
}

impl App {
    /// The size of text and controls in percent.
    pub(super) fn text_size(&self) -> u16 {
        size_of_text(self.interface.text_size, self.window.display.map(|d| d.y))
    }

    /// Apply the choices to the window and keep them. Called once a frame.
    pub(super) fn adapt(&mut self, ctx: &egui::Context) {
        self.change_language();
        if self.checking {
            return;
        }
        self.resize_text(ctx);
        if cfg!(target_os = "macos") {
            mac_keys(ctx);
        }
        // The system was asked about the display before a new zoom took hold.
        let scale = ctx.zoom_factor();
        let scale = self.window.scale.replace(scale).unwrap_or(scale);
        let display = ctx.input(|i| i.viewport().monitor_size);
        let display = display
            .map(|size| (size * scale).round())
            .filter(|d| d.y > 1.);
        // The first display counts. A window that is moved to another one must
        // not change its text halfway.
        self.window.display = self.window.display.or(display);
        let ready = self.apply(ctx);
        if ready {
            self.fit_window(ctx, display);
            self.maximize_again(ctx);
        }
        self.keep(ctx, display);
    }

    /// Speak the language that was chosen from now on. What was said in the
    /// one before goes.
    fn change_language(&mut self) {
        let chosen = settings::language(&self.interface);
        if chosen == current() {
            return;
        }
        // To restore the defaults can change the language as well.
        let restored = |status: &(String, bool)| status.0 == settings::restored();
        let restored = self.status.as_ref().is_some_and(restored);
        speak_from_now(chosen);
        self.status = restored.then(|| (settings::restored().into(), false));
        self.shell.caution = None;
        self.shell.jump = None;
        self.shell.book.turn();
    }

    fn resize_text(&mut self, ctx: &egui::Context) {
        let steps = steps(ctx, &mut self.window.wheel);
        let before = self.text_size();
        if steps != 0 {
            self.interface.text_size = Some(TextSize::Percent(stepped(before, steps)));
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
        if ctx.zoom_factor() == wanted {
            return true;
        }
        ctx.set_zoom_factor(wanted);
        if self.window.fitted.is_none() {
            // The first picture already has the right size.
            ctx.request_discard(same!("text size"));
        }
        false
    }

    /// Keep the pages whole at the new size, and open the first window with
    /// enough room for them.
    fn fit_window(&mut self, ctx: &egui::Context, display: Option<Vec2>) {
        let scale = ctx.zoom_factor();
        let first = self.window.fitted.is_none();
        let fit = Fit {
            text: self.text_size(),
            pixels: ctx.input(|i| i.viewport().native_pixels_per_point),
            display: display.or(self.window.display),
        };
        if self.window.fitted == Some(fit) {
            return;
        }
        let mut least = LEAST;
        if let Some(display) = fit.display {
            // Large text on a small display still has to leave the window whole.
            least = least.min(display * 0.8 / scale);
            // A maximized window has the whole display already. A size would undo
            // that.
            let left = self.interface.window;
            let whole = left.is_some() && ctx.input(|i| i.viewport().maximized == Some(true));
            let size = match first && !self.window.sized && !whole {
                true => fitting(left, display, scale),
                false => None,
            };
            if let Some(size) = size {
                ctx.send_viewport_cmd(ViewportCommand::InnerSize(size / scale));
            }
        } else if first && self.window.waited < Keeper::PATIENCE {
            // Some systems name the display only after the first frame.
            self.window.waited += 1;
            ctx.request_repaint();
            return;
        }
        self.window.fitted = Some(fit);
        ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(least));
    }

    /// Some systems ignore the wish for a maximized window until it is on the
    /// screen, so it is asked for once more.
    fn maximize_again(&mut self, ctx: &egui::Context) {
        let left = self.window.maximizing;
        if left == 0 {
            return;
        }
        if ctx.input(|i| i.viewport().maximized == Some(true)) {
            self.window.maximizing = 0;
            return;
        }
        if left == Keeper::MAXIMIZING - 3 {
            ctx.send_viewport_cmd(ViewportCommand::Maximized(true));
        }
        self.window.maximizing = left - 1;
        ctx.request_repaint();
    }

    /// Every choice goes back, also one that another window saved meanwhile.
    pub(super) fn restore_interface(&mut self) {
        let Interface {
            window,
            tour_taken,
            benchmark_written,
            ..
        } = self.window.saved;
        self.window.saved = Interface {
            window,
            tour_taken,
            benchmark_written,
            ..self.home.interface()
        };
        self.interface.reset();
        self.window.changed = Some(Instant::now());
    }

    /// Notice how the window was left, and write what changed once it rests.
    /// `display` is the one it is on now, if the system names it.
    fn keep(&mut self, ctx: &egui::Context, display: Option<Vec2>) {
        if self.interface.forget_window {
            self.interface.window = None;
        } else if self.window.fitted.is_some() && self.window.maximizing == 0 {
            let scale = ctx.zoom_factor();
            let window = ctx.input(|i| {
                let size = i.viewport_rect().size() * scale;
                window_now(
                    i.viewport(),
                    size,
                    display.or(self.window.display),
                    self.interface.window,
                )
            });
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
            let result = self
                .home
                .save_interface(&self.interface, &self.window.saved);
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
        let shown = |size: u16| percent(f64::from(size) / 100., 0);
        let text = t!("Text size {percent}", percent = shown(self.text_size()));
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
                            if self.text_size() != TextSize::USUAL {
                                let shortcut = shell::keys_label(ui, &kb_shortcuts::ZOOM_RESET);
                                let percent = shown(TextSize::USUAL);
                                small(ui, t!("{shortcut} for {percent}", shortcut, percent));
                            }
                        });
                    });
            });
    }
}

/// The size to come back to. A maximized window keeps the one it had before.
fn window_now(
    viewport: &egui::ViewportInfo,
    size: Vec2,
    display: Option<Vec2>,
    before: Option<Window>,
) -> Option<Window> {
    if viewport.minimized == Some(true) || viewport.fullscreen == Some(true) {
        return None;
    }
    let maximized = viewport.maximized == Some(true);
    // Some window managers show it fullscreen without telling the application.
    if !maximized && display.is_some_and(|display| (size - display).min_elem() >= -0.5) {
        return None;
    }
    if maximized && let Some(before) = before {
        return Some(Window {
            maximized,
            ..before
        });
    }
    let size = size.round();
    let kept = |x: f32| (200. ..=16_000.).contains(&x).then_some(x as u16);
    Some(Window {
        width: kept(size.x)?,
        height: kept(size.y)?,
        maximized,
    })
}
