//! The new snapshot, recheck and schedule forms, and the review step that
//! every hosted or local run passes through before anything is sent.
//!
//! Each of them is a form beside a panel. The form holds the choices. The
//! panel sums up what will happen and keeps the next step in view.
use super::*;
use crate::brands::Mark;
use crate::editor::Own;
use crate::guide::{self, Anchor};
use crate::icons::{self, Icon};
use crate::reader::code;
use crate::shell::{Edges, page_bar, page_bar_back};
use eframe::egui::{
    self, Align2, CornerRadius, Margin, Rect, ScrollArea, Sense, Stroke, StrokeKind, Ui, pos2, vec2,
};
use modelshot_core::bench::{Plan, Track};
use modelshot_engine::{display, estimate, storage::utc};

/// Below this width the panel follows the form instead of standing beside it.
const BESIDE: f32 = 640.;
/// From this width on, form and panel stay together in the middle of the
/// window instead of drifting to opposite sides.
const TOGETHER: f32 = 1080.;
const SIDE: f32 = 308.;
const BETWEEN: f32 = 40.;

/// How wide the panel is, or nothing when it follows the form.
fn panel_width(ui: &Ui) -> Option<f32> {
    match ui.available_width() {
        width if width < BESIDE => None,
        width if width < 860. => Some(276.),
        _ => Some(SIDE),
    }
}

/// The space on each side when form and panel stand together.
fn together(ui: &Ui) -> Option<f32> {
    let width = ui.available_width();
    let group = FORM_WIDTH + BETWEEN + SIDE;
    (width >= TOGETHER).then(|| PAGE_MARGIN + inset(width - 2. * PAGE_MARGIN, group))
}

/// The title lines up with the form, and the right side with the panel.
fn edges(ui: &Ui) -> Edges {
    if let Some(side) = together(ui) {
        return Edges {
            left: side,
            right: side,
        };
    }
    let Some(side) = panel_width(ui) else {
        return Edges::column(ui, FORM_WIDTH);
    };
    let room = ui.available_width() - side - 2. * PAGE_MARGIN;
    Edges {
        left: PAGE_MARGIN + inset(room, FORM_WIDTH),
        right: 20.,
    }
}

/// Draw something and tell how tall it was.
fn height_of(ui: &mut Ui, contents: impl FnOnce(&mut Ui)) -> f32 {
    ui.scope(contents).response.rect.height()
}

/// Lay out a form and the panel that sums it up. `foot` holds the action and
/// is always in view while the panel stands beside the form. Each `visit`
/// scrolls on its own. The panel keeps its cursor wherever it is drawn.
fn split(
    app: &mut App,
    ui: &mut Ui,
    (salt, visit): (&str, u32),
    form: impl FnOnce(&mut App, &mut Ui),
    panel: impl FnOnce(&mut App, &mut Ui),
    foot: impl FnOnce(&mut App, &mut Ui),
) {
    let c = colors(ui);
    let named = |part: &str| egui::Id::unique((part, salt, visit));
    let panel = |app: &mut App, ui: &mut Ui| fixed(ui, named("panel-body"), |ui| panel(app, ui));
    let foot = |app: &mut App, ui: &mut Ui| fixed(ui, named("panel-foot"), |ui| foot(app, ui));
    let Some(width) = panel_width(ui) else {
        shell::scroll_page(ui, (salt, visit), FORM_WIDTH, |ui| {
            ui.spacing_mut().item_spacing.y = space::S;
            form(app, ui);
            ui.add_space(space::L);
            divider(ui);
            ui.add_space(space::M);
            panel(app, ui);
            ui.add_space(space::S);
            foot(app, ui);
        });
        return;
    };
    let side = egui::Panel::right(egui::Id::unique(("panel", salt)))
        .resizable(false)
        .show_separator_line(false);
    let beside = together(ui);
    if let Some(edge) = beside {
        let around = Margin {
            left: 0,
            right: 0,
            top: 18,
            bottom: 18,
        };
        side.exact_size(width + edge)
            .frame(egui::Frame::new().inner_margin(around))
            .show(ui, |ui| {
                let mut card = ui.max_rect();
                card.set_width(width);
                ui.scope_builder(egui::UiBuilder::new().max_rect(card), |ui| {
                    egui::Frame::new()
                        .fill(c.sunken)
                        .corner_radius(RADIUS_LARGE)
                        .show(ui, |ui| summary(app, ui, salt, true, panel, foot));
                });
            });
    } else {
        let corner = CornerRadius {
            nw: 0,
            ne: 0,
            sw: 0,
            se: RADIUS_LARGE - 1,
        };
        side.exact_size(width)
            .frame(egui::Frame::new().fill(c.sunken).corner_radius(corner))
            .show(ui, |ui| {
                let edge = ui.max_rect();
                ui.painter().vline(
                    edge.left() + 0.5,
                    edge.y_range(),
                    Stroke::new(1.0_f32, c.line),
                );
                summary(app, ui, salt, false, panel, foot);
            });
    }
    let contents = |ui: &mut Ui| {
        ui.spacing_mut().item_spacing.y = space::S;
        form(app, ui);
    };
    match beside {
        Some(left) => {
            let right = BETWEEN;
            shell::scroll_between(ui, (salt, visit), Edges { left, right }, contents);
        }
        None => shell::scroll_page(ui, (salt, visit), FORM_WIDTH, contents),
    }
}

/// The panel beside a form. The action follows what it depends on. Once both
/// no longer fit, it stays at the bottom while the rest scrolls above it.
fn summary(
    app: &mut App,
    ui: &mut Ui,
    salt: &str,
    card: bool,
    panel: impl FnOnce(&mut App, &mut Ui),
    foot: impl FnOnce(&mut App, &mut Ui),
) {
    let measured = egui::Id::unique(("panel-heights", salt));
    let room = ui.available_height();
    let fits = |(above, action): (f32, f32)| above + action + 60. <= room;
    let before = ui
        .data(|d| d.get_temp::<(f32, f32)>(measured))
        .unwrap_or_default();
    let mut heights = before;
    let mut foot = Some(foot);
    if !fits(before) {
        let margin = Margin {
            left: 20,
            right: 20,
            top: 12,
            bottom: 18,
        };
        egui::Panel::bottom(egui::Id::unique(("foot", salt)))
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::new().inner_margin(margin))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = space::S;
                if let Some(foot) = foot.take() {
                    heights.1 = height_of(ui, |ui| foot(app, ui));
                }
            });
    }
    let margin = Margin {
        left: 20,
        right: 20,
        top: 18,
        bottom: if card { 18 } else { 8 },
    };
    let body = |ui: &mut Ui| {
        egui::Frame::new().inner_margin(margin).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = space::S;
            heights.0 = height_of(ui, |ui| panel(app, ui));
            if let Some(foot) = foot.take() {
                ui.add_space(space::M);
                heights.1 = height_of(ui, |ui| foot(app, ui));
            }
        });
    };
    if card && fits(before) {
        body(ui);
    } else {
        ScrollArea::vertical()
            .id_salt(("panel-scroll", salt))
            .auto_shrink([false, false])
            .show(ui, |ui| follow_focus(ui, body));
    }
    ui.data_mut(|d| d.insert_temp(measured, heights));
    if fits(before) != fits(heights) {
        ui.ctx()
            .request_discard("the action moved in the side panel");
    }
}

impl App {
    pub(super) fn editor_page(&mut self, ui: &mut Ui, scheduling: bool) {
        if scheduling && self.timer.is_some() {
            self.active_schedule(ui);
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
        let mut leave = false;
        let mut keep = false;
        let choosing = scheduling && self.shell.choosing;
        let blank = choosing || paired && (base.is_none() || !self.editor.paired);
        let edges = if blank {
            Edges::column(ui, PAGE_WIDTH)
        } else {
            edges(ui)
        };
        page_bar(
            ui,
            edges,
            |ui| {
                let (name, topic) = if scheduling {
                    ("Schedule rechecks", Topic::Schedule)
                } else if paired {
                    ("Recheck snapshot", Topic::Recheck)
                } else {
                    ("New snapshot", Topic::NewSnapshot)
                };
                titled(ui, name, topic);
            },
            |ui| {
                if choosing && base.is_some() {
                    keep = quiet(ui, "Keep the current one")
                        .about(ui, Topic::Baseline)
                        .clicked();
                } else if paired && !scheduling {
                    leave = quiet(ui, "Start new instead")
                        .about(ui, Topic::NewSnapshot)
                        .on_hover_text(
                            "Leave the recheck and return to your own new snapshot form.",
                        )
                        .clicked();
                }
            },
        );
        if leave {
            self.restore_draft();
            return;
        }
        if keep {
            self.shell.choosing = false;
        }
        if blank {
            shell::scroll_page(ui, "no-baseline", PAGE_WIDTH, |ui| {
                ui.spacing_mut().item_spacing.y = space::S;
                self.ended(ui);
                help::about(ui, Topic::Baseline, |ui| self.choose_baseline(ui));
            });
            return;
        }
        let form = if scheduling {
            "schedule"
        } else if paired {
            "recheck"
        } else {
            "new"
        };
        split(
            self,
            ui,
            (form, self.shell.forms),
            |app, ui| {
                guide::around(ui, Anchor::Form, |ui| {
                    app.capture_form(ui, scheduling, paired, baseline.as_deref());
                });
            },
            |app, ui| {
                guide::around(ui, Anchor::Summary, |ui| {
                    app.capture_summary(ui, scheduling, base);
                });
            },
            |app, ui| app.capture_step(ui, scheduling, base),
        );
    }

    /// How the last schedule ended, until it is read or the next one starts.
    fn ended(&mut self, ui: &mut Ui) {
        if let Some((text, failed)) = &self.schedule_end {
            let tone = if *failed { Tone::Bad } else { Tone::Neutral };
            if shell::message(ui, tone, text) {
                self.schedule_end = None;
            }
            ui.add_space(space::S);
        }
    }

    /// A recheck needs a snapshot to repeat: one of the saved ones, or a first
    /// one when there is none yet.
    fn choose_baseline(&mut self, ui: &mut Ui) {
        const SHOWN: usize = 12;
        if self.history.entries.is_empty() {
            empty(
                ui,
                Icon::Schedule,
                "Take a snapshot first",
                "A schedule asks the questions of a saved snapshot again, and shows which answers changed.",
            );
            ui.add_space(space::M);
            ui.vertical_centered(|ui| {
                if primary(ui, "New snapshot").clicked() {
                    self.navigate(Page::New);
                }
                ui.add_space(space::XS);
                if quiet(ui, "Choose a file…").clicked() {
                    self.action = Some(Action::Dialog(Picker::Pin));
                }
            });
            return;
        }
        // Files of the first version can be read, not repeated.
        if self.baseline.as_ref().is_some_and(|b| b.study().is_none()) {
            callout(
                ui,
                Tone::Neutral,
                "The pinned snapshot comes from the first version of Modelshot, which did not save its questions in a form that can be asked again. Choose a newer one.",
            );
        }
        heading(ui, "Which snapshot should it repeat?");
        small(
            ui,
            "Its questions are asked again, and the answers are compared with it.",
        );
        ui.add_space(space::XS);
        let now = now_ms().unwrap_or_default();
        let current = self.baseline.as_ref().map(|b| b.entry.id.as_str());
        list(ui, |ui| {
            let newest = self.history.entries.iter().rev().take(SHOWN);
            let seen = |e| (model_name(e), editor::asked(e), ago(e.time_ms, now));
            let rows: Vec<_> = newest.clone().map(seen).collect();
            let minutes: Vec<_> = newest.clone().map(|e| when_short(e.time_ms)).collect();
            for (i, entry) in newest.enumerate() {
                if i > 0 {
                    list_divider(ui);
                }
                // Rows that look the same are told apart by the time.
                let alike = |n: &usize| *n != i && rows[*n] == rows[i];
                let mut alike = (0..rows.len()).filter(alike).peekable();
                let age = if alike.peek().is_none() {
                    rows[i].2.clone()
                } else if alike.any(|n| minutes[n] == minutes[i]) {
                    to_the_second(&minutes[i], entry.time_ms)
                } else {
                    minutes[i].clone()
                };
                let id = egui::Id::unique(("repeat", &entry.id));
                let name = format!(
                    "Repeat {}, {}, {age}",
                    model_name(entry),
                    editor::asked(entry)
                );
                let chosen = row(ui, id, &name, |ui| {
                    if current == Some(&entry.id) {
                        icons::icon(ui, Icon::BaselineSet, 16., colors(ui).accent);
                    } else {
                        Mark::recorded(&entry.provider).show(ui, colors(ui).secondary);
                    }
                    egui::Sides::new().shrink_left().truncate().show(
                        ui,
                        |ui| {
                            let c = colors(ui);
                            let name = model_name(entry);
                            let wide =
                                |text: &str, font| figures(ui, text, &font, c.muted).size().x;
                            // The model and the time tell the rows apart.
                            let left = ui.available_width() - ui.spacing().item_spacing.x;
                            let left = (left - wide(name, medium(size::BODY))).max(left * 0.5);
                            let what = pages::asked_when(ui, entry, &age, left);
                            let room = wide(&what, regular(size::SMALL));
                            yielding(ui, words(name, Weight::Medium, size::BODY, c.ink), room);
                            small(ui, what);
                        },
                        |ui| {
                            if entry.gaps() {
                                tag(ui, "Partial", Tone::Warn);
                            } else if entry.partial() {
                                tag(ui, "Recovered", Tone::Neutral);
                            }
                            if entry.simulated {
                                tag(ui, "Simulated", Tone::Neutral);
                            }
                        },
                    );
                });
                let chosen = chosen.on_hover_text(utc(entry.time_ms));
                if chosen.clicked() {
                    self.action = Some(Action::Pin(entry.path.clone()));
                }
            }
        });
        if self.history.entries.len() > SHOWN {
            small(ui, "To repeat an older one, pin it in Snapshots.");
        }
        ui.add_space(space::XS);
        if secondary(ui, "Choose a file…").clicked() {
            self.action = Some(Action::Dialog(Picker::Pin));
        }
    }

    fn capture_form(
        &mut self,
        ui: &mut Ui,
        scheduling: bool,
        paired: bool,
        baseline: Option<&Opened>,
    ) {
        let base = baseline.and_then(Opened::study);
        let provider = self.editor.provider;
        // What is unfolded in one form stays folded in the others.
        let form = (scheduling, paired);
        if scheduling {
            self.ended(ui);
        }
        if paired && let Some(b) = baseline {
            headed(ui, "Questions to repeat", Topic::Baseline);
            let choose = |ui: &mut Ui| baseline_card(ui, b, scheduling);
            if help::about(ui, Topic::Baseline, choose) {
                self.shell.choosing = true;
            }
            ui.add_space(space::S);
            // The ordinary recheck keeps the model, so its form stays short.
            let same = base.is_some_and(|r| {
                let m = &r.run().model;
                m.provider == self.editor.provider && m.requested == self.editor.name.trim()
            });
            // Choosing another provider drops the prompt, which is private.
            let bare = self.editor.system.is_empty()
                && base.is_some_and(|r| r.run().model.system_prompt.is_some());
            headed(ui, "Model to ask", Topic::Recheck);
            ui.label(words(
                format!(
                    "{}  /  {}",
                    editor::provider_label(self.editor.provider),
                    match self.editor.name.trim() {
                        "" => "no model yet",
                        name => editor::chosen_name(self.editor.provider, name),
                    }
                ),
                Weight::Medium,
                size::BODY,
                colors(ui).ink,
            ));
            hint(
                ui,
                if same && bare {
                    "The same model as the baseline, without its system prompt."
                } else if same {
                    "The same model as the baseline."
                } else if self.mixed(base) {
                    "Not the model of the baseline."
                } else if bare {
                    "Not the model of the baseline, and without its system prompt. The result will compare two models."
                } else {
                    "Not the model of the baseline. The result will compare two models."
                },
            );
            let change = ("Change model", Topic::Provider);
            let unfolded = disclosure(ui, ("change-model", form), change, |ui| {
                self.choose_model(ui);
            });
            // Below the line that unfolds, which stays where it was pressed.
            if unfolded.is_none() && self.editor.provider.remote() {
                self.key_ui(ui, false);
            }
        } else {
            headed(ui, "Model", Topic::Provider);
            self.choose_model(ui);
        }
        if provider != self.editor.provider {
            self.status = None;
            self.connections.leave();
        }
        if scheduling {
            self.timing(ui);
        } else if !paired {
            section(ui, ("Benchmark", Topic::BenchmarkSize));
            self.saved_benchmarks();
            let saved = self.library.saved();
            let choose = |ui: &mut Ui| self.editor.benchmark_ui(ui, saved);
            match help::about(ui, Topic::BenchmarkSize, choose) {
                Some(Own::Saved(path)) => {
                    if let Err(e) = self.editor.select_pack(path) {
                        self.fail(&*e);
                    }
                }
                Some(Own::Write) => self.write_benchmark(),
                Some(Own::File) => self.action = Some(Action::Dialog(Picker::SelectPack)),
                None => {}
            }
        }
        let fixed = if paired {
            base.and_then(|r| r.run().plan.settings.pack.as_ref())
        } else {
            self.editor.settings.pack.as_ref()
        }
        .is_some_and(|p| p.fixed());
        ui.add_space(space::S);
        // Offer the disclosure only when it has something to show.
        let provider = self.editor.provider;
        if provider.local() || provider.remote() || !scheduling && (!paired || !fixed) {
            let advanced = ("Advanced settings", Topic::Advanced);
            disclosure(ui, ("advanced-settings", form), advanced, |ui| {
                self.editor.advanced(ui, scheduling, fixed);
                self.profile_ui(ui, scheduling, base);
                self.editor.request_ui(ui);
                if !scheduling
                    && !paired
                    && !self.preferences_issue
                    && self.editor.settings.pack.is_none()
                {
                    ui.add_space(space::XS);
                    let row = ui.horizontal(|ui| {
                        if secondary(ui, "Save defaults").clicked() {
                            self.action = Some(Action::SaveDefaults);
                        }
                        help::sign(ui, Topic::SaveDefaults);
                        // In its own column, so a second line stays beside the button.
                        ui.vertical(|ui| {
                            ui.add_space(6.);
                            hint(
                                ui,
                                "Keeps the model, server address, benchmark, extra tasks, attempts and token cap.",
                            );
                        });
                    });
                    row.response.about(ui, Topic::SaveDefaults);
                }
            });
        }
        let plan = if scheduling {
            base.map(|r| &r.run().plan)
        } else {
            self.editor.preview(base).ok()
        };
        if let Some(plan) = plan
            && (plan.settings.pack.is_some() || !provider.remote() && !provider.local())
        {
            prompts(ui, plan, scheduling);
        }
    }

    /// Whom to ask: a saved model, or a provider and one of its models.
    fn choose_model(&mut self, ui: &mut Ui) {
        self.saved_models(ui);
        let chosen = self.editor.provider_ui(ui);
        self.model_ui(ui, chosen);
        self.keep_model(ui);
        self.prompt_left_behind(ui);
    }

    fn timing(&mut self, ui: &mut Ui) {
        section(ui, "Timing");
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(space::M, space::S);
            field(ui, ("Every", Topic::Interval), |ui| {
                ui.horizontal(|ui| {
                    const COMMON: [&str; 4] = ["1h", "6h", "24h", "7d"];
                    let mut index = COMMON.iter().position(|name| self.every.trim() == *name);
                    let before = index;
                    segmented(
                        ui,
                        &mut index,
                        &[
                            (Some(0), "Hour".into()),
                            (Some(1), "6 hours".into()),
                            (Some(2), "Day".into()),
                            (Some(3), "Week".into()),
                        ],
                    );
                    if index != before
                        && let Some(i) = index
                    {
                        self.every = COMMON[i].into();
                    }
                    let valid = schedule::interval(&self.every).is_ok();
                    checked(ui, valid, |ui| {
                        ui.add(input(&mut self.every).desired_width(64.))
                            .on_hover_text("Any interval, such as 30m, 6h or 7d.");
                    });
                });
            });
            cell(ui, 104., ("Runs", Topic::Runs), |ui| {
                number(ui, &mut self.count, 1..=100_000, 1.);
            });
            cell(ui, 110., ("First run", Topic::FirstRun), |ui| {
                ui.checkbox(&mut self.start_now, "Start now");
            });
        });
        if schedule::interval(&self.every).is_ok() {
            hint(
                ui,
                "Runs only while Modelshot is open, because closing it ends the schedule. If the computer sleeps, one missed run starts after it wakes up, and the others are skipped.",
            );
        } else {
            problem(
                ui,
                "Enter an interval between 1 second and 365 days, such as 30m.",
            );
        }
    }

    /// What will be asked and where it goes, kept up to date with the form.
    fn capture_summary(&mut self, ui: &mut Ui, scheduling: bool, base: Option<&Record>) {
        let provider = self.editor.provider;
        let every = schedule::interval(&self.every).ok();
        let (runs, now) = (self.count, self.start_now);
        let mixed = self.mixed(base);
        let plan = if scheduling {
            base.map(|r| &r.run().plan)
        } else {
            match self.editor.preview(base) {
                Ok(plan) => Some(plan),
                Err(e) => {
                    callout(ui, Tone::Bad, &sentence(&e.to_string()));
                    None
                }
            }
        };
        let Some(plan) = plan else {
            return;
        };
        help::about(ui, Topic::Questions, |ui| plan_preview(ui, plan));
        if scheduling && let Some(every) = every {
            ui.add_space(space::S);
            divider(ui);
            ui.add_space(space::S);
            help::about(ui, Topic::Runs, |ui| timeline(ui, every, runs, now));
        }
        ui.add_space(space::S);
        divider(ui);
        ui.add_space(space::S);
        destination(ui, provider);
        let code = plan.settings.code;
        if mixed && scheduling {
            self.first_real(ui);
        } else if mixed {
            // A single run can still be made and read.
            callout(
                ui,
                Tone::Warn,
                "A simulation cannot be compared with a real run.",
            );
        }
        // An answer sheet has questions of its own, whatever this form says.
        let sheet = provider == Provider::Manual;
        if !scheduling && (sheet || code && provider == Provider::Mock) {
            let what = if sheet && !code {
                "An answer sheet can include Rust submissions."
            } else {
                RUST_INCLUDED
            };
            ui.add_space(space::S);
            sandbox(ui, what, &mut self.editor.execute);
        }
    }

    /// Why the chosen model cannot repeat this baseline, and the way to a
    /// schedule that can run.
    fn first_real(&mut self, ui: &mut Ui) {
        let provider = self.editor.provider;
        if provider == Provider::Manual {
            // The next step says why this cannot run at all.
            return;
        }
        if provider == Provider::Mock {
            let text = "The baseline has real answers. A simulation cannot repeat it.";
            callout(ui, Tone::Warn, text);
            return;
        }
        let name = editor::provider_label(provider);
        let mut go = false;
        callout_with(
            ui,
            Tone::Warn,
            &format!(
                "The baseline is a simulation. Take one snapshot with {name} first, then schedule it."
            ),
            |ui| {
                go = secondary(ui, "Take that snapshot")
                    .about(ui, Topic::NewSnapshot)
                    .clicked();
            },
        );
        if go {
            // What was typed here goes along.
            let typed = self.editor.as_saved();
            self.navigate(Page::New);
            self.editor.use_model(&typed);
            // So do the questions, or the schedule would repeat other ones.
            if let Some(base) = self.baseline.as_deref().and_then(Opened::study) {
                let plan = &base.run().plan;
                self.editor.settings = plan.settings.clone();
                self.editor.repeats = plan.repeats;
                self.editor.seed.clear();
            }
        }
    }

    /// Whether a simulation and a real run would meet in one comparison.
    pub(super) fn mixed(&self, base: Option<&Record>) -> bool {
        let simulated = self.editor.provider == Provider::Mock;
        self.editor.paired && base.is_some_and(|r| r.run().simulated != simulated)
    }

    /// The next step. Hosted and local runs go through the review page first.
    /// A step that would only lead to an error waits here, with the reason.
    fn capture_step(&mut self, ui: &mut Ui, scheduling: bool, base: Option<&Record>) {
        let provider = self.editor.provider;
        let manual = provider == Provider::Manual;
        if scheduling && manual {
            callout(
                ui,
                Tone::Neutral,
                "Manual imports cannot run on a schedule. Choose another provider.",
            );
            return;
        }
        let planned = scheduling || self.editor.preview(base).is_ok();
        let gap = if !planned {
            Some("Correct the problem above to continue.")
        } else if modelshot_engine::keys::is_key(&self.editor.name) {
            Some("Type the name of a model instead of an API key to continue.")
        } else if self.editor.name.trim().is_empty() {
            Some(if manual {
                "Enter a model name to import answers."
            } else {
                "Enter a model identifier to continue."
            })
        } else if scheduling && schedule::interval(&self.every).is_err() {
            Some("Correct the interval to continue.")
        } else if scheduling && self.mixed(base) {
            Some("The baseline and the model must both be real or both simulated.")
        } else {
            None
        };
        let refusal = match gap {
            None => self.editor.refusal(),
            Some(_) => None,
        };
        let ready = gap.is_none() && refusal.is_none();
        let wide = ui.available_width().min(FORM_WIDTH);
        let step = |ui: &mut Ui, look: Look, text: &str, enabled: bool, topic: Topic| {
            ui.add_enabled_ui(enabled, |ui| {
                Push::new(look, text)
                    .height(36.)
                    .width(wide)
                    .show(ui)
                    .about(ui, topic)
                    .clicked()
            })
            .inner
        };
        let simulated = provider == Provider::Mock;
        let note = if manual {
            let topic = Topic::ManualImport;
            if step(ui, Look::Secondary, "Prepare answer sheet…", planned, topic) {
                self.action = Some(Action::Dialog(Picker::Prepare));
            }
            if step(ui, Look::Primary, "Import answers…", ready, topic) {
                self.action = Some(Action::Dialog(Picker::Import));
            }
            "Keep the private companion file beside the filled sheet."
        } else if simulated && !scheduling {
            let topic = if self.editor.paired {
                Topic::Recheck
            } else {
                Topic::NewSnapshot
            };
            if step(ui, Look::Primary, "Capture snapshot", ready, topic) {
                self.action = Some(Action::Capture);
            }
            ""
        } else {
            let text = if scheduling {
                "Review schedule"
            } else {
                "Review snapshot"
            };
            if step(ui, Look::Primary, text, ready, Topic::Review) {
                self.status = None;
                self.page = Page::Confirm {
                    schedule: scheduling,
                };
            }
            if simulated {
                "Next: check the plan. Simulated runs send nothing."
            } else {
                "Next: check requests and limits. No question is sent yet."
            }
        };
        if let Some(refusal) = refusal {
            problem(ui, &refusal);
        } else if !gap.unwrap_or(note).is_empty() {
            small(ui, gap.unwrap_or(note));
        }
    }

    fn active_schedule(&mut self, ui: &mut Ui) {
        let Some(timer) = &self.timer else {
            return;
        };
        let mut stop = false;
        page_bar(
            ui,
            Edges::column(ui, PAGE_WIDTH),
            |ui| {
                titled(ui, "Schedule", Topic::ActiveSchedule);
                tag(ui, "Running", Tone::Accent);
            },
            |ui| {
                stop = Push::new(Look::Secondary, "Stop schedule")
                    .show(ui)
                    .about(ui, Topic::ActiveSchedule)
                    .clicked();
            },
        );
        shell::scroll_page(ui, "active-schedule", PAGE_WIDTH, |ui| {
            let c = colors(ui);
            let (done, planned) = (timer.clock.count(), self.count);
            ui.set_max_width(FORM_WIDTH);
            ui.spacing_mut().item_spacing.y = space::S;
            ui.add_space(space::S);
            // Not the last request of a schedule that was stopped.
            let running = timer.clock.running();
            let next = timer.clock.wait(Instant::now());
            small(ui, if running { "This run" } else { "Next run" });
            ui.label(words(
                match next {
                    _ if running => "Running now".to_owned(),
                    Some(delay) if delay.as_secs() > 0 => format!("in {}", span(delay)),
                    _ => "Starting".to_owned(),
                },
                Weight::Display,
                size::DISPLAY,
                c.ink,
            ));
            ui.add_space(space::S);
            beads(ui, planned, Some(done));
            if let Some(job) = self.job.as_ref().filter(|_| running) {
                // The answer under way counts, as in a run started by hand.
                let answer = (job.progress + 1).min(job.total.max(1));
                small(ui, format!("Answer {answer} of {}", job.total));
            }
            hint(
                ui,
                format!(
                    "{done} of {planned} runs started, one every {}",
                    spelled(&self.every)
                ),
            );
            ui.add_space(space::M);
            divider(ui);
            ui.add_space(space::M);
            fact(
                ui,
                "Model",
                format!(
                    "{}  /  {}",
                    editor::provider_label(timer.model.provider),
                    editor::chosen_name(timer.model.provider, &timer.model.requested)
                ),
            );
            fact(
                ui,
                "Compared with",
                if done == u32::from(running) {
                    format!(
                        "{}, {}",
                        model_name(&timer.previous.entry),
                        when(timer.previous.entry.time_ms)
                    )
                } else {
                    // Each run repeats the one before it.
                    format!("The run before, {}", when(timer.previous.entry.time_ms))
                },
            );
            if timer.key.is_some() {
                fact(
                    ui,
                    "API key",
                    "Its own copy, in memory until the schedule stops.",
                );
            }
            if let Some(remaining) = timer.clock.remaining() {
                fact(
                    ui,
                    "Spending stop",
                    format!("Stop after another USD {remaining} is reported."),
                );
            }
            ui.add_space(space::S);
            hint(
                ui,
                "Keep Modelshot open, because closing it ends the schedule. Results are saved to Snapshots without changing the page you are on.",
            );
        });
        if stop {
            self.action = Some(Action::Stop);
        }
    }

    /// The model, plan and request limits as they would run, or why they
    /// cannot.
    fn reviewed<'a>(
        &'a mut self,
        schedule: bool,
        base: Option<&'a Record>,
    ) -> Result<(Model, &'a Plan)> {
        let model = self.editor.model()?;
        let plan = if schedule {
            let previous = base.ok_or("Choose a baseline first.")?;
            if previous.run().simulated != (model.provider == Provider::Mock) {
                return Err(
                    "Choose a provider matching the simulation type of the baseline.".into(),
                );
            }
            &previous.run().plan
        } else {
            self.editor.preview(base)?
        };
        if model.provider != Provider::Mock {
            estimate(&model, plan)?;
        }
        Ok((model, plan))
    }

    pub(super) fn confirm_page(&mut self, ui: &mut Ui, schedule: bool) {
        let baseline = self.baseline.clone();
        let base = baseline.as_deref().and_then(Opened::study);
        let name = if schedule {
            "Review schedule"
        } else {
            "Review snapshot"
        };
        let back = page_bar_back(ui, edges(ui), (name, Topic::Review), |ui| {
            small(ui, "No question has been sent yet");
        });
        if back {
            self.status = None;
            self.page = if schedule { Page::Schedule } else { Page::New };
            return;
        }
        // An invalid plan offers no way to authorize it.
        let code = self
            .reviewed(schedule, base)
            .map(|(_, plan)| plan.settings.code)
            .ok();
        if code.is_none() {
            self.editor.clear_permissions();
        }
        split(
            self,
            ui,
            ("review", self.shell.reviews),
            |app, ui| app.review_plan(ui, schedule, base),
            |app, ui| {
                let Some(code) = code else {
                    return;
                };
                if app.editor.provider.remote() {
                    headed(ui, "Authorize", Topic::Authorize);
                } else {
                    heading(ui, "Ready");
                    destination(ui, app.editor.provider);
                    if app.editor.provider.local() {
                        callout(
                            ui,
                            Tone::Warn,
                            modelshot_engine::billing_note(app.editor.provider),
                        );
                    }
                }
                if code {
                    sandbox(ui, RUST_INCLUDED, &mut app.editor.execute);
                    ui.add_space(space::XS);
                    divider(ui);
                    ui.add_space(space::XS);
                }
                if app.editor.provider.remote() {
                    app.key_ui(ui, false);
                    ui.add_space(space::XS);
                }
                app.editor.authorize(ui, schedule);
            },
            |app, ui| {
                if code.is_none() {
                    small(ui, "Fix the problem beside this panel to continue.");
                    return;
                }
                let keyed = app.connections.ready(app.editor.provider);
                let missing = app.editor.missing(keyed);
                let wide = ui.available_width().min(FORM_WIDTH);
                ui.add_enabled_ui(missing.is_none(), |ui| {
                    let text = if schedule {
                        "Start schedule"
                    } else {
                        "Capture snapshot"
                    };
                    let start = Push::new(Look::Primary, text)
                        .height(36.)
                        .width(wide)
                        .show(ui)
                        .about(
                            ui,
                            if app.editor.provider.remote() {
                                Topic::Authorize
                            } else {
                                Topic::Review
                            },
                        );
                    // This button can appear right under the one that opened
                    // the review. A double click there must not send anything.
                    if start.clicked() && !hasty(ui) {
                        app.action = Some(if schedule {
                            Action::Arm
                        } else {
                            Action::Capture
                        });
                    }
                });
                if let Some(missing) = missing {
                    small(ui, missing);
                }
            },
        );
    }

    /// What will be sent, to whom, and what bounds it.
    fn review_plan(&mut self, ui: &mut Ui, schedule: bool, base: Option<&Record>) {
        let c = colors(ui);
        ui.label(words(
            editor::chosen_name(self.editor.provider, self.editor.name.trim()),
            Weight::Display,
            size::HEADLINE,
            c.ink,
        ));
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.;
            Mark::from(self.editor.provider).show(ui, c.secondary);
            ui.label(words(
                editor::provider_label(self.editor.provider),
                Weight::Medium,
                size::BODY,
                c.secondary,
            ));
        });
        ui.add_space(space::S);
        let (every, count, now) = (spelled(&self.every), self.count, self.start_now);
        let runs = schedule.then(|| Runs {
            count,
            when: format!(
                "one every {every}, {}",
                if now {
                    "starting now"
                } else {
                    "first after one interval"
                }
            ),
        });
        let sends = self.editor.provider.remote() || self.editor.provider.local();
        let shown = self.reviewed(schedule, base).and_then(|(model, plan)| {
            help::about(ui, Topic::Review, |ui| {
                review_amounts(ui, plan, &model, runs.as_ref())
            })
        });
        if let Err(e) = shown {
            callout(ui, Tone::Bad, &sentence(&e.to_string()));
        }
        // The limits stay in reach of a plan they made impossible.
        if sends {
            section(ui, ("Limits", Topic::MaxRequests));
            // A notice above comes and goes with the number being typed. An
            // identity of their own lets the fields keep the keyboard.
            let place = egui::UiBuilder::new().scope_id(egui::Id::unique("review-limits"));
            ui.scope_builder(place, |ui| self.editor.limits(ui));
            hint(
                ui,
                if self.editor.provider.remote() {
                    "Retries count toward the request limit. Charges can vary."
                } else {
                    "Retries count toward the request limit."
                },
            );
        }
        if let Ok((model, plan)) = self.reviewed(schedule, base) {
            ui.add_space(space::S);
            if sends {
                review_details(ui, plan, &model, schedule);
            } else {
                prompts(ui, plan, schedule);
            }
        }
    }
}

/// How often a reviewed schedule would run.
struct Runs {
    count: u32,
    when: String,
}

/// The snapshot whose questions are repeated. True to choose another one.
fn baseline_card(ui: &mut Ui, b: &Opened, choose: bool) -> bool {
    let c = colors(ui);
    let mut change = false;
    egui::Frame::new()
        .fill(c.sunken)
        .corner_radius(9)
        .inner_margin(Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            egui::Sides::new().height(36.).shrink_left().show(
                ui,
                |ui| {
                    icons::icon(ui, Icon::BaselineSet, 16., c.accent);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.;
                        ui.add(
                            egui::Label::new(words(
                                model_name(&b.entry),
                                Weight::Medium,
                                size::BODY,
                                c.ink,
                            ))
                            .truncate(),
                        );
                        small(ui, when(b.entry.time_ms)).on_hover_text(utc(b.entry.time_ms));
                    });
                },
                |ui| {
                    if choose {
                        change = secondary(ui, "Choose another").clicked();
                    }
                    if b.entry.gaps() {
                        tag(ui, "Partial", Tone::Warn);
                    }
                    if b.entry.simulated {
                        tag(ui, "Simulated", Tone::Neutral);
                    }
                },
            );
        });
    change
}

/// The size of a run, drawn with the cells the answer map will fill in.
fn plan_preview(ui: &mut Ui, plan: &Plan) {
    let c = colors(ui);
    let replay = plan
        .tasks
        .iter()
        .filter(|t| t.track == Track::Replay)
        .count();
    let fresh = plan.tasks.len() - replay;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 7.;
        ui.label(words(
            plan.tasks.len().to_string(),
            Weight::Display,
            size::DISPLAY,
            c.ink,
        ));
        ui.vertical(|ui| {
            ui.add_space(15.);
            ui.label(words(
                if plan.tasks.len() == 1 {
                    "question"
                } else {
                    "questions"
                },
                Weight::Medium,
                size::BODY,
                c.secondary,
            ));
        });
    });
    cells(ui, replay, fresh);
    ui.add_space(space::XS);
    // The two kinds of cell, named once in the words of the result pages.
    for (count, solid, text) in [
        (replay, true, "repeat on every recheck"),
        (fresh, false, "new on every recheck"),
    ] {
        if count == 0 {
            continue;
        }
        line(ui, 16., |ui| {
            ui.spacing_mut().item_spacing.x = 7.;
            let (rect, _) = ui.allocate_exact_size(vec2(11., 11.), Sense::hover());
            cell_mark(ui.painter(), rect, solid, c);
            ui.label(words(
                format!("{count} {text}"),
                Weight::Regular,
                size::BODY,
                c.secondary,
            ));
            if solid {
                help::sign(ui, Topic::Questions);
            }
        });
    }
    if plan.repeats > 1 {
        small(
            ui,
            format!(
                "{} attempts per question, {} in total.",
                plan.repeats,
                plan.requests()
            ),
        );
    }
}

/// Filled cells repeat on a recheck, hollow ones are replaced. A large plan
/// gives each kind its own lines where the numbers allow it.
fn cells(ui: &mut Ui, replay: usize, fresh: usize) {
    let c = colors(ui);
    let width = ui.available_width().min(320.);
    let total = replay + fresh;
    let alone = ((width + 4.) / total.max(1) as f32 - 4.).floor();
    let (side, gap, per_line) = if alone >= 11. {
        // A short plan stays on one line, also in a narrow panel.
        (alone.min(17.), 4., total.max(1))
    } else {
        const GAP: f32 = 2.4;
        let most = replay.max(fresh);
        let lines = |side: f32| {
            let fits = ((width + GAP) / (side + GAP)) as usize;
            (side, GAP, whole_lines(most, fits))
        };
        // The narrow panel is a few points short for the usual plans.
        let whole = [8., 7.].map(lines).into_iter();
        let mut whole = whole.filter(|(.., n)| most.is_multiple_of(*n));
        whole.next().unwrap_or_else(|| lines(8.))
    };
    let lines = total.div_ceil(per_line).max(1);
    let height = lines as f32 * (side + gap) - gap;
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    for i in 0..total {
        let at = vec2((i % per_line) as f32, (i / per_line) as f32) * (side + gap);
        let cell = Rect::from_min_size(rect.min + at, vec2(side, side));
        cell_mark(ui.painter(), cell, i < replay, c);
    }
}

fn cell_mark(painter: &egui::Painter, rect: Rect, solid: bool, c: &Palette) {
    let radius = (rect.width() * 0.26).round() as u8;
    if solid {
        painter.rect_filled(rect, radius, c.accent);
    } else {
        let stroke = Stroke::new(1.2_f32, c.accent);
        painter.rect_stroke(rect, radius, stroke, StrokeKind::Inside);
    }
}

/// Where the prompts go, before any choice has a consequence.
fn destination(ui: &mut Ui, provider: Provider) {
    let c = colors(ui);
    let (name, detail) = match provider {
        Provider::Mock => (
            "Stays on this computer".to_owned(),
            "Scripted answers. Nothing is sent and nothing is billed.",
        ),
        Provider::Manual => (
            "You collect the answers".to_owned(),
            "Prepare a sheet, fill it in and import it for grading. Modelshot sends nothing.",
        ),
        // The engine only connects to loopback. What the server does next is
        // out of its sight, so the text promises no more than that.
        p if p.local() => (
            "Goes to a server on this computer".to_owned(),
            "Modelshot contacts nothing else. The server could pass prompts on, so use one you trust.",
        ),
        p => (
            format!("Goes to {}", editor::provider_label(p)),
            "The provider may charge your account. You review requests and limits before any question is sent.",
        ),
    };
    let shown = ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 9.;
        ui.vertical(|ui| {
            ui.add_space(1.);
            Mark::from(provider).show(ui, c.secondary);
        });
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 3.;
            let name = (name.as_str(), Topic::Destination).into();
            help::named(ui, name, 18., |ui, name| {
                ui.label(words(name, Weight::Medium, size::BODY, c.ink));
            });
            small(ui, detail);
        });
    });
    shown.response.about(ui, Topic::Destination);
}

/// A duration in its largest exact unit, or as a running clock.
fn span(duration: Duration) -> String {
    let seconds = duration.as_secs();
    let unit = |n: u64, name: &str| format!("{n} {name}{}", if n == 1 { "" } else { "s" });
    match seconds {
        s if s >= 86_400 && s.is_multiple_of(86_400) => unit(s / 86_400, "day"),
        s if s >= 86_400 => format!("{} d {} h", s / 86_400, s % 86_400 / 3600),
        s if s >= 3600 && s.is_multiple_of(3600) => unit(s / 3600, "hour"),
        s if s >= 3600 => format!("{} h {:02} min", s / 3600, s % 3600 / 60),
        s if s >= 60 && s.is_multiple_of(60) => unit(s / 60, "minute"),
        s if s >= 60 => format!("{}:{:02} min", s / 60, s % 60),
        s => unit(s, "second"),
    }
}

/// An interval the way it follows "one every": day, 6 hours, 1 h 30 min.
fn repeated(every: Duration) -> String {
    let text = span(every);
    match text.strip_prefix("1 ") {
        Some(unit) if !unit.contains(' ') => unit.to_owned(),
        _ => text,
    }
}

/// The same for an interval as it was typed, such as 24h.
pub(super) fn spelled(every: &str) -> String {
    schedule::interval(every).map_or_else(|_| every.trim().to_owned(), repeated)
}

/// When the first and the last run would start.
fn timeline(ui: &mut Ui, every: Duration, runs: u32, now: bool) {
    let c = colors(ui);
    ui.label(words(
        format!(
            "{}, one every {}",
            counted(runs as usize, "run"),
            repeated(every)
        ),
        Weight::Medium,
        size::BODY,
        c.ink,
    ));
    beads(ui, runs, None);
    let steps = if now { runs.saturating_sub(1) } else { runs };
    let first = if now {
        "First run now".to_owned()
    } else {
        format!("First run in {}", span(every))
    };
    small(
        ui,
        match every.checked_mul(steps) {
            Some(last) if runs > 1 => format!("{first}, last one in {}.", span(last)),
            _ => format!("{first}."),
        },
    );
}

/// Runs as beads on a line. With `done`, the finished ones are filled.
fn beads(ui: &mut Ui, runs: u32, done: Option<u32>) {
    const MOST: u32 = 12;
    let c = colors(ui);
    let width = ui.available_width().min(340.);
    let (rect, _) = ui.allocate_exact_size(vec2(width, 20.), Sense::hover());
    let shown = runs.clamp(1, MOST);
    let more = runs > MOST;
    let room = width - if more { 58. } else { 12. };
    let step = (room / (shown.max(2) - 1) as f32).min(30.);
    let y = rect.center().y;
    let x = |i: u32| rect.left() + 6. + i as f32 * step;
    let painter = ui.painter();
    painter.hline(x(0)..=x(shown - 1), y, Stroke::new(1.5_f32, c.line_strong));
    for i in 0..shown {
        let at = pos2(x(i), y);
        painter.circle_filled(at, 7., c.sheet);
        if done.is_none_or(|done| i < done) {
            painter.circle_filled(at, 5., c.accent);
        } else {
            painter.circle_stroke(at, 4.5, Stroke::new(1.5_f32, c.control));
        }
    }
    if more {
        painter.text(
            pos2(x(shown - 1) + 13., y),
            Align2::LEFT_CENTER,
            format!("+{}", runs - shown),
            medium(size::SMALL),
            c.muted,
        );
    }
}

const RUST_INCLUDED: &str = "This benchmark includes Rust submissions written by the model.";

/// Code execution is a separate, explicit permission. It is never preselected.
fn sandbox(ui: &mut Ui, what: &str, allowed: &mut bool) {
    help::about(ui, Topic::CodeExecution, |ui| {
        headed(ui, "Code execution", Topic::CodeExecution);
        small(
            ui,
            format!(
                "{what} They run only inside a Docker container with verified limits, never directly on this computer. Leave this off to save those answers without running them."
            ),
        );
        ui.checkbox(
            allowed,
            "Run Rust submissions only with verified Docker limits",
        );
    });
}

/// The numbers this decision rests on, before anything is authorized.
fn review_amounts(ui: &mut Ui, plan: &Plan, model: &Model, runs: Option<&Runs>) -> Result<()> {
    let questions = counted(plan.tasks.len(), "question");
    let plural = |n: u64, noun: &str| format!("{noun}{}", if n == 1 { "" } else { "s" });
    let every = |runs: &Runs| {
        (
            grouped(runs.count),
            plural(runs.count.into(), "run"),
            runs.when.clone(),
        )
    };
    if model.provider == Provider::Mock {
        let mut shown: Vec<_> = runs.map(every).into_iter().collect();
        shown.push((
            grouped(plan.requests() as u64),
            plural(plan.requests() as u64, "answer"),
            if runs.is_some() {
                "in every run"
            } else {
                "in this run"
            }
            .into(),
        ));
        shown.push((
            "0".into(),
            "requests".into(),
            "simulated on this computer".into(),
        ));
        amounts(ui, &shown);
        return Ok(());
    }
    let e = estimate(model, plan)?;
    let output = grouped(e.max_output_tokens);
    let shown = match runs {
        Some(runs) => {
            let requests = e.max_requests * u64::from(runs.count);
            [
                every(runs),
                (
                    grouped(requests),
                    format!("{} at most", plural(requests, "request")),
                    format!("{} per run, {questions} each", e.max_requests),
                ),
                (
                    output,
                    "output tokens at most".into(),
                    "in every run".into(),
                ),
            ]
        }
        None => [
            (
                grouped(e.max_requests),
                format!("{} at most", plural(e.max_requests, "request")),
                if plan.repeats > 1 {
                    format!("{questions}, {} attempts each", plan.repeats)
                } else {
                    questions
                },
            ),
            (output, "output tokens at most".into(), "in this run".into()),
            (
                format!("≈{}", grouped(e.estimated_input_tokens)),
                "input tokens".into(),
                "estimated from the full plan".into(),
            ),
        ],
    };
    amounts(ui, &shown);
    if e.max_requests < plan.requests() as u64 {
        callout(ui, Tone::Bad, &e.coverage(plan));
    }
    if runs.is_some() && model.stop_at_usd.is_some() {
        hint(ui, "The USD threshold applies to the whole schedule.");
    }
    if model.provider.local() {
        let default = editor::usual_address(model.provider);
        ui.add_space(space::XS);
        let ink = colors(ui).ink;
        fact(
            ui,
            "Destination",
            mono(model.endpoint.as_deref().unwrap_or(default), ink),
        );
    }
    Ok(())
}

/// Large numbers side by side, each with its unit and what it covers.
fn amounts(ui: &mut Ui, shown: &[(String, String, String)]) {
    let c = colors(ui);
    card(ui, |ui| {
        columns(ui, shown.len(), 28., |ui, i| {
            let (value, unit, detail) = &shown[i];
            ui.spacing_mut().item_spacing.y = 2.;
            // A figure is never cut or broken, so a long one is smaller.
            let figure = |size| words(value, Weight::Display, size, c.ink);
            let extend = Some(egui::TextWrapMode::Extend);
            let whole = egui::WidgetText::from(figure(size::HEADLINE));
            let whole = whole.into_galley(ui, extend, f32::INFINITY, egui::TextStyle::Body);
            let fits = whole.size().x <= ui.available_width();
            let size = if fits { size::HEADLINE } else { size::HEADING };
            ui.add(egui::Label::new(figure(size)).extend());
            ui.label(words(unit, Weight::Medium, size::BODY, c.ink));
            small(ui, detail);
        });
    });
}

/// Everything else that travels with the requests, one click away.
fn review_details(ui: &mut Ui, plan: &Plan, model: &Model, schedule: bool) {
    if let Some(system) = &model.system_prompt {
        let name = ("System prompt included", Topic::SystemPrompt);
        disclosure(ui, "review-system-prompt", name, |ui| {
            code(ui, ui.scope_id().with("system-prompt"), system, None);
        });
    }
    disclosure(
        ui,
        "review-request-details",
        ("Request details and questions", Topic::RequestDetails),
        |ui| {
            let mut rows = Vec::new();
            if let Ok(e) = estimate(model, plan) {
                rows.push((
                    "Input",
                    format!(
                        "about {} tokens at 4 bytes per token, before wrappers",
                        grouped(e.estimated_input_tokens)
                    ),
                ));
            }
            // The destination and the system prompt are already on the page.
            let (request, unset) = stats::request(model);
            let known = |name: &str| ["Endpoint", "System prompt"].contains(&name);
            rows.extend(request.into_iter().filter(|(name, _)| !known(name)));
            if !unset.is_empty() {
                rows.push(("Not set", unset.join(", ").to_lowercase()));
            }
            stats::facts(ui, &rows);
            prompts(ui, plan, schedule);
        },
    );
}

fn prompts(ui: &mut Ui, plan: &Plan, schedule: bool) {
    let name = if schedule {
        "Benchmark details"
    } else {
        "Review questions"
    };
    let name = (name, Topic::Questions);
    disclosure(ui, ("plan-prompts", schedule), name, |ui| {
        help::about(ui, Topic::Questions, |ui| questions(ui, plan, schedule));
    });
}

/// The questions themselves, one after another.
fn questions(ui: &mut Ui, plan: &Plan, schedule: bool) {
    let c = colors(ui);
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
            ui.add_space(space::XS);
            ui.horizontal(|ui| {
                ui.label(mono(&task.id, c.ink));
                small(ui, readable(&task.skill));
            });
            code(
                ui,
                ui.scope_id().with(("prompt", &task.id)),
                &task.prompt,
                None,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_interval_reads_well_after_one_every() {
        for (typed, words) in [
            ("1d", "day"),
            ("24h", "day"),
            ("1m", "minute"),
            ("90m", "1 h 30 min"),
            ("26h", "1 d 2 h"),
            ("90s", "1:30 min"),
            ("6h", "6 hours"),
        ] {
            assert_eq!(spelled(typed), words);
        }
    }
}
