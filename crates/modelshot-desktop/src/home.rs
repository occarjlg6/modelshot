//! The first page: what the application is for, and then the models that
//! somebody checks, each with what its newest check says.
use super::*;
use crate::brands::Mark;
use crate::icons::{self, Icon};
use crate::outcome::{Bar, Finding, Outcome, bar_rows};
use crate::shell::{Edges, page_bar, scroll_page};
use eframe::egui::{self, Align2, Id, Rect, Role, Sense, Ui, WidgetInfo, pos2, vec2};
use modelshot_engine::view::View;
use std::collections::BTreeMap;

const WIDTH: f32 = 860.;
const ROW: f32 = 64.;
/// How long the list may read files in one frame. The rest follows in the next.
const READING: Duration = Duration::from_millis(25);

/// What the list knows about the newest check of a model.
struct Told {
    /// Nothing for a file of the first version, or one that is gone.
    outcome: Option<Outcome>,
    /// It repeats another check, which may not be on this computer any more.
    repeats: bool,
}

/// What the rows say, by the check that they show. Read once, because every one
/// takes the answers of two files.
#[derive(Default)]
pub(super) struct Board {
    told: BTreeMap<String, Told>,
    /// The saved baseline when the rows were read, which some compare with.
    pinned: Option<String>,
}

impl Board {
    /// The files changed, or there are others.
    pub fn forget(&mut self) {
        self.told.clear();
    }
}

/// Checks of the same model with the same questions, by the names that the list
/// shows. Two rows that look the same would help nobody.
pub(super) fn group(entry: &Entry) -> (&str, &str, Option<&str>, bool) {
    let questions = entry.benchmark.as_deref();
    (&entry.provider, &entry.model, questions, entry.simulated)
}

/// The newest check of every model, the one that was checked last first. A run
/// that was stopped does not hide the whole one before it.
fn newest(entries: &[Entry]) -> Vec<&Entry> {
    let mut found: Vec<&Entry> = Vec::new();
    for entry in entries.iter().rev() {
        match found.iter_mut().find(|known| group(known) == group(entry)) {
            Some(known) if known.gaps() && !entry.gaps() => *known = entry,
            Some(_) => {}
            None => found.push(entry),
        }
    }
    found.sort_by_key(|entry| std::cmp::Reverse(entry.time_ms));
    found
}

impl App {
    /// The saved baseline of the application, also while the page has another.
    pub(super) fn own_baseline(&self) -> Option<&Arc<Opened>> {
        match &self.replaced {
            Some(own) => own.as_ref(),
            None => self.baseline.as_ref(),
        }
    }

    /// The check that this one is compared with: the one that somebody chose for
    /// this model, the one that it repeats, or the first with these questions.
    /// Always the same one, so a model that gets a little worse each time does
    /// not go unnoticed.
    pub(super) fn earlier(&self, opened: &Opened) -> Option<(Arc<Opened>, Comparison)> {
        let (record, entry) = (opened.study()?, &opened.entry);
        let compared = |base: Arc<Opened>| {
            if base.entry.id == entry.id || base.entry.time_ms > entry.time_ms {
                return None;
            }
            let cmp = analysis::compare(base.study()?, record, None, 0.05).ok()?;
            (!cmp.regraded_copy).then_some((base, cmp))
        };
        let pinned = self.own_baseline().cloned();
        let pinned = pinned.filter(|base| group(&base.entry) == group(entry));
        if let Some(found) = pinned.and_then(compared) {
            return Some(found);
        }
        // Asked of another model, the questions are a first check of this one.
        let repeated = self.repeats_of(record, entry);
        let repeated = repeated.filter(|base| group(&base.entry) == group(entry));
        if let Some(found) = repeated.and_then(compared) {
            return Some(found);
        }
        let first = self.history.entries.iter().find(|e| {
            e.series.is_some() && e.series == entry.series && e.time_ms <= entry.time_ms
        })?;
        compared(Arc::new(Opened::load(first.path.clone()).ok()?))
    }

    /// The check whose questions a run repeated. A review and a recovered run
    /// name the file that they come from, and that one may repeat a check.
    fn repeats_of(&self, record: &Record, entry: &Entry) -> Option<Arc<Opened>> {
        let mut parent = record.run().parent_id.clone()?;
        let mut kind = entry.kind.clone();
        // Every step leads to an older file. Reviews of reviews are few.
        for _ in 0..20 {
            let found = self.repeated(&parent)?;
            if kind == same!("Recheck") {
                return Some(found);
            }
            parent = found.study()?.run().parent_id.clone()?;
            kind.clone_from(&found.entry.kind);
        }
        None
    }

    /// Open a check with the one that it is compared with, if there is one. The
    /// saved baseline stays as it is and comes back with the next page.
    pub(super) fn show_result(&mut self, opened: Arc<Opened>) {
        self.set_current(opened.clone());
        let Some((base, cmp)) = self.earlier(&opened) else {
            return;
        };
        let known = self.baseline.as_ref().map(|b| &b.entry.id);
        if known != Some(&base.entry.id) {
            self.replaced = Some(self.baseline.replace(base));
        }
        self.comparison = Some(cmp);
        self.page = Page::Compare;
    }

    fn tell(&self, entry: &Entry) -> Told {
        let nothing = Told {
            outcome: None,
            repeats: false,
        };
        let Ok(opened) = Opened::load(entry.path.clone()) else {
            return nothing;
        };
        let Some(record) = opened.study() else {
            return nothing;
        };
        let earlier = self.earlier(&opened);
        let base = earlier.as_ref().and_then(|(base, _)| base.study());
        let view = View::new(base, record);
        Told {
            outcome: Some(Outcome::of(&view, earlier.as_ref().map(|(_, cmp)| cmp))),
            repeats: record.run().parent_id.is_some(),
        }
    }

    pub(super) fn home_page(&mut self, ui: &mut Ui) {
        if self.history.entries.is_empty() {
            scroll_page(ui, "welcome", 900., |ui| {
                ui.spacing_mut().item_spacing.y = space::S;
                self.storage_notices(ui);
                self.welcome(ui);
            });
            return;
        }
        let mut add = false;
        page_bar(
            ui,
            Edges::column(ui, WIDTH),
            |ui| titled(ui, t!("Your models"), Topic::Home),
            |ui| {
                add = primary(ui, t!("Add a model"))
                    .about(ui, Topic::NewSnapshot)
                    .clicked();
            },
        );
        if add {
            self.navigate(Page::New);
        }
        scroll_page(ui, "home", WIDTH, |ui| {
            ui.spacing_mut().item_spacing.y = space::S;
            self.storage_notices(ui);
            self.models(ui);
            ui.add_space(space::S);
            let count = self.history.entries.len();
            let all = plural!(count, "See the only check", "See all {n} checks");
            if quiet(ui, &all).about(ui, Topic::Snapshots).clicked() {
                self.navigate(Page::Snapshots);
            }
        });
    }

    fn models(&mut self, ui: &mut Ui) {
        let pinned = self.own_baseline().map(|b| b.entry.id.clone());
        if self.board.pinned != pinned {
            self.board.pinned = pinned;
            self.board.forget();
        }
        let mut board = std::mem::take(&mut self.board);
        let begun = Instant::now();
        let mut waiting = false;
        let mut chosen = None;
        let rows = newest(&self.history.entries);
        let now = now_ms().unwrap_or_default();
        let shown = |ui: &mut Ui| {
            for (i, entry) in rows.iter().enumerate() {
                if i > 0 {
                    list_divider(ui);
                }
                let (_, rect) = ui.allocate_space(vec2(ui.available_width(), ROW));
                // The rows just outside the view let the keyboard walk on.
                if !ui.clip_rect().expand(ROW * 1.5).intersects(rect) {
                    continue;
                }
                if !board.told.contains_key(&entry.id) {
                    if waiting || begun.elapsed() > READING {
                        waiting = true;
                    } else {
                        let told = self.tell(entry);
                        board.told.insert(entry.id.clone(), told);
                    }
                }
                let told = board.told.get(&entry.id);
                chosen = model_row(ui, rect, entry, told, now).or(chosen.take());
            }
        };
        help::about(ui, Topic::Home, |ui| list(ui, shown));
        if waiting {
            ui.ctx().request_repaint();
        }
        self.board = board;
        if chosen.is_some() {
            self.action = chosen;
        }
    }

    fn welcome(&mut self, ui: &mut Ui) {
        const TEXT: f32 = 430.;
        let width = ui.available_width();
        let beside = width >= 700.;
        // A little above the middle of the window, where the eye lands first.
        let height = ui.ctx().content_rect().height();
        let spare = height.max(window::LEAST.y) - 330.;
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
                let art = (room - 24.).min(380.);
                ui.add_space(room - art);
                ui.vertical(|ui| {
                    ui.add_space(space::S);
                    ui.set_width(art);
                    picture(ui);
                });
            }
        });
        ui.add_space(44.);
        ui.horizontal_wrapped(|ui| {
            let tour = match self.interface.tour_taken {
                true => t!("Take the tour again"),
                false => t!("Take the tour"),
            };
            if overview::link(ui, tour).about(ui, Topic::Tour).clicked() {
                self.action = Some(Action::Tour);
            }
            ui.add_space(space::M);
            if overview::link(ui, t!("Open a check file…"))
                .about(ui, Topic::OpenFile)
                .clicked()
            {
                self.action = Some(Action::Dialog(Picker::Open));
            }
            if !crate::wayland() {
                small(ui, t!("or drop one on this window."));
            }
        });
        ui.add_space(space::L);
        settings::languages(ui, &mut self.interface);
    }

    fn invitation(&mut self, ui: &mut Ui) {
        let c = colors(ui);
        ui.spacing_mut().item_spacing.y = 10.;
        ui.label(words(
            t!("Does your AI model answer worse than before?"),
            Weight::Display,
            size::DISPLAY,
            c.ink,
        ));
        ui.label(
            words(
                t!(
                    "Ask it your questions today. Ask them again another day and see whether it got worse, and on which ones."
                ),
                Weight::Regular,
                size::HEADING,
                c.secondary,
            )
            .line_height(Some(23.)),
        );
        ui.add_space(space::S);
        ui.horizontal_wrapped(|ui| {
            let add = primary(ui, t!("Add a model"));
            if add.about(ui, Topic::NewSnapshot).clicked() {
                self.navigate(Page::New);
            }
            let example = companion(ui, t!("See an example"));
            if example.about(ui, Topic::Welcome).clicked() {
                self.action = Some(Action::Demo);
            }
            help::sign(ui, Topic::Welcome);
        });
        hint(
            ui,
            t!("The example needs no account, key or network connection."),
        );
    }
}

/// What a result looks like, with the numbers of the example.
fn picture(ui: &mut Ui) {
    card(ui, |ui| {
        let c = colors(ui);
        ui.spacing_mut().item_spacing.y = space::M;
        // These numbers measure nothing, like those of the offline example.
        small(ui, t!("Example" as snapshot));
        ui.add_space(-space::S);
        let title = t!("It got worse");
        ui.label(words(title, Weight::Display, size::HEADLINE, c.bad));
        let bars = [
            Bar::new(t!("Before"), "", 22, c.control),
            Bar::new(t!("Now" as check), "", 15, c.bad),
        ];
        bar_rows(ui, &bars, 25);
    });
}

/// One model with the finding of its newest check. A click opens the result.
fn model_row(
    ui: &mut Ui,
    rect: Rect,
    entry: &Entry,
    told: Option<&Told>,
    now: u64,
) -> Option<Action> {
    let c = colors(ui);
    let response = ui.interact(rect, Id::unique(("model-row", &entry.id)), Sense::click());
    let outcome = told.and_then(|told| told.outcome.as_ref());
    let mut verdict = outcome.map(Outcome::brief).unwrap_or_default();
    let mut detail = outcome.and_then(Outcome::counts).unwrap_or_default();
    if let Some(outcome) = outcome
        && outcome.finding == Finding::First
    {
        // The one that it repeats can be gone, and then it was no first one.
        detail = match told.is_some_and(|told| told.repeats) {
            true => String::new(),
            false => t!("First check").into(),
        };
    }
    if entry.gaps() && outcome.is_some_and(|o| o.finding != Finding::Nothing) {
        verdict = t!("Not complete").into();
    }
    let age = ago(entry.time_ms, now);
    response.widget_info(|| {
        let parts = [
            model_name(entry),
            &editor::asked(entry),
            &age,
            &verdict,
            &detail,
        ];
        let said: Vec<&str> = parts.into_iter().filter(|part| !part.is_empty()).collect();
        let said = said.join(", ");
        WidgetInfo::labeled(Role::Button, true, t!("Open {check}", check = said))
    });
    let near = hover_fade(ui, &response);
    let painter = ui.painter();
    painter.rect_filled(rect, RADIUS + 1, c.hover.gamma_multiply(near * 0.8));
    if response.has_focus() {
        focus_ring(painter, rect.shrink(1.5), RADIUS, c);
    }
    let badge = Rect::from_center_size(pos2(rect.left() + 32., rect.center().y), vec2(34., 34.));
    painter.rect_filled(badge, 9, c.hover);
    Mark::recorded(&entry.provider).paint_in_badge(painter, badge.center(), c.secondary);

    let (upper, lower) = (rect.center().y - 10., rect.center().y + 11.);
    let arrow = pos2(rect.right() - 18., rect.center().y);
    icons::paint_at(painter, arrow, 14., Icon::Forward, c.muted);
    let end = rect.right() - 36. - CONTROL;
    let tone = outcome.map_or(Tone::Neutral, Outcome::tone);
    let ink = match tone {
        _ if entry.gaps() => c.warn,
        Tone::Neutral => c.ink,
        tone => tone.ink(c),
    };
    let most = rect.width() * 0.45;
    let verdict = truncated(ui, &verdict, semibold(size::HEADING), ink, most);
    let detail = truncated(ui, &detail, regular(size::SMALL), c.muted, most);
    let taken = verdict.size().x.max(detail.size().x);
    let painter = ui.painter();
    // Alone it stands in the middle of the row.
    let level = if detail.text().is_empty() {
        rect.center().y
    } else {
        upper
    };
    let at = pos2(end - verdict.size().x, level - verdict.size().y / 2.);
    painter.galley(at, verdict, ink);
    let at = pos2(end - detail.size().x, lower - detail.size().y / 2.);
    painter.galley(at, detail, c.muted);

    let left = rect.left() + 62.;
    let mut room = end - taken - 18. - left;
    let mut tagged = None;
    if entry.simulated {
        let name = t!("Example" as snapshot);
        let wide = tag_width(ui, name) + 9.;
        if room - wide > 80. {
            room -= wide;
            tagged = Some(name);
        }
    }
    let whole = model_name(entry);
    let name = truncated(ui, whole, semibold(size::HEADING), c.ink, room.max(60.));
    let (cut, wide) = (name.text() != whole, name.size().x);
    let named = Rect::from_min_size(pos2(left, upper - name.size().y / 2.), name.size());
    let painter = ui.painter();
    painter.galley(named.min, name, c.ink);
    if let Some(text) = tagged {
        let galley = painter.layout_no_wrap(text.into(), medium(size::TINY), c.secondary);
        let place = Rect::from_min_size(
            pos2(left + wide + 9., upper - 9.),
            vec2(galley.size().x + 11., 18.),
        );
        painter.rect_filled(place, 5, c.hover);
        painter.galley(place.center() - galley.size() / 2., galley, c.secondary);
        help::explains(ui, place, Topic::Tags);
    }
    let room = end - taken - 18. - left;
    let asked = pages::asked_when(ui, entry, &age, room);
    let asked = truncated(ui, &asked, regular(size::SMALL), c.muted, room);
    let at = pos2(left, lower);
    let painter = ui.painter();
    painter.text(
        at,
        Align2::LEFT_CENTER,
        asked.text(),
        regular(size::SMALL),
        c.muted,
    );
    if cut {
        ui.interact(named, response.id.with("name"), Sense::hover())
            .on_hover_text(whole);
    }
    let slot = Rect::from_center_size(
        pos2(rect.right() - 32. - CONTROL / 2., rect.center().y),
        vec2(CONTROL, CONTROL),
    );
    // A child of its own, so the button does not move the next row.
    let place = egui::UiBuilder::new().max_rect(slot);
    let mut inner = ui.new_child(place.scope_id(response.id.with("delete")));
    let delete = icon_button(&mut inner, Icon::Delete, t!("Delete model…"));
    if delete.about(&inner, Topic::Delete).clicked() {
        return Some(Action::AskToDelete(entry.id.clone()));
    }
    let open = || Action::Result(entry.path.clone());
    response.clicked().then(open)
}
