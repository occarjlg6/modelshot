//! The numbers behind a result: changes with their uncertainty, what differed
//! between two runs, and the recorded facts of a single one.
use super::*;
use crate::charts::Axis;
use eframe::egui::{self, Align2, Rect, Sense, Stroke, Ui, pos2, vec2};
use modelshot_core::{
    analysis::{Delta, Operations},
    bench::{Plan, Track},
    study::Subject,
};
use modelshot_engine::{billing_note, names};
use modelshot_lang::{Language, current};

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
                    headed(ui, t!("Scores by skill"), Topic::Skills);
                } else {
                    section(ui, (t!("Scores by skill"), Topic::Skills));
                }
                help::about(ui, Topic::Skills, |ui| {
                    skills(ui, summary, record.run().plan.repeats > 1);
                });
            }
            if i == 0 {
                section(ui, (t!("Model and configuration"), Topic::Configuration));
                help::about(ui, Topic::Configuration, |ui| {
                    configuration(ui, record, summary);
                });
            }
        });
    }

    fn record_facts(&mut self, ui: &mut Ui, row: &Entry, record: &Record, summary: &Summary) {
        headed(ui, t!("Record"), Topic::Record);
        let rows = [
            (t!("Provider"), provider_name(&row.provider).to_owned()),
            (t!("Captured" as snapshot), exactly(row.time_ms)),
            (t!("Responses"), statuses(&summary.operations)),
            (t!("Design"), design(&record.run().plan)),
            (
                t!("Spending"),
                if row.simulated {
                    t!("None. Simulated answers are never billed.").into()
                } else {
                    overview::spending(&summary.operations, record.run().model.provider)
                },
            ),
            (
                t!("Billing"),
                say(billing_note(record.run().model.provider)).into_owned(),
            ),
            (t!("Kind"), kind(&row.kind).to_owned()),
            (t!("Integrity"), t!("SHA-256 verified").into()),
            (t!("File"), self.file_of(row).display().to_string()),
        ];
        help::about(ui, Topic::Record, |ui| facts(ui, &rows));
        ui.add_space(space::XS);
        help::about(ui, Topic::Regrade, |ui| {
            ui.horizontal(|ui| {
                if secondary(ui, t!("Regrade offline")).clicked() {
                    self.action = Some(Action::Regrade);
                }
                help::sign(ui, Topic::Regrade);
            });
            hint(
                ui,
                t!(
                    "Grades the recorded answers again without sending a request. A new check is saved only when a score changes."
                ),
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
        // The word on the screen is for the snapshot that somebody pinned.
        same!("Baseline") => t!("First check"),
        same!("Recheck") => t!("Repeated check" as kind),
        same!("Regrade") => t!("Regrade" as kind),
        same!("Review") => t!("Review" as kind),
        same!("FailedJudgment") => t!("Failed judgment"),
        same!("Recovery") => t!("Recovery" as kind),
        same!("Demo") => t!("Demo" as kind),
        other => other,
    }
}

/// How many answers have each status.
fn statuses(op: &Operations) -> String {
    let counts = op.status.iter().map(|(status, count)| {
        // A count stays on the line of its name, and speaks of several answers.
        let status = match status.label() {
            same!("Complete") => t!("Complete" as answers).into(),
            same!("Truncated") => t!("Truncated" as answers).into(),
            same!("Cancelled") => t!("Cancelled" as answers).into(),
            same!("Missing") => t!("Missing" as answers).into(),
            same!("Refused") => t!("Refused" as answers).into(),
            same!("Provider error") => t!("Provider error" as answers).into(),
            same!("Timeout") => t!("Timeout" as answers).into(),
            same!("Rate limited") => t!("Rate limited" as answers).into(),
            same!("Transport error") => t!("Transport error" as answers).into(),
            same!("Skipped by request or spending limit") => {
                t!("Skipped by request or spending limit" as answers).into()
            }
            same!("Interrupted") => t!("Interrupted" as answers).into(),
            same!("Invalid response") => t!("Invalid response" as answers).into(),
            same!("Unknown finish reason (completion unconfirmed)") => {
                t!("Unknown finish reason (completion unconfirmed)" as answers).into()
            }
            same!("Not sent after earlier failures") => {
                t!("Not sent after earlier failures" as answers).into()
            }
            same!("Credential echo blocked (response discarded)") => {
                t!("Credential echo blocked (response discarded)" as answers).into()
            }
            other => say(other),
        };
        t!("{status}:\u{a0}{count}", status, count)
    });
    counts.collect::<Vec<_>>().join(" · ")
}

/// The name of a benchmark. One that a person wrote has no translation.
pub(super) fn benchmark(plan: &Plan) -> String {
    let name = names::benchmark(plan);
    match plan.settings.pack {
        Some(_) => name,
        None => say(&name).into_owned(),
    }
}

/// What was asked, as `modelshot_engine::display::design` says it in English.
pub(super) fn design(plan: &Plan) -> String {
    let counts = |track| {
        let mut levels = [0_usize; 3];
        let mut tasks = 0_usize;
        for task in plan.tasks.iter().filter(|task| task.track == track) {
            if let Some(level) = levels.get_mut(usize::from(task.difficulty.saturating_sub(1))) {
                *level += 1;
            }
            tasks += 1;
        }
        (tasks, levels.map(|n| n.to_string()).join("/"))
    };
    let (replay, levels) = counts(Track::Replay);
    let mut facts = vec![
        plural!(plan.tasks.len(), "1 task", "{n} tasks"),
        t!("design levels 1/2/3").into(),
        plural!(
            replay,
            "1 Replay ({levels})",
            "{n} Replay ({levels})",
            levels
        ),
    ];
    let (fresh, levels) = counts(Track::Fresh);
    if fresh == 0 {
        facts.push(t!("Fresh N/A").into());
        facts.push(t!("fixed collection").into());
    } else {
        facts.push(plural!(
            fresh,
            "1 Fresh ({levels})",
            "{n} Fresh ({levels})",
            levels
        ));
    }
    facts.push(plural!(
        plan.requests(),
        "1 planned attempt",
        "{n} planned attempts"
    ));
    facts.join(" · ")
}

/// The models that graded written answers. Their requests are billed apart
/// from those of the model under test, so they have their own list.
fn judges(ui: &mut Ui, summary: &Summary) {
    if summary.judging.is_empty() {
        return;
    }
    section(ui, (t!("AI judge"), Topic::AiJudge));
    for judge in &summary.judging {
        let op = &judge.operations;
        let responses = match judge.failed_verdicts {
            0 => plural!(op.responses, "1 response", "{n} responses"),
            failed => plural!(
                op.responses,
                "1 response, {failed} without a usable verdict",
                "{n} responses, {failed} without a usable verdict",
                failed
            ),
        };
        let amount = op.known_usd.map(|usd| figure(&usd.to_string()));
        let spending = match amount {
            Some(amount) if op.unreported != 0 || op.linked_billing => {
                t!("Reported USD {amount} (partial)", amount)
            }
            Some(amount) => t!("Reported USD {amount}", amount),
            None => t!("Exact judge spending unavailable").into(),
        };
        facts(
            ui,
            &[
                (
                    t!("Judge" as model),
                    provider_name(judge.provider.name()).to_owned(),
                ),
                (t!("Responses"), responses),
                (t!("Spending"), spending),
                (
                    t!("Billing"),
                    say(billing_note(judge.provider)).into_owned(),
                ),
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
            let note = missed(coverage);
            let track = match g.track {
                Track::Replay => t!("Replay" as short),
                Track::Fresh => t!("Fresh" as short),
            };
            (
                g,
                plain(track.into(), c.secondary),
                plain(format!("{graded}/{total}{note}"), tint),
            )
        })
        .collect();
    let heads = [
        t!("Skill"),
        t!("Track"),
        t!("Score"),
        t!("Graded" as answers),
        t!("Range within task"),
    ]
    .map(|name| {
        ui.painter()
            .layout_no_wrap(name.to_owned(), medium(size::SMALL), c.muted)
    });
    let head = |i: usize| heads[i].size().x;
    // Even steps across the table, closer together when a note or a word is
    // long.
    let widest = groups.iter().map(|(.., graded)| graded.size().x);
    let widest = widest.fold(head(3).max(44.), f32::max);
    let tracks = groups.iter().map(|(_, track, _)| track.size().x);
    let tracks = tracks.fold(head(1), f32::max);
    let graded = if repeated {
        (width * 0.78).min(width - (head(4) + 24.).max(126.))
    } else {
        width
    };
    let score = (width * if repeated { 0.6 } else { 0.76 }).min(graded - widest - 24.);
    let full = plain(pct(Some(1.)), c.ink).size().x.max(head(2));
    let columns = [
        (0., false),
        (
            (width * 0.42).min(score - (tracks + full + 16.).max(116.)),
            false,
        ),
        (score, true),
        (graded, true),
        (width, true),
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
        for (name, &(x, right)) in heads.into_iter().zip(columns) {
            put(ui, head, x, right, name);
        }
        let number = medium(size::BODY);
        for (g, track, graded) in groups {
            let rect = line(ui, 32.);
            ui.painter()
                .hline(rect.x_range(), rect.top(), Stroke::new(1.0_f32, c.line));
            let name = format!(
                "{} / {}",
                readable(g.category.as_deref().unwrap_or_default()),
                readable(g.skill.as_deref().unwrap_or_default())
            );
            let name = truncated(ui, &name, regular(size::BODY), c.ink, columns[1].0 - 12.);
            let score = figures(ui, &pct(g.mean), &number, c.ink);
            for (galley, &(x, right)) in [name, track, score, graded].into_iter().zip(columns) {
                put(ui, rect, x, right, galley);
            }
            if let Some(&(x, right)) = columns.get(4) {
                let range = figures(ui, &pct(g.repeat_variation), &number, c.secondary);
                put(ui, rect, x, right, range);
            }
            if let Some(warning) = g.saturation {
                ui.label(words(say(warning), Weight::Regular, size::SMALL, c.warn));
                ui.add_space(space::XS);
            }
        }
    });
    hint(
        ui,
        if repeated {
            t!(
                "Range is the highest minus the lowest graded score per task, averaged over tasks with several grades. Extreme scores may limit sensitivity."
            )
        } else {
            t!("Extreme scores may limit sensitivity.")
        },
    );
}

/// What was asked for, apart from what came back. A provider can ignore a
/// setting, so a requested value is never shown as a confirmed one. What the
/// provider did not give is listed as not reported, never left out.
fn configuration(ui: &mut Ui, record: &Record, summary: &Summary) {
    caption(ui, t!("Requested"));
    facts(ui, &requested(record));
    ui.add_space(space::S);
    caption(ui, t!("Returned"));
    facts(ui, &returned(record, summary));
}

fn requested(record: &Record) -> Vec<(&'static str, String)> {
    let plan = &record.run().plan;
    let model = &record.run().model;
    let mut rows = vec![
        (t!("Model"), model.requested.clone()),
        (t!("Subject"), subject(model.subject).to_owned()),
    ];
    let (request, unset) = request(model);
    rows.extend(request);
    if !unset.is_empty() {
        rows.push((t!("Not set" as setting), unset.join(", ")));
    }
    rows.push((
        t!("Attempts"),
        t!("{attempts} per question", attempts = plan.repeats),
    ));
    rows.push((
        t!("Seeds"),
        t!(
            "Replay {replay_seed}, Fresh {fresh_seed}",
            replay_seed = plan.replay_seed,
            fresh_seed = plan.fresh_seed
        ),
    ));
    if let Some(pack) = &plan.settings.pack {
        rows.push((t!("Question set"), benchmark(plan)));
        if let Some(m) = &pack.manifest {
            rows.push((t!("Author"), credit(&m.author).into_owned()));
            rows.push((t!("License"), credit(&m.license).into_owned()));
            rows.push((t!("Source"), credit(&m.source).into_owned()));
            rows.push((t!("Selection"), credit(&m.selection).into_owned()));
            rows.push((same!("SHA-256"), m.sha256.clone()));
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
        // Each name as a label, and as it stands inside a list.
        for (name, listed, value) in [
            (t!("Model"), t!("model"), &id.returned),
            (t!("Version"), t!("version"), &id.version),
            (t!("Host"), t!("host"), &id.host),
            (t!("Fingerprint"), t!("fingerprint"), &id.fingerprint),
            (t!("Local digest"), t!("local digest"), &id.local_digest),
        ] {
            match value {
                Some(value) => rows.push((name, value.clone())),
                None if !missing.contains(&listed) => missing.push(listed),
                None => {}
            }
        }
        // Only Ollama says it, so nothing is missing from the others.
        if let Some(level) = &id.quantization {
            rows.push((t!("Quantization"), level.clone()));
        }
    }
    match (op.median_ms, op.p95_ms) {
        (Some(median), Some(p95)) => rows.push((
            t!("Latency"),
            t!(
                "median {median} ms, p95 {p95} ms",
                median = whole(median),
                p95 = whole(p95)
            ),
        )),
        _ => missing.push(t!("latency")),
    }
    if model.provider.remote() || model.provider.local() {
        rows.push((t!("Retries used"), op.retries.to_string()));
    }
    for (name, listed, tokens) in [
        (t!("Input tokens"), t!("input tokens"), &op.input),
        (t!("Output tokens"), t!("output tokens"), &op.output),
        (
            t!("Reasoning tokens"),
            t!("reasoning tokens"),
            &op.reasoning,
        ),
    ] {
        if tokens.known > 0 {
            rows.push((
                name,
                t!(
                    "{tokens} from {known}/{responses} responses",
                    tokens = whole(tokens.total),
                    known = tokens.known,
                    responses = op.responses
                ),
            ));
        } else {
            missing.push(listed);
        }
    }
    if !missing.is_empty() {
        rows.push((t!("Not reported" as value), missing.join(", ")));
    }
    rows
}

/// The settings that travel with every request, and the names of those that
/// were left out, which the provider decides. Those are spelled for a list.
pub(super) fn request(model: &Model) -> (Vec<(&'static str, String)>, Vec<&'static str>) {
    let mut rows = Vec::new();
    let mut unset = Vec::new();
    if let Some(endpoint) = &model.endpoint {
        rows.push((t!("Endpoint"), endpoint.clone()));
    }
    if model.provider.remote() || model.provider.local() {
        let limits = [
            t!("{seconds} s timeout", seconds = model.timeout_seconds),
            plural!(model.retries, "1 retry", "{n} retries"),
            match model.max_requests {
                Some(n) => plural!(n, "at most 1 request", "at most {n} requests"),
                None => t!("no request limit").into(),
            },
        ];
        rows.push((t!("Limits"), limits.join(", ")));
        if let Some(usd) = model.stop_at_usd {
            rows.push((
                t!("Budget"),
                t!(
                    "Stop after USD {amount} reported (post-call)",
                    amount = figure(&usd.to_string())
                ),
            ));
        }
    }
    if model.subject != Subject::Simulation {
        for (name, listed, value) in [
            (
                t!("Temperature"),
                t!("temperature"),
                model.temperature.map(|v| figure(&v.to_string())),
            ),
            (
                t!("Top p"),
                t!("top p"),
                model.top_p.map(|v| figure(&v.to_string())),
            ),
            (
                t!("Output limit"),
                t!("output limit"),
                model
                    .max_output_tokens
                    .map(|n| t!("{tokens} tokens", tokens = whole(n))),
            ),
            (
                t!("Reasoning effort"),
                t!("reasoning effort"),
                model.reasoning_effort.clone(),
            ),
            (
                t!("Tools" as setting),
                t!("tools" as setting),
                model.tools_enabled.map(|on| {
                    if on {
                        t!("Enabled" as tools).into()
                    } else {
                        t!("Disabled" as tools).into()
                    }
                }),
            ),
        ] {
            match value {
                Some(value) => rows.push((name, value)),
                None => unset.push(listed),
            }
        }
        if let Some(prompt) = &model.system_prompt {
            rows.push((t!("System prompt"), prompt.clone()));
        }
    }
    (rows, unset)
}

fn subject(subject: Subject) -> &'static str {
    match subject {
        Subject::Simulation => t!("Simulation"),
        Subject::Api => same!("API"),
        Subject::Local => t!("Local model"),
        Subject::Consumer => t!("Consumer application"),
        Subject::Agent => t!("Agent"),
        Subject::Unknown => t!("Unknown" as subject),
    }
}

fn analysis(ui: &mut Ui, cmp: &Comparison) {
    let room = ui.available_width();
    if room >= WITH_NOTES {
        const GAP: f32 = 40.;
        let notes = (room * 0.28).clamp(360., 480.);
        arranged(ui, &[room - notes - GAP, notes], GAP, |ui, i| match i {
            0 => {
                headed(ui, t!("Changes by task group"), Topic::TaskGroups);
                help::about(ui, Topic::TaskGroups, |ui| effects(ui, cmp));
            }
            _ => {
                headed(ui, t!("Interpretation"), Topic::Limits);
                limits(ui, cmp);
            }
        });
    } else {
        headed(ui, t!("Changes by task group"), Topic::TaskGroups);
        help::about(ui, Topic::TaskGroups, |ui| effects(ui, cmp));
        ui.add_space(space::M);
        headed(ui, t!("Interpretation"), Topic::Limits);
        limits(ui, cmp);
    }
}

/// What bounds the table: pairing, intervals, warnings and settings.
fn limits(ui: &mut Ui, cmp: &Comparison) {
    let c = colors(ui);
    hint(
        ui,
        t!(
            "A bar is the exploratory 95% interval, and a hollow point has none. The test is McNemar's exact test, with Holm's adjustment for categories."
        ),
    );
    if cmp.groups.iter().any(|d| !d.complete()) {
        hint(
            ui,
            t!(
                "Before and after use only what both checks have graded, so they can differ from the score of each one."
            ),
        );
    }
    for d in cmp.groups.iter().filter(|d| d.category.is_none()) {
        if let Some(paired) = d.matched_attempts {
            hint(
                ui,
                t!(
                    "{paired}/{total} Replay attempts paired.",
                    paired,
                    total = d.before_coverage.total
                ),
            );
        }
        if let Some(reason) = d.interval_reason {
            let reason = say(reason);
            hint(
                ui,
                match d.track {
                    Track::Replay => t!("Replay interval unavailable: {reason}.", reason),
                    Track::Fresh => t!("Fresh interval unavailable: {reason}.", reason),
                },
            );
        }
    }
    let clues = overview::clues(cmp);
    if !cmp.warnings.is_empty() || !clues.is_empty() {
        section(ui, (t!("Limits of this comparison"), Topic::Limits));
        for clue in &clues {
            overview::bullet(ui, clue);
        }
        for warning in &cmp.warnings {
            overview::bullet(ui, &say(warning));
        }
    }
    if !cmp.configuration_changes.is_empty() {
        let name = t!(
            "Settings that differ ({count})",
            count = cmp.configuration_changes.len()
        );
        section(ui, (name.as_str(), Topic::Limits));
        let simulated = cmp
            .warnings
            .iter()
            .any(|w| w.starts_with(same!("SIMULATED")));
        selectable(ui, |ui| {
            for change in &cmp.configuration_changes {
                let text = changed(change, simulated).unwrap_or_else(|| say(change).into());
                ui.label(reader::recorded(text, c.ink));
            }
        });
    }
    if !cmp.fresh_mix.is_empty() {
        section(
            ui,
            (t!("Fresh operations by design level"), Topic::Operations),
        );
        hint(ui, t!("From before to now."));
        for (name, (before, after)) in &cmp.fresh_mix {
            let counts = t!("{before} to {after}", before, after);
            let name = operation(name).unwrap_or_else(|| name.clone());
            ui.label(reader::recorded(format!("{name}  ·  {counts}"), c.ink));
        }
    }
}

/// A setting that differs, such as `temperature from unset to 0.7`, with the
/// names that the forms use. The other notes of the engine are sentences.
fn changed(change: &str, simulated: bool) -> Option<String> {
    let (name, values) = change.split_once(" from ")?;
    let setting = match name {
        "provider" => t!("provider"),
        "requested" => t!("model"),
        "subject" => t!("subject"),
        "endpoint" => t!("endpoint"),
        "temperature" => t!("temperature"),
        "top p" => t!("top p"),
        same!("max output tokens") => t!("max output tokens"),
        same!("tools enabled") => t!("tools enabled"),
        same!("reasoning effort") => t!("reasoning effort"),
        same!("timeout seconds") => t!("timeout seconds"),
        "retries" => t!("retries"),
        same!("max requests") => t!("max requests"),
        _ => return None,
    };
    // A model can have the word in its name, but only between quotes.
    let whole = |value: &str| {
        !value.starts_with('"')
            || value.len() > 1 && value.ends_with('"') && !value.ends_with("\\\"")
    };
    let (before, after) = values
        .match_indices(" to ")
        .map(|(at, word)| (&values[..at], &values[at + word.len()..]))
        .find(|(before, after)| whole(before) && whole(after))?;
    let shown = |value: &str| match value {
        _ if name == "provider" => serde_json::from_str(value).map_or_else(
            |_| value.to_owned(),
            |provider| editor::provider_label(provider).to_owned(),
        ),
        _ if name == "subject" => serde_json::from_str(value)
            .map_or_else(|_| value.to_owned(), |kind| subject(kind).to_owned()),
        "unset" => t!("unset" as value).to_owned(),
        "true" => t!("true" as value).to_owned(),
        "false" => t!("false" as value).to_owned(),
        _ if simulated && name == "requested" => {
            let label = editor::chosen_name(Provider::Mock, value.trim_matches('"'));
            format!("\"{label}\"")
        }
        _ if value.starts_with('"') => value.to_owned(),
        _ => figure(value),
    };
    let (before, after) = (shown(before), shown(after));
    Some(t!(
        "{setting} from {before} to {after}",
        setting,
        before,
        after
    ))
}

/// What a new question asks for, such as `integer-reasoning L2 / equation`.
fn operation(name: &str) -> Option<String> {
    let (skill, operation) = name.split_once(" / ")?;
    let (skill, level) = skill.rsplit_once(" L")?;
    let operation = match operation {
        "equation" => t!("equation" as operation),
        "median" => t!("median" as operation),
        same!("pair count") => t!("pair count" as operation),
        "expiry" => t!("expiry" as operation),
        "replenishment" => t!("replenishment" as operation),
        "standard" => t!("standard" as operation),
        "wrapping" => t!("wrapping" as operation),
        "saturating" => t!("saturating" as operation),
        same!("take first") => t!("take first" as operation),
        same!("filter first") => t!("filter first" as operation),
        same!("even ascending") => t!("even ascending" as operation),
        same!("even descending") => t!("even descending" as operation),
        same!("odd ascending") => t!("odd ascending" as operation),
        same!("odd descending") => t!("odd descending" as operation),
        _ => return None,
    };
    let skill = match current() {
        // The recorded key, which is English.
        Language::English => skill.to_owned(),
        _ => readable(skill),
    };
    Some(t!(
        "{skill} L{level} / {operation}",
        skill,
        level,
        operation
    ))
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
    // A column is as wide as its name and its longest number need.
    let room = |least: f32, name: &str, number: String| {
        let name = ui
            .painter()
            .layout_no_wrap(name.to_owned(), medium(size::SMALL), c.muted);
        let number = figures(ui, &number, &semibold(size::BODY), c.ink);
        least.max(name.size().x.max(number.size().x) + 16.)
    };
    // Right edges of the number columns, then the chart, then the test.
    let name_room = (width * 0.2).clamp(120., 200.);
    let before = name_room + room(66., t!("Before"), pct(Some(1.)));
    let after = before + room(76., t!("Now" as check), pct(Some(1.)));
    let change = after + room(88., t!("Change" as score), points(-1.));
    let last = room(116., t!("Exact test"), String::new());
    // A large zoom leaves no room for the chart. The numbers say the same.
    let drawn = width - last - change >= 130.;
    let test = if drawn { width - last } else { change + 24. };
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
        header(ui, head, before, Align2::RIGHT_CENTER, t!("Before"));
        header(ui, head, after, Align2::RIGHT_CENTER, t!("Now" as check));
        header(
            ui,
            head,
            change,
            Align2::RIGHT_CENTER,
            t!("Change" as score),
        );
        header(ui, head, test, Align2::LEFT_CENTER, t!("Exact test"));
        let lane = |rect: Rect| {
            Rect::from_x_y_ranges(
                rect.left() + chart.start()..=rect.left() + chart.end(),
                rect.y_range(),
            )
        };
        if drawn {
            axis.header(ui.painter(), lane(head), c);
        }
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
                None if d.track == Track::Replay => t!("Replay, all").into(),
                None => t!("Fresh, all").into(),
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
            if drawn {
                axis.effect(painter, lane(rect), d.effect, d.interval, c);
            }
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
                    tested(
                        9.,
                        &format!("{} {}", same!("Holm"), decimal(adjusted, 4)),
                        c.muted,
                    );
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
            "{} · {}",
            t!("Before {score}", score = pct(d.before)),
            graded_of(d.before_coverage)
        ),
    );
    small(
        ui,
        format!(
            "{} · {}",
            t!("After {score}", score = pct(d.after)),
            graded_of(d.after_coverage)
        ),
    );
    small(
        ui,
        match (d.interval, d.interval_reason) {
            (Some(i), _) => t!(
                "95% interval {low} to {high}, from a task bootstrap",
                low = points(i.low),
                high = points(i.high)
            ),
            (None, Some(reason)) => t!("No 95% interval: {reason}", reason = say(reason)),
            (None, None) => t!("No 95% interval").into(),
        },
    );
}
