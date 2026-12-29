//! Small line icons painted directly with the egui painter.
//!
//! Drawing them as vectors keeps them crisp at every display scale and
//! avoids depending on glyph coverage of the bundled fonts. Each icon is
//! designed on a 16 by 16 grid.
use eframe::egui::{
    self, Color32, Mesh, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, vec2,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    Snapshots,
    Benchmarks,
    Schedule,
    Market,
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
    BaselineSet,
    Folder,
    Tools,
    Settings,
    Back,
    Previous,
    Forward,
    Search,
    Copy,
    Compare,
    Export,
    Share,
    Recheck,
    Cloud,
    Key,
    Lock,
    Computer,
    Simulation,
    Sheet,
    Close,
    Theme,
    Format,
    Help,
    Manual,
    Widen,
    Narrow,
    Sidebar,
    Star,
    StarSet,
    Delete,
}

pub fn paint(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let unit = rect.width().min(rect.height()) / 16.;
    let origin = rect.center() - vec2(8. * unit, 8. * unit);
    let at = |x: f32, y: f32| origin + vec2(x * unit, y * unit);
    let stroke = Stroke::new((1.45 * unit).max(1.15), color);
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
    let frame = |x: f32, y: f32, right: f32, bottom: f32, radius: f32| {
        painter.rect_stroke(
            Rect::from_min_max(at(x, y), at(right, bottom)),
            radius * unit,
            stroke,
            egui::StrokeKind::Middle,
        );
    };
    let dot = |x: f32, y: f32, radius: f32| {
        painter.circle_filled(at(x, y), radius * unit, color);
    };
    // An arc through `steps` points, for the parts a polygon cannot suggest.
    let arc = |x: f32, y: f32, radius: f32, from: f32, to: f32| {
        const STEPS: usize = 18;
        painter.add(Shape::line(
            (0..=STEPS)
                .map(|i| {
                    let turn = from + (to - from) * i as f32 / STEPS as f32;
                    let angle = turn * std::f32::consts::TAU;
                    at(x + radius * angle.cos(), y + radius * angle.sin())
                })
                .collect(),
            stroke,
        ));
    };
    match icon {
        Icon::Snapshots => {
            frame(2., 3., 14., 13., 2.4);
            line(&[(4.6, 10.), (7., 7.4), (9., 9.), (11.4, 6.)]);
        }
        Icon::Benchmarks => {
            for y in [4., 8., 12.] {
                dot(3.4, y, 1.15);
                line(&[(6.4, y), (13.6, y)]);
            }
        }
        Icon::Schedule => {
            painter.circle_stroke(at(8., 8.), 5.8 * unit, stroke);
            line(&[(8., 4.8), (8., 8.), (10.4, 9.4)]);
        }
        Icon::Market => {
            // An awning over a door.
            closed(&[(3.4, 2.8), (12.6, 2.8), (14.2, 6.6), (1.8, 6.6)]);
            line(&[(3.2, 6.6), (3.2, 13.2), (12.8, 13.2), (12.8, 6.6)]);
            line(&[(6.3, 13.2), (6.3, 9.6), (9.7, 9.6), (9.7, 13.2)]);
        }
        Icon::Plus => {
            line(&[(8., 3.4), (8., 12.6)]);
            line(&[(3.4, 8.), (12.6, 8.)]);
        }
        Icon::Check => line(&[(3.6, 8.4), (6.6, 11.4), (12.6, 4.8)]),
        Icon::Cross => {
            line(&[(4.6, 4.6), (11.4, 11.4)]);
            line(&[(11.4, 4.6), (4.6, 11.4)]);
        }
        Icon::Down => {
            line(&[(8., 3.4), (8., 12.2)]);
            line(&[(4.4, 8.6), (8., 12.3), (11.6, 8.6)]);
        }
        Icon::Up => {
            line(&[(8., 12.6), (8., 3.8)]);
            line(&[(4.4, 7.4), (8., 3.7), (11.6, 7.4)]);
        }
        Icon::Equal => {
            line(&[(4.4, 6.2), (11.6, 6.2)]);
            line(&[(4.4, 9.8), (11.6, 9.8)]);
        }
        Icon::Dash => line(&[(4.4, 8.), (11.6, 8.)]),
        Icon::Warning => {
            closed(&[(8., 2.4), (14.2, 13.2), (1.8, 13.2)]);
            line(&[(8., 6.6), (8., 9.4)]);
            dot(8., 11.3, 0.85);
        }
        Icon::Info => {
            painter.circle_stroke(at(8., 8.), 5.8 * unit, stroke);
            line(&[(8., 7.4), (8., 11.2)]);
            dot(8., 5.1, 0.9);
        }
        Icon::Baseline | Icon::BaselineSet => {
            let outline = [
                (4.4, 2.4),
                (11.6, 2.4),
                (11.6, 13.6),
                (8., 10.8),
                (4.4, 13.6),
            ];
            if icon == Icon::BaselineSet {
                // Two convex halves, because the notch makes the shape concave.
                for half in [
                    [outline[0], (8., 2.4), outline[3], outline[4]],
                    [(8., 2.4), outline[1], outline[2], outline[3]],
                ] {
                    painter.add(Shape::convex_polygon(
                        half.iter().map(|&(x, y)| at(x, y)).collect(),
                        color,
                        Stroke::NONE,
                    ));
                }
            }
            closed(&outline);
        }
        Icon::Folder => closed(&[
            (2., 3.8),
            (6., 3.8),
            (7.6, 5.6),
            (14., 5.6),
            (14., 12.8),
            (2., 12.8),
        ]),
        Icon::Tools => {
            for (y, knob) in [(5., 10.5), (11., 5.5)] {
                line(&[(2.4, y), (13.6, y)]);
                dot(knob, y, 2.);
            }
        }
        Icon::Settings => {
            // A gear: a ring with eight teeth around an open middle.
            painter.circle_stroke(at(8., 8.), 4.3 * unit, stroke);
            painter.circle_stroke(at(8., 8.), 1.7 * unit, stroke);
            for i in 0..8 {
                let angle = i as f32 / 8. * std::f32::consts::TAU;
                let (x, y) = (angle.cos(), angle.sin());
                line(&[(8. + 4.4 * x, 8. + 4.4 * y), (8. + 6.4 * x, 8. + 6.4 * y)]);
            }
        }
        Icon::Back => line(&[(9.8, 3.8), (5.6, 8.), (9.8, 12.2)]),
        Icon::Previous => {
            line(&[(13.2, 8.), (3.2, 8.)]);
            line(&[(6.8, 4.4), (3.1, 8.), (6.8, 11.6)]);
        }
        Icon::Forward => {
            line(&[(2.8, 8.), (12.8, 8.)]);
            line(&[(9.2, 4.4), (12.9, 8.), (9.2, 11.6)]);
        }
        Icon::Search => {
            painter.circle_stroke(at(7., 7.), 4.3 * unit, stroke);
            line(&[(10.2, 10.2), (13.6, 13.6)]);
        }
        Icon::Copy => {
            frame(5.4, 5.4, 13.4, 13.4, 1.8);
            line(&[
                (3.6, 10.6),
                (2.6, 10.6),
                (2.6, 2.6),
                (10.6, 2.6),
                (10.6, 3.6),
            ]);
        }
        Icon::Compare => {
            line(&[(2.6, 5.4), (13., 5.4)]);
            line(&[(10.2, 2.6), (13.1, 5.4), (10.2, 8.2)]);
            line(&[(13.4, 10.6), (3., 10.6)]);
            line(&[(5.8, 7.8), (2.9, 10.6), (5.8, 13.4)]);
        }
        Icon::Export => {
            line(&[(8., 10.2), (8., 2.6)]);
            line(&[(5., 5.4), (8., 2.4), (11., 5.4)]);
            line(&[(3., 9.4), (3., 13.4), (13., 13.4), (13., 9.4)]);
        }
        Icon::Share => {
            // One point that reaches two others.
            line(&[(4., 8.), (12., 3.6)]);
            line(&[(4., 8.), (12., 12.4)]);
            for (x, y) in [(4., 8.), (12., 3.6), (12., 12.4)] {
                dot(x, y, 2.1);
            }
        }
        Icon::Recheck => {
            arc(8., 8., 5.3, -0.06, 0.7);
            line(&[(13.6, 3.2), (13.3, 6.7), (9.8, 6.4)]);
        }
        Icon::Cloud => {
            arc(5.2, 9.4, 3., 0.25, 0.7);
            arc(8.6, 7., 3.6, 0.56, 0.97);
            arc(11.4, 9.8, 2.6, -0.2, 0.25);
            line(&[(5.2, 12.4), (11.4, 12.4)]);
        }
        Icon::Key => {
            painter.circle_stroke(at(5.3, 10.7), 3. * unit, stroke);
            line(&[(7.5, 8.5), (13.2, 2.8)]);
            line(&[(10.4, 5.6), (12.6, 7.8)]);
        }
        Icon::Lock => {
            frame(3.4, 7.2, 12.6, 13.6, 1.6);
            arc(8., 7., 2.9, 0.5, 1.);
        }
        Icon::Computer => {
            frame(2.2, 3., 13.8, 10.8, 1.6);
            line(&[(5.2, 13.4), (10.8, 13.4)]);
        }
        Icon::Simulation => {
            closed(&[
                (6.2, 2.4),
                (9.8, 2.4),
                (9.8, 6.4),
                (13.2, 13.4),
                (2.8, 13.4),
                (6.2, 6.4),
            ]);
            line(&[(4.8, 10.), (11.2, 10.)]);
        }
        Icon::Sheet => {
            closed(&[
                (3.6, 2.2),
                (9.2, 2.2),
                (12.4, 5.4),
                (12.4, 13.8),
                (3.6, 13.8),
            ]);
            line(&[(6., 8.), (10., 8.)]);
            line(&[(6., 10.8), (10., 10.8)]);
        }
        Icon::Delete => {
            line(&[(2.8, 4.4), (13.2, 4.4)]);
            line(&[(6., 4.2), (6.4, 2.4), (9.6, 2.4), (10., 4.2)]);
            line(&[(4.1, 4.6), (4.8, 13.6), (11.2, 13.6), (11.9, 4.6)]);
            line(&[(6.7, 7.2), (6.9, 11.)]);
            line(&[(9.3, 7.2), (9.1, 11.)]);
        }
        Icon::Close => {
            line(&[(4., 4.), (12., 12.)]);
            line(&[(12., 4.), (4., 12.)]);
        }
        Icon::Theme => {
            painter.circle_stroke(at(8., 8.), 5.6 * unit, stroke);
            let half = (0..=16)
                .map(|i| {
                    let angle = (0.25 + 0.5 * i as f32 / 16.) * std::f32::consts::TAU;
                    at(8. + 5.6 * angle.cos(), 8. + 5.6 * angle.sin())
                })
                .collect();
            painter.add(Shape::convex_polygon(half, color, Stroke::NONE));
        }
        Icon::Star | Icon::StarSet => {
            // Ten points, by turns far from the middle and near it.
            let outline: [(f32, f32); 10] = std::array::from_fn(|i| {
                let angle = i as f32 / 10. * std::f32::consts::TAU;
                let radius = if i.is_multiple_of(2) { 6.4 } else { 2.9 };
                (8. + radius * angle.sin(), 8.4 - radius * angle.cos())
            });
            if icon == Icon::StarSet {
                // Triangles around the middle, because the star is concave.
                // Pieces with soft edges would leave light seams between them.
                let mut star = Mesh::default();
                star.colored_vertex(at(8., 8.4), color);
                for (i, (x, y)) in outline.into_iter().enumerate() {
                    star.colored_vertex(at(x, y), color);
                    star.add_triangle(0, i as u32 + 1, (i as u32 + 1) % 10 + 1);
                }
                painter.add(star);
            }
            closed(&outline);
        }
        Icon::Format => {
            line(&[(3., 4.), (13., 4.)]);
            line(&[(3., 8.), (9.4, 8.)]);
            line(&[(3., 12.), (11.4, 12.)]);
        }
        Icon::Help => {
            painter.circle_stroke(at(8., 8.), 6.4 * unit, stroke);
            question(painter, rect, color);
        }
        Icon::Manual => {
            // An open book: two pages that meet in the middle.
            line(&[(8., 4.6), (8., 13.2)]);
            closed(&[
                (8., 4.6),
                (6.2, 3.4),
                (2., 3.4),
                (2., 11.8),
                (6.2, 11.8),
                (8., 13.2),
                (9.8, 11.8),
                (14., 11.8),
                (14., 3.4),
                (9.8, 3.4),
            ]);
        }
        Icon::Widen => {
            line(&[(9.6, 2.8), (13.2, 2.8), (13.2, 6.4)]);
            line(&[(13., 3.), (9.2, 6.8)]);
            line(&[(6.4, 13.2), (2.8, 13.2), (2.8, 9.6)]);
            line(&[(3., 13.), (6.8, 9.2)]);
        }
        Icon::Narrow => {
            frame(2., 3., 14., 13., 2.);
            line(&[(9.4, 3.), (9.4, 13.)]);
        }
        Icon::Sidebar => {
            frame(2., 3., 14., 13., 2.);
            line(&[(6.4, 3.), (6.4, 13.)]);
        }
    }
}

/// The question mark of a help sign, without its circle.
pub fn question(painter: &Painter, rect: Rect, color: Color32) {
    let unit = rect.width().min(rect.height()) / 16.;
    let origin = rect.center() - vec2(8. * unit, 8. * unit);
    let at = |x: f32, y: f32| origin + vec2(x * unit, y * unit);
    let stroke = Stroke::new((1.45 * unit).max(1.15), color);
    const STEPS: usize = 12;
    // The hook runs over the top and bends in to the stem.
    let mut hook: Vec<Pos2> = (0..=STEPS)
        .map(|i| {
            let turn = 0.5 + 0.62 * i as f32 / STEPS as f32;
            let angle = turn * std::f32::consts::TAU;
            at(8. + 2.1 * angle.cos(), 6.3 + 2.1 * angle.sin())
        })
        .collect();
    hook.push(at(8., 8.7));
    hook.push(at(8., 9.5));
    painter.add(Shape::line(hook, stroke));
    painter.circle_filled(at(8., 11.6), 0.95 * unit, color);
}

/// Allocate a square and paint an icon in it.
pub fn icon(ui: &mut Ui, icon: Icon, side: f32, color: Color32) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(side, side), Sense::hover());
    if ui.is_rect_visible(rect) {
        paint(ui.painter(), rect, icon, color);
    }
    response
}

/// Paint an icon centered on a point.
pub fn paint_at(painter: &Painter, center: Pos2, side: f32, icon: Icon, color: Color32) {
    paint(
        painter,
        Rect::from_center_size(center, vec2(side, side)),
        icon,
        color,
    );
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
