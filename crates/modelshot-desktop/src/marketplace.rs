//! Benchmarks that other people share. The list and every file come from one
//! public address and are read only from this page. Nothing is captured or
//! paid for here. `community` holds what needs an account.
use super::*;
use crate::community::{Desk, View};
use crate::icons::Icon;
use crate::reader::passage;
use crate::refusals::told;
use crate::shell::{Edges, page_bar, page_bar_back, scroll_page};
use egui::Ui;
use library::Origin;
use modelshot_core::listing::{Community, Entry as Item, LICENSES, Listing, Order, language_name};
use modelshot_engine::{
    catalog::{self, Catalog, Source},
    load_pack,
};
use modelshot_lang::folded;
use std::collections::BTreeMap;

pub(super) const WIDTH: f32 = 920.;
/// An open window reads the list again on its own after this time.
const AGAIN: Duration = Duration::from_secs(24 * 60 * 60);
/// How many rows and topics are offered at once.
const ROWS: usize = 60;
const TOPICS: usize = 40;
/// The second click of a double click arrives well before this.
pub(super) const SETTLE: Duration = Duration::from_millis(600);

pub(super) type Answer<T> = mpsc::Receiver<std::result::Result<T, modelshot_engine::Error>>;
/// The message on screen, and whether it is about a failure.
type Shown<'a> = Option<&'a (String, bool)>;

#[derive(Default)]
pub(super) struct Market {
    /// Missing in tests, which therefore never reach the network.
    pub source: Option<Source>,
    offer: Option<Offer>,
    /// Why the list could not be read, in English.
    pub problem: Option<String>,
    reading: Option<Answer<Catalog>>,
    /// When this window last asked for the list.
    asked: Option<Instant>,
    restored: bool,
    filter: Filter,
    pub open: Option<Item>,
    fetches: Vec<Fetch>,
    /// The downloads that failed since the last message went away, by reason.
    failed: Vec<(String, Vec<String>)>,
    /// Something has changed since the reading started.
    stale: bool,
    /// The benchmark that has just arrived, and when.
    landed: Option<(String, Instant)>,
    pub desk: Desk,
}

#[derive(Clone, Default, PartialEq)]
struct Filter {
    query: String,
    language: Option<String>,
    topic: Option<String>,
    order: Order,
}

const ORDERS: [(Order, &str); 3] = [
    (Order::Newest, mark!("Newest first")),
    (Order::Downloads, mark!("Most downloaded")),
    (Order::Rating, mark!("Best rated")),
];

impl Filter {
    fn keeps(&self, entry: &Item) -> bool {
        self.language.as_ref().is_none_or(|l| *l == entry.language)
            && self.topic.as_ref().is_none_or(|t| entry.tags.contains(t))
            && self.finds(entry)
    }

    /// Every word stands in the description, or in the names that the rows
    /// and the choices show for its language and its topics.
    fn finds(&self, entry: &Item) -> bool {
        if entry.matches(&self.query) {
            return true;
        }
        let topics = entry.tags.iter().map(|tag| readable(tag));
        let names: Vec<_> = topics.chain([language(&entry.language)]).collect();
        let names = folded(&names.join(" "));
        let mut words = self.query.split_whitespace();
        words.all(|word| names.contains(&folded(word)) || entry.matches(word))
    }
}

/// The list as the page shows it, worked out once and not on every frame.
struct Offer {
    fetched_ms: u64,
    skipped: usize,
    latest: Vec<Item>,
    languages: Vec<(String, usize)>,
    topics: Vec<(String, usize)>,
    /// The filter that `found` answers to, and how many rows are open.
    filter: Filter,
    found: Vec<usize>,
    rows: usize,
}

impl Offer {
    fn new(catalog: &Catalog) -> Self {
        let latest: Vec<Item> = catalog.latest().into_iter().cloned().collect();
        let mut topics = tally(latest.iter().flat_map(|e| &e.tags));
        topics.truncate(TOPICS);
        Self {
            fetched_ms: catalog.fetched_ms,
            skipped: catalog.skipped,
            languages: tally(latest.iter().map(|e| &e.language)),
            topics,
            filter: Filter::default(),
            found: (0..latest.len()).collect(),
            rows: ROWS,
            latest,
        }
    }

    fn apply(&mut self, filter: &Filter) {
        if self.filter != *filter {
            self.filter = filter.clone();
            self.rows = ROWS;
            let kept = self.latest.iter().enumerate();
            self.found = kept
                .filter(|(_, e)| filter.keeps(e))
                .map(|(i, _)| i)
                .collect();
            let order = self.filter.order;
            let latest = &self.latest;
            self.found
                .sort_by_key(|i| std::cmp::Reverse(order.score(&latest[*i])));
        }
    }
}

struct Fetch {
    sha256: String,
    title: String,
    /// Keep it in the library, or only read its questions.
    keep: bool,
    answer: Answer<Listing>,
}

impl Market {
    #[cfg(test)]
    pub fn busy(&self) -> bool {
        self.reading.is_some() || !self.fetches.is_empty() || self.desk.working()
    }

    #[cfg(test)]
    pub fn search(&mut self, query: &str) {
        self.filter.query = query.into();
    }

    #[cfg(test)]
    pub fn first(&self) -> Item {
        self.offer.as_ref().unwrap().latest[0].clone()
    }

    pub fn show(&mut self, catalog: &Catalog, home: &Home) {
        self.offer = Some(Offer::new(catalog));
        if catalog.accounts {
            let service = self.source.as_ref().and_then(Source::service);
            self.desk.connect(service, home);
        }
        // The page on screen follows the new list.
        if let (Some(open), Some(offer)) = (&mut self.open, &self.offer)
            && let Some(entry) = offer.latest.iter().find(|e| e.sha256 == open.sha256)
        {
            *open = entry.clone();
        }
    }

    /// Count a rating of this reader at once. The list has it a little later.
    pub fn rated(&mut self, name: &str, before: Option<u8>, after: Option<u8>) {
        let listed = self.offer.iter_mut().flat_map(|o| &mut o.latest);
        let same = |e: &&mut Item| e.name.eq_ignore_ascii_case(name);
        for entry in listed.chain(&mut self.open).filter(same) {
            if let Some(community) = &mut entry.community {
                let count = |stars: Option<u8>| u32::from(stars.is_some());
                let stars = |stars: Option<u8>| stars.map_or(0, u32::from);
                community.ratings =
                    (community.ratings + count(after)).saturating_sub(count(before));
                community.stars = (community.stars + stars(after)).saturating_sub(stars(before));
            }
        }
    }

    /// The section about what the page shows now.
    pub fn subject(&self) -> Topic {
        match (self.desk.view, &self.open) {
            (Some(view), _) => view.subject(),
            (None, Some(_)) => Topic::MarketEntry,
            (None, None) => Topic::Marketplace,
        }
    }

    /// Use the public marketplace, or the one that the environment names.
    pub fn connect(&mut self) {
        match Source::discover() {
            Ok(source) => self.source = Some(source),
            Err(e) => self.problem = Some(e.to_string()),
        }
    }

    /// Read the list after a change. One that is on its way may be older.
    pub fn read_again(&mut self, home: &Home) {
        self.stale = self.reading.is_some();
        self.read(home);
    }

    fn read(&mut self, home: &Home) {
        let Some(source) = self.source.clone() else {
            return;
        };
        if self.reading.is_some() {
            return;
        }
        let home = home.clone();
        self.asked = Some(Instant::now());
        self.reading = Some(work(move || source.list(&home)));
    }

    /// Take up the saved copy, once and without a connection.
    pub fn restore(&mut self, home: &Home) {
        if !self.restored {
            self.restored = true;
            if let Some(catalog) = self.source.as_ref().and_then(|s| s.cached(home)) {
                self.show(&catalog, home);
            }
        }
    }

    /// Show the saved copy at once and ask for the list when it is old.
    fn arrive(&mut self, home: &Home) {
        self.restore(home);
        let due = self.asked.is_none_or(|at| at.elapsed() > AGAIN);
        if due
            && self
                .offer
                .as_ref()
                .is_none_or(|o| catalog::stale(o.fetched_ms))
        {
            self.read(home);
        }
    }

    fn fetch(&mut self, entry: &Item, keep: bool) {
        if let Some(source) = self.source.clone() {
            let wanted = entry.clone();
            // Nobody waits any longer for the questions of another one.
            self.fetches.retain(|f| f.keep);
            self.fetches.push(Fetch {
                sha256: entry.sha256.clone(),
                title: entry.title.clone(),
                keep,
                answer: work(move || source.download(&wanted)),
            });
        }
    }

    /// What the message about downloads that failed says. By then nobody may
    /// be on the page of any of them.
    fn missing(&self) -> String {
        let told = self.failed.iter().map(|(detail, titles)| {
            let titles = titles.join(", ");
            t!(
                "Not saved to your library: {titles}. {detail}",
                titles,
                detail
            )
        });
        told.collect::<Vec<_>>().join(" ")
    }

    /// Name one more, beside those that the message on screen names already.
    fn fail(&mut self, status: Shown, title: String, detail: String) -> String {
        if !self.missed(status) {
            self.failed.clear();
        }
        match self.failed.iter_mut().find(|(d, _)| *d == detail) {
            Some((_, titles)) => titles.push(title),
            None => self.failed.push((detail, vec![title])),
        }
        self.missing()
    }

    /// Whether the message on screen names downloads that failed.
    fn missed(&self, status: Shown) -> bool {
        !self.failed.is_empty() && status.is_some_and(|(text, _)| text.ends_with(&self.missing()))
    }
}

/// Run a slow read beside the interface and hand over its result.
pub(super) fn work<T: Send + 'static>(
    read: impl FnOnce() -> std::result::Result<T, modelshot_engine::Error> + Send + 'static,
) -> Answer<T> {
    let (sender, answer) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(read());
    });
    answer
}

/// The result of a finished worker, or None while it is busy.
pub(super) fn finished<T>(
    answer: &Answer<T>,
) -> Option<std::result::Result<T, modelshot_engine::Error>> {
    match answer.try_recv() {
        Ok(result) => Some(result),
        Err(mpsc::TryRecvError::Empty) => None,
        Err(mpsc::TryRecvError::Disconnected) => Some(Err(modelshot_engine::account::refused(
            "stopped",
            mark!("It stopped. Try again."),
        ))),
    }
}

/// The names that a preview and the editor use as well.
pub(super) fn grading_name(key: &str) -> String {
    let name = match key {
        "exact" => t!("Exact text"),
        "json-fields" => t!("JSON fields"),
        "final-answer" => t!("Short answer"),
        "written" => t!("Judged by a person" as answer),
        "rust" => t!("Rust submission"),
        other => return readable(other),
    };
    name.into()
}

/// How the answers are graded, for someone who has not used that kind yet.
pub(super) fn grading_detail(key: &str) -> &'static str {
    match key {
        "exact" => t!("The whole answer has to match the reference."),
        "json-fields" => t!("The answer is a JSON object, and every field counts."),
        "final-answer" => {
            t!("Only the text after “The answer is:” counts, so a model can reason first.")
        }
        "written" => t!("You, or a model you choose, judge each answer by its criteria."),
        _ => t!("This kind of grading has its own rules."),
    }
}

fn kilobytes(bytes: u64) -> String {
    t!("{kb} KB", kb = whole(bytes.div_ceil(1000)))
}

/// The language of a benchmark, by its name in the language of the reader.
pub(super) fn language(code: &str) -> String {
    say(&language_name(code)).into_owned()
}

/// Languages or topics with how many benchmarks have each, common ones first.
fn tally<'a>(values: impl Iterator<Item = &'a String>) -> Vec<(String, usize)> {
    let mut counts: BTreeMap<&String, usize> = BTreeMap::new();
    for value in values {
        *counts.entry(value).or_default() += 1;
    }
    let mut found: Vec<_> = counts.into_iter().map(|(v, n)| (v.clone(), n)).collect();
    found.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    found
}

fn choose(
    ui: &mut Ui,
    salt: &str,
    any: &str,
    chosen: &mut Option<String>,
    options: &[(String, usize)],
    name: impl Fn(&str) -> String,
) {
    combo(salt)
        .width(170.)
        .selected_text(chosen.as_deref().map_or_else(|| any.to_owned(), &name))
        .show_ui(ui, |ui| {
            ui.selectable_value(chosen, None, any);
            for (value, count) in options {
                let label = format!("{} ({count})", name(value));
                ui.selectable_value(chosen, Some(value.clone()), label);
            }
            help::explains(ui, ui.min_rect(), Topic::MarketFilters);
        });
}

/// The average with its number of ratings, "4.5 of 5, 12 ratings".
pub(super) fn rating(community: &Community) -> Option<String> {
    let average = community.average()?;
    Some(plural!(
        community.ratings,
        "{average} of 5, 1 rating",
        "{average} of 5, {n} ratings",
        average = decimal(average.into(), 1)
    ))
}

/// When a list was read that is shown because a newer one did not arrive, or
/// from the future of a clock that has been put right since. Whole sentences, because `ago` gives a
/// text that stands alone.
fn read_on(ms: u64, now: u64) -> String {
    match now.checked_sub(ms).map(|age| age / 60_000) {
        Some(0) => t!("This list was read just now.").into(),
        Some(minutes @ 1..=59) => t!("This list was read {minutes} min ago.", minutes),
        Some(minutes @ 60..=1439) => {
            t!("This list was read {hours} h ago.", hours = minutes / 60)
        }
        Some(minutes @ 1440..=43_199) => plural!(
            minutes / 1440,
            "This list was read 1 day ago.",
            "This list was read {n} days ago."
        ),
        _ => t!("This list was read on {date}.", date = ago(ms, now)),
    }
}

/// The first lines of a text. The whole of it is on the next page.
fn opening(ui: &mut Ui, text: &str, lines: usize) {
    let ink = colors(ui).secondary;
    let font = regular(size::BODY);
    let mut job = egui::text::LayoutJob::simple(text.to_owned(), font, ink, ui.available_width());
    job.wrap.max_rows = lines;
    let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
    ui.label(galley);
}

/// One benchmark of the list. True when it was chosen.
fn entry_row(ui: &mut Ui, entry: &Item, owned: bool) -> bool {
    let c = colors(ui);
    let id = egui::Id::unique(("market-entry", &entry.name));
    row(ui, id, &entry.title, |ui| {
        ui.vertical(|ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 4.;
            ui.add_space(3.);
            egui::Sides::new()
                .height(20.)
                .shrink_left()
                .truncate()
                .show(
                    ui,
                    |ui| ui.label(words(&entry.title, Weight::Semibold, size::BODY, c.ink)),
                    |ui| {
                        if owned {
                            tag(ui, t!("In your library"), Tone::Good);
                        }
                    },
                );
            opening(ui, &entry.summary, 2);
            let mut facts = vec![
                plural!(entry.questions, "1 question", "{n} questions"),
                language(&entry.language),
            ];
            facts.extend(entry.community.as_ref().and_then(rating));
            let downloads = entry.community.as_ref().map_or(0, |c| c.downloads);
            if downloads > 0 {
                facts.push(plural!(downloads, "1 download", "{n} downloads"));
            }
            facts.push(entry.author.clone());
            let text = words(facts.join("  ·  "), Weight::Regular, size::SMALL, c.muted);
            ui.add(egui::Label::new(text).truncate());
            ui.add_space(3.);
        });
    })
    .about(ui, Topic::MarketEntry)
    .on_hover_cursor(egui::CursorIcon::PointingHand)
    .clicked()
}

impl App {
    /// Take in what the workers have read. It never interrupts a schedule.
    pub(super) fn market_poll(&mut self, ctx: &egui::Context) {
        let market = &mut self.market;
        if market.reading.is_none() && market.fetches.is_empty() {
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(100));
        if let Some(result) = market.reading.as_ref().and_then(finished) {
            market.reading = None;
            match result {
                Ok(catalog) => {
                    market.show(&catalog, &self.home);
                    market.problem = None;
                }
                Err(e) => market.problem = Some(e.to_string()),
            }
            if std::mem::take(&mut market.stale) {
                market.read(&self.home);
            }
        }
        let mut done = Vec::new();
        market.fetches.retain_mut(|fetch| {
            let result = finished(&fetch.answer);
            let waiting = result.is_none();
            done.extend(result.map(|r| (fetch.sha256.clone(), fetch.title.clone(), fetch.keep, r)));
            waiting
        });
        for (sha256, title, keep, result) in done {
            // Whoever left the page no longer waits for its questions.
            let here = self.page == Page::Marketplace
                && self
                    .market
                    .open
                    .as_ref()
                    .is_some_and(|e| e.sha256 == sha256);
            if !keep && !here {
                continue;
            }
            let result = match result {
                Ok(listing) => self
                    .received(listing, sha256, keep)
                    .map_err(|e| say(&e.to_string()).into_owned()),
                Err(e) => Err(told(&e)),
            };
            if let Err(e) = result {
                let detail = sentence(&say(&e.to_string()));
                let text = if keep {
                    self.market.fail(self.status.as_ref(), title, detail)
                } else {
                    detail
                };
                self.status = Some((text, true));
            }
        }
    }

    fn received(&mut self, listing: Listing, sha256: String, keep: bool) -> Result<()> {
        self.guard_pack(&listing.pack)?;
        if keep {
            self.home.add_pack(&listing.pack)?;
            self.library.reread();
            self.market.landed = Some((sha256, Instant::now()));
            let text = t!("{benchmark} is in your library.", benchmark = listing.title);
            // Another one that failed a moment ago is still not there.
            self.status = Some(if self.market.missed(self.status.as_ref()) {
                (format!("{text} {}", self.market.missing()), true)
            } else {
                (text, false)
            });
        } else {
            self.library.preview(listing.pack, Origin::Marketplace);
            self.page = Page::Library;
        }
        Ok(())
    }

    /// Whether this exact benchmark is in the library.
    fn owned(&self, entry: &Item) -> bool {
        let path = catalog::library_path(&self.home, entry);
        self.library.saved().iter().any(|saved| saved.path == path)
    }

    pub(super) fn market_page(&mut self, ui: &mut Ui) {
        self.market.arrive(&self.home);
        self.saved_benchmarks();
        if let Some(view) = self.market.desk.view {
            self.desk_page(ui, view);
            return;
        }
        match self.market.open.clone() {
            Some(entry) => {
                if let Err(e) = self.market_entry(ui, &entry) {
                    self.fail(&*e);
                }
            }
            None => self.market_list(ui),
        }
    }

    fn market_list(&mut self, ui: &mut Ui) {
        let busy = self.market.reading.is_some();
        let mut refresh = false;
        let mut view = None;
        let desk = &self.market.desk;
        page_bar(
            ui,
            Edges::column(ui, WIDTH),
            |ui| titled(ui, t!("Marketplace"), Topic::Marketplace),
            |ui| {
                ui.spacing_mut().item_spacing.x = 7.;
                if desk.service.is_some() {
                    let publish = primary(ui, t!("Publish a benchmark"));
                    if publish.about(ui, Topic::Publish).clicked() {
                        view = Some(View::Publish);
                    }
                    let known = desk.session.is_some();
                    let (text, topic) = match known {
                        true => (t!("Your account"), Topic::Account),
                        false => (t!("Sign in"), Topic::SignIn),
                    };
                    if companion(ui, text).about(ui, topic).clicked() {
                        view = Some(View::Account);
                    }
                }
                if self.market.source.is_some() && self.market.offer.is_some() {
                    let text = if busy {
                        t!("Reading…")
                    } else {
                        t!("Refresh" as action)
                    };
                    refresh = ui
                        .add_enabled_ui(!busy, |ui| companion(ui, text))
                        .inner
                        .about(ui, Topic::Marketplace)
                        .on_hover_text(t!("Read the public list again."))
                        .clicked();
                }
            },
        );
        if let Some(view) = view {
            self.market.desk.open(view);
            return;
        }
        let Some(mut offer) = self.market.offer.take() else {
            if self.market_missing(ui, busy) || refresh {
                self.market.read(&self.home);
            }
            return;
        };
        let mut chosen = None;
        scroll_page(ui, "marketplace", WIDTH, |ui| {
            ui.spacing_mut().item_spacing.y = space::S;
            hint(
                ui,
                t!(
                    "Benchmarks that people share. Choose one to see what it tests and its first question before you download it."
                ),
            );
            let filter = &mut self.market.filter;
            ui.horizontal_wrapped(|ui| {
                // The lists beside it keep their sign on the same line.
                let lists = [offer.languages.len(), offer.topics.len()];
                let lists = lists.iter().filter(|n| **n > 1).count() as f32;
                let room = ui.available_width() - lists * 200. - 30.;
                search(
                    ui,
                    &mut filter.query,
                    t!("Search benchmarks"),
                    room.clamp(180., 300.),
                );
                if offer.languages.len() > 1 {
                    let (chosen, options) = (&mut filter.language, &offer.languages);
                    let salt = "market-language";
                    choose(ui, salt, t!("Any language"), chosen, options, language);
                }
                if offer.topics.len() > 1 {
                    let (chosen, options) = (&mut filter.topic, &offer.topics);
                    choose(
                        ui,
                        "market-topic",
                        t!("Any topic"),
                        chosen,
                        options,
                        readable,
                    );
                }
                if offer.latest.iter().any(|e| e.community.is_some()) {
                    let name = ORDERS.iter().find(|(o, _)| *o == filter.order);
                    combo("market-order")
                        .width(150.)
                        .selected_text(name.map_or("".into(), |(_, name)| say(name)))
                        .show_ui(ui, |ui| {
                            for (order, name) in ORDERS {
                                ui.selectable_value(&mut filter.order, order, say(name));
                            }
                            help::explains(ui, ui.min_rect(), Topic::MarketFilters);
                        });
                }
                help::sign(ui, Topic::MarketFilters);
            })
            .response
            .about(ui, Topic::MarketFilters);
            // Below the search, which would lose the keyboard if it moved.
            if let Some(problem) = &self.market.problem {
                let read = read_on(offer.fetched_ms, now_ms().unwrap_or_default());
                let text = format!("{} {read}", sentence(problem));
                callout_with(ui, Tone::Warn, &text, |ui| {
                    refresh |= ui
                        .add_enabled_ui(!busy, |ui| secondary(ui, t!("Try again")))
                        .inner
                        .about(ui, Topic::Marketplace)
                        .clicked();
                });
            }
            offer.apply(&self.market.filter);
            let newer = (offer.skipped > 0).then(|| {
                plural!(
                    offer.skipped,
                    "1 benchmark needs a newer version of Modelshot.",
                    "{n} benchmarks need a newer version of Modelshot."
                )
            });
            if offer.latest.is_empty() {
                let detail = newer.as_deref();
                let detail = detail.unwrap_or(t!("No benchmark is published at this address."));
                empty(ui, Icon::Market, t!("Nothing here yet"), detail);
                return;
            }
            if offer.found.is_empty() {
                let detail = t!("Try other words, or show every benchmark.");
                empty(ui, Icon::Search, t!("Nothing matches"), detail);
                let clear = |ui: &mut Ui| way_out(ui, t!("Clear the filters"));
                if help::about(ui, Topic::MarketFilters, clear) {
                    self.market.filter = Filter::default();
                }
                return;
            }
            list(ui, |ui| {
                for (i, at) in offer.found.iter().take(offer.rows).enumerate() {
                    let entry = &offer.latest[*at];
                    if i > 0 {
                        list_divider(ui);
                    }
                    if entry_row(ui, entry, self.owned(entry)) {
                        chosen = Some(entry.clone());
                    }
                }
            });
            let rest = offer.found.len().saturating_sub(offer.rows);
            let more = plural!(rest.min(ROWS), "Show 1 more", "Show {n} more");
            let more = |ui: &mut Ui| way_out(ui, &more);
            if rest > 0 && help::about(ui, Topic::Marketplace, more) {
                offer.rows += ROWS;
            }
            if let Some(newer) = newer {
                hint(ui, newer);
            }
            ui.add_space(space::XS);
            // A folder is no site, and only a site can have accounts.
            let place = self.market.source.as_ref().map(Source::place);
            let site = place.unwrap_or_default();
            let about = match &self.market.source {
                Some(Source::Folder(_)) => t!(
                    "The list comes from a folder on this computer and is read again when it is a day old. Your snapshots, benchmarks and keys are never sent."
                )
                .into(),
                _ if self.market.desk.service.is_some() => t!(
                    "The list comes from {site} and is read again when it is a day old. Your snapshots and keys are never sent, and a benchmark only when you publish it.",
                    site
                ),
                _ => t!(
                    "The list comes from {site} and is read again when it is a day old. Your snapshots, benchmarks and keys are never sent.",
                    site
                ),
            };
            hint(ui, about);
        });
        self.market.offer = Some(offer);
        if refresh {
            // Look again at what is in the library too.
            self.library.reread();
            self.market.read(&self.home);
        }
        if chosen.is_some() {
            self.market.open = chosen;
        }
    }

    /// The page without a list. True when the reader asks for it again.
    fn market_missing(&self, ui: &mut Ui, busy: bool) -> bool {
        if busy {
            empty(
                ui,
                Icon::Market,
                t!("Reading the list…"),
                t!("This takes a moment the first time."),
            );
            return false;
        }
        let detail = match &self.market.problem {
            Some(problem) => sentence(problem),
            None => t!("There is no address to read it from.").into(),
        };
        let title = t!("The marketplace is not available");
        empty(ui, Icon::Market, title, &detail);
        let again = |ui: &mut Ui| way_out(ui, t!("Try again"));
        self.market.source.is_some() && help::about(ui, Topic::Marketplace, again)
    }

    fn market_entry(&mut self, ui: &mut Ui, entry: &Item) -> Result<()> {
        let c = colors(ui);
        let owned = self.owned(entry);
        let mut fetches = self.market.fetches.iter();
        let busy = fetches.find(|f| f.sha256 == entry.sha256).map(|f| f.keep);
        let landed = self.market.landed.as_ref();
        let settling = landed
            .filter(|(sha256, at)| *sha256 == entry.sha256 && at.elapsed() < SETTLE)
            .map(|(_, at)| SETTLE.saturating_sub(at.elapsed()));
        if let Some(rest) = settling {
            ui.ctx().request_repaint_after(rest);
        }
        let mut use_it = false;
        let mut read_it = false;
        let mut download = false;
        let back = page_bar_back(
            ui,
            Edges::column(ui, WIDTH),
            (t!("Marketplace"), Topic::MarketEntry),
            |ui| {
                ui.spacing_mut().item_spacing.x = 7.;
                ui.add_enabled_ui(busy.is_none(), |ui| {
                    if owned {
                        // It takes the place of Download, so a second click
                        // there must not press it.
                        let button = primary(ui, t!("Use in new snapshot"));
                        let button = button.about(ui, Topic::MarketDownload);
                        use_it = button.clicked() && settling.is_none();
                    } else {
                        let text = match busy {
                            Some(true) => t!("Downloading…"),
                            _ => t!("Download" as action),
                        };
                        download = primary(ui, text)
                            .about(ui, Topic::MarketDownload)
                            .on_hover_text(t!("Verify the file and add it to your library."))
                            .clicked();
                    }
                    let text = match busy {
                        Some(false) => t!("Opening…"),
                        _ => t!("Read all questions"),
                    };
                    read_it = companion(ui, text)
                        .about(ui, Topic::MarketEntry)
                        .on_hover_text(t!("See every question and answer before you decide."))
                        .clicked();
                });
            },
        );
        scroll_page(ui, ("market-entry", &entry.sha256), WIDTH, |ui| {
            ui.spacing_mut().item_spacing.y = space::S;
            selectable(ui, |ui| {
                headline(ui, &entry.title);
                ui.label(words(
                    &entry.summary,
                    Weight::Regular,
                    size::HEADING,
                    c.secondary,
                ));
            });
            ui.horizontal_wrapped(|ui| {
                if owned {
                    tag(ui, t!("In your library"), Tone::Good);
                }
                for topic in &entry.tags {
                    tag(ui, &readable(topic), Tone::Neutral);
                }
            });
            ui.add_space(space::S);
            let facts = |ui: &mut Ui| {
                ui.spacing_mut().item_spacing.y = 6.;
                let mut line = |key, value: String| {
                    let text = words(value, Weight::Regular, size::BODY, c.ink);
                    fact(ui, key, text);
                };
                let [easy, medium, hard] = entry.levels;
                let questions = entry.questions;
                let text = if entry.fixed {
                    t!(
                        "{questions} ({easy} easy, {medium} medium, {hard} hard). The same ones in every snapshot.",
                        questions,
                        easy,
                        medium,
                        hard
                    )
                } else {
                    t!(
                        "{questions} ({easy} easy, {medium} medium, {hard} hard). Each has variants, so a recheck can ask new ones.",
                        questions,
                        easy,
                        medium,
                        hard
                    )
                };
                line(t!("Questions"), text);
                line(t!("Language"), language(&entry.language));
                for (i, key) in entry.grading.iter().enumerate() {
                    let text = format!("{}. {}", grading_name(key), grading_detail(key));
                    line(if i == 0 { t!("Grading") } else { "" }, text);
                }
                line(t!("Author"), entry.author.clone());
                if let Some(before) = &entry.earlier_author {
                    line(t!("Earlier author"), before.clone());
                }
                if let Some(community) = &entry.community {
                    line(
                        t!("Published by" as benchmark),
                        t!("{account} on GitHub", account = community.publisher),
                    );
                    line(t!("Downloads" as count), whole(community.downloads));
                }
                // Who wrote it before can have asked for more, so then nothing
                // is promised.
                let terms = LICENSES.iter().find(|(id, _)| *id == entry.license);
                let license = &entry.license;
                let terms = match (&entry.earlier_terms, &entry.earlier_author) {
                    (Some(terms), _) => t!(
                        "{license}. The earlier terms still apply: {terms}",
                        license,
                        terms
                    ),
                    (None, Some(_)) => t!("{license}. Credit the earlier author too.", license),
                    _ => {
                        let terms = terms.map_or("", |(_, text)| text);
                        format!("{license}. {}", sentence(terms))
                    }
                };
                line(t!("Reuse terms"), terms);
                line(
                    t!("Version"),
                    t!(
                        "{version}, added on {date} ({size})",
                        version = entry.version,
                        date = day(&entry.added),
                        size = kilobytes(entry.bytes)
                    ),
                );
            };
            help::about(ui, Topic::MarketEntry, |ui| selectable(ui, facts));
            ui.add_space(space::S);
            let id = egui::Id::unique(("market-sample", &entry.sha256));
            help::about(ui, Topic::MarketEntry, |ui| {
                passage(ui, id, t!("First question"), &entry.sample, None);
            });
            hint(
                ui,
                t!(
                    "A benchmark holds questions and answers, never programs. Modelshot verifies the file, not whether every answer is right, so read the questions before you rely on a score."
                ),
            );
            let file = (t!("Name and verification"), Topic::MarketDownload);
            disclosure(ui, "market-file", file, |ui| {
                selectable(ui, |ui| {
                    hint(
                        ui,
                        t!(
                            "{benchmark}, version {version}",
                            benchmark = entry.name,
                            version = entry.version
                        ),
                    );
                    let digest = format!("{} {}", same!("SHA-256"), entry.sha256);
                    ui.add(egui::Label::new(mono(digest, c.ink)).wrap());
                });
            });
            self.opinions(ui, entry);
        });
        if back {
            self.market.open = None;
            self.market.desk.sure = None;
        }
        if download {
            self.status = None;
            self.market.fetch(entry, true);
        }
        if read_it || use_it {
            self.status = None;
            // A file that is gone or damaged is downloaded again.
            let kept = owned
                .then(|| load_pack(&catalog::library_path(&self.home, entry)).ok())
                .flatten();
            let Some(pack) = kept else {
                self.library.reread();
                self.market.fetch(entry, owned);
                return Ok(());
            };
            self.guard_pack(&pack)?;
            if use_it {
                self.navigate(Page::New);
                self.editor.use_pack(pack);
            } else {
                self.library.preview(pack, Origin::Marketplace);
                self.page = Page::Library;
            }
        }
        Ok(())
    }
}
