//! What a new person gets: a short tour of the real screens on a simulated
//! example, and a list of first steps that ticks itself off. Neither starts a
//! run nor grants a permission.
use super::*;
use crate::icons::{self, Icon};
use crate::overlay::surface;
use eframe::egui::{
    self, Align2, Id, Key, LayerId, Modifiers, Order, Rect, Stroke, StrokeKind, Ui, Vec2, pos2,
    vec2,
};

/// A place on a page that the tour points at.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Anchor {
    Headline,
    Scores,
    Certainty,
    Answers,
    Evidence,
    Recheck,
    Form,
    Summary,
}

pub(super) struct Step {
    at: Anchor,
    pub title: &'static str,
}

pub(super) const STEPS: [Step; 8] = [
    Step {
        at: Anchor::Headline,
        title: mark!("Comparison result"),
    },
    Step {
        at: Anchor::Scores,
        title: mark!("Replay and Fresh scores"),
    },
    Step {
        at: Anchor::Certainty,
        title: mark!("Interpreting score changes"),
    },
    Step {
        at: Anchor::Answers,
        title: mark!("Changes by question"),
    },
    Step {
        at: Anchor::Evidence,
        title: mark!("Evidence for one answer"),
    },
    Step {
        at: Anchor::Recheck,
        title: mark!("Rechecks"),
    },
    Step {
        at: Anchor::Form,
        title: mark!("New snapshot"),
    },
    Step {
        at: Anchor::Summary,
        title: mark!("Review before sending"),
    },
];

impl Step {
    fn text(&self) -> String {
        match self.at {
            Anchor::Headline => t!(
                "This example compares two simulated snapshots of the same model: the baseline and a recheck a week later. A snapshot stores each question with the model’s answer and its score."
            )
            .into(),
            Anchor::Scores => t!(
                "{replay} repeats the same questions. This example has only those. Many benchmarks also have {fresh}, with new questions of the same kind, so a memorized answer does not help.",
                replay = t!("Replay"),
                fresh = t!("Fresh")
            ),
            Anchor::Certainty => t!(
                "Models can give different answers to the same question, so scores move a little on their own. “{change}” means that the difference is larger than random variation usually explains. “{unclear}” means that it could be random variation. The test does not tell why a score changed. Recheck to confirm.",
                change = t!("Change detected"),
                unclear = t!("No clear change")
            ),
            Anchor::Answers => t!(
                "Each square is one question. Arrows show whether it scored higher or lower than in the baseline. Select a square to open the answer."
            )
            .into(),
            Anchor::Evidence => t!(
                "The question, the expected answer, both responses and the reason for each lost point."
            )
            .into(),
            Anchor::Recheck => t!(
                "{recheck} repeats the questions of the open snapshot and compares the answers. {schedule} runs rechecks at an interval while Modelshot is open.",
                recheck = t!("Recheck" as action),
                schedule = t!("Schedule")
            ),
            Anchor::Form => t!(
                "Select a provider, a model and a benchmark. Cloud providers require an API key and may charge your account."
            )
            .into(),
            Anchor::Summary => t!(
                "The summary shows the number of questions and their destination. Cloud runs require your authorization."
            )
            .into(),
        }
    }
}

pub(super) struct Tour {
    step: usize,
    /// What was open, to put it back when the tour is over.
    page: Page,
    tab: results::Tab,
    alone: bool,
    current: Option<Arc<Opened>>,
    baseline: Option<Arc<Opened>>,
    /// The baseline of a simulated example, until the reader leaves it.
    example: Option<Arc<Opened>>,
}

/// The anchor that the tour needs. The page scrolls to it on arrival.
#[derive(Clone, Copy)]
struct Wanted {
    anchor: Anchor,
    arriving: bool,
}

fn wanted_id() -> Id {
    Id::unique("tour-wanted")
}

fn found_id() -> Id {
    Id::unique("tour-found")
}

/// Tell the tour where something is. Costs nothing while there is none.
pub(super) fn mark(ui: &Ui, anchor: Anchor, rect: Rect) {
    let Some(wanted) = ui.data(|d| d.get_temp::<Wanted>(wanted_id())) else {
        return;
    };
    if wanted.anchor != anchor {
        return;
    }
    if wanted.arriving {
        // The part above the fold matters most in something very tall.
        let room = ui.clip_rect().height();
        let mut shown = rect.expand(space::XXL);
        shown.max.y = shown.max.y.min(shown.min.y + room);
        ui.scroll_to_rect(shown, None);
    }
    let pass = ui.ctx().cumulative_pass_nr();
    let visible = rect.intersect(ui.clip_rect().expand(space::S));
    ui.data_mut(|d| d.insert_temp(found_id(), (pass, visible)));
}

/// What the tour points at.
#[cfg(test)]
pub(super) fn spot(ctx: &egui::Context) -> Option<Rect> {
    ctx.data(|d| d.get_temp::<(u64, Rect)>(found_id()))
        .map(|(_, rect)| rect)
        .filter(|rect| rect.is_positive())
}

/// The same for everything that `contents` draws.
pub(super) fn around<R>(ui: &mut Ui, anchor: Anchor, contents: impl FnOnce(&mut Ui) -> R) -> R {
    let drawn = ui.scope(contents);
    mark(ui, anchor, drawn.response.rect);
    drawn.inner
}

/// Where a card of this size covers neither the window's edge nor what it
/// explains. Without such a place it stands at the bottom of the window.
fn place(spot: Rect, size: Vec2, window: Rect) -> Rect {
    const GAP: f32 = 12.;
    let inside = window.shrink(GAP);
    let x = spot.left().min(inside.right() - size.x).max(inside.left());
    let y = spot.top().min(inside.bottom() - size.y).max(inside.top());
    [
        pos2(x, spot.bottom() + GAP),
        pos2(x, spot.top() - GAP - size.y),
        pos2(spot.right() + GAP, y),
        pos2(spot.left() - GAP - size.x, y),
    ]
    .into_iter()
    .map(|corner| Rect::from_min_size(corner, size))
    .find(|card| inside.contains_rect(*card))
    .unwrap_or_else(|| {
        let corner = pos2(inside.right() - size.x, inside.bottom() - size.y);
        Rect::from_min_size(corner, size)
    })
}

impl App {
    /// Open the simulated example and start pointing at things.
    pub(super) fn take_tour(&mut self) -> Result<()> {
        if self.job.as_ref().is_some_and(|job| !job.scheduled) {
            return Err(t!("Wait until the current run has finished.").into());
        }
        // The form of a recheck is put away for the tour, and with it the
        // review of what it would ask.
        let recheck = self.draft.is_some() && self.current.is_some();
        let example = if self.draft.is_none() && self.replaced.is_some() {
            self.baseline.clone()
        } else {
            None
        };
        self.restore_draft();
        let page = match self.page {
            Page::Confirm { schedule: true } => Page::Schedule,
            Page::New | Page::Confirm { .. } if recheck => Page::Inspect,
            Page::Confirm { .. } => Page::New,
            page => page,
        };
        let tour = Tour {
            step: 0,
            page,
            tab: self.reading.tab,
            alone: self.shell.alone,
            current: self.current.clone(),
            baseline: self.baseline.clone(),
            example,
        };
        self.perform(Action::Demo)?;
        self.shell.tour = Some(tour);
        Ok(())
    }

    /// Bring up the page that a step talks about.
    fn tour_page(&mut self, at: Anchor) {
        match at {
            // Not `navigate`, which puts the reader's own baseline back. A step
            // back still needs the two runs of the example.
            Anchor::Form | Anchor::Summary => {
                self.page = Page::New;
                self.status = None;
            }
            Anchor::Evidence => {
                self.page = Page::Compare;
                self.reading.open(None, None);
            }
            _ => {
                self.page = Page::Compare;
                self.reading.tab = results::Tab::Overview;
            }
        }
    }

    pub(super) fn tour(&mut self, ctx: &egui::Context) {
        let Some(tour) = &self.shell.tour else {
            return;
        };
        let index = tour.step;
        let step = &STEPS[index];
        let last = index + 1 == STEPS.len();
        let known = ctx
            .data(|d| d.get_temp::<Wanted>(wanted_id()))
            .filter(|wanted| wanted.anchor == step.at);
        // The page has to be drawn before it can be pointed at.
        let ahead = known.is_none();
        let arrived = known.is_some_and(|wanted| wanted.arriving);
        ctx.data_mut(|d| {
            let (anchor, arriving) = (step.at, ahead);
            d.insert_temp(wanted_id(), Wanted { anchor, arriving });
        });
        if ahead {
            self.tour_page(step.at);
            ctx.request_discard(same!("the tour turned to another page"));
            ctx.request_repaint();
        }
        let pass = ctx.cumulative_pass_nr();
        let window = ctx.content_rect();
        let found = ctx
            .data(|d| d.get_temp::<(u64, Rect)>(found_id()))
            .filter(|(at, rect)| *at == pass && rect.is_positive())
            .map(|(_, rect)| rect.expand(6.).intersect(window.shrink(3.)));
        let spot = found.unwrap_or(Rect::from_center_size(window.center(), Vec2::ZERO));
        let c = if ctx.global_style().visuals.dark_mode {
            &DARK
        } else {
            &LIGHT
        };
        dim(ctx, window, spot, c);

        // A click beside the card takes the cursor from its button.
        let free = ctx.memory(|m| m.focused().is_none());

        let id = Id::unique("tour");
        let size = ctx
            .memory(|m| m.area_rect(id))
            .map_or(vec2(360., 180.), |r| r.size());
        let corner = place(spot, size, window).min - window.min;
        let area = egui::Modal::default_area(id).anchor(Align2::LEFT_TOP, corner);
        let modal = egui::Modal::new(id)
            .area(area)
            .frame(surface(ctx, 16))
            // The page is dimmed above, around what the card explains.
            .backdrop_color(egui::Color32::TRANSPARENT)
            .show(ctx, |ui| {
                help::about(ui, Topic::Tour, |ui| {
                    ui.set_width(328_f32.min(window.width() - 80.));
                    ui.spacing_mut().item_spacing.y = space::S;
                    let mut go = Go::Stay;
                    egui::Sides::new().height(CONTROL).show(
                        ui,
                        |ui| {
                            let steps = STEPS.len();
                            small(ui, t!("{step} of {steps}", step = index + 1, steps))
                        },
                        |ui| {
                            if icon_button(ui, Icon::Close, t!("End the tour")).clicked() {
                                go = Go::Leave;
                            }
                        },
                    );
                    let name = say(step.title);
                    let name = (&*name, Topic::Tour).into();
                    help::named(ui, name, 26., |ui, text| title(ui, text));
                    ui.label(words(
                        step.text(),
                        Weight::Regular,
                        size::BODY,
                        colors(ui).secondary,
                    ));
                    ui.add_space(space::XS);
                    let (previous, next) = egui::Sides::new().height(CONTROL + 2.).show(
                        ui,
                        |ui| index > 0 && quiet(ui, t!("Previous" as step)).clicked(),
                        |ui| {
                            let name = if last {
                                t!("Finish" as action)
                            } else {
                                t!("Next" as step)
                            };
                            let next = primary(ui, name);
                            if ahead || arrived {
                                next.request_focus();
                            }
                            next.clicked()
                        },
                    );
                    if previous {
                        go = Go::Previous;
                    } else if next {
                        go = Go::Next;
                    }
                    help::page(ui, ui.min_rect(), Topic::Tour);
                    go
                })
            });
        // The keys belong to the manual while it lies over the card.
        let covered = self.floating(ctx);
        let pressed = |key| !covered && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, key));
        let go = if pressed(Key::Escape) {
            Go::Leave
        } else if pressed(Key::ArrowRight) || free && pressed(Key::Enter) {
            Go::Next
        } else if pressed(Key::ArrowLeft) {
            Go::Previous
        } else {
            modal.inner
        };
        match go {
            Go::Stay => {}
            Go::Leave => self.end_tour(ctx, false),
            Go::Next if last => {
                self.interface.tour_taken = true;
                self.end_tour(ctx, true);
                self.status = Some((
                    t!(
                        "Tour finished. You can start it again from {tools}.",
                        tools = t!("Tools")
                    ),
                    false,
                ));
            }
            Go::Next => self.turn(index + 1),
            Go::Previous => self.turn(index.saturating_sub(1)),
        }
    }

    pub(super) fn turn(&mut self, step: usize) {
        if let Some(tour) = &mut self.shell.tour {
            tour.step = step;
        }
    }

    /// After the last step the form for a first snapshot stays open. Someone
    /// who leaves early goes back to what was open, or can look around in the
    /// example when nothing was.
    pub(super) fn end_tour(&mut self, ctx: &egui::Context, finished: bool) {
        if let Some(tour) = self.shell.tour.take() {
            let had = tour.current.is_some()
                || tour.baseline.is_some()
                || !self.history.entries.is_empty();
            if finished || had {
                self.current = tour.current;
                self.baseline = tour.baseline;
                self.replaced = None;
                self.reading = Default::default();
                self.shell.alone = tour.alone;
            }
            if had && !finished {
                self.page = tour.page;
                self.reading.tab = tour.tab;
                if let Some(example) = tour.example {
                    self.replaced = Some(self.baseline.replace(example));
                }
            }
            if finished || had {
                self.update_comparison();
            } else if self.page == Page::New {
                self.restore_draft();
            }
        }
        ctx.data_mut(|d| {
            d.remove::<Wanted>(wanted_id());
            d.remove::<(u64, Rect)>(found_id());
        });
    }

    /// What is worth doing first, until it is done or hidden. Someone with
    /// more than a few snapshots has found the way already.
    pub(super) fn first_steps(&mut self, ui: &mut Ui) {
        const FEW: usize = 5;
        let entries = &self.history.entries;
        if self.interface.steps_hidden || entries.is_empty() || entries.len() > FEW {
            return;
        }
        let repeated = entries.iter().any(|e| e.kind == same!("Recheck"));
        let written = self.interface.benchmark_written;
        let steps = [
            (
                self.interface.tour_taken,
                t!("Take the tour"),
                t!("Uses a simulated example."),
            ),
            (true, t!("Take a snapshot"), ""),
            (
                repeated,
                t!("Recheck it"),
                t!("Repeat the questions and compare the answers."),
            ),
            (
                written,
                t!("Write your own questions"),
                t!("Create a benchmark with your own questions."),
            ),
        ];
        let done = steps.iter().filter(|(done, ..)| *done).count();
        if done == steps.len() {
            return;
        }
        let mut chosen = None;
        let mut hide = false;
        egui::Sides::new().height(CONTROL).show(
            ui,
            |ui| {
                headed(ui, t!("First steps"), Topic::FirstSteps);
                small(ui, t!("{done} of {steps} done", done, steps = steps.len()));
            },
            |ui| {
                hide = quiet(ui, t!("Hide")).about(ui, Topic::FirstSteps).clicked();
            },
        );
        let rows = |ui: &mut Ui| {
            for (i, (done, name, detail)) in steps.into_iter().enumerate() {
                if i > 0 {
                    list_divider(ui);
                }
                if step_row(ui, done, name, detail) {
                    chosen = Some(i);
                }
            }
        };
        help::about(ui, Topic::FirstSteps, |ui| list(ui, rows));
        ui.add_space(space::M);
        if hide {
            self.interface.steps_hidden = true;
        }
        let result = match chosen {
            Some(0) => self.take_tour(),
            Some(2) => self.recheck_latest(),
            Some(3) => {
                self.write_benchmark();
                Ok(())
            }
            _ => Ok(()),
        };
        if let Err(e) = result {
            self.fail(&*e);
        }
    }

    /// The form that repeats the newest snapshot. It still has to be sent.
    fn recheck_latest(&mut self) -> Result<()> {
        let newest = self
            .history
            .entries
            .last()
            .ok_or(mark!("Take a snapshot first."))?;
        let opened = Arc::new(Opened::load(newest.path.clone())?);
        self.set_current(opened);
        self.perform(Action::Recheck)
    }
}

enum Go {
    Stay,
    Next,
    Previous,
    Leave,
}

/// Darken all of the window but one part, and outline that part.
fn dim(ctx: &egui::Context, window: Rect, spot: Rect, c: &Palette) {
    let layer = LayerId::new(Order::Middle, Id::unique("tour-dim"));
    let painter = ctx.layer_painter(layer);
    if !spot.is_positive() {
        painter.rect_filled(window, 0, c.backdrop);
        return;
    }
    // One mesh. The soft edges of four separate shapes would leave lines where
    // they meet.
    let mut shade = egui::Mesh::default();
    let (across, down) = (window.x_range(), spot.y_range());
    for part in [
        Rect::from_x_y_ranges(across, window.top()..=spot.top()),
        Rect::from_x_y_ranges(across, spot.bottom()..=window.bottom()),
        Rect::from_x_y_ranges(window.left()..=spot.left(), down),
        Rect::from_x_y_ranges(spot.right()..=window.right(), down),
    ] {
        if part.is_positive() {
            shade.add_colored_rect(part, c.backdrop);
        }
    }
    painter.add(shade);
    // Rounded just as much as the line can cover of the square corner.
    painter.rect_stroke(spot, 4, Stroke::new(2.0_f32, c.accent), StrokeKind::Outside);
}

fn step_row(ui: &mut Ui, done: bool, name: &str, detail: &str) -> bool {
    let c = colors(ui);
    let contents = |ui: &mut Ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(18., 18.), egui::Sense::hover());
        let painter = ui.painter();
        if done {
            painter.circle_filled(rect.center(), 8., c.good_soft);
            icons::paint_at(painter, rect.center(), 11., Icon::Check, c.good);
        } else {
            let stroke = Stroke::new(1.3_f32, c.control);
            painter.circle_stroke(rect.center(), 7.3, stroke);
        }
        egui::Sides::new().shrink_left().truncate().show(
            ui,
            |ui| {
                let ink = if done { c.muted } else { c.ink };
                ui.label(words(name, Weight::Medium, size::BODY, ink));
                if !done {
                    small(ui, detail);
                }
            },
            |ui| {
                if !done {
                    icons::icon(ui, Icon::Forward, 14., c.muted);
                }
            },
        );
    };
    let id = Id::unique(("first-step", name));
    if done {
        // Nothing left to press, at the height of the other rows.
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(10, 7))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.set_min_height(24.);
                    contents(ui);
                });
            });
        return false;
    }
    row(ui, id, name, contents)
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_card_stands_beside_what_it_explains() {
        let window = Rect::from_min_size(pos2(0., 0.), vec2(1000., 700.));
        let size = vec2(340., 180.);
        for spot in [
            Rect::from_min_size(pos2(30., 40.), vec2(500., 60.)),
            Rect::from_min_size(pos2(900., 20.), vec2(90., 30.)),
            Rect::from_min_size(pos2(30., 560.), vec2(900., 120.)),
            Rect::from_min_size(pos2(250., 10.), vec2(300., 680.)),
            Rect::from_min_size(pos2(500., 10.), vec2(480., 680.)),
        ] {
            let card = place(spot, size, window);
            assert!(window.contains_rect(card), "{spot:?}: {card:?}");
            assert!(!card.intersects(spot), "{spot:?}: {card:?}");
        }
        // Something as large as the window has to be covered in part.
        let card = place(window, size, window);
        assert!(window.contains_rect(card));
    }
}
