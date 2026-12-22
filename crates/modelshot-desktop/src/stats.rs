//! The numbers behind a result: changes with their uncertainty, what differed
//! between two runs, and the recorded facts of a single one.
use super::*;
use crate::charts::Axis;
use eframe::egui::{self, Align2, Rect, Sense, Stroke, Ui, pos2, vec2};
use modelshot_core::{analysis::Delta, bench::Track, study::Subject};
use modelshot_engine::{billing_note, display, storage::utc};

impl App {
    /// The last tab: the analysis of a pair, or the facts of one snapshot.
    pub(super) fn details_tab(&mut self, ui: &mut Ui, current: &Arc<Opened>) {
        ui.spacing_mut().item_spacing.y = 10.;
        if self.page == Page::Compare {
            if let Some(cmp) = &self.comparison {
                analysis(ui, cmp);
            }
            return;
        }
        let (Some(record), Some(summary)) = (current.study(), &current.summary) else {
            return;
        };
        let wide = ui.available_width() >= WITH_NOTES;
        beside(ui, if wide { 2 } else { 1 }, 40., |ui, i| {
            if i == 0 {
                self.record_facts(ui, &current.entry, record, summary);
            }
            if i == 1 || !wide {
                if wide {
                    headed(ui, "Scores by skill", Topic::Skills);
                } else {
                    section(ui, ("Scores by skill", Topic::Skills));
                }
                help::about(ui, Topic::Skills, |ui| {
                    skills(ui, summary, record.run().plan.repeats > 1);
                });
            }
            if i == 0 {
                section(ui, ("Model and configuration", Topic::Configuration));
                help::about(ui, Topic::Configuration, |ui| {
                    configuration(ui, record, summary);
                });
            }
        });
    }

    fn record_facts(&mut self, ui: &mut Ui, row: &Entry, record: &Record, summary: &Summary) {
        headed(ui, "Record", Topic::Record);
        let rows = [
            ("Provider", provider_name(&row.provider).to_owned()),
            ("Captured", utc(row.time_ms)),
            (
                "Responses",
                // A count stays on the line of its name.
                display::statuses(&summary.operations).replace(": ", ":\u{a0}"),
            ),
            ("Design", display::design(&record.run().plan)),
            (
                "Spending",
                if row.simulated {
                    "None. Simulated answers are never billed.".into()
                } else {
                    display::amount(&summary.operations)
                },
            ),
            ("Billing", billing_note(record.run().model.provider).into()),
            ("Kind", kind(&row.kind).to_owned()),
            ("Integrity", "SHA-256 verified".into()),
            ("File", row.path.display().to_string()),
        ];
        help::about(ui, Topic::Record, |ui| facts(ui, &rows));
        ui.add_space(space::XS);
        help::about(ui, Topic::Regrade, |ui| {
            ui.horizontal(|ui| {
                if secondary(ui, "Regrade offline").clicked() {
                    self.action = Some(Action::Regrade);
                }
                help::sign(ui, Topic::Regrade);
            });
            hint(
                ui,
                "Grades the recorded answers again without sending a request. A new snapshot is saved only when a score changes.",
            );
        });
        judges(ui, summary);
    }
}

/// Aligned name and value rows for recorded facts.
pub(super) fn facts(ui: &mut Ui, rows: &[(&str, String)]) {
    let ink = colors(ui).ink;
    selectable(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 6.;
        for (name, value) in rows {
            fact(ui, name, reader::recorded(value, ink));
        }
    });
}

/// What made a snapshot, in words. The record keeps the name of the variant.
pub(super) fn kind(recorded: &str) -> &str {
    match recorded {
        "FailedJudgment" => "Failed judgment",
        other => other,
    }
}

/// The models that graded written answers. Their requests are billed apart
/// from those of the model under test, so they have their own list.
fn judges(ui: &mut Ui, summary: &Summary) {
    if summary.judging.is_empty() {
        return;
    }
    section(ui, ("AI judge", Topic::AiJudge));
    for judge in &summary.judging {
        let op = &judge.operations;
        let verdicts = match judge.failed_verdicts {
            0 => String::new(),
            n => format!(", {n} without a usable verdict"),
        };
        let spending = match op.known_usd {
            Some(known) if op.unreported != 0 || op.linked_billing => {
                format!("Reported USD {known} (partial)")
            }
            Some(known) => format!("Reported USD {known}"),
            None => "Exact judge spending unavailable".into(),
        };
        facts(
            ui,
            &[
                ("Judge", provider_name(judge.provider.name()).to_owned()),
                (
                    "Responses",
                    format!("{}{verdicts}", counted(op.responses, "response")),
                ),
                ("Spending", spending),
                ("Billing", billing_note(judge.provider).into()),
            ],
        );
    }
}

/// Scores of every skill. With one attempt per question there is no range
/// within a task to show.
fn skills(ui: &mut Ui, summary: &Summary, repeated: bool) {
    let c = colors(ui);
    let width = ui.available_width();
    let plain = |text: String, color| {
        ui.painter()
            .layout_no_wrap(text, regular(size::BODY), color)
    };
    let groups: Vec<_> = summary
        .groups
        .iter()
        .filter(|g| g.skill.is_some())
        .map(|g| {
            let coverage = g.coverage();
            let tint = if coverage.partial() {
                c.warn
            } else {
                c.secondary
            };
            let (graded, total) = (coverage.graded, coverage.total);
            let note = format_only(coverage.format_only);
            (g, plain(format!("{graded}/{total}{note}"), tint))
        })
        .collect();
    // Even steps across the table, closer together when a note is long.
    let widest = groups.iter().map(|(_, graded)| graded.size().x);
    let widest = widest.fold(44., f32::max);
    let graded = if repeated {
        (width * 0.78).min(width - 126.)
    } else {
        width
    };
    let score = (width * if repeated { 0.6 } else { 0.76 }).min(graded - widest - 24.);
    let columns = [
        ("Skill", 0., false),
        ("Track", (width * 0.42).min(score - 116.), false),
        ("Score", score, true),
        ("Graded", graded, true),
        ("Range within task", width, true),
    ];
    let columns = &columns[..if repeated { 5 } else { 4 }];
    let line = |ui: &mut Ui, height: f32| {
        let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        rect
    };
    let put = |ui: &Ui, rect: Rect, x: f32, right: bool, galley: Arc<egui::Galley>| {
        let left = rect.left() + x - if right { galley.size().x } else { 0. };
        ui.painter().galley(
            pos2(left, rect.center().y - galley.size().y / 2.),
            galley,
            c.ink,
        );
    };
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 0.;
        let head = line(ui, 26.);
        for &(name, x, right) in columns {
            let galley = ui
                .painter()
                .layout_no_wrap(name.to_owned(), medium(size::SMALL), c.muted);
            put(ui, head, x, right, galley);
        }
        let number = medium(size::BODY);
        for (g, graded) in groups {
            let rect = line(ui, 32.);
            ui.painter()
                .hline(rect.x_range(), rect.top(), Stroke::new(1.0_f32, c.line));
            let name = format!(
                "{} / {}",
                readable(g.category.as_deref().unwrap_or_default()),
                readable(g.skill.as_deref().unwrap_or_default())
            );
            let name = truncated(ui, &name, regular(size::BODY), c.ink, columns[1].1 - 12.);
            let track = ui.painter().layout_no_wrap(
                track_name(g.track).to_owned(),
                regular(size::BODY),
                c.secondary,
            );
            let score = figures(ui, &pct(g.mean), &number, c.ink);
            for (galley, &(_, x, right)) in [name, track, score, graded].into_iter().zip(columns) {
                put(ui, rect, x, right, galley);
            }
            if let Some(&(_, x, right)) = columns.get(4) {
                let range = figures(ui, &pct(g.repeat_variation), &number, c.secondary);
                put(ui, rect, x, right, range);
            }
            if let Some(warning) = g.saturation {
                ui.label(words(warning, Weight::Regular, size::SMALL, c.warn));
                ui.add_space(space::XS);
            }
        }
    });
    hint(
        ui,
        if repeated {
            "Range is the highest minus the lowest graded score per task, averaged over tasks with several grades. Extreme scores may limit sensitivity."
        } else {
            "Extreme scores may limit sensitivity."
        },
    );
}

/// What was asked for, apart from what came back. A provider can ignore a
/// setting, so a requested value is never shown as a confirmed one. What the
/// provider did not give is listed as not reported, never left out.
fn configuration(ui: &mut Ui, record: &Record, summary: &Summary) {
    caption(ui, "What was requested");
    facts(ui, &requested(record));
    ui.add_space(space::S);
    caption(ui, "What came back");
    facts(ui, &returned(record, summary));
}

fn requested(record: &Record) -> Vec<(&'static str, String)> {
    let plan = &record.run().plan;
    let model = &record.run().model;
    let mut rows = vec![
        ("Model", model.requested.clone()),
        ("Subject", subject(model.subject).to_owned()),
    ];
    let (request, unset) = request(model);
    rows.extend(request);
    if !unset.is_empty() {
        rows.push(("Not set", unset.join(", ").to_lowercase()));
    }
    rows.push(("Attempts", format!("{} per question", plan.repeats)));
    rows.push((
        "Seeds",
        format!("Replay {}, Fresh {}", plan.replay_seed, plan.fresh_seed),
    ));
    if let Some(pack) = &plan.settings.pack {
        rows.push(("Benchmark", modelshot_engine::names::benchmark(plan)));
        if let Some(m) = &pack.manifest {
            rows.push(("Author", m.author.clone()));
            rows.push(("License", m.license.clone()));
            rows.push(("Source", m.source.clone()));
            rows.push(("Selection", m.selection.clone()));
            rows.push(("SHA-256", m.sha256.clone()));
        }
    }
    rows
}

fn returned(record: &Record, summary: &Summary) -> Vec<(&'static str, String)> {
    let op = &summary.operations;
    let model = &record.run().model;
    let mut rows = Vec::new();
    let mut missing = Vec::new();
    for id in &op.identities {
        for (name, value) in [
            ("Model", &id.returned),
            ("Version", &id.version),
            ("Host", &id.host),
            ("Fingerprint", &id.fingerprint),
            ("Local digest", &id.local_digest),
        ] {
            match value {
                Some(value) => rows.push((name, value.clone())),
                None if !missing.contains(&name) => missing.push(name),
                None => {}
            }
        }
    }
    match (op.median_ms, op.p95_ms) {
        (None, None) => missing.push("Latency"),
        (median, p95) => rows.push((
            "Latency",
            format!(
                "median {} ms, p95 {} ms",
                display::number(median),
                display::number(p95)
            ),
        )),
    }
    if model.provider.remote() || model.provider.local() {
        rows.push(("Retries used", op.retries.to_string()));
    }
    for (name, tokens) in [
        ("Input tokens", &op.input),
        ("Output tokens", &op.output),
        ("Reasoning tokens", &op.reasoning),
    ] {
        if tokens.known > 0 {
            rows.push((
                name,
                format!(
                    "{} from {}/{} responses",
                    grouped(tokens.total),
                    tokens.known,
                    op.responses
                ),
            ));
        } else {
            missing.push(name);
        }
    }
    if !missing.is_empty() {
        rows.push(("Not reported", missing.join(", ").to_lowercase()));
    }
    rows
}

/// The settings that travel with every request, and the names of those that
/// were left out, which the provider decides.
pub(super) fn request(model: &Model) -> (Vec<(&'static str, String)>, Vec<&'static str>) {
    let mut rows = Vec::new();
    let mut unset = Vec::new();
    if let Some(endpoint) = &model.endpoint {
        rows.push(("Endpoint", endpoint.clone()));
    }
    if model.provider.remote() || model.provider.local() {
        let limit = match model.max_requests {
            Some(n) => format!("at most {}", counted(n as usize, "request")),
            None => "no request limit".into(),
        };
        rows.push((
            "Limits",
            format!(
                "{} s timeout, {}, {limit}",
                model.timeout_seconds,
                match model.retries {
                    1 => "1 retry".to_owned(),
                    n => format!("{n} retries"),
                }
            ),
        ));
        if let Some(usd) = model.stop_at_usd {
            rows.push((
                "Budget",
                format!("Stop after USD {usd} reported (post-call)"),
            ));
        }
    }
    if model.subject != Subject::Simulation {
        for (name, value) in [
            ("Temperature", model.temperature.map(|v| v.to_string())),
            ("Top-p", model.top_p.map(|v| v.to_string())),
            (
                "Output limit",
                model
                    .max_output_tokens
                    .map(|n| format!("{} tokens", grouped(n))),
            ),
            ("Reasoning effort", model.reasoning_effort.clone()),
            (
                "Tools",
                model
                    .tools_enabled
                    .map(|on| if on { "Enabled" } else { "Disabled" }.to_owned()),
            ),
        ] {
            match value {
                Some(value) => rows.push((name, value)),
                None => unset.push(name),
            }
        }
        if let Some(prompt) = &model.system_prompt {
            rows.push(("System prompt", prompt.clone()));
        }
    }
    (rows, unset)
}

fn subject(subject: Subject) -> &'static str {
    match subject {
        Subject::Simulation => "Simulation",
        Subject::Api => "API",
        Subject::Local => "Local model",
        Subject::Consumer => "Consumer application",
        Subject::Agent => "Agent",
        Subject::Unknown => "Unknown",
    }
}

fn analysis(ui: &mut Ui, cmp: &Comparison) {
    let room = ui.available_width();
    if room >= WITH_NOTES {
        const GAP: f32 = 40.;
        let notes = (room * 0.28).clamp(360., 480.);
        arranged(ui, &[room - notes - GAP, notes], GAP, |ui, i| match i {
            0 => {
                headed(ui, "Changes by task group", Topic::TaskGroups);
                help::about(ui, Topic::TaskGroups, |ui| effects(ui, cmp));
            }
            _ => {
                headed(ui, "How to read this", Topic::Limits);
                limits(ui, cmp);
            }
        });
    } else {
        headed(ui, "Changes by task group", Topic::TaskGroups);
        help::about(ui, Topic::TaskGroups, |ui| effects(ui, cmp));
        ui.add_space(space::M);
        headed(ui, "How to read this", Topic::Limits);
        limits(ui, cmp);
    }
}

/// What bounds the table: pairing, intervals, warnings and settings.
fn limits(ui: &mut Ui, cmp: &Comparison) {
    let c = colors(ui);
    hint(
        ui,
        "Small numbers are graded and planned answers. A bar spans the exploratory 95% interval, and a hollow point has none. McNemar's exact test covers full-credit changes in single-attempt Replay, with Holm's adjustment across categories.",
    );
    if cmp
        .groups
        .iter()
        .any(|d| d.usable < d.tasks || d.before_coverage.partial() || d.after_coverage.partial())
    {
        hint(
            ui,
            "Before and after use only what both runs have graded, so they can differ from the score of each snapshot.",
        );
    }
    for d in cmp.groups.iter().filter(|d| d.category.is_none()) {
        if let Some(paired) = d.matched_attempts {
            hint(
                ui,
                format!(
                    "{paired}/{} Replay attempts paired.",
                    d.before_coverage.total
                ),
            );
        }
        if let Some(reason) = d.interval_reason {
            hint(
                ui,
                format!("{} interval unavailable: {reason}.", track_name(d.track)),
            );
        }
    }
    if !cmp.warnings.is_empty() {
        section(ui, ("Limits of this comparison", Topic::Limits));
        for warning in &cmp.warnings {
            overview::bullet(ui, warning);
        }
    }
    if !cmp.configuration_changes.is_empty() {
        let name = format!("Settings that differ ({})", cmp.configuration_changes.len());
        section(ui, (name.as_str(), Topic::Limits));
        let simulated = cmp.warnings.iter().any(|w| w.starts_with("SIMULATED"));
        selectable(ui, |ui| {
            for change in &cmp.configuration_changes {
                let text = plainly(change, simulated);
                ui.label(reader::recorded(text, c.ink));
            }
        });
    }
    if !cmp.fresh_mix.is_empty() {
        section(ui, ("Fresh operations by design level", Topic::Operations));
        hint(ui, "Baseline to latest.");
        for (name, (before, after)) in &cmp.fresh_mix {
            ui.label(reader::recorded(
                format!("{name}  ·  {before} to {after}"),
                c.ink,
            ));
        }
    }
}

/// A recorded setting with the names that the forms use for it.
fn plainly(change: &str, simulated: bool) -> String {
    let Some(names) = change.strip_prefix("requested ") else {
        return change.to_owned();
    };
    let mut text = format!("model {names}");
    let scripted: &[&str] = if simulated {
        &["perfect", "regressed", "flaky"]
    } else {
        &[]
    };
    for name in scripted {
        let label = editor::chosen_name(Provider::Mock, name);
        text = text.replace(&format!("{name:?}"), &format!("{label:?}"));
    }
    text
}

/// Before, after and change of every group, with the change drawn on one
/// shared scale. The exact test covers full-credit changes in Replay only.
fn effects(ui: &mut Ui, cmp: &Comparison) {
    const ROW: f32 = 46.;
    let c = colors(ui);
    let width = ui.available_width();
    let axis = Axis::covering(cmp.groups.iter().flat_map(|d| {
        [
            d.effect,
            d.interval.as_ref().map(|i| i.low),
            d.interval.as_ref().map(|i| i.high),
        ]
        .into_iter()
        .flatten()
    }));
    // Right edges of the number columns, then the chart, then the test.
    let name_room = (width * 0.2).clamp(120., 200.);
    let before = name_room + 66.;
    let after = before + 76.;
    let change = after + 88.;
    // A large zoom leaves no room for the chart. The numbers say the same.
    let drawn = width - 116. - change >= 130.;
    let test = if drawn { width - 116. } else { change + 24. };
    let chart = change + 22.0..=test - 20.;
    let header = |ui: &Ui, rect: Rect, x: f32, align: Align2, text: &str| {
        ui.painter().text(
            pos2(rect.left() + x, rect.center().y),
            align,
            text,
            medium(size::SMALL),
            c.muted,
        );
    };
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 0.;
        let (head, _) = ui.allocate_exact_size(vec2(width, 30.), Sense::hover());
        header(ui, head, before, Align2::RIGHT_CENTER, "Before");
        header(ui, head, after, Align2::RIGHT_CENTER, "After");
        header(ui, head, change, Align2::RIGHT_CENTER, "Change");
        header(ui, head, test, Align2::LEFT_CENTER, "Exact test");
        let lane = |rect: Rect| {
            Rect::from_x_y_ranges(
                rect.left() + chart.start()..=rect.left() + chart.end(),
                rect.y_range(),
            )
        };
        axis.header(ui.painter(), lane(head), c);
        for d in &cmp.groups {
            let (rect, response) = ui.allocate_exact_size(vec2(width, ROW), Sense::hover());
            if !ui.is_rect_visible(rect) {
                continue;
            }
            let whole = d.category.is_none();
            let painter = ui.painter();
            painter.hline(
                rect.x_range(),
                rect.top(),
                Stroke::new(1.0_f32, if whole { c.line_strong } else { c.line }),
            );
            let name = match &d.category {
                Some(category) => readable(category),
                None if d.track == Track::Replay => "Replay, all".into(),
                None => "Fresh, all".into(),
            };
            let (font, inset) = if whole {
                (semibold(size::BODY), 0.)
            } else {
                (regular(size::BODY), 12.)
            };
            let galley = truncated(ui, &name, font, c.ink, name_room - inset - 8.);
            painter.galley(
                pos2(rect.left() + inset, rect.center().y - galley.size().y / 2.),
                galley,
                c.ink,
            );
            let stacked = |x: f32, value: String, below: String, ink, tint| {
                let value = figures(ui, &value, &medium(size::BODY), ink);
                let below = figures(ui, &below, &regular(size::TINY), tint);
                let right = rect.left() + x;
                painter.galley(
                    pos2(right - value.size().x, rect.center().y - 17.),
                    value,
                    ink,
                );
                painter.galley(
                    pos2(right - below.size().x, rect.center().y + 2.),
                    below,
                    tint,
                );
            };
            for (x, value, coverage) in [
                (before, d.before, d.before_coverage),
                (after, d.after, d.after_coverage),
            ] {
                let tint = if coverage.partial() { c.warn } else { c.muted };
                stacked(
                    x,
                    pct(value),
                    format!("{}/{}", coverage.graded, coverage.total),
                    c.ink,
                    tint,
                );
            }
            let effect = figures(
                ui,
                &d.effect.map_or("—".into(), points),
                &semibold(size::BODY),
                c.ink,
            );
            painter.galley(
                pos2(
                    rect.left() + change - effect.size().x,
                    rect.center().y - effect.size().y / 2.,
                ),
                effect,
                c.ink,
            );
            axis.effect(painter, lane(rect), d.effect, d.interval, c);
            let tested = |y: f32, text: &str, ink| {
                painter.text(
                    pos2(rect.left() + test, rect.center().y + y),
                    Align2::LEFT_CENTER,
                    text,
                    regular(size::SMALL),
                    ink,
                );
            };
            match (d.exact_p, d.adjusted_p) {
                (Some(p), Some(adjusted)) => {
                    tested(-8., &overview::p_value(p), c.ink);
                    tested(9., &format!("Holm {adjusted:.4}"), c.muted);
                }
                (Some(p), None) => tested(0., &overview::p_value(p), c.ink),
                _ => tested(0., "—", c.muted),
            }
            response.on_hover_ui_at_pointer(|ui| explain_row(ui, &name, d));
        }
    });
}

fn explain_row(ui: &mut Ui, name: &str, d: &Delta) {
    let c = colors(ui);
    ui.spacing_mut().item_spacing.y = space::XS;
    ui.label(words(name, Weight::Semibold, size::BODY, c.ink));
    small(
        ui,
        format!(
            "Before {} · {}",
            pct(d.before),
            graded_of(d.before_coverage)
        ),
    );
    small(
        ui,
        format!("After {} · {}", pct(d.after), graded_of(d.after_coverage)),
    );
    small(
        ui,
        match (d.interval, d.interval_reason) {
            (Some(i), _) => format!(
                "95% interval {} to {}, from a task bootstrap",
                points(i.low),
                points(i.high)
            ),
            (None, Some(reason)) => format!("No 95% interval: {reason}"),
            (None, None) => "No 95% interval".into(),
        },
    );
}
