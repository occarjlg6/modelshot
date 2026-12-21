//! The brand mark, the welcome illustration and the score history chart.
use crate::style::*;
use eframe::egui::{self, Color32, FontId, RichText, Sense, Shape, Stroke, Ui, pos2, vec2};
use modelshot_engine::storage::{Entry, utc};

const MINT: Color32 = Color32::from_rgb(191, 234, 216);
const DEEP: Color32 = Color32::from_rgb(19, 46, 45);

/// The application mark, matching the packaged icon.
pub fn logo(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(26., 26.), Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, 7, MINT);
    let path = [(6.5, 18.5), (6.5, 8.), (13., 15.), (19.5, 8.), (19.5, 18.5)]
        .into_iter()
        .map(|(x, y)| r.min + vec2(x, y))
        .collect();
    p.add(Shape::line(path, Stroke::new(2.6_f32, DEEP)));
}

/// Two sheets illustrate a repeated measurement, without fabricated scores.
pub fn snapshot_mark(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(150., 104.), Sense::hover());
    let p = ui.painter();
    let at = |x: f32, y: f32| r.min + vec2(x, y);
    let sheet = |x, y| egui::Rect::from_min_size(at(x, y), vec2(84., 66.));
    p.rect(
        sheet(20., 6.),
        9,
        ACCENT_SOFT,
        Stroke::new(1.5_f32, LINE_STRONG),
        egui::StrokeKind::Inside,
    );
    p.rect(
        sheet(42., 26.),
        9,
        SURFACE,
        Stroke::new(1.5_f32, ACCENT),
        egui::StrokeKind::Inside,
    );
    for (x, w) in [(54., 24.), (83., 12.)] {
        p.rect_filled(
            egui::Rect::from_min_size(at(x, 38.), vec2(w, 4.)),
            2,
            ACCENT_SOFT,
        );
    }
    let points = [at(55., 78.), at(71., 64.), at(86., 71.), at(112., 52.)];
    p.add(Shape::line(points.to_vec(), Stroke::new(2.2_f32, ACCENT)));
    for point in points {
        p.circle_filled(point, 3.2, ACCENT);
    }
}

/// Scores of comparable runs over time. Replay is a solid line with filled
/// points. Fresh is dashed with hollow points, so the two tracks differ by
/// shape as well as by tone.
pub fn trend_chart(ui: &mut Ui, values: &[&Entry]) {
    if values.len() < 2 {
        return;
    }
    let fresh_tone = SECONDARY;
    ui.horizontal_wrapped(|ui| {
        heading(ui, "Score history");
        ui.label(
            RichText::new(format!(
                "{} comparable runs of {}",
                values.len(),
                values[values.len() - 1].model
            ))
            .size(13.)
            .color(MUTED),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            for (name, color, solid) in [("Fresh", fresh_tone, false), ("Replay", ACCENT, true)] {
                ui.label(RichText::new(name).size(size::SMALL).color(SECONDARY));
                let (key, _) = ui.allocate_exact_size(vec2(26., 12.), Sense::hover());
                let (a, b) = (key.left_center(), key.right_center());
                if solid {
                    ui.painter()
                        .line_segment([a, b], Stroke::new(2.0_f32, color));
                    ui.painter().circle_filled(key.center(), 3.5, color);
                } else {
                    ui.painter().extend(Shape::dashed_line(
                        &[a, b],
                        Stroke::new(1.5_f32, color),
                        4.,
                        3.,
                    ));
                    ui.painter().circle_filled(key.center(), 3.5, SURFACE);
                    ui.painter()
                        .circle_stroke(key.center(), 3., Stroke::new(1.5_f32, color));
                }
                ui.add_space(space::S);
            }
        });
    });
    let (r, hover) = ui.allocate_exact_size(vec2(ui.available_width(), 132.), Sense::hover());
    let p = ui.painter();
    let (left, right) = (r.left() + 44., r.right() - 12.);
    let x = |i: usize| left + (right - left) * (i as f32) / (values.len() - 1) as f32;
    let y = |score: f32| r.bottom() - 22. - score * (r.height() - 34.);
    for tick in [0, 50, 100] {
        let level = y(tick as f32 / 100.);
        p.line_segment(
            [pos2(left - 6., level), pos2(right + 6., level)],
            Stroke::new(1.0_f32, LINE),
        );
        p.text(
            pos2(r.left(), level),
            egui::Align2::LEFT_CENTER,
            format!("{tick}%"),
            FontId::proportional(11.5),
            MUTED,
        );
    }
    for (index, align) in [
        (0, egui::Align2::LEFT_BOTTOM),
        (values.len() - 1, egui::Align2::RIGHT_BOTTOM),
    ] {
        p.text(
            pos2(x(index), r.bottom()),
            align,
            when(values[index].time_ms),
            FontId::proportional(11.5),
            MUTED,
        );
    }
    for replay in [false, true] {
        let color = if replay { ACCENT } else { fresh_tone };
        let mut previous = None;
        for (i, entry) in values.iter().enumerate() {
            let Some(score) = (if replay { entry.replay } else { entry.fresh }) else {
                previous = None;
                continue;
            };
            let point = pos2(x(i), y(score as f32));
            if let Some(last) = previous {
                if replay {
                    p.line_segment([last, point], Stroke::new(2.0_f32, color));
                } else {
                    p.extend(Shape::dashed_line(
                        &[last, point],
                        Stroke::new(1.5_f32, color),
                        5.,
                        4.,
                    ));
                }
            }
            previous = Some(point);
        }
        for (i, entry) in values.iter().enumerate() {
            if let Some(score) = if replay { entry.replay } else { entry.fresh } {
                let point = pos2(x(i), y(score as f32));
                if replay {
                    p.circle_filled(point, 4., color);
                } else {
                    p.circle_filled(point, 3.5, SURFACE);
                    p.circle_stroke(point, 3., Stroke::new(1.5_f32, color));
                }
            }
        }
    }
    if let Some(pointer) = hover.hover_pos() {
        let step = (right - left) / (values.len() - 1) as f32;
        let index = ((pointer.x - left) / step).round().max(0.) as usize;
        if let Some(entry) = values.get(index) {
            p.line_segment(
                [pos2(x(index), y(1.)), pos2(x(index), y(0.))],
                Stroke::new(1.0_f32, LINE_STRONG),
            );
            hover.on_hover_text(format!(
                "{}\nReplay {} ({})\nFresh {} ({})",
                utc(entry.time_ms),
                pct(entry.replay),
                entry.replay_coverage.label(),
                pct(entry.fresh),
                entry.fresh_coverage.label()
            ));
        }
    }
}
