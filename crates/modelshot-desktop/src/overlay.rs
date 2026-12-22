//! Panels that float above a page: the quick jump list, the shortcut sheet,
//! the about box and the human review form.
use super::*;
use crate::icons::{self, Icon};
use crate::shell::{
    GO_BENCHMARKS, GO_SCHEDULE, GO_SNAPSHOTS, JUMP, NEW_SNAPSHOT, OPEN_FILE, SETTINGS, SHOW_KEYS,
    keys_label,
};
use eframe::egui::{
    self, Align2, Id, Key, KeyboardShortcut, Modifiers, Role, Sense, Stroke, Ui, WidgetInfo, pos2,
    vec2,
};
use modelshot_engine::interface::Theme;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Dialog {
    Keys,
    About,
}

/// The quick jump list. It only navigates, opens saved snapshots and starts
/// the same actions as the menus. It never captures or authorizes anything.
#[derive(Default)]
pub(super) struct Jump {
    query: String,
    index: usize,
}

enum Target {
    Page(Page),
    Act(Action),
    Dialog(Dialog),
    Theme(Theme),
    Benchmark(PathBuf),
    NewBenchmark,
}

struct Choice {
    group: &'static str,
    icon: Icon,
    name: String,
    detail: String,
    target: Target,
}

impl Choice {
    fn new(group: &'static str, icon: Icon, name: &str, target: Target) -> Self {
        Self {
            group,
            icon,
            name: name.into(),
            detail: String::new(),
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

fn backdrop(ctx: &egui::Context) -> egui::Color32 {
    if ctx.global_style().visuals.dark_mode {
        DARK.backdrop
    } else {
        LIGHT.backdrop
    }
}

/// The file dialog paints its path and search fields on a fixed black
/// canvas. Give them the field color of the current theme instead. It also
/// writes the name of the chosen file in the color that marks a selection,
/// which is too pale for text.
pub(super) fn recolor_canvas(ctx: &egui::Context, window: Id) {
    let style = ctx.global_style();
    let canvas = egui::Frame::dark_canvas(&style).fill;
    let field = style.visuals.text_edit_bg_color();
    let pale = style.visuals.selection.bg_fill;
    let ink = style.visuals.selection.stroke.color;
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
                ui.set_width(420.);
                let mut close = false;
                egui::Sides::new().height(CONTROL).show(
                    ui,
                    |ui| {
                        title(
                            ui,
                            match dialog {
                                Dialog::Keys => "Keyboard shortcuts",
                                Dialog::About => "About Modelshot",
                            },
                        );
                    },
                    |ui| close = icon_button(ui, Icon::Close, "Close").clicked(),
                );
                ui.add_space(space::S);
                match dialog {
                    Dialog::Keys => keys(ui),
                    Dialog::About => about(ui),
                }
                close
            });
        if modal.inner || modal.should_close() {
            self.shell.dialog = None;
        }
    }

    fn choices(&self) -> Vec<Choice> {
        const ACTIONS: &str = "Actions";
        let mut found: Vec<Choice> = [
            (Icon::Plus, "New snapshot", Page::New),
            (Icon::Snapshots, "Snapshots", Page::Snapshots),
            (Icon::Compare, "Compare snapshots", Page::Compare),
            (Icon::Benchmarks, "Benchmarks", Page::Library),
            (Icon::Schedule, "Schedule", Page::Schedule),
            (Icon::Settings, "Settings", Page::Settings),
        ]
        .into_iter()
        .map(|(icon, name, page)| Choice::new("Go to", icon, name, Target::Page(page)))
        .collect();
        let now = now_ms().unwrap_or_default();
        found.extend(self.history.entries.iter().rev().map(|entry| Choice {
            detail: format!("{}  ·  {}", editor::asked(entry), ago(entry.time_ms, now)),
            ..Choice::new(
                "Saved snapshots",
                Icon::Sheet,
                model_name(entry),
                Target::Act(Action::Open(entry.path.clone())),
            )
        }));
        found.extend(self.library.saved().iter().map(|saved| Choice {
            detail: saved.detail(),
            ..Choice::new(
                "Your benchmarks",
                Icon::Benchmarks,
                &saved.name,
                Target::Benchmark(saved.path.clone()),
            )
        }));
        let open = Action::Dialog(Picker::Open);
        let import = Action::Dialog(Picker::ImportPack);
        found.push(Choice::new(
            ACTIONS,
            Icon::Plus,
            "New benchmark",
            Target::NewBenchmark,
        ));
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
                ("Keyboard shortcuts", Dialog::Keys),
                ("About Modelshot", Dialog::About),
            ]
            .map(|(name, dialog)| Choice::new(ACTIONS, Icon::Info, name, Target::Dialog(dialog))),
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
        let mut choices = self.choices();
        let Some(jump) = &mut self.shell.jump else {
            return;
        };
        let query = jump.query.to_lowercase();
        choices.retain(|choice| {
            let text = format!("{} {}", choice.name, choice.detail).to_lowercase();
            query.split_whitespace().all(|word| text.contains(word))
        });
        let pressed = |key| ctx.input_mut(|i| i.consume_key(Modifiers::NONE, key));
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
        let mut chosen = pressed(Key::Enter).then_some(jump.index);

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
                        .hint_text("Jump to a page, a snapshot, a benchmark or an action")
                        .font(regular(size::HEADING))
                        .desired_width(f32::INFINITY)
                        .frame(egui::Frame::new().inner_margin(egui::Margin {
                            left: 38,
                            right: 10,
                            top: 9,
                            bottom: 9,
                        })),
                );
                field.request_focus();
                if field.changed() {
                    jump.index = 0;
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
            });
        if modal.should_close() {
            self.shell.jump = None;
        }
        let Some(index) = chosen.filter(|i| *i < choices.len()) else {
            return;
        };
        self.shell.jump = None;
        match choices.swap_remove(index).target {
            Target::Page(page) => self.navigate(page),
            Target::Act(action) => self.action = Some(action),
            Target::Dialog(dialog) => self.shell.dialog = Some(dialog),
            Target::Theme(theme) => self.interface.theme = theme,
            Target::NewBenchmark => self.write_benchmark(),
            Target::Benchmark(path) => {
                self.navigate(Page::Library);
                if let Err(e) = self.import_benchmark(&path) {
                    self.status = Some((e.to_string(), true));
                }
            }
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
        if let Some(timer) = &self.timer {
            let left = self.count.saturating_sub(timer.clock.count());
            facts.push(match left {
                0 => "This ends the schedule and the run it is making.".to_owned(),
                1 => "This ends the schedule. 1 run is left.".to_owned(),
                n => format!("This ends the schedule. {n} runs are left."),
            });
        }
        if self.review.as_ref().is_some_and(ReviewForm::begun) {
            facts.push("Your judgment of an answer is not saved yet.".to_owned());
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
            Closing::Sure => true,
            Closing::Asked(seen) => {
                seen.get_or_insert_with(Instant::now);
                false
            }
        };
        let facts = if sure {
            vec!["The request in progress ends first, so its answer is saved.".to_owned()]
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
                title(
                    ui,
                    if sure {
                        "Closing Modelshot"
                    } else {
                        "Close Modelshot?"
                    },
                );
                for fact in facts {
                    ui.label(words(
                        fact,
                        Weight::Regular,
                        size::BODY,
                        colors(ui).secondary,
                    ));
                }
                ui.add_space(space::XS);
                egui::Sides::new().height(CONTROL + 2.).show(
                    ui,
                    |_| {},
                    |ui| {
                        stay = primary(ui, "Keep it open").clicked();
                        close = !sure && companion(ui, "Close").clicked();
                    },
                );
            });
        if close {
            // A scheduled run in progress is stopped first.
            self.shell.closing = Some(Closing::Sure);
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
        let limit = ctx.content_rect().size();
        let beside = answer.is_some() && limit.x >= 860.;
        let width = if beside {
            (limit.x - 88.).min(1060.)
        } else {
            (limit.x - 80.).min(560.)
        };
        let room = (limit.y - 250.).max(160.);
        egui::Modal::new(Id::unique("human-review"))
            .frame(surface(ctx, 22))
            .backdrop_color(backdrop(ctx))
            .show(ctx, |ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing.y = space::S;
                title(ui, "Review answer");
                hint(ui, format!("{} · attempt {}", form.task, form.attempt));
                ui.add_space(6.);
                columns(ui, if beside { 2 } else { 1 }, 40., |ui, i| {
                    egui::ScrollArea::vertical()
                        .id_salt(("review", i))
                        .max_height(room)
                        .min_scrolled_height(room)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = space::S;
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
    icons::paint_at(
        painter,
        pos2(rect.left() + 19., middle),
        16.,
        choice.icon,
        if on { c.accent } else { c.secondary },
    );
    let room = rect.width() - 60.;
    let small = regular(size::SMALL);
    let detail = truncated(ui, &choice.detail, small, c.muted, room * 0.7);
    let taken = detail.size().x;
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
    let words = |text: &str| text.split(' ').map(str::to_owned).collect::<Vec<_>>();
    let command = combined(&JUMP).first().cloned().unwrap_or_default();
    let command = command.trim_end_matches('K');
    let groups = [
        (
            "Anywhere",
            vec![
                ("New snapshot", combined(&NEW_SNAPSHOT)),
                ("Jump to a page, snapshot or action", combined(&JUMP)),
                ("Snapshots", combined(&GO_SNAPSHOTS)),
                ("Benchmarks", combined(&GO_BENCHMARKS)),
                ("Schedule", combined(&GO_SCHEDULE)),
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
    ];
    let room = (ui.ctx().content_rect().height() - 170.).max(200.);
    let list = egui::ScrollArea::vertical()
        .max_height(room)
        .min_scrolled_height(room);
    list.show(ui, |ui| {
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
        let plain = matches!(key.as_str(), "or" | "then");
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
    disclosure(ui, "font-license", "Typeface license", |ui| {
        let room = (ui.ctx().content_rect().height() - 340.).clamp(120., 280.);
        egui::ScrollArea::vertical()
            .max_height(room)
            .min_scrolled_height(room)
            .show(ui, |ui| selectable(ui, |ui| small(ui, INTER_LICENSE)));
    });
}
