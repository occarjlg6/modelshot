use super::*;
use eframe::egui::{self, RichText, Ui};
use modelshot_core::{
    bench::Track,
    study::{Grade, Observation, Status},
};
use modelshot_engine::{billing_note, display, storage::utc};

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum Answers {
    #[default]
    Summary,
    All,
    Failed,
    Unscored,
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum Pairs {
    #[default]
    Changed,
    Failed,
    All,
}

impl App {
    pub(super) fn results(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            if self.current.is_some() {
                ui.selectable_value(&mut self.page, Page::Inspect, "Evidence");
                ui.selectable_value(&mut self.page, Page::Compare, "Compare");
                if self.current.as_deref().and_then(Opened::study).is_some()
                    && ui.button("Recheck").clicked()
                {
                    self.action = Some(Action::Recheck);
                }
                let legacy_pair = self.baseline.as_ref().is_some_and(|o| o.study().is_none())
                    && self.current.as_ref().is_some_and(|o| o.study().is_none());
                if self.page == Page::Inspect || self.comparison.is_some() || legacy_pair {
                    let export = ui.button("Export report");
                    egui::Popup::menu(&export)
                        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                        .show(|ui| {
                            egui::Frame::new().inner_margin(10).show(ui, |ui| {
                                ui.set_width(360.);
                                self.export_controls(ui);
                            });
                        });
                }
            }
        });
        if self.page == Page::Compare {
            self.compare_page(ui);
        } else {
            self.evidence(ui);
        }
    }

    fn export_controls(&mut self, ui: &mut Ui) {
        let comparison = self.page == Page::Compare;
        ui.spacing_mut().item_spacing.y = 9.;
        sub(
            ui,
            if comparison {
                "Comparison report"
            } else {
                "Snapshot report"
            },
        );
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut self.redact, "Aggregate only");
            ui.add_enabled_ui(!self.redact, |ui| {
                ui.checkbox(&mut self.include_history, "Include history");
            });
        });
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
        ui.collapsing("Selected snapshots", |ui| {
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
                        format!("Both snapshots · {} to {}", id(base), id(current)),
                    );
                } else {
                    hint(ui, format!("One snapshot · {}", id(current)));
                }
            }
        });
        if primary(
            ui,
            if comparison {
                "Export comparison HTML…"
            } else {
                "Export snapshot HTML…"
            },
        ) {
            ui.close();
            self.action = Some(Action::Dialog(Picker::Export));
        }
    }

    fn evidence(&mut self, ui: &mut Ui) {
        let Some(opened) = self.current.clone() else {
            return;
        };
        let row = &opened.entry;
        ui.horizontal_wrapped(|ui| {
            title(ui, &row.model);
            if row.simulated {
                badge(ui, "SIMULATED", false);
            }
            if row.partial() {
                badge(ui, "PARTIAL", true);
            }
            hint(ui, format!("{}  ·  {}", row.provider, utc(row.time_ms)));
        });
        if let Some(summary) = &opened.summary {
            let fresh = row.fresh_coverage.total > 0;
            ui.columns(if fresh { 2 } else { 1 }, |cols| {
                metric(
                    &mut cols[0],
                    Track::Replay,
                    None,
                    (row.replay, row.replay_coverage),
                );
                if fresh {
                    metric(
                        &mut cols[1],
                        Track::Fresh,
                        None,
                        (row.fresh, row.fresh_coverage),
                    );
                }
            });
            if row.partial() {
                ui.colored_label(BAD, "Scores exclude missing and ungraded answers.");
            }
            if !row.simulated {
                hint(ui, display::amount(&summary.operations));
            }
        }
        ui.collapsing("Snapshot details", |ui| {
            hint(
                ui,
                format!(
                    "{}   ·   SHA-256 verified   ·   {}",
                    row.kind,
                    row.path.display()
                ),
            );
            ui.horizontal_wrapped(|ui| {
                if ui.button("Pin baseline").clicked() {
                    self.action = Some(Action::Pin(row.path.clone()));
                }
                if opened.study().is_some() && ui.button("Regrade offline").clicked() {
                    self.action = Some(Action::Regrade);
                }
            });
            if let (Some(record), Some(summary)) = (opened.study(), &opened.summary) {
                run_details(ui, record, summary);
            }
        });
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
        let Some(summary) = &opened.summary else {
            return;
        };
        let coverage = summary.coverage();
        let failures = record
            .run()
            .rows()
            .filter(|(t, o)| {
                o.effective(t, None)
                    .is_some_and(|g| g.passed() == Some(false))
            })
            .count();
        if self.answers == Answers::Summary {
            if failures > 0 {
                self.answers = Answers::Failed;
            } else if coverage.partial() {
                self.answers = Answers::Unscored;
            } else {
                ui.horizontal_wrapped(|ui| {
                    sub(
                        ui,
                        format!("All {} answers earned full credit.", coverage.total),
                    );
                    if ui.button("Show answers").clicked() {
                        self.answers = Answers::All;
                    }
                });
                return;
            }
        }
        ui.horizontal_wrapped(|ui| {
            sub(ui, "Answers");
            ui.selectable_value(
                &mut self.answers,
                Answers::All,
                format!("All ({})", coverage.total),
            );
            if failures > 0 {
                ui.selectable_value(
                    &mut self.answers,
                    Answers::Failed,
                    format!("Below full credit ({failures})"),
                );
            }
            if coverage.partial() {
                ui.selectable_value(
                    &mut self.answers,
                    Answers::Unscored,
                    format!("Ungraded ({})", coverage.total - coverage.graded),
                );
            }
            ui.add(
                egui::TextEdit::singleline(&mut self.filter)
                    .hint_text("Search answers")
                    .desired_width(200.),
            );
        });
        let mut found = false;
        let query = self.filter.trim().to_lowercase();
        for (t, o) in record.run().rows() {
            let Some(g) = o.effective(t, None) else {
                continue;
            };
            if self.answers == Answers::Failed && g.passed() != Some(false)
                || self.answers == Answers::Unscored && g.fraction().is_some()
                || !query.is_empty()
                    && !format!("{} {} {}", t.id, t.category, t.skill)
                        .to_lowercase()
                        .contains(&query)
            {
                continue;
            }
            found = true;
            let score = if o.format_only(t, None) {
                format!("{} · Format-only", pct(g.fraction()))
            } else {
                g.fraction().map_or_else(
                    || {
                        if o.response.status == Status::Complete {
                            "Ungraded".into()
                        } else {
                            o.response.status.label().to_string()
                        }
                    },
                    |v| pct(Some(v)),
                )
            };
            let heading = format!("{} #{}   ·   {}   ·   {}", t.id, o.attempt, t.skill, score);
            egui::CollapsingHeader::new(heading)
                .id_salt((row.id.as_str(), &t.id, o.attempt))
                .show(ui, |ui| {
                    panel(ui, |ui| {
                        hint(
                            ui,
                            format!("{} / {}  ·  {}", t.category, t.skill, g.method.label()),
                        );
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
        if !found {
            hint(ui, "No matching answers.");
        }
    }

    fn choose_pair(&self, ui: &mut Ui) -> Option<Action> {
        let mut action = None;
        ui.columns(2, |cols| {
            for (i, (which, item)) in [("Baseline", &self.baseline), ("Latest", &self.current)]
                .into_iter()
                .enumerate()
            {
                panel(&mut cols[i], |ui| {
                    label(ui, which);
                    if !self.history.entries.is_empty() {
                        egui::ComboBox::from_id_salt(("select", i))
                            .width(ui.available_width())
                            .selected_text(
                                item.as_ref()
                                    .map_or("Select a saved snapshot", |o| o.entry.model.as_str()),
                            )
                            .show_ui(ui, |ui| {
                                for e in self.history.entries.iter().rev() {
                                    let selected =
                                        item.as_ref().is_some_and(|o| o.entry.id == e.id);
                                    let name = format!(
                                        "{} · {}{}",
                                        e.model,
                                        utc(e.time_ms),
                                        if e.simulated { " · SIMULATED" } else { "" }
                                    );
                                    if ui.selectable_label(selected, name).clicked() {
                                        action = Some(if i == 0 {
                                            Action::Pin(e.path.clone())
                                        } else {
                                            Action::CompareWith(e.path.clone())
                                        });
                                    }
                                }
                            });
                    }
                    if let Some(opened) = item {
                        let e = &opened.entry;
                        if self.history.entries.is_empty() {
                            sub(ui, &e.model);
                        }
                        hint(ui, format!("{} · {}", e.provider, utc(e.time_ms)));
                        if e.simulated {
                            badge(ui, "SIMULATED", false);
                        }
                        hint(ui, e.path.display().to_string());
                    }
                    if ui
                        .button(format!("Choose {}…", which.to_lowercase()))
                        .clicked()
                    {
                        action = Some(Action::Dialog(if i == 0 {
                            Picker::Pin
                        } else {
                            Picker::Open
                        }));
                    }
                });
            }
        });
        action
    }

    fn compare_page(&mut self, ui: &mut Ui) {
        if self.comparison.is_none() {
            title(ui, "Compare snapshots");
            if let Some(action) = self.choose_pair(ui) {
                self.action = Some(action);
            }
            let (Some(a), Some(b)) = (&self.baseline, &self.current) else {
                hint(
                    ui,
                    "Choose two snapshots of the same benchmark. Recheck a saved snapshot to repeat its questions.",
                );
                return;
            };
            if matches!(a.document, Document::Demo(_)) && matches!(b.document, Document::Demo(_)) {
                hint(
                    ui,
                    "Open Export report to compare both legacy examples offline.",
                );
            } else {
                ui.colored_label(BAD, "These snapshots cannot be paired. Check the benchmark, simulation type, replay seed and repetitions.");
            }
            return;
        }
        let (Some(a), Some(b)) = (self.baseline.clone(), self.current.clone()) else {
            return;
        };
        let (Some(before), Some(after), Some(cmp)) =
            (a.study(), b.study(), self.comparison.as_ref())
        else {
            return;
        };
        let lower = cmp
            .paired
            .iter()
            .filter(|p| matches!((p.before,p.after),(Some(x),Some(y)) if y<x))
            .count();
        let matched = cmp.paired.iter().filter(|p| p.matched_attempts > 0).count();
        let lost = cmp
            .paired
            .iter()
            .map(|p| p.lost_attempts.len())
            .sum::<usize>();
        let headline = if matched == 0 {
            "No comparable Replay scores".into()
        } else {
            format!("{lower} of {matched} Replay questions scored lower")
        };
        ui.horizontal_wrapped(|ui| {
            title(ui, headline);
            if a.entry.simulated || b.entry.simulated {
                badge(ui, "SIMULATED", false);
            }
            if a.entry.partial() || b.entry.partial() {
                badge(ui, "PARTIAL", true);
            }
        });
        let subjects = if a.entry.model == b.entry.model {
            format!(
                "{}  ·  {} to {}",
                a.entry.model,
                utc(a.entry.time_ms),
                utc(b.entry.time_ms)
            )
        } else {
            format!("{}  vs  {}", a.entry.model, b.entry.model)
        };
        let picker = egui::CollapsingHeader::new(format!("{subjects}    ·    Change snapshots"))
            .id_salt("change-pair")
            .show(ui, |ui| self.choose_pair(ui));
        if let Some(action) = picker.body_returned.flatten() {
            self.action = Some(action);
        }
        let overall = cmp
            .groups
            .iter()
            .filter(|d| d.category.is_none() && d.before_coverage.total > 0);
        ui.columns(overall.clone().count().max(1), |cols| {
            for (column, d) in cols.iter_mut().zip(overall) {
                metric(
                    column,
                    d.track,
                    Some((d.before, d.before_coverage)),
                    (d.after, d.after_coverage),
                );
            }
        });
        if lost > 0 {
            ui.colored_label(
                BAD,
                format!("{lost} previously graded attempts are now ungraded."),
            );
        }
        if a.entry.partial() || b.entry.partial() {
            ui.colored_label(
                BAD,
                "Partial coverage. Missing answers may bias the comparison.",
            );
        }
        if a.entry.id == b.entry.id {
            ui.colored_label(BAD, "Both selections are the same snapshot.");
        }
        let demo = a.entry.path.starts_with(self.home.0.join("examples"))
            && a.entry.simulated
            && b.entry.simulated;
        if demo {
            hint(
                ui,
                "Offline example. Two simulated runs show how to inspect a change. Open a row below to see both answers.",
            );
        } else {
            hint(
                ui,
                "Observed differences only. Individual answers are paired on Replay. Fresh compares groups of questions.",
            );
        }
        let details = if !cmp.configuration_changes.is_empty() {
            "Analysis details  ·  Settings differ"
        } else {
            "Analysis details"
        };
        ui.collapsing(details, |ui| {
            analysis_details(ui, cmp);
        });
        ui.horizontal_wrapped(|ui| {
            sub(ui, "Replay answers");
            ui.selectable_value(&mut self.pairs, Pairs::Changed, "Changes");
            ui.selectable_value(&mut self.pairs, Pairs::Failed, "Below full credit");
            ui.selectable_value(&mut self.pairs, Pairs::All, "All");
        });
        let mut found = false;
        for ((task, x), (_, y)) in before.run().rows().zip(after.run().rows()) {
            if task.track != Track::Replay {
                continue;
            }
            let (Some(old), Some(new)) = (x.effective(task, None), y.effective(task, None)) else {
                continue;
            };
            let lost = old.points().is_some() && new.points().is_none();
            if self.pairs == Pairs::Changed
                && old.method == new.method
                && old.fraction() == new.fraction()
                || self.pairs == Pairs::Failed && new.passed() != Some(false)
            {
                continue;
            }
            found = true;
            let reason = if lost {
                " · Newly ungraded"
            } else if old.method != new.method {
                " · Grading method changed"
            } else if y.format_only(task, None) {
                " · Format-only"
            } else {
                ""
            };
            let title = format!(
                "{} #{}   ·   {}    {} to {}{}",
                task.id,
                x.attempt,
                task.skill,
                pct(old.fraction()),
                pct(new.fraction()),
                reason
            );
            egui::CollapsingHeader::new(title)
                .id_salt(("pair", &a.entry.id, &b.entry.id, &task.id, x.attempt))
                .show(ui, |ui| {
                    panel(ui, |ui| {
                        ui.monospace(&task.prompt);
                        label(ui, "REFERENCE");
                        ui.monospace(&task.reference);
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
        if !found {
            hint(
                ui,
                "No matching Replay answers. Select All to see every pair.",
            );
        }
    }
}

fn run_details(ui: &mut Ui, record: &Record, summary: &Summary) {
    let op = &summary.operations;
    hint(ui, display::statuses(op));
    hint(ui, display::design(&record.run().plan));
    ui.collapsing("Performance by skill and repeated attempts",|ui|{
        for g in summary.groups.iter().filter(|g|g.skill.is_some()) {
            ui.label(format!(
                "{} · {} / {} · {} · {} · mean within-task range {}",
                g.track.label(),
                g.category.as_deref().unwrap_or_default(),
                g.skill.as_deref().unwrap_or_default(),
                pct(g.mean),
                g.coverage().label(),
                pct(g.repeat_variation)
            ));
            if let Some(w)=g.saturation {ui.colored_label(BAD,w);}
        }
        hint(ui,"Range is the highest minus lowest graded score per task, averaged over tasks with multiple grades.");
        hint(ui,"Extreme scores may limit sensitivity.");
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

fn analysis_details(ui: &mut Ui, cmp: &Comparison) {
    for msg in &cmp.warnings {
        hint(ui, msg);
    }
    if !cmp.fresh_mix.is_empty() {
        ui.collapsing(
            "Fresh operations by design level · baseline to latest",
            |ui| {
                for (name, (before, after)) in &cmp.fresh_mix {
                    ui.label(format!("{name} · {before} to {after}"));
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
        egui::ScrollArea::horizontal().show(ui, |ui| {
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
}

type Score = (Option<f64>, analysis::Coverage);

fn metric(ui: &mut Ui, track: Track, before: Option<Score>, (score, coverage): Score) {
    panel(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 6.;
        let name = if track == Track::Replay {
            "Replay  ·  repeated questions"
        } else {
            "Fresh  ·  new questions"
        };
        label(ui, name);
        ui.horizontal_wrapped(|ui| {
            if let Some((value, _)) = before {
                ui.label(RichText::new(pct(value)).size(23.).color(MUTED));
                let (r, _) = ui.allocate_exact_size(egui::vec2(24., 20.), egui::Sense::hover());
                ui.painter().arrow(
                    r.left_center(),
                    egui::vec2(23., 0.),
                    egui::Stroke::new(1.7, MUTED),
                );
            }
            let color = match (before, score) {
                (Some((Some(old), _)), Some(new)) if new < old => BAD,
                _ => ACCENT,
            };
            ui.label(RichText::new(pct(score)).color(color).size(27.).strong());
        });
        let text = if let Some((_, c)) = before {
            if c.graded == coverage.graded && c.total == coverage.total {
                format!("{}/{} graded in each run", c.graded, c.total)
            } else {
                format!(
                    "{}/{} graded before · {}/{} after",
                    c.graded, c.total, coverage.graded, coverage.total
                )
            }
        } else {
            coverage.label()
        };
        hint(ui, text);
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
