//! Quick find. It searches the answers of the open snapshot, knows the name
//! of every setting, and leads the reader to what they choose: it opens the
//! page, scrolls to the place and points at it for a second.
//!
//! It only moves and points. It changes no setting, sends nothing and never
//! authorizes a run.
use super::*;
use crate::overlay::Dialog;
use crate::view::Filter;
use eframe::egui::{
    self, Align, Context, Id, Order, Rect, Stroke, StrokeKind, Ui, epaint::RectShape,
    layers::ShapeIdx, style::ScrollAnimation, vec2,
};
use modelshot_core::bench::Track;
use std::ops::Range;

/// How long the highlight stays once the place is in view, in seconds.
pub const HOLD: f64 = 1.;
/// How long it takes to fade after that.
pub const FADE: f64 = 0.35;
/// A page can still be unfolding when the place first comes into view.
const SETTLE: f64 = 0.25;
/// How many answers the list offers at once.
const MOST: usize = 50;

/// Text to look for, without regard to case. Any white space is alike.
#[derive(Clone, PartialEq, Debug)]
pub struct Needle {
    phrase: Vec<char>,
    words: Vec<Vec<char>>,
}

fn fold(c: char) -> char {
    match c {
        c if c.is_ascii() => match c.to_ascii_lowercase() {
            c if c.is_ascii_whitespace() => ' ',
            c => c,
        },
        c if c.is_whitespace() => ' ',
        // The Greek small sigma has a second form at the end of a word.
        'ς' => 'σ',
        c => c.to_lowercase().next().unwrap_or(c),
    }
}

/// How many bytes at the start of `text` match.
fn starts(text: &str, wanted: &[char]) -> Option<usize> {
    let mut chars = text.chars();
    let mut end = 0;
    for w in wanted {
        let c = chars.next()?;
        if fold(c) != *w {
            return None;
        }
        end += c.len_utf8();
    }
    Some(end)
}

fn places(text: &str, wanted: &[char]) -> Vec<Range<usize>> {
    let mut found: Vec<Range<usize>> = Vec::new();
    for (at, _) in text.char_indices() {
        if found.last().is_none_or(|last| last.end <= at)
            && let Some(length) = starts(&text[at..], wanted)
        {
            found.push(at..at + length);
        }
    }
    found
}

impl Needle {
    /// Nothing under two letters, which would match almost everywhere.
    pub fn new(query: &str) -> Option<Self> {
        let words: Vec<Vec<char>> = query
            .split_whitespace()
            .map(|word| word.chars().map(fold).collect())
            .collect();
        let phrase = words.join(&' ');
        (phrase.len() > 1).then_some(Self { phrase, words })
    }

    /// Only the whole phrase, for texts that hold it.
    fn exact(mut self) -> Self {
        self.words.clear();
        self
    }

    /// Where the text holds the whole phrase, or else any of its words.
    pub fn find(&self, text: &str) -> Vec<Range<usize>> {
        let whole = places(text, &self.phrase);
        if !whole.is_empty() || self.words.len() < 2 {
            return whole;
        }
        let words = self.words.iter().filter(|word| word.len() > 1);
        let mut all: Vec<_> = words.flat_map(|word| places(text, word)).collect();
        all.sort_by_key(|range| range.start);
        let mut end = 0;
        all.retain(|range| {
            let apart = range.start >= end;
            if apart {
                end = range.end;
            }
            apart
        });
        all
    }

    /// Whether these texts together hold every word.
    fn within(&self, texts: &[&str]) -> bool {
        let holds = |word: &[char]| texts.iter().any(|text| holds(text, word));
        self.words.iter().all(|word| holds(word))
    }
}

fn holds(text: &str, wanted: &[char]) -> bool {
    text.char_indices()
        .any(|(at, _)| starts(&text[at..], wanted).is_some())
}

/// What the reader is being led to.
#[derive(Clone)]
enum Aim {
    /// A control or a row, by the name it has on screen.
    Name(Arc<str>),
    /// Words in recorded text.
    Words(Arc<Needle>),
}

#[derive(Clone)]
struct Lead {
    aim: Aim,
    /// Whether it is in a dialog. The page behind can show the same name.
    over: bool,
    /// When it came into view.
    seen: Option<f64>,
    /// The pass that last drew it. The first match of a page counts.
    pass: Option<u64>,
    /// How many more passes to look for it.
    patience: u8,
}

impl Lead {
    /// Full until the time is over, and then less every frame.
    fn strength(&self, ctx: &Context) -> f32 {
        let Some(seen) = self.seen else {
            return 1.;
        };
        let late = ctx.input(|i| i.time) - seen - HOLD;
        if late < 0. {
            1.
        } else if ctx.global_style().animation_time > 0. {
            (1. - late / FADE).max(0.) as f32
        } else {
            0.
        }
    }
}

fn key() -> Id {
    Id::unique("search lead")
}

fn current(ctx: &Context) -> Option<Lead> {
    ctx.data(|d| d.get_temp(key()))
}

fn lead_to(ctx: &Context, aim: Aim, over: bool) {
    let lead = Lead {
        aim,
        over,
        seen: None,
        pass: None,
        patience: 60,
    };
    ctx.data_mut(|d| d.insert_temp(key(), lead));
    // What unfolds on the way there is open at once.
    ctx.clear_animations();
    ctx.request_repaint();
}

/// Lead to the first control with this name on the page.
pub fn point_at(ctx: &Context, name: &str) {
    lead_to(ctx, Aim::Name(name.into()), false);
}

/// Lead to the row with this name in the dialog that has just opened.
fn point_at_row(ctx: &Context, name: &str) {
    lead_to(ctx, Aim::Name(name.into()), true);
}

/// A place behind a control, when the search leads to it. The caller paints
/// the control and then passes the place to `reach`.
pub fn spot(ui: &Ui, name: &str) -> Option<ShapeIdx> {
    let lead = current(ui.ctx())?;
    let mine = matches!(&lead.aim, Aim::Name(wanted) if **wanted == *name)
        && lead.over == (ui.layer_id().order > Order::Middle);
    let first = lead.pass != Some(ui.ctx().cumulative_pass_nr());
    (mine && first && ui.is_visible()).then(|| ui.painter().add(egui::Shape::Noop))
}

/// Bring the control into view and point at it.
pub fn reach(ui: &Ui, spot: Option<ShapeIdx>, rect: Rect) {
    let Some(spot) = spot else {
        return;
    };
    let c = colors(ui);
    let strength = arrive(ui, rect);
    ui.painter().set(
        spot,
        RectShape::new(
            rect.expand(5.),
            RADIUS + 2,
            c.found.gamma_multiply(strength),
            Stroke::new(2.0_f32, c.warn_mark.gamma_multiply(strength)),
            StrokeKind::Inside,
        ),
    );
}

/// Scroll until `rect` is in view, then let the time run. Returns how strong
/// the highlight is.
fn arrive(ui: &Ui, rect: Rect) -> f32 {
    let ctx = ui.ctx();
    let Some(mut lead) = current(ctx) else {
        return 0.;
    };
    lead.pass = Some(ctx.cumulative_pass_nr());
    let now = ctx.input(|i| i.time);
    let view = ui.clip_rect();
    // The start of something taller than the page is what has to be seen.
    let height = rect.height().min(view.height() * 0.6);
    let start = Rect::from_min_size(rect.min, vec2(rect.width(), height));
    let visible = view.y_range().contains(start.y_range().min)
        && view.y_range().contains(start.y_range().max);
    let moving = lead.seen.is_none_or(|seen| now - seen < SETTLE);
    if !visible && moving && lead.patience > 0 {
        lead.patience -= 1;
        ui.scroll_to_rect_animation(start, Some(Align::Center), ScrollAnimation::none());
        ctx.request_repaint();
    } else if lead.seen.is_none() {
        lead.seen = Some(now);
    }
    let strength = lead.strength(ctx);
    if strength < 1. {
        ctx.request_repaint();
    } else {
        let left = lead.seen.map_or(0., |seen| seen + HOLD - now).max(0.);
        ctx.request_repaint_after(Duration::from_secs_f64(left));
    }
    ctx.data_mut(|d| {
        if strength > 0. {
            d.insert_temp(key(), lead);
        } else {
            d.remove::<Lead>(key());
        }
    });
    strength
}

/// The words that the search led to in this text, and how strong their
/// highlight is.
pub fn found(ui: &Ui, text: &str) -> Option<(Vec<Range<usize>>, f32)> {
    let lead = current(ui.ctx())?;
    let Aim::Words(needle) = &lead.aim else {
        return None;
    };
    let found = needle.find(text);
    (!found.is_empty()).then(|| (found, lead.strength(ui.ctx())))
}

/// Bring the first of those words into view.
pub fn reach_words(ui: &Ui, rect: Rect) {
    let pass = ui.ctx().cumulative_pass_nr();
    if current(ui.ctx()).is_some_and(|lead| lead.pass != Some(pass)) {
        arrive(ui, rect);
    }
}

/// After every pass: stop looking for what is not on this page.
pub fn settle(ctx: &Context) {
    let Some(mut lead) = current(ctx) else {
        return;
    };
    if lead.pass == Some(ctx.cumulative_pass_nr()) {
        return;
    }
    lead.patience = lead.patience.saturating_sub(1);
    ctx.data_mut(|d| {
        if lead.seen.is_some() || lead.patience == 0 {
            d.remove::<Lead>(key());
        } else {
            d.insert_temp(key(), lead);
        }
    });
    ctx.request_repaint();
}

/// Where a setting stands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum At {
    /// The choice of a model, in every form.
    Model,
    /// The benchmark of a new snapshot.
    Benchmark,
    /// Its choices under Advanced settings.
    Extra,
    /// What shapes every request, under Advanced settings in every form.
    Request,
    /// The review before a run.
    Review,
    Schedule,
    Library,
    /// What the application looks like, and its files.
    Interface,
    /// The open snapshot or comparison.
    Results,
}

/// A setting or an action by the name the list shows.
pub struct Place {
    pub at: At,
    pub name: &'static str,
    /// What it is called on its page.
    pub label: &'static str,
    /// Other words that people look for.
    also: &'static str,
}

const fn place(at: At, name: &'static str, also: &'static str) -> Place {
    Place {
        at,
        name,
        label: name,
        also,
    }
}

const fn labelled(at: At, name: &'static str, label: &'static str, also: &'static str) -> Place {
    Place {
        at,
        name,
        label,
        also,
    }
}

pub static PLACES: &[Place] = &[
    labelled(
        At::Model,
        "Provider",
        "Model",
        "model anthropic openai google gemini openrouter ollama local server simulation manual import",
    ),
    place(At::Model, "Model identifier", "id name list load models"),
    place(
        At::Model,
        "API key",
        "password secret token temporary remember environment",
    ),
    place(
        At::Model,
        "Simulated responses",
        "all correct some incorrect unstable offline",
    ),
    place(
        At::Benchmark,
        "Benchmark",
        "quick standard thorough own file questions preset",
    ),
    place(At::Extra, "Written rubric", "extra tasks essay writing"),
    place(
        At::Extra,
        "Rust submission",
        "extra tasks code program docker sandbox",
    ),
    place(At::Extra, "Multi-file repair", "extra tasks repository"),
    place(At::Extra, "Difficulty", "level"),
    place(At::Extra, "Attempts per task", "repeats repetitions"),
    place(At::Extra, "Seed", "random"),
    place(
        At::Request,
        "Server address on this computer",
        "endpoint url port host localhost",
    ),
    place(At::Request, "Settings profile", "preset limits"),
    place(At::Request, "Output token cap", "max maximum length limit"),
    place(At::Request, "Retries", "again repeat failed"),
    place(At::Request, "Timeout (s)", "seconds wait limit"),
    place(At::Request, "Temperature", "sampling random"),
    place(At::Request, "Top p", "sampling nucleus top-p"),
    place(At::Request, "Reasoning effort", "thinking"),
    labelled(
        At::Request,
        "System prompt",
        "System prompt (optional, saved with the snapshot)",
        "instructions",
    ),
    place(At::Extra, "Save defaults", "remember preferences"),
    place(
        At::Review,
        "Max requests",
        "request cap maximum limit spending",
    ),
    place(
        At::Review,
        "Stop after reported USD",
        "spending budget money cost price limit",
    ),
    labelled(
        At::Schedule,
        "Schedule interval",
        "Every",
        "every hour day week time",
    ),
    labelled(At::Schedule, "Number of runs", "Runs", "schedule count"),
    place(At::Schedule, "First run", "schedule start now"),
    place(
        At::Library,
        "New benchmark",
        "create own problems questions versions csv spreadsheet collection",
    ),
    place(
        At::Interface,
        "Text size",
        "font zoom larger smaller letters",
    ),
    place(At::Interface, "Theme", "appearance colors"),
    place(At::Interface, "Sidebar", "compact icons names"),
    place(At::Interface, "Reduce motion", "animations fade"),
    place(At::Interface, "First page", "start open"),
    place(At::Interface, "Remember the window", "size"),
    place(At::Interface, "Tour", "help learn start example"),
    place(At::Interface, "First steps", "help learn start"),
    place(
        At::Interface,
        "Data folder",
        "files path location disk privacy",
    ),
    place(
        At::Interface,
        "Restore defaults",
        "reset interface preferences",
    ),
    place(
        At::Results,
        "Export report",
        "html share save redact aggregate history",
    ),
    place(At::Results, "Recheck", "again repeat compare"),
    place(At::Results, "Overview", "score result"),
    place(At::Results, "Answers", "evidence responses"),
    labelled(
        At::Results,
        "Details",
        "",
        "analysis metadata cost tokens provider",
    ),
];

/// Whether a word of a name starts like this, in lower case.
pub fn named(name: &str, query: &str) -> bool {
    let name = name.to_lowercase();
    name.match_indices(query)
        .any(|(at, _)| at == 0 || name[..at].ends_with([' ', '-', '(']))
}

impl Place {
    pub fn matches(&self, word: &str) -> bool {
        [self.name, self.also]
            .iter()
            .any(|text| text.to_lowercase().contains(word))
    }

    /// Whether a word of its name starts like this. Those come first.
    pub fn starts(&self, query: &str) -> bool {
        named(self.name, query)
    }

    /// The page and the part of it, as the list shows them.
    fn location(&self) -> &'static str {
        match self.at {
            At::Model | At::Benchmark => "New snapshot",
            At::Extra | At::Request => "New snapshot, Advanced settings",
            At::Review => "Review snapshot",
            At::Schedule => "Schedule",
            At::Library => "Benchmarks",
            At::Interface => "Settings",
            At::Results => "Open snapshot",
        }
    }
}

/// Something that has to change before a setting is on its page, and the
/// name of the control that changes it.
pub(super) struct Gap {
    reason: String,
    label: &'static str,
}

fn gap(reason: impl Into<String>, label: &'static str) -> Option<Gap> {
    Some(Gap {
        reason: reason.into(),
        label,
    })
}

/// One answer with the searched text, and a line of it to recognize it by.
pub struct Hit {
    pub id: String,
    pub attempt: u8,
    pub name: String,
    pub quote: String,
    /// The searched words in the quote.
    pub marked: Range<usize>,
    /// Where its evidence is read.
    page: Page,
    /// What to point at in the evidence, unless only the name matched.
    needle: Option<Needle>,
}

/// One line around a match: `Response · … the words before it and after`.
fn quote(part: &str, text: &str, range: &Range<usize>) -> (String, Range<usize>) {
    const BEFORE: usize = 18;
    const AFTER: usize = 60;
    let from = text[..range.start]
        .char_indices()
        .rev()
        .take(BEFORE)
        .last()
        .map_or(range.start, |(at, _)| at);
    // Start at a word, unless all of it belongs to one.
    let from = match text[from..range.start].find(char::is_whitespace) {
        Some(gap) if from > 0 => from + gap,
        _ => from,
    };
    let flat = |text: &str| -> String {
        let mut line = String::new();
        for c in text.chars() {
            if !c.is_whitespace() {
                line.push(c);
            } else if !line.ends_with(' ') {
                line.push(' ');
            }
        }
        line
    };
    let mut line = format!("{part}  ·  {}", if from > 0 { "…" } else { "" });
    line += flat(&text[from..range.start]).trim_start();
    let start = line.len();
    line += &flat(&text[range.clone()]);
    let end = line.len();
    let rest: String = text[range.end..].chars().take(AFTER).collect();
    line += &flat(&rest);
    (line, start..end)
}

impl App {
    /// The pair of a comparison is searched together. Everywhere else only
    /// the open snapshot is.
    fn reads_pair(&self) -> bool {
        self.page == Page::Compare && self.comparison.is_some()
    }

    /// What `search_answers` reads, to tell when it has to read again.
    pub(super) fn searched(&self) -> [Option<Arc<Opened>>; 2] {
        let before = self.baseline.clone().filter(|_| self.reads_pair());
        [self.current.clone(), before]
    }

    /// The answers that hold every word, and whether there are more. Those
    /// with the whole phrase come first.
    pub(super) fn search_answers(&self, needle: &Needle) -> (Vec<Hit>, bool) {
        let (mut exact, mut loose) = (Vec::new(), Vec::new());
        let mut more = false;
        let Some(latest) = self.current.as_deref().and_then(Opened::study) else {
            return (exact, false);
        };
        let pair = self.reads_pair();
        let base = self.baseline.as_deref().and_then(Opened::study);
        let mut before = base.filter(|_| pair).map(|record| record.run().rows());
        for (task, observation) in latest.run().rows() {
            let old = before.as_mut().and_then(Iterator::next);
            // A comparison lists only the questions that both runs asked. The
            // others are read in the open snapshot by itself.
            let pair = pair && task.track == Track::Replay;
            let old = old.filter(|_| pair);
            let raw = |o: &modelshot_core::study::Observation| o.response.raw.clone();
            let after = raw(observation).unwrap_or_default();
            let old = old.and_then(|(_, o)| raw(o)).unwrap_or_default();
            let parts = [
                ("Question", task.prompt.as_str()),
                ("Expected answer", task.reference.as_str()),
                (if pair { "Before" } else { "" }, old.as_str()),
                (if pair { "After" } else { "Response" }, after.as_str()),
            ];
            let (category, skill) = (readable(&task.category), readable(&task.skill));
            let mut texts = vec![task.id.as_str(), &category, &skill];
            texts.extend(parts.iter().map(|(_, text)| *text));
            if !needle.within(&texts) {
                continue;
            }
            let whole = parts.iter().any(|(_, text)| holds(text, &needle.phrase));
            let first = whole || texts[..3].iter().any(|text| holds(text, &needle.phrase));
            let found = if first { &mut exact } else { &mut loose };
            if found.len() == MOST {
                more = true;
                continue;
            }
            let needle = if whole {
                needle.clone().exact()
            } else {
                needle.clone()
            };
            let first = parts.iter().find_map(|(part, text)| {
                let range = needle.find(text).into_iter().next()?;
                Some(quote(part, text, &range))
            });
            let needle = first.is_some().then_some(needle);
            let (quote, marked) = first.unwrap_or_else(|| (category.clone(), 0..0));
            // Before the skill, which is the part a narrow list cuts off.
            let attempt = if latest.run().plan.repeats > 1 {
                format!("  ·  attempt {}", observation.attempt)
            } else {
                String::new()
            };
            let name = format!("{}{attempt}  ·  {skill}", task.id);
            found.push(Hit {
                id: task.id.clone(),
                attempt: observation.attempt,
                name,
                quote,
                marked,
                page: if pair { Page::Compare } else { Page::Inspect },
                needle,
            });
        }
        exact.append(&mut loose);
        more |= exact.len() > MOST;
        exact.truncate(MOST);
        (exact, more)
    }

    /// Open the evidence at the searched words.
    pub(super) fn go_to_answer(&mut self, ctx: &Context, hit: &Hit) {
        self.status = None;
        self.page = hit.page;
        self.shell.book.leave_page();
        self.filter.clear();
        let answer = (hit.id.clone(), hit.attempt);
        self.reading.open(Some(Filter::All), Some(answer));
        lead_to(
            ctx,
            match &hit.needle {
                Some(needle) => Aim::Words(needle.clone().into()),
                None => Aim::Name(hit.id.as_str().into()),
            },
            false,
        );
    }

    /// The page that holds a setting, and the form on it. A form on screen
    /// that has the setting is as good as any other, and so is the one behind
    /// a review.
    fn page_of(&self, at: At) -> Page {
        let scheduling = self.page.form() == Page::Schedule && self.schedule_gap().is_none();
        match at {
            At::Model | At::Request if scheduling => Page::Schedule,
            At::Model | At::Request | At::Benchmark | At::Extra => Page::New,
            At::Review if matches!(self.page, Page::Confirm { .. }) => self.page,
            At::Review => Page::Confirm {
                schedule: scheduling,
            },
            At::Schedule => Page::Schedule,
            At::Library => Page::Library,
            At::Interface => Page::Settings,
            At::Results if self.reads_pair() => Page::Compare,
            At::Results => Page::Inspect,
        }
    }

    /// The form that a page would show.
    fn form_of(&self, page: Page) -> &Editor {
        let here = self.page.form() == page.form();
        match &self.draft {
            Some(draft) if !here => draft,
            _ => &self.editor,
        }
    }

    pub(super) fn schedule_gap(&self) -> Option<Gap> {
        if self.timer.is_some() {
            gap("Stop the running schedule first.", "Stop schedule")
        } else if self.baseline.as_deref().and_then(Opened::study).is_none() {
            // The page offers the saved snapshots, or a file when there are none.
            let label = if self.history.entries.is_empty() {
                "Choose a file…"
            } else {
                "Which snapshot should it repeat?"
            };
            gap("Choose a baseline first.", label)
        } else {
            None
        }
    }

    /// Why a setting is not on its page now.
    fn gap(&self, place: &Place) -> Option<Gap> {
        let page = self.page_of(place.at);
        let form = self.form_of(page);
        let provider = form.provider;
        let sends = provider.local() || provider.remote();
        let who = editor::provider_label(provider);
        let unsent = || gap(format!("{who} sends no requests."), "Model");
        let repeats = "A recheck repeats the questions of its baseline.";
        let own = form.settings.pack.as_ref();
        let scheduled = page == Page::Confirm { schedule: true };
        let base = self.baseline.as_deref().and_then(Opened::study);
        match (place.at, place.name) {
            (At::Model, "Model identifier") if provider == Provider::Mock => {
                gap(format!("{who} needs no model."), "Model")
            }
            (At::Model, "Simulated responses") if provider != Provider::Mock => {
                gap("Only for Simulation (offline).", "Model")
            }
            (At::Model, "API key") if !provider.remote() => {
                gap(format!("{who} needs no key."), "Model")
            }
            (At::Benchmark, _) if form.paired => gap(repeats, "Questions to repeat"),
            (At::Extra, "Seed") => {
                let (pack, label) = if form.paired {
                    let repeated = base.map(|record| &record.run().plan.settings);
                    let pack = repeated.and_then(|settings| settings.pack.as_ref());
                    (pack, "Questions to repeat")
                } else {
                    (own, "Benchmark")
                };
                pack.filter(|pack| pack.fixed())
                    .and_then(|_| gap("Fixed questions use no seed.", label))
            }
            (At::Extra, _) if form.paired => gap(repeats, "Questions to repeat"),
            (At::Extra, "Attempts per task") => None,
            (At::Extra, _) if own.is_some() => {
                gap("Only for the built-in benchmarks.", "Benchmark")
            }
            (At::Extra, "Save defaults") if self.preferences_issue => {
                gap("Reset the damaged preferences first.", "Model")
            }
            (At::Request, "Server address on this computer") if !provider.local() => {
                gap("Only for a server on this computer.", "Model")
            }
            (At::Request, _) if !sends => unsent(),
            (At::Request, "Settings profile") if self.shelf.problem.is_some() => {
                gap("The saved models and profiles cannot be read.", "Model")
            }
            (At::Request, "Reasoning effort") if !provider.reasoning_effort() => {
                gap(format!("{who} takes no reasoning effort."), "Model")
            }
            (At::Review, _) if !sends => unsent(),
            (At::Review, "Stop after reported USD") if provider != Provider::Openrouter => {
                gap("Only OpenRouter reports what an answer cost.", "Model")
            }
            (At::Review, _) if scheduled && self.mixed(base) => gap(
                "Choose a provider of the same kind as the baseline first.",
                "Model",
            ),
            (At::Review, _) if scheduled && schedule::interval(&self.every).is_err() => {
                gap("Correct the interval first.", "Every")
            }
            (At::Review, _) if form.name.trim().is_empty() => {
                gap("Enter a model identifier first.", "Model identifier")
            }
            (At::Review, _) if !scheduled && !form.seeded() => {
                gap("Correct the seed first.", "Seed")
            }
            (At::Review, _) if form.refusal().is_some() => {
                gap("Correct the settings first.", "Model identifier")
            }
            (At::Schedule, _) => self.schedule_gap(),
            (At::Library, _) if let Some(draft) = &self.library.draft => gap(
                "Finish or discard the open draft first.",
                draft.save_label(),
            ),
            _ => None,
        }
    }

    /// Whether the list offers it. What belongs to a snapshot needs one.
    pub(super) fn offers(&self, place: &Place) -> bool {
        place.at != At::Results || self.current.as_deref().and_then(Opened::study).is_some()
    }

    /// Where a setting stands, or what it is waiting for.
    pub(super) fn place_note(&self, place: &Place) -> String {
        match self.gap(place) {
            Some(gap) => gap.reason,
            None => place.location().into(),
        }
    }

    /// Go to a setting and point at it. When it is not there now, point at
    /// the control that would bring it.
    pub(super) fn go_to(&mut self, ctx: &Context, place: &Place) {
        let missing = self.gap(place);
        let mut page = self.page_of(place.at);
        if missing.is_some()
            && let Page::Confirm { schedule } = page
        {
            page = if schedule { Page::Schedule } else { Page::New };
        }
        if self.page != page {
            // A review and its form belong together, also those of a recheck.
            // Anything else puts the reader's own form back.
            if self.page.form() != page.form() {
                self.navigate(page);
            }
            self.page = page;
        }
        self.shell.book.leave_page();
        self.library.leave();
        self.status = missing.as_ref().map(|gap| (gap.reason.clone(), false));
        let form = (page == Page::Schedule, self.editor.paired);
        let label = missing.as_ref().map_or(place.label, |gap| gap.label);
        let label = match (label, self.editor.paired) {
            ("Model", true) => "Model to ask",
            ("Seed", true) => "Fresh seed",
            ("Model identifier", _) if self.editor.provider == Provider::Manual => "Model name",
            (label, _) => label,
        };
        if matches!(
            label,
            "Model identifier" | "Model name" | "Simulated responses"
        ) {
            unfold(ctx, disclosure_id(("change-model", form)));
        }
        let seed = matches!(label, "Seed" | "Fresh seed");
        if missing.is_none() && matches!(place.at, At::Extra | At::Request) || seed {
            unfold(ctx, disclosure_id(("advanced-settings", form)));
        }
        point_at(
            ctx,
            if label.is_empty() {
                self.last_tab()
            } else {
                label
            },
        );
    }

    /// The last tab has a name of its own in a comparison.
    fn last_tab(&self) -> &'static str {
        if self.page == Page::Compare {
            "Analysis"
        } else {
            "Details"
        }
    }

    /// Show an entry of a list: a benchmark, a saved model or a profile.
    pub(super) fn go_to_entry(&mut self, ctx: &Context, dialog: Option<Dialog>, name: &str) {
        match dialog {
            Some(dialog) => {
                self.open_shelf(dialog);
                unfold(ctx, Id::unique(("profile", name)));
                point_at_row(ctx, name);
            }
            None => {
                self.navigate(Page::Library);
                self.library.leave();
                if self.library.draft.is_some() {
                    let wait = "Finish or discard the open draft first.";
                    self.status = Some((wait.into(), false));
                }
                point_at(ctx, name);
            }
        }
    }
}
