use super::*;
use eframe::egui::{self, RichText, Ui};
use modelshot_core::{
    bench::Track,
    study::{Grade, Observation, Status},
};
use modelshot_engine::{billing_note, display, estimate, storage::utc};

impl App {
    pub fn display(&mut self, root: &mut Ui) {
        egui::Panel::left("sidebar")
            .exact_size(206.)
            .resizable(false)
            .frame(egui::Frame::new().fill(DARK).inner_margin(17))
            .show(root, |ui| {
                ui.add_space(7.);
                logo(ui);
                ui.add_space(30.);
                ui.label(RichText::new("WORKSPACE").color(MINT).size(11.).strong());
                for page in [
                    Page::Overview,
                    Page::New,
                    Page::History,
                    Page::Inspect,
                    Page::Compare,
                    Page::Schedule,
                    Page::Library,
                ] {
                    let selected = self.page == page;
                    let btn = egui::Button::new(
                        RichText::new(page.title()).size(15.).color(if selected {
                            DARK
                        } else {
                            WHITE
                        }),
                    )
                    .fill(if selected { MINT } else { DARK })
                    .stroke(egui::Stroke::NONE)
                    .corner_radius(7);
                    if ui.add_sized([ui.available_width(), 37.], btn).clicked() {
                        self.page = page;
                        self.status = None;
                    }
                }
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.add_space(4.);
                    ui.label(
                        RichText::new(format!(
                            "v{}   ·   Local storage",
                            env!("CARGO_PKG_VERSION")
                        ))
                        .color(MINT)
                        .small(),
                    );
                    if self.timer.is_some() {
                        ui.label(RichText::new("Schedule active").color(MINT));
                    }
                    if let Some(b) = &self.baseline {
                        ui.label(RichText::new(&b.entry.model).color(WHITE).strong());
                        ui.label(
                            RichText::new(if b.entry.partial() {
                                "PARTIAL BASELINE"
                            } else {
                                "PINNED BASELINE"
                            })
                            .color(MINT)
                            .small(),
                        );
                        if ui.link(RichText::new("Unpin").color(MINT)).clicked() {
                            self.action = Some(Action::Unpin);
                        }
                    }
                });
            });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(BG)
                    .inner_margin(egui::Margin::symmetric(30, 24)),
            )
            .show(root, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(self.page.title()).size(29.).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Open snapshot…").clicked() {
                            self.action = Some(Action::Dialog(Picker::Open));
                        }
                        if self.page != Page::New && primary(ui, "New snapshot") {
                            self.page = Page::New;
                        }
                    });
                });
                ui.add_space(5.);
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
                // Reserve a status line. Messages and changing previews must
                // not move the primary action just as the user presses it.
                ui.allocate_ui(egui::vec2(ui.available_width(), 26.), |ui| {
                    ui.set_min_height(26.);
                    if let Some((text, error)) = &self.status {
                        let mut close = false;
                        ui.horizontal(|ui| {
                            let width = (ui.available_width() - 90.).max(60.);
                            ui.add_sized(
                                [width, 24.],
                                egui::Label::new(RichText::new(text).color(if *error {
                                    BAD
                                } else {
                                    ACCENT
                                }))
                                .truncate(),
                            )
                            .on_hover_text(text);
                            close = ui.small_button("Dismiss").clicked();
                        });
                        if close {
                            self.status = None;
                        }
                    }
                });
                if let Some(job) = &self.job {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(format!("Evaluating {} / {}", job.progress, job.total));
                        if ui.button("Stop after request").clicked() {
                            self.action = Some(Action::Stop);
                        }
                    });
                    ui.add(egui::ProgressBar::new(
                        job.progress as f32 / job.total.max(1) as f32,
                    ));
                }
                ui.add_enabled_ui(self.job.as_ref().is_none_or(|j| j.scheduled), |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt(("main-page", self.page.title()))
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.add_space(3.);
                            match self.page {
                                Page::Overview => self.overview(ui),
                                Page::Library => self.library_page(ui),
                                Page::New => self.editor_page(ui, false),
                                Page::Schedule => self.editor_page(ui, true),
                                Page::History => self.history_page(ui),
                                Page::Inspect => self.evidence(ui),
                                Page::Compare => self.compare_page(ui),
                            }
                            ui.add_space(30.);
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
                    if ui.add(egui::TextEdit::multiline(&mut mark.evidence).desired_rows(2).desired_width(f32::INFINITY).hint_text("Supporting evidence required for each decision")).changed() {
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

    fn overview(&mut self, ui: &mut Ui) {
        let rows = &self.history.entries;
        if let Some(last) = rows.last() {
            ui.horizontal_wrapped(|ui| {
                sub(ui, &last.model);
                if last.simulated {
                    ui.colored_label(ACCENT, "SIMULATED");
                }
                if last.partial() {
                    ui.colored_label(BAD, "PARTIAL · excluded from trends");
                }
                hint(
                    ui,
                    format!("Most recent  ·  {}  ·  {}", last.kind, utc(last.time_ms)),
                );
            });
            ui.columns(3, |cols| {
                card(
                    &mut cols[0],
                    "Replay score",
                    pct(last.replay),
                    &last.replay_coverage.label(),
                );
                card(
                    &mut cols[1],
                    "Fresh score",
                    pct(last.fresh),
                    &last.fresh_coverage.label(),
                );
                card(
                    &mut cols[2],
                    "Local snapshots",
                    rows.len().to_string(),
                    "All models",
                );
            });
            let series = rows
                .iter()
                .filter(|e| last.series.is_some() && e.series == last.series)
                .collect::<Vec<_>>();
            if series.len() >= 2 {
                panel(ui, |ui| trend_chart(ui, &series));
            }
        } else {
            egui::Frame::new().fill(egui::Color32::from_rgb(223,241,231)).corner_radius(14).inner_margin(24).show(ui,|ui|{
                ui.set_min_width(ui.available_width());
                label(ui,"YOUR FIRST BENCHMARK");
                ui.label(RichText::new("See what changed, answer by answer.").size(26.).strong());
                hint(ui,"Start with two simulated runs. Explore how the same model can pass one task and fail another, then follow each score back to its evidence.");
                ui.add_space(4.);
                ui.horizontal(|ui|{
                    if primary(ui,"Run offline example"){self.action=Some(Action::Demo);}
                    if ui.button("Choose a model").clicked(){self.page=Page::New;}
                });
                hint(ui,"Example files stay separate from History. No API key or network required.");
            });
            ui.add_space(7.);
            ui.columns(2,|cols|{
                panel(&mut cols[0],|ui|{
                    label(ui,"01    REPLAY");
                    sub(ui,"Repeat the same prompts");
                    hint(ui,"Compare identical tasks side by side, including the raw answers and every scoring criterion.");
                });
                panel(&mut cols[1],|ui|{
                    label(ui,"02    FRESH");
                    sub(ui,"Try new examples");
                    hint(ui,"Compare newly generated tasks within matching categories, skills and difficulty levels.");
                });
            });
        }
        ui.add_space(7.);
        ui.horizontal(|ui| {
            sub(ui, "Recent snapshots");
            if ui.button("View history").clicked() {
                self.page = Page::History;
            }
        });
        if rows.is_empty() {
            panel(ui, |ui| {
                hint(
                    ui,
                    "No snapshots yet. Open or drop a .modelshot file to inspect it.",
                )
            });
        }
        for entry in rows.iter().rev().take(5) {
            history_row(ui, entry, &mut self.action, self.baseline.as_deref());
        }
    }

    fn history_page(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.search)
                    .hint_text("Search model or provider")
                    .desired_width(260.),
            );
            if ui.button("Rebuild index").clicked() {
                self.action = Some(Action::Refresh);
            }
            if ui.button("Run example").clicked() {
                self.action = Some(Action::Demo);
            }
        });
        hint(
            ui,
            format!(
                "{} distinct snapshots  ·  {}",
                self.history.entries.len(),
                self.home.snapshots().display()
            ),
        );
        if !self.history.cache_available {
            ui.colored_label(BAD, "Index unavailable. Reading local files directly.");
        }
        for path in &self.history.pending {
            panel(ui, |ui| {
                label(ui, "ACTIVE OR INTERRUPTED CAPTURE");
                ui.label(path.display().to_string());
                hint(
                    ui,
                    "After capture stops, recover the completed answers and archive the checkpoint locally. No requests are sent.",
                );
                if ui.button("Recover offline").clicked() {
                    self.action = Some(Action::Recover(path.clone()));
                }
            });
        }
        for path in &self.history.duplicates {
            hint(
                ui,
                format!("Duplicate snapshot counted once  ·  {}", path.display()),
            );
        }
        for path in &self.history.invalid {
            ui.colored_label(BAD, format!("Invalid snapshot: {}", path.display()));
        }
        let search = self.search.to_lowercase();
        for row in self.history.entries.iter().rev().filter(|e| {
            format!("{} {}", e.model, e.provider)
                .to_lowercase()
                .contains(&search)
        }) {
            history_row(ui, row, &mut self.action, self.baseline.as_deref());
        }
    }

    fn editor_page(&mut self, ui: &mut Ui, scheduling: bool) {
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
        let base = self.baseline.as_deref().and_then(Opened::study);
        if (scheduling || self.editor.paired)
            && self.baseline.as_ref().is_some_and(|b| b.entry.partial())
        {
            ui.colored_label(
                BAD,
                "PARTIAL baseline · some comparisons may be missing or biased.",
            );
        }
        if ui.input(|i| {
            i.events.iter().any(|e| {
                matches!(
                    e,
                    egui::Event::Text(_)
                        | egui::Event::Paste(_)
                        | egui::Event::Key {
                            key: egui::Key::Backspace | egui::Key::Delete,
                            pressed: true,
                            ..
                        }
                )
            })
        }) {
            self.status = None;
        }
        if scheduling {
            panel(ui, |ui| {
                sub(ui, "Automatic rechecks");
                hint(
                    ui,
                    "Keep this app open. Missed intervals are skipped and only one run can be active. A restart clears the schedule and permissions.",
                );
                ui.horizontal_wrapped(|ui| {
                    if let Some(record) = base {
                        ui.label(format!("Baseline  ·  {}", record.run().model.requested));
                    }
                    if ui.button("Choose baseline…").clicked() {
                        self.action = Some(Action::Dialog(Picker::Pin));
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label("Every");
                    ui.add(egui::TextEdit::singleline(&mut self.every).desired_width(80.));
                    ui.label("Runs");
                    ui.add(egui::DragValue::new(&mut self.count).range(1..=100_000));
                    ui.checkbox(&mut self.start_now, "Start now");
                });
                hint(
                    ui,
                    "Use an interval like 30m, 6h, 7d or 2w. A spending threshold applies to this session.",
                );
                if base.is_some_and(|r| r.run().plan.settings.code) {
                    ui.checkbox(
                        &mut self.editor.execute,
                        "Run Rust submissions only with verified Docker limits",
                    );
                }
            });
        }
        panel(ui, |ui| {
            sub(ui, "Model");
            let previous = self.editor.provider;
            self.editor.provider_ui(ui);
            if previous != self.editor.provider {
                self.status = None;
            }
        });
        if !scheduling {
            panel(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    sub(ui, "Benchmark preset");
                    if ui.button("Browse or create benchmarks…").clicked() {
                        self.page = Page::Library;
                    }
                });
                hint(
                    ui,
                    "First capture creates both tracks. Recheck repeats Replay and draws comparable new Fresh tasks. Fixed packs use Replay only.",
                );
                if self.editor.suite_ui(
                    ui,
                    base.is_some(),
                    base.is_some_and(|r| {
                        r.run()
                            .plan
                            .settings
                            .pack
                            .as_ref()
                            .is_some_and(|p| p.fixed())
                    }),
                ) {
                    self.action = Some(Action::Dialog(Picker::SelectPack));
                }
            });
        }
        let model = self.editor.model();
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
        if let Some(plan) = preview {
            ui.label(display::design(plan));
            if let Some(pack) = &plan.settings.pack {
                ui.collapsing(format!("Review prompts · {} v{}",pack.name,pack.version),|ui|{
                    hint(ui,"Only the selected prompts plus any system prompt are sent for evaluation. References stay local.");
                    if scheduling {
                        hint(ui,"Scheduled runs may draw from any of these variants.");
                        for f in &pack.families {
                            for v in &f.variants {
                                ui.monospace(&v.prompt);
                            }
                        }
                    } else {
                        for task in &plan.tasks {
                            ui.label(&task.id);
                            ui.monospace(&task.prompt);
                        }
                    }
                });
            }
            if let Ok(model) = model
                && (model.provider.remote() || model.provider.local())
                && let Ok(e) = estimate(&model, plan)
            {
                ui.colored_label(
                    if e.max_requests < plan.requests() as u64 {
                        BAD
                    } else {
                        INK
                    },
                    e.coverage(plan),
                );
                hint(
                    ui,
                    format!(
                        "Per run · up to {} requests and {} output tokens. Full representative plan input ≈ {} tokens at 4 bytes/token before wrappers.",
                        e.max_requests, e.max_output_tokens, e.estimated_input_tokens
                    ),
                );
            }
        }
        if self.editor.provider == Provider::Manual {
            if scheduling {
                hint(
                    ui,
                    "Manual imports require a person. Choose another provider for scheduled runs.",
                );
                return;
            }
            hint(
                ui,
                "Prepare a sheet, complete the answer fields, then import it with the original private companion in place. Enter a model name before importing.",
            );
            ui.horizontal(|ui| {
                if ui.button("Prepare answer sheet…").clicked() {
                    self.action = Some(Action::Dialog(Picker::Prepare));
                }
                if primary(ui, "Import answers…") {
                    self.action = Some(Action::Dialog(Picker::Import));
                }
            });
            return;
        }
        ui.horizontal_wrapped(|ui| {
            if scheduling {
                if base.is_none() {
                    hint(ui, "Choose a version 2 baseline to enable scheduling.");
                } else if primary(ui, "Start schedule") {
                    self.action = Some(Action::Arm);
                }
            } else {
                if primary(ui, "Capture snapshot") {
                    self.action = Some(Action::Capture);
                }
                if ui
                    .add_enabled(!self.preferences_issue, egui::Button::new("Save defaults"))
                    .clicked()
                {
                    self.action = Some(Action::SaveDefaults);
                }
            }
        });
    }

    fn export_controls(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            let comparison = self.page == Page::Compare;
            if ui
                .button(if comparison {
                    "Export comparison HTML…"
                } else {
                    "Export snapshot HTML…"
                })
                .clicked()
            {
                self.action = Some(Action::Dialog(Picker::Export));
            }
            ui.checkbox(&mut self.redact, "Aggregate only");
            ui.add_enabled_ui(!self.redact, |ui| {
                ui.checkbox(&mut self.include_history, "Include history");
            });
        });
        let id = |o: &Arc<Opened>| {
            format!(
                "{} · {} · {}",
                o.entry.model,
                utc(o.entry.time_ms),
                o.entry.id.chars().take(10).collect::<String>()
            )
        };
        if let Some(current) = &self.current {
            if self.page == Page::Compare
                && let Some(base) = &self.baseline
            {
                hint(
                    ui,
                    format!("Both snapshots · {} → {}", id(base), id(current)),
                );
            } else {
                hint(ui, format!("One snapshot · {}", id(current)));
            }
        }
        if self.include_history && !self.redact {
            hint(
                ui,
                "History adds trend values only. It does not add other snapshots’ answers.",
            );
        }
        hint(
            ui,
            if self.redact {
                "Only aggregate results will be exported. Identity, billing and source text are omitted."
            } else {
                "Full reports contain private prompts, responses, settings and review evidence."
            },
        );
    }

    fn evidence(&mut self, ui: &mut Ui) {
        let Some(opened) = self.current.clone() else {
            hint(
                ui,
                "Open a snapshot or select one from History to inspect its evidence.",
            );
            return;
        };
        let row = &opened.entry;
        sub(
            ui,
            format!(
                "{} / {}{}",
                row.provider,
                row.model,
                if row.simulated {
                    "   ·   SIMULATED"
                } else {
                    ""
                }
            ),
        );
        hint(
            ui,
            format!(
                "{}   ·   SHA-256 verified   ·   {}",
                utc(row.time_ms),
                row.kind
            ),
        );
        ui.horizontal_wrapped(|ui| {
            if ui.button("Pin baseline").clicked() {
                self.action = Some(Action::Pin(row.path.clone()));
            }
            if opened.study().is_some() {
                if ui.button("Recheck").clicked() {
                    self.action = Some(Action::Recheck);
                }
                if ui.button("Regrade offline").clicked() {
                    self.action = Some(Action::Regrade);
                }
            }
        });
        self.export_controls(ui);
        let Some(record) = opened.study() else {
            if let Document::Demo(r) = &opened.document {
                for e in &r.run().evaluations {
                    panel(ui, |ui| {
                        sub(
                            ui,
                            format!(
                                "{}    {}/{}",
                                e.challenge.id, e.score.awarded, e.score.maximum
                            ),
                        );
                        ui.monospace(&e.challenge.prompt);
                        ui.label(format!(
                            "Expected {:?}   Actual {:?}",
                            e.challenge.expected, e.raw_response
                        ));
                        hint(ui, &e.challenge.rationale);
                    });
                }
            }
            return;
        };
        if let Some(summary) = &opened.summary {
            let op = &summary.operations;
            ui.columns(3, |c| {
                card(
                    &mut c[0],
                    "Replay",
                    pct(row.replay),
                    &row.replay_coverage.label(),
                );
                card(
                    &mut c[1],
                    if row.fresh_coverage.total == 0 {
                        "Fresh · fixed pack"
                    } else {
                        "Fresh"
                    },
                    pct(row.fresh),
                    &row.fresh_coverage.label(),
                );
                card(
                    &mut c[2],
                    "Reported USD",
                    op.known_usd.map_or("—".into(), |u| u.to_string()),
                    if op.unreported > 0 || op.linked_billing {
                        "Total unavailable"
                    } else {
                        "Provider charges"
                    },
                );
            });
            if row.partial() {
                ui.colored_label(BAD, "PARTIAL · scores exclude missing or ungraded answers.");
            }
            hint(ui, display::statuses(op));
            let failures = record
                .run()
                .rows()
                .filter(|(t, o)| {
                    o.effective(t, None)
                        .is_some_and(|g| g.passed() == Some(false))
                })
                .count();
            let coverage = summary.coverage();
            ui.label(format!(
                "{} graded · {} below full credit · {} skipped or ungraded",
                coverage.graded,
                failures,
                coverage.total - coverage.graded
            ));
            ui.collapsing("Performance by skill and repeated attempts",|ui|{
                for g in summary.groups.iter().filter(|g|g.skill.is_some()) {
                    ui.label(format!("{} · {} / {} · {} · {} · mean within-task range {}",g.track.label(),g.category.as_deref().unwrap_or_default(),g.skill.as_deref().unwrap_or_default(),pct(g.mean),g.coverage().label(),pct(g.repeat_variation)));
                    if let Some(w)=g.saturation {ui.colored_label(BAD,w);}
                }
                hint(ui,"Range is the highest minus lowest graded score per task, averaged over tasks with multiple grades. Extreme scores may limit sensitivity.");
            });
            hint(ui, billing_note(record.run().model.provider));
            for judge in &summary.judging {
                ui.label(format!(
                    "AI judge history · {} · {} responses · {} unusable verdicts",
                    judge.provider.name(),
                    judge.operations.responses,
                    judge.failed_verdicts
                ));
                hint(ui, billing_note(judge.provider));
                let op = &judge.operations;
                if let Some(known) = op.known_usd {
                    hint(
                        ui,
                        format!(
                            "Reported USD {known}{}",
                            if op.unreported != 0 || op.linked_billing {
                                " (partial)"
                            } else {
                                ""
                            }
                        ),
                    );
                } else {
                    hint(ui, "Exact judge spending unavailable.");
                }
            }
            ui.collapsing("Model identity, usage and configuration", |ui| {
                let plan = &record.run().plan;
                ui.label(format!(
                    "Replay seed {} · fresh seed {} · {} attempts per task",
                    plan.replay_seed, plan.fresh_seed, plan.repeats
                ));
                if let Some(pack) = &plan.settings.pack {
                    ui.label(format!("Benchmark · {} v{}", pack.name, pack.version));
                    if let Some(m) = &pack.manifest {
                        ui.label(format!("{} · {}", m.author, m.license));
                        ui.label(&m.source);
                        ui.label(format!("Selection · {}", m.selection));
                        ui.monospace(format!("SHA-256 · {}", m.sha256));
                    }
                }
                for row in display::settings(&record.run().model) {
                    ui.label(row);
                }
                for id in &op.identities {
                    ui.label(format!(
                        "Returned {} · version {} · host {}",
                        display::value(id.returned.as_deref()),
                        display::value(id.version.as_deref()),
                        display::value(id.host.as_deref())
                    ));
                    ui.label(format!(
                        "Fingerprint {} · digest {}",
                        display::value(id.fingerprint.as_deref()),
                        display::value(id.local_digest.as_deref())
                    ));
                }
                ui.label(format!(
                    "Median {} ms · p95 {} ms · retries {}",
                    display::number(op.median_ms),
                    display::number(op.p95_ms),
                    op.retries
                ));
                for (name, tokens) in [
                    ("Input", &op.input),
                    ("Output", &op.output),
                    ("Reasoning", &op.reasoning),
                ] {
                    if tokens.known > 0 {
                        ui.label(format!(
                            "{name} tokens {} · {}/{} reported",
                            tokens.total, tokens.known, op.responses
                        ));
                    }
                }
                ui.label(display::amount(op));
            });
        }
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.filter)
                    .hint_text("Search task, category or skill"),
            );
            ui.checkbox(&mut self.failed_only, "Failures only");
        });
        let query = self.filter.to_lowercase();
        for (t, o) in record.run().rows() {
            let Some(g) = o.effective(t, None) else {
                continue;
            };
            if self.failed_only && g.passed() != Some(false)
                || !format!("{} {} {}", t.id, t.category, t.skill)
                    .to_lowercase()
                    .contains(&query)
            {
                continue;
            }
            let heading = format!(
                "{} #{}   ·   {} / {}   ·   {}    {}",
                t.id,
                o.attempt,
                t.category,
                t.skill,
                g.fraction()
                    .map_or_else(|| o.response.status.label().to_string(), |v| pct(Some(v))),
                g.method.label()
            );
            egui::CollapsingHeader::new(heading)
                .id_salt((row.id.as_str(), &t.id, o.attempt))
                .show(ui, |ui| {
                    panel(ui, |ui| {
                        label(ui, "PROMPT");
                        ui.monospace(&t.prompt);
                        label(ui, "REFERENCE");
                        ui.monospace(&t.reference);
                        hint(ui, &t.rationale);
                        answer(ui, o, &g, o.diagnostic(t, None));
                        if o.response.status == Status::Complete
                            && ui.button("Review answer").clicked()
                        {
                            self.action = Some(Action::PrepareReview(t.id.clone(), o.attempt));
                        }
                    });
                });
        }
    }

    fn compare_page(&mut self, ui: &mut Ui) {
        ui.columns(2, |cols| {
            for (i, (which, item)) in [("Baseline", &self.baseline), ("Latest", &self.current)]
                .into_iter()
                .enumerate()
            {
                panel(&mut cols[i], |ui| {
                    label(ui, which.to_uppercase());
                    if let Some(o) = item {
                        sub(ui, &o.entry.model);
                        if let Some(summary) = &o.summary {
                            hint(ui, summary.coverage().label());
                        }
                        if o.entry.simulated {
                            ui.colored_label(ACCENT, "SIMULATED");
                        }
                        hint(
                            ui,
                            format!("{}  ·  {}", o.entry.provider, utc(o.entry.time_ms)),
                        );
                    }
                    if ui
                        .button(format!("Choose {}…", which.to_lowercase()))
                        .clicked()
                    {
                        self.action = Some(Action::Dialog(if i == 0 {
                            Picker::Pin
                        } else {
                            Picker::Open
                        }));
                    }
                });
            }
        });
        let (Some(a), Some(b)) = (self.baseline.clone(), self.current.clone()) else {
            hint(
                ui,
                "Choose two snapshots. A recheck preserves the required replay prompts.",
            );
            return;
        };
        if matches!(a.document, Document::Demo(_)) && matches!(b.document, Document::Demo(_)) {
            hint(ui, "Use Export HTML to compare legacy demo evidence.");
            self.export_controls(ui);
            return;
        }
        if self.comparison.is_none() {
            ui.colored_label(BAD,"These runs cannot be paired. Check schema, simulation status, replay seed, suite and repetitions.");
            return;
        }
        self.export_controls(ui);
        let (Some(before), Some(after), Some(cmp)) =
            (a.study(), b.study(), self.comparison.as_ref())
        else {
            return;
        };
        for msg in &cmp.warnings {
            hint(ui, msg);
        }
        if !cmp.fresh_mix.is_empty() {
            ui.collapsing(
                "Fresh operations by design level · baseline → latest",
                |ui| {
                    for (name, (before, after)) in &cmp.fresh_mix {
                        ui.label(format!("{name} · {before} → {after}"));
                    }
                },
            );
        }
        if !cmp.configuration_changes.is_empty() {
            ui.collapsing(
                format!(
                    "Configuration changes ({})",
                    cmp.configuration_changes.len()
                ),
                |ui| {
                    for change in &cmp.configuration_changes {
                        ui.label(change);
                    }
                },
            );
        }
        panel(ui, |ui| {
            sub(ui, "Capability changes");
            egui::Grid::new("results")
                .num_columns(5)
                .spacing([21., 7.])
                .striped(true)
                .show(ui, |ui| {
                    for title in ["Task group", "Before", "After", "Change", "95% interval"] {
                        label(ui, title);
                    }
                    ui.end_row();
                    for d in &cmp.groups {
                        ui.label(format!(
                            "{} / {}",
                            d.track.label(),
                            d.category.as_deref().unwrap_or("all")
                        ));
                        for (v, c) in [(d.before, d.before_coverage), (d.after, d.after_coverage)] {
                            let text = format!("{} · {}/{}", pct(v), c.graded, c.total);
                            ui.colored_label(if c.partial() { BAD } else { INK }, text)
                                .on_hover_text(c.label());
                        }
                        if let Some(e) = d.effect {
                            ui.colored_label(
                                if e < 0. { BAD } else { ACCENT },
                                format!("{:+.1} pp", 100. * e),
                            );
                        } else {
                            ui.label("—");
                        }
                        ui.label(d.interval.map_or("—".into(), |c| {
                            format!("{:+.1} to {:+.1}", 100. * c.low, 100. * c.high)
                        }))
                        .on_hover_text(d.interval_reason.unwrap_or("Exploratory task bootstrap"));
                        ui.end_row();
                    }
                });
            hint(
                ui,
                "Scores show graded / planned responses. Changes are percentage points. Hover over a missing interval for details.",
            );
        });
        for d in cmp.groups.iter().filter(|d| d.category.is_none()) {
            if let Some(paired) = d.matched_attempts {
                hint(
                    ui,
                    format!(
                        "{paired}/{} replay attempts paired.",
                        d.before_coverage.total
                    ),
                );
            }
            if let Some(reason) = d.interval_reason {
                hint(
                    ui,
                    format!("{} interval unavailable · {reason}", d.track.label()),
                );
            }
        }
        sub(ui, "Replay evidence");
        ui.checkbox(&mut self.failed_only, "Failures only");
        for ((task, x), (_, y)) in before.run().rows().zip(after.run().rows()) {
            if task.track != Track::Replay {
                continue;
            }
            let (Some(old), Some(new)) = (x.effective(task, None), y.effective(task, None)) else {
                continue;
            };
            let lost = old.points().is_some() && new.points().is_none();
            if self.failed_only && !lost && new.passed() != Some(false) {
                continue;
            }
            let title = format!(
                "{} #{}   ·   {}    {} -> {}{}",
                task.id,
                x.attempt,
                task.skill,
                pct(old.fraction()),
                pct(new.fraction()),
                if lost {
                    "  ·  Newly ungraded"
                } else if y.format_only(task, None) {
                    "  ·  Format-only"
                } else {
                    ""
                }
            );
            egui::CollapsingHeader::new(title)
                .id_salt(("pair", &a.entry.id, &b.entry.id, &task.id, x.attempt))
                .show(ui, |ui| {
                    panel(ui, |ui| {
                        ui.monospace(&task.prompt);
                        hint(ui, format!("Reference: {}", task.reference));
                        ui.columns(2, |c| {
                            for (i, side, o, g) in [(0, "BEFORE", x, &*old), (1, "AFTER", y, &*new)]
                            {
                                c[i].push_id((&task.id, o.attempt, side), |ui| {
                                    label(ui, side);
                                    answer(ui, o, g, o.diagnostic(task, None));
                                });
                            }
                        });
                    });
                });
        }
    }
}

fn history_row(ui: &mut Ui, row: &Entry, action: &mut Option<Action>, baseline: Option<&Opened>) {
    panel(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(&row.model).strong());
            if row.simulated {
                ui.colored_label(ACCENT, "SIMULATED");
            }
            if row.partial() {
                ui.colored_label(BAD, "PARTIAL");
            }
            hint(
                ui,
                format!(
                    "{}   ·   {}   ·   {}",
                    row.provider,
                    row.kind,
                    utc(row.time_ms)
                ),
            );
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(format!(
                "Replay {} ({})     Fresh {} ({})",
                pct(row.replay),
                row.replay_coverage.label(),
                pct(row.fresh),
                row.fresh_coverage.label()
            ));
            if ui.button("Inspect").clicked() {
                *action = Some(Action::Open(row.path.clone()));
            }
            if baseline.is_some_and(|b| b.entry.id == row.id) {
                ui.colored_label(ACCENT, "PINNED");
            } else if ui.button("Pin baseline").clicked() {
                *action = Some(Action::Pin(row.path.clone()));
            }
        });
    });
}

fn answer(
    ui: &mut Ui,
    o: &Observation,
    g: &Grade,
    diagnostic: Option<modelshot_core::study::Diagnostic>,
) {
    ui.separator();
    label(ui, "ORIGINAL MODEL RESPONSE");
    ui.monospace(o.response.raw.as_deref().unwrap_or("No response"));
    label(ui, "SCORING AND DEDUCTIONS");
    if let Some(d) = diagnostic {
        ui.label(d.label());
    }
    if let Some(reason) = &g.unscored {
        hint(ui, reason);
    }
    for c in &g.criteria {
        ui.colored_label(
            if c.awarded == c.maximum { ACCENT } else { BAD },
            format!("{}/{}  {}", c.awarded, c.maximum, c.name),
        );
        hint(ui, &c.explanation);
        if c.awarded != c.maximum {
            ui.monospace(format!("Expected {:?}\nActual {:?}", c.expected, c.actual));
        }
    }
    ui.collapsing("Response metadata", |ui| {
        for row in display::metadata(&o.response) {
            ui.label(row);
        }
    });
    if let Some(exec) = &o.execution {
        if let Some(ex) = exec.smallest_failure() {
            label(
                ui,
                if ex.diagnostic {
                    "SMALLEST OBSERVED FAILURE · DIAGNOSTIC"
                } else {
                    "SMALLEST OBSERVED FAILURE · SCORED"
                },
            );
            ui.monospace(format!(
                "{:?} -> expected {}, got {:?}",
                ex.input, ex.expected, ex.actual
            ));
        }
        ui.collapsing("Tests and diagnostics", |ui| {
            ui.monospace(serde_json::to_string_pretty(exec).unwrap_or_default());
        });
    }
    if !o.failed_judgments.is_empty() {
        ui.collapsing("Unusable judge responses (grade unchanged)", |ui| {
            ui.monospace(serde_json::to_string_pretty(&o.failed_judgments).unwrap_or_default());
        });
    }
    if !o.reviews.is_empty() {
        ui.collapsing("Original and review history", |ui| {
            ui.monospace(
                serde_json::to_string_pretty(
                    &serde_json::json!({"original":o.original,"reviews":o.reviews}),
                )
                .unwrap_or_default(),
            );
        });
    }
}
