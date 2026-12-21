//! Results of one snapshot and the comparison of two.
//!
//! Both views lead with the finding, keep graded coverage beside every
//! score and open the recorded evidence in place. All numbers come from
//! `modelshot_core::analysis`. Nothing here computes a score.
use super::*;
use crate::diff::changed_lines;
use crate::icons::{self, Icon};
use eframe::egui::{self, Align, Id, Layout, Margin, RichText, Sense, Stroke, Ui, pos2, vec2};
use modelshot_core::{
    analysis::Delta,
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

const REPLAY_HELP: &str = "Replay repeats the same questions on every recheck, so each answer can be compared with the earlier answer to the identical question.";
const FRESH_HELP: &str = "Fresh uses newly generated questions of the same kind on every recheck. Its score compares groups of questions, never individual answers.";

impl App {
    pub(super) fn results(&mut self, ui: &mut Ui) {
        let Some(current) = self.current.clone() else {
            if self.page == Page::Compare {
                self.compare_page(ui);
            } else {
                empty(
                    ui,
                    "No snapshot is open",
                    "Choose one in Snapshots, or open a snapshot file from Tools.",
                );
            }
            return;
        };
        let legacy_pair = self.baseline.as_ref().is_some_and(|o| o.study().is_none())
            && current.study().is_none();
        let exportable = self.page == Page::Inspect || self.comparison.is_some() || legacy_pair;
        let pinned = self
            .baseline
            .as_ref()
            .is_some_and(|b| b.entry.id == current.entry.id);
        let mut page = self.page;
        egui::Sides::new().height(CONTROL + 4.).show(
            ui,
            |ui| {
                segmented(
                    ui,
                    &mut page,
                    &[
                        (Page::Inspect, "This snapshot".into()),
                        (Page::Compare, "Compare".into()),
                    ],
                );
            },
            |ui| {
                if current.study().is_some()
                    && primary(ui, "Recheck")
                        .on_hover_text(
                            "Ask the same questions again and compare the answers with this snapshot.",
                        )
                        .clicked()
                {
                    self.action = Some(Action::Recheck);
                }
                if exportable {
                    let export = companion(ui, "Export report");
                    // A plain popup, not a menu: menus draw their controls
                    // without frames, which would hide the checkboxes.
                    egui::Popup::from_toggle_button_response(&export)
                        .align(egui::RectAlign::BOTTOM_END)
                        .gap(6.)
                        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                        .show(|ui| {
                            egui::Frame::new().inner_margin(8).show(ui, |ui| {
                                ui.set_width(360.);
                                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                                    self.export_controls(ui);
                                });
                            });
                        });
                }
                if pinned {
                    tag(ui, "Baseline", Tone::Accent)
                        .on_hover_text("New comparisons use this snapshot as the starting point.");
                } else if quiet(ui, "Pin as baseline")
                    .on_hover_text("Compare other snapshots against this one.")
                    .clicked()
                {
                    self.action = Some(Action::Pin(current.entry.path.clone()));
                }
            },
        );
        self.page = page;
        ui.add_space(space::M);
        if self.page == Page::Compare {
            self.compare_page(ui);
        } else {
            self.evidence(ui);
        }
    }

    fn export_controls(&mut self, ui: &mut Ui) {
        let comparison = self.page == Page::Compare;
        ui.spacing_mut().item_spacing.y = 9.;
        heading(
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
        if self.redact {
            callout(
                ui,
                Tone::Neutral,
                "Only aggregate results will be exported. Identity, billing and source text are omitted.",
            );
        } else {
            callout(
                ui,
                Tone::Warn,
                "Full reports contain private prompts, responses, settings and review evidence.",
            );
        }
        disclosure(ui, "export-selection", "Selected snapshots", |ui| {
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
        )
        .clicked()
        {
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
                tag(ui, "Simulated", Tone::Neutral)
                    .on_hover_text("Scripted answers. They say nothing about a real model.");
            }
            if row.partial() {
                tag(ui, "Partial", Tone::Warn)
                    .on_hover_text("Some planned answers are missing or ungraded.");
            }
        });
        ui.label(
            RichText::new(format!(
                "{}  ·  {}",
                provider_name(&row.provider),
                when(row.time_ms)
            ))
            .size(13.)
            .color(MUTED),
        )
        .on_hover_text(utc(row.time_ms));
        ui.add_space(space::S);
        if let Some(summary) = &opened.summary {
            let mut scores = vec![(Track::Replay, None, (row.replay, row.replay_coverage), None)];
            if row.fresh_coverage.total > 0 {
                scores.push((Track::Fresh, None, (row.fresh, row.fresh_coverage), None));
            }
            score_card(ui, &scores);
            if row.partial() {
                callout(
                    ui,
                    Tone::Warn,
                    "Scores exclude missing and ungraded answers.",
                );
            }
            if !row.simulated {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Spending").size(13.).color(SECONDARY));
                    hint(ui, display::amount(&summary.operations));
                });
            }
        }
        disclosure(
            ui,
            ("snapshot-details", &row.id),
            "Snapshot details",
            |ui| {
                facts(
                    ui,
                    &[
                        ("Kind", row.kind.clone()),
                        ("Integrity", "SHA-256 verified".into()),
                        ("File", row.path.display().to_string()),
                    ],
                );
                if let (Some(record), Some(summary)) = (opened.study(), &opened.summary) {
                    run_details(ui, record, summary);
                }
                if opened.study().is_some()
                && secondary(ui, "Regrade offline")
                    .on_hover_text(
                        "Grade the recorded answers again without sending any request. A new snapshot is saved only when a score changes.",
                    )
                    .clicked()
            {
                self.action = Some(Action::Regrade);
            }
            },
        );
        let Some(record) = opened.study() else {
            if let Document::Demo(r) = &opened.document {
                for (i, e) in r.run().evaluations.iter().enumerate() {
                    card(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(mono(&e.challenge.id));
                            ui.label(mono(format!("{}/{}", e.score.awarded, e.score.maximum)));
                        });
                        overline(ui, "Prompt");
                        code(
                            ui,
                            Id::unique(("legacy", &row.id, i)),
                            &e.challenge.prompt,
                            None,
                        );
                        selectable(ui, |ui| {
                            ui.label(format!(
                                "Expected {:?}   Actual {:?}",
                                e.challenge.expected, e.raw_response
                            ));
                        });
                        hint(ui, &e.challenge.rationale);
                    });
                }
            }
            return;
        };
        let Some(summary) = &opened.summary else {
            return;
        };
        ui.add_space(space::S);
        let coverage = summary.coverage();
        let repeats = record.run().plan.repeats;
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
                egui::Frame::new()
                    .fill(GOOD_SOFT)
                    .corner_radius(8)
                    .inner_margin(Margin::symmetric(12, 6))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal(|ui| {
                            icons::icon(ui, Icon::Check, 16., GOOD);
                            ui.label(
                                RichText::new(format!(
                                    "All {} answers earned full credit.",
                                    coverage.total
                                ))
                                .color(INK),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if secondary(ui, "Show answers").clicked() {
                                    self.answers = Answers::All;
                                }
                            });
                        });
                    });
                return;
            }
        }
        let mut filters = vec![(Answers::All, format!("All ({})", coverage.total))];
        if failures > 0 {
            filters.push((Answers::Failed, format!("Below full credit ({failures})")));
        }
        if coverage.partial() {
            filters.push((
                Answers::Unscored,
                format!("Ungraded ({})", coverage.total - coverage.graded),
            ));
        }
        egui::Sides::new().height(CONTROL + 4.).show(
            ui,
            |ui| {
                heading(ui, "Answers");
                ui.add_space(space::XS);
                segmented(ui, &mut self.answers, &filters);
            },
            |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.filter)
                        .hint_text("Search answers")
                        .desired_width(170.),
                )
                .on_hover_text("Filter by question ID, category or skill.");
            },
        );
        let mut found = false;
        let query = self.filter.trim().to_lowercase();
        list(ui, |ui| {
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
                if found {
                    list_divider(ui);
                }
                found = true;
                let format_only = o.format_only(t, None);
                let (state, score) = match g.fraction() {
                    Some(v) => (
                        if g.passed() == Some(false) {
                            Sign::Below
                        } else {
                            Sign::Full
                        },
                        if format_only {
                            format!("{} · Format-only", pct(Some(v)))
                        } else {
                            pct(Some(v))
                        },
                    ),
                    None => (
                        Sign::Ungraded,
                        if o.response.status == Status::Complete {
                            "Ungraded".into()
                        } else {
                            o.response.status.label().to_string()
                        },
                    ),
                };
                let id = Id::unique(("answer", &row.id, &t.id, o.attempt));
                fold(
                    ui,
                    id,
                    false,
                    |ui| {
                        mark(ui, state);
                        ui.label(mono(&t.id));
                        if repeats > 1 {
                            ui.label(
                                RichText::new(format!("attempt {}", o.attempt))
                                    .size(size::SMALL)
                                    .color(MUTED),
                            );
                        }
                        ui.label(RichText::new(&t.skill).size(13.).color(MUTED));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(mono(score).color(if state == Sign::Full {
                                INK
                            } else {
                                Tone::ink(if state == Sign::Below {
                                    Tone::Bad
                                } else {
                                    Tone::Warn
                                })
                            }));
                        });
                    },
                    |ui| {
                        list_detail(ui, |ui| {
                            hint(
                                ui,
                                format!("{} / {}  ·  {}", t.category, t.skill, g.method.label()),
                            );
                            overline(ui, "Prompt");
                            code(ui, id.with("prompt"), &t.prompt, None);
                            overline(ui, "Reference answer");
                            code(ui, id.with("reference"), &t.reference, None);
                            hint(ui, &t.rationale);
                            answer(ui, id, o, &g, o.diagnostic(t, None), None);
                            if o.response.status == Status::Complete
                                && secondary(ui, "Review answer")
                                    .on_hover_text(
                                        "Record a human verdict with evidence. The original grade is kept.",
                                    )
                                    .clicked()
                            {
                                self.action = Some(Action::PrepareReview(t.id.clone(), o.attempt));
                            }
                        });
                    },
                );
            }
            if !found {
                ui.add_space(space::M);
                ui.horizontal(|ui| {
                    ui.add_space(space::M);
                    hint(ui, "No matching answers.");
                });
                ui.add_space(space::M);
            }
        });
    }

    fn choose_pair(&self, ui: &mut Ui) -> Option<Action> {
        let mut action = None;
        ui.columns(2, |cols| {
            for (i, (which, item)) in [("Baseline", &self.baseline), ("Latest", &self.current)]
                .into_iter()
                .enumerate()
            {
                card(&mut cols[i], |ui| {
                    ui.spacing_mut().item_spacing.y = 6.;
                    field_label(ui, which);
                    if !self.history.entries.is_empty() {
                        combo(("select", i))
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
                                        when(e.time_ms),
                                        if e.simulated { " · Simulated" } else { "" }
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
                            ui.label(RichText::new(&e.model).size(size::HEADING).color(INK));
                        }
                        ui.horizontal_wrapped(|ui| {
                            hint(
                                ui,
                                format!("{} · {}", provider_name(&e.provider), when(e.time_ms)),
                            );
                            if e.simulated {
                                tag(ui, "Simulated", Tone::Neutral);
                            }
                        });
                        ui.add(
                            egui::Label::new(
                                RichText::new(e.path.display().to_string())
                                    .size(size::SMALL)
                                    .color(MUTED),
                            )
                            .truncate(),
                        );
                    }
                    if icon_button(
                        ui,
                        Icon::Folder,
                        &format!("Choose {} file…", which.to_lowercase()),
                        true,
                    )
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
            hint(
                ui,
                "Choose two snapshots of the same benchmark. Recheck a saved snapshot to repeat its questions.",
            );
            ui.add_space(space::S);
            if let Some(action) = self.choose_pair(ui) {
                self.action = Some(action);
            }
            let (Some(a), Some(b)) = (&self.baseline, &self.current) else {
                return;
            };
            if matches!(a.document, Document::Demo(_)) && matches!(b.document, Document::Demo(_)) {
                callout(
                    ui,
                    Tone::Neutral,
                    "Open Export report to compare both legacy examples offline.",
                );
            } else {
                callout(
                    ui,
                    Tone::Bad,
                    "These snapshots cannot be paired. Check the benchmark, simulation type, replay seed and repetitions.",
                );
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
        let count = |test: fn(f64, f64) -> bool| {
            cmp.paired
                .iter()
                .filter(|p| matches!((p.before, p.after), (Some(x), Some(y)) if test(x, y)))
                .count()
        };
        let lower = count(|x, y| y < x);
        let higher = count(|x, y| y > x);
        let unchanged = count(|x, y| x == y);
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
                tag(ui, "Simulated", Tone::Neutral)
                    .on_hover_text("Scripted answers. They say nothing about a real model.");
            }
            if a.entry.partial() || b.entry.partial() {
                tag(ui, "Partial", Tone::Warn)
                    .on_hover_text("Some planned answers are missing or ungraded.");
            }
        });
        if matched > 0 {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 6.;
                for (state, n, word) in [
                    (Sign::Lower, lower, "lower"),
                    (Sign::Higher, higher, "higher"),
                    (Sign::Same, unchanged, "unchanged"),
                    (Sign::Ungraded, lost, "now ungraded"),
                ] {
                    if n == 0 && matches!(state, Sign::Ungraded | Sign::Higher) {
                        continue;
                    }
                    mark(ui, state);
                    ui.label(RichText::new(format!("{n} {word}")).color(SECONDARY));
                    ui.add_space(space::S);
                }
            });
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 6.;
            for (role, entry) in [("Baseline", &a.entry), ("Latest", &b.entry)] {
                if role == "Latest" {
                    icons::icon(ui, Icon::Forward, 14., MUTED);
                }
                ui.label(RichText::new(role).size(13.).color(MUTED));
                ui.add(
                    egui::Label::new(RichText::new(&entry.model).size(13.).color(INK)).truncate(),
                );
                ui.label(RichText::new(when(entry.time_ms)).size(13.).color(MUTED))
                    .on_hover_text(utc(entry.time_ms));
            }
        });
        let picker = disclosure(ui, "change-pair", "Change snapshots", |ui| {
            self.choose_pair(ui)
        });
        if let Some(action) = picker.flatten() {
            self.action = Some(action);
        }
        ui.add_space(space::XS);
        let overall = cmp
            .groups
            .iter()
            .filter(|d| d.category.is_none() && d.before_coverage.total > 0)
            .map(|d| {
                (
                    d.track,
                    Some((d.before, d.before_coverage)),
                    (d.after, d.after_coverage),
                    Some(d),
                )
            })
            .collect::<Vec<_>>();
        score_card(ui, &overall);
        if let Some(d) = cmp
            .groups
            .iter()
            .find(|d| d.category.is_none() && d.track == Track::Replay)
            && matched > 0
        {
            callout(ui, Tone::Neutral, &reliability(d, a.entry.simulated));
        }
        if lost > 0 {
            callout(
                ui,
                Tone::Warn,
                &format!("{lost} previously graded attempts are now ungraded."),
            );
        }
        if a.entry.partial() || b.entry.partial() {
            callout(
                ui,
                Tone::Warn,
                "Partial coverage. Missing answers may bias the comparison.",
            );
        }
        if a.entry.id == b.entry.id {
            callout(ui, Tone::Warn, "Both selections are the same snapshot.");
        }
        let demo = a.entry.path.starts_with(self.home.0.join("examples"))
            && a.entry.simulated
            && b.entry.simulated;
        if demo {
            hint(
                ui,
                "Offline example. Two simulated runs show how to inspect a change. Open a row below to see both answers.",
            );
        }
        let details = if !cmp.configuration_changes.is_empty() {
            "Analysis details  ·  Settings differ"
        } else {
            "Analysis details"
        };
        disclosure(ui, "analysis-details", details, |ui| {
            analysis_details(ui, cmp);
        });
        ui.add_space(space::S);

        // Classify every paired Replay answer once, then filter for display.
        let mut pairs = Vec::new();
        for ((task, x), (_, y)) in before.run().rows().zip(after.run().rows()) {
            if task.track != Track::Replay {
                continue;
            }
            let (Some(old), Some(new)) = (x.effective(task, None), y.effective(task, None)) else {
                continue;
            };
            let changed = old.method != new.method || old.fraction() != new.fraction();
            let failed = new.passed() == Some(false);
            pairs.push((task, x, y, old, new, changed, failed));
        }
        let total = pairs.len();
        let changes = pairs.iter().filter(|p| p.5).count();
        let failing = pairs.iter().filter(|p| p.6).count();
        ui.horizontal_wrapped(|ui| {
            heading(ui, "Replay answers");
            ui.add_space(space::XS);
            segmented(
                ui,
                &mut self.pairs,
                &[
                    (Pairs::Changed, format!("Changed ({changes})")),
                    (Pairs::Failed, format!("Below full credit ({failing})")),
                    (Pairs::All, format!("All ({total})")),
                ],
            );
        });
        let repeats = before.run().plan.repeats;
        let mut found = false;
        list(ui, |ui| {
            for (task, x, y, old, new, changed, failed) in pairs {
                if self.pairs == Pairs::Changed && !changed
                    || self.pairs == Pairs::Failed && !failed
                {
                    continue;
                }
                if found {
                    list_divider(ui);
                }
                found = true;
                let lost = old.points().is_some() && new.points().is_none();
                let state = match (old.fraction(), new.fraction()) {
                    (Some(before), Some(after)) if after < before => Sign::Lower,
                    (Some(before), Some(after)) if after > before => Sign::Higher,
                    (Some(_), Some(_)) => Sign::Same,
                    (None, Some(_)) if new.passed() == Some(false) => Sign::Below,
                    (None, Some(_)) => Sign::Full,
                    _ => Sign::Ungraded,
                };
                let reason = if lost {
                    Some("Newly ungraded")
                } else if old.method != new.method {
                    Some("Grading method changed")
                } else if y.format_only(task, None) {
                    Some("Format-only")
                } else {
                    None
                };
                let id = Id::unique(("pair", &a.entry.id, &b.entry.id, &task.id, x.attempt));
                fold(
                    ui,
                    id,
                    false,
                    |ui| {
                        mark(ui, state);
                        ui.label(mono(&task.id));
                        if repeats > 1 {
                            ui.label(
                                RichText::new(format!("attempt {}", x.attempt))
                                    .size(size::SMALL)
                                    .color(MUTED),
                            );
                        }
                        ui.label(RichText::new(&task.skill).size(13.).color(MUTED));
                        if let Some(reason) = reason {
                            tag(ui, reason, if lost { Tone::Warn } else { Tone::Neutral });
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(mono(pct(new.fraction())).color(match state {
                                Sign::Lower | Sign::Below => BAD,
                                Sign::Ungraded => WARN,
                                _ => INK,
                            }));
                            icons::icon(ui, Icon::Forward, 12., MUTED);
                            ui.label(mono(pct(old.fraction())).color(MUTED));
                        });
                    },
                    |ui| {
                        list_detail(ui, |ui| {
                            overline(ui, "Prompt");
                            code(ui, id.with("prompt"), &task.prompt, None);
                            overline(ui, "Reference answer");
                            code(ui, id.with("reference"), &task.reference, None);
                            hint(ui, &task.rationale);
                            ui.add_space(space::XS);
                            let marks = match (&x.response.raw, &y.response.raw) {
                                (Some(left), Some(right)) if left != right => {
                                    Some(changed_lines(left, right))
                                }
                                _ => None,
                            };
                            let sides = [
                                ("Before", &a.entry, x, &*old, marks.as_ref().map(|m| &m.0)),
                                ("After", &b.entry, y, &*new, marks.as_ref().map(|m| &m.1)),
                            ];
                            let side = |ui: &mut Ui,
                                        (name, entry, o, g, marks): (
                                &str,
                                &Entry,
                                &Observation,
                                &Grade,
                                Option<&Vec<bool>>,
                            )| {
                                ui.push_id(name, |ui| {
                                    ui.spacing_mut().item_spacing.y = 8.;
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(RichText::new(name).color(INK));
                                        ui.label(
                                            RichText::new(format!(
                                                "{} · {}",
                                                entry.model,
                                                when(entry.time_ms)
                                            ))
                                            .size(size::SMALL)
                                            .color(MUTED),
                                        );
                                        ui.label(mono(pct(g.fraction())));
                                    });
                                    answer(
                                        ui,
                                        id.with(name),
                                        o,
                                        g,
                                        o.diagnostic(task, None),
                                        marks.map(Vec::as_slice),
                                    );
                                });
                            };
                            // Two columns need room for code. Narrow windows stack.
                            if ui.available_width() >= 560. {
                                ui.columns(2, |columns| {
                                    for (column, data) in columns.iter_mut().zip(sides) {
                                        // Columns justify by default, which stretches
                                        // the spaces of wrapped evidence text.
                                        column.with_layout(Layout::top_down(Align::Min), |ui| {
                                            side(ui, data);
                                        });
                                    }
                                });
                            } else {
                                for data in sides {
                                    side(ui, data);
                                    ui.add_space(space::S);
                                }
                            }
                            if marks.is_some() {
                                ui.horizontal(|ui| {
                                    let (bar, _) =
                                        ui.allocate_exact_size(vec2(3., 14.), Sense::hover());
                                    ui.painter().rect_filled(bar, 0, WARN);
                                    hint(
                                        ui,
                                        "Marked lines differ between the two responses. The comparison is textual and does not affect any score.",
                                    );
                                });
                            }
                        });
                    },
                );
            }
            if !found {
                ui.add_space(space::M);
                ui.horizontal(|ui| {
                    ui.add_space(space::M);
                    hint(
                        ui,
                        "No matching Replay answers. Select All to see every pair.",
                    );
                });
                ui.add_space(space::M);
            }
        });
    }
}

/// Aligned name and value rows for recorded facts.
fn facts(ui: &mut Ui, rows: &[(&str, String)]) {
    selectable(ui, |ui| {
        for (name, value) in rows {
            fact(ui, name, RichText::new(value).size(13.).color(INK));
        }
    });
}

fn run_details(ui: &mut Ui, record: &Record, summary: &Summary) {
    let op = &summary.operations;
    facts(
        ui,
        &[
            ("Responses", display::statuses(op)),
            ("Design", display::design(&record.run().plan)),
            ("Billing", billing_note(record.run().model.provider).into()),
        ],
    );
    disclosure(
        ui,
        ("by-skill", record.id()),
        "Performance by skill and repeated attempts",
        |ui| {
            egui::ScrollArea::horizontal()
                .id_salt("by-skill")
                .show(ui, |ui| {
                    egui::Grid::new("by-skill")
                        .num_columns(5)
                        .spacing([18., 6.])
                        .striped(true)
                        .show(ui, |ui| {
                            for name in ["Track", "Skill", "Score", "Graded", "Range within task"] {
                                overline(ui, name);
                            }
                            ui.end_row();
                            for g in summary.groups.iter().filter(|g| g.skill.is_some()) {
                                ui.label(g.track.label());
                                ui.label(format!(
                                    "{} / {}",
                                    g.category.as_deref().unwrap_or_default(),
                                    g.skill.as_deref().unwrap_or_default()
                                ));
                                ui.label(mono(pct(g.mean)));
                                ui.label(g.coverage().label());
                                ui.label(mono(pct(g.repeat_variation)));
                                ui.end_row();
                                if let Some(warning) = g.saturation {
                                    ui.label("");
                                    ui.colored_label(WARN, warning);
                                    ui.end_row();
                                }
                            }
                        });
                });
            hint(
                ui,
                "Range is the highest minus lowest graded score per task, averaged over tasks with multiple grades.",
            );
            hint(ui, "Extreme scores may limit sensitivity.");
        },
    );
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
    disclosure(
        ui,
        ("identity", record.id()),
        "Model identity, usage and configuration",
        |ui| {
            selectable(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 5.;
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
                        ui.label(mono(format!("SHA-256 · {}", m.sha256)));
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
        },
    );
}

/// How far the Replay result can be trusted, in the engine's own terms.
/// An observed difference, an exact test and an interval are kept apart.
fn reliability(d: &Delta, simulated: bool) -> String {
    let mut text = String::from(
        "How reliable is this? The scores above are observed differences between two runs.",
    );
    if let Some(p) = d.exact_p {
        let verdict = if d.adjusted_p.unwrap_or(p) <= 0.05 {
            "a full-credit difference at the 5% level"
        } else {
            "inconclusive at the 5% level"
        };
        let value = if p < 0.0001 {
            "p < 0.0001".into()
        } else {
            format!("p = {p:.4}")
        };
        let adjusted = d
            .adjusted_p
            .map(|q| format!(" (Holm-adjusted p = {q:.4})"))
            .unwrap_or_default();
        text.push_str(&format!(
            " {} answers lost full credit and {} gained it. McNemar's exact test gives {value}{adjusted}, {verdict}.",
            d.newly_failed.unwrap_or(0),
            d.newly_solved.unwrap_or(0)
        ));
    }
    match d.interval {
        Some(interval) => text.push_str(&format!(
            " Exploratory 95% interval for the change: {} to {}.",
            points(interval.low),
            points(interval.high)
        )),
        None => text.push_str(&format!(
            " No 95% interval: {}.",
            d.interval_reason.unwrap_or("insufficient information")
        )),
    }
    text.push_str(" One comparison cannot establish a lasting change in a model.");
    if simulated {
        text.push_str(" Simulated data illustrates the method only.");
    }
    text
}

fn analysis_details(ui: &mut Ui, cmp: &Comparison) {
    for msg in &cmp.warnings {
        hint(ui, msg);
    }
    if !cmp.fresh_mix.is_empty() {
        disclosure(
            ui,
            "fresh-mix",
            "Fresh operations by design level · baseline to latest",
            |ui| {
                for (name, (before, after)) in &cmp.fresh_mix {
                    ui.label(format!("{name} · {before} to {after}"));
                }
            },
        );
    }
    if !cmp.configuration_changes.is_empty() {
        disclosure(
            ui,
            "configuration-changes",
            &format!(
                "Configuration changes ({})",
                cmp.configuration_changes.len()
            ),
            |ui| {
                selectable(ui, |ui| {
                    for change in &cmp.configuration_changes {
                        ui.label(change);
                    }
                });
            },
        );
    }
    card(ui, |ui| {
        heading(ui, "Capability changes");
        egui::ScrollArea::horizontal()
            .id_salt("capability-changes")
            .show(ui, |ui| {
                egui::Grid::new("results")
                    .num_columns(6)
                    .spacing([20., 7.])
                    .striped(true)
                    .show(ui, |ui| {
                        for name in [
                            "Task group",
                            "Before",
                            "After",
                            "Change",
                            "95% interval",
                            "Exact test",
                        ] {
                            overline(ui, name);
                        }
                        ui.end_row();
                        for d in &cmp.groups {
                            ui.label(format!(
                                "{} / {}",
                                d.track.label(),
                                d.category.as_deref().unwrap_or("all")
                            ));
                            for (v, c) in
                                [(d.before, d.before_coverage), (d.after, d.after_coverage)]
                            {
                                let text = format!("{} · {}/{}", pct(v), c.graded, c.total);
                                ui.label(mono(text).color(if c.partial() { WARN } else { INK }))
                                    .on_hover_text(c.label());
                            }
                            if let Some(e) = d.effect {
                                ui.label(mono(points(e)).color(if e < 0. {
                                    BAD
                                } else if e > 0. {
                                    GOOD
                                } else {
                                    INK
                                }));
                            } else {
                                ui.label("—");
                            }
                            ui.label(mono(d.interval.map_or("—".into(), |c| {
                                format!("{} to {}", points(c.low), points(c.high))
                            })))
                            .on_hover_text(
                                d.interval_reason.unwrap_or("Exploratory task bootstrap"),
                            );
                            ui.label(mono(match (d.exact_p, d.adjusted_p) {
                                (Some(p), Some(adjusted)) => {
                                    format!("p {p:.4} · Holm {adjusted:.4}")
                                }
                                (Some(p), None) => format!("p {p:.4}"),
                                _ => "—".into(),
                            }))
                            .on_hover_text(
                                "McNemar's exact test on full-credit changes, single-attempt Replay only.",
                            );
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
type Metric<'a> = (Track, Option<Score>, Score, Option<&'a Delta>);

/// The headline scores. One surface, one column per track, never combined.
fn score_card(ui: &mut Ui, metrics: &[Metric]) {
    if metrics.is_empty() {
        return;
    }
    card(ui, |ui| {
        ui.columns(metrics.len(), |columns| {
            for (column, (track, before, score, delta)) in columns.iter_mut().zip(metrics) {
                metric(column, *track, *before, *score, *delta);
            }
        });
        if metrics.len() == 2 {
            let bounds = ui.min_rect();
            ui.painter().line_segment(
                [
                    pos2(bounds.center().x - 8., bounds.top()),
                    pos2(bounds.center().x - 8., bounds.bottom()),
                ],
                Stroke::new(1.0_f32, LINE),
            );
        }
    });
}

fn metric(
    ui: &mut Ui,
    track: Track,
    before: Option<Score>,
    (score, coverage): Score,
    delta: Option<&Delta>,
) {
    ui.spacing_mut().item_spacing.y = 4.;
    let (name, help) = if track == Track::Replay {
        ("Replay · repeated questions", REPLAY_HELP)
    } else {
        ("Fresh · new questions", FRESH_HELP)
    };
    ui.horizontal(|ui| {
        overline(ui, name);
        explain(ui, help);
    });
    ui.horizontal_wrapped(|ui| {
        if let Some((value, _)) = before {
            ui.label(RichText::new(pct(value)).size(22.).color(MUTED));
            let (r, _) = ui.allocate_exact_size(vec2(22., 20.), Sense::hover());
            ui.painter().arrow(
                r.left_center() + vec2(2., 0.),
                vec2(18., 0.),
                Stroke::new(1.5, MUTED),
            );
        }
        ui.label(RichText::new(pct(score)).size(size::DISPLAY).color(INK));
        if let Some(effect) = delta.and_then(|d| d.effect) {
            let (state, tone) = if effect < -1e-12 {
                (Sign::Lower, Tone::Bad)
            } else if effect > 1e-12 {
                (Sign::Higher, Tone::Good)
            } else {
                (Sign::Same, Tone::Neutral)
            };
            ui.add_space(space::XS);
            mark(ui, state);
            ui.label(mono(points(effect)).color(tone.ink()));
        }
    });
    meter(
        ui,
        ui.available_width().min(240.),
        score,
        before.and_then(|b| b.0),
        ACCENT,
    );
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
    ui.label(
        RichText::new(text)
            .size(13.)
            .color(if coverage.partial() { WARN } else { MUTED }),
    );
}

/// One recorded response with the reasons for its score.
fn answer(
    ui: &mut Ui,
    id: Id,
    o: &Observation,
    g: &Grade,
    diagnostic: Option<modelshot_core::study::Diagnostic>,
    changed: Option<&[bool]>,
) {
    overline(ui, "Model response");
    match o.response.raw.as_deref() {
        Some(raw) => code(ui, id.with("response"), raw, changed),
        None => callout(ui, Tone::Neutral, "No response"),
    }
    overline(ui, "Scoring");
    if let Some(d) = diagnostic {
        ui.label(RichText::new(d.label()).size(13.).color(SECONDARY));
    }
    if let Some(reason) = &g.unscored {
        callout(ui, Tone::Warn, reason);
    }
    let criterion = |ui: &mut Ui, index: usize| {
        let c = &g.criteria[index];
        let full = c.awarded == c.maximum;
        ui.horizontal_top(|ui| {
            mark(ui, if full { Sign::Full } else { Sign::Below });
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 3.;
                ui.label(
                    RichText::new(format!("{}/{}  {}", c.awarded, c.maximum, c.name))
                        .color(if full { INK } else { BAD }),
                );
                hint(ui, &c.explanation);
                if !full {
                    ui.add_space(2.);
                    code(
                        ui,
                        id.with(("criterion", index)),
                        &format!("Expected {:?}\nActual   {:?}", c.expected, c.actual),
                        None,
                    );
                }
            });
        });
    };
    let (lost, kept): (Vec<_>, Vec<_>) =
        (0..g.criteria.len()).partition(|&i| g.criteria[i].awarded != g.criteria[i].maximum);
    for &index in &lost {
        criterion(ui, index);
    }
    // Long rubrics lead with the deductions. Full marks stay one click away.
    if g.criteria.len() > 6 && !kept.is_empty() {
        disclosure(
            ui,
            ("kept", id),
            &format!("{} criteria earned full points", kept.len()),
            |ui| {
                for &index in &kept {
                    criterion(ui, index);
                }
            },
        );
    } else {
        for &index in &kept {
            criterion(ui, index);
        }
    }
    disclosure(ui, ("metadata", id), "Response metadata", |ui| {
        selectable(ui, |ui| {
            for row in display::metadata(&o.response) {
                ui.label(RichText::new(row).size(13.).color(SECONDARY));
            }
        });
    });
    if let Some(exec) = &o.execution {
        if let Some(ex) = exec.smallest_failure() {
            overline(
                ui,
                if ex.diagnostic {
                    "Smallest observed failure · diagnostic"
                } else {
                    "Smallest observed failure · scored"
                },
            );
            code(
                ui,
                id.with("smallest"),
                &format!(
                    "{:?} -> expected {}, got {:?}",
                    ex.input, ex.expected, ex.actual
                ),
                None,
            );
        }
        disclosure(ui, ("execution", id), "Tests and diagnostics", |ui| {
            code(
                ui,
                id.with("execution"),
                &serde_json::to_string_pretty(exec).unwrap_or_default(),
                None,
            );
        });
    }
    if !o.failed_judgments.is_empty() {
        disclosure(
            ui,
            ("judgments", id),
            "Unusable judge responses (grade unchanged)",
            |ui| {
                code(
                    ui,
                    id.with("judgments"),
                    &serde_json::to_string_pretty(&o.failed_judgments).unwrap_or_default(),
                    None,
                );
            },
        );
    }
    if !o.reviews.is_empty() {
        disclosure(ui, ("reviews", id), "Original and review history", |ui| {
            code(
                ui,
                id.with("reviews"),
                &serde_json::to_string_pretty(
                    &serde_json::json!({"original":o.original,"reviews":o.reviews}),
                )
                .unwrap_or_default(),
                None,
            );
        });
    }
}
