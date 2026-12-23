//! The brand mark and every chart: meters, the certainty scale, effects with
//! their intervals, the score history and what the marketplace counts.
//!
//! Charts follow the same rules. A value is always written beside its shape,
//! status colors come with a sign or a word, and text wears text colors.
use crate::editor::model_name;
use crate::icons::{self, Icon};
use crate::style::*;
use crate::widgets::*;
use eframe::egui::{
    self, Align2, Color32, Painter, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui,
    emath::GuiRounding, pos2, vec2,
};
use modelshot_core::analysis::Interval;
use modelshot_core::listing::RECENT;
use modelshot_engine::{catalog::Recent, storage::Entry};
use modelshot_lang::{decimal, percent, plural, t, whole};

const MINT: Color32 = Color32::from_rgb(191, 234, 216);
const DEEP: Color32 = Color32::from_rgb(19, 46, 45);

/// The application mark, matching the packaged icon.
pub fn logo(ui: &mut Ui, side: f32) {
    let (r, _) = ui.allocate_exact_size(vec2(side, side), Sense::hover());
    let unit = side / 26.;
    let p = ui.painter();
    p.rect_filled(r, (7. * unit) as u8, MINT);
    let path = [(6.5, 18.5), (6.5, 8.), (13., 15.), (19.5, 8.), (19.5, 18.5)]
        .into_iter()
        .map(|(x, y)| r.min + vec2(x * unit, y * unit))
        .collect();
    p.add(Shape::line(path, Stroke::new(2.6 * unit, DEEP)));
}

/// Two sheets of answers, the second with two of them changed. It shows what
/// a comparison looks like without inventing any score.
pub fn illustration(ui: &mut Ui, width: f32) {
    const COLUMNS: usize = 5;
    const ANSWERS: usize = 3 * COLUMNS;
    const CHANGED: [usize; 2] = [7, 13];
    let c = colors(ui);
    let unit = width / 420.;
    let (r, _) = ui.allocate_exact_size(vec2(width, 228. * unit), Sense::hover());
    let p = ui.painter().clone();
    let sheet = vec2(212., 160.) * unit;
    let panel = |min: egui::Pos2, title: &str| {
        let rect = Rect::from_min_size(min, sheet);
        p.add(
            egui::Shadow {
                offset: [0, 8],
                blur: 26,
                spread: 0,
                color: c.shadow.gamma_multiply(0.6),
            }
            .as_shape(rect, 13),
        );
        p.rect(
            rect,
            13,
            c.raised,
            Stroke::new(1.0_f32, c.line_strong),
            StrokeKind::Inside,
        );
        p.text(
            rect.min + vec2(17., 15.) * unit,
            Align2::LEFT_TOP,
            title,
            medium(size::SMALL),
            c.secondary,
        );
        rect
    };
    let slot = |rect: Rect, i: usize| {
        let at = vec2((i % COLUMNS) as f32, (i / COLUMNS) as f32) * 37. * unit;
        Rect::from_min_size(rect.min + vec2(17., 38.) * unit + at, vec2(30., 30.) * unit)
    };
    let before = panel(r.min + vec2(4., 6.) * unit, t!("Before"));
    for i in 0..ANSWERS {
        Sign::Full.paint(&p, slot(before, i), c);
    }
    let after = panel(r.min + vec2(194., 58.) * unit, t!("After"));
    for i in 0..ANSWERS {
        let sign = if CHANGED.contains(&i) {
            Sign::Lower
        } else {
            Sign::Full
        };
        sign.paint(&p, slot(after, i), c);
    }
}

/// A score from 0 to 100%. With a baseline it marks the earlier value and
/// tints the part that was lost or gained since then. `known` is the share of
/// the questions the score rests on. The rest stays open, neither right nor
/// wrong, so an incomplete run never fills the bar.
pub fn meter(ui: &mut Ui, width: f32, value: Option<f64>, before: Option<f64>, known: f64) {
    let c = colors(ui);
    let (rect, _) = ui.allocate_exact_size(vec2(width, 14.), Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let p = ui.painter();
    let whole = Rect::from_center_size(rect.center(), vec2(rect.width(), 6.));
    let track = whole.with_max_x(whole.left() + whole.width() * known.clamp(0., 1.) as f32);
    let x = |v: f64| track.left() + track.width() * v.clamp(0., 1.) as f32;
    let part = |from: f64, to: f64, color: Color32| {
        let bar = Rect::from_x_y_ranges(x(from)..=x(to), track.y_range());
        if bar.width() > 0.5 {
            p.rect_filled(bar, 3, color);
        }
    };
    if track.width() > 0.5 {
        p.rect_filled(track, 3, c.pressed);
    }
    open_end(p, whole.with_min_x(track.right()), c);
    let Some(value) = value else {
        return;
    };
    match before {
        Some(old) if old > value => {
            part(0., old, c.bad_mark.gamma_multiply(0.34));
            part(0., value, c.accent);
        }
        Some(old) if old < value => {
            part(0., value, c.good_mark);
            part(0., old, c.accent);
        }
        _ => part(0., value, c.accent),
    }
    if let Some(old) = before {
        let mark = Rect::from_center_size(pos2(x(old), rect.center().y), vec2(2., 14.));
        let mark = mark.translate(vec2(
            (track.left() + 1. - mark.left()).max(0.) - (mark.right() - track.right()).max(0.),
            0.,
        ));
        p.rect_filled(mark.expand(1.), 1, c.raised);
        p.rect_filled(mark, 1, c.secondary);
    }
}

/// The questions without a grade: a dashed line, like their sign on the map.
fn open_end(p: &Painter, rest: Rect, c: &Palette) {
    if rest.width() > 6. {
        let y = rest.center().y;
        p.extend(Shape::dashed_line(
            &[pos2(rest.left() + 3., y), pos2(rest.right(), y)],
            Stroke::new(2.0_f32, c.warn_mark),
            4.,
            3.,
        ));
    }
}

/// How often equal odds would give a split at least this uneven, from 0 to 100%,
/// against the 5% threshold. It is not the chance that nothing changed.
pub fn chance_scale(ui: &mut Ui, p_value: f64) {
    let c = colors(ui);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.), Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let p = ui.painter();
    let track = Rect::from_min_size(rect.min + vec2(0., 5.), vec2(rect.width(), 6.));
    let x = |v: f64| track.left() + 5. + (track.width() - 10.) * v.clamp(0., 1.) as f32;
    p.rect_filled(track, 3, c.pressed);
    let threshold = x(0.05);
    let zone = Rect::from_x_y_ranges(track.left()..=threshold, track.y_range());
    p.rect_filled(zone, 3, c.accent);
    p.extend(Shape::dashed_line(
        &[
            pos2(threshold, track.top() - 4.),
            pos2(threshold, track.bottom() + 6.),
        ],
        Stroke::new(1.5_f32, c.secondary),
        2.5,
        2.,
    ));
    let at = pos2(x(p_value), track.center().y);
    p.circle_filled(at, 7., c.raised);
    p.circle_filled(at, 5., c.ink);
    let label = track.bottom() + 8.;
    p.text(
        pos2(threshold + 5., label),
        Align2::LEFT_TOP,
        t!("5% threshold"),
        regular(size::TINY),
        c.muted,
    );
    p.text(
        pos2(rect.right(), label),
        Align2::RIGHT_TOP,
        percent(1., 0),
        regular(size::TINY),
        c.muted,
    );
}

/// The horizontal scale shared by the rows of the effects table.
#[derive(Clone, Copy)]
pub struct Axis {
    /// The largest change shown, as a fraction. Symmetric around zero.
    pub reach: f64,
}

impl Axis {
    pub fn covering(values: impl Iterator<Item = f64>) -> Self {
        let largest = values.map(f64::abs).fold(0., f64::max);
        let reach = [0.1, 0.25, 0.5, 1.]
            .into_iter()
            .find(|step| largest <= *step)
            .unwrap_or(1.);
        Self { reach }
    }

    fn x(self, rect: Rect, value: f64) -> f32 {
        let share = (value / self.reach).clamp(-1., 1.) as f32;
        rect.center().x + share * (rect.width() / 2. - 8.)
    }

    /// Tick labels, painted once above the rows.
    pub fn header(self, painter: &Painter, rect: Rect, c: &Palette) {
        for (value, align) in [
            (-self.reach, Align2::LEFT_CENTER),
            (0., Align2::CENTER_CENTER),
            (self.reach, Align2::RIGHT_CENTER),
        ] {
            // A narrow column has room for its two ends. The line in the
            // middle of every row still marks zero.
            if value == 0. && rect.width() < 116. {
                continue;
            }
            let text = if value == 0. {
                "0".to_owned()
            } else {
                let sign = if value < 0. { "−" } else { "+" };
                let amount = decimal(value.abs() * 100., 0);
                t!("{points} pp" as axis, points = format!("{sign}{amount}"))
            };
            let x = match align {
                Align2::LEFT_CENTER => rect.left(),
                Align2::RIGHT_CENTER => rect.right(),
                _ => self.x(rect, 0.),
            };
            painter.text(
                pos2(x, rect.center().y),
                align,
                text,
                regular(size::TINY),
                c.muted,
            );
        }
    }

    /// One change as a point, with its 95% interval as a bar when known.
    pub fn effect(
        self,
        painter: &Painter,
        rect: Rect,
        effect: Option<f64>,
        interval: Option<Interval>,
        c: &Palette,
    ) {
        for value in [-self.reach, 0., self.reach] {
            let stroke = Stroke::new(1.0_f32, if value == 0. { c.line_strong } else { c.line });
            painter.vline(self.x(rect, value), rect.y_range(), stroke);
        }
        let Some(effect) = effect else {
            return;
        };
        let y = rect.center().y;
        if let Some(interval) = interval {
            let (low, high) = (self.x(rect, interval.low), self.x(rect, interval.high));
            painter.hline(low..=high, y, Stroke::new(2.0_f32, c.secondary));
            for x in [low, high] {
                painter.vline(x, y - 4.0..=y + 4., Stroke::new(1.5_f32, c.secondary));
            }
        }
        let center = pos2(self.x(rect, effect), y);
        let color = if effect < -1e-12 {
            c.bad_mark
        } else if effect > 1e-12 {
            c.good_mark
        } else {
            c.secondary
        };
        painter.circle_filled(center, 6.5, c.raised);
        if interval.is_some() {
            painter.circle_filled(center, 4.5, color);
        } else {
            // Hollow without an interval, so the point claims no precision.
            painter.circle_stroke(center, 4., Stroke::new(2.0_f32, color));
        }
    }
}

/// Scores of comparable runs over time. Replay is a solid line with filled
/// points. Fresh is dashed with hollow points, so the two tracks differ by
/// shape as well as by tone. Returns the run whose point was clicked. Only a
/// pointer reaches the chart: the list below it opens the same runs with Tab.
pub fn trend(ui: &mut Ui, values: &[&Entry], open: Option<&str>) -> Option<usize> {
    if values.len() < 2 {
        return None;
    }
    let c = colors(ui);
    let (r, response) = ui.allocate_exact_size(vec2(ui.available_width(), 148.), Sense::CLICK);
    let p = ui.painter();
    let score = |entry: &Entry, replay: bool| if replay { entry.replay } else { entry.fresh };
    let last = values.len() - 1;
    // Both lines are named at their latest value. A name whose run has no
    // score is dropped.
    let names: Vec<_> = [
        (true, t!("Replay" as short), c.ink),
        (false, t!("Fresh" as short), c.secondary),
    ]
    .into_iter()
    .filter_map(|(replay, name, ink)| {
        let value = score(values[last], replay)?;
        let text = format!("{name} {}", pct(Some(value)));
        Some((value, p.layout_no_wrap(text, medium(size::TINY), ink)))
    })
    .collect();
    let widest = names.iter().map(|(_, name)| name.size().x + 13.);
    let highest = p.layout_no_wrap(percent(1., 0), regular(size::TINY), c.muted);
    let left = r.left() + (highest.size().x + 11.).max(40.);
    let right = r.right() - widest.fold(92., f32::max);
    let x = |i: usize| left + (right - left) * i as f32 / last as f32;
    let y = |score: f64| r.bottom() - 25. - score as f32 * (r.height() - 38.);
    for tick in [0., 0.5, 1.] {
        let level = y(tick);
        p.hline(left - 6.0..=right + 6., level, Stroke::new(1.0_f32, c.line));
        p.text(
            pos2(left - 13., level),
            Align2::RIGHT_CENTER,
            percent(tick, 0),
            regular(size::TINY),
            c.muted,
        );
    }
    for (index, align) in [(0, Align2::LEFT_BOTTOM), (last, Align2::RIGHT_BOTTOM)] {
        p.text(
            pos2(x(index), r.bottom()),
            align,
            when(values[index].time_ms),
            regular(size::TINY),
            c.muted,
        );
    }
    let pointed = response.hover_pos().map(|pointer| {
        let step = (right - left) / last as f32;
        (((pointer.x - left) / step).round().max(0.) as usize).min(last)
    });
    if let Some(index) = pointed {
        p.vline(x(index), y(1.)..=y(0.), Stroke::new(1.0_f32, c.line_strong));
    }
    for replay in [false, true] {
        let color = if replay { c.accent } else { c.secondary };
        let mut previous = None;
        for (i, entry) in values.iter().enumerate() {
            let Some(value) = score(entry, replay) else {
                // A run without a score breaks the line instead of hiding.
                previous = None;
                continue;
            };
            let point = pos2(x(i), y(value));
            if let Some(from) = previous {
                if replay {
                    p.line_segment([from, point], Stroke::new(2.0_f32, color));
                } else {
                    p.extend(Shape::dashed_line(
                        &[from, point],
                        Stroke::new(1.5_f32, color),
                        5.,
                        4.,
                    ));
                }
            }
            previous = Some(point);
        }
    }
    for (i, entry) in values.iter().enumerate() {
        let at = |replay| score(entry, replay).map(|value| pos2(x(i), y(value)));
        let (dot, ring) = (at(true), at(false));
        let grown = if pointed == Some(i) { 1.5 } else { 0. };
        for point in [dot, ring].into_iter().flatten() {
            if open == Some(entry.id.as_str()) {
                p.circle_filled(point, 8., c.accent_soft);
            }
            p.circle_filled(point, 6. + grown, c.raised);
        }
        if let Some(point) = ring {
            // Nearly equal scores share a place. The ring then goes around the
            // dot, so that neither track looks as if it had no score.
            let near = dot.is_some_and(|dot| (dot.y - point.y).abs() < 8.);
            let radius = if near { 7.5 } else { 3.5 };
            p.circle_stroke(point, radius + grown, Stroke::new(1.5_f32, c.secondary));
        }
        if let Some(point) = dot {
            p.circle_filled(point, 4. + grown, c.accent);
        }
    }
    // Keep the names apart when the values are close.
    let mut labels: Vec<_> = names
        .into_iter()
        .map(|(value, name)| (y(value), name))
        .collect();
    if let [first, second] = labels.as_mut_slice()
        && (first.0 - second.0).abs() < 15.
    {
        let middle = (first.0 + second.0) / 2.;
        let above = if first.0 <= second.0 { -7.5 } else { 7.5 };
        (first.0, second.0) = (middle + above, middle - above);
    }
    for (level, name) in labels {
        let at = pos2(right + 13., level - name.size().y / 2.);
        p.galley(at, name, c.ink);
    }
    let entry = pointed.map(|index| values[index]);
    let response = match entry {
        Some(entry) => tooltip(response, entry),
        None => response,
    };
    response.clicked().then_some(pointed).flatten()
}

fn tooltip(response: Response, entry: &Entry) -> Response {
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_ui_at_pointer(|ui| {
            let c = colors(ui);
            ui.spacing_mut().item_spacing.y = space::XS;
            ui.label(words(
                model_name(entry),
                Weight::Semibold,
                size::BODY,
                c.ink,
            ));
            for (name, score, coverage) in [
                (t!("Replay"), entry.replay, entry.replay_coverage),
                (t!("Fresh"), entry.fresh, entry.fresh_coverage),
            ] {
                if coverage.total > 0 {
                    small(
                        ui,
                        format!("{name} {}  ·  {}", pct(score), graded_of(coverage)),
                    );
                }
            }
            small(
                ui,
                format!("{}  ·  {}", when(entry.time_ms), t!("Click to open")),
            );
        })
}

/// How the downloads of 30 days are drawn: one bar for each day. The bars have
/// no color, because green says that something is good.
#[derive(Clone, Copy)]
pub struct Daily {
    /// The width of a bar and the space behind it.
    pub bar: f32,
    pub gap: f32,
    pub height: f32,
    /// How many downloads a bar of full height stands for.
    pub scale: u64,
}

impl Daily {
    pub fn width(self) -> f32 {
        RECENT as f32 * (self.bar + self.gap) - self.gap
    }

    /// The bars and the line that they stand on. A day without a download has
    /// only the line, and a day before the benchmark was public only a dot.
    fn paint(self, painter: &Painter, area: Rect, recent: &Recent, c: &Palette) {
        const CUT: f32 = 2.;
        let pixels = painter.pixels_per_point();
        let area = area.round_to_pixels(pixels);
        let step = self.bar + self.gap;
        let x = |place: usize| area.left() + place as f32 * step;
        let bottom = area.bottom() - 1.;
        // Whole pixels, and not a filled rectangle: one that is so small can
        // fall between two of them, and then nothing is painted.
        let dot = egui::Vec2::splat(pixels.round().max(1.) / pixels);
        let mut dots = egui::Mesh::default();
        for place in 0..recent.before() {
            let at = pos2(x(place) + (self.bar / 2.).floor(), area.bottom() - dot.y);
            let at = at.round_to_pixels(pixels);
            dots.add_colored_rect(Rect::from_min_size(at, dot), c.control);
        }
        painter.add(dots);
        let ground = Rect::from_min_max(pos2(x(recent.before()), bottom), area.max);
        painter.rect_filled(ground, 0, c.line_strong);
        // The highest day that goes beyond the scale, to say how far.
        let mut beyond: Option<(usize, u64)> = None;
        for place in recent.before()..RECENT {
            let Some(count) = recent.on(place).filter(|n| *n > 0) else {
                continue;
            };
            let full = bottom - area.top();
            let share = count as f64 / self.scale.max(1) as f64;
            let height = (share as f32 * full).round().clamp(2., full);
            let bar = Rect::from_min_max(
                pos2(x(place), bottom - height),
                pos2(x(place) + self.bar, bottom),
            );
            if count <= self.scale {
                painter.rect_filled(bar, 0, c.control);
                continue;
            }
            // Cut near its end, so that it does not look like the scale itself.
            let end = bar.top() + 4.;
            painter.rect_filled(bar.with_max_y(end), 0, c.control);
            painter.rect_filled(bar.with_min_y(end + CUT), 0, c.control);
            if beyond.is_none_or(|(_, most)| count > most) {
                beyond = Some((place, count));
            }
        }
        if let Some((place, count)) = beyond {
            let text = t!("max. {count}", count = whole(count));
            let text = painter.layout_no_wrap(text, regular(size::TINY), c.muted);
            let wide = text.size().x;
            // Beside the bar, on the side where nothing is in the way.
            let taken = |mut places: std::ops::Range<usize>| {
                places.any(|p| recent.on(p).is_some_and(|n| n > self.scale / 2))
            };
            let near = (wide / step).ceil() as usize + 1;
            let left = x(place) - wide - 4.;
            let right = x(place + 1) + 2.;
            let at = if left >= area.left() && !taken(place.saturating_sub(near)..place) {
                pos2(left, area.top() - 3.)
            } else if right + wide <= area.right()
                && !taken(place + 1..(place + 1 + near).min(RECENT))
            {
                pos2(right, area.top() - 3.)
            } else {
                // Above the bar, where the row has some space.
                let middle = x(place) + (self.bar - wide) / 2.;
                let left = middle.clamp(area.left(), area.right() - wide);
                pos2(left.round(), area.top() - text.size().y)
            };
            painter.galley(at, text, c.muted);
        }
    }

    /// The day under the pointer, in words.
    fn told(self, response: Response, area: Rect, recent: &Recent) -> Response {
        let Some(pointer) = response.hover_pos() else {
            return response;
        };
        let place = ((pointer.x - area.left()) / (self.bar + self.gap)).max(0.) as usize;
        let place = place.min(RECENT - 1);
        let date = day(&recent.date(place));
        let text = match recent.on(place) {
            Some(count) => {
                let count = plural!(count, "1 download", "{n} downloads");
                format!("{date}  ·  {count}")
            }
            None => t!("{date}  ·  Before publication", date),
        };
        response.on_hover_text_at_pointer(text)
    }

    /// The bars alone, for a row of a list. The number stands beside them.
    pub fn show(self, ui: &mut Ui, recent: &Recent) {
        let size = vec2(self.width(), self.height);
        let (area, response) = ui.allocate_exact_size(size, Sense::hover());
        if ui.is_rect_visible(area) {
            self.paint(ui.painter(), area, recent, colors(ui));
        }
        self.told(response, area, recent);
    }
}

/// The downloads of the last 30 days with their scale and their dates. The
/// benchmark is public since the day `since`.
pub fn downloads(ui: &mut Ui, recent: &Recent, since: &str, height: f32) {
    const BELOW: f32 = 18.;
    let c = colors(ui);
    let scale = recent.scale();
    let tiny = regular(size::TINY);
    let painter = ui.painter().clone();
    let lay = |text: String| painter.layout_no_wrap(text, tiny.clone(), c.muted);
    let ends = [scale, scale / 2, 0].map(|n| lay(whole(n)));
    let beside = ends.iter().map(|end| end.size().x).fold(0., f32::max) + 8.;
    // Whole pixels, so that every bar and every gap has the same width.
    let pixels = ui.pixels_per_point();
    let whole_pixels = |points: f32| (points * pixels).floor() / pixels;
    let step = whole_pixels((ui.available_width() - beside) / RECENT as f32);
    let step = step.clamp(3., 14.);
    let gap = whole_pixels(step * 0.3).max(1.);
    let daily = Daily {
        bar: step - gap,
        gap,
        height,
        scale,
    };
    let wide = daily.width();
    let size = vec2(wide + beside, height + BELOW);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    let area = Rect::from_min_size(rect.min, vec2(wide, height));
    if !ui.is_rect_visible(rect) {
        return;
    }
    let p = ui.painter();
    for (i, end) in ends.into_iter().enumerate() {
        let y = area.top() + ((height - 1.) * i as f32 / 2.).round();
        if i < 2 {
            let line = Rect::from_min_size(pos2(area.left(), y), vec2(wide, 1.));
            p.rect_filled(line, 0, c.line);
        }
        // The first one would reach above the chart.
        let up = if i == 0 { 2. } else { end.size().y / 2. };
        p.galley(pos2(area.right() + 8., y - up), end, c.muted);
    }
    daily.paint(p, area, recent, c);
    let first = lay(day_short(&recent.date(0)));
    let last = lay(day_short(&recent.date(RECENT - 1)));
    let below = area.bottom() + 4.;
    let right = area.right() - last.size().x;
    p.galley(pos2(area.left(), below), first, c.muted);
    p.galley(pos2(right, below), last, c.muted);
    if recent.before() > 0 && recent.date(recent.before()) == since {
        let at = area.left() + recent.before() as f32 * step - gap;
        let date = day_short(since);
        let text = lay(t!("Published {date}", date));
        // The line needs its words, which stand where nothing is drawn yet.
        let left = at - text.size().x - 6.;
        if left >= area.left() {
            p.vline(at, area.y_range(), Stroke::new(1.0_f32, c.line_strong));
            let y = area.center().y + 6.;
            p.galley(pos2(left, y), text, c.muted);
        }
    }
    daily.told(response, area, recent);
}

/// One tile for each question of a benchmark, the easy ones first, in columns
/// from the left. More than `most` keep only their proportion.
pub fn questions(ui: &mut Ui, levels: [u32; 3], side: f32, most: usize) -> Response {
    const HIGH: usize = 5;
    let c = colors(ui);
    let step = side + if side > 8. { 3. } else { 2. };
    let all = levels.iter().map(|n| u64::from(*n)).sum::<u64>();
    let shown = all.min(most as u64);
    // How many tiles stand before the end of each level.
    let mut sum = 0;
    let ends = levels.map(|n| {
        sum += u64::from(n);
        (sum * shown + all / 2).checked_div(all).unwrap_or(0) as usize
    });
    let shown = shown as usize;
    let wide = shown.div_ceil(HIGH).max(1) as f32 * step - (step - side);
    let size = vec2(wide, HIGH as f32 * step - (step - side));
    let (area, response) = ui.allocate_exact_size(size, Sense::hover());
    for i in 0..shown {
        let at = vec2((i / HIGH) as f32, (i % HIGH) as f32) * step;
        let level = ends.iter().position(|end| i < *end).unwrap_or(2);
        level_tile(ui.painter(), area.min + at, side, level, c);
    }
    let [easy, medium, hard] = levels.map(whole);
    let text = t!(
        "{easy} easy, {medium} medium, {hard} hard",
        easy,
        medium,
        hard
    );
    response.on_hover_text(text)
}

/// A question of a level. Without color, the fill still goes from empty to
/// full: only the easy ones have a line around them.
pub fn level_tile(p: &Painter, at: egui::Pos2, side: f32, level: usize, c: &Palette) {
    let rect = Rect::from_min_size(at, vec2(side, side));
    let line = if level == 0 {
        Stroke::new(1.0_f32, c.level_line)
    } else {
        Stroke::NONE
    };
    let round = if side > 8. { 3 } else { 2 };
    p.rect(rect, round, c.levels[level], line, StrokeKind::Inside);
}

/// How many gave each number of stars, with the most stars above. A full bar
/// is everybody.
pub fn ratings(ui: &mut Ui, counts: [u32; 5]) {
    let c = colors(ui);
    let most = counts.into_iter().max().unwrap_or(0);
    let all = counts.into_iter().map(f64::from).sum::<f64>().max(1.);
    let small = regular(size::SMALL);
    let widest = whole(most);
    let number = figures(ui, &widest, &small, c.secondary).size().x;
    for (i, count) in counts.into_iter().enumerate().rev() {
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), 18.), Sense::hover());
        let stars = plural!(i + 1, "1 star", "{n} stars");
        let name = format!("{stars}: {}", whole(count));
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &name));
        let p = ui.painter();
        let y = rect.center().y;
        p.text(
            pos2(rect.left(), y),
            Align2::LEFT_CENTER,
            i + 1,
            small.clone(),
            c.secondary,
        );
        icons::paint_at(p, pos2(rect.left() + 16., y), 11., Icon::StarSet, c.muted);
        let count_text = figures(ui, &whole(count), &small, c.secondary);
        let at = pos2(
            rect.right() - count_text.size().x,
            y - count_text.size().y / 2.,
        );
        p.galley(at, count_text, c.secondary);
        let track = Rect::from_x_y_ranges(
            rect.left() + 30.0..=rect.right() - number - 10.,
            y - 3.0..=y + 3.,
        );
        if track.width() > 8. {
            p.rect_filled(track, 3, c.pressed);
            if count > 0 {
                let share = f64::from(count) / all;
                let filled = (track.width() * share as f32).max(6.);
                p.rect_filled(track.with_max_x(track.left() + filled), 3, c.control);
            }
        }
    }
}
