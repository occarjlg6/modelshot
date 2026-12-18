use eframe::egui::{self, Color32, FontId, RichText, Stroke, Ui, vec2};
use modelshot_engine::storage::Entry;

pub const INK: Color32 = Color32::from_rgb(25, 46, 46);
pub const MUTED: Color32 = Color32::from_rgb(83, 103, 101);
pub const ACCENT: Color32 = Color32::from_rgb(20, 98, 86);
pub const DARK: Color32 = Color32::from_rgb(19, 46, 45);
pub const MINT: Color32 = Color32::from_rgb(191, 234, 216);
pub const BAD: Color32 = Color32::from_rgb(173, 57, 44);
pub const BG: Color32 = Color32::from_rgb(246, 248, 246);
pub const SOFT: Color32 = Color32::from_rgb(227, 243, 235);
pub const LINE: Color32 = Color32::from_rgb(218, 227, 221);
pub const WHITE: Color32 = Color32::WHITE;

pub fn install(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::light();
    visuals.override_text_color = Some(INK);
    visuals.hyperlink_color = ACCENT;
    visuals.widgets.active.corner_radius = 6.into();
    visuals.widgets.open.corner_radius = 6.into();
    visuals.panel_fill = BG;
    visuals.window_fill = WHITE;
    visuals.faint_bg_color = BG;
    visuals.extreme_bg_color = WHITE;
    visuals.selection.bg_fill = MINT;
    visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT);
    visuals.widgets.inactive.weak_bg_fill = WHITE;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, LINE);
    visuals.widgets.hovered.weak_bg_fill = MINT;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    visuals.widgets.hovered.expansion = 0.;
    visuals.widgets.inactive.corner_radius = 6.into();
    visuals.widgets.hovered.corner_radius = 6.into();
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, LINE);
    ctx.set_visuals(visuals);
    ctx.global_style_mut(|s| {
        s.spacing.item_spacing = vec2(10., 12.);
        s.spacing.button_padding = vec2(12., 8.);
        s.spacing.interact_size.y = 34.;
        s.spacing.combo_width = 140.;
        s.text_styles
            .insert(egui::TextStyle::Body, FontId::proportional(15.));
        s.text_styles
            .insert(egui::TextStyle::Button, FontId::proportional(14.5));
        s.text_styles
            .insert(egui::TextStyle::Small, FontId::proportional(12.5));
        s.text_styles
            .insert(egui::TextStyle::Monospace, FontId::monospace(13.));
    });
}

pub fn panel(ui: &mut Ui, contents: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(WHITE)
        .stroke(Stroke::new(1.0_f32, LINE))
        .corner_radius(12)
        .inner_margin(21)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            contents(ui);
        });
}

pub fn sub(ui: &mut Ui, text: impl Into<String>) {
    ui.label(RichText::new(text).size(18.).strong().color(INK));
}

pub fn hint(ui: &mut Ui, text: impl Into<String>) {
    ui.label(RichText::new(text).color(MUTED).size(14.));
}

pub fn primary(ui: &mut Ui, text: &str) -> bool {
    ui.add(
        egui::Button::new(RichText::new(text).strong().color(WHITE))
            .fill(ACCENT)
            .corner_radius(7)
            .min_size(vec2(90., 36.)),
    )
    .clicked()
}

pub fn label(ui: &mut Ui, text: impl Into<String>) {
    ui.label(RichText::new(text).color(MUTED).small().strong());
}

pub fn pct(score: Option<f64>) -> String {
    score.map_or_else(|| "—".into(), |x| format!("{:.1}%", x * 100.))
}

pub fn title(ui: &mut Ui, text: impl Into<String>) {
    ui.label(RichText::new(text).size(28.).strong().color(INK));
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

pub fn badge(ui: &mut Ui, text: &str, warning: bool) {
    let (fg, bg) = if warning {
        (BAD, Color32::from_rgb(255, 235, 230))
    } else {
        (ACCENT, SOFT)
    };
    egui::Frame::new()
        .fill(bg)
        .corner_radius(5)
        .inner_margin(egui::Margin::symmetric(8, 4))
        .show(ui, |ui| {
            ui.label(RichText::new(text).color(fg).size(12.).strong());
        });
}

pub fn nav(ui: &mut Ui, text: &str, selected: bool) -> bool {
    ui.add(
        egui::Button::new(
            RichText::new(text)
                .size(15.)
                .color(if selected { DARK } else { WHITE }),
        )
        .fill(if selected { MINT } else { DARK })
        .stroke(Stroke::NONE)
        .corner_radius(7),
    )
    .clicked()
}

// The two sheets illustrate a repeated measurement, without fabricated scores.
pub fn snapshot_mark(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(180., 124.), egui::Sense::hover());
    let p = ui.painter();
    let at = |x, y| r.min + vec2(x, y);
    let box_at = |x, y, w, h| egui::Rect::from_min_size(at(x, y), vec2(w, h));
    p.circle_filled(at(89., 60.), 60., SOFT);
    p.rect_filled(box_at(32., 13., 96., 77.), 10, MINT);
    p.rect_stroke(
        box_at(32., 13., 96., 77.),
        10,
        Stroke::new(1.5, ACCENT),
        egui::StrokeKind::Inside,
    );
    p.rect_filled(box_at(51., 31., 96., 77.), 10, WHITE);
    p.rect_stroke(
        box_at(51., 31., 96., 77.),
        10,
        Stroke::new(2., DARK),
        egui::StrokeKind::Inside,
    );
    for (x, w) in [(65., 27.), (97., 12.)] {
        p.rect_filled(box_at(x, 45., w, 4.), 2, MINT);
    }
    let pts = [at(66., 88.), at(84., 73.), at(101., 80.), at(129., 59.)];
    p.add(egui::Shape::line(pts.to_vec(), Stroke::new(3., ACCENT)));
    for pt in pts {
        p.circle_filled(pt, 3.8, ACCENT);
    }
    p.circle_filled(at(146., 99.), 17., ACCENT);
    p.add(egui::Shape::line(
        vec![at(138., 99.), at(144., 105.), at(154., 93.)],
        Stroke::new(2.6, WHITE),
    ));
}

pub fn logo(ui: &mut Ui) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(32., 32.), egui::Sense::hover());
        let p = ui.painter();
        p.rect_filled(r, 8, MINT);
        let path = [(7., 23.), (7., 9.), (16., 19.), (25., 9.), (25., 23.)]
            .into_iter()
            .map(|(x, y)| r.min + vec2(x, y))
            .collect();
        p.add(egui::Shape::line(path, Stroke::new(3.0_f32, DARK)));
        ui.label(RichText::new("Modelshot").color(WHITE).size(21.).strong());
    });
}

pub fn trend_chart(ui: &mut Ui, values: &[&Entry]) {
    if values.len() < 2 {
        return;
    }
    ui.horizontal(|ui| {
        sub(ui, "Score history");
        ui.label(RichText::new("Replay").color(ACCENT).strong());
        ui.label(RichText::new("Fresh (dashed)").color(BAD).strong());
        hint(ui, format!("{} comparable runs", values.len()));
    });
    let (r, hover) = ui.allocate_exact_size(vec2(ui.available_width(), 150.), egui::Sense::hover());
    let p = ui.painter();
    let x = |i: usize| r.left() + 40. + (r.width() - 55.) * (i as f32) / (values.len() - 1) as f32;
    let y = |score: f32| r.bottom() - 10. - score * 130.;
    for i in [0, 50, 100] {
        let bottom = y(i as f32 / 100.);
        p.line_segment(
            [egui::pos2(x(0), bottom), egui::pos2(r.right(), bottom)],
            Stroke::new(1.0_f32, LINE),
        );
        p.text(
            egui::pos2(r.left(), bottom),
            egui::Align2::LEFT_CENTER,
            format!("{i}%"),
            FontId::proportional(12.),
            MUTED,
        );
    }
    for (replay, color) in [(true, ACCENT), (false, BAD)] {
        let mut prev = None;
        for (i, v) in values.iter().enumerate() {
            let score = if replay { v.replay } else { v.fresh };
            if let Some(score) = score {
                let next = egui::pos2(x(i), y(score as f32));
                if let Some(last) = prev {
                    if replay {
                        p.line_segment([last, next], Stroke::new(2.0_f32, color));
                    } else {
                        p.extend(egui::Shape::dashed_line(
                            &[last, next],
                            Stroke::new(2.0_f32, color),
                            6.,
                            5.,
                        ));
                    }
                }
                p.circle_filled(next, if replay { 5. } else { 2.8 }, color);
                prev = Some(next);
            } else {
                prev = None;
            }
        }
    }
    if let Some(pos) = hover.hover_pos() {
        let index =
            ((pos.x - x(0)) / (r.width() - 55.) * (values.len() - 1) as f32).round() as usize;
        if let Some(v) = values.get(index) {
            hover.on_hover_text(format!(
                "{}    Replay {} ({}) · Fresh {} ({})",
                modelshot_engine::storage::utc(v.time_ms),
                pct(v.replay),
                v.replay_coverage.label(),
                pct(v.fresh),
                v.fresh_coverage.label()
            ));
        }
    }
}
