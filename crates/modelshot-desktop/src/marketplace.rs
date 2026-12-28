//! Benchmarks that other people share. The list and every file come from one
//! public address and are read only from this page. Nothing is captured or
//! paid for here. `community` holds what needs an account.
use super::*;
use crate::charts::{self, Daily, level_tile};
use crate::community::{Desk, View};
use crate::icons::Icon;
use crate::reader::passage;
use crate::refusals::told;
use crate::shell::{Edges, page_bar, page_bar_back, scroll_page};
use egui::Ui;
use library::Origin;
use modelshot_core::listing::{
    Community, ENOUGH, Entry as Item, LICENSES, Listing, Order, language_name,
};
use modelshot_engine::{
    catalog::{self, Catalog, Recent, Source},
    display::typed_path,
    load_pack, names,
};
use modelshot_lang::folded;
use std::collections::BTreeMap;

/// Of the forms. The list and the page of a benchmark take more.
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

const ORDERS: [(Order, &str); 4] = [
    (Order::Newest, mark!("Newest first")),
    (Order::Lately, mark!("Most downloaded, 30 days")),
    (Order::Downloads, mark!("Most downloaded, all time")),
    (Order::Rating, mark!("Highest rated")),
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
        let topics = entry.tags.iter().map(|tag| topic_name(tag));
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
    /// The day of the first version of each of them.
    since: Vec<String>,
    languages: Vec<(String, usize)>,
    topics: Vec<(String, usize)>,
    /// What a bar of full height stands for in every row, if days are known.
    scale: Option<u64>,
    /// The filter that `found` answers to, and how many rows are open.
    filter: Filter,
    found: Vec<usize>,
    rows: usize,
}

impl Offer {
    fn new(catalog: &Catalog) -> Self {
        let latest: Vec<Item> = catalog.latest().into_iter().cloned().collect();
        let since = latest.iter().map(|e| catalog.since(e).to_owned()).collect();
        let mut topics = tally(latest.iter().flat_map(|e| &e.tags));
        topics.truncate(TOPICS);
        let counted = latest.iter().filter_map(|e| e.community.as_ref());
        let counted: Vec<_> = counted.filter_map(Recent::of).collect();
        let scale = (!counted.is_empty()).then(|| Recent::common(&counted));
        Self {
            fetched_ms: catalog.fetched_ms,
            skipped: catalog.skipped,
            languages: tally(latest.iter().map(|e| &e.language)),
            topics,
            scale,
            filter: Filter::default(),
            found: (0..latest.len()).collect(),
            rows: ROWS,
            latest,
            since,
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

    /// Whether the list has what an order goes by.
    fn knows(&self, order: Order) -> bool {
        match order {
            Order::Lately => self.scale.is_some(),
            Order::Rating => {
                let mut told = self.latest.iter().filter_map(|e| e.community.as_ref());
                told.any(|c| c.ratings > 0)
            }
            _ => true,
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

    #[cfg(test)]
    pub fn offered(&self) -> Vec<Item> {
        self.offer.as_ref().unwrap().latest.clone()
    }

    #[cfg(test)]
    pub fn titles(&self) -> Vec<String> {
        let listed = self.offer.iter().flat_map(|o| &o.latest);
        listed.map(|e| e.title.clone()).collect()
    }

    #[cfg(test)]
    pub fn order(&mut self, order: Order) {
        self.filter.order = order;
    }

    #[cfg(test)]
    pub fn named(&self, name: &str) -> Item {
        let mut listed = self.offer.iter().flat_map(|o| &o.latest);
        listed.find(|e| e.name == name).unwrap().clone()
    }

    /// The day of the first version, as far as the list says it.
    fn since(&self, entry: &Item) -> String {
        let listed = self
            .offer
            .iter()
            .flat_map(|o| o.latest.iter().zip(&o.since));
        let mut same = listed.filter(|(e, _)| e.sha256 == entry.sha256);
        same.next().map_or(&entry.added, |(_, day)| day).clone()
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

    /// Whether the list has a benchmark, in this version or another.
    pub fn lists(&self, entry: &Item) -> bool {
        let same = |e: &Item| e.name == entry.name;
        (self.offer.as_ref()).is_none_or(|offer| offer.latest.iter().any(same))
    }

    /// Open the page of a benchmark again, or the list. The list may have been
    /// read since then.
    pub fn return_to(&mut self, entry: Option<Item>) {
        let listed = self.offer.iter().flat_map(|o| &o.latest);
        self.open = entry.map(|entry| {
            let mut listed = listed.filter(|e| e.sha256 == entry.sha256);
            listed.next().cloned().unwrap_or(entry)
        });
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
        "written" => t!("Written answer"),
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
        "final-answer" => t!("Only the final answer counts, so a model can reason first."),
        "written" => t!("You or a judge model grade each answer by its criteria."),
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

/// The name of a topic. Topics are written without accents and mostly in
/// English, so the common ones have a name in each language, the same as on the
/// website.
pub(super) fn topic_name(tag: &str) -> String {
    let name = match tag {
        "calendar" => t!("Calendar" as topic),
        "code" => t!("Code" as topic),
        "comprension" => t!("Comprehension" as topic),
        "databases" => t!("Databases" as topic),
        "dates" => t!("Dates" as topic),
        "espanol" => t!("Spanish" as topic),
        "extraction" => t!("Extraction" as topic),
        "formatting" => t!("Formatting" as topic),
        "hard" => t!("Hard" as topic),
        "instructions" => t!("Instructions" as topic),
        "lectura" => t!("Reading" as topic),
        "logic" => t!("Logic" as topic),
        "matematicas" => t!("Mathematics" as topic),
        "math" => t!("Math" as topic),
        "office" => t!("Office" as topic),
        "planning" => t!("Planning" as topic),
        "precision" => t!("Precision" as topic),
        "puzzles" => t!("Puzzles" as topic),
        "reasoning" => t!("Reasoning" as topic),
        "time-zones" => t!("Time zones" as topic),
        "tracing" => t!("Code tracing" as topic),
        "vida-diaria" => t!("Everyday life" as topic),
        "json" => same!("JSON"),
        "python" => same!("Python"),
        "sql" => same!("SQL"),
        other => return readable(other),
    };
    name.into()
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

/// How wide a list beside the search is, so that none of these texts is cut.
fn list_width<T: AsRef<str>>(ui: &Ui, texts: &[T], least: f32) -> f32 {
    let spacing = ui.spacing();
    let around = 2. * spacing.button_padding.x + spacing.icon_spacing + spacing.icon_width;
    let wide = texts
        .iter()
        .map(|text| text_width(ui, text.as_ref(), regular(size::BODY)));
    (wide.fold(0., f32::max) + around).ceil().max(least)
}

fn choose(
    ui: &mut Ui,
    salt: &str,
    wide: f32,
    any: &str,
    chosen: &mut Option<String>,
    options: &[(String, usize)],
    name: impl Fn(&str) -> String,
) {
    // It shortens a long topic to the room around it, whatever its own width.
    ui.allocate_ui(egui::vec2(wide, CONTROL), |ui| {
        combo(salt)
            .width(wide)
            .truncate()
            .selected_text(chosen.as_deref().map_or_else(|| any.to_owned(), &name))
            .show_list(ui, |ui| {
                option(ui, chosen, None, any);
                for (value, count) in options {
                    let label = format!("{} ({count})", name(value));
                    option(ui, chosen, Some(value.clone()), label);
                }
                help::explains(ui, ui.min_rect(), Topic::MarketFilters);
            });
    });
}

/// When a list was read that is shown because a newer one did not arrive, or
/// from the future of a clock that has been put right since. Whole sentences, because `ago` gives a
/// text that stands alone.
fn read_on(ms: u64, now: u64) -> String {
    match now.checked_sub(ms).map(|age| age / 60_000) {
        Some(0) => t!("Updated just now.").into(),
        Some(minutes @ 1..=59) => t!("Updated {minutes} min ago.", minutes),
        Some(minutes @ 60..=1439) => {
            t!("Updated {hours} h ago.", hours = minutes / 60)
        }
        Some(minutes @ 1440..=43_199) => plural!(
            minutes / 1440,
            "Updated 1 day ago.",
            "Updated {n} days ago."
        ),
        _ => t!("Updated on {date}.", date = ago(ms, now)),
    }
}

/// What the columns of the list are about.
#[derive(Clone, Copy, PartialEq)]
enum Column {
    About,
    Questions,
    Downloads,
    Rating,
}

/// The columns, which have their names once above the first row.
struct Grid {
    columns: Vec<Column>,
    widths: Vec<f32>,
    gap: f32,
    /// How the downloads of a day are drawn, where they are known.
    daily: Option<Daily>,
    /// The numbers count all downloads, because the rows stand in that order.
    all: bool,
}

impl Grid {
    /// From the edge of the list to the words in a row.
    const INSET: f32 = 16.;
    /// What a title and a summary need at least.
    const ABOUT: f32 = 280.;
    /// The three tiles that explain the levels.
    const LEVELS: f32 = 34.;

    fn new(ui: &Ui, offer: &Offer) -> Self {
        let room = ui.available_width() - 2. * Self::INSET;
        let daily = offer.scale.map(|scale| Daily {
            bar: 3.,
            gap: 2.,
            // As high as the tiles beside it.
            height: 43.,
            scale,
        });
        // The words of the head and of the rows stay on one line.
        let tiny = |text: &str| text_width(ui, text, regular(size::TINY)).ceil();
        let small = |text: &str| text_width(ui, text, regular(size::SMALL)).ceil();
        let questions = tiny(t!("easy to hard")) + Self::LEVELS;
        let mut columns = vec![(Column::Questions, questions.max(90.))];
        let told = || offer.latest.iter().filter_map(|e| e.community.as_ref());
        if told().next().is_some() {
            let legend = legend(daily.map(|d| d.scale));
            let wide = daily.map_or(100., Daily::width).max(tiny(&legend));
            columns.push((Column::Downloads, wide));
        }
        if let Some(most) = told().map(|c| c.ratings).max().filter(|n| *n > 0) {
            let least = tiny(&t!("min. {least} ratings", least = ENOUGH));
            columns.push((Column::Rating, least.max(small(&ratings(most))).max(72.)));
        }
        let gap = if room > 800. { 36. } else { 20. };
        let rest = |columns: &[(Column, f32)]| {
            room - columns.iter().map(|(_, wide)| wide + gap).sum::<f32>()
        };
        if rest(&columns) < Self::ABOUT {
            // The line about the author has the number then.
            columns.retain(|(column, _)| *column != Column::Questions);
        }
        columns.insert(0, (Column::About, 0.));
        columns[0].1 = rest(&columns[1..]);
        let (columns, widths) = columns.into_iter().unzip();
        Self {
            columns,
            widths,
            gap,
            daily,
            all: offer.filter.order == Order::Downloads,
        }
    }

    fn show(&self, ui: &mut Ui, mut cell: impl FnMut(&mut Ui, Column)) {
        arranged(ui, &self.widths, self.gap, |ui, i| {
            let column = self.columns[i];
            let align = match column {
                Column::About | Column::Questions => egui::Align::Min,
                Column::Downloads | Column::Rating => egui::Align::Max,
            };
            ui.with_layout(egui::Layout::top_down(align), |ui| cell(ui, column));
        });
    }

    /// The names of the columns, and how to read the drawings below them.
    fn head(&self, ui: &mut Ui, count: usize) {
        let c = colors(ui);
        let margin = egui::Margin::symmetric(Self::INSET as i8, 0);
        let name = |ui: &mut Ui, text: &str| {
            ui.label(words(text, Weight::Medium, size::SMALL, c.secondary));
        };
        let note = |ui: &mut Ui, text: &str| {
            ui.label(words(text, Weight::Regular, size::TINY, c.muted));
        };
        egui::Frame::new().inner_margin(margin).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 1.;
            ui.spacing_mut().interact_size.y = 0.;
            self.show(ui, |ui, column| match column {
                Column::About => {
                    name(ui, &plural!(count, "1 question set", "{n} question sets"));
                }
                Column::Questions => {
                    name(ui, t!("Questions"));
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.;
                        for level in 0..3 {
                            let (tile, _) =
                                ui.allocate_exact_size(egui::vec2(7., 14.), egui::Sense::hover());
                            let at = tile.left_center() - egui::vec2(0., 3.5);
                            level_tile(ui.painter(), at, 7., level, c);
                        }
                        note(ui, t!("easy to hard"));
                    });
                }
                Column::Downloads => {
                    name(ui, t!("Downloads" as count));
                    note(ui, &legend(self.daily.map(|d| d.scale)));
                }
                Column::Rating => {
                    name(ui, t!("Rating"));
                    note(ui, &t!("min. {least} ratings", least = ENOUGH));
                }
            });
        });
    }
}

/// The days that the bars show, and how high they are.
fn legend(scale: Option<u64>) -> String {
    match scale.map(whole) {
        Some(top) => t!("30 days, scale 0–{top} a day", top),
        None => t!("in total").into(),
    }
}

/// One benchmark of the list. True when it was chosen.
fn entry_row(ui: &mut Ui, entry: &Item, since: &str, grid: &Grid, owned: bool) -> bool {
    let c = colors(ui);
    let id = egui::Id::unique(("market-entry", &entry.name));
    let community = entry.community.as_ref();
    let number = |ui: &mut Ui, n: u64| {
        let galley = figures(ui, &whole(n), &medium(size::TITLE), c.ink);
        ui.label(galley);
    };
    row(ui, id, &entry.title, |ui| {
        ui.vertical(|ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().interact_size.y = 0.;
            ui.add_space(10.);
            grid.show(ui, |ui, column| match column {
                Column::About => {
                    ui.spacing_mut().item_spacing.y = 2.;
                    let mark = t!("In your library");
                    ui.horizontal_top(|ui| {
                        let room = ui.available_width();
                        let mark_width = if owned { tag_width(ui, mark) + 8. } else { 0. };
                        let title = Lines {
                            text: &entry.title,
                            font: semibold(size::HEADING),
                            ink: c.ink,
                            most: 2,
                        };
                        title.show(ui, room - mark_width);
                        if owned {
                            tag(ui, mark, Tone::Good);
                        }
                    });
                    ui.add_space(2.);
                    byline(ui, entry, since, !grid.columns.contains(&Column::Questions));
                    ui.add_space(8.);
                    let summary = Lines {
                        text: &entry.summary,
                        font: regular(size::BODY),
                        ink: c.secondary,
                        most: 2,
                    };
                    summary.show(ui, ui.available_width().min(620.));
                }
                Column::Questions => {
                    ui.spacing_mut().item_spacing.y = 12.;
                    let count = whole(entry.questions);
                    ui.label(words(count, Weight::Medium, size::TITLE, c.ink));
                    charts::questions(ui, entry.levels, 7., 60);
                }
                Column::Downloads => {
                    let Some(community) = community else {
                        return;
                    };
                    ui.spacing_mut().item_spacing.y = 12.;
                    if grid.daily.is_some() && !grid.all {
                        match community.lately() {
                            Some(lately) => number(ui, lately),
                            // The total is not what this column is about.
                            None => {
                                ui.label(words("–", Weight::Regular, size::TITLE, c.muted));
                            }
                        }
                    } else if grid.daily.is_some() {
                        // The bars are about 30 days, so the number says that
                        // it is not.
                        let high = ui.fonts_mut(|f| f.row_height(&medium(size::TITLE)));
                        let row = egui::vec2(ui.available_width(), high);
                        let layout = egui::Layout::right_to_left(egui::Align::Max);
                        ui.allocate_ui_with_layout(row, layout, |ui| {
                            ui.spacing_mut().item_spacing.x = 5.;
                            small(ui, t!("in total"));
                            number(ui, community.downloads);
                        });
                    } else {
                        number(ui, community.downloads);
                    }
                    if let (Some(daily), Some(recent)) = (grid.daily, Recent::of(community)) {
                        daily.show(ui, &recent);
                    }
                }
                Column::Rating => {
                    ui.spacing_mut().item_spacing.y = 2.;
                    if let Some(community) = community {
                        rated_so_far(ui, community, size::TITLE);
                    }
                }
            });
            ui.add_space(10.);
        });
    })
    .about(ui, Topic::MarketEntry)
    .on_hover_cursor(egui::CursorIcon::PointingHand)
    .clicked()
}

/// Text that ends after a number of lines. All of it is on the next page.
struct Lines<'a> {
    text: &'a str,
    font: egui::FontId,
    ink: egui::Color32,
    most: usize,
}

impl Lines<'_> {
    fn show(self, ui: &mut Ui, width: f32) {
        let mut job =
            egui::text::LayoutJob::simple(self.text.to_owned(), self.font, self.ink, width);
        job.wrap.max_rows = self.most;
        let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
        ui.label(galley);
    }
}

/// Who made it, who published it and when. The names give way when there is
/// no room for all of it.
fn byline(ui: &mut Ui, entry: &Item, since: &str, questions: bool) {
    let c = colors(ui);
    let mut facts = vec![day(&entry.added)];
    if questions {
        facts.push(plural!(entry.questions, "1 question", "{n} questions"));
    }
    facts.push(language(&entry.language));
    let login = entry.community.as_ref().map(|c| c.publisher.as_str());
    let same = login.is_some_and(|login| entry.author.eq_ignore_ascii_case(login));
    let mark = "  ·  ";
    let small = regular(size::SMALL);
    let wide = |text: &str| text_width(ui, text, small.clone()).ceil();
    let room = ui.available_width();
    let account = login.map(|login| format!("@{login}")).unwrap_or_default();
    let author = if same { "" } else { &entry.author };
    // The author is any text and can be cut. The account has been verified and
    // stays, whatever stands before it.
    let kept = if account.is_empty() {
        0.
    } else {
        wide(&account) + 6.
    };
    // Both dates of an updated one, as long as nothing is cut for them.
    if since != entry.added {
        let (since, date) = (day(since), day(&entry.added));
        facts[0] = t!("{since}, updated {date}", since, date);
        let all = format!("{mark}{}", facts.join(mark));
        if kept + wide(author) + wide(&all) > room {
            facts[0] = t!("Updated {date}", date);
        }
    }
    let facts = facts.join(mark);
    let public = t!("Published {date}", date = day(since));
    let beside = room - wide(&format!("{mark}{facts}"));
    let one = beside >= kept + wide(author).min(110.);
    let names = |ui: &mut Ui, room: f32| {
        if !author.is_empty() && room - kept > 40. {
            let author = truncated(ui, author, small.clone(), c.secondary, room - kept);
            ui.label(author);
            if !account.is_empty() {
                ui.add_space(6.);
            }
        }
        if !account.is_empty() {
            ui.label(truncated(ui, &account, small.clone(), c.muted, room));
        }
    };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.;
        names(ui, if one { beside } else { room });
        if one {
            let facts = format!("{mark}{facts}");
            ui.label(words(facts, Weight::Regular, size::SMALL, c.muted))
                .on_hover_text(&public);
        }
    });
    // Where little of a name would be left, it has a line of its own.
    if !one {
        let facts = words(facts, Weight::Regular, size::SMALL, c.muted);
        ui.add(egui::Label::new(facts).truncate())
            .on_hover_text(public);
    }
}

fn ratings(count: u32) -> String {
    plural!(count, "1 rating", "{n} ratings")
}

/// The average with a star, and below it how many ratings there are. A few of
/// them have no average.
fn rated_so_far(ui: &mut Ui, community: &Community, height: f32) {
    let c = colors(ui);
    // The star stands at the middle of the number.
    let digits = ui.fonts_mut(|fonts| fonts.row_height(&semibold(height)));
    ui.spacing_mut().interact_size.y = digits;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 5.;
        let Some(average) = community.average() else {
            ui.label(words("–", Weight::Regular, height, c.muted));
            return;
        };
        let weight = if height > size::TITLE {
            Weight::Semibold
        } else {
            Weight::Medium
        };
        let number = words(decimal(average.into(), 1), weight, height, c.ink);
        let star = |ui: &mut Ui| {
            crate::icons::icon(ui, Icon::StarSet, height * 0.75, c.muted);
        };
        // At the right edge the numbers stand one above the other.
        if ui.layout().prefer_right_to_left() {
            ui.label(number);
            star(ui);
        } else {
            star(ui);
            ui.label(number);
        }
    });
    if community.ratings > 0 {
        small(ui, ratings(community.ratings));
    }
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
            Edges::column(ui, PAGE_WIDTH),
            |ui| titled(ui, t!("Marketplace"), Topic::Marketplace),
            |ui| {
                ui.spacing_mut().item_spacing.x = 7.;
                if desk.service.is_some() {
                    let publish = primary(ui, t!("Publish a question set"));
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
            self.market.desk.open(view, &self.home);
            return;
        }
        let Some(mut offer) = self.market.offer.take() else {
            if self.market_missing(ui, busy) || refresh {
                self.market.read(&self.home);
            }
            return;
        };
        let mut chosen = None;
        scroll_page(ui, "marketplace", PAGE_WIDTH, |ui| {
            ui.spacing_mut().item_spacing.y = space::S;
            let filter = &mut self.market.filter;
            ui.horizontal_wrapped(|ui| {
                let ordered = offer.latest.iter().any(|e| e.community.is_some());
                let lists = [offer.languages.len(), offer.topics.len()];
                let lists = lists.iter().filter(|n| **n > 1).count() as f32;
                let gap = ui.spacing().item_spacing.x;
                let any = [t!("Any language"), t!("Any topic")];
                let choice_wide = list_width(ui, &any, 170.);
                let order_wide = list_width(ui, &ORDERS.map(|(_, name)| say(name)), 200.);
                let order = if ordered { order_wide + gap } else { 0. };
                let all = ui.available_width() - gap - help::SIDE;
                let room = all - lists * (choice_wide + gap) - order;
                // The sign ends the first line, whatever else stands on it.
                let prompt = t!("Search question sets");
                let alone = room < text_width(ui, prompt, regular(size::BODY)) + 44.;
                let room = if alone { all } else { room };
                search(ui, &mut filter.query, prompt, room);
                if alone {
                    help::sign(ui, Topic::MarketFilters);
                }
                if offer.languages.len() > 1 {
                    let (chosen, options) = (&mut filter.language, &offer.languages);
                    let salt = "market-language";
                    choose(ui, salt, choice_wide, any[0], chosen, options, language);
                }
                if offer.topics.len() > 1 {
                    let (chosen, options) = (&mut filter.topic, &offer.topics);
                    choose(
                        ui,
                        "market-topic",
                        choice_wide,
                        any[1],
                        chosen,
                        options,
                        topic_name,
                    );
                }
                if ordered {
                    let name = ORDERS.iter().find(|(o, _)| *o == filter.order);
                    combo("market-order")
                        .width(order_wide)
                        .selected_text(name.map_or("".into(), |(_, name)| say(name)))
                        .show_list(ui, |ui| {
                            for (order, name) in ORDERS {
                                if offer.knows(order) {
                                    option(ui, &mut filter.order, order, say(name));
                                }
                            }
                            help::explains(ui, ui.min_rect(), Topic::MarketFilters);
                        });
                }
                if !alone {
                    help::sign(ui, Topic::MarketFilters);
                }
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
                    "1 question set needs a newer version of Modelshot.",
                    "{n} question sets need a newer version of Modelshot."
                )
            });
            if offer.latest.is_empty() {
                let detail = newer.as_deref();
                let detail = detail.unwrap_or(t!("No question set is published at this address."));
                empty(ui, Icon::Market, t!("Nothing here yet"), detail);
                return;
            }
            if offer.found.is_empty() {
                let detail = t!("Try other words, or show every question set.");
                empty(ui, Icon::Search, t!("Nothing matches"), detail);
                let clear = |ui: &mut Ui| way_out(ui, t!("Clear the filters"));
                if help::about(ui, Topic::MarketFilters, clear) {
                    self.market.filter = Filter::default();
                }
                return;
            }
            ui.add_space(space::S);
            let grid = Grid::new(ui, &offer);
            help::about(ui, Topic::Marketplace, |ui| {
                grid.head(ui, offer.found.len())
            });
            ui.add_space(2.);
            list(ui, |ui| {
                for (i, at) in offer.found.iter().take(offer.rows).enumerate() {
                    let entry = &offer.latest[*at];
                    if i > 0 {
                        list_divider(ui);
                    }
                    if entry_row(ui, entry, &offer.since[*at], &grid, self.owned(entry)) {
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
                    "The list comes from a folder on this computer and is read again when it is a day old. Your checks, question sets and keys are never sent."
                )
                .into(),
                _ if self.market.desk.service.is_some() => t!(
                    "The list comes from {site} and is read again when it is a day old. Your checks and keys are never sent, and a question set only when you publish it.",
                    site
                ),
                _ => t!(
                    "The list comes from {site} and is read again when it is a day old. Your checks, question sets and keys are never sent.",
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
            Edges::column(ui, PAGE_WIDTH),
            (t!("Marketplace"), Topic::MarketEntry),
            |ui| {
                ui.spacing_mut().item_spacing.x = 7.;
                ui.add_enabled_ui(busy.is_none(), |ui| {
                    if owned {
                        // It takes the place of Download, so a second click
                        // there must not press it.
                        let button = primary(ui, t!("Use in a new check"));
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
                        _ => t!("View all questions"),
                    };
                    read_it = companion(ui, text)
                        .about(ui, Topic::MarketEntry)
                        .on_hover_text(t!(
                            "Review every question and expected answer before adding it."
                        ))
                        .clicked();
                });
            },
        );
        self.hear(&entry.name);
        scroll_page(ui, ("market-entry", &entry.sha256), PAGE_WIDTH, |ui| {
            const SIDE: f32 = 288.;
            const GAP: f32 = 44.;
            ui.spacing_mut().item_spacing.y = space::S;
            let room = ui.available_width();
            // They stay themselves when a wider window puts them elsewhere.
            let part = |name: &str| egui::Id::unique((name, &entry.name));
            let (file, opinions) = (part("market-file"), part("market-opinions"));
            if room < 880. {
                self.market_story(ui, entry, owned);
                ui.add_space(space::L);
                details(ui, entry, 2);
                sample(ui, entry);
                ui.add_space(space::L);
                fixed(ui, file, |ui| self.market_file(ui, entry));
                fixed(ui, opinions, |ui| self.opinions(ui, entry));
                return;
            }
            arranged(ui, &[room - SIDE - GAP, SIDE], GAP, |ui, i| {
                if i == 0 {
                    self.market_story(ui, entry, owned);
                    sample(ui, entry);
                    fixed(ui, opinions, |ui| self.opinions(ui, entry));
                } else {
                    // On the line of the title.
                    ui.add_space(6.);
                    details(ui, entry, 1);
                    ui.add_space(space::S);
                    fixed(ui, file, |ui| self.market_file(ui, entry));
                }
            });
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

    /// What decides whether a benchmark is worth a download, the most telling
    /// parts first.
    fn market_story(&mut self, ui: &mut Ui, entry: &Item, owned: bool) {
        let c = colors(ui);
        selectable(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                headline(ui, &entry.title);
                if owned {
                    tag(ui, t!("In your library"), Tone::Good);
                }
            });
            ui.label(words(
                &entry.summary,
                Weight::Regular,
                size::HEADING,
                c.secondary,
            ));
        });
        ui.add_space(space::S);
        let since = self.market.since(entry);
        help::about(ui, Topic::MarketEntry, |ui| {
            selectable(ui, |ui| origin(ui, entry, &since));
        });
        ui.add_space(space::M);
        let heard = self.market.desk.heard(entry);
        help::about(ui, Topic::MarketEntry, |ui| {
            card(ui, |ui| figures_of(ui, entry, &since, heard));
        });
        let skills = names::apart(&entry.skills);
        if !skills.is_empty() {
            section(ui, t!("Skills tested"));
            let count = if ui.available_width() < 560. { 2 } else { 3 };
            let high = skills.len().div_ceil(count);
            help::about(ui, Topic::MarketEntry, |ui| {
                selectable(ui, |ui| {
                    beside(ui, count, 20., |ui, i| {
                        ui.spacing_mut().item_spacing.y = 5.;
                        for skill in skills.iter().skip(i * high).take(high) {
                            let text =
                                words(readable(skill), Weight::Regular, size::BODY, c.secondary);
                            ui.add(egui::Label::new(text).wrap());
                        }
                    });
                });
            });
        }
    }

    /// The command for the same file, and what it is checked against.
    fn market_file(&self, ui: &mut Ui, entry: &Item) {
        let c = colors(ui);
        let place = self.market.source.as_ref();
        let place = place.filter(|s| s.name() != catalog::OFFICIAL);
        let place = place.map_or_else(String::new, |s| {
            format!("{}{}", same!(" --from "), typed_path(s.name()))
        });
        let command = format!(
            "{}{}{place}",
            same!("modelshot marketplace get "),
            entry.name
        );
        let id = egui::Id::unique(("market-command", &entry.name));
        help::about(ui, Topic::MarketDownload, |ui| {
            passage(ui, id, t!("Terminal command"), &command, None);
        });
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
    }
}

/// A question as the model gets it, and how its answer is graded.
fn sample(ui: &mut Ui, entry: &Item) {
    let c = colors(ui);
    ui.add_space(space::L);
    let id = egui::Id::unique(("market-sample", &entry.sha256));
    help::about(ui, Topic::MarketEntry, |ui| {
        passage(ui, id, t!("Sample question"), &entry.sample, None);
    });
    hint(
        ui,
        t!(
            "A question set holds questions and answers, never programs. Modelshot verifies the file, not whether every answer is right, so read the questions before you rely on a score."
        ),
    );
    section(ui, t!("Grading"));
    help::about(ui, Topic::MarketEntry, |ui| {
        for key in &entry.grading {
            selectable(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.;
                    let name = format!("{}.", grading_name(key));
                    ui.label(words(name, Weight::Medium, size::BODY, c.ink));
                    let detail = grading_detail(key);
                    ui.label(words(detail, Weight::Regular, size::BODY, c.secondary));
                });
            });
        }
    });
}

/// What somebody looks up, beside the page or, in a narrow one, in it.
fn details(ui: &mut Ui, entry: &Item, columns: usize) {
    let c = colors(ui);
    headed(ui, t!("Details"), Topic::MarketEntry);
    ui.add_space(2.);
    let mut facts: Vec<(&str, String)> = Vec::new();
    let mut line = |key, value| facts.push((key, value));
    if long(&entry.author) {
        line(t!("Author"), entry.author.clone());
    }
    line(t!("Language"), language(&entry.language));
    if !entry.tags.is_empty() {
        let topics: Vec<_> = entry.tags.iter().map(|tag| topic_name(tag)).collect();
        line(t!("Topics"), topics.join(", "));
    }
    let set = if entry.fixed {
        t!("The same ones in every check.")
    } else {
        t!("Each has variants, so a later check can ask new ones.")
    };
    line(t!("Questions"), set.into());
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
    line(t!("License"), terms);
    if let Some(before) = &entry.earlier_author {
        line(t!("Earlier author"), before.clone());
    }
    line(t!("Size"), kilobytes(entry.bytes));
    let high = facts.len().div_ceil(columns);
    help::about(ui, Topic::MarketEntry, |ui| {
        selectable(ui, |ui| {
            beside(ui, columns, 36., |ui, i| {
                ui.spacing_mut().item_spacing.y = space::S;
                for (key, value) in facts.iter().skip(i * high).take(high) {
                    fact(ui, key, words(value, Weight::Regular, size::BODY, c.ink));
                }
            });
        });
    });
}

/// Whether credits need more room than there is under the title of a page.
fn long(author: &str) -> bool {
    author.chars().count() > 40
}

/// Who made the benchmark and when. Long credits are complete in the details.
fn origin(ui: &mut Ui, entry: &Item, since: &str) {
    let c = colors(ui);
    let community = entry.community.as_ref();
    let mut facts = vec![(t!("Author"), entry.author.clone())];
    if let Some(community) = community {
        // The author is any text. Only this name has been verified.
        let publisher = t!("{account} on GitHub", account = community.publisher);
        facts.push((t!("Published by" as benchmark), publisher));
    }
    facts.push((t!("Published" as date), day(since)));
    let version = if since == entry.added {
        entry.version.clone()
    } else {
        t!(
            "{version}, updated {date}",
            version = entry.version,
            // The column is narrow, and a date stays on one line.
            date = day(&entry.added).replace(' ', "\u{a0}")
        )
    };
    facts.push((t!("Version"), version));
    beside(ui, facts.len(), 20., |ui, i| {
        let (name, value) = &facts[i];
        ui.spacing_mut().item_spacing.y = 2.;
        small(ui, *name);
        let value = Lines {
            text: value,
            font: medium(size::BODY),
            ink: c.ink,
            most: if i == 0 && long(value) { 2 } else { 4 },
        };
        value.show(ui, ui.available_width());
    });
}

/// The numbers of a benchmark: its questions and, in a marketplace with
/// accounts, its downloads and its ratings.
fn figures_of(
    ui: &mut Ui,
    entry: &Item,
    since: &str,
    heard: (Option<Community>, Option<[u32; 5]>),
) {
    const GAP: f32 = 36.;
    const EACH: f32 = 168.;
    let c = colors(ui);
    let (community, counts) = heard;
    let name = |ui: &mut Ui, text: &str| {
        ui.label(words(text, Weight::Semibold, size::BODY, c.ink));
    };
    let number = |ui: &mut Ui, n: u64| {
        ui.label(words(whole(n), Weight::Semibold, size::HEADLINE, c.ink));
    };
    let room = ui.available_width();
    let widths = match &community {
        Some(_) => vec![EACH, room - 2. * (EACH + GAP), EACH],
        None => vec![room],
    };
    let (area, gaps) = arranged(ui, &widths, GAP, |ui, i| {
        ui.spacing_mut().item_spacing.y = 3.;
        ui.spacing_mut().interact_size.y = 0.;
        if i == 0 {
            name(ui, t!("Questions"));
            number(ui, entry.questions.into());
            ui.add_space(space::M);
            charts::questions(ui, entry.levels, 10., 60);
            ui.add_space(space::S);
            let names = [t!("Easy"), t!("Medium"), t!("Hard")];
            for (level, name) in names.into_iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = space::S;
                    let (tile, _) =
                        ui.allocate_exact_size(egui::vec2(10., 16.), egui::Sense::hover());
                    let at = tile.left_center() - egui::vec2(0., 5.);
                    level_tile(ui.painter(), at, 10., level, c);
                    small(ui, name);
                    let count = whole(entry.levels[level]);
                    ui.label(words(count, Weight::Medium, size::SMALL, c.ink));
                });
            }
            return;
        }
        let Some(community) = &community else {
            return;
        };
        if i == 1 {
            let title = t!("Downloads" as count);
            let recent = Recent::of(community);
            let lately = community.lately();
            // A young one has no more than those of the last 30 days.
            let more = lately.is_some_and(|n| n != community.downloads);
            let total = t!("{all} in total", all = whole(community.downloads));
            let beside = more && {
                let wide = |text: &str, font| text_width(ui, text, font);
                wide(title, semibold(size::BODY)) + wide(&total, regular(size::SMALL)) + 16.
                    < ui.available_width()
            };
            ui.horizontal(|ui| {
                name(ui, title);
                if beside {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        small(ui, &total);
                    });
                }
            });
            number(ui, lately.unwrap_or(community.downloads));
            if more {
                small(ui, t!("in the last 30 days"));
                if !beside {
                    small(ui, &total);
                }
            } else {
                small(ui, t!("in total"));
            }
            if let Some(recent) = recent {
                ui.add_space(space::M);
                charts::downloads(ui, &recent, since, 96.);
            }
        } else {
            name(ui, t!("Rating"));
            rated_so_far(ui, community, size::HEADLINE);
            if community.ratings == 0 {
                small(ui, t!("Not rated yet"));
            } else if community.average().is_none() {
                small(ui, t!("An average needs {least} ratings.", least = ENOUGH));
            }
            if let Some(counts) = counts.filter(|c| c.iter().any(|n| *n > 0)) {
                ui.add_space(space::S);
                charts::ratings(ui, counts);
            }
        }
    });
    for x in gaps {
        let stroke = egui::Stroke::new(1.0_f32, c.line);
        ui.painter().vline(x, area.y_range(), stroke);
    }
}
