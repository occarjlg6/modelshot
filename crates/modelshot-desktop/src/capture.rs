//! The new snapshot, recheck and schedule forms, and the review step that
//! every hosted or local run passes through before anything is sent.
use super::*;
use crate::icons::{self, Icon};
use eframe::egui::{Margin, RichText, Ui};
use modelshot_core::bench::{Plan, Track};
use modelshot_engine::{billing_note, display, estimate, storage::utc};

impl App {
    pub(super) fn editor_page(&mut self, ui: &mut Ui, scheduling: bool) {
        if scheduling && let Some(timer) = &self.timer {
            title(ui, "Schedule");
            ui.add_space(space::S);
            card(ui, |ui| {
                ui.horizontal(|ui| {
                    heading(ui, "Schedule active");
                    tag(ui, "Running", Tone::Accent);
                });
                fact(
                    ui,
                    "Model",
                    format!(
                        "{}  /  {}",
                        editor::provider_label(timer.model.provider),
                        timer.model.requested
                    ),
                );
                fact(
                    ui,
                    "Progress",
                    format!("{} runs started", timer.clock.count()),
                );
                if let Some(delay) = timer.clock.wait(Instant::now()) {
                    fact(
                        ui,
                        "Next run",
                        format!("Next run in {} seconds", delay.as_secs()),
                    );
                }
                if let Some(remaining) = timer.clock.remaining() {
                    fact(
                        ui,
                        "Spending stop",
                        format!("Stop after another USD {remaining} is reported."),
                    );
                }
                hint(
                    ui,
                    "Keep the app open. Results are saved to Snapshots without changing the page you are on.",
                );
                ui.add_space(space::XS);
                if secondary(ui, "Stop schedule").clicked() {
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
        let (name, intro) = if scheduling {
            (
                "Schedule rechecks",
                "Repeat a baseline's benchmark automatically, for as long as this app stays open.",
            )
        } else if paired {
            (
                "Recheck snapshot",
                "Ask the baseline's questions again with the same settings, then compare the two snapshots.",
            )
        } else {
            (
                "New snapshot",
                "Ask a model a set of questions and save its answers and scores on this computer.",
            )
        };
        title(ui, name);
        hint(ui, intro);
        if paired {
            ui.add_space(space::S);
            let known = self.baseline.clone().filter(|_| base.is_some());
            egui::Frame::new()
                .fill(SUNKEN)
                .corner_radius(8)
                .inner_margin(Margin::symmetric(12, 5))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        if let Some(b) = &known {
                            icons::icon(ui, Icon::Baseline, 16., ACCENT);
                            ui.label(RichText::new("Baseline").color(SECONDARY));
                            ui.label(&b.entry.model);
                            ui.label(RichText::new(when(b.entry.time_ms)).size(13.).color(MUTED))
                                .on_hover_text(utc(b.entry.time_ms));
                            if b.entry.simulated {
                                tag(ui, "Simulated", Tone::Neutral);
                            }
                            if b.entry.partial() {
                                tag(ui, "Partial", Tone::Warn);
                            }
                        } else {
                            ui.label(
                                RichText::new("Choose a saved snapshot to repeat its benchmark.")
                                    .color(SECONDARY),
                            );
                        }
                        if scheduling && secondary(ui, "Choose baseline…").clicked() {
                            self.action = Some(Action::Dialog(Picker::Pin));
                        }
                        if !scheduling
                            && quiet(ui, "Start new instead")
                                .on_hover_text(
                                    "Leave the recheck and return to your own new snapshot form.",
                                )
                                .clicked()
                        {
                            self.restore_draft();
                        }
                    });
                });
            if base.is_none() || !self.editor.paired {
                if scheduling && base.is_none() {
                    hint(
                        ui,
                        "You can also pin a baseline from the Snapshots list. A schedule repeats that snapshot's questions.",
                    );
                }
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
        section(ui, "Model");
        self.editor.provider_ui(ui);
        if provider != self.editor.provider {
            self.status = None;
        }
        if scheduling {
            section(ui, "Timing");
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = space::M;
                cell(ui, 120., "Every", |ui| {
                    ui.add(input(&mut self.every).desired_width(f32::INFINITY));
                });
                cell(ui, 90., "Runs", |ui| {
                    number(ui, &mut self.count, 1..=100_000);
                });
                cell(ui, 140., "First run", |ui| {
                    ui.checkbox(&mut self.start_now, "Start now");
                });
            });
            hint(
                ui,
                "Use 30m, 6h or 7d. Keep the app open. Missed runs are skipped.",
            );
        } else if !paired {
            section(ui, "Benchmark");
            if self.editor.benchmark_ui(ui) {
                self.action = Some(Action::Dialog(Picker::SelectPack));
            }
        }
        ui.add_space(space::XS);
        // Offer the disclosure only when it has something to show.
        let advanced = self.editor.provider.local()
            || self.editor.provider.remote()
            || !scheduling && (!paired || !fixed);
        if advanced {
            disclosure(ui, "advanced-settings", "Advanced settings", |ui| {
                self.editor.advanced(ui, scheduling, fixed);
                if !scheduling
                    && !paired
                    && !self.preferences_issue
                    && self.editor.settings.pack.is_none()
                {
                    ui.add_space(space::XS);
                    ui.horizontal_wrapped(|ui| {
                        if secondary(ui, "Save defaults").clicked() {
                            self.action = Some(Action::SaveDefaults);
                        }
                        hint(
                            ui,
                            "Remembers this form for next time. Permissions and keys are never saved.",
                        );
                    });
                }
            });
        }

        let provider = self.editor.provider;
        let preview = if scheduling {
            base.map(|r| &r.run().plan)
        } else {
            match self.editor.preview(base) {
                Ok(plan) => Some(plan),
                Err(e) => {
                    callout(ui, Tone::Bad, &e.to_string());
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
        ui.add_space(space::XS);
        divider(ui);
        ui.add_space(space::XS);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!("{mix}{attempts}")).color(SECONDARY));
            explain(
                ui,
                "Replay questions are repeated word for word in every recheck, so their answers can be compared one to one. Fresh questions are newly generated each time, which shows whether a result holds on questions the model has not seen in an earlier snapshot.",
            );
        });
        let code = plan.settings.code;
        if plan.settings.pack.is_some() || !provider.remote() && !provider.local() {
            prompts(ui, plan, scheduling);
        }
        if self.editor.paired
            && base.is_some_and(|r| r.run().simulated != (provider == Provider::Mock))
        {
            callout(
                ui,
                Tone::Bad,
                "A simulation cannot be compared with a real run.",
            );
        }
        if scheduling && provider == Provider::Manual {
            callout(
                ui,
                Tone::Neutral,
                "Manual imports cannot run on a schedule. Choose another provider.",
            );
            return;
        }
        if !scheduling && code && !provider.remote() && !provider.local() {
            sandbox(ui, &mut self.editor.execute);
        }
        ui.add_space(space::S);
        let named = !self.editor.name.trim().is_empty();
        if provider == Provider::Manual {
            hint(
                ui,
                "Prepare a sheet, fill in the answers and import it with the original private companion in place.",
            );
            ui.horizontal(|ui| {
                ui.add_enabled_ui(named, |ui| {
                    if primary(ui, "Import answers…").clicked() {
                        self.action = Some(Action::Dialog(Picker::Import));
                    }
                });
                if companion(ui, "Prepare answer sheet…").clicked() {
                    self.action = Some(Action::Dialog(Picker::Prepare));
                }
            });
            if !named {
                hint(ui, "Enter a model name to import answers.");
            }
        } else if !scheduling && provider == Provider::Mock {
            ui.horizontal(|ui| {
                if primary(ui, "Capture snapshot").clicked() {
                    self.action = Some(Action::Capture);
                }
                hint(ui, "Simulated. Nothing is sent or billed.");
            });
        } else {
            if scheduling && schedule::interval(&self.every).is_err() {
                callout(
                    ui,
                    Tone::Bad,
                    "Enter an interval between 1 second and 365 days, such as 30m.",
                );
                return;
            }
            ui.horizontal(|ui| {
                ui.add_enabled_ui(named, |ui| {
                    if primary(
                        ui,
                        if scheduling {
                            "Review schedule"
                        } else {
                            "Review snapshot"
                        },
                    )
                    .clicked()
                    {
                        self.status = None;
                        self.page = Page::Confirm {
                            schedule: scheduling,
                        };
                    }
                });
                hint(
                    ui,
                    if !named {
                        "Enter a model identifier to continue."
                    } else if provider == Provider::Mock {
                        "Next: check the plan. Simulated runs send nothing."
                    } else {
                        "Next: check requests and limits. Nothing is sent yet."
                    },
                );
            });
        }
    }

    pub(super) fn confirm_page(&mut self, ui: &mut Ui, schedule: bool) {
        if icon_button(ui, Icon::Back, "Back", false).clicked() {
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
        hint(
            ui,
            "Nothing has been sent yet. Check what will be sent and what limits apply.",
        );
        ui.add_space(space::XS);
        let base = self.baseline.as_deref().and_then(Opened::study);
        let mut valid = false;
        let mut code = false;
        card(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 7.;
            fact(
                ui,
                "Model",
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
                fact(
                    ui,
                    "Schedule",
                    format!("{} runs every {} · {}", self.count, self.every, start),
                );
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
                    callout(ui, Tone::Neutral, billing_note(model.provider));
                    prompts(ui, plan, schedule);
                }
                Ok(plan.settings.code)
            };
            match check() {
                Ok(with_code) => {
                    code = with_code;
                    valid = true;
                }
                Err(e) => callout(ui, Tone::Bad, &e.to_string()),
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
        ui.add_space(space::S);
        ui.horizontal(|ui| {
            ui.add_enabled_ui(authorized, |ui| {
                if primary(
                    ui,
                    if schedule {
                        "Start schedule"
                    } else {
                        "Capture snapshot"
                    },
                )
                .clicked()
                {
                    self.action = Some(if schedule {
                        Action::Arm
                    } else {
                        Action::Capture
                    });
                }
            });
            if !authorized {
                hint(ui, "Complete the authorization above to continue.");
            }
        });
    }
}

/// Code execution is a separate, explicit permission. It is never preselected.
fn sandbox(ui: &mut Ui, allowed: &mut bool) {
    ui.add_space(space::XS);
    card(ui, |ui| {
        heading(ui, "Code execution");
        hint(
            ui,
            "This benchmark includes Rust submissions written by the model. They run only inside a Docker container with verified limits, never directly on this computer. Leave this off to save those answers without running them.",
        );
        ui.checkbox(
            allowed,
            "Run Rust submissions only with verified Docker limits",
        );
    });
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
    fact(
        ui,
        "Requests",
        format!("Up to {} {unit}{per}{total}", e.max_requests),
    );
    if model.provider.local() {
        let default = if model.provider == Provider::Ollama {
            "http://127.0.0.1:11434"
        } else {
            "http://127.0.0.1:8080"
        };
        fact(
            ui,
            "Destination",
            mono(model.endpoint.as_deref().unwrap_or(default)),
        );
    }
    if e.max_requests < plan.requests() as u64 {
        callout(ui, Tone::Bad, &e.coverage(plan));
    } else {
        hint(
            ui,
            "Retries count toward the request limit. Charges can vary.",
        );
    }
    if runs.is_some() && model.stop_at_usd.is_some() {
        hint(ui, "The USD threshold applies to the whole schedule.");
    }
    // Spending terms stay in view at the point of decision.
    callout(ui, Tone::Warn, billing_note(model.provider));
    if let Some(system) = &model.system_prompt {
        disclosure(ui, "review-system-prompt", "System prompt included", |ui| {
            code(ui, ui.scope_id().with("system-prompt"), system, None);
        });
    }
    disclosure(
        ui,
        "review-request-details",
        "Request details and questions",
        |ui| {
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
        },
    );
    Ok(())
}

fn prompts(ui: &mut Ui, plan: &Plan, schedule: bool) {
    let name = if schedule {
        "Benchmark details"
    } else {
        "Review questions"
    };
    disclosure(ui, ("plan-prompts", schedule), name, |ui| {
        hint(ui, display::design(plan));
        if schedule {
            hint(
                ui,
                "Replay questions repeat. Fresh questions are selected at run time.",
            );
            if let Some(pack) = &plan.settings.pack {
                let mut n = 0;
                for family in &pack.families {
                    for variant in &family.variants {
                        code(
                            ui,
                            ui.scope_id().with(("variant", n)),
                            &variant.prompt,
                            None,
                        );
                        n += 1;
                    }
                }
                return;
            }
        }
        for task in &plan.tasks {
            if !schedule || task.track == Track::Replay {
                ui.add_space(2.);
                ui.label(mono(&task.id).color(SECONDARY));
                code(
                    ui,
                    ui.scope_id().with(("prompt", &task.id)),
                    &task.prompt,
                    None,
                );
            }
        }
    });
}
