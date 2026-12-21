//! The application shell: sidebar, notices, the running state, the welcome
//! screen, snapshot history and the human review dialog.
use super::*;
use crate::icons::{self, Icon};
use eframe::egui::{
    self, Align, Color32, FontId, Key, KeyboardShortcut, Layout, Margin, Modifiers, Response,
    RichText, Sense, Stroke, StrokeKind, Ui, pos2, vec2,
};
use modelshot_engine::storage::utc;

const NEW_SNAPSHOT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::N);
const OPEN_FILE: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::O);
const GO_SNAPSHOTS: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Num1);
const GO_BENCHMARKS: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Num2);
const GO_SCHEDULE: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Num3);

/// One destination in the sidebar. In the narrow rail only the icon shows
/// and the name moves to a tooltip.
fn nav_item(
    ui: &mut Ui,
    icon: Icon,
    text: &str,
    selected: bool,
    rail: bool,
    note: Option<&str>,
) -> Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 32.), Sense::click());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        if selected {
            painter.rect(
                rect,
                RADIUS,
                SURFACE,
                Stroke::new(1.0_f32, LINE),
                StrokeKind::Inside,
            );
        } else if response.hovered() || response.has_focus() {
            painter.rect_filled(rect, RADIUS, SIDEBAR_HOVER);
        }
        if response.has_focus() {
            painter.rect_stroke(
                rect,
                RADIUS,
                Stroke::new(2.0_f32, ACCENT),
                StrokeKind::Inside,
            );
        }
        let center = if rail {
            rect.center()
        } else {
            pos2(rect.left() + 18., rect.center().y)
        };
        let slot = egui::Rect::from_center_size(center, vec2(16., 16.));
        icons::paint(
            painter,
            slot,
            icon,
            if selected { ACCENT } else { SECONDARY },
        );
        if rail {
            if note.is_some() {
                painter.circle_filled(slot.right_top() + vec2(2., 0.), 3.5, ACCENT);
            }
        } else {
            let mut room = width - 46.;
            if let Some(note) = note {
                let galley =
                    painter.layout_no_wrap(note.to_owned(), FontId::proportional(11.5), ACCENT);
                room -= galley.size().x + 8.;
                painter.galley(
                    pos2(
                        rect.right() - 10. - galley.size().x,
                        rect.center().y - galley.size().y / 2.,
                    ),
                    galley,
                    ACCENT,
                );
            }
            let galley = truncated(ui, text, FontId::proportional(13.5), INK, room);
            painter.galley(
                pos2(rect.left() + 36., rect.center().y - galley.size().y / 2.),
                galley,
                INK,
            );
        }
    }
    if rail {
        response.on_hover_text(text)
    } else {
        response
    }
}

impl App {
    pub(super) fn navigate(&mut self, page: Page) {
        self.status = None;
        self.page = page;
        self.restore_draft();
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let pressed = |shortcut: &KeyboardShortcut| ctx.input_mut(|i| i.consume_shortcut(shortcut));
        if pressed(&NEW_SNAPSHOT) {
            self.navigate(Page::New);
        } else if pressed(&OPEN_FILE) {
            self.action = Some(Action::Dialog(Picker::Open));
        } else if pressed(&GO_SNAPSHOTS) {
            self.navigate(Page::Snapshots);
        } else if pressed(&GO_BENCHMARKS) {
            self.navigate(Page::Library);
        } else if pressed(&GO_SCHEDULE) {
            self.navigate(Page::Schedule);
        }
    }

    fn sidebar(&mut self, ui: &mut Ui, rail: bool) {
        let hotkey = |shortcut: &KeyboardShortcut| ui.ctx().format_shortcut(shortcut);
        let keys = [
            hotkey(&NEW_SNAPSHOT),
            hotkey(&GO_SNAPSHOTS),
            hotkey(&GO_BENCHMARKS),
            hotkey(&GO_SCHEDULE),
            hotkey(&OPEN_FILE),
        ];
        ui.spacing_mut().item_spacing.y = 2.;
        ui.horizontal(|ui| {
            ui.add_space(if rail { 5. } else { 6. });
            logo(ui);
            if !rail {
                ui.add_space(2.);
                ui.label(RichText::new("Modelshot").size(16.).color(INK));
            }
        });
        ui.add_space(space::L);

        // The persistent way to start the main task, from any screen.
        let width = ui.available_width();
        let (rect, new) = ui.allocate_exact_size(vec2(width, 34.), Sense::click());
        if ui.is_rect_visible(rect) {
            let painter = ui.painter();
            let (fill, stroke) = if new.has_focus() {
                (SURFACE, Stroke::new(2.0_f32, ACCENT))
            } else if new.hovered() {
                (SUNKEN, Stroke::new(1.0_f32, MUTED))
            } else {
                (SURFACE, Stroke::new(1.0_f32, LINE_STRONG))
            };
            painter.rect(rect, RADIUS, fill, stroke, StrokeKind::Inside);
            if rail {
                icons::paint(
                    painter,
                    egui::Rect::from_center_size(rect.center(), vec2(16., 16.)),
                    Icon::Plus,
                    ACCENT,
                );
            } else {
                let galley = painter.layout_no_wrap(
                    "New snapshot".to_owned(),
                    FontId::proportional(13.5),
                    INK,
                );
                let total = 16. + 7. + galley.size().x;
                let left = rect.center().x - total / 2.;
                icons::paint(
                    painter,
                    egui::Rect::from_center_size(pos2(left + 8., rect.center().y), vec2(16., 16.)),
                    Icon::Plus,
                    ACCENT,
                );
                painter.galley(
                    pos2(left + 23., rect.center().y - galley.size().y / 2.),
                    galley,
                    INK,
                );
            }
        }
        if new
            .on_hover_text(format!("New snapshot  ({})", keys[0]))
            .clicked()
        {
            self.navigate(Page::New);
        }
        ui.add_space(space::L);

        for (icon, name, page, key) in [
            (Icon::Snapshots, "Snapshots", Page::Snapshots, &keys[1]),
            (Icon::Benchmarks, "Benchmarks", Page::Library, &keys[2]),
            (Icon::Schedule, "Schedule", Page::Schedule, &keys[3]),
        ] {
            let selected = self.page == page
                || page == Page::Schedule && self.page == (Page::Confirm { schedule: true });
            let note = (page == Page::Schedule && self.timer.is_some()).then_some("Active");
            let item = nav_item(ui, icon, name, selected, rail, note);
            let tip = if note.is_some() {
                format!("{name} · active  ({key})")
            } else {
                format!("{name}  ({key})")
            };
            if (if rail { item } else { item.on_hover_text(tip) }).clicked() {
                self.navigate(page);
            }
        }

        if let Some(open) = self.current.clone() {
            ui.add_space(space::L);
            if !rail {
                ui.horizontal(|ui| {
                    ui.add_space(10.);
                    overline(ui, "Open");
                });
                ui.add_space(2.);
            }
            let selected = matches!(self.page, Page::Inspect | Page::Compare);
            let item = nav_item(ui, Icon::Document, &open.entry.model, selected, rail, None);
            let detail = format!(
                "{} · {}",
                provider_name(&open.entry.provider),
                when(open.entry.time_ms)
            );
            if item.on_hover_text(detail).clicked() {
                self.navigate(if self.comparison.is_some() {
                    Page::Compare
                } else {
                    Page::Inspect
                });
            }
        }

        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            let tools = nav_item(ui, Icon::Tools, "Tools", false, rail, None);
            egui::Popup::menu(&tools).show(|ui| {
                ui.set_min_width(210.);
                if ui
                    .add(egui::Button::new("Open snapshot…").shortcut_text(keys[4].clone()))
                    .clicked()
                {
                    ui.close();
                    self.action = Some(Action::Dialog(Picker::Open));
                }
                if ui.button("Run offline example").clicked() {
                    ui.close();
                    self.action = Some(Action::Demo);
                }
                if ui
                    .button("Rebuild index")
                    .on_hover_text("Read every snapshot file again and rebuild the history list.")
                    .clicked()
                {
                    ui.close();
                    self.action = Some(Action::Refresh);
                }
                ui.separator();
                ui.horizontal(|ui| {
                    ui.add_space(6.);
                    hint(ui, format!("Modelshot v{}", env!("CARGO_PKG_VERSION")));
                });
            });
        });
    }

    pub fn display(&mut self, root: &mut Ui) {
        let ctx = root.ctx().clone();
        // While a capture runs the worker owns the reviewed plan, so the
        // rest of the application waits. Scheduled runs stay in the background.
        let blocked = self.job.as_ref().is_some_and(|job| !job.scheduled);
        if !blocked && self.review.is_none() && self.picker.is_none() {
            self.shortcuts(&ctx);
        }
        let rail = ctx.content_rect().width() < RAIL_BELOW;
        egui::Panel::left("navigation")
            .exact_size(if rail { RAIL_WIDTH } else { SIDEBAR_WIDTH })
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(SIDEBAR)
                    .inner_margin(Margin::symmetric(10, 14)),
            )
            .show(root, |ui| {
                // A hairline gives the sidebar a definite edge on displays
                // where the two surface tints are hard to tell apart.
                let edge = ui.max_rect().expand2(vec2(10., 14.));
                ui.painter().vline(
                    edge.right() - 0.5,
                    edge.y_range(),
                    Stroke::new(1.0_f32, LINE),
                );
                ui.add_enabled_ui(!blocked, |ui| self.sidebar(ui, rail));
            });
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG))
            .show(root, |ui| {
                let width = match self.page {
                    Page::New | Page::Confirm { .. } | Page::Schedule => FORM_WIDTH,
                    _ => PAGE_WIDTH,
                };
                if self.preferences_issue
                    || self.status.is_some()
                    || self.job.as_ref().is_some_and(|job| job.scheduled)
                {
                    egui::Frame::new()
                        .inner_margin(Margin {
                            left: 28,
                            right: 28,
                            top: 14,
                            bottom: 0,
                        })
                        .show(ui, |ui| column(ui, width, |ui| self.notifications(ui)));
                }
                if blocked {
                    self.running(ui);
                    return;
                }
                let result = if matches!(self.page, Page::Compare | Page::Inspect) {
                    self.current.as_ref().map(|o| o.entry.id.as_str())
                } else {
                    None
                };
                egui::ScrollArea::vertical()
                    .id_salt(("main-page", self.page, result))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        egui::Frame::new()
                            .inner_margin(Margin {
                                left: 28,
                                right: 28,
                                top: 22,
                                bottom: 32,
                            })
                            .show(ui, |ui| {
                                column(ui, width, |ui| match self.page {
                                    Page::Snapshots => self.snapshots(ui),
                                    Page::Library => self.library_page(ui),
                                    Page::New => self.editor_page(ui, false),
                                    Page::Schedule => self.editor_page(ui, true),
                                    Page::Confirm { schedule } => self.confirm_page(ui, schedule),
                                    Page::Inspect | Page::Compare => self.results(ui),
                                });
                            });
                    });
            });
        self.review_dialog(&ctx);
    }

    /// Feedback that must stay visible while the page below scrolls.
    fn notifications(&mut self, ui: &mut Ui) {
        if self.preferences_issue {
            let idle = self.job.is_none() && self.timer.is_none();
            callout_with(
                ui,
                Tone::Warn,
                "Could not read preferences.json. Started with offline defaults.",
                |ui| {
                    let reset = ui.add_enabled_ui(idle, |ui| {
                        secondary(ui, "Keep old file and reset defaults").clicked()
                    });
                    if reset.inner {
                        self.action = Some(Action::ResetDefaults);
                    }
                },
            );
        }
        if let Some((text, error)) = &self.status {
            let tone = if *error { Tone::Bad } else { Tone::Accent };
            let mut close = false;
            egui::Frame::new()
                .fill(tone.soft())
                .corner_radius(8)
                .inner_margin(Margin::symmetric(12, 7))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.horizontal_top(|ui| {
                        ui.add_space(1.);
                        ui.vertical(|ui| {
                            ui.add_space(5.);
                            let icon = if *error { Icon::Warning } else { Icon::Info };
                            icons::icon(ui, icon, 16., tone.ink());
                        });
                        let room = (ui.available_width() - 84.).max(80.);
                        ui.allocate_ui_with_layout(
                            vec2(room, 0.),
                            Layout::top_down(Align::Min),
                            |ui| {
                                ui.set_width(room);
                                ui.add_space(5.);
                                selectable(ui, |ui| ui.label(RichText::new(text).color(INK)));
                                ui.add_space(3.);
                            },
                        );
                        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                            close = quiet(ui, "Dismiss").clicked();
                        });
                    });
                });
            if close {
                self.status = None;
            }
        }
        if let Some(job) = &self.job
            && job.scheduled
        {
            egui::Frame::new()
                .fill(SUNKEN)
                .corner_radius(8)
                .inner_margin(Margin::symmetric(12, 7))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(format!(
                            "Scheduled recheck · evaluating {} / {}",
                            job.progress, job.total
                        ));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if secondary(ui, "Stop after request").clicked() {
                                self.action = Some(Action::Stop);
                            }
                        });
                    });
                });
        }
    }

    /// A capture in progress replaces the page, so its state is unmistakable.
    fn running(&mut self, ui: &mut Ui) {
        let Some(job) = &self.job else {
            return;
        };
        ui.add_space((ui.available_height() * 0.26).max(24.));
        ui.vertical_centered(|ui| {
            ui.spacing_mut().item_spacing.y = 10.;
            ui.add(egui::Spinner::new().size(22.).color(ACCENT));
            ui.label(
                RichText::new(format!("Evaluating {} / {}", job.progress, job.total))
                    .size(size::TITLE)
                    .color(INK),
            );
            hint(
                ui,
                format!(
                    "{}  /  {}",
                    editor::provider_label(self.editor.provider),
                    self.editor.name
                ),
            );
            ui.add(
                egui::ProgressBar::new(job.progress as f32 / job.total.max(1) as f32)
                    .desired_width(340.)
                    .desired_height(6.)
                    .fill(ACCENT),
            );
            ui.add_space(4.);
            if secondary(ui, "Stop after request").clicked() {
                self.action = Some(Action::Stop);
            }
            ui.scope(|ui| {
                ui.set_max_width(400.);
                hint(
                    ui,
                    "Stopping cancels the remaining requests. A request already in flight may still finish and can incur a charge.",
                );
            });
        });
    }

    fn welcome(&mut self, ui: &mut Ui) {
        ui.add_space((ui.ctx().content_rect().height() * 0.08).clamp(4., 80.));
        ui.vertical_centered(|ui| {
            snapshot_mark(ui);
            ui.add_space(space::M);
            ui.label(
                RichText::new("See when your model changes")
                    .size(26.)
                    .color(INK),
            );
            ui.scope(|ui| {
                ui.set_max_width(500.);
                ui.label(
                    RichText::new("Modelshot asks a model a set of questions and saves the answers. Ask again later and it shows exactly which answers changed, and why.")
                        .color(SECONDARY),
                );
            });
            ui.add_space(space::M);
            let font = egui::TextStyle::Button.resolve(ui.style());
            let measure = |text: &str| {
                ui.painter()
                    .layout_no_wrap(text.to_owned(), font.clone(), INK)
                    .size()
                    .x
                    + 2. * ui.spacing().button_padding.x
            };
            let total = measure("Run offline example").max(96.) + space::S + measure("New snapshot");
            ui.allocate_ui(vec2(total, CONTROL + 2.), |ui| {
                ui.horizontal(|ui| {
                    if primary(ui, "Run offline example").clicked() {
                        self.action = Some(Action::Demo);
                    }
                    if companion(ui, "New snapshot").clicked() {
                        self.navigate(Page::New);
                    }
                });
            });
            hint(
                ui,
                "The example compares two simulated snapshots. No account, key or network needed.",
            );
            ui.add_space(space::XL);
            ui.allocate_ui(vec2(620_f32.min(ui.available_width()), 0.), |ui| {
                ui.columns(3, |columns| {
                    for (column, (number, name, detail)) in columns.iter_mut().zip([
                        (
                            "1",
                            "Take a snapshot",
                            "Pick a model and a benchmark. Questions, answers and scores are saved on this computer.",
                        ),
                        (
                            "2",
                            "Recheck later",
                            "Repeat the same questions, together with newly generated ones.",
                        ),
                        (
                            "3",
                            "See what changed",
                            "Read each changed answer beside the original, with the reason for every lost point.",
                        ),
                    ]) {
                        column.vertical_centered(|ui| {
                            ui.spacing_mut().item_spacing.y = 5.;
                            let (rect, _) =
                                ui.allocate_exact_size(vec2(22., 22.), Sense::hover());
                            ui.painter().circle_filled(rect.center(), 11., ACCENT_SOFT);
                            ui.painter().text(
                                rect.center(),
                                egui::Align2::CENTER_CENTER,
                                number,
                                FontId::proportional(12.5),
                                ACCENT,
                            );
                            ui.label(RichText::new(name).color(INK));
                            ui.label(RichText::new(detail).size(size::SMALL).color(MUTED));
                        });
                    }
                });
            });
            ui.add_space(space::L);
            if ui
                .link(RichText::new("Open a snapshot file…").size(13.))
                .on_hover_text("You can also drop a .modelshot file anywhere on this window.")
                .clicked()
            {
                self.action = Some(Action::Dialog(Picker::Open));
            }
        });
    }

    /// Problems with local files come before everything else on the page.
    fn storage_notices(&mut self, ui: &mut Ui) {
        for path in &self.history.pending {
            callout_with(
                ui,
                Tone::Warn,
                &format!(
                    "Unfinished snapshot · {}\nWhen the run has stopped you can save the answers collected so far. No new requests will be sent.",
                    path.display()
                ),
                |ui| {
                    if secondary(ui, "Recover offline").clicked() {
                        self.action = Some(Action::Recover(path.clone()));
                    }
                },
            );
        }
        if !self.history.cache_available {
            callout(
                ui,
                Tone::Warn,
                "Index unavailable. Reading local files directly.",
            );
        }
        for path in &self.history.invalid {
            callout(
                ui,
                Tone::Bad,
                &format!("Invalid snapshot · {}", path.display()),
            );
        }
        if !self.history.duplicates.is_empty() {
            disclosure(
                ui,
                "duplicate-files",
                &format!(
                    "Duplicate files counted once ({})",
                    self.history.duplicates.len()
                ),
                |ui| {
                    for path in &self.history.duplicates {
                        hint(ui, path.display().to_string());
                    }
                },
            );
        }
    }

    fn snapshots(&mut self, ui: &mut Ui) {
        self.storage_notices(ui);
        if self.history.entries.is_empty() {
            self.welcome(ui);
            return;
        }
        page_header(ui, "Snapshots", |ui| {
            if primary(ui, "New snapshot").clicked() {
                self.navigate(Page::New);
            }
            if secondary(ui, "Compare")
                .on_hover_text("Choose two saved snapshots and compare them.")
                .clicked()
            {
                self.navigate(Page::Compare);
            }
            if icon_button(ui, Icon::Folder, "Open file…", false)
                .on_hover_text("Open a snapshot stored outside this history.")
                .clicked()
            {
                self.action = Some(Action::Dialog(Picker::Open));
            }
        });
        ui.add_space(space::XS);
        let rows = &self.history.entries;
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.search)
                    .hint_text("Search model or provider")
                    .desired_width(260.),
            );
            ui.label(
                RichText::new(format!("{} saved locally", rows.len()))
                    .size(13.)
                    .color(MUTED),
            )
            .on_hover_text(self.home.snapshots().display().to_string());
        });
        if let Some(base) = &self.baseline {
            ui.add_space(space::XS);
            egui::Frame::new()
                .fill(SUNKEN)
                .corner_radius(8)
                .inner_margin(Margin::symmetric(12, 4))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        icons::icon(ui, Icon::Baseline, 16., ACCENT);
                        ui.label(
                            RichText::new(if base.entry.partial() {
                                "Partial baseline"
                            } else {
                                "Baseline"
                            })
                            .color(SECONDARY),
                        );
                        ui.label(&base.entry.model);
                        ui.label(
                            RichText::new(when(base.entry.time_ms))
                                .size(13.)
                                .color(MUTED),
                        )
                        .on_hover_text(utc(base.entry.time_ms));
                        if quiet(ui, "Unpin")
                            .on_hover_text("Stop comparing new snapshots against this one.")
                            .clicked()
                        {
                            self.action = Some(Action::Unpin);
                        }
                    });
                });
        }
        if let Some(last) = rows.last()
            && last.series.is_some()
        {
            let series = rows
                .iter()
                .filter(|e| e.series == last.series)
                .collect::<Vec<_>>();
            if series.len() >= 2 {
                ui.add_space(space::S);
                card(ui, |ui| trend_chart(ui, &series));
            }
        }
        ui.add_space(space::S);
        let query = self.search.trim().to_lowercase();
        let baseline = self.baseline.as_ref().map(|b| b.entry.id.clone());
        let mut found = false;
        egui::Frame::new()
            .fill(SURFACE)
            .stroke(Stroke::new(1.0_f32, LINE))
            .corner_radius(RADIUS_LARGE)
            .inner_margin(4)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 0.;
                for entry in rows.iter().rev().filter(|e| {
                    query.is_empty()
                        || format!("{} {}", e.model, e.provider)
                            .to_lowercase()
                            .contains(&query)
                }) {
                    if found {
                        ui.add_space(1.);
                        divider(ui);
                        ui.add_space(1.);
                    }
                    found = true;
                    let pinned = baseline.as_deref() == Some(entry.id.as_str());
                    if let Some(action) = history_row(ui, entry, pinned) {
                        self.action = Some(action);
                    }
                }
                if !found {
                    ui.add_space(space::M);
                    ui.horizontal(|ui| {
                        ui.add_space(space::M);
                        hint(ui, "No matching snapshots.");
                    });
                    ui.add_space(space::M);
                }
            });
    }

    fn review_dialog(&mut self, ctx: &egui::Context) {
        let Some(form) = &mut self.review else {
            return;
        };
        let mut close = false;
        let mut submit = false;
        let frame = egui::Frame::new()
            .fill(SURFACE)
            .stroke(Stroke::new(1.0_f32, LINE_STRONG))
            .corner_radius(12)
            .shadow(ctx.global_style().visuals.window_shadow)
            .inner_margin(22);
        let limit = ctx.content_rect().size();
        egui::Modal::new(egui::Id::unique("human-review"))
            .frame(frame)
            .backdrop_color(Color32::from_black_alpha(70))
            .show(ctx, |ui| {
                ui.set_width(520_f32.min(limit.x - 80.));
                ui.spacing_mut().item_spacing.y = 8.;
                heading(ui, "Review answer");
                hint(ui, format!("{} · attempt {}", form.task, form.attempt));
                ui.add_space(2.);
                field(ui, "Reviewer name", |ui| {
                    if ui
                        .add(
                            egui::TextEdit::singleline(&mut form.name)
                                .hint_text("Your name or initials")
                                .desired_width(280.),
                        )
                        .changed()
                    {
                        form.error = None;
                    }
                });
                egui::ScrollArea::vertical()
                    .max_height((limit.y - 380.).max(140.))
                    .show(ui, |ui| {
                        for (i, (rule, mark)) in form.rules.iter().zip(&mut form.marks).enumerate()
                        {
                            ui.add_space(4.);
                            ui.label(RichText::new(format!("{}  {rule}", i + 1)).color(INK));
                            ui.push_id(("criterion", i), |ui| {
                                segmented(
                                    ui,
                                    &mut mark.pass,
                                    &[(false, "Did not pass".into()), (true, "Passed".into())],
                                );
                                let evidence = egui::TextEdit::multiline(&mut mark.evidence)
                                    .desired_rows(2)
                                    .desired_width(f32::INFINITY)
                                    .hint_text("Supporting evidence required for each decision");
                                if ui.add(evidence).changed() {
                                    form.error = None;
                                }
                            });
                        }
                    });
                hint(
                    ui,
                    "Saving creates a new snapshot. The original verdict is preserved.",
                );
                if let Some(error) = &form.error {
                    callout(ui, Tone::Bad, error);
                }
                ui.add_space(2.);
                ui.horizontal(|ui| {
                    submit = primary(ui, "Save review").clicked();
                    close = companion(ui, "Cancel").clicked();
                });
            });
        if submit {
            self.action = Some(Action::SubmitReview);
        }
        if close || ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.review = None;
        }
    }
}

/// One saved snapshot. A click anywhere on the row opens it.
fn history_row(ui: &mut Ui, entry: &Entry, pinned: bool) -> Option<Action> {
    let mut action = None;
    let response = row(ui, egui::Id::unique(("history", &entry.id)), |ui| {
        let scores = [
            ("Replay", entry.replay, entry.replay_coverage),
            ("Fresh", entry.fresh, entry.fresh_coverage),
        ];
        let reserved = 2. * 112. + 132.;
        let room = (ui.available_width() - reserved).max(140.);
        ui.allocate_ui_with_layout(vec2(room, 40.), Layout::top_down(Align::Min), |ui| {
            ui.set_width(room);
            ui.spacing_mut().item_spacing.y = 2.;
            ui.horizontal(|ui| {
                ui.add(
                    egui::Label::new(RichText::new(&entry.model).size(14.5).color(INK)).truncate(),
                );
                if entry.simulated {
                    tag(ui, "Simulated", Tone::Neutral);
                }
                if entry.partial() {
                    tag(ui, "Partial", Tone::Warn);
                }
            });
            ui.label(
                RichText::new(format!(
                    "{}  ·  {}",
                    provider_name(&entry.provider),
                    when(entry.time_ms)
                ))
                .size(size::SMALL)
                .color(MUTED),
            );
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.allocate_ui_with_layout(
                vec2(124., 30.),
                Layout::right_to_left(Align::Center),
                |ui| {
                    ui.set_min_size(vec2(124., 30.));
                    if pinned {
                        ui.add_space(space::S);
                        tag(ui, "Baseline", Tone::Accent);
                    } else if quiet(ui, "Pin as baseline")
                        .on_hover_text("Compare later snapshots against this one.")
                        .clicked()
                    {
                        action = Some(Action::Pin(entry.path.clone()));
                    }
                },
            );
            for (name, score, coverage) in scores.into_iter().rev() {
                ui.allocate_ui_with_layout(vec2(104., 40.), Layout::top_down(Align::Min), |ui| {
                    ui.set_width(104.);
                    ui.spacing_mut().item_spacing.y = 2.;
                    if coverage.total == 0 {
                        return;
                    }
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.;
                        ui.label(RichText::new(name).size(size::SMALL).color(MUTED));
                        ui.label(mono(pct(score)));
                    });
                    ui.label(
                        RichText::new(format!("{}/{} graded", coverage.graded, coverage.total))
                            .size(size::SMALL)
                            .color(if coverage.partial() { WARN } else { MUTED }),
                    )
                    .on_hover_text(coverage.label());
                });
            }
        });
    });
    if response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
    {
        action = Some(Action::Open(entry.path.clone()));
    }
    action
}
