//! The frame around every page: navigation, notices, the running state and
//! keyboard shortcuts. The window is the chrome, and the page is one sheet
//! that stands on it.
use super::*;
use crate::charts::logo;
use crate::guide::{Guide, Shape};
use crate::help;
use crate::icons::{self, Icon};
use crate::overlay::{Dialog, Jump};
use eframe::egui::{
    self, Align, Align2, Color32, Id, Key, KeyboardShortcut, Layout, Margin, Modifiers, Rect,
    Response, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, pos2, vec2,
};

pub(super) const NEW_SNAPSHOT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::N);
pub(super) const OPEN_FILE: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::O);
pub(super) const JUMP: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::K);
pub(super) const GO_SNAPSHOTS: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND, Key::Num1);
pub(super) const GO_BENCHMARKS: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND, Key::Num2);
pub(super) const GO_SCHEDULE: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND, Key::Num3);
pub(super) const SHOW_KEYS: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND, Key::Slash);

/// A shortcut the way menus on this system write it.
pub(super) fn keys_label(ui: &Ui, shortcut: &KeyboardShortcut) -> String {
    ui.ctx().format_shortcut(shortcut).replace("Slash", "/")
}

/// How many recent snapshots the sidebar offers.
const RECENT: usize = 7;

/// Presentation state of the window. Nothing here is saved.
#[derive(Default)]
pub(super) struct Shell {
    pub jump: Option<Jump>,
    pub dialog: Option<Dialog>,
    /// When the run on screen started, for the elapsed time.
    started: Option<Instant>,
    /// The page of the last frame.
    shown: Option<Page>,
    /// How often a form was opened, and the review that follows one.
    pub forms: u32,
    pub reviews: u32,
    pub guide: Guide,
}

impl Shell {
    /// Something floats above the page and owns the keyboard.
    pub fn covers(&self) -> bool {
        self.jump.is_some() || self.dialog.is_some()
    }

    /// A form opens at its first question and a review at its amounts,
    /// wherever the last one was scrolled to. Only Back returns to a place.
    fn arrive(&mut self, page: Page) {
        if self.shown == Some(page) {
            return;
        }
        let back = matches!(self.shown, Some(Page::Confirm { .. }));
        match page {
            Page::Confirm { .. } => self.reviews += 1,
            Page::New | Page::Schedule if !back => self.forms += 1,
            _ => {}
        }
        self.shown = Some(page);
    }
}

/// Scrolling content inside the page, in a centered column.
pub(super) fn scroll_page(
    ui: &mut Ui,
    salt: impl std::hash::Hash + std::fmt::Debug,
    width: f32,
    contents: impl FnOnce(&mut Ui),
) {
    let edges = Edges::column(ui, width);
    scroll_between(ui, salt, edges, contents);
}

/// Scrolling content between two edges. The empty space beside it scrolls
/// it too.
pub(super) fn scroll_between(
    ui: &mut Ui,
    salt: impl std::hash::Hash + std::fmt::Debug,
    edges: Edges,
    contents: impl FnOnce(&mut Ui),
) {
    egui::ScrollArea::vertical()
        .id_salt(("page", salt))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.add_space(18.);
            let mut bounds = ui.available_rect_before_wrap();
            bounds.min.x += edges.left;
            bounds.max.x -= edges.right;
            ui.scope_builder(egui::UiBuilder::new().max_rect(bounds), |ui| {
                ui.set_min_width(bounds.width());
                follow_focus(ui, contents);
            });
            ui.add_space(space::XXL);
        });
}

/// Where the contents of a page bar start and end, measured from the edges of
/// the page. A title shares its line with the column below it, also on a
/// display much wider than that column.
#[derive(Clone, Copy)]
pub(super) struct Edges {
    pub left: f32,
    pub right: f32,
}

impl Edges {
    /// For a page with one centered column.
    pub fn column(ui: &Ui, width: f32) -> Self {
        let room = ui.available_width() - 2. * PAGE_MARGIN;
        let edge = PAGE_MARGIN + inset(room, width);
        Self {
            left: edge,
            right: edge,
        }
    }
}

/// The fixed strip at the top of a page: where you are, and what to do here.
pub(super) fn page_bar(
    ui: &mut Ui,
    edges: Edges,
    left: impl FnOnce(&mut Ui),
    right: impl FnOnce(&mut Ui),
) {
    const PAD: f32 = 11.;
    const HEIGHT: f32 = 34.;
    let c = colors(ui);
    let mut area = ui.available_rect_before_wrap();
    area.min.y += PAD;
    area.max.y = area.min.y + HEIGHT;
    let outer = area.expand2(vec2(0., PAD));
    area.min.x += edges.left;
    area.max.x -= edges.right;
    let mut strip = ui.new_child(egui::UiBuilder::new().max_rect(area).id_salt("page-bar"));
    egui::Sides::new()
        .height(HEIGHT)
        .shrink_left()
        .truncate()
        .show(&mut strip, left, right);
    ui.advance_cursor_after_rect(outer);
    ui.painter().hline(
        ui.max_rect().x_range(),
        outer.bottom() - 0.5,
        Stroke::new(1.0_f32, c.line),
    );
}

/// The same strip on a page that was opened from another one, whose `name` has
/// a section in the manual. True when the way back was taken.
pub(super) fn page_bar_back(
    ui: &mut Ui,
    edges: Edges,
    (name, topic): (&str, Topic),
    right: impl FnOnce(&mut Ui),
) -> bool {
    let mut back = false;
    // Set out by its own padding, so the label lines up with the content.
    let edges = Edges {
        left: edges.left - 9.,
        ..edges
    };
    page_bar(
        ui,
        edges,
        |ui| {
            back = Push::new(Look::Quiet, "Back")
                .icon(Icon::Back)
                .show(ui)
                .about(ui, topic)
                .clicked();
            titled(ui, name, topic);
        },
        right,
    );
    back
}

/// The height of the two lines at the bottom of the sidebar.
const FOOT: f32 = 66.;

/// One line of the sidebar.
struct Item<'a> {
    icon: Icon,
    text: &'a str,
    selected: bool,
    rail: bool,
    /// A short note at the right: a shortcut, a time or a state.
    note: Option<(&'a str, Color32)>,
    marked: bool,
}

impl Item<'_> {
    fn show(self, ui: &mut Ui) -> Response {
        let c = colors(ui);
        let width = ui.available_width();
        let (rect, response) = ui.allocate_exact_size(vec2(width, 31.), Sense::click());
        let enabled = ui.is_enabled();
        response
            .widget_info(|| WidgetInfo::selected(Role::Button, enabled, self.selected, self.text));
        if ui.is_rect_visible(rect) {
            let near = hover_fade(ui, &response);
            let painter = ui.painter();
            if self.selected {
                painter.rect(
                    rect,
                    RADIUS,
                    c.raised,
                    Stroke::new(1.0_f32, c.line),
                    StrokeKind::Inside,
                );
            } else {
                painter.rect_filled(rect, RADIUS, c.pressed.gamma_multiply(near));
            }
            if response.has_focus() {
                focus_ring(painter, rect, RADIUS, c);
            }
            let middle = rect.center().y;
            let center = if self.rail {
                rect.center()
            } else {
                pos2(rect.left() + 18., middle)
            };
            let tint = if self.selected || self.marked {
                c.accent
            } else {
                c.secondary
            };
            icons::paint_at(painter, center, 16., self.icon, tint);
            if self.rail {
                if self.marked && self.note.is_some() {
                    painter.circle_filled(center + vec2(9., -8.), 3.5, c.accent);
                }
            } else {
                let mut room = width - 44.;
                if let Some((note, ink)) = self.note {
                    let galley = painter.layout_no_wrap(note.to_owned(), regular(size::TINY), ink);
                    room -= galley.size().x + 8.;
                    painter.galley(
                        pos2(
                            rect.right() - 10. - galley.size().x,
                            middle - galley.size().y / 2.,
                        ),
                        galley,
                        ink,
                    );
                }
                let ink = if self.selected { c.ink } else { c.secondary };
                let galley = truncated(ui, self.text, medium(size::BODY), ink, room);
                painter.galley(
                    pos2(rect.left() + 35., middle - galley.size().y / 2.),
                    galley,
                    ink,
                );
            }
        }
        if self.rail {
            response.on_hover_text(self.text)
        } else {
            response
        }
    }
}

/// A time in the width of three letters, for the sidebar.
fn brief(ms: u64, now: u64) -> String {
    let minutes = now.saturating_sub(ms) / 60_000;
    match minutes {
        0 => "now".into(),
        1..=59 => format!("{minutes}m"),
        60..=1439 => format!("{}h", minutes / 60),
        1440..=525_599 => format!("{}d", minutes / 1440),
        _ => format!("{}y", minutes / 525_600),
    }
}

impl App {
    pub(super) fn navigate(&mut self, page: Page) {
        self.status = None;
        if page == Page::Library && self.page == page {
            // Choosing the open section again leaves a preview, like Back.
            // An unfinished draft stays.
            self.library.review = None;
        }
        self.page = page;
        self.shell.guide.leave_book();
        self.restore_draft();
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let pressed = |shortcut: &KeyboardShortcut| ctx.input_mut(|i| i.consume_shortcut(shortcut));
        if pressed(&NEW_SNAPSHOT) {
            self.navigate(Page::New);
        } else if pressed(&OPEN_FILE) {
            self.action = Some(Action::Dialog(Picker::Open));
        } else if pressed(&JUMP) {
            self.shell.jump = Some(Jump::default());
        } else if pressed(&SHOW_KEYS) {
            self.shell.dialog = Some(Dialog::Keys);
        } else if pressed(&GO_SNAPSHOTS) {
            self.navigate(Page::Snapshots);
        } else if pressed(&GO_BENCHMARKS) {
            self.navigate(Page::Library);
        } else if pressed(&GO_SCHEDULE) {
            self.navigate(Page::Schedule);
        }
    }

    /// While a run is `blocked`ing the rest, the manual can still be read.
    fn sidebar(&mut self, ui: &mut Ui, rail: bool, blocked: bool) {
        let c = colors(ui);
        ui.spacing_mut().item_spacing.y = 2.;
        ui.add_enabled_ui(!blocked, |ui| self.places(ui, rail));
        // The last two stay at the bottom, whatever is above.
        ui.add_space((ui.available_height() - FOOT).max(0.));
        let manual = Item {
            icon: Icon::Manual,
            text: "Manual",
            selected: self.shell.guide.is_book(),
            rail,
            note: Some(("F1", c.muted)),
            marked: false,
        }
        .show(ui)
        .about(ui, Topic::Asking);
        let tip = "Every option explained. F1 opens the page about where you are.";
        let manual = if rail {
            manual
        } else {
            manual.on_hover_text(tip)
        };
        if manual.clicked() {
            if blocked {
                // There is no room for a book beside the answers coming in.
                self.shell.guide.toggle_beside();
            } else {
                self.shell.guide.toggle_book();
            }
        }
        let tools = Item {
            icon: Icon::Tools,
            text: "Tools",
            selected: false,
            rail,
            note: None,
            marked: false,
        };
        let tools = ui.add_enabled_ui(!blocked, |ui| tools.show(ui)).inner;
        self.tools(&tools.about(ui, Topic::Tools));
    }

    /// The way to every page and to the latest snapshots.
    fn places(&mut self, ui: &mut Ui, rail: bool) {
        let c = colors(ui);
        let key = keys_label;
        ui.horizontal(|ui| {
            ui.add_space(if rail { 7. } else { 5. });
            logo(ui, 26.);
            if !rail {
                ui.add_space(1.);
                ui.label(words("Modelshot", Weight::Semibold, size::HEADING, c.ink));
            }
        });
        ui.add_space(space::L);

        // The persistent way to start the main task, from any screen.
        let new = if rail {
            let (rect, response) =
                ui.allocate_exact_size(vec2(ui.available_width(), 34.), Sense::click());
            response.widget_info(|| WidgetInfo::labeled(Role::Button, true, "New snapshot"));
            let near = hover_fade(ui, &response);
            ui.painter().rect(
                rect,
                RADIUS,
                c.raised.lerp_to_gamma(c.hover, near),
                Stroke::new(1.0_f32, c.line_strong),
                StrokeKind::Inside,
            );
            if response.has_focus() {
                focus_ring(ui.painter(), rect, RADIUS, c);
            }
            icons::paint_at(ui.painter(), rect.center(), 16., Icon::Plus, c.accent);
            response
        } else {
            Push::new(Look::Secondary, "New snapshot")
                .icon(Icon::Plus)
                .height(34.)
                .width(ui.available_width())
                .show(ui)
        };
        if new
            .about(ui, Topic::NewSnapshot)
            .on_hover_text(format!("New snapshot  ({})", key(ui, &NEW_SNAPSHOT)))
            .clicked()
        {
            self.navigate(Page::New);
        }
        ui.add_space(space::M);

        let jump = key(ui, &JUMP);
        let search = Item {
            icon: Icon::Search,
            text: "Jump to…",
            selected: false,
            rail,
            note: Some((&jump, c.muted)),
            marked: false,
        };
        if search.show(ui).about(ui, Topic::Jump).clicked() {
            self.shell.jump = Some(Jump::default());
        }
        let reading = self.shell.guide.is_book();
        for (icon, name, page, shortcut, topic) in [
            (
                Icon::Snapshots,
                "Snapshots",
                Page::Snapshots,
                &GO_SNAPSHOTS,
                Topic::Snapshots,
            ),
            (
                Icon::Benchmarks,
                "Benchmarks",
                Page::Library,
                &GO_BENCHMARKS,
                Topic::Benchmarks,
            ),
            (
                Icon::Schedule,
                "Schedule",
                Page::Schedule,
                &GO_SCHEDULE,
                Topic::Schedule,
            ),
        ] {
            let active = page == Page::Schedule && self.timer.is_some();
            let item = Item {
                icon,
                text: name,
                selected: !reading
                    && (self.page == page
                        || page == Page::Schedule
                            && self.page == (Page::Confirm { schedule: true })),
                rail,
                note: active.then_some(("Active", c.accent)),
                marked: active,
            }
            .show(ui)
            .about(ui, topic);
            let tip = format!("{name}  ({})", key(ui, shortcut));
            if (if rail { item } else { item.on_hover_text(tip) }).clicked() {
                self.navigate(page);
            }
        }
        // Keep the menu at the bottom, and give the list the room between.
        let room = ui.available_height() - FOOT - 7.;
        if room > 60. {
            ui.allocate_ui(vec2(ui.available_width(), room), |ui| {
                self.recent(ui, rail, room);
            });
        }
    }

    /// The open snapshot and the latest saved ones, one click away.
    fn recent(&mut self, ui: &mut Ui, rail: bool, room: f32) {
        let c = colors(ui);
        let now = now_ms().unwrap_or_default();
        let fits = ((room - 44.) / 33.).max(0.) as usize;
        let mut entries: Vec<&Entry> = self.history.entries.iter().rev().take(RECENT).collect();
        let current = self.current.clone();
        if let Some(open) = &current
            && !entries.iter().any(|e| e.id == open.entry.id)
        {
            entries.insert(0, &open.entry);
        }
        entries.truncate(if rail { 0 } else { fits.min(RECENT) });
        if rail && let Some(open) = &current {
            entries.push(&open.entry);
        }
        if entries.is_empty() {
            return;
        }
        ui.add_space(space::L);
        if !rail {
            ui.horizontal(|ui| {
                ui.add_space(10.);
                ui.label(words("Recent", Weight::Medium, size::TINY, c.muted));
            });
        }
        let baseline = self.baseline.as_ref().map(|b| b.entry.id.as_str());
        let reading =
            matches!(self.page, Page::Inspect | Page::Compare) && !self.shell.guide.is_book();
        let mut opened = None;
        for entry in entries {
            let is_open = current.as_ref().is_some_and(|o| o.entry.id == entry.id);
            let pinned = baseline == Some(entry.id.as_str());
            let age = brief(entry.time_ms, now);
            let item = Item {
                icon: if pinned {
                    Icon::BaselineSet
                } else {
                    Icon::Sheet
                },
                text: &entry.model,
                selected: is_open && reading,
                rail,
                note: Some((&age, c.muted)),
                marked: false,
            };
            let role = if pinned { "\nBaseline" } else { "" };
            if item
                .show(ui)
                .about(ui, Topic::Snapshots)
                .on_hover_text(format!(
                    "{}\n{} · {}{role}",
                    entry.model,
                    provider_name(&entry.provider),
                    when(entry.time_ms)
                ))
                .clicked()
            {
                opened = Some((is_open, entry.path.clone()));
            }
        }
        match opened {
            Some((true, _)) => self.navigate(if self.comparison.is_some() {
                Page::Compare
            } else {
                Page::Inspect
            }),
            Some((false, path)) => self.action = Some(Action::Open(path)),
            None => {}
        }
    }

    fn tools(&mut self, button: &Response) {
        egui::Popup::menu(button).show(|ui| {
            let c = colors(ui);
            ui.set_width(236.);
            ui.spacing_mut().item_spacing.y = 1.;
            let open = keys_label(ui, &OPEN_FILE);
            if menu_item(ui, "Open snapshot…", &open)
                .about(ui, Topic::OpenFile)
                .clicked()
            {
                ui.close();
                self.action = Some(Action::Dialog(Picker::Open));
            }
            if menu_item(ui, "Run offline example", "")
                .about(ui, Topic::Welcome)
                .clicked()
            {
                ui.close();
                self.action = Some(Action::Demo);
            }
            if menu_item(ui, "Rebuild index", "")
                .about(ui, Topic::RebuildIndex)
                .on_hover_text("Read every snapshot file again and rebuild the history list.")
                .clicked()
            {
                ui.close();
                self.action = Some(Action::Refresh);
            }
            let separate = |ui: &mut Ui| {
                ui.add_space(5.);
                divider(ui);
                ui.add_space(5.);
            };
            separate(ui);
            line(ui, 24., |ui| {
                ui.add_space(10.);
                ui.label(words("Appearance", Weight::Medium, size::TINY, c.muted));
                help::sign(ui, Topic::Appearance);
            });
            let mut theme = ui.ctx().options(|o| o.theme_preference);
            let before = theme;
            let themes = ui.horizontal(|ui| {
                ui.add_space(space::S);
                segmented(
                    ui,
                    &mut theme,
                    &[
                        (egui::ThemePreference::System, "System".into()),
                        (egui::ThemePreference::Light, "Light".into()),
                        (egui::ThemePreference::Dark, "Dark".into()),
                    ],
                );
            });
            themes.response.about(ui, Topic::Appearance);
            if theme != before {
                ui.ctx().set_theme(theme);
            }
            ui.add_space(3.);
            separate(ui);
            let keys = keys_label(ui, &SHOW_KEYS);
            if menu_item(ui, "Keyboard shortcuts", &keys)
                .about(ui, Topic::Keys)
                .clicked()
            {
                ui.close();
                self.shell.dialog = Some(Dialog::Keys);
            }
            if menu_item(ui, "About Modelshot", "")
                .about(ui, Topic::Tools)
                .clicked()
            {
                ui.close();
                self.shell.dialog = Some(Dialog::About);
            }
            help::page(ui, ui.min_rect(), Topic::Tools);
        });
    }

    pub fn display(&mut self, root: &mut Ui) {
        let ctx = root.ctx().clone();
        let c = colors(root);
        // While a capture runs the worker owns the reviewed plan, so the
        // rest of the application waits. Scheduled runs stay in the background.
        let blocked = self.job.as_ref().is_some_and(|job| !job.scheduled);
        self.guide_keys(&ctx);
        let window = ctx.content_rect().width();
        let guide = self.guide_shape(window);
        let floats = matches!(guide, Shape::Floating(_));
        let covered = self.shell.covers() || floats;
        if !blocked && self.review.is_none() && self.picker.is_none() && !covered {
            self.shortcuts(&ctx);
        }
        // Beside the manual the page needs the room of the sidebar more.
        let docked = match guide {
            Shape::Docked(width) => width + SHEET_MARGIN,
            _ => 0.,
        };
        let rail = window - docked < RAIL_BELOW;
        egui::Panel::left("navigation")
            .exact_size(if rail { RAIL_WIDTH } else { SIDEBAR_WIDTH })
            .resizable(false)
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(c.chrome)
                    .inner_margin(Margin::symmetric(10, 14)),
            )
            .show(root, |ui| {
                help::page(ui, ui.max_rect(), Topic::Window);
                self.sidebar(ui, rail, blocked);
            });
        if let Shape::Docked(width) = guide {
            self.guide_beside(root, width);
        }
        let mut sheet = Rect::NOTHING;
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(c.chrome))
            .show(root, |ui| {
                sheet = ui.max_rect();
                sheet.min.y += SHEET_MARGIN;
                sheet.max -= vec2(SHEET_MARGIN, SHEET_MARGIN);
                ui.painter().rect(
                    sheet,
                    RADIUS_LARGE,
                    c.sheet,
                    Stroke::new(1.0_f32, c.line),
                    StrokeKind::Inside,
                );
                let inside = sheet.shrink(1.);
                ui.scope_builder(egui::UiBuilder::new().max_rect(inside), |ui| {
                    ui.set_clip_rect(inside.intersect(ui.clip_rect()));
                    ui.spacing_mut().item_spacing.y = 0.;
                    ui.scope(|ui| {
                        ui.spacing_mut().item_spacing.y = space::S;
                        self.notices(ui);
                    });
                    if guide == Shape::Book {
                        ui.scope(|ui| self.guide_book(ui));
                    } else {
                        ui.scope(|ui| self.page(ui, blocked));
                    }
                });
            });
        self.toast(&ctx, sheet);
        self.review_dialog(&ctx);
        self.overlays(&ctx);
        match guide {
            // The file dialog lies below what floats, so the manual waits.
            Shape::Floating(width) if self.picker.is_none() => self.guide_over(&ctx, width),
            Shape::Closed => help::reading(&ctx, None),
            _ => {}
        }
    }

    fn page(&mut self, ui: &mut Ui, blocked: bool) {
        ui.spacing_mut().item_spacing.y = 0.;
        if blocked {
            self.running(ui);
            return;
        }
        self.shell.started = None;
        self.shell.arrive(self.page);
        help::page(ui, ui.max_rect(), self.subject());
        match self.page {
            Page::Snapshots => self.snapshots(ui),
            Page::New => self.editor_page(ui, false),
            Page::Schedule => self.editor_page(ui, true),
            Page::Confirm { schedule } => self.confirm_page(ui, schedule),
            Page::Library => self.library_page(ui),
            Page::Inspect | Page::Compare => self.results(ui),
        }
    }

    /// The section about the page as a whole.
    fn subject(&self) -> Topic {
        match self.page {
            Page::Snapshots if self.history.entries.is_empty() => Topic::Welcome,
            Page::Snapshots => Topic::Snapshots,
            Page::New if self.editor.paired => Topic::Recheck,
            Page::New => Topic::NewSnapshot,
            Page::Schedule if self.timer.is_some() => Topic::ActiveSchedule,
            Page::Schedule => Topic::Schedule,
            Page::Confirm { .. } => Topic::Review,
            Page::Library => self.library.subject(),
            Page::Inspect | Page::Compare if self.current.is_some() => match self.reading.tab {
                results::Tab::Answers => Topic::Answers,
                _ if self.page == Page::Compare && self.comparison.is_none() => Topic::Compare,
                results::Tab::Overview => Topic::Results,
                results::Tab::Details if self.page == Page::Compare => Topic::TaskGroups,
                results::Tab::Details => Topic::Record,
            },
            Page::Compare => Topic::Compare,
            Page::Inspect => Topic::Results,
        }
    }

    /// Problems and background work, above the page so they stay in view.
    fn notices(&mut self, ui: &mut Ui) {
        let error = self.status.as_ref().is_some_and(|(_, error)| *error);
        let scheduled = self.job.as_ref().is_some_and(|job| job.scheduled);
        if !self.preferences_issue && !error && !scheduled {
            return;
        }
        egui::Frame::new()
            .inner_margin(Margin {
                left: 14,
                right: 14,
                top: 12,
                bottom: 2,
            })
            .show(ui, |ui| {
                if self.preferences_issue {
                    let idle = self.job.is_none() && self.timer.is_none();
                    let note = "Could not read preferences.json. Started with offline defaults.";
                    let reset = |ui: &mut Ui| {
                        ui.horizontal(|ui| {
                            let reset = ui.add_enabled_ui(idle, |ui| {
                                secondary(ui, "Keep old file and reset defaults").clicked()
                            });
                            if reset.inner {
                                self.action = Some(Action::ResetDefaults);
                            }
                            help::sign(ui, Topic::Preferences);
                        });
                    };
                    help::about(ui, Topic::Preferences, |ui| {
                        callout_with(ui, Tone::Warn, note, reset);
                    });
                }
                if error && let Some((text, _)) = &self.status {
                    // A partial baseline is a caution, not a failure.
                    let tone = if text.starts_with("PARTIAL") {
                        Tone::Warn
                    } else {
                        Tone::Bad
                    };
                    if message(ui, tone, text) {
                        self.status = None;
                    }
                }
                if let Some(job) = &self.job
                    && job.scheduled
                {
                    let c = colors(ui);
                    let background = egui::Frame::new()
                        .fill(c.sunken)
                        .corner_radius(9)
                        .inner_margin(Margin::symmetric(12, 7))
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.add(egui::Spinner::new().size(15.).color(c.accent));
                                ui.label(format!(
                                    "Scheduled recheck, answer {} of {}",
                                    job.progress, job.total
                                ));
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if secondary(ui, "Stop after request").clicked() {
                                        self.action = Some(Action::Stop);
                                    }
                                });
                            });
                        });
                    background.response.about(ui, Topic::ActiveSchedule);
                }
            });
    }

    /// Confirmations float over a corner instead of moving the page. They
    /// stay until dismissed or until the next action, so none is missed.
    fn toast(&mut self, ctx: &egui::Context, sheet: Rect) {
        let Some((text, false)) = &self.status else {
            return;
        };
        let mut close = false;
        egui::Area::new(Id::unique("toast"))
            .order(egui::Order::Foreground)
            .pivot(Align2::RIGHT_BOTTOM)
            .fixed_pos(sheet.max - vec2(16., 16.))
            .show(ctx, |ui| {
                let c = colors(ui);
                egui::Frame::new()
                    .fill(c.raised)
                    .stroke(Stroke::new(1.0_f32, c.line_strong))
                    .corner_radius(RADIUS_LARGE)
                    .shadow(ui.visuals().popup_shadow)
                    .inner_margin(Margin {
                        left: 14,
                        right: 6,
                        top: 6,
                        bottom: 6,
                    })
                    .show(ui, |ui| {
                        let font = regular(size::BODY);
                        let limit = 380_f32.min(sheet.width() - 120.);
                        let galley = ui.painter().layout(text.clone(), font, c.ink, limit);
                        ui.horizontal_top(|ui| {
                            ui.vertical(|ui| {
                                ui.add_space(7.);
                                icons::icon(ui, Icon::Info, 16., c.accent);
                            });
                            ui.vertical(|ui| {
                                ui.set_width(galley.size().x.max(60.));
                                ui.add_space(7.);
                                selectable(ui, |ui| ui.label(galley));
                                ui.add_space(7.);
                            });
                            close = icon_button(ui, Icon::Close, "Dismiss")
                                .about(ui, Topic::Window)
                                .clicked();
                        });
                    });
            });
        if close {
            self.status = None;
        }
    }

    /// A capture in progress replaces the page, so its state is unmistakable.
    fn running(&mut self, ui: &mut Ui) {
        let Some(job) = &self.job else {
            return;
        };
        let c = colors(ui);
        let started = *self.shell.started.get_or_insert_with(Instant::now);
        let (done, total) = (job.progress, job.total);
        ui.spacing_mut().item_spacing.y = space::S;
        ui.add_space((ui.available_height() * 0.2).max(20.));
        help::page(ui, ui.max_rect(), Topic::Running);
        ui.vertical_centered(|ui| {
            ui.set_max_width(520_f32.min(ui.available_width() - 2. * space::L));
            ui.label(words(
                editor::provider_label(self.editor.provider),
                Weight::Medium,
                size::BODY,
                c.muted,
            ));
            ui.add(
                egui::Label::new(words(
                    &self.editor.name,
                    Weight::Display,
                    size::HEADLINE,
                    c.ink,
                ))
                .truncate(),
            );
            ui.add_space(space::M);
            progress_grid(ui, done, total);
            ui.add_space(space::S);
            ui.label(words(
                format!("Answer {} of {total}", (done + 1).min(total.max(1))),
                Weight::Semibold,
                size::TITLE,
                c.ink,
            ));
            let seconds = started.elapsed().as_secs();
            small(
                ui,
                format!("{}:{:02} elapsed", seconds / 60, seconds % 60),
            );
            ui.add_space(space::M);
            if companion(ui, "Stop after request")
                .about(ui, Topic::Running)
                .clicked()
            {
                self.action = Some(Action::Stop);
            }
            ui.scope(|ui| {
                ui.set_max_width(400_f32.min(ui.available_width()));
                hint(
                    ui,
                    "Stopping cancels the remaining requests. A request already in flight may still finish and can incur a charge.",
                );
            });
        });
    }
}

/// A banner with its own close button. True when it was dismissed.
fn message(ui: &mut Ui, tone: Tone, text: &str) -> bool {
    let c = colors(ui);
    let mut close = false;
    egui::Frame::new()
        .fill(tone.soft(c))
        .corner_radius(9)
        .inner_margin(Margin {
            left: 12,
            right: 5,
            top: 5,
            bottom: 5,
        })
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.add_space(7.);
                    icons::icon(ui, tone_icon(tone), 16., tone.ink(c));
                });
                let room = (ui.available_width() - 44.).max(80.);
                ui.allocate_ui_with_layout(vec2(room, 0.), Layout::top_down(Align::Min), |ui| {
                    ui.set_width(room);
                    ui.add_space(7.);
                    selectable(ui, |ui| {
                        ui.label(words(text, Weight::Regular, size::BODY, c.ink));
                    });
                    ui.add_space(5.);
                });
                close = icon_button(ui, Icon::Close, "Dismiss")
                    .about(ui, Topic::Window)
                    .clicked();
            });
        });
    close
}

/// One cell per planned answer, filled as they arrive. It shows both the
/// share done and the size of the run without promising a finish time.
fn progress_grid(ui: &mut Ui, done: usize, total: usize) {
    let c = colors(ui);
    let width = 420_f32.min(ui.available_width());
    let (side, gap, most) = match total {
        0..=24 => (22., 5., 15),
        25..=80 => (13., 3., usize::MAX),
        81..=240 => (11., 3., usize::MAX),
        _ => (7., 2., usize::MAX),
    };
    let fits = ((width + gap) / (side + gap)) as usize;
    let columns = whole_lines(total, fits.min(most));
    let rows = total.div_ceil(columns).max(1);
    let extent = |n: usize| n as f32 * (side + gap) - gap;
    let (rect, response) =
        ui.allocate_exact_size(vec2(extent(columns), extent(rows)), Sense::hover());
    response.widget_info(|| {
        WidgetInfo::labeled(
            Role::ProgressIndicator,
            true,
            format!("{done} of {total} answers"),
        )
    });
    let pulse = if ui.style().animation_time > 0. {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(40));
        let time = ui.input(|i| i.time);
        0.45 + 0.35 * ((time * 3.2).sin() as f32)
    } else {
        0.6
    };
    for i in 0..total {
        let at = vec2(
            (i % columns) as f32 * (side + gap),
            (i / columns) as f32 * (side + gap),
        );
        let cell = Rect::from_min_size(rect.min + at, vec2(side, side));
        let color = if i < done {
            c.accent
        } else if i == done {
            c.pressed.lerp_to_gamma(c.accent, pulse)
        } else {
            c.pressed
        };
        ui.painter()
            .rect_filled(cell, (side * 0.26).round() as u8, color);
    }
}
