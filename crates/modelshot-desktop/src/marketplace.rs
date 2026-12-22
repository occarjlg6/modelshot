//! Benchmarks that other people share. The list and every file come from one
//! public address and are read only from this page. Nothing is published,
//! captured or paid for here.
use super::*;
use crate::icons::Icon;
use crate::reader::passage;
use crate::shell::{Edges, page_bar, page_bar_back, scroll_page};
use egui::Ui;
use modelshot_core::listing::{Entry as Item, LICENSES, Listing};
use modelshot_engine::{
    catalog::{self, Catalog, Source},
    load_pack,
};

const WIDTH: f32 = 920.;
/// An open window reads the list again on its own after this time.
const AGAIN: Duration = Duration::from_secs(24 * 60 * 60);

type Answer<T> = mpsc::Receiver<std::result::Result<T, String>>;

#[derive(Default)]
pub(super) struct Market {
    /// Missing in tests, which therefore never reach the network.
    pub source: Option<Source>,
    pub catalog: Option<Catalog>,
    pub problem: Option<String>,
    reading: Option<Answer<Catalog>>,
    /// When this window last asked for the list.
    asked: Option<Instant>,
    restored: bool,
    query: String,
    language: Option<String>,
    topic: Option<String>,
    pub open: Option<Item>,
    fetch: Option<Fetch>,
}

struct Fetch {
    sha256: String,
    /// Keep it in the library, or only read its questions.
    keep: bool,
    answer: Answer<Listing>,
}

impl Market {
    #[cfg(test)]
    pub fn busy(&self) -> bool {
        self.reading.is_some() || self.fetch.is_some()
    }

    #[cfg(test)]
    pub fn search(&mut self, query: &str) {
        self.query = query.into();
    }

    /// Use the public marketplace, or the one that the environment names.
    pub fn connect(&mut self) {
        match Source::discover() {
            Ok(source) => self.source = Some(source),
            Err(e) => self.problem = Some(sentence(&e.to_string())),
        }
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

    /// Show the saved copy at once and ask for the list when it is old.
    fn arrive(&mut self, home: &Home) {
        if !self.restored {
            self.restored = true;
            self.catalog = self.source.as_ref().and_then(|s| s.cached(home));
        }
        let due = self.asked.is_none_or(|at| at.elapsed() > AGAIN);
        if due && self.catalog.as_ref().is_none_or(Catalog::stale) {
            self.read(home);
        }
    }

    fn fetch(&mut self, entry: &Item, keep: bool) {
        if let Some(source) = self.source.clone() {
            let wanted = entry.clone();
            self.fetch = Some(Fetch {
                sha256: entry.sha256.clone(),
                keep,
                answer: work(move || source.download(&wanted)),
            });
        }
    }
}

/// Run a slow read beside the interface and hand over its result.
fn work<T: Send + 'static>(
    read: impl FnOnce() -> std::result::Result<T, modelshot_engine::Error> + Send + 'static,
) -> Answer<T> {
    let (sender, answer) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(read().map_err(|e| sentence(&e.to_string())));
    });
    answer
}

/// The result of a finished worker, or None while it is busy.
fn finished<T>(answer: &Answer<T>) -> Option<std::result::Result<T, String>> {
    match answer.try_recv() {
        Ok(result) => Some(result),
        Err(mpsc::TryRecvError::Empty) => None,
        Err(mpsc::TryRecvError::Disconnected) => Some(Err("The download stopped.".into())),
    }
}

fn language_name(code: &str) -> String {
    let name = match code {
        "ar" => "Arabic",
        "ca" => "Catalan",
        "de" => "German",
        "en" => "English",
        "es" => "Spanish",
        "eu" => "Basque",
        "fr" => "French",
        "gl" => "Galician",
        "hi" => "Hindi",
        "it" => "Italian",
        "ja" => "Japanese",
        "ko" => "Korean",
        "nl" => "Dutch",
        "pl" => "Polish",
        "pt" => "Portuguese",
        "ru" => "Russian",
        "tr" => "Turkish",
        "uk" => "Ukrainian",
        "zh" => "Chinese",
        "mul" => "Several languages",
        other => return other.to_uppercase(),
    };
    name.into()
}

fn grading_name(key: &str) -> String {
    let name = match key {
        "exact" => "Exact match",
        "json-fields" => "JSON fields",
        "final-answer" => "Final answer",
        "written" => "Written review",
        "rust" => "Rust submission",
        other => return readable(other),
    };
    name.into()
}

/// How the answers are graded, for someone who has not used that kind yet.
fn grading_detail(key: &str) -> &'static str {
    match key {
        "exact" => "The whole answer has to match the reference.",
        "json-fields" => "The answer is a JSON object, and every field counts.",
        "final-answer" => "Only the last line counts, so a model can reason first.",
        "written" => "You, or a model you choose, judge each answer by its criteria.",
        _ => "This kind of grading has its own rules.",
    }
}

fn kilobytes(bytes: u64) -> String {
    format!("{} KB", grouped(bytes.div_ceil(1000)))
}

/// Languages or topics with how many benchmarks have each, common ones first.
fn tally<'a>(values: impl Iterator<Item = &'a String>) -> Vec<(String, usize)> {
    let mut found: Vec<(String, usize)> = Vec::new();
    for value in values {
        match found.iter_mut().find(|(known, _)| known == value) {
            Some((_, n)) => *n += 1,
            None => found.push((value.clone(), 1)),
        }
    }
    found.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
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
        });
}

/// The average with its number of ratings, "4.5 of 5, 12 ratings".
fn rating(entry: &Item) -> Option<String> {
    let community = entry.community.as_ref()?;
    let average = community.average()?;
    let count = counted(community.ratings as usize, "rating");
    Some(format!("{average:.1} of 5, {count}"))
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
                            tag(ui, "In your library", Tone::Good);
                        }
                    },
                );
            opening(ui, &entry.summary, 2);
            let mut facts = vec![
                counted(entry.questions as usize, "question"),
                language_name(&entry.language),
            ];
            facts.extend(rating(entry));
            facts.push(entry.author.clone());
            let text = words(facts.join("  ·  "), Weight::Regular, size::SMALL, c.muted);
            ui.add(egui::Label::new(text).truncate());
            ui.add_space(3.);
        });
    })
    .on_hover_cursor(egui::CursorIcon::PointingHand)
    .clicked()
}

impl App {
    /// Take in what the workers have read. It never interrupts a schedule.
    pub(super) fn market_poll(&mut self, ctx: &egui::Context) {
        let market = &mut self.market;
        if market.reading.is_none() && market.fetch.is_none() {
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(100));
        if let Some(result) = market.reading.as_ref().and_then(finished) {
            market.reading = None;
            match result {
                Ok(catalog) => {
                    market.catalog = Some(catalog);
                    market.problem = None;
                }
                Err(e) => market.problem = Some(e),
            }
        }
        let Some(result) = market.fetch.as_ref().and_then(|f| finished(&f.answer)) else {
            return;
        };
        let Some(fetch) = market.fetch.take() else {
            return;
        };
        if let Err(e) = result
            .map_err(Into::into)
            .and_then(|l| self.received(l, &fetch))
        {
            self.status = Some((e.to_string(), true));
        }
    }

    fn received(&mut self, listing: Listing, fetch: &Fetch) -> Result<()> {
        self.guard_pack(&listing.pack)?;
        if fetch.keep {
            self.home.add_pack(&listing.pack)?;
            self.library.files = None;
            let text = format!("{} is in your library.", listing.title);
            self.status = Some((text, false));
        } else if self.page == Page::Marketplace
            && self.market.open.as_ref().map(|e| &e.sha256) == Some(&fetch.sha256)
        {
            self.library.visit(listing.pack);
            self.page = Page::Library;
        }
        Ok(())
    }

    /// Whether this exact benchmark is in the library.
    fn owned(&self, entry: &Item) -> bool {
        let path = catalog::library_path(&self.home, entry);
        let files = self.library.files.as_deref().unwrap_or_default();
        files.contains(&path)
    }

    pub(super) fn market_page(&mut self, ui: &mut Ui) {
        self.market.arrive(&self.home);
        if self.library.files.is_none() {
            // A folder that cannot be read is reported by the library itself.
            self.library.files = Some(self.home.library().unwrap_or_default());
        }
        match self.market.open.clone() {
            Some(entry) => {
                if let Err(e) = self.market_entry(ui, &entry) {
                    self.status = Some((e.to_string(), true));
                }
            }
            None => self.market_list(ui),
        }
    }

    fn market_list(&mut self, ui: &mut Ui) {
        let busy = self.market.reading.is_some();
        let mut refresh = false;
        page_bar(
            ui,
            Edges::column(ui, WIDTH),
            |ui| title(ui, "Marketplace"),
            |ui| {
                if self.market.source.is_some() && self.market.catalog.is_some() {
                    let text = if busy { "Reading…" } else { "Refresh" };
                    refresh = ui
                        .add_enabled_ui(!busy, |ui| companion(ui, text))
                        .inner
                        .on_hover_text("Read the public list again.")
                        .clicked();
                }
            },
        );
        let Some(catalog) = self.market.catalog.clone() else {
            if self.market_missing(ui, busy) || refresh {
                self.market.read(&self.home);
            }
            return;
        };
        let latest = catalog.latest();
        let languages = tally(latest.iter().map(|e| &e.language));
        let topics = tally(latest.iter().flat_map(|e| &e.tags));
        let mut chosen = None;
        scroll_page(ui, "marketplace", WIDTH, |ui| {
            ui.spacing_mut().item_spacing.y = space::S;
            hint(
                ui,
                "Benchmarks that people share. Choose one to see what it tests and its first question before you download it.",
            );
            if let Some(problem) = &self.market.problem {
                let read = ago(catalog.fetched_ms, now_ms().unwrap_or_default());
                let text = format!("{problem} This list was read {}.", read.to_lowercase());
                callout_with(ui, Tone::Warn, &text, |ui| {
                    refresh |= ui
                        .add_enabled_ui(!busy, |ui| secondary(ui, "Try again"))
                        .inner
                        .clicked();
                });
            }
            let market = &mut self.market;
            ui.horizontal_wrapped(|ui| {
                search(ui, &mut market.query, "Search benchmarks", 300.);
                if languages.len() > 1 {
                    let chosen = &mut market.language;
                    let salt = "market-language";
                    choose(ui, salt, "Any language", chosen, &languages, language_name);
                }
                if topics.len() > 1 {
                    let chosen = &mut market.topic;
                    choose(ui, "market-topic", "Any topic", chosen, &topics, readable);
                }
            });
            let shown: Vec<_> = latest
                .iter()
                .filter(|e| e.matches(&self.market.query))
                .filter(|e| {
                    self.market
                        .language
                        .as_ref()
                        .is_none_or(|l| *l == e.language)
                })
                .filter(|e| {
                    self.market
                        .topic
                        .as_ref()
                        .is_none_or(|t| e.tags.contains(t))
                })
                .collect();
            if shown.is_empty() {
                let (name, detail) = if latest.is_empty() {
                    (
                        "Nothing here yet",
                        "No benchmark is published at this address.",
                    )
                } else {
                    (
                        "Nothing matches",
                        "Try other words, or show every benchmark.",
                    )
                };
                empty(ui, Icon::Search, name, detail);
                if !latest.is_empty() && way_out(ui, "Clear the filters") {
                    self.market.query.clear();
                    self.market.language = None;
                    self.market.topic = None;
                }
                return;
            }
            list(ui, |ui| {
                for (i, entry) in shown.iter().enumerate() {
                    if i > 0 {
                        list_divider(ui);
                    }
                    if entry_row(ui, entry, self.owned(entry)) {
                        chosen = Some((**entry).clone());
                    }
                }
            });
            if catalog.skipped > 0 {
                let more = counted(catalog.skipped, "benchmark");
                hint(
                    ui,
                    format!("{more} more need a newer version of Modelshot."),
                );
            }
            ui.add_space(space::XS);
            let place = self.market.source.as_ref().map(Source::place);
            hint(
                ui,
                format!(
                    "The list comes from {} and is read again when it is a day old. Your snapshots, benchmarks and keys are never sent.",
                    place.unwrap_or_default()
                ),
            );
        });
        if refresh {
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
                "Reading the list…",
                "This takes a moment the first time.",
            );
            return false;
        }
        let problem = self.market.problem.as_deref();
        let detail = problem.unwrap_or("There is no address to read it from.");
        empty(ui, Icon::Market, "The marketplace is not available", detail);
        self.market.source.is_some() && way_out(ui, "Try again")
    }

    fn market_entry(&mut self, ui: &mut Ui, entry: &Item) -> Result<()> {
        let c = colors(ui);
        let owned = self.owned(entry);
        let fetching = self.market.fetch.as_ref();
        let busy = fetching.map(|f| f.keep);
        let mut use_it = false;
        let mut read_it = false;
        let mut download = false;
        let back = page_bar_back(
            ui,
            Edges::column(ui, WIDTH),
            |ui| title(ui, "Marketplace"),
            |ui| {
                ui.spacing_mut().item_spacing.x = 7.;
                ui.add_enabled_ui(busy.is_none(), |ui| {
                    if owned {
                        use_it = primary(ui, "Use in new snapshot").clicked();
                    } else {
                        let text = match busy {
                            Some(true) => "Downloading…",
                            _ => "Download",
                        };
                        download = primary(ui, text)
                            .on_hover_text("Verify the file and add it to your library.")
                            .clicked();
                    }
                    let text = match busy {
                        Some(false) => "Opening…",
                        _ => "Read all questions",
                    };
                    read_it = companion(ui, text)
                        .on_hover_text("See every question and answer before you decide.")
                        .clicked();
                });
            },
        );
        scroll_page(ui, "market-entry", WIDTH, |ui| {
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
                    tag(ui, "In your library", Tone::Good);
                }
                for topic in &entry.tags {
                    tag(ui, &readable(topic), Tone::Neutral);
                }
            });
            ui.add_space(space::S);
            selectable(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.;
                let mut line = |key, value: String| {
                    let text = words(value, Weight::Regular, size::BODY, c.ink);
                    fact(ui, key, text);
                };
                let [easy, medium, hard] = entry.levels;
                line(
                    "Questions",
                    format!(
                        "{} ({easy} easy, {medium} medium, {hard} hard). {}",
                        entry.questions,
                        if entry.fixed {
                            "The same ones in every snapshot."
                        } else {
                            "Each has variants, so a recheck can ask new ones."
                        }
                    ),
                );
                line("Language", language_name(&entry.language));
                for (i, key) in entry.grading.iter().enumerate() {
                    let text = format!("{}. {}", grading_name(key), grading_detail(key));
                    line(if i == 0 { "Grading" } else { "" }, text);
                }
                line("Author", entry.author.clone());
                if let Some(community) = &entry.community {
                    line("Published by", format!("{} on GitHub", community.publisher));
                    line(
                        "Rating",
                        rating(entry).unwrap_or_else(|| "Not rated yet".into()),
                    );
                    line("Downloads", grouped(community.downloads));
                }
                let terms = LICENSES.iter().find(|(id, _)| *id == entry.license);
                let terms = terms.map_or("", |(_, text)| text);
                line("Reuse terms", format!("{}. {terms}.", entry.license));
                line(
                    "Version",
                    format!(
                        "{}, added on {} ({})",
                        entry.version,
                        entry.added,
                        kilobytes(entry.bytes)
                    ),
                );
            });
            ui.add_space(space::S);
            let id = egui::Id::unique(("market-sample", &entry.sha256));
            passage(ui, id, "First question", &entry.sample, None);
            hint(
                ui,
                "A benchmark holds questions and answers, never programs. Modelshot verifies the file, not whether every answer is right, so read the questions before you rely on a score.",
            );
            disclosure(ui, "market-file", "Name and verification", |ui| {
                selectable(ui, |ui| {
                    hint(ui, format!("{}, version {}", entry.name, entry.version));
                    ui.add(
                        egui::Label::new(mono(format!("SHA-256 {}", entry.sha256), c.ink)).wrap(),
                    );
                });
            });
            if quiet(ui, "Report a problem…")
                .on_hover_text("Opens a form on GitHub in your browser. Nothing is sent from here.")
                .clicked()
            {
                let url = catalog::report_url(entry);
                ui.ctx().open_url(egui::OpenUrl::new_tab(url));
            }
        });
        if back {
            self.market.open = None;
        }
        if download {
            self.status = None;
            self.market.fetch(entry, true);
        }
        if read_it || use_it {
            let path = catalog::library_path(&self.home, entry);
            if !owned {
                self.status = None;
                self.market.fetch(entry, false);
            } else {
                let pack = load_pack(&path)?;
                self.guard_pack(&pack)?;
                if use_it {
                    self.navigate(Page::New);
                    self.editor.use_pack(pack);
                } else {
                    self.library.visit(pack);
                    self.page = Page::Library;
                }
            }
        }
        Ok(())
    }
}
