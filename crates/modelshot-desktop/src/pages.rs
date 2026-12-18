use super::*;
use eframe::egui::{self, RichText, Ui};
use modelshot_engine::storage::utc;

impl App {
    fn navigate(&mut self, page: Page) {
        self.status = None;
        self.page = page;
        self.restore_draft();
    }

    fn header(&mut self, ui: &mut Ui) {
        ui.horizontal_centered(|ui| {
            logo(ui);
            ui.add_space(24.);
            if nav(ui, "Snapshots", self.page == Page::Snapshots) {
                self.navigate(Page::Snapshots);
            }
            if nav(ui, "Benchmarks", self.page == Page::Library) {
                self.navigate(Page::Library);
            }
            if self.current.is_some()
                && nav(
                    ui,
                    "Results",
                    matches!(self.page, Page::Inspect | Page::Compare),
                )
            {
                self.navigate(if self.comparison.is_some() {
                    Page::Compare
                } else {
                    Page::Inspect
                });
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let menu = egui::Button::new(RichText::new("Tools").color(WHITE))
                    .fill(DARK)
                    .stroke(egui::Stroke::NONE);
                egui::containers::menu::MenuButton::from_button(menu).ui(ui, |ui| {
                    ui.set_min_width(170.);
                    if ui.button("Open snapshot…").clicked() {
                        ui.close();
                        self.action = Some(Action::Dialog(Picker::Open));
                    }
                    if ui.button("Schedule").clicked() {
                        ui.close();
                        self.navigate(Page::Schedule);
                    }
                    if !self.history.entries.is_empty()
                        && ui.button("Run offline example").clicked()
                    {
                        ui.close();
                        self.action = Some(Action::Demo);
                    }
                    if ui.button("Rebuild index").clicked() {
                        ui.close();
                        self.action = Some(Action::Refresh);
                    }
                    ui.separator();
                    hint(ui, format!("Modelshot v{}", env!("CARGO_PKG_VERSION")));
                });
                if self.timer.is_some() && nav(ui, "Schedule active", true) {
                    self.navigate(Page::Schedule);
                }
                if matches!(self.page, Page::Compare | Page::Inspect | Page::Library)
                    && nav(ui, "New snapshot", true)
                {
                    self.navigate(Page::New);
                }
            });
        });
    }

    pub fn display(&mut self, root: &mut Ui) {
        egui::Panel::top("navigation")
            .exact_size(64.)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(DARK)
                    .inner_margin(egui::Margin::symmetric(26, 0)),
            )
            .show(root, |ui| {
                ui.add_enabled_ui(self.job.as_ref().is_none_or(|j| j.scheduled), |ui| {
                    self.header(ui)
                });
            });
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(BG)
                    .inner_margin(egui::Margin::symmetric(28, 16)),
            )
            .show(root, |ui| {
                let width = match self.page {
                    Page::New | Page::Confirm { .. } | Page::Schedule => 680.,
                    _ => 980.,
                };
                column(ui, width, |ui| self.notifications(ui));
                if self.job.as_ref().is_some_and(|job| !job.scheduled) {
                    // The worker owns the reviewed plan. Do not generate another one behind it.
                    return;
                }
                ui.scope(|ui| {
                    let result = if matches!(self.page, Page::Compare | Page::Inspect) {
                        self.current.as_ref().map(|o| o.entry.id.as_str())
                    } else {
                        None
                    };
                    egui::ScrollArea::vertical()
                        .id_salt(("main-page", self.page, result))
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.add_space(10.);
                            column(ui, width, |ui| match self.page {
                                Page::Snapshots => self.snapshots(ui),
                                Page::Library => self.library_page(ui),
                                Page::New => self.editor_page(ui, false),
                                Page::Schedule => self.editor_page(ui, true),
                                Page::Confirm { schedule } => self.confirm_page(ui, schedule),
                                Page::Inspect | Page::Compare => self.results(ui),
                            });
                            ui.add_space(25.);
                        });
                });
            });
        if let Some(form) = &mut self.review {
            let mut open = true;
            egui::Window::new("Human review").open(&mut open).default_width(510.).vscroll(true).show(root.ctx(),|ui|{
                ui.label(format!("{} · attempt {}",form.task,form.attempt));
                if ui.add(egui::TextEdit::singleline(&mut form.name).hint_text("Reviewer name")).changed() {
                    form.error = None;
                }
                for (i,(rule,mark)) in form.rules.iter().zip(&mut form.marks).enumerate(){
                    ui.checkbox(&mut mark.pass,format!("{}  {rule}",i+1));
                    let evidence = egui::TextEdit::multiline(&mut mark.evidence)
                        .desired_rows(2)
                        .desired_width(f32::INFINITY)
                        .hint_text("Supporting evidence required for each decision");
                    if ui.add(evidence).changed() {
                        form.error = None;
                    }
                }
                hint(ui,"Check each criterion that passed. This saves a new snapshot and preserves the original verdict.");
                if primary(ui,"Save review"){self.action=Some(Action::SubmitReview);}
                if let Some(error)=&form.error { ui.colored_label(BAD,error); }
            });
            if !open {
                self.review = None;
            }
        }
    }

    fn notifications(&mut self, ui: &mut Ui) {
        if self.preferences_issue {
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(
                    BAD,
                    "Could not read preferences.json. Started with offline defaults.",
                );
                if ui
                    .add_enabled(
                        self.job.is_none() && self.timer.is_none(),
                        egui::Button::new("Keep old file and reset defaults"),
                    )
                    .clicked()
                {
                    self.action = Some(Action::ResetDefaults);
                }
            });
        }
        if let Some((text, error)) = &self.status {
            let mut close = false;
            ui.horizontal(|ui| {
                let width = (ui.available_width() - 90.).max(60.);
                ui.add_sized(
                    [width, 24.],
                    egui::Label::new(RichText::new(text).color(if *error { BAD } else { ACCENT }))
                        .truncate(),
                )
                .on_hover_text(text);
                close = ui.small_button("Dismiss").clicked();
            });
            if close {
                self.status = None;
            }
        }
        if let Some(job) = &self.job {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(format!("Evaluating {} / {}", job.progress, job.total));
                if ui.button("Stop after request").clicked() {
                    self.action = Some(Action::Stop);
                }
            });
            if !job.scheduled {
                hint(
                    ui,
                    format!(
                        "{}  /  {}",
                        editor::provider_label(self.editor.provider),
                        self.editor.name
                    ),
                );
            }
            ui.add(egui::ProgressBar::new(
                job.progress as f32 / job.total.max(1) as f32,
            ));
        }
    }

    fn snapshots(&mut self, ui: &mut Ui) {
        // Interrupted work takes precedence over the first-run message.
        for path in &self.history.pending {
            panel(ui, |ui| {
                sub(ui, "Unfinished snapshot");
                hint(ui, path.display().to_string());
                hint(
                    ui,
                    "When the run has stopped you can save the answers collected so far. No new requests will be sent.",
                );
                if ui.button("Recover offline").clicked() {
                    self.action = Some(Action::Recover(path.clone()));
                }
            });
        }
        if !self.history.cache_available {
            ui.colored_label(BAD, "Index unavailable. Reading local files directly.");
        }
        for path in &self.history.invalid {
            ui.colored_label(BAD, format!("Invalid snapshot · {}", path.display()));
        }
        if !self.history.duplicates.is_empty() {
            ui.collapsing("Duplicate files counted once", |ui| {
                for path in &self.history.duplicates {
                    hint(ui, path.display().to_string());
                }
            });
        }
        if let Some(base) = &self.baseline
            && !self.history.entries.is_empty()
        {
            ui.horizontal_wrapped(|ui| {
                label(
                    ui,
                    if base.entry.partial() {
                        "PARTIAL BASELINE"
                    } else {
                        "BASELINE"
                    },
                );
                ui.label(&base.entry.model);
                hint(ui, utc(base.entry.time_ms));
                if ui.button("Unpin").clicked() {
                    self.action = Some(Action::Unpin);
                }
            });
        }
        if self.history.entries.is_empty() {
            ui.add_space((ui.ctx().content_rect().height() * 0.13).clamp(12., 148.));
            ui.vertical_centered(|ui| {
                snapshot_mark(ui);
                ui.add_space(10.);
                ui.label(RichText::new("Take your first snapshot").size(33.).strong());
                hint(
                    ui,
                    "Test a model today. Repeat the test later to see what changed.",
                );
                ui.add_space(10.);
                if primary(ui, "New snapshot") {
                    self.navigate(Page::New);
                }
                if ui
                    .link("Run offline example")
                    .on_hover_text("Two simulated snapshots. No key or network needed.")
                    .clicked()
                {
                    self.action = Some(Action::Demo);
                }
            });
            return;
        }
        ui.horizontal(|ui| {
            title(ui, "Snapshots");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if primary(ui, "New snapshot") {
                    self.navigate(Page::New);
                }
                if ui.button("Compare").clicked() {
                    self.navigate(Page::Compare);
                }
            });
        });
        let rows = &self.history.entries;
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.search)
                    .hint_text("Search model or provider")
                    .desired_width(270.),
            );
            ui.colored_label(MUTED, format!("{} saved locally", rows.len()))
                .on_hover_text(self.home.snapshots().display().to_string());
        });
        if let Some(last) = rows.last()
            && last.series.is_some()
        {
            let series = rows
                .iter()
                .filter(|e| e.series == last.series)
                .collect::<Vec<_>>();
            if series.len() >= 2 {
                ui.collapsing("Score history", |ui| trend_chart(ui, &series));
            }
        }
        let query = self.search.trim().to_lowercase();
        let mut found = false;
        panel(ui, |ui| {
            for row in rows.iter().rev().filter(|e| {
                query.is_empty()
                    || format!("{} {}", e.model, e.provider)
                        .to_lowercase()
                        .contains(&query)
            }) {
                if found {
                    ui.separator();
                }
                found = true;
                ui.push_id(&row.id, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(&row.model).size(17.).strong());
                        hint(ui, format!("{}   ·   {}", row.provider, utc(row.time_ms)));
                        if row.simulated {
                            badge(ui, "SIMULATED", false);
                        }
                        if row.partial() {
                            badge(ui, "PARTIAL", true);
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("Inspect").clicked() {
                            self.action = Some(Action::Open(row.path.clone()));
                        }
                        if self.baseline.as_ref().is_some_and(|b| b.entry.id == row.id) {
                            badge(ui, "BASELINE", false);
                        } else if ui.button("Pin baseline").clicked() {
                            self.action = Some(Action::Pin(row.path.clone()));
                        }
                        for (name, score, c) in [
                            ("Replay", row.replay, row.replay_coverage),
                            ("Fresh", row.fresh, row.fresh_coverage),
                        ] {
                            if c.total > 0 {
                                ui.colored_label(
                                    MUTED,
                                    format!(
                                        "{name} {}  ·  {}/{} graded",
                                        pct(score),
                                        c.graded,
                                        c.total
                                    ),
                                )
                                .on_hover_text(c.label());
                            }
                        }
                    });
                });
            }
            if !found {
                hint(ui, "No matching snapshots.");
            }
        });
    }
}
