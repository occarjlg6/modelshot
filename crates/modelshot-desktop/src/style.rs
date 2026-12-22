//! Design tokens: colors for both themes, type, spacing and the egui style.
//!
//! Every color, type size, radius and spacing step used by the desktop is
//! defined here, so the look of the whole application changes in one place.
//! Reusable components built from these tokens live in `widgets`.
use crate::find;
use eframe::egui::{
    self, Color32, FontData, FontDefinitions, FontFamily, FontId, FontTweak, RichText, Stroke, Ui,
    epaint::text::VariationCoords, vec2,
};
use std::sync::{Arc, LazyLock};

/// The colors of one theme. Names say what a color is for, never its hue.
///
/// Text tones keep at least 4.5:1 contrast on every surface of their theme.
/// `control` and the marks keep 3:1, because they carry meaning on their own.
pub struct Palette {
    /// The window behind the page, where navigation lives.
    pub chrome: Color32,
    /// The page itself.
    pub sheet: Color32,
    /// Panels that stand on the page.
    pub raised: Color32,
    /// Wells inside the page: evidence, side panels, quiet notices.
    pub sunken: Color32,
    pub hover: Color32,
    pub pressed: Color32,
    pub line: Color32,
    pub line_strong: Color32,
    /// Outline of fields and checkboxes. Nothing else shows where they are.
    pub control: Color32,

    pub ink: Color32,
    pub secondary: Color32,
    pub muted: Color32,

    pub accent: Color32,
    pub accent_soft: Color32,
    pub primary: Color32,
    pub primary_hover: Color32,
    pub on_primary: Color32,

    // Three tones with meaning. `soft` is a tint behind text, `mark` a solid
    // shape. A tone always comes with an icon or a word.
    pub good: Color32,
    pub good_soft: Color32,
    pub good_mark: Color32,
    pub bad: Color32,
    pub bad_soft: Color32,
    pub bad_mark: Color32,
    pub warn: Color32,
    pub warn_soft: Color32,
    pub warn_mark: Color32,
    /// Icons on top of a mark.
    pub on_mark: Color32,

    /// Behind a line, and behind the words of it, that differ between answers.
    pub differs: Color32,
    pub differs_words: Color32,
    /// Behind a control that a search led to, and behind words in evidence.
    pub found: Color32,
    pub found_words: Color32,

    pub shadow: Color32,
    pub backdrop: Color32,
}

const fn hex(value: u32) -> Color32 {
    Color32::from_rgb((value >> 16) as u8, (value >> 8) as u8, value as u8)
}

pub static LIGHT: Palette = Palette {
    chrome: hex(0xF1F4F2),
    sheet: hex(0xFFFFFF),
    raised: hex(0xFFFFFF),
    sunken: hex(0xF6F8F7),
    hover: hex(0xEDF1EF),
    pressed: hex(0xE4EAE7),
    line: hex(0xE3E8E5),
    line_strong: hex(0xCBD3CF),
    control: hex(0x80908A),
    ink: hex(0x0F1A17),
    secondary: hex(0x41504B),
    muted: hex(0x5C6B66),
    accent: hex(0x0D7663),
    accent_soft: hex(0xE0F3EC),
    primary: hex(0x12302B),
    primary_hover: hex(0x1F4A42),
    on_primary: hex(0xFFFFFF),
    good: hex(0x0B6E5B),
    good_soft: hex(0xDDF3EA),
    good_mark: hex(0x00806A),
    bad: hex(0xB4301A),
    bad_soft: hex(0xFDEAE5),
    bad_mark: hex(0xC6301C),
    warn: hex(0x7F5200),
    warn_soft: hex(0xFCF1D9),
    warn_mark: hex(0xA86F06),
    on_mark: hex(0xFFFFFF),
    differs: hex(0xFBF3DF),
    differs_words: hex(0xF3D48F),
    found: hex(0xFDEBA8),
    found_words: hex(0xFFD84D),
    shadow: Color32::from_rgba_premultiplied(3, 5, 4, 38),
    backdrop: Color32::from_rgba_premultiplied(4, 8, 7, 90),
};

/// Selected against its own surfaces, not an inversion of the light theme.
pub static DARK: Palette = Palette {
    chrome: hex(0x0C1110),
    sheet: hex(0x141A18),
    raised: hex(0x1A211F),
    sunken: hex(0x0F1513),
    hover: hex(0x212927),
    pressed: hex(0x2A3431),
    line: hex(0x26302D),
    line_strong: hex(0x3A4642),
    control: hex(0x6C7D77),
    ink: hex(0xEDF3F0),
    secondary: hex(0xB7C4BF),
    muted: hex(0x8F9E98),
    accent: hex(0x5CD0B3),
    accent_soft: hex(0x163229),
    primary: hex(0xC4EFDE),
    primary_hover: hex(0xDDF8EC),
    on_primary: hex(0x0E2822),
    good: hex(0x63D3B4),
    good_soft: hex(0x15322A),
    good_mark: hex(0x12A085),
    bad: hex(0xFF9580),
    bad_soft: hex(0x3B1D17),
    bad_mark: hex(0xDE4E36),
    warn: hex(0xEFC06A),
    warn_soft: hex(0x33270F),
    warn_mark: hex(0xC59430),
    on_mark: hex(0x08110E),
    differs: hex(0x272011),
    differs_words: hex(0x5F4713),
    found: hex(0x40310D),
    found_words: hex(0x7A5C00),
    shadow: Color32::from_rgba_premultiplied(0, 0, 0, 120),
    backdrop: Color32::from_rgba_premultiplied(0, 0, 0, 140),
};

/// The palette of the theme this part of the interface is painted in.
pub fn colors(ui: &Ui) -> &'static Palette {
    if ui.visuals().dark_mode {
        &DARK
    } else {
        &LIGHT
    }
}

/// The type scale in points. Every text uses one of these seven sizes, so a
/// size tells how important a text is and never only fills a gap.
pub mod size {
    /// Scores, and the promise on the welcome page.
    pub const DISPLAY: f32 = 32.;
    /// The finding at the top of a result, and the amounts to authorize.
    pub const HEADLINE: f32 = 24.;
    /// The name of a page.
    pub const TITLE: f32 = 17.;
    /// The name of a section or of an open snapshot.
    pub const HEADING: f32 = 15.;
    /// What is read or pressed, evidence included.
    pub const BODY: f32 = 13.;
    /// What stands beside a value or explains it.
    pub const SMALL: f32 = 12.;
    /// Tags, keys, ages and axes.
    pub const TINY: f32 = 11.;
}

/// Spacing steps on a four point grid.
pub mod space {
    pub const XS: f32 = 4.;
    pub const S: f32 = 8.;
    pub const M: f32 = 12.;
    pub const L: f32 = 16.;
    pub const XXL: f32 = 32.;
}

pub const RADIUS: u8 = 7;
pub const RADIUS_LARGE: u8 = 11;
/// Height shared by buttons, inputs, tabs and menu rows.
pub const CONTROL: f32 = 30.;

/// Reading measures. Forms stay narrow, evidence uses the room it gets.
pub const FORM_WIDTH: f32 = 620.;
pub const PAGE_WIDTH: f32 = 1120.;
/// Results put more things side by side instead of stopping at one column.
pub const RESULTS_WIDTH: f32 = 1800.;
/// From this width on, notes stand beside what they are about.
pub const WITH_NOTES: f32 = 1240.;

pub const SIDEBAR_WIDTH: f32 = 224.;
pub const RAIL_WIDTH: f32 = 60.;
/// Below this window width the sidebar becomes an icon rail.
pub const RAIL_BELOW: f32 = 940.;
/// The gap that separates the page from the window edges.
pub const SHEET_MARGIN: f32 = 8.;
/// The least room between the edges of the page and its contents.
pub const PAGE_MARGIN: f32 = 28.;

/// How long a control takes to change its look, in seconds.
pub const ANIMATION: f32 = 0.13;

/// Weights of the bundled typeface.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Weight {
    Regular,
    Medium,
    Semibold,
    /// Tighter shapes for large sizes.
    Display,
}

static FAMILIES: LazyLock<[FontFamily; 3]> =
    LazyLock::new(|| ["medium", "semibold", "display"].map(|name| FontFamily::Name(name.into())));

pub fn font(weight: Weight, size: f32) -> FontId {
    let family = match weight {
        Weight::Regular => FontFamily::Proportional,
        Weight::Medium => FAMILIES[0].clone(),
        Weight::Semibold => FAMILIES[1].clone(),
        Weight::Display => FAMILIES[2].clone(),
    };
    FontId::new(size, family)
}

pub fn regular(size: f32) -> FontId {
    font(Weight::Regular, size)
}

pub fn medium(size: f32) -> FontId {
    font(Weight::Medium, size)
}

pub fn semibold(size: f32) -> FontId {
    font(Weight::Semibold, size)
}

/// Inter, one variable file with a weight and an optical size axis. The
/// license ships in `assets/fonts/OFL.txt` and is shown under Tools, About.
static INTER: &[u8] = include_bytes!("../assets/fonts/InterVariable.ttf");
pub static INTER_LICENSE: &str = include_str!("../assets/fonts/OFL.txt");

fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    // The toolkit fonts stay behind Inter for symbols and scripts it lacks.
    let fallback = fonts.families[&FontFamily::Proportional].clone();
    for (weight, name, wght, opsz) in [
        (Weight::Regular, "inter", 430., 14.),
        (Weight::Medium, "inter-medium", 540., 14.),
        (Weight::Semibold, "inter-semibold", 640., 14.),
        (Weight::Display, "inter-display", 640., 32.),
    ] {
        let data = FontData::from_static(INTER).tweak(FontTweak {
            coords: VariationCoords::new([(b"wght", wght), (b"opsz", opsz)]),
            ..Default::default()
        });
        fonts.font_data.insert(name.into(), Arc::new(data));
        let mut chain = vec![name.to_owned()];
        chain.extend(fallback.iter().cloned());
        fonts.families.insert(font(weight, 1.).family, chain);
    }
    fonts
}

fn visuals(dark: bool) -> egui::Visuals {
    let c = if dark { &DARK } else { &LIGHT };
    let mut v = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    v.override_text_color = None;
    v.hyperlink_color = c.accent;
    v.warn_fg_color = c.warn;
    v.error_fg_color = c.bad;
    v.panel_fill = c.sheet;
    v.faint_bg_color = c.sunken;
    v.extreme_bg_color = c.sheet;
    v.text_edit_bg_color = Some(c.raised);
    v.window_fill = c.raised;
    v.window_stroke = Stroke::new(1.0_f32, c.line_strong);
    v.window_corner_radius = RADIUS_LARGE.into();
    v.menu_corner_radius = 9.into();
    v.window_shadow = egui::Shadow {
        offset: [0, 14],
        blur: 40,
        spread: 0,
        color: c.shadow,
    };
    v.popup_shadow = egui::Shadow {
        offset: [0, 6],
        blur: 18,
        spread: 0,
        color: c.shadow,
    };
    v.selection.bg_fill = c.accent_soft;
    // Also the outline of a focused text field.
    v.selection.stroke = Stroke::new(2.0_f32, c.accent);
    v.indent_has_left_vline = false;
    v.collapsing_header_frame = false;
    // Disabled controls also turn gray, so they can stay readable.
    v.disabled_alpha = 0.72;

    let w = &mut v.widgets;
    for (state, fill, stroke) in [
        (&mut w.noninteractive, c.sheet, Stroke::new(1.0_f32, c.line)),
        (&mut w.inactive, c.raised, Stroke::new(1.0_f32, c.control)),
        (&mut w.hovered, c.hover, Stroke::new(1.0_f32, c.muted)),
        // Keyboard focus and a pressed control share this state in egui.
        // A two point accent outline keeps the focused control easy to find.
        (&mut w.active, c.hover, Stroke::new(2.0_f32, c.accent)),
        (&mut w.open, c.hover, Stroke::new(1.0_f32, c.muted)),
    ] {
        state.bg_fill = fill;
        state.weak_bg_fill = fill;
        state.bg_stroke = stroke;
        state.fg_stroke = Stroke::new(1.0_f32, c.ink);
        state.corner_radius = RADIUS.into();
        state.expansion = 0.;
    }
    v
}

pub fn install(ctx: &egui::Context) {
    crate::help::install(ctx);
    crate::clicks::install(ctx);
    ctx.set_fonts(fonts());
    // Follow the system. Desktops that do not report a theme get the light one.
    ctx.options_mut(|options| {
        options.fallback_theme = egui::Theme::Light;
        // The application zooms by itself, see `window`, and returns to the
        // size that suits the display instead of the smallest text it has.
        options.zoom_with_keyboard = false;
    });
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        ctx.set_visuals_of(theme, visuals(theme == egui::Theme::Dark));
        ctx.style_mut_of(theme, |s| {
            s.spacing.item_spacing = vec2(space::S, space::S);
            s.spacing.button_padding = vec2(space::M, 6.);
            s.spacing.interact_size = vec2(36., CONTROL);
            s.spacing.indent = 20.;
            s.spacing.icon_width = 16.;
            s.spacing.icon_width_inner = 9.;
            s.spacing.icon_spacing = 8.;
            s.spacing.combo_width = 140.;
            s.spacing.menu_margin = egui::Margin::same(6);
            s.spacing.window_margin = egui::Margin::same(20);
            s.spacing.tooltip_width = 340.;
            s.spacing.scroll.bar_width = 9.;
            s.spacing.scroll.floating_width = 5.;
            s.spacing.scroll.dormant_handle_opacity = 0.18;
            s.spacing.scroll.active_handle_opacity = 0.3;
            s.spacing.scroll.interact_handle_opacity = 0.6;
            // Interface labels behave like a native application. Only evidence
            // text opts in to selection, see `widgets::selectable`.
            s.interaction.selectable_labels = false;
            s.interaction.tooltip_delay = 0.4;
            s.animation_time = ANIMATION;
            for (style, font) in [
                (egui::TextStyle::Heading, semibold(size::TITLE)),
                (egui::TextStyle::Body, regular(size::BODY)),
                (egui::TextStyle::Button, medium(size::BODY)),
                (egui::TextStyle::Small, regular(size::SMALL)),
                (egui::TextStyle::Monospace, FontId::monospace(size::BODY)),
            ] {
                s.text_styles.insert(style, font);
            }
        });
    }
}

/// Body text in a given weight.
pub fn words(text: impl Into<String>, weight: Weight, size: f32, color: Color32) -> RichText {
    RichText::new(text).font(font(weight, size)).color(color)
}

pub fn title(ui: &mut Ui, text: impl Into<String>) {
    let ink = colors(ui).ink;
    ui.label(words(text, Weight::Semibold, size::TITLE, ink));
}

pub fn headline(ui: &mut Ui, text: impl Into<String>) {
    let ink = colors(ui).ink;
    ui.label(words(text, Weight::Display, size::HEADLINE, ink));
}

pub fn heading(ui: &mut Ui, text: impl Into<String>) {
    let ink = colors(ui).ink;
    let text = text.into();
    let spot = find::spot(ui, &text);
    let label = ui.label(words(text, Weight::Semibold, size::HEADING, ink));
    find::reach(ui, spot, label.rect);
}

/// Supporting text. Wraps, and never competes with the content it explains.
pub fn hint(ui: &mut Ui, text: impl Into<String>) {
    let muted = colors(ui).muted;
    ui.label(words(text, Weight::Regular, size::BODY, muted));
}

/// Coverage, times and units beside a value.
pub fn small(ui: &mut Ui, text: impl Into<String>) -> egui::Response {
    let muted = colors(ui).muted;
    ui.label(words(text, Weight::Regular, size::SMALL, muted))
}

/// The name of a form control or of a block of evidence.
pub fn caption(ui: &mut Ui, text: impl Into<String>) {
    let secondary = colors(ui).secondary;
    ui.label(words(text, Weight::Medium, size::SMALL, secondary));
}

pub fn mono(text: impl Into<String>, color: Color32) -> RichText {
    RichText::new(text).monospace().color(color)
}

/// Text whose digits all take the same room, so numbers line up in columns.
/// The typeface has proportional digits and the toolkit cannot switch them.
pub fn figures(ui: &Ui, text: &str, font: &FontId, color: Color32) -> Arc<egui::Galley> {
    ui.fonts_mut(|fonts| {
        let slot = ('0'..='9')
            .map(|digit| fonts.glyph_width(font, digit))
            .fold(0., f32::max);
        let mut job = egui::text::LayoutJob::default();
        let mut carry = 0.;
        let mut buffer = [0; 4];
        for c in text.chars() {
            let side = if c.is_ascii_digit() {
                (slot - fonts.glyph_width(font, c)) / 2.
            } else {
                0.
            };
            job.append(
                c.encode_utf8(&mut buffer),
                carry + side,
                egui::TextFormat::simple(font.clone(), color),
            );
            carry = side;
        }
        job.wrap.max_width = f32::INFINITY;
        fonts.layout_job(job)
    })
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

/// A whole number with its thousands apart, for amounts that are read once.
pub fn grouped(n: impl Into<u128>) -> String {
    let digits = n.into().to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// How much of a score was measured, in sentence case: "Partial, 5/6 graded".
pub fn graded_of(coverage: modelshot_core::analysis::Coverage) -> String {
    if coverage.total == 0 {
        return "N/A".into();
    }
    let start = if coverage.partial() { "Partial, " } else { "" };
    format!(
        "{start}{}/{} graded{}",
        coverage.graded,
        coverage.total,
        format_only(coverage.format_only)
    )
}

/// The answers that lost points for their format alone, to follow a count.
pub fn format_only(misses: usize) -> String {
    match misses {
        0 => String::new(),
        1 => ", 1 format-only miss".into(),
        n => format!(", {n} format-only misses"),
    }
}

/// A message of the engine about a setting, as a sentence of its own.
pub fn sentence(message: &str) -> String {
    let mut letters = message.trim().chars();
    let first = letters.next().map(char::to_uppercase);
    let mut text: String = first.into_iter().flatten().chain(letters).collect();
    if !text.ends_with(['.', '!', '?']) {
        text.push('.');
    }
    text
}

/// A count with its noun: "1 answer", "4 answers".
pub fn counted(n: usize, noun: &str) -> String {
    format!("{n} {noun}{}", if n == 1 { "" } else { "s" })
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

/// The same time without its year, for a column too narrow for all of it.
pub fn when_short(ms: u64) -> String {
    let full = when(ms);
    match full.split_once(", ") {
        Some((date, time)) => {
            let day = date.rsplit_once(' ').map_or(date, |(day, _)| day);
            format!("{day}, {time}")
        }
        None => full,
    }
}

/// Two times on one line. A shared date is written once.
pub fn between(first: u64, second: u64) -> String {
    let (first, second) = (when(first), when(second));
    let start = first.trim_end_matches(" UTC");
    match (first.split_once(", "), second.split_once(", ")) {
        (Some((day, _)), Some((other, time))) if day == other => format!("{start}  →  {time}"),
        _ => format!("{start}  →  {second}"),
    }
}

/// How long ago something happened, which reads the same in every time zone.
/// Older dates and clocks that disagree fall back to the date itself.
pub fn ago(ms: u64, now: u64) -> String {
    let Some(minutes) = now.checked_sub(ms).map(|age| age / 60_000) else {
        return when(ms);
    };
    match minutes {
        0 => "Just now".into(),
        1..=59 => format!("{minutes} min ago"),
        60..=1439 => format!("{} h ago", minutes / 60),
        1440..=2879 => "1 day ago".into(),
        2880..=43_199 => format!("{} days ago", minutes / 1440),
        _ => when(ms).split(',').next().unwrap_or_default().to_owned(),
    }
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

pub fn track_name(track: modelshot_core::bench::Track) -> &'static str {
    match track {
        modelshot_core::bench::Track::Replay => "Replay",
        modelshot_core::bench::Track::Fresh => "Fresh",
    }
}

/// A category or skill key as words: "multistep_arithmetic" reads as
/// "Multistep arithmetic". The recorded key stays in tooltips and exports.
pub fn readable(key: &str) -> String {
    let words: Vec<String> = key
        .split(['_', '-', ' '])
        .enumerate()
        .map(|(i, word)| {
            let mut letters = word.chars();
            match word {
                "api" | "css" | "csv" | "html" | "json" | "sql" | "xml" => word.to_uppercase(),
                _ if i > 0 => word.to_owned(),
                _ => letters
                    .next()
                    .map(|first| first.to_uppercase().chain(letters).collect())
                    .unwrap_or_default(),
            }
        })
        .collect();
    words.join(" ")
}

/// How far a column of this width moves in to stand in the middle of the room.
pub fn inset(room: f32, width: f32) -> f32 {
    ((room - width) / 2.).round().max(0.)
}
