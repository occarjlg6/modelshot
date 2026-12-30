//! The frame around every page: navigation, notices, the running state and
//! keyboard shortcuts. The window is the chrome, and the page is one sheet
//! that stands on it.
use super::*;
use crate::book::{Book, Shape};
use crate::charts::logo;
use crate::help;
use crate::icons::{self, Icon};
use crate::overlay::{Dialog, Jump};
use crate::visits::Way;
use eframe::egui::{
    self, Align, Align2, Color32, Id, Key, KeyboardShortcut, Layout, Margin, Modifiers, Rect,
    Response, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, pos2, vec2,
};
use modelshot_engine::interface::{Navigation, Sidebar};
use std::collections::BTreeSet;

/// The key that opens the manual, as it is written beside its name.
pub(super) const HELP_KEY: &str = same!("F1");
pub(super) const NEW_SNAPSHOT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::N);
pub(super) const OPEN_FILE: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::O);
pub(super) const JUMP: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::K);
/// The key that other programs use for a search opens the same list.
pub(super) const FIND: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::F);
pub(super) const GO_HOME: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Num1);
pub(super) const GO_SNAPSHOTS: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND, Key::Num2);
pub(super) const GO_BENCHMARKS: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND, Key::Num3);
pub(super) const GO_SCHEDULE: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND, Key::Num4);
pub(super) const GO_MARKETPLACE: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND, Key::Num5);
pub(super) const SHOW_KEYS: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND, Key::Slash);
pub(super) const SETTINGS: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Comma);
pub(super) const TOGGLE_SIDEBAR: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND, Key::B);

/// A shortcut the way menus on this system write it.
pub(super) fn keys_label(ui: &Ui, shortcut: &KeyboardShortcut) -> String {
    ui.ctx()
        .format_shortcut(shortcut)
        .replace(same!("Slash"), "/")
        .replace(same!("Comma"), ",")
        .replace(same!("Left"), "←")
        .replace(same!("Right"), "→")
        // How a Mac names them.
        .replace('⏴', "←")
        .replace('⏵', "→")
        .replace(same!("Ctrl"), t!("Ctrl" as key))
}

/// The key of most shortcuts as this system names it, which is Ctrl but on a
/// Mac.
pub(super) fn command_key(ui: &Ui) -> String {
    let key = ui.ctx().format_modifiers(Modifiers::COMMAND);
    key.replace(same!("Ctrl"), t!("Ctrl" as key))
}

/// What has to change before the sidebar has room for its names.
const TOO_NARROW: &str = mark!("Widen the window or reduce the text size to expand the sidebar.");
const BESIDE_MANUAL: &str = mark!("Close the manual to expand the sidebar.");

/// Whether a shortcut was pressed. Held down, it still counts once, also when
/// a slow frame brings the press together with its repeats.
pub(super) fn pressed_once(ctx: &egui::Context, shortcut: &KeyboardShortcut) -> bool {
    ctx.input_mut(|i| {
        let first = i.events.iter().any(|event| {
            matches!(event, egui::Event::Key { key, pressed: true, repeat: false, modifiers, .. }
                if *key == shortcut.logical_key && modifiers.matches_logically(shortcut.modifiers))
        });
        i.consume_shortcut(shortcut) && first
    })
}

/// How many recent snapshots the sidebar offers.
const RECENT: usize = 7;

/// How long a question has to be on the screen before the same request again
/// can be its answer. The second half of a double click comes sooner, and so
/// does the first repeat of a key that is held down.
pub(super) const READ: Duration = Duration::from_millis(2500);

/// The question whether to close the window.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Closing {
    /// It is asked, on the screen since then.
    Asked(Option<Instant>),
    /// The answer was yes. A request in progress may still have to end.
    Sure,
    /// Not even for that. The answers before it are in the checkpoint.
    Now,
}

/// Presentation state of the window. Nothing here is saved.
#[derive(Default)]
pub(super) struct Shell {
    pub jump: Option<Jump>,
    pub dialog: Option<Dialog>,
    pub tour: Option<guide::Tour>,
    pub closing: Option<Closing>,
    /// The page of a schedule offers its choice of snapshots again.
    pub choosing: bool,
    /// The file that a message is about, and that message.
    pub written: Option<(String, PathBuf)>,
    /// The last message above the page that is a caution, not a failure.
    pub caution: Option<&'static str>,
    /// When the run on screen started, for the elapsed time.
    started: Option<Instant>,
    /// The page of the last frame.
    shown: Option<Page>,
    /// What a window smaller than a page shows a part of, and how often that
    /// changed.
    pub part: Option<Part>,
    pub parts: u32,
    /// How often it changed. Nothing scrolls where something else was left.
    changes: u32,
    /// Who has the cursor on the page, and in a review over it.
    page_cursor: Cursor,
    trail: Trail,
    /// The one of the page, while something covers it.
    under: Trail,
    /// The control that got the cursor back for one frame, to go on from it.
    from: Option<Id>,
    /// What covered the page in the frame before.
    above: Above,
    form_cursor: Cursor,
    /// The field that had the cursor in a form of the saved entries, while the
    /// question before closing takes its place.
    pub behind: Option<Option<Id>>,
    /// Frames until the cursor has left a list that closed.
    listed: u8,
    /// The title of a comparison, which opens the choice of its snapshots.
    pub title: Option<Id>,
    /// Whether the open snapshot was last read by itself, and not compared.
    pub alone: bool,
    /// The opening of the form on screen, and of the review that follows one.
    pub forms: u32,
    pub reviews: u32,
    /// How often a form was opened.
    opened: u32,
    pub book: Book,
}

/// The search, a dialog and the question before closing.
type Above = (bool, Option<Dialog>, bool);

/// Where Tab goes on when nothing has the cursor.
#[derive(Clone, Default)]
struct Trail {
    /// The last control that had it.
    left: Option<Id>,
    /// The page of that control and what came before it there, the nearest one
    /// first. A press can put something else in the place of a button.
    before: Option<(Page, Vec<Id>)>,
}

/// The control with the cursor, and whether something covers it since then.
#[derive(Default)]
struct Cursor {
    at: Option<(Page, Id)>,
    covered: bool,
}

impl Cursor {
    /// Give the cursor back once nothing covers the control any more. The key
    /// that uncovered it must not press the control that comes back. If a
    /// choice took the control away, the `heir` gets the cursor.
    fn follow(&mut self, ctx: &egui::Context, page: Page, covered: bool, heir: Option<Id>) {
        let held = ctx.input(|i| i.key_down(Key::Enter) || i.key_down(Key::Space));
        let before = self.covered;
        self.covered = covered || before && held;
        if self.covered {
            return;
        }
        let focused = ctx.memory(|m| m.focused());
        if before
            && focused.is_none()
            && let Some((shown, id)) = self.at
            && shown == page
        {
            let there = |id: &Id| ctx.read_response(*id).is_some();
            let to = Some(id).filter(there).or(heir).unwrap_or(id);
            ctx.memory_mut(|m| m.request_focus(to));
            return;
        }
        self.at = focused.map(|id| (page, id));
    }
}

/// What fills the window: the page, whether a run or the manual has taken its
/// place, and which of its contents is on screen.
pub(super) type Part = (Page, bool, bool, Option<Id>);

/// Where the contents of a page leave their name for `Part`.
fn contents_id() -> Id {
    Id::unique("page contents")
}

/// The last few controls that Tab reaches before this one, the nearest first.
fn controls_before(ctx: &egui::Context, id: Id) -> Vec<Id> {
    let Some(layer) = ctx.read_response(id).map(|r| r.layer_id) else {
        return Vec::new();
    };
    ctx.viewport(|v| {
        let all = v.prev_pass.widgets.get_layer(layer);
        let all = all.filter(|w| w.enabled && w.sense.is_focusable());
        let all: Vec<Id> = all.map(|w| w.id).collect();
        let at = all.iter().position(|other| *other == id).unwrap_or(0);
        all[..at].iter().rev().take(12).copied().collect()
    })
}

impl Shell {
    /// The control where Tab goes on when nothing has the cursor.
    pub fn left(&self) -> Option<Id> {
        self.trail.left
    }

    /// The same for the page, while the search or a dialog covers it.
    pub fn left_under(&self) -> Option<Id> {
        self.under.left
    }

    /// Without a control Tab starts from the top.
    pub fn go_on_from(&mut self, left: Option<Id>) {
        self.trail = Trail { left, before: None };
        // The page under a dialog goes on where it was. The search is already
        // closing when it opens the manual.
        if let (_, None, false) = self.above {
            self.under = self.trail.clone();
        }
    }

    /// Something floats above the page and owns the keyboard.
    pub fn covers(&self) -> bool {
        self.jump.is_some()
            || self.dialog.is_some()
            || self.tour.is_some()
            || self.closing.is_some()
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
            Page::New | Page::Schedule if !back => self.open_form(),
            Page::Inspect | Page::Compare => self.alone = page == Page::Inspect,
            _ => {}
        }
        self.choosing = false;
        self.shown = Some(page);
    }

    /// Start at the top of a form.
    pub fn open_form(&mut self) {
        self.opened += 1;
        self.forms = self.opened;
    }

    /// Show a page as it was left, with the same opening of its form.
    pub fn return_to(&mut self, page: Page, opening: u32) {
        self.arrive(page);
        self.forms = opening;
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

/// The same with the action of the page after its content. Once both no longer
/// fit, the action stays at the bottom while the rest scrolls above it.
pub(super) fn acting_page(
    app: &mut App,
    ui: &mut Ui,
    salt: impl std::hash::Hash + std::fmt::Debug + Copy,
    contents: impl FnOnce(&mut App, &mut Ui),
    finish: impl FnOnce(&mut App, &mut Ui),
) {
    /// Above and below the action where it stands apart.
    const PAD: f32 = 14.;
    let measured = Id::unique(("heights of the page", salt));
    let area = ui.available_rect_before_wrap();
    let fits =
        |[above, action]: [f32; 2]| 18. + above + space::M + action + space::XXL <= area.height();
    let before: [f32; 2] = ui.data(|d| d.get_temp(measured)).unwrap_or_default();
    let mut heights = before;
    // It keeps the cursor wherever it is drawn.
    let mut finish = Some(|app: &mut App, ui: &mut Ui| {
        let own = Id::unique(("action of the page", salt));
        fixed(ui, own, |ui| {
            ui.spacing_mut().item_spacing.y = space::S;
            finish(app, ui);
            ui.min_rect().height()
        })
    });
    let apart = !fits(before);
    let mut above = area;
    if apart {
        above.max.y -= before[1] + 2. * PAD;
    }
    ui.scope_builder(egui::UiBuilder::new().max_rect(above), |ui| {
        scroll_page(ui, salt, FORM_WIDTH, |ui| {
            let body = ui.scope(|ui| {
                ui.spacing_mut().item_spacing.y = space::S;
                contents(app, ui);
            });
            heights[0] = body.response.rect.height();
            if let Some(finish) = finish.take_if(|_| !apart) {
                ui.add_space(space::M);
                heights[1] = finish(app, ui);
            }
        });
    });
    if let Some(finish) = finish {
        let line = Stroke::new(1.0_f32, colors(ui).line);
        ui.painter()
            .hline(area.x_range(), above.bottom() - 0.5, line);
        let edges = Edges::column(ui, FORM_WIDTH);
        let mut below = area;
        below.min = pos2(area.left() + edges.left, above.bottom() + PAD);
        below.max.x -= edges.right;
        ui.scope_builder(egui::UiBuilder::new().max_rect(below), |ui| {
            heights[1] = finish(app, ui);
        });
    }
    if heights != before {
        ui.data_mut(|d| d.insert_temp(measured, heights));
        if apart || !fits(heights) {
            let why = same!("the action of the page moved");
            ui.ctx().request_discard(why);
        }
    }
}

/// Scrolling content between two edges. The empty space beside it scrolls
/// it too.
pub(super) fn scroll_between(
    ui: &mut Ui,
    salt: impl std::hash::Hash + std::fmt::Debug,
    edges: Edges,
    contents: impl FnOnce(&mut Ui),
) {
    // Named by itself. A notice that comes or goes above it must not take the
    // cursor out of the field someone writes in.
    let own = Id::unique(("page", salt));
    ui.data_mut(|d| d.insert_temp(contents_id(), own));
    fixed(ui, own, |ui| {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                page_keys(ui);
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
    });
}

/// Scroll the area around `ui` with the keyboard. A text field keeps these
/// keys for its cursor, and so does whatever floats above.
pub(super) fn page_keys(ui: &Ui) {
    let ctx = ui.ctx();
    if ctx.text_edit_focused() || !ctx.memory(|m| m.allows_interaction(ui.layer_id())) {
        return;
    }
    let page = (ui.clip_rect().height() - 40.).max(40.);
    let distance = ctx.input(|i| {
        [
            (Key::PageUp, page),
            (Key::PageDown, -page),
            (Key::Home, f32::MAX),
            (Key::End, f32::MIN),
        ]
        .into_iter()
        .find_map(|(key, distance)| i.key_pressed(key).then_some(distance))
    });
    if let Some(y) = distance {
        ui.scroll_with_delta(vec2(0., y.clamp(-1e6, 1e6)));
    }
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
    let left = |ui: &mut Ui| {
        // Each page has a control of its own there, so a double click goes
        // back only once.
        let push = |ui: &mut Ui| {
            Push::new(Look::Quiet, t!("Back"))
                .icon(Icon::Back)
                .show(ui)
                .about(ui, topic)
                .clicked()
        };
        back = ui.push_id(name, push).inner;
        if back {
            visits::returned(ui);
        }
        // Beside long buttons there may be no room for the name. Half of it
        // would help nobody.
        let font = semibold(size::TITLE);
        let width = truncated(ui, name, font, Color32::PLACEHOLDER, f32::INFINITY)
            .size()
            .x;
        let sign = ui.spacing().item_spacing.x + help::SIDE;
        if width + sign <= ui.available_width() {
            titled(ui, name, topic);
        }
    };
    page_bar(ui, edges, left, right);
    back
}

/// Something to decide before going on, under the page bar and above what
/// scrolls.
pub(super) fn page_notice(ui: &mut Ui, edges: Edges, contents: impl FnOnce(&mut Ui)) {
    let mut bounds = ui.available_rect_before_wrap();
    bounds.min += vec2(edges.left, space::M);
    bounds.max.x -= edges.right;
    ui.scope_builder(egui::UiBuilder::new().max_rect(bounds), |ui| {
        ui.set_width(bounds.width());
        contents(ui);
    });
}

/// The width of the arrows beside the name.
const ARROW: f32 = 26.;

/// The height of the strip with the name and the menu.
pub(super) const TOP_BAR: f32 = 52.;

/// The height of the three lines at the bottom of the sidebar.
const FOOT: f32 = 99.;

/// One line of the sidebar.
struct Item<'a> {
    icon: Icon,
    text: &'a str,
    /// The names that this one has to be told from when it is cut.
    among: Option<&'a BTreeSet<&'a str>>,
    selected: bool,
    rail: bool,
    /// A short note at the right: a shortcut, a time or a state.
    note: Option<(&'a str, Color32)>,
    marked: bool,
}

impl Item<'_> {
    /// The icons alone need a name on hover. With their names beside them, a
    /// tip only says what is more.
    fn show(self, ui: &mut Ui, tip: &str) -> Response {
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
                let galley = match self.among {
                    Some(names) => told_from(ui, self.text, names, ink, room),
                    None => truncated(ui, self.text, medium(size::BODY), ink, room),
                };
                painter.galley(
                    pos2(rect.left() + 35., middle - galley.size().y / 2.),
                    galley,
                    ink,
                );
            }
        }
        match tip {
            "" if self.rail => response.on_hover_text(self.text),
            "" => response,
            tip => response.on_hover_text(tip),
        }
    }
}

/// A time in the width of three letters, for the sidebar.
fn brief(ms: u64, now: u64) -> String {
    let minutes = now.saturating_sub(ms) / 60_000;
    match minutes {
        0 => t!("now").into(),
        1..=59 => t!("{minutes}m", minutes),
        60..=1439 => t!("{hours}h", hours = minutes / 60),
        1440..=525_599 => t!("{days}d", days = minutes / 1440),
        _ => t!("{years}y", years = minutes / 525_600),
    }
}

impl App {
    pub(super) fn navigate(&mut self, page: Page) {
        self.status = None;
        if page == Page::Library && self.page == page {
            // Choosing the open section again leaves a preview, like Back.
            // An unfinished draft stays.
            self.library.leave();
        }
        if page == Page::Marketplace && self.page == page {
            self.market.open = None;
            self.market.desk.leave_page();
        }
        // Its form is open already, perhaps below the manual.
        let open = page == Page::Schedule && self.page == page;
        self.page = page;
        self.shell.book.leave_page();
        if !open {
            self.restore_draft();
        }
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let pressed = |shortcut: &KeyboardShortcut| ctx.input_mut(|i| i.consume_shortcut(shortcut));
        if pressed(&NEW_SNAPSHOT) {
            self.navigate(Page::New);
        } else if pressed(&OPEN_FILE) {
            self.action = Some(Action::Dialog(Picker::Open));
        } else if pressed(&JUMP) || pressed(&FIND) {
            self.shell.jump = Some(Jump::default());
        } else if pressed(&SHOW_KEYS) {
            self.shell.dialog = Some(Dialog::Keys);
        } else if pressed(&GO_HOME) {
            self.navigate(Page::Home);
        } else if pressed(&GO_SNAPSHOTS) {
            self.navigate(Page::Snapshots);
        } else if pressed(&GO_BENCHMARKS) {
            self.navigate(Page::Library);
        } else if pressed(&GO_SCHEDULE) {
            self.navigate(Page::Schedule);
        } else if pressed(&SETTINGS) {
            self.navigate(Page::Settings);
        } else if pressed(&GO_MARKETPLACE) {
            self.navigate(Page::Marketplace);
        }
    }

    /// Whether the ways to the pages are in the menu at the top, and there is no
    /// sidebar.
    pub(super) fn menu(&self) -> bool {
        self.interface.navigation == Navigation::Menu
    }

    /// Whether the sidebar shows icons alone, by choice or for lack of room.
    pub(super) fn rail(&self, ctx: &egui::Context) -> bool {
        self.interface.sidebar == Sidebar::Compact || self.squeezed(ctx).is_some()
    }

    /// What leaves no room for the names in the sidebar. Beside the manual the
    /// page needs that room more.
    fn squeezed(&self, ctx: &egui::Context) -> Option<&'static str> {
        let window = ctx.content_rect().width();
        let docked = match self.book_shape(window) {
            Shape::Docked(width) => width + SHEET_MARGIN,
            _ => 0.,
        };
        if window < RAIL_BELOW {
            Some(TOO_NARROW)
        } else if window - docked < RAIL_BELOW {
            Some(BESIDE_MANUAL)
        } else {
            None
        }
    }

    /// Show icons alone, or the names again. It is the same choice as in the
    /// settings, so it is kept. Without room there are icons already, so the
    /// key can only ask for the names. They come back as soon as they fit, and
    /// a note says what that takes, unless a failure is still to be read.
    pub(super) fn toggle_sidebar(&mut self, ctx: &egui::Context) {
        if self.menu() {
            self.interface.navigation = Navigation::Sidebar;
            // Somebody who hit the key by accident finds the way back here.
            if !matches!(self.status, Some((_, true))) {
                let text = t!(
                    "The sidebar is on. To go back to the menu, change {navigation} in {settings}.",
                    navigation = t!("Navigation"),
                    settings = t!("Settings")
                );
                self.status = Some((text, false));
            }
            return;
        }
        if let Some(needs) = self.squeezed(ctx) {
            self.interface.sidebar = Sidebar::Automatic;
            if !matches!(self.status, Some((_, true))) {
                self.status = Some((say(needs).into(), false));
            }
            return;
        }
        self.interface.sidebar = match self.interface.sidebar {
            Sidebar::Automatic => Sidebar::Compact,
            Sidebar::Compact => Sidebar::Automatic,
        };
    }

    /// The name of the application, the way back and forward, and the button that
    /// collapses the sidebar to its icons or expands it again.
    fn masthead(&mut self, ui: &mut Ui, rail: bool, blocked: bool) {
        // Without room for the names there is nothing to choose.
        let choice = self.squeezed(ui.ctx()).is_none();
        // The same height with the name and without it, so nothing below moves
        // up or down when the sidebar collapses.
        let size = vec2(ui.available_width(), 29.);
        let (row, _) = ui.allocate_exact_size(size, Sense::hover());
        let place = egui::UiBuilder::new()
            .max_rect(row)
            .layout(Layout::left_to_right(Align::Center));
        let mut left = ui.new_child(place);
        // The button takes the place of the logo above the icons.
        if !(rail && choice) {
            left.add_space(if rail { 7. } else { 5. });
            logo(&mut left, 26.);
        }
        if !rail {
            left.add_space(1.);
            let ink = colors(ui).ink;
            left.label(words(
                same!("Modelshot"),
                Weight::Semibold,
                size::HEADING,
                ink,
            ));
        }
        if !choice {
            // What follows keeps its identity.
            ui.skip_ahead_auto_ids(3);
            return;
        }
        // Somebody made the room that was missing.
        self.status.take_if(|(text, _)| {
            [TOO_NARROW, BESIDE_MANUAL]
                .map(say)
                .contains(&(&**text).into())
        });
        let middle = if rail {
            row.center()
        } else {
            pos2(row.right() - CONTROL / 2., row.center().y)
        };
        let name = if rail {
            t!("Expand sidebar")
        } else {
            t!("Collapse sidebar")
        };
        let name = format!("{name}  ({})", keys_label(ui, &TOGGLE_SIDEBAR));
        let area = Rect::from_center_size(middle, vec2(CONTROL, CONTROL));
        if rail {
            // Among the icons there is no room for the arrows. The keys and the
            // mouse go back there as well.
            ui.skip_ahead_auto_ids(2);
        } else {
            self.arrows(ui, area, blocked);
        }
        // The same control in both states, so it keeps the cursor.
        let place = egui::UiBuilder::new()
            .scope_id(Id::unique("sidebar toggle"))
            .max_rect(area);
        let button = icon_button(&mut ui.new_child(place), Icon::Sidebar, &name);
        if button.about(ui, Topic::Sidebar).clicked() {
            self.toggle_sidebar(ui.ctx());
        }
    }

    /// Two arrows between the name and the last button, for whoever does not know
    /// the keys or has no buttons at the side of the mouse.
    fn arrows(&mut self, ui: &mut Ui, last: Rect, blocked: bool) {
        for (i, (way, icon, name)) in [
            (Way::Back, Icon::Previous, t!("Go back")),
            (Way::Forward, Icon::Forward, t!("Go forward")),
        ]
        .into_iter()
        .enumerate()
        {
            let keys = visits::keys(ui.ctx(), way);
            let name = format!("{name}  ({})", keys_label(ui, &keys));
            let left = last.left() - ARROW * (2 - i) as f32;
            let place = egui::UiBuilder::new()
                .scope_id(Id::unique(("arrow", i)))
                .max_rect(Rect::from_x_y_ranges(left..=left + ARROW, last.y_range()));
            let mut place = ui.new_child(place);
            if blocked || !self.can_go(way) {
                place.disable();
            }
            let size = vec2(ARROW, CONTROL);
            let button = small_icon(&mut place, icon, &name, size);
            if button.about(ui, Topic::Visits).clicked() {
                self.go(ui.ctx(), way);
            }
        }
    }

    /// Back and forward with the keys, or with the buttons at the side of the
    /// mouse. Over the manual these buttons turn its own pages first.
    fn ways(&mut self, ctx: &egui::Context, book: Shape, blocked: bool) {
        // The file dialog has a history of its own.
        if self.picker.is_some() {
            return;
        }
        let side = visits::side_button(ctx);
        let edge = ctx.content_rect().right();
        let pointer = ctx.input(|i| i.pointer.latest_pos());
        let covered = self.reviewing() || self.shell.covers();
        let reading = match book {
            // Not below the question before the window closes.
            Shape::Floating(_) => self.shell.closing.is_none() || self.shell.book.over,
            Shape::Docked(width) => {
                !covered && pointer.is_some_and(|at| at.x > edge - width - SHEET_MARGIN)
            }
            _ => false,
        };
        if reading && side.is_some_and(|way| self.turn_book(ctx, way)) {
            return;
        }
        // The keys are used up in any case. The tour below reads the arrow keys
        // and does not look at Alt.
        let way = side.or_else(|| visits::keys_pressed(ctx));
        if blocked || covered || matches!(book, Shape::Floating(_)) {
            return;
        }
        if let Some(way) = way {
            self.go(ctx, way);
        }
    }

    /// While a run is `blocked`ing the rest, the manual can still be read.
    fn sidebar(&mut self, ui: &mut Ui, rail: bool, blocked: bool) {
        let c = colors(ui);
        ui.spacing_mut().item_spacing.y = 2.;
        self.masthead(ui, rail, blocked);
        ui.add_enabled_ui(!blocked, |ui| self.places(ui, rail));
        // The last three stay at the bottom, whatever is above.
        ui.add_space((ui.available_height() - FOOT).max(0.));
        let manual = Item {
            icon: Icon::Manual,
            text: t!("Manual"),
            selected: self.shell.book.is_page(),
            among: None,
            rail,
            note: Some((HELP_KEY, c.muted)),
            marked: false,
        };
        let tip = if rail {
            format!("{}  (F1)", t!("Manual"))
        } else {
            t!("Reference for every option. F1 opens the section for the current page.").into()
        };
        let manual = manual.show(ui, &tip).about(ui, Topic::Asking);
        if manual.clicked() {
            if blocked {
                // There is no room for a book beside the answers coming in.
                self.shell.book.toggle_beside();
            } else {
                self.shell.book.toggle_page();
            }
        }
        let tip = format!("{}  ({})", t!("Settings"), keys_label(ui, &SETTINGS));
        let settings = Item {
            icon: Icon::Settings,
            text: t!("Settings"),
            selected: self.page == Page::Settings && !self.shell.book.is_page(),
            among: None,
            rail,
            note: None,
            marked: false,
        };
        let settings = ui.add_enabled_ui(!blocked, |ui| settings.show(ui, &tip));
        if settings.inner.about(ui, Topic::Settings).clicked() {
            self.navigate(Page::Settings);
        }
        let tools = Item {
            icon: Icon::Tools,
            text: t!("Tools"),
            selected: false,
            among: None,
            rail,
            note: None,
            marked: false,
        };
        let tools = ui.add_enabled_ui(!blocked, |ui| tools.show(ui, "")).inner;
        self.tools(&tools.about(ui, Topic::Tools));
    }

    /// The way to every page and to the latest snapshots.
    fn places(&mut self, ui: &mut Ui, rail: bool) {
        let c = colors(ui);
        let key = keys_label;
        ui.add_space(space::L);

        // The persistent way to start the main task, from any screen.
        let new = if rail {
            let (rect, response) =
                ui.allocate_exact_size(vec2(ui.available_width(), 34.), Sense::click());
            response.widget_info(|| WidgetInfo::labeled(Role::Button, true, t!("New check")));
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
            Push::new(Look::Secondary, t!("New check"))
                .icon(Icon::Plus)
                .height(34.)
                .width(ui.available_width())
                .show(ui)
        };
        if new
            .about(ui, Topic::NewSnapshot)
            .on_hover_text(format!("{}  ({})", t!("New check"), key(ui, &NEW_SNAPSHOT)))
            .clicked()
        {
            self.navigate(Page::New);
        }
        ui.add_space(space::M);

        let jump = key(ui, &JUMP);
        let search = Item {
            icon: Icon::Search,
            text: t!("Search…" as action),
            selected: false,
            among: None,
            rail,
            note: Some((&jump, c.muted)),
            marked: false,
        };
        // Beside its name the keys are written out.
        let tip = if rail {
            format!("{}  ({jump})", t!("Search…" as action))
        } else {
            String::new()
        };
        if search.show(ui, &tip).about(ui, Topic::Search).clicked() {
            self.shell.jump = Some(Jump::default());
        }
        let reading = self.shell.book.is_page();
        for (icon, name, page, shortcut, topic) in [
            (
                Icon::Computer,
                t!("Your models"),
                Page::Home,
                &GO_HOME,
                Topic::Home,
            ),
            (
                Icon::Snapshots,
                t!("All checks"),
                Page::Snapshots,
                &GO_SNAPSHOTS,
                Topic::Snapshots,
            ),
            (
                Icon::Benchmarks,
                t!("Question sets"),
                Page::Library,
                &GO_BENCHMARKS,
                Topic::Benchmarks,
            ),
            (
                Icon::Schedule,
                t!("Schedule"),
                Page::Schedule,
                &GO_SCHEDULE,
                Topic::Schedule,
            ),
            (
                Icon::Market,
                t!("Marketplace"),
                Page::Marketplace,
                &GO_MARKETPLACE,
                Topic::Marketplace,
            ),
        ] {
            // The run in progress is told here, where it moves nothing on
            // the page that is being read.
            let run = self.job.as_ref().filter(|job| job.scheduled);
            let run = run.filter(|_| page == Page::Schedule).map(|job| {
                if job.stopping() {
                    (
                        t!("Stopping" as run).to_owned(),
                        t!("Stopping…" as run).to_owned(),
                    )
                } else {
                    let (done, total) = (job.progress, job.total);
                    let sentence = t!("Scheduled check, {done} of {total} answers", done, total);
                    (format!("{done}/{total}"), sentence)
                }
            });
            let active = page == Page::Schedule && (self.timer.is_some() || run.is_some());
            let state = run
                .as_ref()
                .map_or(t!("Active" as schedule), |(short, _)| short);
            let mut tip = format!("{name}  ({})", key(ui, shortcut));
            if let Some((_, sentence)) = &run {
                tip = format!("{tip}\n{sentence}");
            }
            let item = Item {
                icon,
                text: name,
                selected: !reading
                    && (self.page == page
                        || page == Page::Schedule
                            && self.page == (Page::Confirm { schedule: true })),
                among: None,
                rail,
                note: active.then_some((state, c.accent)),
                marked: active,
            }
            .show(ui, &tip)
            .about(ui, topic);
            if item.clicked() {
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
                let recent = t!("Recent" as snapshots);
                ui.label(words(recent, Weight::Medium, size::TINY, c.muted));
            });
        }
        let baseline = self.baseline.as_ref().map(|b| b.entry.id.as_str());
        let reading =
            matches!(self.page, Page::Inspect | Page::Compare) && !self.shell.book.is_page();
        let mut opened = None;
        let names: BTreeSet<&str> = entries.iter().map(|e| model_name(e)).collect();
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
                text: model_name(entry),
                among: Some(&names),
                selected: is_open && reading,
                rail,
                note: Some((&age, c.muted)),
                marked: false,
            };
            let mut tip = format!(
                "{}\n{}\n{}",
                model_name(entry),
                editor::asked(entry),
                when(entry.time_ms)
            );
            if pinned {
                tip = format!("{tip}\n{}", t!("Before"));
            }
            // The open one stays on the screen when the sidebar collapses, and
            // so does the cursor on it.
            let id = Id::unique(("recent", &entry.id));
            let line = crate::widgets::fixed(ui, id, |ui| item.show(ui, &tip));
            if line.about(ui, Topic::Window).clicked() {
                opened = Some((is_open, entry.path.clone()));
            }
        }
        match opened {
            Some((true, path)) => {
                // As it was left, also by the second click of a double click.
                let alone = match self.page {
                    Page::Inspect => true,
                    Page::Compare => false,
                    _ => self.shell.alone,
                };
                // Leaving a recheck form brings the earlier baseline back.
                self.navigate(Page::Inspect);
                let itself = self.baseline.as_ref().is_some_and(|b| b.entry.path == path);
                if self.comparison.is_some() && !itself && !alone {
                    self.page = Page::Compare;
                }
            }
            Some((false, path)) => self.action = Some(Action::Open(path)),
            None => {}
        }
    }

    /// The strip above every page while there is no sidebar: the name, which
    /// leads to the models, the way back and forward, and the menu.
    fn top_bar(&mut self, ui: &mut Ui, blocked: bool) {
        let area = ui.max_rect();
        let place = |layout| egui::UiBuilder::new().max_rect(area).layout(layout);
        let mut left = ui.new_child(place(Layout::left_to_right(Align::Center)));
        left.spacing_mut().item_spacing.x = 0.;
        let home = left.add_enabled_ui(!blocked, brand).inner;
        if home.about(&left, Topic::Home).clicked() {
            self.navigate(Page::Home);
        }
        left.add_space(space::S + 2. * ARROW);
        let last = Rect::from_center_size(
            pos2(left.cursor().min.x + CONTROL / 2., area.center().y),
            vec2(CONTROL, CONTROL),
        );
        self.arrows(&mut left, last, blocked);
        let mut right = ui.new_child(place(Layout::right_to_left(Align::Center)));
        let menu = Push::new(Look::Secondary, t!("Menu"))
            .height(34.)
            .show(&mut right)
            .about(&right, Topic::Menu);
        self.menu_list(&menu, blocked);
        self.schedule_state(&mut right, blocked);
        ui.allocate_rect(area, Sense::hover());
    }

    /// A schedule that is on stays in view on every page.
    fn schedule_state(&mut self, ui: &mut Ui, blocked: bool) {
        let run = self.job.as_ref().filter(|job| job.scheduled);
        let id = Id::unique(("schedule state", run.is_some()));
        let text = match run {
            Some(job) if job.stopping() => t!("Stopping…" as run).into(),
            Some(job) => t!(
                "Scheduled check, {done} of {total} answers",
                done = job.progress,
                total = job.total
            ),
            None if self.timer.is_some() => t!("Schedule is active").into(),
            None => return,
        };
        ui.add_space(space::S);
        let state = Push::new(Look::Quiet, &text).icon(Icon::Schedule);
        let state = ui.push_id(id, |ui| {
            ui.add_enabled_ui(!blocked, |ui| state.show(ui)).inner
        });
        let state = state.inner;
        if state.about(ui, Topic::ActiveSchedule).clicked() {
            self.navigate(Page::Schedule);
        }
    }

    /// Everything that is not on the page. While a run is `blocked`ing the rest,
    /// the manual can still be read.
    fn menu_list(&mut self, button: &Response, blocked: bool) {
        egui::Popup::menu(button).show(|ui| {
            let c = colors(ui);
            let places = [
                (t!("Your models"), &GO_HOME, Page::Home, Topic::Home),
                (
                    t!("All checks"),
                    &GO_SNAPSHOTS,
                    Page::Snapshots,
                    Topic::Snapshots,
                ),
                (
                    t!("Question sets"),
                    &GO_BENCHMARKS,
                    Page::Library,
                    Topic::Benchmarks,
                ),
                (
                    t!("Schedule"),
                    &GO_SCHEDULE,
                    Page::Schedule,
                    Topic::Schedule,
                ),
                (
                    t!("Marketplace"),
                    &GO_MARKETPLACE,
                    Page::Marketplace,
                    Topic::Marketplace,
                ),
            ];
            let others = [
                t!("Search…" as action),
                t!("Take the tour"),
                t!("See an example"),
                t!("Manual"),
                t!("Settings"),
            ];
            let names = places.iter().map(|(name, ..)| *name).chain(others);
            let widest = names.map(|name| {
                truncated(ui, name, medium(size::BODY), c.ink, f32::INFINITY)
                    .size()
                    .x
            });
            let widest = widest.fold(0., f32::max);
            // With room for a shortcut beside the longest one.
            ui.set_width((widest + 84.).max(236.));
            let [search, tour, example, manual, settings] = others;
            ui.spacing_mut().item_spacing.y = 1.;
            let mut chosen = None;
            let mut go = None;
            ui.add_enabled_ui(!blocked, |ui| {
                if menu_item(ui, search, &keys_label(ui, &JUMP))
                    .about(ui, Topic::Search)
                    .clicked()
                {
                    chosen = Some(Chosen::Search);
                }
                separate(ui);
                for (name, keys, page, topic) in places {
                    let item = menu_item(ui, name, &keys_label(ui, keys)).about(ui, topic);
                    if item.clicked() {
                        go = Some(page);
                    }
                }
                separate(ui);
                if menu_item(ui, tour, "").about(ui, Topic::Tour).clicked() {
                    chosen = Some(Chosen::Act(Action::Tour));
                }
                let example = menu_item(ui, example, "").about(ui, Topic::Welcome);
                if example.clicked() {
                    chosen = Some(Chosen::Act(Action::Demo));
                }
            });
            if menu_item(ui, manual, HELP_KEY)
                .about(ui, Topic::Asking)
                .clicked()
            {
                chosen = Some(Chosen::Manual);
            }
            ui.add_enabled_ui(!blocked, |ui| {
                let keys = keys_label(ui, &SETTINGS);
                if menu_item(ui, settings, &keys)
                    .about(ui, Topic::Settings)
                    .clicked()
                {
                    go = Some(Page::Settings);
                }
            });
            help::page(ui, ui.min_rect(), Topic::Menu);
            if go.is_some() || chosen.is_some() {
                ui.close();
            }
            if let Some(page) = go {
                self.navigate(page);
            }
            match chosen {
                Some(Chosen::Search) => self.shell.jump = Some(Jump::default()),
                Some(Chosen::Act(action)) => self.action = Some(action),
                // There is no room for a book beside the answers coming in.
                Some(Chosen::Manual) if blocked => self.shell.book.toggle_beside(),
                Some(Chosen::Manual) => self.shell.book.toggle_page(),
                None => {}
            }
        });
    }

    fn tools(&mut self, button: &Response) {
        egui::Popup::menu(button).show(|ui| {
            let c = colors(ui);
            let names = [
                t!("Open a check file…"),
                t!("Take the tour"),
                t!("See an example"),
                t!("Rebuild index"),
                t!("Keyboard shortcuts"),
                t!("About Modelshot"),
            ];
            let widest = names
                .map(|name| {
                    truncated(ui, name, medium(size::BODY), c.ink, f32::INFINITY)
                        .size()
                        .x
                })
                .into_iter()
                .fold(0., f32::max);
            // With room for a shortcut beside the longest one.
            ui.set_width((widest + 84.).max(236.));
            let [open, tour, example, rebuild, keys, about] = names;
            ui.spacing_mut().item_spacing.y = 1.;
            if menu_item(ui, open, &keys_label(ui, &OPEN_FILE))
                .about(ui, Topic::OpenFile)
                .clicked()
            {
                ui.close();
                self.action = Some(Action::Dialog(Picker::Open));
            }
            if menu_item(ui, tour, "").about(ui, Topic::Tour).clicked() {
                ui.close();
                self.action = Some(Action::Tour);
            }
            if menu_item(ui, example, "")
                .about(ui, Topic::Welcome)
                .clicked()
            {
                ui.close();
                self.action = Some(Action::Demo);
            }
            if menu_item(ui, rebuild, "")
                .about(ui, Topic::RebuildIndex)
                .on_hover_text(t!(
                    "Read the file of every check again and rebuild the history list."
                ))
                .clicked()
            {
                ui.close();
                self.action = Some(Action::Refresh);
            }
            separate(ui);
            line(ui, 24., |ui| {
                ui.add_space(10.);
                let appearance = t!("Appearance");
                ui.label(words(appearance, Weight::Medium, size::TINY, c.muted));
                help::sign(ui, Topic::Theme);
            });
            let themes = ui.horizontal(|ui| {
                ui.add_space(space::S);
                settings::theme(ui, &mut self.interface.theme);
            });
            themes.response.about(ui, Topic::Theme);
            ui.add_space(3.);
            separate(ui);
            if menu_item(ui, keys, &keys_label(ui, &SHOW_KEYS))
                .about(ui, Topic::Keys)
                .clicked()
            {
                ui.close();
                self.shell.dialog = Some(Dialog::Keys);
            }
            if menu_item(ui, about, "").about(ui, Topic::Tools).clicked() {
                ui.close();
                self.shell.dialog = Some(Dialog::About);
            }
            help::page(ui, ui.min_rect(), Topic::Tools);
        });
    }

    pub fn display(&mut self, root: &mut Ui) {
        let room = root.ctx().content_rect().size();
        // One name in both cases, so a change of the text size takes neither
        // the cursor out of a field nor the page back to its start.
        let page = egui::UiBuilder::new().scope_id(Id::unique("window"));
        if room.x >= window::LEAST.x && room.y >= window::LEAST.y {
            root.scope_builder(page, |ui| self.window(ui));
            self.return_cursor(root.ctx());
            return;
        }
        // Very large text on a small display. Every page keeps the size it is
        // made for, and the window shows a part of it, first its top.
        let part = self.part(root.ctx());
        if self.shell.part.replace(part) != Some(part) {
            self.shell.changes += 1;
            self.shell.parts = self.shell.changes;
        }
        let area = egui::ScrollArea::both()
            .id_salt(self.shell.parts)
            .auto_shrink([false, false]);
        area.show(root, |ui| {
            let size = room.max(window::LEAST);
            let whole = Rect::from_min_size(ui.cursor().min, size);
            follow_focus(ui, |ui| {
                ui.scope_builder(page.max_rect(whole), |ui| {
                    ui.set_min_size(size);
                    self.window(ui);
                });
            });
        });
        if self.part(root.ctx()) != part {
            root.ctx()
                .request_discard(same!("another page starts at its top"));
        }
        self.return_cursor(root.ctx());
    }

    fn part(&self, ctx: &egui::Context) -> Part {
        let running = self.job.as_ref().is_some_and(|job| !job.scheduled);
        // The tabs of a result are its header, so they stay where they are.
        let contents = match self.page {
            Page::Inspect | Page::Compare => None,
            _ => ctx.data(|d| d.get_temp(contents_id())),
        };
        (self.page, running, self.shell.book.is_page(), contents)
    }

    /// Enter takes the cursor out of a field. Tab goes on from there, and not
    /// from the start of the window.
    pub(super) fn tab_goes_on(&mut self, ctx: &egui::Context) {
        let from = self.shell.from.take();
        // A dialog starts at its first control, and not at the one that was
        // used there the last time. All of them share their first one. After it
        // the page goes on where it was.
        let above = (
            self.shell.jump.is_some(),
            self.shell.dialog,
            self.shell.closing.is_some(),
        );
        let before = std::mem::replace(&mut self.shell.above, above);
        if before != above {
            if before == Above::default() {
                self.shell.under = std::mem::take(&mut self.shell.trail);
            }
            let gone = std::mem::take(&mut self.shell.trail).left;
            if above == Above::default() {
                self.shell.trail = std::mem::take(&mut self.shell.under);
            }
            // It keeps the cursor for a frame after it is gone.
            if gone.is_some() && ctx.memory(|m| m.focused()) == gone {
                return;
            }
        }
        if let Some(id) = ctx.memory(|m| m.focused()) {
            if from == Some(id) {
                // The field of a number asks for the cursor twice in a frame,
                // and so keeps it in the first one.
                ctx.memory_mut(|m| m.move_focus(egui::FocusDirection::Next));
            }
            let trail = &mut self.shell.trail;
            if trail.left.replace(id) != Some(id) || trail.before.is_none() {
                trail.before = Some((self.page, controls_before(ctx, id)));
            }
            return;
        }
        let tab = ctx.input(|i| {
            let held = i.modifiers.alt || i.modifiers.command || i.modifiers.ctrl;
            i.key_pressed(Key::Tab) && !held
        });
        let Some(left) = self.shell.trail.left.filter(|_| tab) else {
            return;
        };
        let before = self.shell.trail.before.iter();
        let before = before.filter(|(page, _)| *page == self.page);
        let mut near = std::iter::once(&left).chain(before.flat_map(|(_, ids)| ids));
        let reached =
            |r: &egui::Response| r.enabled() && ctx.memory(|m| m.allows_interaction(r.layer_id));
        if let Some(field) = near.find_map(|id| ctx.read_response(*id).filter(reached)) {
            field.request_focus();
            if field.id != left && ctx.input(|i| i.modifiers.shift) {
                // This one is already the control before the one that is gone.
                ctx.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
            } else {
                self.shell.from = Some(field.id);
            }
            ctx.request_repaint();
        }
    }

    /// Who was writing goes on writing once nothing covers the page.
    fn return_cursor(&mut self, ctx: &egui::Context) {
        // A list that was opened with the keyboard has the cursor in it.
        let listed = self.shell.listed;
        self.shell.listed = if egui::Popup::is_any_open(ctx) {
            2
        } else {
            listed.saturating_sub(1)
        };
        let above = self.shell.covers()
            || self.picker.is_some()
            || self.floating(ctx)
            || self.page == Page::Compare && self.reading.choosing;
        // egui keeps what is below a dialog out of reach for one more frame.
        let top = ctx.memory(|m| m.top_modal_layer());
        let form = self.reviewing();
        let covered = above || form || top.is_some() || listed > 0;
        let title = self.shell.title.take();
        self.shell
            .page_cursor
            .follow(ctx, self.page, covered, title);
        let mut waits = self.shell.page_cursor.covered && !form;
        if form {
            let fading = top.is_some_and(|layer| layer.id != overlay::review_id());
            let cursor = &mut self.shell.form_cursor;
            cursor.follow(ctx, self.page, above || fading, None);
            waits = cursor.covered;
        } else {
            self.shell.form_cursor = Cursor::default();
        }
        if waits && !above && self.shell.listed < 2 {
            ctx.request_repaint();
        }
    }

    fn window(&mut self, root: &mut Ui) {
        let ctx = root.ctx().clone();
        let c = colors(root);
        // While a capture runs the worker owns the reviewed plan, so the
        // rest of the application waits. Scheduled runs stay in the background.
        let blocked = self.job.as_ref().is_some_and(|job| !job.scheduled);
        self.book_keys(&ctx);
        let book = self.book_shape(ctx.content_rect().width());
        let floats = matches!(book, Shape::Floating(_));
        let covered = self.shell.covers() || floats;
        if !self.reviewing() && self.picker.is_none() && !covered {
            // The sidebar is on the screen during a run as well.
            if pressed_once(&ctx, &TOGGLE_SIDEBAR) {
                self.toggle_sidebar(&ctx);
            }
            if !blocked {
                self.shortcuts(&ctx);
            }
        }
        self.ways(&ctx, book, blocked);
        let menu = self.menu();
        if menu {
            egui::Panel::top("top")
                .exact_size(TOP_BAR)
                .resizable(false)
                .show_separator_line(false)
                .frame(
                    egui::Frame::new()
                        .fill(c.chrome)
                        .inner_margin(Margin::symmetric(14, 0)),
                )
                .show(root, |ui| {
                    help::page(ui, ui.max_rect(), Topic::Window);
                    self.top_bar(ui, blocked);
                });
        } else {
            let rail = self.rail(&ctx);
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
        }
        if let Shape::Docked(width) = book {
            self.book_beside(root, width);
        } else {
            // What follows keeps its identity when the manual comes and goes,
            // so somebody who is typing goes on typing.
            root.skip_ahead_auto_ids(1);
        }
        let mut sheet = Rect::NOTHING;
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(c.chrome))
            .show(root, |ui| {
                sheet = ui.max_rect();
                // The sidebar and the strip at the top leave a gap themselves.
                if menu {
                    sheet.min.x += SHEET_MARGIN;
                } else {
                    sheet.min.y += SHEET_MARGIN;
                }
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
                    if book == Shape::Page {
                        ui.scope(|ui| self.book_page(ui));
                    } else {
                        ui.scope(|ui| self.page(ui, blocked));
                    }
                });
            });
        self.toast(&ctx, sheet);
        // The file dialog lies below other panels, so they wait for it.
        if self.picker.is_none() {
            if self.reviewing() && self.shell.closing.is_none() {
                self.review_dialog(&ctx);
            }
            self.overlays(&ctx);
        }
        match book {
            Shape::Floating(width) if self.picker.is_none() => self.book_over(&ctx, width),
            Shape::Closed => help::reading(&ctx, None),
            _ => {}
        }
        self.closing_dialog(&ctx);
        self.tour(&ctx);
        self.size_badge(&ctx);
        find::settle(&ctx);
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
        // Controls of two pages never share an identifier. Otherwise a press
        // that began on one page could end on a button of the next.
        let part = match self.page {
            Page::Library | Page::Marketplace => (self.page, Some(self.subject())),
            // One page with a switch, which keeps the keyboard.
            Page::Compare => (Page::Inspect, None),
            page => (page, None),
        };
        ui.push_id(part, |ui| match self.page {
            Page::Home => self.home_page(ui),
            Page::Snapshots => self.snapshots(ui),
            Page::New => self.editor_page(ui, false),
            Page::Schedule => self.editor_page(ui, true),
            Page::Confirm { schedule: true } => self.confirm_page(ui),
            Page::Confirm { schedule: false } => self.check_page(ui),
            Page::Library => self.library_page(ui),
            Page::Settings => self.settings_page(ui),
            Page::Marketplace => self.market_page(ui),
            Page::Inspect | Page::Compare => self.results(ui),
        });
    }

    /// The section about the page as a whole.
    fn subject(&self) -> Topic {
        match self.page {
            Page::Home if self.history.entries.is_empty() => Topic::Welcome,
            Page::Home => Topic::Home,
            Page::Snapshots => Topic::Snapshots,
            Page::New if self.editor.paired => Topic::Recheck,
            Page::New => Topic::NewSnapshot,
            Page::Schedule if self.timer.is_some() => Topic::ActiveSchedule,
            Page::Schedule => Topic::Schedule,
            Page::Confirm { .. } => Topic::Review,
            Page::Library => self.library.subject(),
            Page::Settings => Topic::Settings,
            Page::Marketplace => self.market.subject(),
            Page::Inspect | Page::Compare if self.current.is_some() => match self.reading.tab {
                results::Tab::Answers => Topic::Answers,
                _ if self.page == Page::Compare && self.comparison.is_none() => Topic::Compare,
                results::Tab::Result => Topic::Result,
                results::Tab::Statistics => Topic::Results,
                results::Tab::Details if self.page == Page::Compare => Topic::TaskGroups,
                results::Tab::Details => Topic::Record,
            },
            Page::Compare => Topic::Compare,
            Page::Inspect => Topic::Results,
        }
    }

    /// Problems, above the page so they stay in view.
    fn notices(&mut self, ui: &mut Ui) {
        let error = self.status.as_ref().is_some_and(|(_, error)| *error);
        if !self.preferences_issue && !error {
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
                    let note =
                        t!("Could not read preferences.json. Started with offline defaults.");
                    let reset = |ui: &mut Ui| {
                        ui.horizontal(|ui| {
                            let reset = ui.add_enabled_ui(idle, |ui| {
                                secondary(ui, t!("Keep old file and reset defaults")).clicked()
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
                    let tone = if self.shell.caution == Some(text.as_str()) {
                        Tone::Warn
                    } else {
                        Tone::Bad
                    };
                    if message(ui, tone, text) {
                        self.status = None;
                    }
                }
            });
    }

    /// Confirmations float over a corner instead of moving the page. They
    /// stay until dismissed or until the next action, so none is missed.
    fn toast(&mut self, ctx: &egui::Context, sheet: Rect) {
        let Some((text, false)) = &self.status else {
            return;
        };
        let (mut close, mut show) = (false, false);
        let written = self.shell.written.as_ref();
        let written = written.filter(|(said, _)| said == text).map(|(_, p)| p);
        let toast = Id::unique("toast");
        // A new message lies in front, also when the manual was opened later
        // than the message before it. The manual can say the same twice.
        let told = self.shell.book.told;
        self.shell.book.told = told.saturating_sub(1);
        if told > 0 {
            ctx.request_repaint();
        }
        let said = ctx.data(|d| d.get_temp::<String>(toast));
        let said = said.filter(|_| told == 0);
        let layer = egui::LayerId::new(egui::Order::Foreground, toast);
        if said.as_ref() != Some(text) || !ctx.memory(|m| m.areas().visible_last_frame(&layer)) {
            ctx.move_to_top(layer);
            ctx.data_mut(|d| d.insert_temp(toast, text.clone()));
        }
        egui::Area::new(toast)
            .order(layer.order)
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
                                if written.is_some() {
                                    ui.add_space(4.);
                                    show = action(ui, t!("Show in folder"))
                                        .about(ui, Topic::Window)
                                        .clicked();
                                }
                                ui.add_space(7.);
                            });
                            close = icon_button(ui, Icon::Close, t!("Dismiss"))
                                .about(ui, Topic::Window)
                                .clicked();
                        });
                    });
            });
        if show && let Some(path) = written {
            let path = path.clone();
            if let Err(e) = folder::show(&path) {
                let folder = path.parent().unwrap_or(&path);
                let text = t!(
                    "Could not open the folder {folder}. {reason}",
                    folder = display::path(folder),
                    reason = sentence(&say(&e.to_string()))
                );
                self.status = Some((text, true));
            }
        }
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
        // A little above the middle, and higher when the window is small.
        let measured = Id::unique("height of the run");
        let before: f32 = ui.data(|d| d.get_temp(measured)).unwrap_or_default();
        let room = ui.available_height();
        ui.add_space((room * 0.2).min((room - before) / 2.).max(20.));
        help::page(ui, ui.max_rect(), Topic::Running);
        let drawn = ui.vertical_centered(|ui| {
            ui.set_max_width(520_f32.min(ui.available_width() - 2. * space::L));
            ui.label(words(
                editor::provider_label(self.editor.provider),
                Weight::Medium,
                size::BODY,
                c.muted,
            ));
            ui.add(
                egui::Label::new(words(
                    editor::chosen_name(self.editor.provider, &self.editor.name),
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
                t!(
                    "Answer {number} of {total}",
                    number = whole((done + 1).min(total.max(1)) as u64),
                    total = whole(total as u64)
                ),
                Weight::Semibold,
                size::TITLE,
                c.ink,
            ));
            let seconds = started.elapsed().as_secs();
            let time = format!("{}:{:02}", seconds / 60, seconds % 60);
            // In the same line, so the button below stays where it is.
            let waits = job.waits();
            small(ui, waits.unwrap_or_else(|| t!("{time} elapsed", time)));
            ui.add_space(space::M);
            let stopping = job.stopping();
            ui.add_enabled_ui(!stopping, |ui| {
                let text = if stopping {
                    t!("Stopping…" as run)
                } else {
                    t!("Stop" as run)
                };
                if companion(ui, text).about(ui, Topic::Running).clicked() {
                    self.action = Some(Action::Stop);
                }
            });
            ui.scope(|ui| {
                ui.set_max_width(400_f32.min(ui.available_width()));
                hint(
                    ui,
                    if job.provider.remote() {
                        t!(
                            "Stopping cancels the remaining requests. A request already in flight may still finish and can incur a charge."
                        )
                    } else if job.provider.local() {
                        t!(
                            "Stopping cancels the remaining requests. A request already in flight may still finish."
                        )
                    } else {
                        t!(
                            "Stopping cancels the remaining answers. Nothing is sent and nothing is billed."
                        )
                    },
                );
            });
        });
        let height = drawn.response.rect.height();
        if height != before {
            ui.data_mut(|d| d.insert_temp(measured, height));
            ui.ctx().request_discard(same!("the run got its height"));
        }
    }
}

/// What somebody chose in the menu, besides a page.
enum Chosen {
    Search,
    Act(Action),
    Manual,
}

/// The logo and the name, which lead to the first page.
fn brand(ui: &mut Ui) -> Response {
    let c = colors(ui);
    let name = truncated(
        ui,
        same!("Modelshot"),
        semibold(size::TITLE),
        c.ink,
        f32::INFINITY,
    );
    let size = vec2(name.size().x + 50., 38.);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let enabled = ui.is_enabled();
    let said = format!("{}, {}", same!("Modelshot"), t!("Your models"));
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, &said));
    let near = hover_fade(ui, &response);
    ui.painter()
        .rect_filled(rect, RADIUS, c.pressed.gamma_multiply(near));
    if response.has_focus() {
        focus_ring(ui.painter(), rect, RADIUS, c);
    }
    let mark = Rect::from_center_size(pos2(rect.left() + 21., rect.center().y), vec2(26., 26.));
    let mut place = ui.new_child(egui::UiBuilder::new().max_rect(mark));
    logo(&mut place, 26.);
    let at = pos2(rect.left() + 42., rect.center().y - name.size().y / 2.);
    ui.painter().galley(at, name, c.ink);
    let tip = format!("{}  ({})", t!("Your models"), keys_label(ui, &GO_HOME));
    response.on_hover_text(tip)
}

/// A line between two groups of a menu.
pub(super) fn separate(ui: &mut Ui) {
    ui.add_space(5.);
    divider(ui);
    ui.add_space(5.);
}

/// A banner with its own close button. True when it was dismissed.
pub(super) fn message(ui: &mut Ui, tone: Tone, text: &str) -> bool {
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
                close = icon_button(ui, Icon::Close, t!("Dismiss"))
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
            plural!(total, "{done} of {n} answer", "{done} of {n} answers", done),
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
