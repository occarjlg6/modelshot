//! The settings of the interface. Every control changes a value of
//! `App::interface`. The window applies it at once and keeps it, see `window`.
//!
//! What a capture uses belongs to its form, and permissions are never a
//! setting: they are given again for every run.
use super::*;
use crate::icons::Icon;
use crate::shell::{Edges, page_bar, scroll_page};
use eframe::egui::{self, Ui};
use modelshot_engine::interface::{Sidebar, Theme};

const WIDTH: f32 = 720.;

/// Light, dark or whatever the system uses. Also in the Tools menu.
pub(super) fn theme(ui: &mut Ui, value: &mut Theme) {
    segmented(
        ui,
        value,
        &[
            (Theme::System, "System".into()),
            (Theme::Light, "Light".into()),
            (Theme::Dark, "Dark".into()),
        ],
    );
}

impl App {
    pub(super) fn settings_page(&mut self, ui: &mut Ui) {
        let mut reset = false;
        page_bar(
            ui,
            Edges::column(ui, WIDTH),
            |ui| {
                titled(ui, "Settings", Topic::Settings);
                small(ui, "Saved as you change them");
            },
            |ui| {
                reset = secondary(ui, "Restore defaults")
                    .about(ui, Topic::RestoreDefaults)
                    .clicked();
            },
        );
        if reset {
            self.interface.reset();
            self.status = Some(("The interface is back to its defaults.".into(), false));
        }
        scroll_page(ui, "settings", WIDTH, |ui| {
            ui.spacing_mut().item_spacing.y = space::S;
            if let Some(problem) = &self.window.problem {
                callout(
                    ui,
                    Tone::Bad,
                    &format!(
                        "These settings last until you close Modelshot. They could not be saved: {problem}"
                    ),
                );
            }
            self.appearance(ui);
            self.opening(ui);
            self.getting_started(ui);
            self.files(ui);
        });
    }

    fn appearance(&mut self, ui: &mut Ui) {
        heading(ui, "Appearance");
        let size = self.text_size();
        let interface = &mut self.interface;
        card(ui, |ui| {
            setting(
                ui,
                ("Text size", Topic::TextSize),
                "Or hold Ctrl and turn the mouse wheel, on any page.",
                |ui| text_size(ui, &mut interface.text_size, size),
            );
            setting_divider(ui);
            setting(
                ui,
                ("Theme", Topic::Theme),
                if cfg!(target_os = "linux") {
                    // The toolkit does not report the setting there.
                    "On Linux, System is always the light theme."
                } else {
                    "System follows the light or dark setting of your computer."
                },
                |ui| theme(ui, &mut interface.theme),
            );
            setting_divider(ui);
            setting(
                ui,
                ("Sidebar", Topic::Sidebar),
                "Automatic shows the names while the window has room for them.",
                |ui| {
                    segmented(
                        ui,
                        &mut interface.sidebar,
                        &[
                            (Sidebar::Automatic, "Automatic".into()),
                            (Sidebar::Compact, "Icons only".into()),
                        ],
                    );
                },
            );
            setting_divider(ui);
            setting(
                ui,
                ("Reduce motion", Topic::Motion),
                "Controls change at once, without fading or sliding.",
                |ui| {
                    switch(ui, "Reduce motion", &mut interface.reduce_motion);
                },
            );
        });
    }

    fn opening(&mut self, ui: &mut Ui) {
        section(ui, "When Modelshot opens");
        let interface = &mut self.interface;
        card(ui, |ui| {
            setting(
                ui,
                ("First page", Topic::FirstPage),
                "Where you usually start.",
                |ui| {
                    segmented(
                        ui,
                        &mut interface.start,
                        &[
                            (Start::Snapshots, "Snapshots".into()),
                            (Start::New, "New snapshot".into()),
                            (Start::Benchmarks, "Benchmarks".into()),
                        ],
                    );
                },
            );
            setting_divider(ui);
            setting(
                ui,
                ("Remember the window", Topic::KeepWindow),
                "Open with the size the window had when you closed it.",
                |ui| {
                    let mut remember = !interface.forget_window;
                    switch(ui, "Remember the window", &mut remember);
                    interface.forget_window = !remember;
                },
            );
        });
    }

    fn getting_started(&mut self, ui: &mut Ui) {
        section(ui, "Getting started");
        let mut tour = false;
        let interface = &mut self.interface;
        card(ui, |ui| {
            setting(
                ui,
                ("Tour", Topic::Tour),
                "One minute, on a simulated example.",
                |ui| tour = secondary(ui, "Take the tour").clicked(),
            );
            setting_divider(ui);
            setting(
                ui,
                ("First steps", Topic::FirstSteps),
                "A short list on Snapshots, up to the fifth snapshot.",
                |ui| {
                    let mut show = !interface.steps_hidden;
                    switch(ui, "First steps", &mut show);
                    interface.steps_hidden = !show;
                },
            );
        });
        if tour {
            self.action = Some(Action::Tour);
        }
    }

    fn files(&mut self, ui: &mut Ui) {
        section(ui, "Your files");
        let mut copied = false;
        let folder = self.home.0.display().to_string();
        card(ui, |ui| {
            setting(
                ui,
                ("Data folder", Topic::DataFolder),
                "Snapshots, benchmarks and settings stay here, on this computer.",
                |ui| {
                    if secondary(ui, "Copy path").clicked() {
                        ui.ctx().copy_text(folder.clone());
                        copied = true;
                    }
                },
            );
            selectable(ui, |ui| {
                ui.add(egui::Label::new(mono(&folder, colors(ui).secondary)).wrap())
            });
        });
        if copied {
            self.status = Some(("Path copied.".into(), false));
        }
    }
}

/// Smaller, larger, or whatever suits the display.
fn text_size(ui: &mut Ui, chosen: &mut Option<u16>, size: u16) {
    let c = colors(ui);
    // The controls of a setting are laid out from the right.
    let (least, most) = Interface::TEXT_SIZES.into_inner();
    ui.add_enabled_ui(size < most, |ui| {
        if bordered_icon(ui, Icon::Plus, "Larger text").clicked() {
            *chosen = Some(window::stepped(size, 1));
        }
    });
    let label = figures(ui, &format!("{size}%"), &medium(size::BODY), c.ink);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(48., CONTROL), egui::Sense::hover());
    ui.painter()
        .galley(rect.center() - label.size() / 2., label, c.ink);
    ui.add_enabled_ui(size > least, |ui| {
        if bordered_icon(ui, Icon::Dash, "Smaller text").clicked() {
            *chosen = Some(window::stepped(size, -1));
        }
    });
    ui.add_space(space::XS);
    let mut automatic = chosen.is_none();
    if ui
        .checkbox(&mut automatic, "Automatic")
        .on_hover_text("Choose the size that suits your display.")
        .changed()
    {
        *chosen = (!automatic).then_some(size);
    }
}
