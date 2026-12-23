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
use modelshot_engine::names;
use modelshot_lang::{Language, current, decimal, name, percent, plural, same, t, whole};
use std::{
    borrow::Cow,
    sync::{Arc, LazyLock},
};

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

    /// The questions of a benchmark as tiles: easy, medium and hard, and the
    /// line around them. The website draws them the same.
    pub levels: [Color32; 3],
    pub level_line: Color32,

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
    levels: [hex(0xF7FCF9), hex(0xA5DAC5), hex(0x0D7663)],
    level_line: hex(0x4F9A82),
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
    levels: [hex(0x102B25), hex(0x2B6656), hex(0x7FE0C6)],
    level_line: hex(0x69BFA5),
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

/// Inter, one variable file with a weight and an optical size axis. A shared
/// picture uses the same one, so it comes from there. The license is shown
/// under Tools, About.
pub use modelshot_engine::card::{INTER, INTER_LICENSE};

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
    crate::keyboard::install(ctx);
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
    score.map_or_else(|| "—".into(), |x| percent(x, 1))
}

/// A signed change in percentage points with a typographic minus.
pub fn points(change: f64) -> String {
    let value = change * 100.;
    let amount = decimal(value.abs(), 1);
    let sign = match value {
        v if v.abs() < 0.05 => "",
        v if v < 0. => "−",
        _ => "+",
    };
    t!("{points} pp", points = format!("{sign}{amount}"))
}

/// How much of a score was measured, in sentence case: "Partial, 5/6 graded".
pub fn graded_of(coverage: modelshot_core::analysis::Coverage) -> String {
    let (graded, total) = (coverage.graded, coverage.total);
    let misses = coverage.format_only;
    match (coverage.partial(), misses) {
        _ if total == 0 => t!("N/A").into(),
        (false, 0) => t!("{graded}/{total} graded", graded, total),
        (true, 0) => t!("Partial, {graded}/{total} graded", graded, total),
        (false, _) => plural!(
            misses,
            "{graded}/{total} graded, 1 format-only miss",
            "{graded}/{total} graded, {n} format-only misses",
            graded,
            total
        ),
        (true, _) => plural!(
            misses,
            "Partial, {graded}/{total} graded, 1 format-only miss",
            "Partial, {graded}/{total} graded, {n} format-only misses",
            graded,
            total
        ),
    }
}

/// The answers that lost points for their format alone, to follow a count.
pub fn format_only(misses: usize) -> String {
    match misses {
        0 => String::new(),
        n => {
            let misses = plural!(n, "1 format-only miss", "{n} format-only misses");
            format!(", {misses}")
        }
    }
}

/// The parts of a UTC time as people write it.
struct Moment {
    day: String,
    month: &'static str,
    year: i64,
    time: String,
}

impl Moment {
    fn at(ms: u64) -> Self {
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
        // Counted from March, so that a leap day is the last of its year.
        let shifted_month = (5 * day_of_year + 2) / 153;
        let month = (shifted_month + 2) % 12 + 1;
        let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
        Self {
            day: day_name(day),
            month: month_name(month),
            year: year_of_era + era * 400 + i64::from(month < 3),
            time: format!("{hour:02}:{minute:02}"),
        }
    }

    fn date(&self) -> String {
        let Self {
            day, month, year, ..
        } = self;
        t!("{day} {month} {year}", day, month, year)
    }
}

/// The day of a month. French counts the first one and numbers the others.
fn day_name(day: i64) -> String {
    match (current(), day) {
        (Language::French, 1) => "1er".into(),
        _ => day.to_string(),
    }
}

/// The month with this number, from 1 to 12.
fn month_name(month: i64) -> &'static str {
    match month {
        1 => t!("Jan" as month),
        2 => t!("Feb" as month),
        3 => t!("Mar" as month),
        4 => t!("Apr" as month),
        5 => t!("May" as month),
        6 => t!("Jun" as month),
        7 => t!("Jul" as month),
        8 => t!("Aug" as month),
        9 => t!("Sep" as month),
        10 => t!("Oct" as month),
        11 => t!("Nov" as month),
        _ => t!("Dec" as month),
    }
}

/// The day of a date that comes as text, such as `2026-12-22` or
/// `2026-12-22T18:00:00Z`. Any other text stays as it is.
pub fn day(date: &str) -> String {
    dated(date).map_or_else(|| date.to_owned(), |moment| moment.date())
}

/// The same without its year, for the ends of a chart.
pub fn day_short(date: &str) -> String {
    dated(date).map_or_else(
        || date.to_owned(),
        |Moment { day, month, .. }| t!("{day} {month}", day, month),
    )
}

fn dated(date: &str) -> Option<Moment> {
    let (day, _) = date.split_once('T').unwrap_or((date, ""));
    let mut parts = day.split('-').map(str::parse::<i64>);
    let (year, month, day) = (
        parts.next()?.ok()?,
        parts.next()?.ok()?,
        parts.next()?.ok()?,
    );
    let real = parts.next().is_none()
        && (1000..=9999).contains(&year)
        && (1..=12).contains(&month)
        && (1..=31).contains(&day);
    real.then(|| Moment {
        day: day_name(day),
        month: month_name(month),
        year,
        time: String::new(),
    })
}

/// A UTC time with its seconds, for the record of a snapshot.
pub fn exactly(ms: u64) -> String {
    let moment = Moment::at(ms);
    t!(
        "{date}, {time} UTC",
        date = moment.date(),
        time = format!("{}:{:02}", moment.time, ms / 1000 % 60)
    )
}

/// A compact UTC time for lists and headings. Hover text carries the exact
/// recorded value from the engine.
pub fn when(ms: u64) -> String {
    let moment = Moment::at(ms);
    t!(
        "{date}, {time} UTC",
        date = moment.date(),
        time = moment.time
    )
}

/// The same time without its year, for a column too narrow for all of it.
pub fn when_short(ms: u64) -> String {
    let Moment {
        day, month, time, ..
    } = Moment::at(ms);
    t!("{day} {month}, {time} UTC", day, month, time)
}

/// One of these times with its seconds, for two runs of the same minute.
pub fn to_the_second(minute: &str, ms: u64) -> String {
    let (utc, second) = (same!(" UTC"), ms / 1000 % 60);
    format!("{}:{second:02}{utc}", minute.trim_end_matches(utc))
}

/// Two times on one line. A shared date is written once.
pub fn between(first: u64, second: u64) -> String {
    let (first, second) = (Moment::at(first), Moment::at(second));
    let (start_date, end_date) = (first.date(), second.date());
    let (start_time, end_time) = (first.time, second.time);
    if start_date == end_date {
        t!(
            "{date}, {start_time}  →  {end_time} UTC",
            date = start_date,
            start_time,
            end_time
        )
    } else {
        t!(
            "{start_date}, {start_time}  →  {end_date}, {end_time} UTC",
            start_date,
            start_time,
            end_date,
            end_time
        )
    }
}

/// A number that may have a decimal sign, as it was typed. What could also be
/// whole thousands stays as it is and is refused: `1,500` in English, and
/// `1.500` in the languages that set thousands apart with a period.
pub fn typed(text: &str) -> Cow<'_, str> {
    let text = text.trim();
    if current() == Language::English {
        return modelshot_engine::numbers::decimal(text);
    }
    let thousands = whole(10_000_u32).contains('.');
    match text.split_once('.') {
        Some((before, after)) if thousands && before != "0" && after.len() == 3 => {
            text.replace('.', ",").into()
        }
        Some(_) => text.into(),
        None => text.replacen(',', ".", 1).into(),
    }
}

/// How long ago something happened, which reads the same in every time zone.
/// Older dates and clocks that disagree fall back to the date itself.
pub fn ago(ms: u64, now: u64) -> String {
    let Some(minutes) = now.checked_sub(ms).map(|age| age / 60_000) else {
        return when(ms);
    };
    match minutes {
        0 => t!("Just now").into(),
        1..=59 => t!("{minutes} min ago", minutes),
        60..=1439 => t!("{hours} h ago", hours = minutes / 60),
        1440..=43_199 => plural!(minutes / 1440, "1 day ago", "{n} days ago"),
        _ => Moment::at(ms).date(),
    }
}

/// The provider name people recognize, for a stored provider key.
pub fn provider_name(key: &str) -> &str {
    match key {
        "mock" => t!("Simulation"),
        "manual" => t!("Manual import"),
        "ollama" => same!("Ollama"),
        "compatible" => t!("Local OpenAI-compatible"),
        "openai" => same!("OpenAI"),
        "openrouter" => same!("OpenRouter"),
        "anthropic" => same!("Anthropic"),
        "gemini" => same!("Google Gemini"),
        other => other,
    }
}

pub fn track_name(track: modelshot_core::bench::Track) -> &'static str {
    match track {
        modelshot_core::bench::Track::Replay => t!("Replay"),
        modelshot_core::bench::Track::Fresh => t!("Fresh"),
    }
}

/// A category or skill key as words. Those of the built-in benchmarks are
/// translated. The recorded key stays in tooltips and exports.
pub fn readable(key: &str) -> String {
    name(&names::readable(key)).into_owned()
}

/// A credit of a benchmark. People write them, and the program writes a few
/// of its own into the file.
pub fn credit(text: &str) -> Cow<'_, str> {
    const EDITED: &str = same!("Manual selection or edit from SHA-256 ");
    match text.strip_prefix(EDITED) {
        Some(hash) => t!("Manual selection or edit from SHA-256 {hash}", hash).into(),
        // The word is also the name of the book.
        None if text == same!("Manual") => t!("Manual" as selection).into(),
        None if text == same!("Local author") => t!("Local author").into(),
        None if text == same!("Unknown") => t!("Unknown" as author).into(),
        None => name(text),
    }
}

/// An answer or an explanation of a benchmark. The file has a sentence of the
/// program where its author left one out.
pub fn authored(text: &str) -> Cow<'_, str> {
    use modelshot_engine::draft::{NO_ANSWER, NO_REASON};
    match text {
        NO_ANSWER | NO_REASON => name(text),
        _ => text.into(),
    }
}

/// How far a column of this width moves in to stand in the middle of the room.
pub fn inset(room: f32, width: f32) -> f32 {
    ((room - width) / 2.).round().max(0.)
}
