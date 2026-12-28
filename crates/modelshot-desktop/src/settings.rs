//! The settings of the interface. Every control changes a value of
//! `App::interface`. The window applies it at once and keeps it, see `window`.
//!
//! What a capture uses belongs to its form, and permissions are never a
//! setting: they are given again for every run.
use super::*;
use crate::icons::Icon;
use crate::overlay::Dialog;
use crate::shell::{Edges, page_bar, scroll_page};
use eframe::egui::{self, Ui};
use modelshot_engine::interface::{Interface, Navigation, Sidebar, TextSize, Theme};
use modelshot_lang::Language;

const WIDTH: f32 = 720.;

/// Light, dark or whatever the system uses. Also in the Tools menu.
pub(super) fn theme(ui: &mut Ui, value: &mut Theme) {
    segmented(
        ui,
        value,
        &[
            (Theme::System, t!("System" as theme).into()),
            (Theme::Light, t!("Light" as theme).into()),
            (Theme::Dark, t!("Dark" as theme).into()),
        ],
    );
}

/// The language that was chosen. English until somebody chooses.
pub(super) fn language(interface: &Interface) -> Language {
    let chosen = interface.language.as_deref();
    chosen.and_then(Language::from_code).unwrap_or_default()
}

fn choose_language(interface: &mut Interface, language: Language) {
    interface.language = (language != Language::English).then(|| language.code().into());
}

/// Every language by the name that its speakers give it, for somebody who may
/// not read the one on the screen.
pub(super) fn languages(ui: &mut Ui, interface: &mut Interface) {
    let chosen = language(interface);
    let row = ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(space::L, space::XS);
        let c = colors(ui);
        for language in Language::ALL {
            let on = language == chosen;
            let (weight, ink) = if on {
                (Weight::Medium, c.ink)
            } else {
                (Weight::Regular, c.secondary)
            };
            let name = ui.link(words(language.name(), weight, size::BODY, ink));
            name.widget_info(|| {
                let enabled = ui.is_enabled();
                egui::WidgetInfo::selected(egui::Role::RadioButton, enabled, on, language.name())
            });
            if ringed(ui, name).clicked() {
                choose_language(interface, language);
            }
        }
    });
    row.response.about(ui, Topic::Language);
}

impl App {
    pub(super) fn settings_page(&mut self, ui: &mut Ui) {
        let mut reset = false;
        page_bar(
            ui,
            Edges::column(ui, WIDTH),
            |ui| {
                titled(ui, t!("Settings"), Topic::Settings);
                small(ui, t!("Saved as you change them"));
            },
            |ui| {
                reset = secondary(ui, t!("Restore defaults"))
                    .about(ui, Topic::RestoreDefaults)
                    .clicked();
            },
        );
        if reset {
            self.restore_interface();
            self.status = Some((restored().into(), false));
        }
        scroll_page(ui, "settings", WIDTH, |ui| {
            ui.spacing_mut().item_spacing.y = space::S;
            if let Some(problem) = &self.window.problem {
                callout(
                    ui,
                    Tone::Bad,
                    &t!(
                        "These settings last until you close Modelshot. They could not be saved: {reason}",
                        reason = say(problem)
                    ),
                );
            }
            self.appearance(ui);
            self.opening(ui);
            self.getting_started(ui);
            self.kept(ui);
            self.files(ui);
        });
    }

    fn appearance(&mut self, ui: &mut Ui) {
        heading(ui, t!("Appearance"));
        let size = self.text_size();
        let interface = &mut self.interface;
        card(ui, |ui| {
            setting(
                ui,
                (t!("Language"), Topic::Language),
                t!("Menus, help and results. What a model receives stays the same."),
                |ui| {
                    let chosen = language(interface);
                    // All six at once. Nobody looks for a language below the others.
                    let list = combo("language").height(260.).selected_text(chosen.name());
                    list.show_ui(ui, |ui| {
                        for language in Language::ALL {
                            if ui
                                .selectable_label(language == chosen, language.name())
                                .clicked()
                            {
                                choose_language(interface, language);
                            }
                        }
                    });
                },
            );
            setting_divider(ui);
            setting(
                ui,
                (t!("Text size"), Topic::TextSize),
                &t!(
                    "Or hold {ctrl} and turn the mouse wheel, on any page.",
                    ctrl = shell::command_key(ui)
                ),
                |ui| text_size(ui, &mut interface.text_size, size),
            );
            setting_divider(ui);
            setting(
                ui,
                (t!("Theme"), Topic::Theme),
                &if cfg!(target_os = "linux") {
                    // The toolkit does not report the setting there.
                    t!(
                        "On Linux, {system} is always the light theme.",
                        system = t!("System" as theme)
                    )
                } else {
                    t!(
                        "{system} follows the light or dark setting of your computer.",
                        system = t!("System" as theme)
                    )
                },
                |ui| theme(ui, &mut interface.theme),
            );
            setting_divider(ui);
            setting(
                ui,
                (t!("Navigation"), Topic::Navigation),
                t!("The sidebar also lists the latest checks."),
                |ui| {
                    segmented(
                        ui,
                        &mut interface.navigation,
                        &[
                            (Navigation::Menu, t!("Menu").into()),
                            (Navigation::Sidebar, t!("Sidebar").into()),
                        ],
                    );
                },
            );
            setting_divider(ui);
            if interface.navigation == Navigation::Sidebar {
                setting(
                    ui,
                    (t!("Sidebar"), Topic::Sidebar),
                    &t!(
                        "{automatic} shows the names while the window has room for them.",
                        automatic = t!("Automatic" as setting)
                    ),
                    |ui| {
                        segmented(
                            ui,
                            &mut interface.sidebar,
                            &[
                                (Sidebar::Automatic, t!("Automatic" as setting).into()),
                                (Sidebar::Compact, t!("Icons only").into()),
                            ],
                        );
                    },
                );
                setting_divider(ui);
            }
            setting(
                ui,
                (t!("Reduce motion"), Topic::Motion),
                t!("Turns off transitions."),
                |ui| {
                    switch(ui, t!("Reduce motion"), &mut interface.reduce_motion);
                },
            );
        });
    }

    fn opening(&mut self, ui: &mut Ui) {
        section(ui, t!("When Modelshot opens"));
        let interface = &mut self.interface;
        card(ui, |ui| {
            setting(
                ui,
                (t!("Startup page"), Topic::FirstPage),
                t!("The page shown at startup."),
                |ui| {
                    segmented(
                        ui,
                        &mut interface.start,
                        &[
                            (Start::Snapshots, t!("Your models").into()),
                            (Start::New, t!("Add a model").into()),
                            (Start::Benchmarks, t!("Question sets").into()),
                        ],
                    );
                },
            );
            setting_divider(ui);
            setting(
                ui,
                (t!("Restore window size"), Topic::KeepWindow),
                t!("Open with the size the window had when you closed it."),
                |ui| {
                    let mut remember = !interface.forget_window;
                    switch(ui, t!("Restore window size"), &mut remember);
                    interface.forget_window = !remember;
                },
            );
        });
    }

    fn getting_started(&mut self, ui: &mut Ui) {
        section(ui, t!("Getting started"));
        let mut tour = false;
        let mut dialog = None;
        let interface = &mut self.interface;
        card(ui, |ui| {
            setting(
                ui,
                (t!("Tour"), Topic::Tour),
                t!("Uses a simulated example."),
                |ui| tour = secondary(ui, t!("Take the tour")).clicked(),
            );
            setting_divider(ui);
            setting(
                ui,
                (t!("First steps"), Topic::FirstSteps),
                &t!(
                    "Shown in {snapshots} up to the fifth check.",
                    snapshots = t!("All checks")
                ),
                |ui| {
                    let mut show = !interface.steps_hidden;
                    switch(ui, t!("First steps"), &mut show);
                    interface.steps_hidden = !show;
                },
            );
            setting_divider(ui);
            setting(
                ui,
                (t!("Keyboard shortcuts"), Topic::Keys),
                t!("Every key that does something."),
                |ui| {
                    if secondary(ui, t!("Show shortcuts")).clicked() {
                        dialog = Some(Dialog::Keys);
                    }
                },
            );
            setting_divider(ui);
            setting(
                ui,
                (t!("About Modelshot"), Topic::Tools),
                t!("The version, the license and the source code."),
                |ui| {
                    if secondary(ui, t!("Show version")).clicked() {
                        dialog = Some(Dialog::About);
                    }
                },
            );
        });
        if tour {
            self.action = Some(Action::Tour);
        }
        if dialog.is_some() {
            self.shell.dialog = dialog;
        }
    }

    /// What was saved to fill in a form.
    fn kept(&mut self, ui: &mut Ui) {
        section(ui, t!("Saved for later"));
        let mut dialog = None;
        card(ui, |ui| {
            setting(
                ui,
                (t!("Saved models"), Topic::SavedModels),
                t!("Models that a form can fill in by itself."),
                |ui| {
                    if secondary(ui, t!("Manage models…")).clicked() {
                        dialog = Some(Dialog::Models);
                    }
                },
            );
            setting_divider(ui);
            setting(
                ui,
                (t!("Settings profiles"), Topic::Profiles),
                t!("Limits and request settings under one name."),
                |ui| {
                    if secondary(ui, t!("Manage profiles…")).clicked() {
                        dialog = Some(Dialog::Profiles);
                    }
                },
            );
        });
        if let Some(dialog) = dialog {
            self.open_shelf(dialog);
        }
    }

    fn files(&mut self, ui: &mut Ui) {
        section(ui, t!("Your files"));
        let mut copied = false;
        let mut rebuild = false;
        let folder = self.home.0.display().to_string();
        card(ui, |ui| {
            setting(
                ui,
                (t!("Data folder"), Topic::DataFolder),
                t!("Checks, question sets and settings stay here, on this computer."),
                |ui| {
                    if secondary(ui, t!("Copy path")).clicked() {
                        ui.ctx().copy_text(folder.clone());
                        copied = true;
                    }
                },
            );
            selectable(ui, |ui| {
                ui.add(egui::Label::new(mono(&folder, colors(ui).secondary)).wrap())
            });
            setting_divider(ui);
            setting(
                ui,
                (t!("Rebuild index"), Topic::RebuildIndex),
                t!("Read the file of every check again and rebuild the history list."),
                |ui| rebuild = secondary(ui, t!("Rebuild")).clicked(),
            );
        });
        if rebuild {
            self.action = Some(Action::Refresh);
        }
        if copied {
            self.status = Some((t!("Path copied.").into(), false));
        }
    }
}

pub(super) fn restored() -> &'static str {
    t!("The interface is back to its defaults.")
}

/// Smaller, larger, or whatever suits the display.
fn text_size(ui: &mut Ui, chosen: &mut Option<TextSize>, size: u16) {
    let c = colors(ui);
    // The controls of a setting are laid out from the right.
    let (least, most) = Interface::TEXT_SIZES.into_inner();
    ui.add_enabled_ui(size < most, |ui| {
        if bordered_icon(ui, Icon::Plus, t!("Larger text")).clicked() {
            *chosen = Some(TextSize::Percent(window::stepped(size, 1)));
        }
    });
    let percent = percent(f64::from(size) / 100., 0);
    let label = figures(ui, &percent, &medium(size::BODY), c.ink);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(48., CONTROL), egui::Sense::hover());
    ui.painter()
        .galley(rect.center() - label.size() / 2., label, c.ink);
    ui.add_enabled_ui(size > least, |ui| {
        if bordered_icon(ui, Icon::Dash, t!("Smaller text")).clicked() {
            *chosen = Some(TextSize::Percent(window::stepped(size, -1)));
        }
    });
    ui.add_space(space::XS);
    let mut automatic = *chosen == Some(TextSize::Automatic);
    if ui
        .checkbox(&mut automatic, t!("Automatic" as setting))
        .on_hover_text(t!("Adapts the size to your display."))
        .changed()
    {
        *chosen = Some(if automatic {
            TextSize::Automatic
        } else {
            TextSize::Percent(size)
        });
    }
}
