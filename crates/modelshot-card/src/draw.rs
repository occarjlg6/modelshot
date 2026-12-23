//! Where everything goes. The width is fixed and the height follows from what
//! there is to say.
use crate::{
    Card, Change, Column, Range, Sign, Way,
    canvas::{Canvas, Ink, Type},
    font::{self, CAPITAL, Weight},
};
use vello_cpu::kurbo::Rect;

pub(crate) const WIDTH: f64 = 1200.;
pub(crate) const MARGIN: f64 = 64.;
const ROOM: f64 = WIDTH - 2. * MARGIN;

/// A phone shows the picture at about a third of its width, so nothing is
/// smaller than this.
pub(crate) const SMALL: f64 = 30.;
const BODY: f64 = 32.;
const NAME: f64 = 38.;
const TITLE: f64 = 58.;
const SCORE: f64 = 76.;

/// Colors of the application, by what they are for.
pub struct Palette {
    pub page: Ink,
    pub ink: Ink,
    pub secondary: Ink,
    pub line: Ink,
    pub accent: Ink,
    pub good: Ink,
    pub good_soft: Ink,
    pub good_mark: Ink,
    pub bad: Ink,
    pub bad_soft: Ink,
    pub bad_mark: Ink,
    pub warn: Ink,
    pub warn_soft: Ink,
    pub warn_mark: Ink,
    pub on_mark: Ink,
}

pub static LIGHT: Palette = Palette {
    page: 0xFFFFFF,
    ink: 0x0F1A17,
    secondary: 0x41504B,
    line: 0xCBD3CF,
    accent: 0x0D7663,
    good: 0x0B6E5B,
    good_soft: 0xDDF3EA,
    good_mark: 0x00806A,
    bad: 0xB4301A,
    bad_soft: 0xFDEAE5,
    bad_mark: 0xC6301C,
    warn: 0x7F5200,
    warn_soft: 0xFCF1D9,
    warn_mark: 0xA86F06,
    on_mark: 0xFFFFFF,
};

pub static DARK: Palette = Palette {
    page: 0x141A18,
    ink: 0xEDF3F0,
    secondary: 0xB7C4BF,
    line: 0x3A4642,
    accent: 0x5CD0B3,
    good: 0x63D3B4,
    good_soft: 0x15322A,
    good_mark: 0x12A085,
    bad: 0xFF9580,
    bad_soft: 0x3B1D17,
    bad_mark: 0xDE4E36,
    warn: 0xEFC06A,
    warn_soft: 0x33270F,
    warn_mark: 0xC59430,
    on_mark: 0x08110E,
};

fn style(weight: Weight, size: f64, ink: Ink) -> Type {
    Type { weight, size, ink }
}

/// Place everything, and say how large the card became.
pub(crate) fn arrange(card: &Card, c: &Palette) -> (Canvas, (f64, f64)) {
    let mut page = Canvas::default();
    let title = style(Weight::Semibold, TITLE, c.ink);
    let detail = style(Weight::Regular, BODY, c.secondary);
    let mut y = names(&mut page, card, c, MARGIN) + 44.;
    y = paragraph(&mut page, &card.title, (MARGIN, y), ROOM, 1.24, title);
    if !card.detail.is_empty() {
        y = paragraph(
            &mut page,
            &card.detail,
            (MARGIN, y + 26.),
            ROOM,
            1.36,
            detail,
        );
    }
    page.rule((MARGIN, WIDTH - MARGIN), y + 38., c.line);
    y = results(&mut page, card, c, y + 76.);
    y = legend(&mut page, card, c, y + 40.);
    y = foot(&mut page, card, c, y + 38.);
    (page, (WIDTH, y + MARGIN * 0.75))
}

/// Text in as many lines as it needs, of about the same length. Gives back
/// where the last one stands.
fn paragraph(
    page: &mut Canvas,
    text: &str,
    (x, y): (f64, f64),
    room: f64,
    step: f64,
    style: Type,
) -> f64 {
    let mut line = y + style.size * CAPITAL;
    for (i, part) in font::balanced(text, style.weight, style.size, room)
        .iter()
        .enumerate()
    {
        line += if i > 0 { style.size * step } else { 0. };
        page.text((x, line), part, style);
    }
    line
}

/// Who answered. Two long names stand under each other, and one that is too
/// long for a line takes more of them, because it often ends with what sets it
/// apart.
fn names(page: &mut Canvas, card: &Card, c: &Palette, y: f64) -> f64 {
    let name = style(Weight::Semibold, NAME, c.ink);
    let mut room = ROOM;
    let line = y + NAME * CAPITAL;
    if card.simulated {
        let text = "SIMULATED, NO REAL MODEL";
        let tag = style(Weight::Semibold, SMALL, c.warn);
        let wide = font::width(text, tag.weight, tag.size) + 36.;
        let area = Rect::new(WIDTH - MARGIN - wide, y - 13., WIDTH - MARGIN, y + 41.);
        page.round(area, 10., c.warn_soft);
        page.text(
            (area.x0 + 18., area.center().y + SMALL * CAPITAL / 2.),
            text,
            tag,
        );
        room -= wide + 28.;
    }
    let several = |page: &mut Canvas, lines: &[String], (x, y): (f64, f64)| {
        let mut at = y;
        for (i, part) in lines.iter().enumerate() {
            at = y + i as f64 * NAME * 1.2;
            page.text((x, at), part, name);
        }
        at
    };
    match card.names.as_slice() {
        [before, after] => {
            const ARROW: f64 = 84.;
            const ROLE: f64 = 124.;
            let wide = |text: &str| font::width(text, name.weight, name.size);
            if wide(before) + ARROW + wide(after) <= room {
                let x = MARGIN + page.text((MARGIN, line), before, name);
                arrow(
                    page,
                    (x + ARROW / 2., line - NAME * CAPITAL / 2.),
                    17.,
                    c.secondary,
                );
                page.text((x + ARROW, line), after, name);
                return line;
            }
            let label = style(Weight::Regular, BODY, c.secondary);
            let mut at = line;
            let both = apart([before, after], name, [room - ROLE, ROOM - ROLE]);
            for (role, lines) in ["Before", "After"].into_iter().zip(both) {
                if role == "After" {
                    at += NAME * 1.45;
                }
                page.text((MARGIN, at), role, label);
                at = several(page, &lines, (MARGIN + ROLE, at));
            }
            at
        }
        names => {
            let text = names.first().map_or("", String::as_str);
            several(
                page,
                &font::broken(text, name.weight, NAME, room),
                (MARGIN, line),
            )
        }
    }
}

/// Two names in lines. When both would look the same, they lose what they
/// start with in common.
pub(crate) fn apart(names: [&str; 2], style: Type, rooms: [f64; 2]) -> [Vec<String>; 2] {
    let lines = |names: [&str; 2]| {
        let [a, b] = names;
        [(a, rooms[0]), (b, rooms[1])]
            .map(|(name, room)| font::broken(name, style.weight, style.size, room))
    };
    let both = lines(names);
    let [before, after] = names;
    if both[0].concat() != both[1].concat() || before == after {
        return both;
    }
    let shared = before.chars().zip(after.chars());
    let shared = shared.take_while(|(a, b)| a == b).count();
    // A few letters of what is the same show where the difference is.
    let short = |name: &str| -> String {
        let rest = name.chars().skip(shared.saturating_sub(8));
        ['…'].into_iter().chain(rest).collect()
    };
    lines([&short(before), &short(after)])
}

/// An arrow to the right, for before and after.
fn arrow(page: &mut Canvas, (x, y): (f64, f64), half: f64, ink: Ink) {
    let head = half * 0.62;
    page.line(&[(x - half, y), (x + half, y)], 4., ink);
    page.line(
        &[
            (x + half - head, y - head),
            (x + half, y),
            (x + half - head, y + head),
        ],
        4.,
        ink,
    );
}

/// The scores, and every answer as one square. A single score stands beside
/// its squares, and two sets of questions stand beside each other.
fn results(page: &mut Canvas, card: &Card, c: &Palette, y: f64) -> f64 {
    const GAP: f64 = 60.;
    let label = style(Weight::Medium, SMALL, c.ink);
    let longest = card
        .rows
        .iter()
        .map(|row| font::width(&row.name, label.weight, label.size));
    let named = longest.fold(0., f64::max).min(290.);
    let named = if named > 0. { named + 28. } else { 0. };
    match card.columns.as_slice() {
        [column] => {
            const LEFT: f64 = 475.;
            const BETWEEN: f64 = 48.;
            let change = card.change.as_ref();
            let left = score(page, column, change, c, (MARGIN, y), LEFT);
            let x = MARGIN + LEFT + BETWEEN;
            let area = (x, y);
            let right = squares(page, card, c, area, (named, WIDTH - MARGIN - x - named));
            left.max(right)
        }
        columns => {
            let n = columns.len().max(1) as f64;
            let lane = (ROOM - named - GAP * (n - 1.)) / n;
            let mut below = y;
            for (i, column) in columns.iter().enumerate() {
                let x = MARGIN + named + i as f64 * (lane + GAP);
                below = below.max(score(page, column, None, c, (x, y), lane));
            }
            squares(page, card, c, (MARGIN, below + 38.), (named, lane))
        }
    }
}

/// The answers, one line of squares for each kind of question.
fn squares(
    page: &mut Canvas,
    card: &Card,
    c: &Palette,
    (x, y): (f64, f64),
    (named, lane): (f64, f64),
) -> f64 {
    const GAP: f64 = 60.;
    let label = style(Weight::Medium, SMALL, c.ink);
    let most = card
        .rows
        .iter()
        .flat_map(|r| r.cells.iter().map(Vec::len))
        .max()
        .unwrap_or(0);
    let fit = Fit::new(lane, most, card.rows.len());
    let mut y = y;
    for (i, row) in card.rows.iter().enumerate() {
        y += if i > 0 { fit.gap.max(9.) * 1.6 } else { 0. };
        let tallest = row
            .cells
            .iter()
            .map(|cells| fit.height(cells.len()))
            .fold(0., f64::max);
        // A line of small squares is still as tall as its name.
        let tall = if named > 0. {
            tallest.max(SMALL)
        } else {
            tallest
        };
        if named > 0. {
            let name = font::fitted(&row.name, label.weight, label.size, named - 20.);
            page.text((x, y + (tall + SMALL * CAPITAL) / 2.), &name, label);
        }
        let above = (tall - tallest) / 2.;
        for (i, cells) in row.cells.iter().enumerate() {
            let left = x + named + i as f64 * (lane + GAP);
            for (n, sign) in cells.iter().enumerate() {
                paint(page, *sign, fit.slot((left, y + above), n), c);
            }
        }
        y += tall;
    }
    y
}

/// A name, a large score, how it changed and what it rests on.
fn score(
    page: &mut Canvas,
    column: &Column,
    change: Option<&Change>,
    c: &Palette,
    (x, y): (f64, f64),
    room: f64,
) -> f64 {
    let mut y = y + BODY * CAPITAL;
    page.text((x, y), &column.name, style(Weight::Semibold, BODY, c.ink));
    // Two long numbers with an arrow are the widest score there is.
    let wide = font::width(&column.score, Weight::Semibold, SCORE);
    let size = SCORE * (room / wide.max(1.)).min(1.);
    y += 32. + SCORE * CAPITAL;
    page.text((x, y), &column.score, style(Weight::Semibold, size, c.ink));
    if let Some(change) = change {
        let ink = match (change.clear, change.way) {
            (true, Way::Lower) => c.bad,
            (true, Way::Higher) => c.good,
            _ => c.ink,
        };
        y += 32. + NAME * CAPITAL;
        let mut x = x;
        if change.way != Way::Same {
            let down = change.way == Way::Lower;
            pointer(page, (x + 13., y - NAME * CAPITAL / 2.), 14., down, ink);
            x += 40.;
        }
        page.text((x, y), &change.text, style(Weight::Semibold, NAME, ink));
    }
    let detail = style(Weight::Regular, SMALL, c.secondary);
    if !column.detail.is_empty() {
        y = paragraph(page, &column.detail, (x, y + 24.), room, 1.36, detail);
    }
    match change.and_then(|change| Some((change, change.range.as_ref()?))) {
        Some((change, (range, text))) => scale(page, *range, text, change, c, (x, y + 52.), room),
        None => y,
    }
}

/// An arrow up or down.
fn pointer(page: &mut Canvas, (x, y): (f64, f64), half: f64, down: bool, ink: Ink) {
    let turn = if down { 1. } else { -1. };
    let thick = half * 0.34;
    let tip = y + half * turn;
    let wing = half * 0.78;
    page.line(&[(x, y - half * turn), (x, tip)], thick, ink);
    page.line(
        &[
            (x - wing, tip - wing * turn),
            (x, tip),
            (x + wing, tip - wing * turn),
        ],
        thick,
        ink,
    );
}

/// The size of the squares, so that the largest group fits its lane.
pub(crate) struct Fit {
    side: f64,
    gap: f64,
    per_line: usize,
}

impl Fit {
    pub fn new(lane: f64, most: usize, rows: usize) -> Self {
        // A square may take more lines when there are few rows to show.
        let lines = if rows > 1 { 2 } else { 7 };
        let mut side = 46.;
        // A little smaller is better than a few squares on a second line.
        let one = (36..46).rev().map(f64::from);
        if let Some(smaller) = one.clone().find(|side| Self::per_line(lane, *side) >= most) {
            side = smaller;
        }
        loop {
            let (gap, per_line) = (Self::gap(side), Self::per_line(lane, side));
            if most.div_ceil(per_line) <= lines || side <= 9. {
                return Self {
                    side,
                    gap,
                    per_line,
                };
            }
            side -= 1.;
        }
    }

    fn gap(side: f64) -> f64 {
        (side * 0.2).max(3.)
    }

    fn per_line(lane: f64, side: f64) -> usize {
        let gap = Self::gap(side);
        (((lane + gap) / (side + gap)).floor() as usize).max(1)
    }

    pub fn height(&self, count: usize) -> f64 {
        let lines = count.div_ceil(self.per_line).max(1) as f64;
        lines * (self.side + self.gap) - self.gap
    }

    pub fn slot(&self, (x, y): (f64, f64), n: usize) -> Rect {
        let step = self.side + self.gap;
        let x = x + (n % self.per_line) as f64 * step;
        let y = y + (n / self.per_line) as f64 * step;
        Rect::new(x, y, x + self.side, y + self.side)
    }
}

/// One answer. Every sign has a shape of its own besides its color.
pub fn paint(page: &mut Canvas, sign: Sign, area: Rect, c: &Palette) {
    let side = area.width();
    let radius = side * 0.24;
    let (x, y) = (area.center().x, area.center().y);
    let (fill, ink) = match sign {
        Sign::Lower => (c.bad_mark, c.on_mark),
        Sign::Higher => (c.good_mark, c.on_mark),
        Sign::Full => (c.good_soft, c.good),
        Sign::Below => (c.bad_soft, c.bad),
        Sign::Format => (c.warn_soft, c.warn),
        Sign::Open => {
            page.dashed(area, radius, (side * 0.07).max(1.4), c.warn_mark);
            return;
        }
    };
    page.round(area, radius, fill);
    let thick = side * 0.1;
    let part = |dx: f64, dy: f64| (x + side * dx, y + side * dy);
    match sign {
        Sign::Lower | Sign::Higher => {
            pointer(page, (x, y), side * 0.24, sign == Sign::Lower, ink);
        }
        Sign::Full => {
            page.line(
                &[part(-0.2, 0.02), part(-0.06, 0.16), part(0.21, -0.15)],
                thick,
                ink,
            );
        }
        Sign::Below => {
            page.line(&[part(-0.15, -0.15), part(0.15, 0.15)], thick, ink);
            page.line(&[part(-0.15, 0.15), part(0.15, -0.15)], thick, ink);
        }
        Sign::Format => {
            // Lines of text, as in the answer map.
            for (y, end) in [(-0.17, 0.19), (0., 0.05), (0.17, 0.12)] {
                page.line(&[part(-0.19, y), part(end, y)], thick, ink);
            }
        }
        Sign::Open => {}
    }
}

fn legend(page: &mut Canvas, card: &Card, c: &Palette, y: f64) -> f64 {
    const SIDE: f64 = 32.;
    const AFTER: f64 = 34.;
    let text = style(Weight::Regular, SMALL, c.secondary);
    let (mut x, mut y) = (MARGIN, y);
    for (sign, meaning) in &card.legend {
        let wide = SIDE + 12. + font::width(meaning, text.weight, text.size);
        if x > MARGIN && x + wide > WIDTH - MARGIN {
            (x, y) = (MARGIN, y + SIDE + 14.);
        }
        paint(page, *sign, Rect::new(x, y, x + SIDE, y + SIDE), c);
        page.text(
            (x + SIDE + 12., y + SIDE / 2. + SMALL * CAPITAL / 2.),
            meaning,
            text,
        );
        x += wide + AFTER;
    }
    if card.legend.is_empty() { y } else { y + SIDE }
}

/// The change with its interval, on a scale with zero in the middle. It never
/// zooms in on a small change.
fn scale(
    page: &mut Canvas,
    range: Range,
    text: &str,
    change: &Change,
    c: &Palette,
    (left, y): (f64, f64),
    room: f64,
) -> f64 {
    let small = style(Weight::Regular, SMALL, c.secondary);
    let reach = reach(range);
    let (from, to) = (left + 4., left + room - 4.);
    let x = |points: f64| along(points, reach, (from, to));
    page.line(&[(from, y), (to, y)], 3., c.line);
    for at in [-reach, 0., reach] {
        let tall = if at == 0. { 20. } else { 10. };
        page.line(&[(x(at), y - tall), (x(at), y + tall)], 3., c.line);
    }
    let ink = match (change.clear, change.way) {
        (true, Way::Lower) => c.bad_mark,
        (true, Way::Higher) => c.good_mark,
        _ => c.ink,
    };
    page.line(&[(x(range.low), y), (x(range.high), y)], 9., ink);
    page.dot((x(range.change), y), 16., c.page);
    page.dot((x(range.change), y), 12., ink);
    let below = y + 30. + SMALL * CAPITAL;
    page.text((left, below), &format!("−{reach:.0}"), small);
    page.text_around((x(0.), below), "no change", small);
    page.text_left_of((left + room, below), &format!("+{reach:.0}"), small);
    paragraph(page, text, (left, below + 20.), room, 1.36, small)
}

/// Where a number of points stands between the ends of the scale.
pub(crate) fn along(points: f64, reach: f64, (from, to): (f64, f64)) -> f64 {
    from + (to - from) * (points / reach + 1.) / 2.
}

/// The ends of the scale: at least 25 points either way, and always all of the
/// interval.
pub(crate) fn reach(range: Range) -> f64 {
    let far = [range.low, range.high, range.change].map(f64::abs);
    let far = far.into_iter().fold(0., f64::max);
    [25., 50., 100.]
        .into_iter()
        .find(|end| far <= *end)
        .unwrap_or(100.)
}

/// How it was measured, when, and what made the picture.
fn foot(page: &mut Canvas, card: &Card, c: &Palette, y: f64) -> f64 {
    const SIDE: f64 = 46.;
    let text = style(Weight::Regular, SMALL, c.secondary);
    page.rule((MARGIN, WIDTH - MARGIN), y, c.line);
    let mut y = y + 10.;
    for fact in &card.facts {
        // A line may end with the dot between two facts and never starts with it.
        let mut fact = fact.replace(" · ", "\u{a0}· ");
        // Two values with an arrow belong together, unless they are long names.
        if fact.split(' ').all(|word| word.chars().count() < 30) {
            fact = fact.replace(" → ", "\u{a0}→\u{a0}");
        }
        y = paragraph(page, &fact, (MARGIN, y + 20.), ROOM, 1.36, text);
    }
    y += 34.;
    logo(page, Rect::new(MARGIN, y, MARGIN + SIDE, y + SIDE));
    let line = y + (SIDE + SMALL * CAPITAL) / 2.;
    let brand = style(Weight::Semibold, SMALL, c.ink);
    let start = MARGIN + SIDE + 16.;
    let x = start + page.text((start, line), "Modelshot", brand) + 10.;
    let version = font::fitted(&card.version, text.weight, text.size, 260.);
    let x = x + page.text((x, line), &version, text) + 28.;
    let x = x + page.text((x, line), "modelshot.dev", text) + 28.;
    if x + font::width(&card.date, text.weight, text.size) <= WIDTH - MARGIN {
        page.text_left_of((WIDTH - MARGIN, line), &card.date, text);
        return y + SIDE;
    }
    // Two versions and two days are too much for one line.
    let step = SMALL * 1.36;
    page.text((start, line + step), &card.date, text);
    y + SIDE + step
}

/// The mark of the application, in its own two colors on any page.
fn logo(page: &mut Canvas, area: Rect) {
    let unit = area.width() / 26.;
    page.round(area, 7. * unit, 0xBFEAD8);
    let path = [(6.5, 18.5), (6.5, 8.), (13., 15.), (19.5, 8.), (19.5, 18.5)];
    let path = path.map(|(x, y)| (area.x0 + x * unit, area.y0 + y * unit));
    page.line(&path, 2.6 * unit, 0x132E2D);
}
