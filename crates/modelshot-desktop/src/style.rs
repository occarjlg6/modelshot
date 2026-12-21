//! Design tokens and the egui theme.
//!
//! Every color, type size, radius and spacing step used by the desktop is
//! defined here, so the look of the whole application changes in one place.
//! Reusable components built from these tokens live in `widgets`.
use eframe::egui::{self, Color32, FontId, RichText, Stroke, Ui, vec2};

// Surfaces, from the window chrome inward.
pub const SIDEBAR: Color32 = Color32::from_rgb(237, 241, 238);
pub const SIDEBAR_HOVER: Color32 = Color32::from_rgb(225, 231, 227);
pub const BG: Color32 = Color32::from_rgb(251, 252, 251);
pub const SURFACE: Color32 = Color32::WHITE;
pub const SUNKEN: Color32 = Color32::from_rgb(243, 245, 243);
pub const HOVER: Color32 = Color32::from_rgb(235, 239, 236);
pub const LINE: Color32 = Color32::from_rgb(224, 229, 225);
pub const LINE_STRONG: Color32 = Color32::from_rgb(196, 204, 199);
/// Outline of text fields, menus and checkboxes. Nothing but the outline shows
/// where these controls are, so it keeps a 3:1 contrast with every surface.
pub const CONTROL_LINE: Color32 = Color32::from_rgb(130, 143, 137);

// Text. Each tone keeps at least 4.5:1 contrast on every surface above.
pub const INK: Color32 = Color32::from_rgb(21, 31, 29);
pub const SECONDARY: Color32 = Color32::from_rgb(60, 74, 71);
pub const MUTED: Color32 = Color32::from_rgb(92, 105, 102);

// One brand accent and three semantic tones. A tone is always paired with
// an icon or a word, never used as the only signal.
pub const ACCENT: Color32 = Color32::from_rgb(14, 104, 90);
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(10, 86, 74);
pub const ACCENT_SOFT: Color32 = Color32::from_rgb(223, 240, 234);
pub const GOOD: Color32 = Color32::from_rgb(21, 115, 69);
pub const GOOD_SOFT: Color32 = Color32::from_rgb(226, 242, 232);
pub const BAD: Color32 = Color32::from_rgb(176, 50, 38);
pub const BAD_SOFT: Color32 = Color32::from_rgb(252, 235, 231);
pub const WARN: Color32 = Color32::from_rgb(128, 80, 0);
pub const WARN_SOFT: Color32 = Color32::from_rgb(252, 242, 216);
pub const WHITE: Color32 = Color32::WHITE;

/// Type scale in points.
pub mod size {
    pub const DISPLAY: f32 = 30.;
    pub const TITLE: f32 = 22.;
    pub const HEADING: f32 = 16.;
    pub const BODY: f32 = 14.;
    pub const SMALL: f32 = 12.5;
    pub const TINY: f32 = 11.;
    pub const MONO: f32 = 12.5;
}

/// Spacing steps on a four point grid.
pub mod space {
    pub const XS: f32 = 4.;
    pub const S: f32 = 8.;
    pub const M: f32 = 12.;
    pub const L: f32 = 16.;
    pub const XL: f32 = 24.;
    pub const XXL: f32 = 32.;
}

pub const RADIUS: u8 = 6;
pub const RADIUS_LARGE: u8 = 10;
/// Height shared by buttons, inputs, tabs and menu rows.
pub const CONTROL: f32 = 30.;

/// Reading measures. Forms stay narrow, evidence gets room for two columns.
pub const FORM_WIDTH: f32 = 640.;
pub const PAGE_WIDTH: f32 = 960.;

pub const SIDEBAR_WIDTH: f32 = 212.;
pub const RAIL_WIDTH: f32 = 56.;
/// Below this window width the sidebar becomes an icon rail.
pub const RAIL_BELOW: f32 = 1000.;

pub fn install(ctx: &egui::Context) {
    let mut v = egui::Visuals::light();
    v.override_text_color = None;
    v.hyperlink_color = ACCENT;
    v.warn_fg_color = WARN;
    v.error_fg_color = BAD;
    v.panel_fill = BG;
    v.faint_bg_color = SUNKEN;
    v.extreme_bg_color = SURFACE;
    v.text_edit_bg_color = Some(SURFACE);
    v.window_fill = SURFACE;
    v.window_stroke = Stroke::new(1.0_f32, LINE_STRONG);
    v.window_corner_radius = RADIUS_LARGE.into();
    v.menu_corner_radius = 8.into();
    v.window_shadow = egui::Shadow {
        offset: [0, 10],
        blur: 28,
        spread: 0,
        color: Color32::from_black_alpha(36),
    };
    v.popup_shadow = egui::Shadow {
        offset: [0, 4],
        blur: 14,
        spread: 0,
        color: Color32::from_black_alpha(26),
    };
    v.selection.bg_fill = ACCENT_SOFT;
    // Also the outline of a focused text field.
    v.selection.stroke = Stroke::new(2.0_f32, ACCENT);
    v.indent_has_left_vline = false;
    v.collapsing_header_frame = false;

    let w = &mut v.widgets;
    w.noninteractive.bg_fill = BG;
    w.noninteractive.weak_bg_fill = BG;
    w.noninteractive.bg_stroke = Stroke::new(1.0_f32, LINE);
    w.noninteractive.fg_stroke = Stroke::new(1.0_f32, INK);
    w.inactive.bg_fill = SURFACE;
    w.inactive.weak_bg_fill = SURFACE;
    w.inactive.bg_stroke = Stroke::new(1.0_f32, CONTROL_LINE);
    w.inactive.fg_stroke = Stroke::new(1.0_f32, INK);
    w.hovered.bg_fill = SUNKEN;
    w.hovered.weak_bg_fill = SUNKEN;
    w.hovered.bg_stroke = Stroke::new(1.0_f32, MUTED);
    w.hovered.fg_stroke = Stroke::new(1.0_f32, INK);
    // Keyboard focus and a pressed control share this state in egui.
    // A two point accent outline keeps the focused control easy to find.
    w.active.bg_fill = HOVER;
    w.active.weak_bg_fill = HOVER;
    w.active.bg_stroke = Stroke::new(2.0_f32, ACCENT);
    w.active.fg_stroke = Stroke::new(1.0_f32, INK);
    w.open.bg_fill = SUNKEN;
    w.open.weak_bg_fill = SUNKEN;
    w.open.bg_stroke = Stroke::new(1.0_f32, MUTED);
    w.open.fg_stroke = Stroke::new(1.0_f32, INK);
    for state in [
        &mut w.noninteractive,
        &mut w.inactive,
        &mut w.hovered,
        &mut w.active,
        &mut w.open,
    ] {
        state.corner_radius = RADIUS.into();
        state.expansion = 0.;
    }
    ctx.set_visuals(v);

    ctx.global_style_mut(|s| {
        s.spacing.item_spacing = vec2(space::S, space::S);
        s.spacing.button_padding = vec2(space::M, 6.);
        s.spacing.interact_size = vec2(36., CONTROL);
        s.spacing.indent = 20.;
        s.spacing.icon_width = 16.;
        s.spacing.icon_width_inner = 9.;
        s.spacing.icon_spacing = 7.;
        s.spacing.combo_width = 140.;
        s.spacing.menu_margin = egui::Margin::same(6);
        s.spacing.window_margin = egui::Margin::same(20);
        s.spacing.tooltip_width = 340.;
        s.spacing.scroll.bar_width = 8.;
        // Interface labels behave like a native application. Only evidence
        // text opts in to selection, see `widgets::selectable`.
        s.interaction.selectable_labels = false;
        s.interaction.tooltip_delay = 0.35;
        s.animation_time = 0.12;
        for (style, font) in [
            (egui::TextStyle::Heading, FontId::proportional(size::TITLE)),
            (egui::TextStyle::Body, FontId::proportional(size::BODY)),
            (egui::TextStyle::Button, FontId::proportional(13.5)),
            (egui::TextStyle::Small, FontId::proportional(size::SMALL)),
            (egui::TextStyle::Monospace, FontId::monospace(size::MONO)),
        ] {
            s.text_styles.insert(style, font);
        }
    });
}

pub fn title(ui: &mut Ui, text: impl Into<String>) {
    ui.label(RichText::new(text).size(size::TITLE).color(INK));
}

pub fn heading(ui: &mut Ui, text: impl Into<String>) {
    ui.label(RichText::new(text).size(size::HEADING).color(INK));
}

/// Supporting text. Wraps, and never competes with the content it explains.
pub fn hint(ui: &mut Ui, text: impl Into<String>) {
    ui.label(RichText::new(text).size(13.).color(MUTED));
}

/// A caption above a form control.
pub fn field_label(ui: &mut Ui, text: impl Into<String>) {
    ui.label(RichText::new(text).size(size::SMALL).color(SECONDARY));
}

/// A small spaced caption that names a block of evidence.
pub fn overline(ui: &mut Ui, text: &str) {
    ui.label(
        RichText::new(text.to_uppercase())
            .size(size::TINY)
            .color(MUTED)
            .extra_letter_spacing(0.7),
    );
}

pub fn mono(text: impl Into<String>) -> RichText {
    RichText::new(text).monospace().color(INK)
}

pub fn pct(score: Option<f64>) -> String {
    score.map_or_else(|| "—".into(), |x| format!("{:.1}%", x * 100.))
}

/// A signed change in percentage points with a typographic minus.
pub fn points(change: f64) -> String {
    let value = change * 100.;
    if value.abs() < 0.05 {
        "0.0 pp".into()
    } else if value < 0. {
        format!("−{:.1} pp", -value)
    } else {
        format!("+{value:.1} pp")
    }
}

/// A compact UTC time for lists and headings. Hover text carries the exact
/// recorded value from the engine.
pub fn when(ms: u64) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let seconds = ms / 1000;
    let days = (seconds / 86_400) as i64;
    let (hour, minute) = ((seconds % 86_400) / 3600, (seconds % 3600) / 60);
    // Civil date from a day count, after Howard Hinnant's public domain algorithm.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!(
        "{day} {} {year}, {hour:02}:{minute:02} UTC",
        MONTHS[(month - 1) as usize]
    )
}

/// The provider name people recognize, for a stored provider key.
pub fn provider_name(key: &str) -> &str {
    match key {
        "mock" => "Simulation",
        "manual" => "Manual import",
        "ollama" => "Ollama",
        "compatible" => "Local OpenAI-compatible",
        "openai" => "OpenAI",
        "openrouter" => "OpenRouter",
        "anthropic" => "Anthropic",
        "gemini" => "Google Gemini",
        other => other,
    }
}

/// Limit the reading measure even when the window is maximized.
pub fn column(ui: &mut Ui, width: f32, contents: impl FnOnce(&mut Ui)) {
    let mut bounds = ui.available_rect_before_wrap();
    let extra = (bounds.width() - width).max(0.) / 2.;
    bounds.min.x += extra;
    bounds.max.x -= extra;
    ui.scope_builder(egui::UiBuilder::new().max_rect(bounds), |ui| {
        ui.set_min_width(bounds.width());
        contents(ui);
    });
}
