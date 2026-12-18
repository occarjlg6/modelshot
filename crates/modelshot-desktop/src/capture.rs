use super::*;
use eframe::egui::Ui;
use modelshot_core::bench::{Plan, Track};
use modelshot_engine::{billing_note, display, estimate, storage::utc};

impl App {
    pub(super) fn editor_page(&mut self, ui: &mut Ui, scheduling: bool) {
        if scheduling && let Some(timer) = &self.timer {
            panel(ui, |ui| {
                sub(ui, "Schedule active");
                ui.label(format!(
                    "{} / {}  ·  {} runs started",
                    timer.model.provider.name(),
                    timer.model.requested,
                    timer.clock.count()
                ));
                if let Some(delay) = timer.clock.wait(Instant::now()) {
                    hint(ui, format!("Next run in {} seconds", delay.as_secs()));
                }
                if let Some(remaining) = timer.clock.remaining() {
                    hint(
                        ui,
                        format!("Stop after another USD {remaining} is reported."),
                    );
                }
                if ui.button("Stop schedule").clicked() {
                    self.action = Some(Action::Stop);
                }
            });
            return;
        }
        if scheduling
            && !self.editor.paired
            && let Some(b) = self.baseline.clone()
            && let Some(record) = b.study()
        {
            self.edit_recheck(record);
        }
        let baseline = self.baseline.clone();
        let base = baseline.as_deref().and_then(Opened::study);
        let paired = scheduling || self.editor.paired;
        title(
            ui,
            if scheduling {
                "Schedule rechecks"
            } else if paired {
                "Recheck snapshot"
            } else {
                "New snapshot"
            },
        );
        if paired {
            ui.horizontal_wrapped(|ui| {
                if let Some(b) = self.baseline.as_ref().filter(|_| base.is_some()) {
                    label(ui, "BASELINE");
                    ui.label(&b.entry.model);
                    hint(ui, utc(b.entry.time_ms));
                    if b.entry.partial() {
                        badge(ui, "PARTIAL", true);
                    }
                } else {
                    hint(ui, "Choose a saved snapshot to repeat its benchmark.");
                }
                if scheduling && ui.button("Choose baseline…").clicked() {
                    self.action = Some(Action::Dialog(Picker::Pin));
                }
                if !scheduling && ui.button("Start new instead").clicked() {
                    self.restore_draft();
                }
            });
            if base.is_none() || !self.editor.paired {
                return;
            }
        }
        let fixed = if paired {
            base.and_then(|r| r.run().plan.settings.pack.as_ref())
        } else {
            self.editor.settings.pack.as_ref()
        }
        .is_some_and(|p| p.fixed());
        let provider = self.editor.provider;
        panel(ui, |ui| {
            self.editor.provider_ui(ui);
            if provider != self.editor.provider {
                self.status = None;
            }
            if scheduling {
                ui.horizontal_wrapped(|ui| {
                    ui.label("Every");
                    ui.add(egui::TextEdit::singleline(&mut self.every).desired_width(80.));
                    ui.label("Runs");
                    ui.add(egui::DragValue::new(&mut self.count).range(1..=100_000));
                    ui.checkbox(&mut self.start_now, "Start now");
                });
                hint(
                    ui,
                    "Use 30m, 6h or 7d. Keep the app open. Missed runs are skipped.",
                );
            } else if !paired && self.editor.benchmark_ui(ui) {
                self.action = Some(Action::Dialog(Picker::SelectPack));
            }
            ui.collapsing("Advanced settings", |ui| {
                self.editor.advanced(ui, scheduling, fixed);
                if !scheduling
                    && !paired
                    && !self.preferences_issue
                    && self.editor.settings.pack.is_none()
                    && ui.button("Save defaults").clicked()
                {
                    self.action = Some(Action::SaveDefaults);
                }
            });
        });

        let provider = self.editor.provider;
        let preview = if scheduling {
            base.map(|r| &r.run().plan)
        } else {
            match self.editor.preview(base) {
                Ok(plan) => Some(plan),
                Err(e) => {
                    ui.colored_label(BAD, e.to_string());
                    None
                }
            }
        };
        let Some(plan) = preview else {
            return;
        };
        let replay = plan
            .tasks
            .iter()
            .filter(|t| t.track == Track::Replay)
            .count();
        let fresh = plan.tasks.len() - replay;
        let mix = if fresh == 0 {
            format!("{replay} fixed questions · Replay only")
        } else {
            format!("On recheck, {replay} questions repeat and {fresh} are new.")
        };
        let attempts = if plan.repeats > 1 {
            format!("  ·  {} attempts", plan.requests())
        } else {
            String::new()
        };
        hint(ui, format!("{mix}{attempts}"));
        let code = plan.settings.code;
        if plan.settings.pack.is_some() || !provider.remote() && !provider.local() {
            prompts(ui, plan, scheduling);
        }
        if self.editor.paired
            && base.is_some_and(|r| r.run().simulated != (provider == Provider::Mock))
        {
            ui.colored_label(BAD, "A simulation cannot be compared with a real run.");
        }
        if scheduling && provider == Provider::Manual {
            hint(
                ui,
                "Manual imports cannot run on a schedule. Choose another provider.",
            );
            return;
        }
        if !scheduling && code && !provider.remote() && !provider.local() {
            sandbox(ui, &mut self.editor.execute);
        }
        if provider == Provider::Manual {
            hint(
                ui,
                "Prepare a sheet, fill in the answers and import it with the original private companion in place.",
            );
            ui.horizontal(|ui| {
                if ui.button("Prepare answer sheet…").clicked() {
                    self.action = Some(Action::Dialog(Picker::Prepare));
                }
                ui.add_enabled_ui(!self.editor.name.trim().is_empty(), |ui| {
                    if primary(ui, "Import answers…") {
                        self.action = Some(Action::Dialog(Picker::Import));
                    }
                });
            });
        } else if !scheduling && provider == Provider::Mock {
            if primary(ui, "Capture snapshot") {
                self.action = Some(Action::Capture);
            }
        } else {
            if scheduling && schedule::interval(&self.every).is_err() {
                ui.colored_label(
                    BAD,
                    "Enter an interval between 1 second and 365 days, such as 30m.",
                );
                return;
            }
            ui.add_enabled_ui(!self.editor.name.trim().is_empty(), |ui| {
                if primary(
                    ui,
                    if scheduling {
                        "Review schedule"
                    } else {
                        "Review snapshot"
                    },
                ) {
                    self.status = None;
                    self.page = Page::Confirm {
                        schedule: scheduling,
                    };
                }
            });
        }
    }

    pub(super) fn confirm_page(&mut self, ui: &mut Ui, schedule: bool) {
        ui.horizontal(|ui| {
            if ui.button("Back").clicked() {
                self.status = None;
                self.page = if schedule { Page::Schedule } else { Page::New };
            }
            title(
                ui,
                if schedule {
                    "Review schedule"
                } else {
                    "Review snapshot"
                },
            );
        });
        let base = self.baseline.as_deref().and_then(Opened::study);
        ui.spacing_mut().item_spacing.y = 7.;
        let mut valid = false;
        let mut code = false;
        panel(ui, |ui| {
            sub(
                ui,
                format!(
                    "{}  /  {}",
                    editor::provider_label(self.editor.provider),
                    self.editor.name.trim()
                ),
            );
            if schedule {
                let start = if self.start_now {
                    "starting now"
                } else {
                    "first run after one interval"
                };
                ui.label(format!(
                    "{} runs every {} · {}",
                    self.count, self.every, start
                ));
            }
            if self.editor.provider.remote() || self.editor.provider.local() {
                self.editor.limits(ui);
            }
            let mut check = || -> Result<bool> {
                let model = self.editor.model()?;
                let plan = if schedule {
                    let previous = base.ok_or("Choose a baseline first.")?;
                    if previous.run().simulated != (model.provider == Provider::Mock) {
                        return Err(
                            "Choose a provider matching the simulation type of the baseline."
                                .into(),
                        );
                    }
                    &previous.run().plan
                } else {
                    self.editor.preview(base)?
                };
                if model.provider != Provider::Mock {
                    review_requests(ui, plan, &model, schedule.then_some(self.count))?;
                } else {
                    prompts(ui, plan, schedule);
                }
                Ok(plan.settings.code)
            };
            match check() {
                Ok(with_code) => {
                    code = with_code;
                    valid = true;
                }
                Err(e) => {
                    ui.colored_label(BAD, e.to_string());
                }
            }
        });
        if !valid {
            self.editor.clear_permissions();
            return;
        }
        if code {
            sandbox(ui, &mut self.editor.execute);
        }
        let authorized = self.editor.authorize(ui, schedule);
        ui.add_enabled_ui(authorized, |ui| {
            if primary(
                ui,
                if schedule {
                    "Start schedule"
                } else {
                    "Capture snapshot"
                },
            ) {
                self.action = Some(if schedule {
                    Action::Arm
                } else {
                    Action::Capture
                });
            }
        });
    }
}

fn sandbox(ui: &mut Ui, allowed: &mut bool) {
    ui.checkbox(
        allowed,
        "Run Rust submissions only with verified Docker limits",
    );
}

fn review_requests(ui: &mut Ui, plan: &Plan, model: &Model, runs: Option<u32>) -> Result<()> {
    let e = estimate(model, plan)?;
    let per = if runs.is_some() { " per run" } else { "" };
    let total = runs
        .map(|n| {
            format!(
                " · {} maximum across the schedule",
                e.max_requests * u64::from(n)
            )
        })
        .unwrap_or_default();
    let unit = if e.max_requests == 1 {
        "request"
    } else {
        "requests"
    };
    ui.label(format!("Up to {} {unit}{per}{total}", e.max_requests));
    if e.max_requests < plan.requests() as u64 {
        ui.colored_label(BAD, e.coverage(plan));
    } else {
        hint(
            ui,
            "Retries count toward the request limit. Charges can vary.",
        );
    }
    if runs.is_some() && model.stop_at_usd.is_some() {
        hint(ui, "The USD threshold applies to the whole schedule.");
    }
    if model.provider.local() {
        let default = if model.provider == Provider::Ollama {
            "http://127.0.0.1:11434"
        } else {
            "http://127.0.0.1:8080"
        };
        ui.label(format!(
            "Destination · {}",
            model.endpoint.as_deref().unwrap_or(default)
        ));
    }
    hint(ui, billing_note(model.provider));
    if let Some(system) = &model.system_prompt {
        ui.collapsing("System prompt included", |ui| ui.monospace(system));
    }
    ui.collapsing("Request details and questions", |ui| {
        hint(
            ui,
            format!("Per run · at most {} output tokens.", e.max_output_tokens),
        );
        hint(
            ui,
            format!(
                "Full input about {} tokens at 4 bytes/token before wrappers.",
                e.estimated_input_tokens
            ),
        );
        for line in display::settings(model) {
            hint(ui, line);
        }
        prompts(ui, plan, runs.is_some());
    });
    Ok(())
}

fn prompts(ui: &mut Ui, plan: &Plan, schedule: bool) {
    ui.collapsing(
        if schedule {
            "Benchmark details"
        } else {
            "Review questions"
        },
        |ui| {
            hint(ui, display::design(plan));
            if schedule {
                hint(
                    ui,
                    "Replay questions repeat. Fresh questions are selected at run time.",
                );
                if let Some(pack) = &plan.settings.pack {
                    for family in &pack.families {
                        for variant in &family.variants {
                            ui.monospace(&variant.prompt);
                        }
                    }
                    return;
                }
            }
            for task in &plan.tasks {
                if !schedule || task.track == Track::Replay {
                    label(ui, &task.id);
                    ui.monospace(&task.prompt);
                }
            }
        },
    );
}
