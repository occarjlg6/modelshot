//! Quick find. It searches the answers of the open snapshot, knows the name
//! of every setting, and leads the reader to what they choose: it opens the
//! page, scrolls to the place and points at it for a second.
//!
//! It only moves and points. It changes no setting, sends nothing and never
//! authorizes a run.
use super::*;
use crate::overlay::Dialog;
use crate::results::Tab;
use crate::steps::{self, Step};
use eframe::egui::{
    self, Align, Context, Id, Order, Rect, Stroke, StrokeKind, Ui, epaint::RectShape,
    layers::ShapeIdx, style::ScrollAnimation, vec2,
};
use modelshot_engine::{
    search::{self, Needle, Part, Quote},
    view::Filter,
};
use modelshot_lang::folded;
use std::{borrow::Cow, ops::Range};

/// How long the highlight stays once the place is in view, in seconds.
pub const HOLD: f64 = 1.;
/// How long it takes to fade after that.
pub const FADE: f64 = 0.35;
/// A page can still be unfolding when the place first comes into view.
const SETTLE: f64 = 0.25;
/// How many answers the list offers at once.
const MOST: usize = 50;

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
    /// The questions of a new check.
    Benchmark,
    /// What else decides them, under More options.
    Extra,
    /// What shapes every request, under the options of every form.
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
    /// Other words that people look for. Each language has its own.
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
        mark!("Provider"),
        mark!("Model"),
        mark!(
            "model anthropic openai google gemini openrouter ollama local server simulation manual import"
        ),
    ),
    place(
        At::Model,
        mark!("Model identifier"),
        mark!("id name list load models"),
    ),
    place(
        At::Model,
        mark!("API key"),
        mark!(
            "password secret token temporary remember save securely keyring keychain credential manager environment"
        ),
    ),
    place(
        At::Model,
        mark!("Simulated responses"),
        mark!("all correct some incorrect unavailable unstable offline"),
    ),
    place(
        At::Benchmark,
        mark!("Questions"),
        mark!("questions benchmark quick standard thorough own file preset"),
    ),
    place(
        At::Extra,
        mark!("Written rubric"),
        mark!("extra tasks essay writing"),
    ),
    place(
        At::Extra,
        mark!("Rust submission"),
        mark!("extra tasks code program docker sandbox"),
    ),
    place(
        At::Extra,
        mark!("Multi-file repair"),
        mark!("extra tasks repository"),
    ),
    place(At::Extra, mark!("Difficulty"), mark!("level")),
    place(
        At::Extra,
        mark!("Attempts per task"),
        mark!("repeats repetitions"),
    ),
    place(At::Extra, mark!("Seed"), mark!("random")),
    place(
        At::Request,
        mark!("Server address on this computer"),
        mark!("endpoint url port host localhost"),
    ),
    place(
        At::Request,
        mark!("Settings profile"),
        mark!("preset limits"),
    ),
    place(
        At::Request,
        mark!("Output token cap"),
        mark!("max maximum length limit"),
    ),
    place(At::Request, mark!("Retries"), mark!("again repeat failed")),
    place(
        At::Request,
        mark!("Timeout (s)"),
        mark!("seconds wait limit"),
    ),
    place(At::Request, mark!("Temperature"), mark!("sampling random")),
    place(At::Request, mark!("Top p"), mark!("sampling nucleus top-p")),
    place(At::Request, mark!("Reasoning effort"), mark!("thinking")),
    labelled(
        At::Request,
        mark!("System prompt"),
        mark!("System prompt (optional, saved with the check)"),
        mark!("instructions"),
    ),
    place(
        At::Extra,
        mark!("Save defaults"),
        mark!("remember preferences"),
    ),
    place(
        At::Review,
        mark!("Max requests"),
        mark!("request cap maximum limit spending"),
    ),
    place(
        At::Review,
        mark!("Stop after reported USD"),
        mark!("spending budget money cost price limit"),
    ),
    labelled(
        At::Schedule,
        mark!("Schedule interval"),
        mark!("Every"),
        mark!("every hour day week time"),
    ),
    labelled(
        At::Schedule,
        mark!("Number of checks"),
        mark!("Checks"),
        mark!("schedule count runs"),
    ),
    place(
        At::Schedule,
        mark!("First check"),
        mark!("schedule start now"),
    ),
    place(
        At::Library,
        mark!("New question set"),
        mark!("create own problems questions versions csv spreadsheet collection"),
    ),
    place(
        At::Interface,
        mark!("Language"),
        // Somebody who cannot read the present one still finds it.
        mark!(
            "language idioma lengua langue sprache lingua translation english spanish french german portuguese italian español français deutsch português italiano"
        ),
    ),
    place(
        At::Interface,
        mark!("Text size"),
        mark!("font zoom larger smaller letters"),
    ),
    place(At::Interface, mark!("Theme"), mark!("appearance colors")),
    place(
        At::Interface,
        mark!("Navigation"),
        mark!("menu sidebar pages top"),
    ),
    place(
        At::Interface,
        mark!("Sidebar"),
        mark!("compact icons names"),
    ),
    place(
        At::Interface,
        mark!("Reduce motion"),
        mark!("animations fade"),
    ),
    place(At::Interface, mark!("Startup page"), mark!("start open")),
    place(At::Interface, mark!("Restore window size"), mark!("size")),
    place(
        At::Interface,
        mark!("Tour"),
        mark!("help learn start example"),
    ),
    place(
        At::Interface,
        mark!("First steps"),
        mark!("help learn start"),
    ),
    place(
        At::Interface,
        mark!("Data folder"),
        mark!("files path location disk privacy"),
    ),
    place(
        At::Interface,
        mark!("Restore defaults"),
        mark!("reset interface preferences"),
    ),
    place(
        At::Results,
        mark!("Export report"),
        mark!("html share save redact aggregate history"),
    ),
    place(
        At::Results,
        mark!("Check again"),
        mark!("repeat check again recheck compare"),
    ),
    place(
        At::Results,
        mark!("Share"),
        mark!("image picture post copy clipboard png reddit social"),
    ),
    place(
        At::Results,
        mark!("Statistics"),
        mark!("score overview chance interval worse better"),
    ),
    place(At::Results, mark!("Answers"), mark!("evidence responses")),
    labelled(
        At::Results,
        mark!("Details"),
        "",
        mark!("analysis metadata cost tokens provider"),
    ),
];

/// A name or a label of the table as its control says it.
fn said(english: &'static str) -> Cow<'static, str> {
    say(english)
}

/// Whether a word of a name starts like this.
pub fn named(name: &str, query: &str) -> bool {
    let name = folded(name);
    name.match_indices(&folded(query))
        .any(|(at, _)| at == 0 || name[..at].ends_with([' ', '-', '(', '\'']))
}

impl Place {
    /// Its name in the language of the moment.
    pub fn shown(&self) -> Cow<'static, str> {
        said(self.name)
    }

    pub fn matches(&self, word: &str) -> bool {
        let word = folded(word);
        // Its English words too, which the web and other people use.
        let english = [self.name.into(), self.also.into()];
        [self.shown(), say(self.also)]
            .iter()
            .chain(&english)
            .any(|text| folded(text).contains(&word))
    }

    /// Whether a word of its name starts like this. Those come first.
    pub fn starts(&self, query: &str) -> bool {
        named(&self.shown(), query)
    }

    /// The page and the part of it, as the list shows them.
    fn location(&self) -> String {
        let page = match self.at {
            At::Model | At::Benchmark => t!("Add a model"),
            At::Extra | At::Request => {
                return format!("{}, {}", t!("Add a model"), t!("More options"));
            }
            At::Review => t!("Check" as step),
            At::Schedule => t!("Schedule"),
            At::Library => t!("Question sets"),
            At::Interface => t!("Settings"),
            At::Results => t!("Open check" as place),
        };
        page.into()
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

/// The step of a new check that has the control with this label, and whether it
/// waits there under More options.
fn step_of(label: &str) -> (Step, bool) {
    match label {
        same!("What do you want to ask it?") => (Step::Questions, false),
        same!("Built-in questions")
        | same!("Written rubric")
        | same!("Rust submission")
        | same!("Multi-file repair")
        | same!("Difficulty")
        | same!("Attempts per task")
        | same!("Seed") => (Step::Questions, true),
        same!("Which model do you use?")
        | same!("Model identifier")
        | same!("Model name")
        | same!("Simulated responses")
        | same!("API key") => (Step::Model, false),
        _ => (Step::Model, true),
    }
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

/// What the found text is, in front of the line that holds it.
fn part(part: Part) -> &'static str {
    match part {
        Part::Question => t!("Question"),
        Part::Expected => t!("Expected answer"),
        Part::Before => t!("Before"),
        Part::After => t!("Now" as check),
        Part::Response => t!("Response"),
    }
}

impl Hit {
    fn of(found: search::Hit, repeats: u8) -> Self {
        // Before the skill, which is the part a narrow list cuts off.
        let attempt = if repeats > 1 {
            format!("  ·  {}", t!("attempt {attempt}", attempt = found.attempt))
        } else {
            String::new()
        };
        let name = format!("{}{attempt}  ·  {}", found.id, say(&found.skill));
        let (quote, marked, needle) = match found.quote {
            Some(Quote {
                part: from,
                text,
                marked,
                needle,
            }) => {
                let start = format!("{}  ·  ", part(from));
                let marked = start.len() + marked.start..start.len() + marked.end;
                (start + &text, marked, Some(needle))
            }
            None => (say(&found.category).into_owned(), 0..0, None),
        };
        Self {
            id: found.id,
            attempt: found.attempt,
            name,
            quote,
            marked,
            page: if found.paired {
                Page::Compare
            } else {
                Page::Inspect
            },
            needle,
        }
    }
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

    /// The answers that hold every word, and whether there are more.
    pub(super) fn search_answers(&self, needle: &Needle) -> (Vec<Hit>, bool) {
        let [latest, before] = self.searched();
        let Some(latest) = latest.as_deref().and_then(Opened::study) else {
            return (Vec::new(), false);
        };
        let before = before.as_deref().and_then(Opened::study);
        let (found, more) = search::answers(latest, before, needle, MOST);
        let repeats = latest.run().plan.repeats;
        let hits = found.into_iter().map(|hit| Hit::of(hit, repeats));
        (hits.collect(), more)
    }

    /// Open the evidence at the searched words.
    pub(super) fn go_to_answer(&mut self, ctx: &Context, hit: &Hit) {
        self.status = None;
        // A form stays behind as it is. The example keeps its baseline.
        if self.draft.is_some() {
            self.restore_draft();
        }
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
            gap(
                t!("Stop the running schedule first."),
                mark!("Stop schedule"),
            )
        } else if self.baseline.as_deref().and_then(Opened::study).is_none() {
            // The page offers the saved snapshots, or a file when there are none.
            let label = if self.history.entries.is_empty() {
                mark!("Choose a file…")
            } else {
                mark!("Check to repeat")
            };
            gap(t!("Choose an earlier check first."), label)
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
        let unsent = || {
            gap(
                t!("{provider} sends no requests.", provider = who),
                mark!("Model"),
            )
        };
        let repeats = t!("Checking again repeats the questions of the earlier check.");
        let typed = !form.paired && form.table;
        let own = form.settings.pack.as_ref().filter(|_| !typed);
        let scheduled = page == Page::Confirm { schedule: true };
        let base = self.baseline.as_deref().and_then(Opened::study);
        let options = matches!(place.at, At::Model | At::Request | At::Review);
        match (place.at, place.name) {
            (At::Model, same!("Provider")) => None,
            (_, name) if !form.chosen && (options || name == same!("Save defaults")) => {
                gap(t!("Choose where your model runs first."), mark!("Model"))
            }
            (At::Model, same!("Model identifier")) if provider == Provider::Mock => gap(
                t!("{provider} needs no model.", provider = who),
                mark!("Model"),
            ),
            (At::Model, same!("Simulated responses")) if provider != Provider::Mock => {
                let who = editor::provider_label(Provider::Mock);
                gap(t!("Only for {provider}.", provider = who), mark!("Model"))
            }
            (At::Model, same!("API key")) if !provider.remote() => gap(
                t!("{provider} needs no key.", provider = who),
                mark!("Model"),
            ),
            (At::Benchmark, _) if form.paired => gap(repeats, mark!("Questions to repeat")),
            (At::Extra, same!("Seed")) => {
                let (pack, label) = if form.paired {
                    let repeated = base.map(|record| &record.run().plan.settings);
                    let pack = repeated.and_then(|settings| settings.pack.as_ref());
                    (pack, mark!("Questions to repeat"))
                } else {
                    (own, mark!("Built-in questions"))
                };
                (typed || pack.is_some_and(|pack| pack.fixed()))
                    .then(|| gap(t!("Fixed questions use no seed."), label))
                    .flatten()
            }
            (At::Extra, _) if form.paired => gap(repeats, mark!("Questions to repeat")),
            (At::Extra, same!("Attempts per task")) => None,
            (At::Extra, same!("Save defaults")) if self.preferences_issue => {
                gap(t!("Reset the damaged preferences first."), mark!("Model"))
            }
            (At::Extra, same!("Save defaults")) if form.settings.pack.is_none() => None,
            (At::Extra, _) if typed || own.is_some() => gap(
                t!("Only for the built-in questions."),
                mark!("Built-in questions"),
            ),
            (At::Request, same!("Server address on this computer")) if !provider.local() => {
                gap(t!("Only for a server on this computer."), mark!("Model"))
            }
            (At::Request, _) if !sends => unsent(),
            (At::Request, same!("Settings profile")) if self.shelf.problem.is_some() => gap(
                t!("The saved models and profiles cannot be read."),
                mark!("Model"),
            ),
            (At::Request, same!("Reasoning effort")) if provider.efforts().is_empty() => gap(
                t!("{provider} takes no reasoning effort.", provider = who),
                mark!("Model"),
            ),
            (At::Review, _) if !sends => unsent(),
            (At::Review, same!("Stop after reported USD")) if provider != Provider::Openrouter => {
                gap(
                    t!("Only OpenRouter reports what an answer cost."),
                    mark!("Model"),
                )
            }
            (At::Review, _) if scheduled && self.mixed(base) => gap(
                t!("Choose a provider of the same kind as in the earlier check first."),
                mark!("Model"),
            ),
            (At::Review, _) if scheduled && capture::interval(&self.every).is_err() => {
                gap(t!("Correct the interval first."), mark!("Every"))
            }
            (At::Review, _) if form.name.trim().is_empty() => gap(
                t!("Enter a model identifier first."),
                mark!("Model identifier"),
            ),
            (At::Review, _) if !scheduled && !form.seeded() => {
                gap(t!("Correct the seed first."), mark!("Seed"))
            }
            (At::Review, _) if form.refusal().is_some() => {
                gap(t!("Correct the settings first."), mark!("Model identifier"))
            }
            (At::Review, _) if typed && !scheduled && !form.sheet.whole(self.library.saved()) => {
                gap(t!("Write your questions first."), mark!("Questions"))
            }
            (At::Schedule, _) => self.schedule_gap(),
            (At::Interface, same!("Sidebar")) if self.menu() => gap(
                t!("Choose the sidebar under Navigation first."),
                mark!("Navigation"),
            ),
            // The label is translated already, which `said` leaves as it is.
            (At::Library, _) if let Some(draft) = &self.library.draft => {
                gap(say(crate::library::OPEN_DRAFT), draft.save_label())
            }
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
            None => place.location(),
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
            if page == Page::New {
                self.editor.straight = false;
            } else if page == (Page::Confirm { schedule: false }) && !self.editor.paired {
                self.go_to_check();
            }
        }
        self.shell.book.leave_page();
        self.library.leave();
        self.status = missing.as_ref().map(|gap| (gap.reason.clone(), false));
        let scheduling = page == Page::Schedule;
        let steps = page == Page::New && !self.editor.paired;
        let label = missing.as_ref().map_or(place.label, |gap| gap.label);
        let label = match (label, self.editor.paired) {
            (same!("Model"), true) => mark!("Model to ask"),
            (same!("Model"), false) => mark!("Which model do you use?"),
            (same!("Questions"), false) => mark!("What do you want to ask it?"),
            (same!("Seed"), true) => mark!("Fresh seed"),
            (same!("Model identifier"), _) if self.editor.provider == Provider::Manual => {
                mark!("Model name")
            }
            (label, _) => label,
        };
        let named = matches!(
            label,
            same!("Model identifier") | same!("Model name") | same!("Simulated responses")
        );
        let seed = matches!(label, same!("Seed") | same!("Fresh seed"));
        let extra = missing.is_none() && matches!(place.at, At::Extra | At::Request) || seed;
        if steps {
            let (step, folded) = step_of(label);
            self.editor.step = step;
            if folded {
                unfold(ctx, steps::more_id(step));
            }
        } else if page == (Page::Confirm { schedule: false }) {
            unfold(ctx, steps::review_more_id());
        } else if named {
            unfold(ctx, disclosure_id(("change-model", scheduling)));
        } else if extra {
            unfold(ctx, disclosure_id(("advanced-settings", scheduling)));
        }
        // The result alone shows none of these but the button that asks again.
        if place.at == At::Results && self.reading.tab == Tab::Result {
            self.reading.tab = match place.name {
                same!("Check again") => Tab::Result,
                same!("Answers") => Tab::Answers,
                same!("Details") => Tab::Details,
                _ => Tab::Statistics,
            };
        }
        let name = match label {
            "" => self.last_tab().into(),
            label => said(label),
        };
        point_at(ctx, &name);
    }

    /// The last tab has a name of its own in a comparison.
    fn last_tab(&self) -> &'static str {
        if self.page == Page::Compare {
            t!("Analysis")
        } else {
            t!("Details")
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
                    let wait = say(crate::library::OPEN_DRAFT);
                    self.status = Some((wait.into(), false));
                }
                point_at(ctx, name);
            }
        }
    }
}
