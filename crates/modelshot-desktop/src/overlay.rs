//! Panels that float above a page: the quick jump list, the shortcut sheet,
//! the about box and the human review form.
use super::*;
use crate::brands::Mark;
use crate::find::{Hit, PLACES, Place, named};
use crate::icons::{self, Icon};
use crate::shell::{
    FIND, GO_BENCHMARKS, GO_MARKETPLACE, GO_SCHEDULE, GO_SNAPSHOTS, JUMP, NEW_SNAPSHOT, OPEN_FILE,
    SETTINGS, SHOW_KEYS, keys_label,
};
use eframe::egui::{
    self, Align2, Id, Key, KeyboardShortcut, Modifiers, Role, Sense, Stroke, Ui, WidgetInfo, pos2,
    vec2,
};
use modelshot_engine::{interface::Theme, search::Needle};
use modelshot_guide::manual;
use modelshot_lang::t;
use std::ops::Range;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Dialog {
    Keys,
    About,
    Models,
    Profiles,
    Share,
}

impl Dialog {
    fn title(self) -> &'static str {
        match self {
            Self::Keys => "Keyboard shortcuts",
            Self::About => "About Modelshot",
            Self::Models => "Saved models",
            Self::Profiles => "Settings profiles",
            Self::Share => "Share an image",
        }
    }

    fn width(self) -> f32 {
        match self {
            Self::Keys | Self::About => 420.,
            Self::Models | Self::Profiles | Self::Share => 640.,
        }
    }
}

/// The search over everything. It only navigates, opens saved snapshots and
/// starts the same actions as the menus. It never captures or authorizes
/// anything.
#[derive(Default)]
pub(super) struct Jump {
    query: String,
    index: usize,
    /// Enter came together with letters, so the list had not read them yet.
    entered: bool,
    answers: Answers,
    /// Sections of the manual, with the words they were found for.
    sections: (String, Vec<modelshot_guide::Hit>),
}

#[cfg(test)]
impl Jump {
    pub fn new(query: &str) -> Self {
        Self {
            query: query.into(),
            ..Default::default()
        }
    }
}

/// The answers found for one query, which are looked up once.
#[derive(Default)]
struct Answers {
    query: String,
    /// The snapshots they were found in.
    read: [Option<Arc<Opened>>; 2],
    hits: Vec<Hit>,
    more: bool,
}

enum Target {
    Page(Page),
    Manual,
    Section(modelshot_guide::Place),
    Act(Action),
    Dialog(Dialog),
    Theme(Theme),
    /// A benchmark of the library, which opens.
    Benchmark(PathBuf),
    NewBenchmark,
    Setting(&'static Place),
    /// A row of the benchmarks page, or of the dialog that lists it.
    Entry(Option<Dialog>, String),
    Answer(usize),
}

/// The heading above everything that is done at once.
const ACTIONS: &str = "Actions";

struct Choice {
    group: &'static str,
    mark: Mark,
    name: String,
    detail: String,
    /// Where the searched words stand in the detail.
    marked: Option<Range<usize>>,
    target: Target,
}

impl Choice {
    fn new(group: &'static str, mark: impl Into<Mark>, name: &str, target: Target) -> Self {
        Self {
            group,
            mark: mark.into(),
            name: name.into(),
            detail: String::new(),
            marked: None,
            target,
        }
    }
}

pub(super) fn surface(ctx: &egui::Context, margin: i8) -> egui::Frame {
    let visuals = &ctx.global_style().visuals;
    egui::Frame::new()
        .fill(visuals.window_fill)
        .stroke(visuals.window_stroke)
        .corner_radius(14)
        .shadow(visuals.window_shadow)
        .inner_margin(margin)
}

pub(super) fn backdrop(ctx: &egui::Context) -> egui::Color32 {
    if ctx.global_style().visuals.dark_mode {
        DARK.backdrop
    } else {
        LIGHT.backdrop
    }
}

/// The file dialog paints its path and search fields on a fixed black canvas,
/// and the name of the chosen file in the pale color of a selected row. Give
/// them the field and text colors of the current theme instead.
pub(super) fn recolor_dialog(ctx: &egui::Context, window: Id) {
    let style = ctx.global_style();
    let canvas = egui::Frame::dark_canvas(&style).fill;
    let field = style.visuals.text_edit_bg_color();
    let (pale, ink) = (
        style.visuals.selection.bg_fill,
        style.visuals.strong_text_color(),
    );
    ctx.graphics_mut(|graphics| {
        let layer = egui::LayerId::new(egui::Order::Middle, window);
        let Some(list) = graphics.get_mut(layer) else {
            return;
        };
        for i in 0..list.next_idx().0 {
            list.mutate_shape(egui::layers::ShapeIdx(i), |shape| match &mut shape.shape {
                egui::Shape::Rect(rect) if rect.fill == canvas => rect.fill = field,
                egui::Shape::Text(text)
                    if text
                        .galley
                        .job
                        .sections
                        .iter()
                        .any(|s| s.format.color == pale) =>
                {
                    text.override_text_color = Some(ink);
                }
                _ => {}
            });
        }
    });
}

impl App {
    pub(super) fn overlays(&mut self, ctx: &egui::Context) {
        if self.shell.jump.is_some() {
            self.saved_benchmarks();
            self.jump_list(ctx);
        }
        let Some(dialog) = self.shell.dialog else {
            return;
        };
        let modal = egui::Modal::new(Id::unique("information"))
            .frame(surface(ctx, 22))
            .backdrop_color(backdrop(ctx))
            .show(ctx, |ui| {
                ui.set_width(dialog.width().min(ctx.content_rect().width() - 80.));
                let mut close = false;
                let name = self.shelf.form_title().unwrap_or(dialog.title());
                let topic = match dialog {
                    Dialog::Keys => Topic::Keys,
                    Dialog::About => Topic::Tools,
                    Dialog::Models => Topic::SavedModels,
                    Dialog::Profiles => Topic::Profiles,
                    Dialog::Share => Topic::Share,
                };
                egui::Sides::new().height(CONTROL).show(
                    ui,
                    |ui| titled(ui, name, topic),
                    |ui| {
                        let button = icon_button(ui, Icon::Close, "Close");
                        close = button.about(ui, topic).clicked();
                    },
                );
                ui.add_space(space::S);
                match dialog {
                    Dialog::Keys => keys(ui),
                    Dialog::About => about(ui),
                    Dialog::Models => self.models_dialog(ui),
                    Dialog::Profiles => self.profiles_dialog(ui),
                    Dialog::Share => self.share_dialog(ui),
                }
                help::page(ui, ui.min_rect(), topic);
                close
            });
        // Escape leaves an entry that is being edited before the dialog.
        let done = modal.should_close() && !self.shelf.leave_form();
        if modal.inner || done {
            self.shelf.leave_form();
            self.shell.dialog = None;
            self.sharing = None;
        }
    }

    /// Everything that can be reached by its name. The settings and what is
    /// saved apart from snapshots wait for a query, so the first list is short.
    fn choices(&mut self, query: &str) -> Vec<Choice> {
        let mut kept = Vec::new();
        if !query.is_empty() {
            let shelf = &self.shelf.data;
            kept.extend(shelf.models().iter().map(|model| Choice {
                detail: {
                    let id = model.alias.as_ref().map(|_| &model.id);
                    let provider = editor::provider_label(model.provider).to_owned();
                    let more = id.into_iter().chain(&model.endpoint);
                    more.fold(provider, |line, text| format!("{line} · {text}"))
                },
                ..Choice::new(
                    "Saved models",
                    model.provider,
                    model.name(),
                    Target::Entry(Some(Dialog::Models), saved::row_key(model)),
                )
            }));
            kept.extend(shelf.profiles().iter().map(|profile| {
                let target = Target::Entry(Some(Dialog::Profiles), profile.name.clone());
                Choice::new("Settings profiles", Icon::Format, &profile.name, target)
            }));
            kept.extend(library::own_benchmarks().into_iter().map(|name| Choice {
                detail: if name == library::EXAMPLE {
                    // Its file and its results use the short name.
                    "BBEH  ·  Benchmark".into()
                } else {
                    "Benchmark".into()
                },
                ..Choice::new(
                    "Benchmarks",
                    Icon::Benchmarks,
                    name,
                    Target::Entry(None, name.into()),
                )
            }));
            let all = self.saved_benchmarks();
            kept.extend(all.iter().map(|saved| Choice {
                detail: library::detail(saved),
                ..Choice::new(
                    "Benchmarks",
                    Icon::Benchmarks,
                    &saved.name,
                    Target::Benchmark(saved.path.clone()),
                )
            }));
        }
        let mut found: Vec<Choice> = [
            (Icon::Plus, "New snapshot", Page::New),
            (Icon::Snapshots, "Snapshots", Page::Snapshots),
            (Icon::Compare, "Compare snapshots", Page::Compare),
            (Icon::Benchmarks, "Benchmarks", Page::Library),
            (Icon::Schedule, "Schedule", Page::Schedule),
            (Icon::Market, "Marketplace", Page::Marketplace),
            (Icon::Settings, "Settings", Page::Settings),
        ]
        .into_iter()
        .map(|(icon, name, page)| Choice::new("Go to", icon, name, Target::Page(page)))
        .collect();
        found.push(Choice {
            detail: "Help".into(),
            ..Choice::new("Go to", Icon::Manual, "Manual", Target::Manual)
        });
        if !query.is_empty() {
            let wanted = |place: &&Place| {
                self.offers(place) && query.split_whitespace().all(|word| place.matches(word))
            };
            let mut places: Vec<_> = PLACES.iter().filter(wanted).collect();
            places.sort_by_key(|place| !place.starts(query));
            found.extend(places.into_iter().map(|place| Choice {
                detail: self.place_note(place),
                ..Choice::new("Settings", Icon::Tools, place.name, Target::Setting(place))
            }));
        }
        let now = now_ms().unwrap_or_default();
        found.extend(self.history.entries.iter().rev().map(|entry| Choice {
            detail: format!("{}  ·  {}", editor::asked(entry), ago(entry.time_ms, now)),
            ..Choice::new(
                "Saved snapshots",
                Mark::recorded(&entry.provider),
                model_name(entry),
                Target::Act(Action::Open(entry.path.clone())),
            )
        }));
        found.append(&mut kept);
        let open = Action::Dialog(Picker::Open);
        let import = Action::Dialog(Picker::ImportPack);
        // With a draft open, its place among the settings says what comes first.
        if self.library.draft.is_none() || query.is_empty() {
            let detail = match self.library.draft {
                Some(_) => library::OPEN_DRAFT.into(),
                None => String::new(),
            };
            let target = Target::NewBenchmark;
            found.push(Choice {
                detail,
                ..Choice::new(ACTIONS, Icon::Plus, "New benchmark", target)
            });
        }
        found.extend(
            [
                (Icon::Folder, "Open snapshot…", "", open),
                (Icon::Folder, "Import benchmark…", "", import),
                (Icon::Info, "Take the tour", "", Action::Tour),
                (Icon::Simulation, "Run offline example", "", Action::Demo),
                (Icon::Recheck, "Rebuild index", "", Action::Refresh),
            ]
            .map(|(icon, name, place, action)| Choice {
                detail: place.into(),
                ..Choice::new(ACTIONS, icon, name, Target::Act(action))
            }),
        );
        found.extend(
            [
                (Icon::Computer, Dialog::Models),
                (Icon::Format, Dialog::Profiles),
                (Icon::Info, Dialog::Keys),
                (Icon::Info, Dialog::About),
            ]
            .map(|(icon, dialog)| {
                Choice::new(ACTIONS, icon, dialog.title(), Target::Dialog(dialog))
            }),
        );
        found.extend(
            [
                ("Light theme", Theme::Light),
                ("Dark theme", Theme::Dark),
                ("System theme", Theme::System),
            ]
            .map(|(name, theme)| {
                Choice::new("Appearance", Icon::Theme, name, Target::Theme(theme))
            }),
        );
        found
    }

    fn jump_list(&mut self, ctx: &egui::Context) {
        const ROW: f32 = 36.;
        let Some(mut jump) = self.shell.jump.take() else {
            return;
        };
        let query = jump.query.trim().to_lowercase();
        let mut choices = self.choices(&query);
        choices.retain(|choice| {
            let text = format!("{} {}", choice.name, choice.detail).to_lowercase();
            matches!(choice.target, Target::Setting(_))
                || query.split_whitespace().all(|word| text.contains(word))
        });
        // An action does what a setting with the same name only points at.
        let actions: Vec<_> = choices
            .iter()
            .filter(|choice| choice.group == ACTIONS)
            .map(|choice| choice.name.clone())
            .collect();
        choices.retain(|choice| {
            !matches!(choice.target, Target::Setting(_)) || !actions.contains(&choice.name)
        });
        if !query.is_empty() {
            // Enter opens the first row, so a group with this name comes
            // before one that is only about it.
            let first: Vec<_> = choices
                .iter()
                .filter(|choice| named(&choice.name, &query))
                .map(|choice| choice.group)
                .collect();
            choices.sort_by_key(|choice| !first.contains(&choice.group));
        }
        // Typed text is folded letter by letter like the text it is sought in.
        let typed = jump.query.trim();
        let read = self.searched();
        let same = |(a, b): (&Option<Arc<Opened>>, &Option<Arc<Opened>>)| match (a, b) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (a, b) => a.is_none() && b.is_none(),
        };
        if jump.answers.query != typed || !jump.answers.read.iter().zip(&read).all(same) {
            let needle = Needle::new(typed);
            let found = needle.map(|needle| self.search_answers(&needle));
            let (hits, more) = found.unwrap_or_default();
            jump.answers = Answers {
                query: typed.into(),
                read,
                hits,
                more,
            };
        }
        let group = if jump.answers.more {
            "Answers in the open snapshot, the first 50"
        } else {
            "Answers in the open snapshot"
        };
        let hits = jump.answers.hits.iter().enumerate();
        choices.extend(hits.map(|(i, hit)| Choice {
            detail: hit.quote.clone(),
            marked: Some(hit.marked.clone()),
            ..Choice::new(group, Icon::Sheet, &hit.name, Target::Answer(i))
        }));
        if jump.sections.0 != typed {
            // One or two letters are in nearly every section.
            let mut found = Vec::new();
            if typed.chars().count() > 2 {
                found = manual().search(typed);
                // Among names, a section with half of the words is noise.
                found.retain(|hit| hit.whole);
                found.truncate(5);
            }
            jump.sections = (typed.into(), found);
        }
        choices.extend(jump.sections.1.iter().filter_map(|hit| {
            let title = &manual().section(hit.place)?.title;
            let to = Target::Section(hit.place);
            Some(Choice {
                detail: manual().chapters.get(hit.place.chapter)?.title.clone(),
                ..Choice::new("In the manual", Icon::Manual, title, to)
            })
        }));
        // The keyboard belongs to the manual while it lies over the list.
        let covered = self.floating(ctx);
        let pressed = |key| !covered && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, key));
        let last = choices.len().saturating_sub(1);
        let mut moved = false;
        if pressed(Key::ArrowDown) {
            jump.index = if jump.index >= last {
                0
            } else {
                jump.index + 1
            };
            moved = true;
        }
        if pressed(Key::ArrowUp) {
            jump.index = if jump.index == 0 {
                last
            } else {
                jump.index - 1
            };
            moved = true;
        }
        jump.index = jump.index.min(last);
        let entered = pressed(Key::Enter) | std::mem::take(&mut jump.entered);
        let mut chosen = entered.then_some(jump.index);

        let id = Id::unique("jump");
        let limit = ctx.content_rect().size();
        let area = egui::Modal::default_area(id)
            .anchor(Align2::CENTER_TOP, vec2(0., (limit.y * 0.14).min(120.)));
        let modal = egui::Modal::new(id)
            .area(area)
            .frame(surface(ctx, 8))
            .backdrop_color(backdrop(ctx))
            .show(ctx, |ui| {
                let c = colors(ui);
                ui.set_width(540_f32.min(limit.x - 60.));
                ui.spacing_mut().item_spacing.y = 6.;
                let field = ui.add(
                    egui::TextEdit::singleline(&mut jump.query)
                        .id(id.with("query"))
                        .hint_text("Search pages, settings, snapshots, benchmarks and answers")
                        .font(regular(size::HEADING))
                        .desired_width(f32::INFINITY)
                        .frame(egui::Frame::new().inner_margin(egui::Margin {
                            left: 38,
                            right: 10,
                            top: 9,
                            bottom: 9,
                        })),
                );
                help::explains(ui, field.rect, Topic::Search);
                if !covered {
                    field.request_focus();
                }
                if field.changed() {
                    jump.index = 0;
                    // The rows below belong to the text before this change.
                    if chosen.take().is_some() {
                        jump.entered = true;
                        ctx.request_repaint();
                    }
                }
                icons::paint_at(
                    ui.painter(),
                    pos2(field.rect.left() + 19., field.rect.center().y),
                    16.,
                    Icon::Search,
                    c.muted,
                );
                divider(ui);
                let shown = (limit.y * 0.55).clamp(ROW * 3., ROW * 11.);
                // A floating panel offers only its last height. Without a
                // minimum it could shrink with a search and never grow back.
                egui::ScrollArea::vertical()
                    .max_height(shown)
                    .min_scrolled_height(shown)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.;
                        let mut group = "";
                        if choices.is_empty() {
                            ui.add_space(14.);
                            ui.vertical_centered(|ui| hint(ui, "Nothing matches."));
                            ui.add_space(14.);
                        }
                        for (i, choice) in choices.iter().enumerate() {
                            if choice.group != group {
                                group = choice.group;
                                let height = if i == 0 { 24. } else { 32. };
                                let size = vec2(ui.available_width(), height);
                                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                                ui.painter().text(
                                    rect.left_bottom() + vec2(12., -6.),
                                    Align2::LEFT_BOTTOM,
                                    group,
                                    medium(size::TINY),
                                    c.muted,
                                );
                            }
                            let (rect, response) = ui.allocate_exact_size(
                                vec2(ui.available_width() - 6., ROW),
                                Sense::CLICK,
                            );
                            let on = jump.index == i;
                            response.widget_info(|| {
                                WidgetInfo::selected(Role::ListBoxOption, true, on, &choice.name)
                            });
                            // The pointer takes over only when it moves.
                            if response.hovered()
                                && ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO)
                            {
                                jump.index = i;
                            }
                            if response.clicked() {
                                chosen = Some(i);
                            }
                            if on && moved {
                                response.scroll_to_me(None);
                            }
                            if ui.is_rect_visible(rect) {
                                jump_row(ui, rect, choice, on);
                            }
                        }
                    });
                help::page(ui, ui.min_rect(), Topic::Search);
            });
        let Some(index) = chosen.filter(|i| *i < choices.len()) else {
            self.shell.jump = (!modal.should_close()).then_some(jump);
            return;
        };
        match choices.swap_remove(index).target {
            Target::Page(page) => self.navigate(page),
            Target::Manual => self.shell.book.open_page(),
            Target::Section(place) => self.shell.book.read(place),
            Target::Act(action) => self.action = Some(action),
            Target::Dialog(dialog) => self.open_shelf(dialog),
            Target::Theme(theme) => self.interface.theme = theme,
            Target::NewBenchmark => self.write_benchmark(),
            Target::Benchmark(path) => {
                self.navigate(Page::Library);
                if let Err(e) = self.import_benchmark(&path) {
                    self.fail(&*e);
                }
            }
            Target::Setting(place) => self.go_to(ctx, place),
            Target::Entry(dialog, name) => self.go_to_entry(ctx, dialog, &name),
            Target::Answer(i) => self.go_to_answer(ctx, &jump.answers.hits[i]),
        }
    }

    /// What is lost or ends when the window closes.
    pub(super) fn ends_with_window(&self) -> Vec<String> {
        let mut facts = Vec::new();
        if let Some(draft) = self.library.draft.as_ref().filter(|draft| draft.changed()) {
            facts.push(match (draft.content.name.trim(), draft.existing) {
                ("", _) => "The benchmark you are writing is not saved yet.".to_owned(),
                (name, false) => format!("Your benchmark “{}” is not saved yet.", short(name, 40)),
                (name, true) => format!("Your changes to “{}” are not saved yet.", short(name, 40)),
            });
        }
        let by_hand = |job: &&Job| !job.scheduled && !job.stopping();
        if self.job.as_ref().is_some_and(|job| by_hand(&job)) {
            facts.push("This stops the run. The answers that have arrived are saved.".to_owned());
        }
        if let Some(timer) = &self.timer {
            let left = self.count.saturating_sub(timer.clock.count());
            let ends = if timer.clock.running() {
                "This ends the schedule and the run it is making."
            } else {
                "This ends the schedule."
            };
            facts.push(match left {
                0 => ends.to_owned(),
                1 => format!("{ends} 1 run is left."),
                n => format!("{ends} {n} runs are left."),
            });
        }
        if self.review.as_ref().is_some_and(ReviewForm::begun) {
            facts.push("Your judgment of an answer is not saved yet.".to_owned());
        }
        if self.market.desk.begun() {
            facts.push(t!("A publication you began is not sent yet.").to_owned());
        }
        facts
    }

    /// The question whether to close the window, and what ends with it. After
    /// a yes it may have to wait for a request in progress.
    pub(super) fn closing_dialog(&mut self, ctx: &egui::Context) {
        let Some(closing) = &mut self.shell.closing else {
            return;
        };
        let sure = match closing {
            Closing::Sure | Closing::Now => true,
            Closing::Asked(seen) => {
                seen.get_or_insert_with(Instant::now);
                false
            }
        };
        let facts = if sure {
            vec![
                "The request in progress ends first, so its answer is saved. Then the window closes by itself.".to_owned(),
            ]
        } else {
            self.ends_with_window()
        };
        if facts.is_empty() || sure && self.job.is_none() {
            // A last run finished in the meantime, or the window is closing.
            if !sure {
                self.shell.closing = None;
            }
            return;
        }
        let (mut stay, mut close) = (false, false);
        let modal = egui::Modal::new(Id::unique("closing"))
            .frame(surface(ctx, 22))
            .backdrop_color(backdrop(ctx))
            .show(ctx, |ui| {
                ui.set_width(380.);
                ui.spacing_mut().item_spacing.y = space::S;
                let name = if sure {
                    "Closing Modelshot"
                } else {
                    "Close Modelshot?"
                };
                line(ui, 26., |ui| titled(ui, name, Topic::Closing));
                for fact in facts {
                    ui.label(words(
                        fact,
                        Weight::Regular,
                        size::BODY,
                        colors(ui).secondary,
                    ));
                }
                ui.add_space(space::XS);
                let quit = |ui: &mut Ui, text: &str| {
                    companion(ui, text).about(ui, Topic::Closing).clicked()
                };
                let (now, yes) = egui::Sides::new().height(CONTROL + 2.).show(
                    ui,
                    // Away from "Close", where a double click would hit it.
                    |ui| sure && quit(ui, "Close now"),
                    |ui| {
                        stay = primary(ui, "Keep it open")
                            .about(ui, Topic::Closing)
                            .clicked();
                        !sure && quit(ui, "Close")
                    },
                );
                close = now || yes;
                help::page(ui, ui.min_rect(), Topic::Closing);
            });
        if close {
            // A run in progress is stopped first.
            self.shell.closing = Some(if sure { Closing::Now } else { Closing::Sure });
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else if stay || modal.should_close() {
            self.shell.closing = None;
        }
    }

    /// The form that judges an answer belongs to the pages that show it.
    pub(super) fn reviewing(&self) -> bool {
        self.review.is_some() && matches!(self.page, Page::Inspect | Page::Compare)
    }

    /// The human review form. Where there is room, the answer being judged
    /// stays in view beside it.
    pub(super) fn review_dialog(&mut self, ctx: &egui::Context) {
        let current = self.current.clone();
        let Some(form) = &mut self.review else {
            return;
        };
        let answer = current
            .as_deref()
            .and_then(Opened::study)
            .and_then(|record| record.run().find(&form.task, form.attempt).ok());
        let mut close = false;
        let mut submit = false;
        let snapshot = current.as_ref().map(|open| open.entry.id.clone());
        let limit = ctx.content_rect().size();
        let beside = answer.is_some() && limit.x >= 860.;
        let width = if beside {
            (limit.x - 88.).min(1060.)
        } else {
            (limit.x - 80.).min(560.)
        };
        let room = (limit.y - 250.).max(160.);
        egui::Modal::new(review_id())
            .frame(surface(ctx, 22))
            .backdrop_color(backdrop(ctx))
            .show(ctx, |ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing.y = space::S;
                line(ui, 26., |ui| {
                    titled(ui, "Review answer", Topic::HumanReview)
                });
                hint(ui, format!("{} · attempt {}", form.task, form.attempt));
                ui.add_space(6.);
                columns(ui, if beside { 2 } else { 1 }, 40., |ui, i| {
                    // Another answer starts at its first line, also the one to
                    // the same question in another snapshot.
                    egui::ScrollArea::vertical()
                        .id_salt(("review", i, &snapshot, &form.task, form.attempt))
                        .max_height(room)
                        .min_scrolled_height(room)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = space::S;
                            if i == 0 {
                                shell::page_keys(ui);
                            }
                            match answer.filter(|_| beside && i == 0) {
                                Some((task, observation)) => {
                                    follow_focus(ui, |ui| answers::judged(ui, task, observation));
                                }
                                None => {
                                    // Level with the caption beside it.
                                    ui.add_space(if beside { 4. } else { 0. });
                                    // The same form in one column or two.
                                    fixed(ui, Id::unique("verdict"), |ui| {
                                        follow_focus(ui, |ui| verdict_form(ui, form));
                                    });
                                }
                            }
                        });
                });
                if let Some(error) = &form.error {
                    callout(ui, Tone::Bad, error);
                }
                ui.add_space(space::XS);
                let sides = egui::Sides::new().height(CONTROL + 2.);
                sides.shrink_left().wrap().show(
                    ui,
                    |ui| {
                        hint(
                            ui,
                            "Saving creates a new snapshot. The original verdict is preserved.",
                        );
                    },
                    |ui| {
                        submit = primary(ui, "Save review").clicked();
                        close = companion(ui, "Cancel").clicked();
                    },
                );
                help::explains(ui, ui.min_rect(), Topic::HumanReview);
                help::page(ui, ui.min_rect(), Topic::HumanReview);
            });
        if submit {
            self.action = Some(Action::SubmitReview);
        }
        if close {
            self.review = None;
        } else if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            // A key pressed in passing never discards what was written.
            if let Some(form) = self.review.take_if(|form| form.begun()) {
                self.review = Some(ReviewForm {
                    error: Some("Save this review, or choose Cancel to discard it.".into()),
                    ..form
                });
            } else {
                self.review = None;
            }
        }
    }
}

/// The dialog of a review, to tell it from what covers it.
pub(super) fn review_id() -> Id {
    Id::unique("human-review")
}

/// One decision with its evidence for every criterion.
fn verdict_form(ui: &mut Ui, form: &mut ReviewForm) {
    let c = colors(ui);
    field(ui, "Reviewer name", |ui| {
        let name = input(&mut form.name)
            .hint_text("Your name or initials")
            .desired_width(f32::INFINITY);
        if ui.add(name).changed() {
            form.error = None;
        }
    });
    for (i, (rule, mark)) in form.rules.iter().zip(&mut form.marks).enumerate() {
        ui.add_space(space::S);
        ui.label(words(
            format!("{}.  {rule}", i + 1),
            Weight::Medium,
            size::BODY,
            c.ink,
        ));
        ui.push_id(("criterion", i), |ui| {
            let before = mark.pass;
            segmented(
                ui,
                &mut mark.pass,
                &[
                    (Some(false), "Did not pass".into()),
                    (Some(true), "Passed".into()),
                ],
            );
            if mark.pass != before {
                form.error = None;
            }
            let evidence = text_area(&mut mark.evidence, 2).hint_text("Why? Required");
            if ui.add(evidence).changed() {
                form.error = None;
            }
        });
    }
}

fn jump_row(ui: &Ui, rect: egui::Rect, choice: &Choice, on: bool) {
    let c = colors(ui);
    let painter = ui.painter();
    if on {
        painter.rect_filled(rect, 8, c.accent_soft);
    }
    let middle = rect.center().y;
    choice.mark.paint_at(
        painter,
        pos2(rect.left() + 19., middle),
        if on { c.accent } else { c.secondary },
    );
    let room = rect.width() - 60.;
    let small = regular(size::SMALL);
    let (detail, taken) = if let Some(marked) = &choice.marked {
        // A line of an answer starts in a column of its own.
        let taken = room * 0.62;
        let mut job = egui::text::LayoutJob::default();
        let (before, rest) = choice.detail.split_at(marked.start);
        let (words, after) = rest.split_at(marked.len());
        for (text, ink) in [(before, c.muted), (words, c.ink), (after, c.muted)] {
            let format = egui::TextFormat::simple(small.clone(), ink);
            job.append(text, 0., format);
        }
        job.wrap = egui::text::TextWrapping::truncate_at_width(taken);
        (painter.layout_job(job), taken)
    } else {
        let detail = truncated(ui, &choice.detail, small, c.muted, room * 0.7);
        let taken = detail.size().x;
        (detail, taken)
    };
    painter.galley(
        pos2(rect.right() - 12. - taken, middle - detail.size().y / 2.),
        detail,
        c.muted,
    );
    let name = truncated(ui, &choice.name, medium(size::BODY), c.ink, room - taken);
    painter.galley(
        pos2(rect.left() + 38., middle - name.size().y / 2.),
        name,
        c.ink,
    );
}

fn keys(ui: &mut Ui) {
    let combined = |shortcut: &KeyboardShortcut| -> Vec<String> {
        let label = keys_label(ui, shortcut);
        label.split('+').map(str::to_owned).collect()
    };
    let either = |a: &KeyboardShortcut, b: &KeyboardShortcut| {
        [combined(a), vec!["or".into()], combined(b)].concat()
    };
    let words = |text: &str| text.split(' ').map(str::to_owned).collect::<Vec<_>>();
    let command = combined(&JUMP).first().cloned().unwrap_or_default();
    let command = command.trim_end_matches('K');
    let asking = vec![command.to_owned(), "click".into()];
    let groups = [
        (
            "Anywhere",
            vec![
                ("New snapshot", combined(&NEW_SNAPSHOT)),
                ("Search everything", either(&FIND, &JUMP)),
                ("Snapshots", combined(&GO_SNAPSHOTS)),
                ("Benchmarks", combined(&GO_BENCHMARKS)),
                ("Schedule", combined(&GO_SCHEDULE)),
                ("Marketplace", combined(&GO_MARKETPLACE)),
                ("Open a snapshot file", combined(&OPEN_FILE)),
            ],
        ),
        (
            "Reading results",
            vec![
                ("Overview, Answers or the last tab", words("1 2 3")),
                ("Next or previous answer", words("↓ ↑ or J K")),
                ("Move through the answer map", words("← ↑ ↓ → then Enter")),
            ],
        ),
        (
            "Interface",
            vec![
                ("Move between controls", words("Tab then Space")),
                ("Scroll a page", words("PgUp PgDn Home End")),
                (
                    "Text larger, smaller or automatic",
                    words(&format!("{command} + − 0")),
                ),
                (
                    "Text larger or smaller",
                    words(&format!("{command} then wheel")),
                ),
                ("Settings", combined(&SETTINGS)),
                ("Close a panel", words("Esc")),
                ("Show this list", combined(&SHOW_KEYS)),
            ],
        ),
        (
            "Help",
            vec![
                ("Help for the control in use, or the page", words("F1")),
                ("Help for anything on the screen", asking),
            ],
        ),
    ];
    let room = (ui.ctx().content_rect().height() - 170.).max(200.);
    let list = egui::ScrollArea::vertical()
        .id_salt("keys")
        .auto_shrink([false, true])
        .max_height(room)
        .min_scrolled_height(room);
    list.show(ui, |ui| {
        shell::page_keys(ui);
        // Beside the scroll bar, which floats over the content.
        ui.set_max_width(ui.available_width() - 14.);
        ui.spacing_mut().item_spacing.y = 0.;
        for (i, (name, rows)) in groups.iter().enumerate() {
            if i > 0 {
                ui.add_space(10.);
            }
            caption(ui, *name);
            ui.add_space(3.);
            for (action, keys) in rows {
                key_row(ui, action, keys);
            }
        }
    });
}

fn key_row(ui: &mut Ui, action: &str, keys: &[String]) {
    let c = colors(ui);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 29.), Sense::hover());
    let painter = ui.painter();
    let middle = rect.center().y;
    painter.text(
        rect.left_center(),
        Align2::LEFT_CENTER,
        action,
        regular(size::BODY),
        c.ink,
    );
    let mut right = rect.right();
    for key in keys.iter().rev() {
        let plain = matches!(key.as_str(), "or" | "then" | "click");
        let (font, ink) = if plain {
            (regular(size::SMALL), c.muted)
        } else {
            (medium(size::SMALL), c.secondary)
        };
        let text = painter.layout_no_wrap(key.clone(), font, ink);
        let width = if plain {
            text.size().x + 4.
        } else {
            (text.size().x + 12.).max(22.)
        };
        let cap = egui::Rect::from_min_size(pos2(right - width, middle - 10.), vec2(width, 20.));
        if !plain {
            painter.rect(
                cap,
                5,
                c.sunken,
                Stroke::new(1.0_f32, c.line_strong),
                egui::StrokeKind::Inside,
            );
        }
        painter.galley(cap.center() - text.size() / 2., text, ink);
        right = cap.left() - 4.;
    }
}

fn about(ui: &mut Ui) {
    let c = colors(ui);
    ui.horizontal(|ui| {
        charts::logo(ui, 40.);
        ui.add_space(space::XS);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.;
            heading(ui, concat!("Version ", env!("CARGO_PKG_VERSION")));
            hint(ui, "Snapshots are saved on this computer.");
        });
    });
    ui.add_space(space::S);
    ui.label(words(
        "The interface uses Inter, copyright 2016 The Inter Project Authors, under the SIL Open Font License 1.1.",
        Weight::Regular,
        size::BODY,
        c.secondary,
    ));
    help::about(ui, Topic::Tools, |ui| {
        disclosure(ui, "font-license", "Typeface license", |ui| {
            let room = (ui.ctx().content_rect().height() - 340.).clamp(120., 280.);
            egui::ScrollArea::vertical()
                .id_salt("license")
                .max_height(room)
                .min_scrolled_height(room)
                .show(ui, |ui| {
                    shell::page_keys(ui);
                    selectable(ui, |ui| small(ui, INTER_LICENSE));
                });
        });
    });
}
