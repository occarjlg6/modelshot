//! The start of the application: the welcome screen of a new installation
//! and the history of saved snapshots.
use super::*;
use crate::brands::Mark;
use crate::icons::{self, Icon};
use crate::shell::{Edges, page_bar, scroll_page};
use eframe::egui::{self, Align2, Id, Rect, Role, Sense, Stroke, Ui, WidgetInfo, pos2, vec2};
use modelshot_core::analysis::Coverage;
use modelshot_engine::storage::utc;
use modelshot_lang::folded;
use std::collections::BTreeSet;

const HOUR: u64 = 3_600_000;
/// Rolling windows, which mean the same in every time zone.
fn ages() -> [(&'static str, u64); 4] {
    [
        (t!("Last 24 hours"), 24 * HOUR),
        (t!("Last 7 days"), 7 * 24 * HOUR),
        (t!("Last 30 days"), 30 * 24 * HOUR),
        (t!("Older" as snapshots), u64::MAX),
    ]
}

/// Where the values of a history row sit, measured from its right edge.
struct Columns {
    replay: f32,
    fresh: f32,
    /// Room for the model name, from the left edge.
    name: f32,
    meters: bool,
}

impl Columns {
    const ROW: f32 = 58.;
    const LEFT: f32 = 58.;

    fn new(ui: &Ui, width: f32) -> Self {
        let c = colors(ui);
        let meters = width >= 660.;
        // A name has its sign beside it.
        let name = |text: &str| {
            let name = truncated(ui, text, medium(size::SMALL), c.muted, f32::INFINITY);
            name.size().x + 4. + help::SIDE
        };
        let count = t!("{graded}/{total} graded", graded = 99, total = 99);
        let those = t!("{score} of those", score = pct(Some(1.)));
        let those = truncated(ui, &those, regular(size::TINY), c.muted, f32::INFINITY);
        let none = t!("no score yet");
        let none = truncated(ui, none, regular(size::TINY), c.muted, f32::INFINITY);
        let widest = [
            name(t!("Replay" as short)),
            name(t!("Fresh" as short)),
            figures(ui, &count, &medium(size::SMALL), c.warn).size().x,
            those.size().x,
            none.size().x,
        ];
        let widest = widest.into_iter().fold(0., f32::max) + 6.;
        let each = widest.max(if meters { 146. } else { 92. });
        let fresh = 92.;
        let replay = fresh + each;
        Self {
            replay,
            fresh,
            name: width - replay - each - Self::LEFT,
            meters,
        }
    }
}

impl App {
    fn welcome(&mut self, ui: &mut Ui) {
        const TEXT: f32 = 430.;
        let width = ui.available_width();
        let beside = width >= 700.;
        // A little above the middle of the window, where the eye lands first.
        let height = ui.ctx().content_rect().height();
        let spare = height.max(window::LEAST.y) - 430.;
        ui.add_space((spare * 0.34).clamp(8., 360.));
        ui.horizontal_top(|ui| {
            let column = if beside {
                TEXT.min(width * 0.56)
            } else {
                width
            };
            ui.allocate_ui_with_layout(
                vec2(column, 0.),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_width(column);
                    self.invitation(ui);
                },
            );
            if beside {
                let room = ui.available_width();
                let art = (room - 24.).min(400.);
                ui.add_space(room - art);
                ui.vertical(|ui| {
                    ui.add_space(space::XS);
                    illustration(ui, art);
                });
            }
        });
        ui.add_space(44.);
        steps(ui);
        ui.add_space(space::L);
        ui.horizontal_wrapped(|ui| {
            if overview::link(ui, t!("Open a snapshot file…"))
                .about(ui, Topic::OpenFile)
                .clicked()
            {
                self.action = Some(Action::Dialog(Picker::Open));
            }
            if !crate::wayland() {
                small(ui, t!("or drop one on this window."));
            }
            if overview::link(ui, t!("Write your own questions"))
                .about(ui, Topic::NewBenchmark)
                .clicked()
            {
                self.write_benchmark();
            }
        });
        ui.add_space(space::L);
        settings::languages(ui, &mut self.interface);
    }

    fn invitation(&mut self, ui: &mut Ui) {
        let c = colors(ui);
        ui.spacing_mut().item_spacing.y = 10.;
        ui.label(words(
            t!("Does your AI model still pass the same tests?"),
            Weight::Display,
            size::DISPLAY,
            c.ink,
        ));
        ui.label(
            words(
                t!(
                    "Run a benchmark today and repeat it later. Compare answers side by side and see where your model gained or lost points."
                ),
                Weight::Regular,
                size::HEADING,
                c.secondary,
            )
            .line_height(Some(23.)),
        );
        ui.add_space(space::S);
        ui.horizontal_wrapped(|ui| {
            let taken = self.interface.tour_taken;
            let (tour, new) = if taken {
                let new = primary(ui, t!("New snapshot"));
                (companion(ui, t!("Take the tour again")), new)
            } else {
                let tour = primary(ui, t!("Take the tour"));
                (tour, companion(ui, t!("New snapshot")))
            };
            if tour.about(ui, Topic::Tour).clicked() {
                self.action = Some(Action::Tour);
            }
            if new.about(ui, Topic::NewSnapshot).clicked() {
                self.navigate(Page::New);
            }
            help::sign(ui, Topic::Welcome);
        });
        hint(
            ui,
            t!("Uses a simulated example. No account, API key or network connection required."),
        );
    }

    /// Problems with local files come before everything else on the page.
    fn storage_notices(&mut self, ui: &mut Ui) {
        for path in &self.history.pending {
            file_notice(
                ui,
                Tone::Warn,
                t!("A run was interrupted"),
                t!(
                    "Once it has stopped you can save the answers collected so far. No new requests are sent."
                ),
                path,
                |ui| {
                    if secondary(ui, t!("Recover offline")).clicked() {
                        self.action = Some(Action::Recover(path.clone()));
                    }
                },
            );
        }
        if !self.history.cache_available {
            let note = t!("Index unavailable. Reading local files directly.");
            help::about(ui, Topic::RebuildIndex, |ui| callout(ui, Tone::Warn, note));
        }
        for path in &self.history.invalid {
            file_notice(
                ui,
                Tone::Bad,
                t!("Invalid snapshot"),
                t!("This file could not be verified, so it is left out of the list."),
                path,
                |_| {},
            );
        }
        if !self.history.duplicates.is_empty() {
            let count = self.history.duplicates.len();
            let name = t!("Duplicate files counted once ({count})", count);
            let name = (name.as_str(), Topic::FileProblems);
            disclosure(ui, "duplicate-files", name, |ui| {
                for path in &self.history.duplicates {
                    hint(ui, path.display().to_string());
                }
            });
        }
    }

    pub(super) fn snapshots(&mut self, ui: &mut Ui) {
        if self.history.entries.is_empty() {
            scroll_page(ui, "welcome", 900., |ui| {
                ui.spacing_mut().item_spacing.y = space::S;
                self.storage_notices(ui);
                self.welcome(ui);
            });
            return;
        }
        let rail = self.rail(ui.ctx());
        let count = self.history.entries.len();
        let folder = self.home.snapshots().display().to_string();
        let mut create = false;
        let mut compare = false;
        let mut open = false;
        page_bar(
            ui,
            Edges::column(ui, PAGE_WIDTH),
            |ui| {
                titled(ui, t!("Snapshots"), Topic::Snapshots);
                let saved = plural!(
                    count,
                    "1 saved on this computer",
                    "{n} saved on this computer"
                );
                // Beside an open manual there may be no room for all of it.
                let words = truncated(
                    ui,
                    &saved,
                    regular(size::SMALL),
                    colors(ui).muted,
                    f32::INFINITY,
                );
                if words.size().x <= ui.available_width() {
                    small(ui, saved).on_hover_text(folder);
                }
            },
            |ui| {
                ui.spacing_mut().item_spacing.x = 7.;
                // The sidebar names this action when it has the room.
                if rail {
                    create = primary(ui, t!("New snapshot"))
                        .about(ui, Topic::NewSnapshot)
                        .clicked();
                } else {
                    ui.skip_ahead_auto_ids(1);
                }
                compare = Push::new(Look::Secondary, t!("Compare" as action))
                    .icon(Icon::Compare)
                    .show(ui)
                    .about(ui, Topic::Compare)
                    .on_hover_text(t!("Choose two saved snapshots and compare them."))
                    .clicked();
                open = icon_button(ui, Icon::Folder, t!("Open a snapshot file…"))
                    .about(ui, Topic::OpenFile)
                    .clicked();
                let prompt = t!("Search snapshots");
                let ink = colors(ui).muted;
                let words = truncated(ui, prompt, regular(size::BODY), ink, f32::INFINITY);
                // Beside the words stand a sign and the margins of the field.
                let width = (words.size().x + 40.).max(if rail { 190. } else { 230. });
                search(ui, &mut self.search, prompt, width).about(ui, Topic::Snapshots);
            },
        );
        if create {
            self.navigate(Page::New);
        } else if compare {
            self.navigate(Page::Compare);
        } else if open {
            self.action = Some(Action::Dialog(Picker::Open));
        }
        scroll_page(ui, "snapshots", PAGE_WIDTH, |ui| {
            ui.spacing_mut().item_spacing.y = space::S;
            self.storage_notices(ui);
            self.first_steps(ui);
            self.score_history(ui);
            self.history_list(ui);
        });
    }

    /// Scores of the newest series, once it has something to compare.
    fn score_history(&mut self, ui: &mut Ui) {
        let rows = &self.history.entries;
        // A partial run belongs to no series and does not hide the others.
        let Some(last) = rows.iter().rev().find(|e| e.series.is_some()) else {
            return;
        };
        let series: Vec<&Entry> = rows.iter().filter(|e| e.series == last.series).collect();
        if series.len() < 2 {
            return;
        }
        let open = self.current.as_ref().map(|o| o.entry.id.as_str());
        let chart = |ui: &mut Ui| {
            ui.horizontal(|ui| {
                let c = colors(ui);
                let count = plural!(
                    series.len(),
                    "1 comparable snapshot",
                    "{n} comparable snapshots"
                );
                let room = figures(ui, &count, &regular(size::SMALL), c.muted).size().x;
                let name = words(model_name(last), Weight::Semibold, size::HEADING, c.ink);
                yielding(ui, name, room + 34.);
                small(ui, count);
                help::sign(ui, Topic::ScoreHistory);
            });
            ui.add_space(space::XS);
            trend(ui, &series, open)
        };
        let picked = help::about(ui, Topic::ScoreHistory, |ui| card(ui, chart));
        if let Some(index) = picked {
            self.action = Some(Action::Open(series[index].path.clone()));
        }
        ui.add_space(space::S);
    }

    fn history_list(&mut self, ui: &mut Ui) {
        let now = now_ms().unwrap_or_default();
        let query = folded(self.search.trim());
        let matches = |e: &Entry| {
            query.is_empty() || {
                let names = [model_name(e), &e.model, &e.provider, &editor::asked(e)];
                let names = folded(&names.join(" "));
                query.split_whitespace().all(|word| names.contains(word))
            }
        };
        let baseline = self.baseline.as_ref().map(|b| &b.entry);
        let mut groups: Vec<(&str, Vec<&Entry>)> = Vec::new();
        if let Some(base) = baseline.filter(|e| matches(e)) {
            // The count beside the title covers this list only. The example, or
            // a file opened from elsewhere, can be the baseline without being in it.
            // Its file can have another name since it was opened.
            let saved = self.history.entries.iter().find(|e| e.id == base.id);
            let name = if saved.is_some() {
                t!("Baseline")
            } else if base.path.starts_with(self.home.snapshots()) {
                t!("Baseline, its file is no longer here")
            } else {
                t!("Baseline, from another folder")
            };
            groups.push((name, vec![saved.unwrap_or(base)]));
        }
        let mut from = 0;
        for (name, until) in ages() {
            let found: Vec<&Entry> = self
                .history
                .entries
                .iter()
                .rev()
                .filter(|e| baseline.is_none_or(|b| b.id != e.id) && matches(e))
                .filter(|e| (from..until).contains(&now.saturating_sub(e.time_ms)))
                .collect();
            from = until;
            if !found.is_empty() {
                groups.push((name, found));
            }
        }
        if groups.is_empty() {
            empty(
                ui,
                Icon::Search,
                t!("No matching snapshots"),
                t!("Search looks at the names of models, providers and benchmarks."),
            );
            if help::about(ui, Topic::Snapshots, |ui| way_out(ui, t!("Clear search"))) {
                self.search.clear();
            }
            return;
        }
        // A long name keeps the part that tells it from the others.
        let all = groups.iter().flat_map(|(_, entries)| entries);
        let names: BTreeSet<&str> = all.map(|e| model_name(e)).collect();
        let mut action = None;
        for (i, (name, entries)) in groups.iter().enumerate() {
            if i > 0 {
                ui.add_space(space::M);
            }
            let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 18.), Sense::hover());
            let c = colors(ui);
            // The rows stand inside the frame of the list.
            const INSET: f32 = 6.;
            // The columns have their names beside the first group.
            let columns = (i == 0).then(|| Columns::new(ui, head.width() - 2. * INSET));
            let room = columns
                .as_ref()
                .map_or(head.width(), |c| Columns::LEFT + c.name);
            let title = truncated(ui, name, medium(size::SMALL), c.secondary, room - 4.);
            let at = head.left_center() + vec2(4., -title.size().y / 2.);
            ui.painter().galley(at, title, c.secondary);
            if baseline.is_some() && i == 0 {
                help::explains(ui, head.with_max_x(head.left() + 200.), Topic::Baseline);
            }
            if let Some(columns) = columns {
                for (track, right, topic) in [
                    (t!("Replay" as short), columns.replay, Topic::ReplayScore),
                    (t!("Fresh" as short), columns.fresh, Topic::FreshScore),
                ] {
                    let name = ui.painter().text(
                        pos2(head.right() - INSET - right, head.center().y),
                        Align2::RIGHT_CENTER,
                        track,
                        medium(size::SMALL),
                        c.muted,
                    );
                    let side = help::SIDE;
                    let at = pos2(name.left() - 4. - side / 2., name.center().y);
                    let sign = Rect::from_center_size(at, vec2(side, side));
                    help::sign_in(ui, sign, topic);
                    help::explains(ui, name.union(sign), topic);
                }
            }
            list(ui, |ui| {
                for (n, entry) in entries.iter().enumerate() {
                    if n > 0 {
                        list_divider(ui);
                    }
                    let pinned = baseline.is_some_and(|b| b.id == entry.id);
                    let result = history_row(ui, (entry, &names), pinned, baseline.is_some(), now);
                    action = action.take().or(result);
                }
            });
        }
        if action.is_some() {
            self.action = action;
        }
    }
}

/// What a snapshot is, in three steps separated by hairlines.
fn steps(ui: &mut Ui) {
    let c = colors(ui);
    const GAP: f32 = 40.;
    let width = ui.available_width();
    let each = ((width - 2. * GAP) / 3.).floor();
    let top = ui.cursor().min.y;
    let mut edges = Vec::new();
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.;
        for (i, (icon, name, detail, topic)) in [
            (
                Icon::Snapshots,
                t!("Take a snapshot"),
                t!("Select a model and a benchmark. Results are saved on this computer."),
                Topic::NewSnapshot,
            ),
            (
                Icon::Recheck,
                t!("Recheck later"),
                t!("The same questions, plus newly generated ones."),
                Topic::Recheck,
            ),
            (
                Icon::Compare,
                t!("View changes"),
                t!("Each changed answer beside the original, with the reason."),
                Topic::Results,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            if i > 0 {
                ui.add_space(GAP);
                edges.push(ui.cursor().min.x - GAP / 2.);
            }
            let step = ui.allocate_ui_with_layout(
                vec2(each, 0.),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_width(each);
                    ui.spacing_mut().item_spacing = vec2(8., 6.);
                    ui.horizontal_wrapped(|ui| {
                        icons::icon(ui, icon, 16., c.accent);
                        heading(ui, format!("{}. {name}", i + 1));
                    });
                    hint(ui, detail);
                },
            );
            step.response.about(ui, topic);
        }
    });
    let bottom = ui.min_rect().bottom();
    for x in edges {
        ui.painter()
            .vline(x, top..=bottom, Stroke::new(1.0_f32, c.line));
    }
}

/// One saved snapshot. A click anywhere on the row opens it.
fn history_row(
    ui: &mut Ui,
    (entry, names): (&Entry, &BTreeSet<&str>),
    pinned: bool,
    comparable: bool,
    now: u64,
) -> Option<Action> {
    let c = colors(ui);
    let width = ui.available_width();
    // An identity of its own, and the rows just outside the view, let the
    // keyboard walk through a list that is longer than the window.
    let (_, rect) = ui.allocate_space(vec2(width, Columns::ROW));
    if !ui.clip_rect().expand(Columns::ROW * 1.5).intersects(rect) {
        return None;
    }
    let columns = Columns::new(ui, width);
    let response = ui.interact(rect, Id::unique(("history-row", &entry.id)), Sense::click());
    help::explains(ui, rect, Topic::Snapshots);
    let mut action = response.clicked().then(|| Action::Open(entry.path.clone()));
    let age = ago(entry.time_ms, now);
    response.widget_info(|| {
        WidgetInfo::labeled(
            Role::Button,
            true,
            t!(
                "Open {model}, {benchmark_and_provider}, {age}, {replay} {score}, {graded}",
                model = model_name(entry),
                benchmark_and_provider = editor::asked(entry),
                age,
                replay = t!("Replay"),
                score = pct(entry.replay),
                graded = graded_of(entry.replay_coverage)
            ),
        )
    });
    let near = hover_fade(ui, &response);
    let painter = ui.painter();
    painter.rect_filled(rect, RADIUS + 1, c.hover.gamma_multiply(near * 0.8));
    if response.has_focus() {
        focus_ring(painter, rect.shrink(1.5), RADIUS, c);
    }

    // Where the answers came from, as a sign that needs no reading.
    let badge = Rect::from_center_size(pos2(rect.left() + 30., rect.center().y), vec2(32., 32.));
    let (fill, tint) = if pinned {
        (c.accent_soft, c.accent)
    } else {
        (c.hover, c.secondary)
    };
    painter.rect_filled(badge, 9, fill);
    Mark::recorded(&entry.provider).paint_in_badge(painter, badge.center(), tint);

    let left = rect.left() + Columns::LEFT;
    let (upper, lower) = (rect.top() + 20., rect.top() + 39.);
    let mut tags = Vec::new();
    if entry.simulated {
        tags.push((t!("Simulated" as snapshot), Tone::Neutral));
    }
    if entry.gaps() {
        tags.push((t!("Partial" as snapshot), Tone::Warn));
    } else if entry.partial() {
        tags.push((t!("Recovered" as snapshot), Tone::Neutral));
    }
    let taken = tags
        .iter()
        .map(|(text, _)| (tag_width(ui, text) + 4.).max(76.));
    let taken: f32 = taken.sum();
    let name = told_from(
        ui,
        model_name(entry),
        names,
        c.ink,
        (columns.name - taken).max(60.),
    );
    let mut x = left + name.size().x + 9.;
    let named = pos2(left, upper - name.size().y / 2.);
    let named = Rect::from_min_size(named, name.size());
    let cut = name.text() != model_name(entry);
    painter.galley(named.min, name, c.ink);
    for (text, tone) in tags {
        let ink = tone.ink(c);
        let galley = painter.layout_no_wrap(text.into(), medium(size::TINY), ink);
        let around = Rect::from_min_size(pos2(x, upper - 9.), vec2(galley.size().x + 11., 18.));
        help::explains(ui, around, Topic::Tags);
        painter.rect_filled(around, 5, tone.soft(c));
        painter.galley(around.center() - galley.size() / 2., galley, ink);
        x = around.right() + 5.;
    }
    let detail = asked_when(ui, entry, &age, columns.name);
    let small = regular(size::SMALL);
    let detail = truncated(ui, &detail, small, c.muted, columns.name);
    let place = Rect::from_min_size(pos2(left, lower - detail.size().y / 2.), detail.size());
    painter.galley(place.min, detail, c.muted);

    for (right, score, coverage) in [
        (columns.replay, entry.replay, entry.replay_coverage),
        (columns.fresh, entry.fresh, entry.fresh_coverage),
    ] {
        let edge = rect.right() - right;
        track_score(ui, edge, (upper, lower), score, coverage, columns.meters);
        let shown = Rect::from_x_y_ranges(edge - 114.0..=edge, upper - 10.0..=lower + 9.);
        help::explains(ui, shown, Topic::Coverage);
    }
    ui.interact(place, response.id.with("time"), Sense::hover())
        .on_hover_text(utc(entry.time_ms));
    if cut {
        ui.interact(named, response.id.with("name"), Sense::hover())
            .on_hover_text(model_name(entry));
    }

    // Always visible, because a pointer or a keyboard must be able to find them.
    let mut inside = |n: f32, icon: Icon, name: &str, on: bool| {
        let slot = Rect::from_center_size(
            pos2(rect.right() - 24. - n * 32., rect.center().y),
            vec2(CONTROL, CONTROL),
        );
        // A child of its own, so the buttons do not move the next row.
        let mut inner = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(slot)
                .scope_id(Id::unique((&entry.id, icon as u8))),
        );
        let topic = if icon == Icon::Compare {
            Topic::Compare
        } else {
            Topic::Baseline
        };
        // Pinning moves rows, so a second click would reach another one.
        let button = toggle_icon(&mut inner, icon, name, on).about(&inner, topic);
        button.clicked() && !hasty(&inner)
    };
    if pinned {
        if inside(
            0.,
            Icon::BaselineSet,
            t!("Unpin. New snapshots stop being compared with this one."),
            true,
        ) {
            action = Some(Action::Unpin);
        }
    } else {
        if inside(
            0.,
            Icon::Baseline,
            t!("Pin as baseline. Later snapshots are compared with it."),
            false,
        ) {
            action = Some(Action::Pin(entry.path.clone()));
        }
        if comparable && inside(1., Icon::Compare, t!("Compare with the baseline"), false) {
            action = Some(Action::CompareWith(entry.path.clone()));
        }
    }
    action
}

/// What was asked, of whom and when, in one line. The name of a benchmark can
/// be long and gives way to the other two, and the provider to the time, which
/// is all that tells two runs of a model apart.
pub(super) fn asked_when(ui: &Ui, entry: &Entry, age: &str, width: f32) -> String {
    let (font, ink) = (regular(size::SMALL), colors(ui).muted);
    let provider = provider_name(&entry.provider);
    let name = entry.benchmark.as_deref().map(editor::benchmark_label);
    let line = |name: Option<&str>, provider: &str| match name {
        Some(name) => format!("{name}  ·  {provider}  ·  {age}"),
        None => format!("{provider}  ·  {age}"),
    };
    let fits = |line: &str| {
        let text = line.to_owned();
        let galley = ui.painter().layout_no_wrap(text, font.clone(), ink);
        galley.size().x <= width
    };
    let mut whole = line(name, provider);
    let mut name = name.map(str::to_owned);
    if let Some(name) = &mut name {
        let all = name.clone();
        let mut most = all.chars().count();
        while most > 6 && !fits(&whole) {
            most -= 1;
            *name = short(&all, most);
            whole = line(Some(name), provider);
        }
    }
    let mut most = provider.chars().count();
    while most > 5 && !fits(&whole) {
        most -= 1;
        whole = line(name.as_deref(), &short(provider, most));
    }
    whole
}

/// A score with the coverage it rests on.
fn track_score(
    ui: &Ui,
    right: f32,
    (upper, lower): (f32, f32),
    score: Option<f64>,
    coverage: Coverage,
    meter: bool,
) {
    let c = colors(ui);
    let painter = ui.painter();
    if coverage.total == 0 {
        painter.text(
            pos2(right, upper),
            Align2::RIGHT_CENTER,
            "—",
            regular(size::BODY),
            c.muted,
        );
        return;
    }
    let (graded, total) = (coverage.graded, coverage.total);
    let count = t!("{graded}/{total} graded", graded, total);
    if coverage.partial() {
        // The count leads, so that a score on some of the answers is not
        // taken for the score of the run.
        let count = figures(ui, &count, &medium(size::SMALL), c.warn);
        painter.galley(
            pos2(right - count.size().x, upper - count.size().y / 2.),
            count,
            c.warn,
        );
        let detail = score.map_or(t!("no score yet").into(), |_| {
            t!("{score} of those", score = pct(score))
        });
        let place = pos2(right, lower);
        painter.text(
            place,
            Align2::RIGHT_CENTER,
            detail,
            regular(size::TINY),
            c.muted,
        );
        return;
    }
    let value = figures(ui, &pct(score), &medium(size::BODY), c.ink);
    painter.galley(
        pos2(right - value.size().x, upper - value.size().y / 2.),
        value,
        c.ink,
    );
    if meter {
        let track = Rect::from_x_y_ranges(right - 114.0..=right - 58., upper - 2.5..=upper + 2.5);
        painter.rect_filled(track, 3, c.pressed);
        if let Some(score) = score {
            let mut bar = track;
            bar.set_width(track.width() * score.clamp(0., 1.) as f32);
            painter.rect_filled(bar, 3, c.accent);
        }
    }
    painter.text(
        pos2(right, lower),
        Align2::RIGHT_CENTER,
        count,
        regular(size::TINY),
        c.muted,
    );
}

/// A problem with one local file: what happened, what helps, and which file.
fn file_notice(
    ui: &mut Ui,
    tone: Tone,
    title: &str,
    detail: &str,
    path: &std::path::Path,
    actions: impl FnOnce(&mut Ui),
) {
    let c = colors(ui);
    let notice = |ui: &mut Ui| {
        ui.spacing_mut().item_spacing.y = 3.;
        let title = (title, Topic::FileProblems).into();
        help::named(ui, title, 18., |ui, title| {
            ui.label(words(title, Weight::Semibold, size::BODY, c.ink));
        });
        ui.label(words(detail, Weight::Regular, size::BODY, c.ink));
        let name = path.file_name().unwrap_or(path.as_os_str());
        ui.add(
            egui::Label::new(words(
                name.to_string_lossy(),
                Weight::Regular,
                size::SMALL,
                c.secondary,
            ))
            .truncate(),
        )
        .on_hover_text(path.display().to_string());
        ui.add_space(space::XS);
        actions(ui);
    };
    help::about(ui, Topic::FileProblems, |ui| {
        callout_frame(ui, tone, notice);
    });
    ui.add_space(space::S);
}
