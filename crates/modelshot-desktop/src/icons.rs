//! Small line icons painted directly with the egui painter.
//!
//! Drawing them as vectors keeps them crisp at every display scale and
//! avoids depending on glyph coverage of the bundled fonts. Each icon is
//! designed on a 16 by 16 grid.
use eframe::egui::{self, Color32, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, vec2};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    Snapshots,
    Benchmarks,
    Schedule,
    Document,
    Plus,
    Check,
    Cross,
    Down,
    Up,
    Equal,
    Dash,
    Warning,
    Info,
    Baseline,
    Folder,
    Tools,
    Back,
    Forward,
}

pub fn paint(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let unit = rect.width().min(rect.height()) / 16.;
    let origin = rect.center() - vec2(8. * unit, 8. * unit);
    let at = |x: f32, y: f32| origin + vec2(x * unit, y * unit);
    let stroke = Stroke::new((1.5 * unit).max(1.2), color);
    let line = |points: &[(f32, f32)]| {
        painter.add(Shape::line(
            points.iter().map(|&(x, y)| at(x, y)).collect(),
            stroke,
        ));
    };
    let closed = |points: &[(f32, f32)]| {
        painter.add(Shape::closed_line(
            points.iter().map(|&(x, y)| at(x, y)).collect(),
            stroke,
        ));
    };
    match icon {
        Icon::Snapshots => {
            painter.rect_stroke(
                Rect::from_min_max(at(2., 3.), at(14., 13.)),
                2. * unit,
                stroke,
                egui::StrokeKind::Middle,
            );
            line(&[(4.5, 10.), (7., 7.5), (9., 9.), (11.5, 6.)]);
        }
        Icon::Benchmarks => {
            for y in [4., 8., 12.] {
                painter.circle_filled(at(3.5, y), 1.2 * unit, color);
                line(&[(6.5, y), (13.5, y)]);
            }
        }
        Icon::Schedule => {
            painter.circle_stroke(at(8., 8.), 5.8 * unit, stroke);
            line(&[(8., 4.8), (8., 8.), (10.4, 9.4)]);
        }
        Icon::Document => {
            closed(&[(4., 2.), (9.5, 2.), (12.5, 5.), (12.5, 14.), (4., 14.)]);
            line(&[(6.5, 8.), (10., 8.)]);
            line(&[(6.5, 11.), (10., 11.)]);
        }
        Icon::Plus => {
            line(&[(8., 3.5), (8., 12.5)]);
            line(&[(3.5, 8.), (12.5, 8.)]);
        }
        Icon::Check => line(&[(3.8, 8.4), (6.8, 11.4), (12.4, 4.8)]),
        Icon::Cross => {
            line(&[(4.5, 4.5), (11.5, 11.5)]);
            line(&[(11.5, 4.5), (4.5, 11.5)]);
        }
        Icon::Down => {
            line(&[(8., 3.5), (8., 12.)]);
            line(&[(4.5, 8.5), (8., 12.2), (11.5, 8.5)]);
        }
        Icon::Up => {
            line(&[(8., 12.5), (8., 4.)]);
            line(&[(4.5, 7.5), (8., 3.8), (11.5, 7.5)]);
        }
        Icon::Equal => {
            line(&[(4.5, 6.2), (11.5, 6.2)]);
            line(&[(4.5, 9.8), (11.5, 9.8)]);
        }
        Icon::Dash => line(&[(4.5, 8.), (11.5, 8.)]),
        Icon::Warning => {
            closed(&[(8., 2.6), (14., 13.), (2., 13.)]);
            line(&[(8., 6.6), (8., 9.4)]);
            painter.circle_filled(at(8., 11.2), 0.9 * unit, color);
        }
        Icon::Info => {
            painter.circle_stroke(at(8., 8.), 5.8 * unit, stroke);
            line(&[(8., 7.4), (8., 11.2)]);
            painter.circle_filled(at(8., 5.2), 0.9 * unit, color);
        }
        Icon::Baseline => closed(&[
            (4.8, 2.5),
            (11.2, 2.5),
            (11.2, 13.5),
            (8., 10.6),
            (4.8, 13.5),
        ]),
        Icon::Folder => closed(&[
            (2., 4.5),
            (6.2, 4.5),
            (7.8, 6.2),
            (14., 6.2),
            (14., 12.8),
            (2., 12.8),
        ]),
        Icon::Tools => {
            for (y, knob) in [(5., 10.5), (11., 5.5)] {
                line(&[(2.5, y), (13.5, y)]);
                painter.circle_filled(at(knob, y), 2. * unit, color);
            }
        }
        Icon::Back => line(&[(9.8, 3.8), (5.6, 8.), (9.8, 12.2)]),
        Icon::Forward => {
            line(&[(3., 8.), (12.6, 8.)]);
            line(&[(9.2, 4.6), (12.8, 8.), (9.2, 11.4)]);
        }
    }
}

/// Allocate a square and paint an icon in it.
pub fn icon(ui: &mut Ui, icon: Icon, side: f32, color: Color32) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(side, side), Sense::hover());
    if ui.is_rect_visible(rect) {
        paint(ui.painter(), rect, icon, color);
    }
    response
}

/// A disclosure arrow that turns from right to down as `openness` goes 0 to 1.
pub fn chevron(painter: &Painter, center: Pos2, openness: f32, color: Color32) {
    let rotation = egui::emath::Rot2::from_angle(openness * std::f32::consts::FRAC_PI_2);
    let points = [vec2(-1.8, -3.6), vec2(1.8, 0.), vec2(-1.8, 3.6)]
        .into_iter()
        .map(|p| center + rotation * p)
        .collect();
    painter.add(Shape::line(points, Stroke::new(1.5, color)));
}
