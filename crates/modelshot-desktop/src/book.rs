//! The manual inside the application. Opened from an option it stands beside
//! the page, at the section that explains the option. Opened from the sidebar
//! it takes the place of the page and reads like a book.
//!
//! Reading never leaves the page below. A form keeps its values, a typed key
//! and a permission stay as they are, and a run goes on.
use super::*;
use crate::help::{self, Topic, manual as text};
use crate::icons::Icon;
use crate::shell::{Edges, page_bar};
use crate::visits::Way;
use eframe::egui::{
    self, Align, CornerRadius, Id, Key, Margin, Modifiers, Order, Rect, Response, Role, ScrollArea,
    Sense, Stroke, StrokeKind, TextFormat, Ui, Vec2, WidgetInfo, pos2,
    scroll_area::ScrollBarVisibility,
    style::ScrollAnimation,
    text::{LayoutJob, TextWrapping},
    text_selection::LabelSelectionState,
    vec2,
};
use modelshot_guide::{Block, Hit, Manual, Place, Span, plain};

/// The least a page needs beside the manual, which is what is left of the
/// smallest supported window. Below that the manual lies on top of it.
const PAGE_LEAST: f32 = 705.;
const PANEL_LEAST: f32 = 376.;
const PANEL_MOST: f32 = 470.;
/// The list of contents in the book.
const CONTENTS: f32 = 246.;
/// A comfortable line of text.
const MEASURE: f32 = 640.;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum View {
    Beside,
    Page,
}

/// How the manual is drawn in this window.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Shape {
    Closed,
    /// Next to the page, which stays in use.
    Docked(f32),
    /// Over the page, where there is no room for both.
    Floating(f32),
    Page,
}

/// What somebody reads in the place of the page, to come back to it.
pub(super) struct Visit {
    /// The section that was asked for, and the one in view.
    asked: Place,
    seen: Place,
    /// How far that section was read.
    at: (Option<usize>, f32),
    back: Vec<Place>,
}

impl Visit {
    /// Whether the manual still shows what was asked for then. Its own Back
    /// leads to the section that was in view.
    pub fn is(&self, now: &Self) -> bool {
        now.asked == self.asked || now.asked == self.seen
    }
}

#[derive(Default)]
pub(super) struct Book {
    view: Option<View>,
    pub place: Place,
    /// Where to scroll to, for as many frames as the layout needs to settle.
    arrive: u8,
    /// When a section was opened, to show where the eye should go.
    arrived: Option<f64>,
    back: Vec<Place>,
    /// What was left with Back, until another section is opened.
    ahead: Vec<Place>,
    pub query: String,
    /// What was found, with the words it was found for.
    found: (String, Vec<Hit>),
    /// The panel lists the contents instead of a chapter.
    pub contents: bool,
    /// The section at the top of what is in view.
    passing: Option<usize>,
    /// How much of that section lies above the view, and the width, the size
    /// of text and the place in the window it was laid out for.
    read: f32,
    laid: Option<(Vec2, Id)>,
    /// For how many frames the place is put back after either has changed.
    hold: u8,
    /// The entry that the contents bring into view, and since when.
    marked: Option<(Place, f64)>,
    /// The control the keyboard was on when the manual covered the page.
    pub focus: Option<Id>,
    /// The control it was on before Escape, which takes it away from there.
    used: Option<Id>,
    /// The control on the page that had the cursor last.
    left: Option<Id>,
    /// The control of the manual that had it last, beside the page.
    inside: Option<Id>,
    /// It was asked for from a dialog, so it lies on top of that dialog.
    pub over: bool,
    /// Somebody chose to save the manual with the keyboard. After the file
    /// dialog the button gets the cursor back.
    pub returns: bool,
    /// The file dialog has closed, and the button has no cursor yet.
    pub back_from_dialog: bool,
    /// The manual has just said something at the bottom of the window, which
    /// lies in front for as many frames as the manual needs to come back.
    pub told: u8,
    /// Somebody closed the manual in the place of a page, or went back in it.
    pub returned: bool,
}

enum Step {
    Go(Place),
    Back,
    Forward,
    Contents,
    Widen,
    Narrow,
    Close,
    Save,
    Copy(String),
}

impl Book {
    /// The text is another one now. What was found is searched again.
    pub fn turn(&mut self) {
        self.found = Default::default();
    }

    pub fn is_open(&self) -> bool {
        self.view.is_some()
    }

    pub fn is_page(&self) -> bool {
        self.view == Some(View::Page)
    }

    /// Read a place beside the page, or in the book when it is open.
    pub fn read(&mut self, place: Place) {
        if self.view.is_some() && self.place != place && !self.contents {
            self.back.push(self.here());
        }
        self.ahead.clear();
        self.view.get_or_insert(View::Beside);
        self.place = place;
        self.passing = None;
        self.arrive = 3;
        self.arrived = None;
        self.query.clear();
        self.contents = false;
    }

    /// The section in view, which is no longer the one that was asked for
    /// once somebody reads on.
    pub fn here(&self) -> Place {
        let section = match (self.passing, self.place.section) {
            // The words before the first section belong to the chapter.
            (Some(0), None) => None,
            (passing, asked) => passing.or(asked),
        };
        Place {
            section,
            ..self.place
        }
    }

    /// Open the book where it was left.
    pub fn open_page(&mut self) {
        self.view = Some(View::Page);
        self.arrive = 3;
        self.contents = false;
    }

    pub fn visit(&self) -> Visit {
        Visit {
            asked: self.place,
            seen: self.here(),
            at: (self.passing, self.read),
            back: self.back.clone(),
        }
    }

    /// Open the book again where somebody read.
    pub fn return_to(&mut self, visit: Visit) {
        self.close();
        self.open_page();
        self.place = visit.seen;
        self.back = visit.back;
        (self.passing, self.read) = visit.at;
        if self.passing.is_some() {
            (self.arrive, self.hold) = (0, 3);
        }
    }

    pub fn toggle_page(&mut self) {
        if self.is_page() {
            self.returned = true;
            self.close();
        } else {
            self.open_page();
        }
    }

    /// The same beside the page, while the page cannot make way.
    pub fn toggle_beside(&mut self) {
        if self.is_open() {
            self.close();
        } else {
            self.open_page();
            self.view = Some(View::Beside);
        }
    }

    pub fn close(&mut self) {
        self.view = None;
        self.back.clear();
        self.ahead.clear();
        self.query.clear();
        self.focus = None;
        self.back_from_dialog = false;
    }

    /// Somebody went to another page, so the book makes room for it.
    pub fn leave_page(&mut self) {
        if self.is_page() {
            self.close();
        }
    }
}

impl App {
    /// Whether the manual stands beside the page, over it or in its place.
    pub(super) fn book_shape(&self, window: f32) -> Shape {
        let Some(view) = self.shell.book.view else {
            return Shape::Closed;
        };
        // A run in progress keeps its Stop button in view.
        let running = self.running_alone();
        // A question asked from a dialog is answered on top of that dialog.
        let above = self.shell.book.over && self.dialog_open();
        if view == View::Page && !running && !above {
            return Shape::Page;
        }
        let around = 2. * SHEET_MARGIN;
        let side = if self.menu() { 0. } else { RAIL_WIDTH };
        let room = window - side - PAGE_LEAST - around;
        let wide = room.clamp(PANEL_LEAST, PANEL_MOST);
        if above || room < PANEL_LEAST && !running {
            Shape::Floating(wide.min(window - 2. * SHEET_MARGIN))
        } else {
            Shape::Docked(wide)
        }
    }

    /// A run that the page waits for, unlike a scheduled one.
    fn running_alone(&self) -> bool {
        self.job.as_ref().is_some_and(|job| !job.scheduled)
    }

    fn dialog_open(&self) -> bool {
        self.reviewing() || self.shell.covers()
    }

    /// Whether the manual keeps the keyboard to itself.
    pub(super) fn book_covers(&self, ctx: &egui::Context) -> bool {
        self.shell.book.is_page() || self.floating(ctx)
    }

    /// Questions from the last frame, F1 and Escape.
    pub(super) fn book_keys(&mut self, ctx: &egui::Context) {
        if self.picker.is_some() {
            return;
        }
        // Until the cover is gone for the toolkit too, it takes the keyboard.
        if !self.shell.book.is_open()
            && let Some(id) = self.shell.book.focus
        {
            let cover = egui::LayerId::new(Order::Foreground, Id::unique("manual-over"));
            // The key that closed it must be up, or it would press the control.
            let held = |i: &egui::InputState| i.key_down(Key::Enter) || i.key_down(Key::Space);
            if ctx.memory(|m| m.top_modal_layer()) == Some(cover) || ctx.input(held) {
                ctx.request_repaint();
            } else {
                self.shell.book.focus = None;
                ctx.memory_mut(|m| m.request_focus(id));
            }
        }
        if !self.dialog_open() {
            self.shell.book.over = false;
        }
        // The toolkit lets go of the control in use when Escape is pressed.
        if !ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.shell.book.used = ctx.memory(|m| m.focused());
        }
        let pressed = |key| ctx.input_mut(|i| i.consume_key(Modifiers::NONE, key));
        let mut asked = help::asked(ctx);
        let mut whole = false;
        // The question before the window closes lies over a manual that was
        // open already.
        let behind = self.shell.closing.is_some() && !self.shell.book.over;
        let floating = self.floating(ctx) && !behind;
        if pressed(Key::F1) {
            let shown = self.shell.book.is_page() && !self.dialog_open();
            if shown || floating {
                self.close_book(ctx);
            } else {
                let (topic, one) = help::here(ctx).unwrap_or((Topic::Window, false));
                asked = Some(topic);
                // Nobody asked for the title of a page that is scrolled.
                whole = !one;
            }
        }
        if let Some(place) = asked.and_then(Topic::place) {
            if !self.shell.book.is_open() {
                self.shell.book.left = self.shell.left();
            }
            if !floating {
                self.shell.book.focus = ctx.memory(|m| m.focused());
                self.shell.book.over = self.dialog_open();
            }
            if behind {
                ctx.move_to_top(egui::LayerId::new(
                    Order::Foreground,
                    Id::unique("manual-over"),
                ));
            }
            self.shell.book.read(place);
            if !floating && self.floating(ctx) {
                // Tab starts at the top of the manual, and not where somebody
                // left it the last time.
                self.shell.go_on_from(None);
            }
            help::reveal(ctx, asked.filter(|_| !whole));
        }
        // What was opened last closes first.
        let mine = !behind && self.floating(ctx) || !self.dialog_open();
        if self.shell.book.is_open()
            && mine
            && !egui::Popup::is_any_open(ctx)
            && pressed(Key::Escape)
        {
            if !self.floating(ctx)
                && let Some(id) = self.shell.book.used
                && self.shell.book.inside != Some(id)
            {
                ctx.memory_mut(|m| m.request_focus(id));
            }
            self.close_book(ctx);
        }
    }

    /// Open it from the search, at a place or where it was left.
    pub(super) fn open_found(&mut self, ctx: &egui::Context, place: Option<Place>) {
        if !self.shell.book.is_open() {
            self.shell.book.left = self.shell.left_under();
        }
        match place {
            Some(place) => self.shell.book.read(place),
            None => self.shell.book.open_page(),
        }
        if self.floating(ctx) {
            self.shell.go_on_from(None);
        }
    }

    /// Whether it lies over the page, and takes the keyboard.
    pub(super) fn floating(&self, ctx: &egui::Context) -> bool {
        matches!(
            self.book_shape(ctx.content_rect().width()),
            Shape::Floating(_)
        )
    }

    pub(super) fn close_book(&mut self, ctx: &egui::Context) {
        // Beside the page the manual never took the keyboard away.
        let focus = self.shell.book.focus.filter(|_| self.floating(ctx));
        let last = self.shell.left();
        let mine = last.is_none() || last == self.shell.book.inside;
        let left = self.shell.book.left.take();
        if self.shell.book.is_open() && (mine || self.floating(ctx)) {
            // Tab goes on from the page, and not from the manual that is gone.
            self.shell.go_on_from(left);
        }
        self.shell.book.returned = self.shell.book.is_page();
        self.shell.book.close();
        self.shell.book.focus = focus;
    }

    /// Go back or forward in the manual, as far as it was read. True if there was
    /// a way.
    pub(super) fn turn_book(&mut self, ctx: &egui::Context, way: Way) -> bool {
        let book = &self.shell.book;
        let (stops, step) = match way {
            Way::Back => (&book.back, Step::Back),
            Way::Forward => (&book.ahead, Step::Forward),
        };
        let known = !stops.is_empty();
        if known {
            self.book_step(ctx, step);
        }
        known
    }

    fn book_step(&mut self, ctx: &egui::Context, step: Step) {
        let book = &mut self.shell.book;
        match step {
            Step::Go(place) => book.read(place),
            Step::Back | Step::Forward => {
                let here = book.here();
                let (from, to) = match step {
                    Step::Back => (&mut book.back, &mut book.ahead),
                    _ => (&mut book.ahead, &mut book.back),
                };
                if let Some(place) = from.pop() {
                    to.push(here);
                    book.returned = book.is_page();
                    book.query.clear();
                    book.contents = false;
                    book.place = place;
                    book.passing = None;
                    book.arrive = 3;
                    book.arrived = None;
                }
            }
            Step::Contents => book.contents = !book.contents,
            Step::Widen => {
                book.place = book.here();
                book.view = Some(View::Page);
                book.contents = false;
                book.arrive = 3;
            }
            Step::Narrow => {
                book.place = book.here();
                book.view = Some(View::Beside);
                book.arrive = 3;
            }
            Step::Close => self.close_book(ctx),
            Step::Save => self.action = Some(Action::Dialog(Picker::Manual)),
            Step::Copy(address) => {
                ctx.copy_text(address);
                let done = t!("Address copied. Open it in your browser.");
                self.status = Some((done.into(), false));
                self.shell.book.told = 3;
            }
        }
    }

    /// The manual beside the page, on a sheet of its own.
    pub(super) fn book_beside(&mut self, root: &mut Ui, width: f32) {
        let c = colors(root);
        let mut step = None;
        let running = self.running_alone();
        egui::Panel::right("manual")
            .exact_size(width + SHEET_MARGIN)
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(c.chrome))
            .show(root, |ui| {
                let first = controls_so_far(ui);
                let mut sheet = ui.max_rect();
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
                    step = self.shell.book.panel(ui, !running);
                });
                if let Some((id, _)) = focus_since(ui, first) {
                    self.shell.book.inside = Some(id);
                }
            });
        if let Some(step) = step {
            self.book_step(root.ctx(), step);
        }
    }

    /// The same panel over the page of a small window, or over a dialog.
    pub(super) fn book_over(&mut self, ctx: &egui::Context, width: f32) {
        let window = ctx.content_rect();
        let area = egui::Modal::default_area(Id::unique("manual-over"))
            .order(Order::Foreground)
            .anchor(egui::Align2::RIGHT_TOP, vec2(-SHEET_MARGIN, SHEET_MARGIN));
        let mut step = None;
        let free = !self.shell.book.over;
        let modal = egui::Modal::new(Id::unique("manual-over"))
            .area(area)
            .frame(crate::overlay::surface(ctx, 0))
            .backdrop_color(crate::overlay::backdrop(ctx).gamma_multiply(0.6))
            .show(ctx, |ui| {
                let size = vec2(width, window.height() - 2. * SHEET_MARGIN - 2.);
                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
                    ui.set_clip_rect(rect.intersect(ui.clip_rect()));
                    step = self.shell.book.panel(ui, free);
                });
            });
        if modal.backdrop_response.clicked() {
            step = Some(Step::Close);
        }
        if let Some(step) = step {
            self.book_step(ctx, step);
        }
    }

    /// The manual in the place of the page.
    pub(super) fn book_page(&mut self, ui: &mut Ui) {
        let mut step = None;
        let book = &mut self.shell.book;
        let edges = Edges {
            left: PAGE_MARGIN,
            right: 14.,
        };
        let mut back = false;
        page_bar(
            ui,
            edges,
            |ui| back = name_and_back(ui, &book.back),
            |ui| {
                if icon_button(ui, Icon::Close, t!("Close the manual")).clicked() {
                    step = Some(Step::Close);
                }
                if icon_button(ui, Icon::Narrow, t!("Read beside the page")).clicked() {
                    step = Some(Step::Narrow);
                }
                if Push::new(Look::Secondary, t!("Save as PDF…"))
                    .icon(Icon::Export)
                    .show(ui)
                    .clicked()
                {
                    step = Some(Step::Save);
                }
            },
        );
        if back {
            step = Some(Step::Back);
        }
        let c = colors(ui);
        let corner = CornerRadius {
            sw: RADIUS_LARGE - 1,
            ..CornerRadius::ZERO
        };
        egui::Panel::left(Id::unique("manual-contents"))
            .exact_size(CONTENTS)
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(c.sunken).corner_radius(corner))
            .show(ui, |ui| {
                let edge = ui.max_rect();
                ui.painter().vline(
                    edge.right() - 0.5,
                    edge.y_range(),
                    Stroke::new(1.0_f32, c.line),
                );
                egui::Frame::new()
                    .inner_margin(Margin {
                        left: 14,
                        right: 14,
                        top: 14,
                        bottom: 6,
                    })
                    .show(ui, |ui| step = book.search_field(ui).or(step.take()));
                let list = if book.query.trim().is_empty() {
                    book.contents(ui)
                } else {
                    book.results(ui)
                };
                step = list.or(step.take());
            });
        let room = ui.available_width() - 2. * PAGE_MARGIN;
        let side = PAGE_MARGIN + inset(room, MEASURE).min(60.);
        let edges = Edges {
            left: side,
            right: PAGE_MARGIN + (room - MEASURE - (side - PAGE_MARGIN)).max(0.),
        };
        step = book.chapter(ui, edges, true).or(step);
        if let Some(step) = step {
            self.book_step(ui.ctx(), step);
        }
    }

    pub(super) fn book_pdf() -> Vec<u8> {
        modelshot_guide::pdf(text(), env!("CARGO_PKG_VERSION"))
    }
}

impl Book {
    /// The narrow manual: one column with its own bar on top. While the page
    /// is not `free`, because a run or a dialog holds it, nothing is offered
    /// that would take its place or cover it.
    fn panel(&mut self, ui: &mut Ui, free: bool) -> Option<Step> {
        ui.spacing_mut().item_spacing.y = 0.;
        let mut step = None;
        let mut back = false;
        let edges = Edges {
            left: 18.,
            right: 10.,
        };
        page_bar(
            ui,
            edges,
            |ui| back = name_and_back(ui, &self.back),
            |ui| {
                ui.spacing_mut().item_spacing.x = 2.;
                if icon_button(ui, Icon::Close, t!("Close the manual")).clicked() {
                    step = Some(Step::Close);
                }
                if free && icon_button(ui, Icon::Widen, t!("Read the whole manual")).clicked() {
                    step = Some(Step::Widen);
                }
                if free {
                    let save = icon_button(ui, Icon::Export, t!("Save as PDF…"));
                    if save.clicked() {
                        self.returns = save.has_focus();
                        step = Some(Step::Save);
                    } else if std::mem::take(&mut self.back_from_dialog) {
                        save.request_focus();
                    }
                }
                if toggle_icon(ui, Icon::Benchmarks, t!("Contents"), self.contents).clicked() {
                    step = Some(Step::Contents);
                }
            },
        );
        if back {
            step = Some(Step::Back);
        }
        egui::Frame::new()
            .inner_margin(Margin {
                left: 18,
                right: 18,
                top: 12,
                bottom: 4,
            })
            .show(ui, |ui| step = self.search_field(ui).or(step.take()));
        let shown = if !self.query.trim().is_empty() {
            self.results(ui)
        } else if self.contents {
            self.contents(ui)
        } else {
            let edges = Edges {
                left: 18.,
                right: 18.,
            };
            self.chapter(ui, edges, false)
        };
        shown.or(step)
    }

    fn search_field(&mut self, ui: &mut Ui) -> Option<Step> {
        let width = ui.available_width();
        // The same field beside the page and over it.
        let field = fixed(ui, Id::unique("manual-search"), |ui| {
            search(ui, &mut self.query, t!("Search the manual"), width)
        });
        // Enter opens the best match, so a search needs no pointer.
        let enter = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        if self.found.0 != self.query {
            self.found = (self.query.clone(), text().search(&self.query));
        }
        let first = self.found.1.first();
        first.filter(|_| enter).map(|hit| Step::Go(hit.place))
    }

    fn results(&self, ui: &mut Ui) -> Option<Step> {
        let c = colors(ui);
        let hits = &self.found.1;
        let mut step = None;
        list_area(ui, "manual-results", |ui| {
            if hits.is_empty() {
                ui.add_space(space::S);
                ui.horizontal(|ui| {
                    ui.add_space(10.);
                    hint(ui, t!("Nothing matches."));
                });
            }
            for (i, hit) in hits.iter().enumerate() {
                let Some(section) = text().section(hit.place) else {
                    continue;
                };
                let chapter = &text().chapters[hit.place.chapter].title;
                let id = ui.scope_id().with(("hit", i));
                let row = row(ui, id, &section.title, |ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.;
                        ui.label(words(&section.title, Weight::Medium, size::BODY, c.ink));
                        ui.label(words(chapter, Weight::Regular, size::TINY, c.muted));
                        ui.label(words(
                            &hit.excerpt,
                            Weight::Regular,
                            size::SMALL,
                            c.secondary,
                        ));
                    });
                });
                if row.clicked() {
                    step = Some(Step::Go(hit.place));
                }
            }
        });
        step
    }

    /// Every chapter with its sections. The one being read is open.
    fn contents(&mut self, ui: &mut Ui) -> Option<Step> {
        let mut step = None;
        let now = ui.input(|i| i.time);
        let here = Place {
            section: self.passing,
            ..self.place
        };
        if self.marked.is_none_or(|(place, _)| place != here) {
            self.marked = Some((here, now));
        }
        // The list follows whoever reads on, until its chapter has unfolded.
        let since = self.marked.map_or(now, |(_, since)| since);
        let follows = now - since <= f64::from(ui.style().animation_time) + 0.1;
        if follows {
            ui.ctx().request_repaint();
        }
        list_area(ui, "manual-list", |ui| {
            for (chapter, c) in text().chapters.iter().enumerate() {
                let reading = chapter == self.place.chapter;
                // A new identity when the chapter changes opens the new one.
                let id = Id::unique(("manual-chapter", chapter, reading));
                fold(
                    ui,
                    id,
                    &c.title,
                    reading,
                    |ui| {
                        let ink = colors(ui).ink;
                        ui.add(
                            egui::Label::new(words(&c.title, Weight::Medium, size::BODY, ink))
                                .wrap(),
                        );
                    },
                    |ui| {
                        for (section, s) in c.sections.iter().enumerate() {
                            let here = reading && self.passing == Some(section);
                            let entry = entry(ui, &s.title, here);
                            if here && follows {
                                let rect = entry.rect.expand2(vec2(0., 12.));
                                ui.scroll_to_rect_animation(rect, None, ScrollAnimation::none());
                            }
                            if entry.clicked() {
                                let section = Some(section);
                                step = Some(Step::Go(Place { chapter, section }));
                            }
                        }
                        ui.add_space(space::S);
                    },
                );
            }
        });
        step
    }

    /// A chapter from its first section to its last, at the place that was
    /// asked for.
    fn chapter(&mut self, ui: &mut Ui, edges: Edges, wide: bool) -> Option<Step> {
        let chapter = text().chapters.get(self.place.chapter)?;
        let c = colors(ui);
        let mut step = None;
        let now = ui.input(|i| i.time);
        let time = ui.style().animation_time;
        let arriving = self.arrive > 0;
        self.arrive = self.arrive.saturating_sub(1);
        if arriving {
            ui.ctx().request_repaint();
        }
        let arrived = *self.arrived.get_or_insert(now);
        // The heading that was asked for keeps a tint for a moment.
        let glow = if time > 0. {
            (1.6 - (now - arrived) as f32).clamp(0., 1.)
        } else {
            0.
        };
        if glow > 0. {
            ui.ctx().request_repaint();
        }
        let view = ui.available_rect_before_wrap();
        // Larger text or another width moves everything below, and a panel
        // that no longer fits beside the page starts anew over it. The words
        // that are being read stay where they are.
        let width = view.width() - edges.left - edges.right;
        let laid = Some((vec2(width, ui.ctx().zoom_factor()), ui.scope_id()));
        if self.laid != laid {
            self.hold = if self.laid.is_some() { 3 } else { 0 };
            self.marked = None;
            self.laid = laid;
        }
        if arriving {
            self.hold = 0;
        }
        let held = (self.hold > 0).then_some((self.passing, self.read));
        self.hold = self.hold.saturating_sub(1);
        if held.is_some() {
            ui.ctx().request_repaint();
        }
        let (mut passing, mut read) = (None, 0.);
        ScrollArea::vertical()
            .id_salt(("manual-chapter", self.place.chapter, wide))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                scroll_keys(ui, view);
                ui.add_space(14.);
                let mut bounds = ui.available_rect_before_wrap();
                bounds.min.x += edges.left;
                bounds.max.x -= edges.right;
                let body = egui::UiBuilder::new().max_rect(bounds);
                ui.scope_builder(body, |ui| {
                    ui.set_min_width(bounds.width());
                    follow_focus_from(ui, view.top(), |ui| {
                        ui.spacing_mut().item_spacing.y = space::S;
                        let top = if wide {
                            let ink = words(&chapter.title, Weight::Display, size::HEADLINE, c.ink);
                            ui.label(ink)
                        } else {
                            let ink = words(&chapter.title, Weight::Medium, size::SMALL, c.accent);
                            ui.label(ink)
                        };
                        if arriving && self.place.section.is_none() {
                            jump_to(ui, top.rect);
                        }
                        for (n, block) in chapter.intro.iter().enumerate() {
                            step = draw(ui, block, ("intro", n)).or(step.take());
                        }
                        let bare = chapter.intro.is_empty();
                        for (i, section) in chapter.sections.iter().enumerate() {
                            ui.add_space(if i == 0 && bare { 2. } else { 22. });
                            let wanted = self.place.section == Some(i);
                            let head = heading_of(ui, &section.title, wanted, glow);
                            if arriving && wanted {
                                // Under the name of the chapter, show that too.
                                jump_to(ui, if i == 0 && bare { top.rect } else { head });
                            }
                            for (n, block) in section.blocks.iter().enumerate() {
                                step = draw(ui, block, (i, n)).or(step.take());
                            }
                            let height = (ui.min_rect().bottom() - head.top()).max(1.);
                            if head.top() < view.top() + 60. || passing.is_none() {
                                passing = Some(i);
                                read = (view.top() - head.top()) / height;
                            }
                            if let Some((Some(section), part)) = held
                                && section == i
                            {
                                let top = head.top() + part * height;
                                let line = Rect::from_x_y_ranges(head.x_range(), top..=top);
                                let none = ScrollAnimation::none();
                                ui.scroll_to_rect_animation(line, Some(Align::TOP), none);
                            }
                        }
                        ui.add_space(28.);
                        step = turn_page(ui, text(), self.place.chapter).or(step.take());
                    });
                });
                // Room below the last section lets it reach the top as well.
                ui.add_space(view.height() * 0.6);
            });
        if held.is_none() {
            (self.passing, self.read) = (passing, read);
        }
        let read = Place {
            section: self.place.section.or(self.passing),
            ..self.place
        };
        help::reading(ui.ctx(), Some(read));
        step
    }
}

/// The title of the manual and the way back after a link. True to take it.
fn name_and_back(ui: &mut Ui, back: &[Place]) -> bool {
    title(ui, t!("Manual"));
    !back.is_empty() && icon_button(ui, Icon::Back, t!("Back")).clicked()
}

/// A scrolling list of rows, for the contents and for a search.
fn list_area(ui: &mut Ui, salt: &str, contents: impl FnOnce(&mut Ui)) {
    ScrollArea::vertical()
        .id_salt(salt)
        .auto_shrink([false, false])
        .scroll_bar_visibility(ScrollBarVisibility::VisibleWhenNeeded)
        .show(ui, |ui| {
            egui::Frame::new()
                .inner_margin(Margin::symmetric(8, 6))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 1.;
                    follow_focus(ui, contents);
                });
        });
}

/// One section in the contents.
fn entry(ui: &mut Ui, name: &str, here: bool) -> Response {
    let c = colors(ui);
    let room = ui.available_width() - 42.;
    let ink = if here { c.accent } else { c.secondary };
    let weight = if here {
        medium(size::SMALL)
    } else {
        regular(size::SMALL)
    };
    let galley = ui.painter().layout(name.to_owned(), weight, ink, room);
    let size = vec2(ui.available_width(), galley.size().y + 11.);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, here, name));
    let near = hover_fade(ui, &response);
    let painter = ui.painter();
    let area = rect.with_min_x(rect.left() + 24.);
    painter.rect_filled(area, 6, c.hover.gamma_multiply(near));
    if response.has_focus() {
        focus_ring(painter, area.shrink(1.5), 6, c);
    }
    if here {
        let bar = Rect::from_min_size(
            area.left_top() + vec2(0., 6.),
            vec2(2.5, rect.height() - 12.),
        );
        painter.rect_filled(bar, 1, c.accent);
    }
    painter.galley(area.left_top() + vec2(10., 5.5), galley, ink);
    response
}

/// The heading of a section. The one that was asked for has a mark beside it.
fn heading_of(ui: &mut Ui, name: &str, wanted: bool, glow: f32) -> Rect {
    let c = colors(ui);
    let galley = ui.painter().layout(
        name.to_owned(),
        semibold(size::TITLE),
        c.ink,
        ui.available_width(),
    );
    let size = vec2(ui.available_width(), galley.size().y + 4.);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter();
    if wanted {
        let around = rect.expand2(vec2(10., 3.));
        painter.rect_filled(around, 6, c.accent_soft.gamma_multiply(glow));
        let bar = Rect::from_min_size(
            around.left_top() + vec2(0., 4.),
            vec2(3., around.height() - 8.),
        );
        painter.rect_filled(bar, 1, c.accent);
    }
    painter.galley(rect.left_top() + vec2(0., 2.), galley, c.ink);
    rect
}

fn jump_to(ui: &Ui, rect: Rect) {
    let rect = rect.expand2(vec2(0., 14.));
    ui.scroll_to_rect_animation(rect, Some(Align::TOP), ScrollAnimation::none());
}

/// Page Up, Page Down, Home and End, while nothing is being typed.
fn scroll_keys(ui: &mut Ui, view: Rect) {
    let ctx = ui.ctx();
    if ctx.text_edit_focused() || !ctx.memory(|m| m.allows_interaction(ui.layer_id())) {
        return;
    }
    let pressed = |key| ui.input_mut(|i| i.consume_key(Modifiers::NONE, key));
    let page = view.height() * 0.85;
    let far = 1e6;
    for (key, distance) in [
        (Key::PageDown, -page),
        (Key::PageUp, page),
        (Key::End, -far),
        (Key::Home, far),
    ] {
        if pressed(key) {
            ui.scroll_with_delta(vec2(0., distance));
        }
    }
}

/// The way to the chapters before and after this one.
fn turn_page(ui: &mut Ui, manual: &Manual, chapter: usize) -> Option<Step> {
    let mut step = None;
    divider(ui);
    ui.add_space(space::XS);
    let around = [
        (chapter.checked_sub(1), Icon::Back),
        (Some(chapter + 1), Icon::Forward),
    ];
    for (at, icon) in around {
        let Some((chapter, next)) = at.and_then(|i| Some((i, manual.chapters.get(i)?))) else {
            continue;
        };
        let name = if icon == Icon::Back {
            t!("Previous: {chapter}", chapter = next.title)
        } else {
            t!("Next: {chapter}", chapter = next.title)
        };
        if Push::new(Look::Quiet, &name).icon(icon).show(ui).clicked() {
            step = Some(Step::Go(Place {
                chapter,
                section: None,
            }));
        }
    }
    step
}

/// One block of the text. Returns where a link in it leads.
fn draw(ui: &mut Ui, block: &Block, salt: impl std::hash::Hash + std::fmt::Debug) -> Option<Step> {
    let c = colors(ui);
    ui.push_id(salt, |ui| match block {
        Block::Paragraph(spans) => rich(ui, spans, size::BODY, c.ink),
        Block::Bullets(items) => {
            let mut step = None;
            for item in items {
                step = beside_sign(ui, "•", item).or(step);
            }
            step
        }
        Block::Steps(items) => {
            let mut step = None;
            for (i, item) in items.iter().enumerate() {
                step = beside_sign(ui, &format!("{}.", i + 1), item).or(step);
            }
            step
        }
        Block::Warning(spans) => {
            let mut step = None;
            callout_frame(ui, Tone::Warn, |ui| {
                step = rich(ui, spans, size::BODY, c.ink);
            });
            step
        }
        Block::Code(code) => {
            let id = ui.scope_id().with("code");
            crate::reader::code(ui, id, code, None);
            None
        }
        Block::Table { head, rows } => match rows.as_slice() {
            // The facts about an option read better as a list of their own.
            [row] => facts(ui, head, row),
            _ => table(ui, head, rows),
        },
    })
    .inner
}

fn beside_sign(ui: &mut Ui, sign: &str, item: &[Span]) -> Option<Step> {
    let c = colors(ui);
    let mut step = None;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.;
        let (rect, _) = ui.allocate_exact_size(vec2(20., LINE), Sense::hover());
        ui.painter().text(
            pos2(rect.left() + 3., rect.center().y),
            egui::Align2::LEFT_CENTER,
            sign,
            regular(size::BODY),
            c.muted,
        );
        ui.vertical(|ui| step = rich(ui, item, size::BODY, c.ink));
    });
    step
}

/// The height of a line of running text.
const LINE: f32 = 19.;

fn job(ui: &Ui, spans: &[Span], size: f32, ink: egui::Color32, room: f32) -> LayoutJob {
    let c = colors(ui);
    let mut job = LayoutJob {
        wrap: TextWrapping {
            max_width: room,
            ..Default::default()
        },
        ..Default::default()
    };
    let height = if size == size::BODY { LINE } else { 16. };
    for span in spans {
        let (font, color) = match span {
            Span::Text(_) => (regular(size), ink),
            Span::Bold(_) => (semibold(size), ink),
            Span::Code(_) => (egui::FontId::monospace(size::SMALL), ink),
            Span::Link { .. } => (regular(size), c.accent),
        };
        let mut format = TextFormat {
            line_height: Some(height),
            ..TextFormat::simple(font, color)
        };
        if matches!(span, Span::Code(_)) {
            format.background = c.hover;
        }
        job.append(span.text(), 0., format);
    }
    job
}

/// A paragraph that can be selected and copied, with links that react to the
/// pointer and the keyboard. Returns where a chosen link leads.
fn rich(ui: &mut Ui, spans: &[Span], size: f32, ink: egui::Color32) -> Option<Step> {
    let c = colors(ui);
    let job = job(ui, spans, size, ink, ui.available_width());
    let (origin, shown, label) = egui::Label::new(job)
        .wrap()
        .selectable(true)
        .layout_in_ui(ui);
    if ui.is_rect_visible(label.rect) {
        LabelSelectionState::label_text_selection(
            ui,
            &label,
            origin,
            shown.clone(),
            ink,
            Stroke::NONE,
        );
    }
    let mut step = None;
    let mut from = 0;
    for (i, span) in spans.iter().enumerate() {
        let to = from + span.text().chars().count();
        if let Span::Link { text, target } = span {
            let parts = pieces(&shown, from..to);
            let id = label.id.with(("link", i));
            let whole = parts.iter().copied().reduce(Rect::union);
            let Some(whole) = whole.map(|r| r.translate(origin.to_vec2())) else {
                continue;
            };
            let mut hovered = false;
            let mut clicked = false;
            // One stop for the keyboard, also when the link is on two lines.
            let link = ui.interact(whole, id, Sense::focusable_noninteractive());
            link.widget_info(|| WidgetInfo::labeled(Role::Link, true, text));
            for (n, part) in parts.iter().enumerate() {
                let area = part.translate(origin.to_vec2());
                let part = ui.interact(area, id.with(n), Sense::CLICK);
                hovered |= part.hovered();
                clicked |= part.clicked();
                part.on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text(match target.strip_prefix('#') {
                        Some(_) => t!("Go to this section"),
                        None => target,
                    });
            }
            let strength = if hovered || link.has_focus() { 1. } else { 0.4 };
            for part in &parts {
                let area = part.translate(origin.to_vec2());
                let stroke = Stroke::new(1.0_f32, c.accent.gamma_multiply(strength));
                let y = area.bottom() - 2.5;
                ui.painter().hline(area.x_range(), y, stroke);
                if link.has_focus() {
                    focus_ring(ui.painter(), area.expand2(vec2(2., 0.)), 4, c);
                }
            }
            let entered = link.has_focus()
                && ui.input_mut(|i| {
                    i.consume_key(Modifiers::NONE, Key::Enter)
                        || i.consume_key(Modifiers::NONE, Key::Space)
                });
            if clicked || entered {
                step = match target.strip_prefix('#') {
                    Some(_) => manual_place(target).map(Step::Go),
                    None => Some(Step::Copy(target.clone())),
                };
            }
        }
        from = to;
    }
    step
}

fn manual_place(target: &str) -> Option<Place> {
    text().find(target)
}

/// The areas that a range of letters covers, one on every line.
fn pieces(galley: &egui::Galley, wanted: std::ops::Range<usize>) -> Vec<Rect> {
    let mut found = Vec::new();
    let mut at = 0;
    for row in &galley.rows {
        let end = at + row.glyphs.len();
        let from = wanted.start.max(at);
        let to = wanted.end.min(end);
        if from < to {
            let mut glyphs = &row.glyphs[from - at..to - at];
            // The space where a line breaks is not part of the link.
            while let [rest @ .., last] = glyphs
                && last.chr == ' '
            {
                glyphs = rest;
            }
            if let (Some(first), Some(last)) = (glyphs.first(), glyphs.last()) {
                let area = row.rect();
                let left = row.pos.x + first.pos.x;
                let right = row.pos.x + last.pos.x + last.advance_width;
                found.push(Rect::from_min_max(
                    pos2(left, area.top()),
                    pos2(right, area.bottom()),
                ));
            }
        }
        at = end + usize::from(row.ends_with_newline);
    }
    found
}

/// The default of an option, what it allows and where it is kept.
fn facts(ui: &mut Ui, head: &[Vec<Span>], row: &[Vec<Span>]) -> Option<Step> {
    let c = colors(ui);
    let mut step = None;
    egui::Frame::new()
        .fill(c.sunken)
        .corner_radius(9)
        .inner_margin(Margin::symmetric(12, 9))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 5.;
            let key = (ui.available_width() * 0.42).min(190.);
            for (i, (name, value)) in head.iter().zip(row).enumerate() {
                ui.push_id(i, |ui| {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.;
                        ui.allocate_ui(vec2(key, 0.), |ui| {
                            ui.set_width(key);
                            let name = plain(name);
                            ui.label(words(name, Weight::Regular, size::SMALL, c.muted));
                        });
                        ui.vertical(|ui| {
                            step = rich(ui, value, size::SMALL, c.ink).or(step.take());
                        });
                    });
                });
            }
        });
    step
}

fn table(ui: &mut Ui, head: &[Vec<Span>], rows: &[Vec<Vec<Span>>]) -> Option<Step> {
    const PAD: f32 = 12.;
    let c = colors(ui);
    let room = ui.available_width();
    let widths = shares_of(ui, head, rows, room, PAD);
    let mut step = None;
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 0.;
        let all = std::iter::once(head).chain(rows.iter().map(Vec::as_slice));
        for (n, row) in all.enumerate() {
            ui.add_space(5.);
            let (area, _) = arranged(ui, &widths, 0., |ui, i| {
                let Some(cell) = row.get(i) else {
                    return;
                };
                ui.set_max_width(widths[i] - PAD);
                ui.push_id(("cell", n), |ui| {
                    if n == 0 {
                        let name = plain(cell);
                        ui.label(words(name, Weight::Medium, size::SMALL, c.muted));
                    } else {
                        step = rich(ui, cell, size::SMALL, c.ink).or(step.take());
                    }
                });
            });
            ui.add_space(5.);
            let line = if n == 0 { c.line_strong } else { c.line };
            let y = area.bottom() + 5.;
            ui.painter().hline(
                area.left()..=area.left() + room,
                y,
                Stroke::new(1.0_f32, line),
            );
        }
    });
    step
}

/// Share the room of a table among its columns. Each one gets the width of
/// its longest word, and what is left goes to the ones with more to say.
fn shares_of(
    ui: &Ui,
    head: &[Vec<Span>],
    rows: &[Vec<Vec<Span>>],
    room: f32,
    pad: f32,
) -> Vec<f32> {
    let mut least = vec![0_f32; head.len()];
    let mut wants = vec![0_f32; head.len()];
    let all = std::iter::once(head).chain(rows.iter().map(Vec::as_slice));
    for row in all {
        for (i, cell) in row.iter().enumerate().take(head.len()) {
            let line = job(ui, cell, size::SMALL, c_ink(ui), f32::INFINITY);
            let line = ui.fonts_mut(|f| f.layout_job(line));
            wants[i] = wants[i].max(line.size().x + pad);
            least[i] = least[i].max(longest_word(&line).ceil() + pad);
        }
    }
    let total: f32 = wants.iter().sum();
    if total <= room {
        let spare = (room - total) / head.len().max(1) as f32;
        return wants.iter().map(|w| w + spare).collect();
    }
    // Too many long words. The widest columns share what the others leave, so
    // that a short word in a narrow column stays whole.
    if least.iter().sum::<f32>() > room {
        let mut order: Vec<_> = (0..least.len()).collect();
        order.sort_by(|a, b| least[*a].total_cmp(&least[*b]));
        let mut left = room;
        for (done, i) in order.iter().enumerate() {
            least[*i] = least[*i].min(left / (least.len() - done) as f32);
            left -= least[*i];
        }
    }
    let spare = (room - least.iter().sum::<f32>()).max(0.);
    let pull: Vec<f32> = wants
        .iter()
        .zip(&least)
        .map(|(want, least)| (want - least).max(0.).sqrt())
        .collect();
    let pulls = pull.iter().sum::<f32>().max(1.);
    let shared = least.iter().zip(&pull).map(|(l, p)| l + spare * p / pulls);
    let shared: Vec<f32> = shared.collect();
    let scale = (room / shared.iter().sum::<f32>()).min(1.);
    shared.iter().map(|w| w * scale).collect()
}

/// The width of the longest piece of a text without a space in it.
fn longest_word(line: &egui::Galley) -> f32 {
    let mut longest = 0_f32;
    for row in &line.rows {
        let mut start = None;
        for glyph in &row.glyphs {
            if glyph.chr.is_whitespace() {
                start = None;
                continue;
            }
            let from: f32 = *start.get_or_insert(glyph.pos.x);
            longest = longest.max(glyph.pos.x + glyph.advance_width - from);
        }
    }
    longest
}

fn c_ink(ui: &Ui) -> egui::Color32 {
    colors(ui).ink
}
