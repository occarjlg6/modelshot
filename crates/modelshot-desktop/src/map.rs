//! The answer map: every answer as one small sign, grouped by category.
//!
//! It connects the scores to the evidence. A look shows where answers
//! changed, and a click, or the arrow keys and Enter, opens that answer.
use crate::answers::{noted, question_name};
use crate::icons::Icon;
use crate::style::*;
use crate::widgets::*;
use eframe::egui::{
    self, Align2, EventFilter, Id, Key, Modifiers, Rect, Response, Role, Sense, Stroke, Ui,
    WidgetInfo, pos2, vec2,
};
use modelshot_core::{
    analysis::{Comparison, Summary},
    bench::Track,
};
use modelshot_engine::view::{Row, View};
use modelshot_lang::{plural, t};

/// The score of one category on one track, as text.
pub type Scores<'a> = Box<dyn Fn(Track, &str) -> Option<(Option<f64>, Option<f64>)> + 'a>;

pub fn compared(cmp: &Comparison) -> Scores<'_> {
    Box::new(|track, category| {
        cmp.groups
            .iter()
            .find(|d| d.track == track && d.category.as_deref() == Some(category))
            .map(|d| (d.before, d.after))
    })
}

pub fn single(summary: &Summary) -> Scores<'_> {
    Box::new(|track, category| {
        summary
            .groups
            .iter()
            .find(|g| {
                g.track == track && g.category.as_deref() == Some(category) && g.skill.is_none()
            })
            .map(|g| (None, g.mean))
    })
}

/// Sizes to try, from comfortable to dense, with the number of lines a
/// category may take at each before a smaller size reads better.
const SIZES: [(f32, f32, usize); 8] = [
    (24., 4., 1),
    (22., 4., 1),
    (20., 3., 2),
    (18., 3., 2),
    (16., 3., 3),
    (14., 3., 4),
    (11., 2., 5),
    (8., 2., usize::MAX),
];

struct Fit {
    side: f32,
    step: f32,
    per_line: usize,
}

impl Fit {
    fn new(room: f32, most: usize) -> Self {
        let mut fit = None;
        for (side, gap, lines) in SIZES {
            let per_line = (((room + gap) / (side + gap)).floor() as usize).max(1);
            fit = Some(Self {
                side,
                step: side + gap,
                per_line,
            });
            if most.div_ceil(per_line) <= lines {
                break;
            }
        }
        fit.unwrap_or(Self {
            side: 8.,
            step: 10.,
            per_line: 1,
        })
    }

    fn height(&self, count: usize) -> f32 {
        let lines = count.div_ceil(self.per_line).max(1);
        lines as f32 * self.step - (self.step - self.side)
    }

    fn slot(&self, origin: egui::Pos2, i: usize) -> Rect {
        let at = vec2((i % self.per_line) as f32, (i / self.per_line) as f32) * self.step;
        Rect::from_min_size(origin + at, vec2(self.side, self.side))
    }
}

/// What the signs mean, with how many answers carry each one.
pub fn legend(ui: &mut Ui, view: &View) {
    let present = [
        Sign::Lower,
        Sign::Higher,
        Sign::Lost,
        Sign::Gained,
        Sign::Regraded,
        Sign::Full,
        Sign::Below,
        Sign::Format,
        Sign::Ungraded,
    ]
    .map(|sign| (sign, view.rows.iter().filter(|r| r.sign == sign).count()));
    ui.add_space(4.);
    ui.scope(|ui| {
        // Lines of text and signs. Those of controls would stand far apart.
        ui.spacing_mut().interact_size.y = 22.;
        ui.spacing_mut().item_spacing = vec2(14., 2.);
        ui.horizontal_wrapped(|ui| {
            for (sign, count) in present.into_iter().filter(|(_, count)| *count > 0) {
                let text = match sign {
                    Sign::Lower => plural!(count, "1 scored lower", "{n} scored lower"),
                    Sign::Higher => plural!(count, "1 scored higher", "{n} scored higher"),
                    Sign::Lost => plural!(count, "1 lost its grade", "{n} lost their grade"),
                    Sign::Gained => plural!(count, "1 newly graded", "{n} newly graded"),
                    Sign::Regraded => plural!(
                        count,
                        "1 graded in another way",
                        "{n} graded in another way"
                    ),
                    Sign::Full => plural!(count, "1 full credit", "{n} full credit"),
                    Sign::Below => plural!(count, "1 below full credit", "{n} below full credit"),
                    Sign::Format => plural!(
                        count,
                        "1 right content, wrong format",
                        "{n} right content, wrong format"
                    ),
                    Sign::Ungraded => plural!(count, "1 ungraded", "{n} ungraded"),
                    // Only a group score has this sign.
                    Sign::Same => continue,
                };
                entry(ui, sign, text);
            }
        });
    });
}

/// A sign and its meaning as one piece, so that a narrow window moves both to
/// the next line instead of breaking between them.
fn entry(ui: &mut Ui, sign: Sign, text: String) {
    const SIDE: f32 = 16.;
    const GAP: f32 = 6.;
    let c = colors(ui);
    let text = ui
        .painter()
        .layout_no_wrap(text, regular(size::SMALL), c.secondary);
    let (rect, _) = ui.allocate_exact_size(vec2(SIDE + GAP + text.size().x, SIDE), Sense::hover());
    let mark = Rect::from_min_size(rect.min, vec2(SIDE, SIDE));
    sign.paint(ui.painter(), mark, c);
    let at = pos2(mark.right() + GAP, rect.center().y - text.size().y / 2.);
    ui.painter().galley(at, text, c.secondary);
}

/// Paint the map and return the row that was opened.
pub fn show<'a>(ui: &mut Ui, view: &'a View, scores: &Scores) -> Option<&'a Row> {
    let c = colors(ui);
    let pair = view.pair();
    let categories = view.categories();
    let tracks: Vec<Track> = [Track::Replay, Track::Fresh]
        .into_iter()
        .filter(|track| view.rows.iter().any(|row| row.track == *track))
        .collect();
    let group = |track: Track, category: &str| {
        view.rows
            .iter()
            .filter(|row| row.track == track && row.category == category)
            .collect::<Vec<_>>()
    };
    let most = categories
        .iter()
        .flat_map(|category| tracks.iter().map(|track| group(*track, category).len()))
        .max()
        .unwrap_or(0);

    let width = ui.available_width();
    let score_font = medium(size::SMALL);
    // Scores stand beside the category they belong to, and the signs after
    // them, so a wide window does not pull the two apart.
    let widest = figures(ui, &pct(Some(1.)), &score_font, c.ink).size().x;
    // The arrow between two scores, from the right edge of the second.
    let arrow = (widest + 16.).max(56.);
    let score_room = if pair {
        (arrow + 9. + widest).max(112.)
    } else {
        widest.max(46.)
    };
    let start = score_room + 16.;
    let gap = 28.;
    let label = categories
        .iter()
        .map(|name| {
            ui.painter()
                .layout_no_wrap(readable(name), medium(size::BODY), c.ink)
                .size()
                .x
        })
        .fold(60., f32::max)
        .min(width * 0.22)
        + 18.;
    let lane = (width - label - gap * (tracks.len() as f32 - 1.)) / tracks.len().max(1) as f32;
    let fit = Fit::new((lane - start).max(24.), most);

    // Column titles sit outside the interactive area.
    let (head, _) = ui.allocate_exact_size(vec2(width, 20.), Sense::hover());
    for (i, track) in tracks.iter().enumerate() {
        let left = head.left() + label + i as f32 * (lane + gap);
        let (name, detail) = match (track, pair) {
            (Track::Replay, _) => (t!("Replay"), ""),
            (Track::Fresh, true) => (t!("Fresh"), t!("this snapshot")),
            (Track::Fresh, false) => (t!("Fresh"), ""),
        };
        let galley = ui
            .painter()
            .layout_no_wrap(name.into(), semibold(size::SMALL), c.ink);
        let after = pos2(left + galley.size().x + 6., head.center().y);
        ui.painter().galley(
            pos2(left, head.center().y - galley.size().y / 2.),
            galley,
            c.ink,
        );
        ui.painter().text(
            after,
            Align2::LEFT_CENTER,
            detail,
            regular(size::SMALL),
            c.muted,
        );
    }

    // Place every sign first, so pointer and keyboard share one list.
    let mut lines = Vec::new();
    let mut cells: Vec<(Rect, &Row)> = Vec::new();
    let mut top = 0.;
    let origin = ui.cursor().min;
    for category in &categories {
        let groups: Vec<_> = tracks.iter().map(|track| group(*track, category)).collect();
        let tallest = groups
            .iter()
            .map(|rows| fit.height(rows.len()))
            .fold(20., f32::max);
        let height = tallest + 16.;
        for (i, rows) in groups.iter().enumerate() {
            let left = label + i as f32 * (lane + gap) + start;
            let inset = (height - fit.height(rows.len()).max(20.).min(tallest)) / 2.;
            let at = origin + vec2(left, top + inset.max(8.));
            cells.extend(
                rows.iter()
                    .enumerate()
                    .map(|(n, row)| (fit.slot(at, n), *row)),
            );
        }
        lines.push((*category, top, height));
        top += height;
    }
    let (bounds, _) = ui.allocate_exact_size(vec2(width, top), Sense::hover());
    let id = Id::unique(("answer-map", &view.key));
    let response = ui.interact(bounds, id, Sense::click());
    let cursor = navigate(ui, &response, &cells, view);
    let pointed = response.hover_pos().and_then(|at| {
        let reach = (fit.step - fit.side) / 2.;
        cells
            .iter()
            .position(|(rect, _)| rect.expand(reach).contains(at))
    });
    response.widget_info(|| {
        let name = cells
            .get(cursor)
            .map(|(_, row)| format!("{}, {}", t!("Answer map"), describe(row, pair).join(", ")))
            .unwrap_or_default();
        WidgetInfo::labeled(Role::Grid, true, name)
    });

    let painter = ui.painter();
    for (i, (category, top, height)) in lines.iter().enumerate() {
        let row = Rect::from_min_size(bounds.min + vec2(0., *top), vec2(width, *height));
        if i > 0 {
            painter.hline(row.x_range(), row.top(), Stroke::new(1.0_f32, c.line));
        }
        let middle = row.center().y;
        let name = truncated(
            ui,
            &readable(category),
            medium(size::BODY),
            c.ink,
            label - 14.,
        );
        painter.galley(pos2(row.left(), middle - name.size().y / 2.), name, c.ink);
        for (n, track) in tracks.iter().enumerate() {
            let right = row.left() + label + n as f32 * (lane + gap) + score_room;
            let Some((before, after)) = scores(*track, category) else {
                continue;
            };
            let galley = figures(ui, &pct(after), &score_font, c.ink);
            let at = pos2(right - galley.size().x, middle - galley.size().y / 2.);
            painter.galley(at, galley, c.ink);
            if pair {
                let arrow = pos2(right - arrow, middle);
                crate::icons::paint_at(painter, arrow, 11., Icon::Forward, c.muted);
                let galley = figures(ui, &pct(before), &score_font, c.muted);
                painter.galley(
                    pos2(
                        arrow.x - 9. - galley.size().x,
                        middle - galley.size().y / 2.,
                    ),
                    galley,
                    c.muted,
                );
            }
        }
    }
    for (i, (rect, row)) in cells.iter().enumerate() {
        if !ui.is_rect_visible(*rect) {
            continue;
        }
        row.sign.paint(painter, *rect, c);
        let focused = response.has_focus() && cursor == i;
        if pointed == Some(i) || focused {
            painter.rect_stroke(
                rect.expand(2.5),
                (fit.side * 0.26) as u8 + 2,
                Stroke::new(
                    if focused { 2.0_f32 } else { 1.5 },
                    if focused { c.accent } else { c.ink },
                ),
                egui::StrokeKind::Inside,
            );
        }
    }

    let clicked = response.clicked();
    // Enter opens the sign with the focus, also while the pointer rests on
    // another one.
    if clicked && response.interact_pointer_pos().is_none() {
        return cells.get(cursor).map(|(_, row)| *row);
    }
    if let Some((_, row)) = pointed.map(|i| &cells[i]) {
        let lines = describe(row, pair);
        response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_ui_at_pointer(|ui| card_tip(ui, row, &lines));
        if clicked {
            return Some(row);
        }
    }
    None
}

/// Move the keyboard cursor between signs. It starts on the first change.
fn navigate(ui: &Ui, response: &Response, cells: &[(Rect, &Row)], view: &View) -> usize {
    let id = response.id.with("cursor");
    let first = || {
        cells
            .iter()
            .position(|(_, row)| if view.pair() { row.changed } else { row.below })
            .unwrap_or(0)
    };
    let mut cursor = ui
        .data(|d| d.get_temp::<usize>(id))
        .unwrap_or_else(first)
        .min(cells.len().saturating_sub(1));
    if !response.has_focus() || cells.is_empty() {
        return cursor;
    }
    ui.memory_mut(|m| {
        m.set_focus_lock_filter(
            response.id,
            EventFilter {
                horizontal_arrows: true,
                vertical_arrows: true,
                ..Default::default()
            },
        );
    });
    let pressed = |key| ui.input_mut(|i| i.consume_key(Modifiers::NONE, key));
    let from = cells[cursor].0.center();
    // The nearest sign on the closest line above or below.
    let vertical = |down: bool| {
        cells
            .iter()
            .enumerate()
            .filter_map(|(i, (rect, _))| {
                let step = rect.center() - from;
                let forward = if down { step.y } else { -step.y };
                (forward > 4.).then_some((i, forward * 40. + step.x.abs()))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    };
    if pressed(Key::ArrowRight) {
        cursor = (cursor + 1).min(cells.len() - 1);
    }
    if pressed(Key::ArrowLeft) {
        cursor = cursor.saturating_sub(1);
    }
    if pressed(Key::ArrowDown) {
        cursor = vertical(true).unwrap_or(cursor);
    }
    if pressed(Key::ArrowUp) {
        cursor = vertical(false).unwrap_or(cursor);
    }
    ui.data_mut(|d| d.insert_temp(id, cursor));
    cursor
}

/// The facts behind one sign, shown in the tooltip and read aloud.
fn describe(row: &Row, pair: bool) -> Vec<String> {
    let mut lines = vec![row.id.clone(), row.sign.label().to_owned()];
    let compared = pair && row.track == Track::Replay;
    lines.push(if compared {
        t!(
            "{before} before, {after} after",
            before = pct(row.before),
            after = pct(row.after)
        )
    } else {
        pct(row.after)
    });
    if let Some(note) = row.note.map(noted)
        && note != row.sign.label()
    {
        lines.push(note.into_owned());
    }
    lines
}

fn card_tip(ui: &mut Ui, row: &Row, lines: &[String]) {
    let c = colors(ui);
    ui.spacing_mut().item_spacing.y = space::XS;
    ui.label(mono(&row.id, c.ink));
    small(
        ui,
        if row.attempt > 1 {
            let attempt = t!("attempt {attempt}", attempt = row.attempt);
            format!("{} · {attempt}", question_name(row))
        } else {
            question_name(row)
        },
    );
    ui.label(words(
        lines[1..].join("  ·  "),
        Weight::Medium,
        size::SMALL,
        row.sign.tone().ink(c),
    ));
}
