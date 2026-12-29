//! The marketplace from the terminal. `list`, `show` and `get` read public
//! files, and `prepare`, `accept` and `index` work on local files only.
//! `account` holds what needs an account.
use crate::{
    account::{self, Account},
    benchmark::{replaced, show, unique},
    common::{Result, json, plain, preflight_kind},
    options::no_key,
};
use clap::{Args, Subcommand, ValueEnum};
use modelshot_core::{
    bench::{Manifest, Pack},
    listing::{
        Community, Entry, LICENSES, Listing, Order, Part, RECENT, earlier_author, grading_detail,
        grading_name, language_code, language_name, topic, topics,
    },
    study::now_ms,
};
use modelshot_engine::{
    Error,
    catalog::{self, Catalog, Filter, Recent, Shelf, Source, library_path, owned, tally},
    display::{counted, path as shown, typed, typed_path},
    keys, library, load_pack,
    names::{self, grouped, sentence},
    storage::{Home, save_pack, utc},
};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

#[derive(Subcommand)]
#[command(
    after_help = "The list and the files are public. Reading them sends no snapshot, no benchmark and no key."
)]
pub enum Marketplace {
    /// List the published benchmarks
    List(List),
    /// Describe one benchmark and show its first question
    Show(Show),
    /// Download one benchmark, verify it and add it to your library
    Get(Get),
    /// Describe one of your benchmarks and write the file that a marketplace publishes
    Prepare(Prepare),
    #[command(flatten)]
    Account(Account),
    /// Add a prepared file to a marketplace folder and update its list
    Accept(Accept),
    /// Rebuild the list of a marketplace folder from its files
    Index(Index),
}

pub fn run(command: Marketplace, out: &mut impl Write) -> Result<()> {
    match command {
        Marketplace::List(args) => args.run(out),
        Marketplace::Show(args) => args.run(out),
        Marketplace::Get(args) => args.run(out),
        Marketplace::Prepare(args) => args.run(out),
        Marketplace::Account(command) => account::run(command, out),
        Marketplace::Accept(args) => args.run(out),
        Marketplace::Index(args) => args.run(out),
    }
}

#[derive(Args)]
pub struct Place {
    /// Another marketplace: a folder, an https address or an http address on this computer.
    /// Without it, the public one, or the one that MODELSHOT_MARKETPLACE names
    #[arg(long, value_name = "PLACE")]
    pub from: Option<String>,
}

impl Place {
    pub fn source(&self) -> Result<Source> {
        Ok(match &self.from {
            Some(place) => Source::parse(place)?,
            None => Source::discover()?,
        })
    }

    /// What a printed command has to repeat to go to the same marketplace.
    pub fn again(&self) -> String {
        let from = self.from.as_ref();
        from.map_or_else(String::new, |place| {
            format!(" --from {}", typed_path(place))
        })
    }
}

const NO_COPY: &str =
    "there is no copy of this list on this computer yet. Run the command once without --offline";
/// Said once about every benchmark, before anybody relies on it.
const TRUST: &str = "A benchmark holds questions and answers, never programs. Modelshot compares the file with its SHA-256 and refuses one that differs. It does not check whether every answer is right, so read the questions before you rely on a score.";
const PUBLIC: &str = "every question and answer, and both become public when it is published.";

/// A list, where it comes from and why it is an old copy, if it is one.
pub struct Reading {
    pub source: Source,
    pub catalog: Catalog,
    copy: bool,
    pub problem: Option<Error>,
    /// What a command has to repeat to read the same marketplace.
    again: String,
}

impl Reading {
    pub fn new(place: &Place, home: &Home, offline: bool) -> Result<Self> {
        let source = place.source()?;
        let (catalog, problem) = if offline {
            (source.cached(home).ok_or(NO_COPY)?, None)
        } else {
            source.list_or_copy(home)?
        };
        Ok(Self {
            copy: offline || problem.is_some(),
            again: place.again(),
            source,
            catalog,
            problem,
        })
    }

    /// Say on standard error that this is the last list and not a new one.
    fn warn(&self) -> Result<()> {
        if let Some(problem) = &self.problem {
            writeln!(
                io::stderr(),
                "modelshot: {} This is the last list, read {}.",
                sentence(&problem.to_string()),
                read(self.catalog.fetched_ms)
            )?;
        }
        Ok(())
    }

    /// The end of a list: what is missing, where it comes from and how old it is.
    fn origin(&self, out: &mut impl Write) -> Result<()> {
        let place = match &self.source {
            Source::Folder(folder) => format!("the folder {}", shown(folder)),
            source => source.name(),
        };
        let skipped = self.catalog.skipped;
        if skipped > 0 {
            let need = if skipped == 1 { "needs" } else { "need" };
            let those = if self.catalog.entries.is_empty() {
                counted(skipped, "benchmark")
            } else {
                format!("{skipped} more")
            };
            writeln!(out, "{those} {need} a newer version of Modelshot")?;
        }
        let read = read(self.catalog.fetched_ms);
        writeln!(out, "The list comes from {place} and was read {read}.")?;
        Ok(())
    }

    /// The benchmark itself, which an old copy of the list cannot give.
    fn download(&self, entry: &Entry) -> Result<Listing> {
        self.source.download(entry).map_err(|e| match e {
            // The list was read a moment ago, so reading it again changes nothing.
            Error::Differs => "this benchmark differs from the one in the list, so nothing was saved. Try again later. If it stays like that, tell whoever runs the marketplace".into(),
            e => e.into(),
        })
    }

    /// The entry that somebody asked for as NAME or NAME@VERSION.
    pub fn choose(&self, name: &str, version: Option<&str>) -> Result<&Entry> {
        let (name, version) = match (name.split_once('@'), version) {
            (Some((name, own)), None) => (name, Some(own)),
            (Some((name, own)), Some(version)) if own == version => (name, Some(own)),
            (Some((name, own)), Some(version)) => {
                return Err(format!(
                    "you ask for two versions, {} and {}. Use only {}",
                    plain(own),
                    plain(version),
                    typed(format!("{name}@{version}"))
                )
                .into());
            }
            (None, version) => (name, version),
        };
        self.catalog.find(name, version).ok_or_else(|| {
            let versions = self.catalog.versions(name).join(", ");
            if versions.is_empty() {
                format!(
                    "the marketplace has no benchmark {name:?}. Run modelshot marketplace list{}",
                    self.again
                )
            } else {
                format!("{name} has no such version. Available: {versions}")
            }
            .into()
        })
    }
}

/// When a list was read: `just now`, or its age with the exact time.
fn read(ms: u64) -> String {
    let time = format!(
        "{} UTC",
        utc(ms).replacen('T', " ", 1).get(..16).unwrap_or_default()
    );
    let age = now_ms().ok().and_then(|now| now.checked_sub(ms));
    match age.map(|age| age / 60_000) {
        Some(0) => "just now".into(),
        Some(minutes @ 1..=59) => format!("{} ago, at {time}", counted(minutes as usize, "minute")),
        Some(minutes @ 60..=1439) => {
            format!("{} ago, at {time}", counted(minutes as usize / 60, "hour"))
        }
        Some(minutes) => format!("{} ago, at {time}", counted(minutes as usize / 1440, "day")),
        // The clock has been put right since.
        None => format!("at {time}"),
    }
}

fn today() -> Result<String> {
    Ok(utc(now_ms()?).chars().take(10).collect())
}

/// A language with the code that `--language` takes, such as `Spanish (es)`.
fn language(code: &str) -> String {
    let name = language_name(code);
    if name.eq_ignore_ascii_case(code) {
        code.into()
    } else {
        format!("{name} ({code})")
    }
}

/// The terms and what they allow. Who wrote the benchmark before can have asked
/// for more, so then nothing is promised.
fn terms(license: &str, [author, terms]: [Option<&str>; 2]) -> String {
    if let Some(terms) = terms {
        return format!("{license}. The earlier terms still apply: {}", plain(terms));
    }
    if author.is_some() {
        return format!("{license}. Credit the earlier author too.");
    }
    let known = LICENSES.iter().find(|(id, _)| *id == license);
    known.map_or_else(|| license.into(), |(id, text)| format!("{id}. {text}."))
}

/// `listing::Order`, as somebody types it.
#[derive(Clone, Copy, ValueEnum)]
enum Sort {
    /// The latest additions first
    Newest,
    /// The most downloaded in the last 30 days first
    RecentDownloads,
    /// The most downloaded of all time first
    Downloads,
    /// The best rated first. Those with fewer than 5 ratings come last
    Rating,
}

impl Sort {
    fn order(self) -> Order {
        match self {
            Self::Newest => Order::Newest,
            Self::RecentDownloads => Order::Lately,
            Self::Downloads => Order::Downloads,
            Self::Rating => Order::Rating,
        }
    }
}

#[derive(Args)]
pub struct List {
    /// Show only benchmarks that mention every one of these words
    #[arg(long, value_name = "WORDS")]
    search: Option<String>,
    /// Show only one language, by its code or its English name, such as es or Spanish
    #[arg(long)]
    language: Option<String>,
    /// Show only benchmarks about this topic. Repeat it to ask for several topics at once
    #[arg(long, value_name = "NAME")]
    topic: Vec<String>,
    /// Show the languages and the topics instead, with how many benchmarks each has
    #[arg(long)]
    topics: bool,
    /// What comes first. Only a marketplace with accounts knows downloads and ratings
    #[arg(long, value_enum, default_value = "newest", value_name = "ORDER")]
    sort: Sort,
    /// Read the copy of the last list and contact nobody
    #[arg(long)]
    offline: bool,
    /// Write JSON for programs
    #[arg(long)]
    json: bool,
    #[command(flatten)]
    place: Place,
}

impl List {
    fn run(self, out: &mut impl Write) -> Result<()> {
        no_key("--search", self.search.as_deref().unwrap_or_default())?;
        no_key("--language", self.language.as_deref().unwrap_or_default())?;
        no_key("--topic", &self.topic.join(" "))?;
        let home = Home::discover()?;
        let reading = Reading::new(&self.place, &home, self.offline)?;
        reading.warn()?;
        let filter = Filter {
            query: self.search.clone().unwrap_or_default(),
            language: self.language.as_deref().map(language_code),
            topics: self.topic.iter().flat_map(|t| topics(t)).collect(),
        };
        let all = reading.catalog.latest();
        let mut found: Vec<&Entry> = all.iter().filter(|e| filter.keeps(e)).copied().collect();
        found.sort_by_key(|e| std::cmp::Reverse(self.sort.order().score(e)));
        let listed = !self.topics && !found.is_empty();
        if listed && !reading.catalog.accounts && !matches!(self.sort, Sort::Newest) {
            writeln!(
                io::stderr(),
                "modelshot: this marketplace counts no downloads or ratings, so the newest benchmarks come first."
            )?;
        }
        if self.json {
            let value = if self.topics {
                tallies(&found)
            } else {
                entries(&reading, &home, &found)?
            };
            writeln!(out, "{}", json(&value)?)?;
            return Ok(());
        }
        if self.topics && !found.is_empty() {
            list_topics(out, &found)?;
        } else {
            // One scale for all, so that the rows can be compared.
            let counted = all.iter().filter_map(|e| e.community.as_ref());
            let counted: Vec<_> = counted.filter_map(Recent::of).collect();
            let scale = Recent::common(&counted);
            for entry in &found {
                line(out, entry, &reading.catalog, &home, scale)?;
            }
            if !counted.is_empty() && !found.is_empty() {
                writeln!(
                    out,
                    "The blocks are the downloads of each of the last 30 days. A full one is {} or more a day.\n{SIGNS}",
                    grouped(scale)
                )?;
            }
        }
        writeln!(out, "{}", counted(found.len(), "benchmark"))?;
        // The last lines say it when there are only those of a newer version.
        if found.is_empty() && !(all.is_empty() && reading.catalog.skipped > 0) {
            writeln!(out, "{}", self.nothing(&filter, &all))?;
        }
        reading.origin(out)
    }

    /// Why the list is empty, and what there is instead.
    fn nothing(&self, filter: &Filter, all: &[&Entry]) -> String {
        if all.is_empty() {
            return "Nobody has published a benchmark there yet.".into();
        }
        let languages = tally(all.iter().map(|e| &e.language));
        if let (Some(code), Some(typed)) = (&filter.language, &self.language)
            && !languages.iter().any(|(known, _)| known == code)
        {
            let known: Vec<_> = languages.iter().map(|(code, _)| language(code)).collect();
            return format!(
                "No benchmark has the language {typed:?}. The list has {}.",
                known.join(", ")
            );
        }
        let unknown = |t: &&String| !all.iter().any(|e| e.tags.contains(t));
        if let Some(topic) = filter.topics.iter().find(unknown) {
            return format!(
                "No benchmark has the topic {topic:?}. See all topics with modelshot marketplace list --topics{}",
                self.place.again()
            );
        }
        let are = if all.len() == 1 { "is" } else { "are" };
        let count = counted(all.len(), "benchmark");
        format!("Nothing matches. {count} {are} published.")
    }
}

/// What the other signs of a chart mean, as in the list of the application.
const SIGNS: &str =
    "A dash is a day without a download, and a dot is a day before the benchmark was published.";

fn line(out: &mut impl Write, e: &Entry, catalog: &Catalog, home: &Home, scale: u64) -> Result<()> {
    let mark = if owned(home, e) {
        " · in your library".into()
    } else if let Some(other) = other_version(e, catalog, home) {
        format!(" · version {other} is in your library")
    } else {
        String::new()
    };
    let [easy, medium, hard] = e.levels;
    writeln!(
        out,
        "{} {}  {}{mark}\n    {}\n    {} · {} · {} ({easy} easy, {medium} medium, {hard} hard) · {} · {}",
        e.name,
        e.version,
        e.title,
        e.summary,
        author(e),
        published(e, catalog),
        counted(e.questions as usize, "question"),
        language(&e.language),
        e.license,
    )?;
    // Only a marketplace with accounts knows what people think of it.
    if let Some(community) = &e.community {
        let rating = rating(e).unwrap_or_else(|| "not rated yet".into());
        writeln!(out, "    {rating} · {}", downloads(community, true))?;
        if let Some(recent) = Recent::of(community) {
            writeln!(out, "    {}", chart(&recent, scale))?;
        }
    }
    Ok(())
}

/// The author, which is any text, and the account that published it, which has
/// been verified. One name is enough where both are the same.
fn author(entry: &Entry) -> String {
    match entry.community.as_ref().map(|c| c.publisher.as_str()) {
        Some(login) if entry.author.eq_ignore_ascii_case(login) => format!("@{login}"),
        Some(login) => format!("{} @{login}", entry.author),
        None => entry.author.clone(),
    }
}

/// When the benchmark became public, and since when it is as it is now.
fn published(entry: &Entry, catalog: &Catalog) -> String {
    let (since, added) = (catalog.since(entry), &entry.added);
    if since == added {
        format!("published {since}")
    } else {
        format!("published {since}, updated {added}")
    }
}

/// The downloads of the last 30 days and of all time. A young benchmark has no
/// more than the first ones.
fn downloads(community: &Community, unit: bool) -> String {
    let named = |n: u64| match (unit, n) {
        (true, 1) => "1 download".into(),
        (true, n) => format!("{} downloads", grouped(n)),
        (false, n) => grouped(n),
    };
    let all = community.downloads;
    match community.lately() {
        Some(n) if n != all => {
            let all = grouped(all);
            format!("{} in the last 30 days, {all} in total", named(n))
        }
        _ => format!("{} in total", named(all)),
    }
}

/// One sign for each of the last 30 days. A dash is a day without a download,
/// and a dot is a day before the benchmark was public.
fn chart(recent: &Recent, scale: u64) -> String {
    const BLOCKS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
    let scale = u128::from(scale.max(1));
    let sign = |place: usize| match recent.on(place) {
        None => '·',
        Some(0) => '-',
        Some(n) => {
            let height = (u128::from(n) * 8).div_ceil(scale);
            BLOCKS[height.clamp(1, 8) as usize - 1]
        }
    };
    (0..RECENT).map(sign).collect()
}

/// The average with its number of ratings, such as `4.5 of 5, 12 ratings`.
fn rating(entry: &Entry) -> Option<String> {
    let community = entry.community.as_ref()?;
    let count = counted(community.ratings as usize, "rating");
    match community.average() {
        Some(average) => Some(format!("{average:.1} of 5, {count}")),
        None => (community.ratings > 0).then(|| format!("{count}, too few for an average")),
    }
}

/// Another version of a benchmark that the library has.
fn other_version<'a>(entry: &Entry, catalog: &'a Catalog, home: &Home) -> Option<&'a str> {
    let mut others = catalog.entries.iter();
    others
        .find(|e| e.series() == entry.series() && owned(home, e))
        .map(|e| e.version.as_str())
}

fn list_topics(out: &mut impl Write, found: &[&Entry]) -> Result<()> {
    writeln!(out, "Languages")?;
    for (code, n) in tally(found.iter().map(|e| &e.language)) {
        writeln!(out, "  {} · {}", language(code), counted(n, "benchmark"))?;
    }
    writeln!(out, "\nTopics")?;
    for (topic, n) in tally(found.iter().flat_map(|e| &e.tags)) {
        writeln!(out, "  {topic} · {}", counted(n, "benchmark"))?;
    }
    writeln!(out)?;
    Ok(())
}

fn tallies(found: &[&Entry]) -> serde_json::Value {
    let languages = tally(found.iter().map(|e| &e.language));
    let languages: Vec<_> = languages
        .into_iter()
        .map(|(code, n)| {
            serde_json::json!({"language": code, "name": language_name(code), "benchmarks": n})
        })
        .collect();
    let topics = tally(found.iter().flat_map(|e| &e.tags));
    let topics: Vec<_> = topics
        .into_iter()
        .map(|(topic, n)| serde_json::json!({"topic": topic, "benchmarks": n}))
        .collect();
    serde_json::json!({"languages": languages, "topics": topics})
}

/// Each benchmark has the names of the public list, and whether it is in the
/// library.
fn entries(reading: &Reading, home: &Home, found: &[&Entry]) -> Result<serde_json::Value> {
    let mut benchmarks = Vec::new();
    for entry in found {
        let mut value = serde_json::to_value(entry)?;
        value["in_library"] = owned(home, entry).into();
        benchmarks.push(value);
    }
    Ok(serde_json::json!({
        "source": reading.source.name(),
        "read": utc(reading.catalog.fetched_ms),
        "from_copy": reading.copy,
        "need_newer_version": reading.catalog.skipped,
        "benchmarks": benchmarks,
    }))
}

#[derive(Args)]
pub struct Show {
    /// The name in the list, or NAME@VERSION
    name: String,
    /// An earlier version instead of the newest one
    #[arg(long)]
    version: Option<String>,
    /// Print every question with its answer. It downloads the benchmark and saves nothing
    #[arg(long, conflicts_with = "offline")]
    questions: bool,
    /// Read the copy of the last list and contact nobody
    #[arg(long)]
    offline: bool,
    #[command(flatten)]
    place: Place,
}

/// The credits of a benchmark, which can say anything and reach everyone who
/// downloads it, and then every question with its answer and how it is graded.
pub fn questions(out: &mut impl Write, pack: &Pack) -> Result<()> {
    if let Some(credits) = &pack.manifest {
        writeln!(out, "\nCredits in the file")?;
        for (key, value) in [
            ("Author", &credits.author),
            ("Terms", &credits.license),
            ("Source", &credits.source),
            ("Selection", &credits.selection),
        ] {
            writeln!(out, "{key:<12} {}", plain(value))?;
        }
    }
    show::every(out, &show::of_pack(pack), false)
}

impl Show {
    fn run(self, out: &mut impl Write) -> Result<()> {
        let home = Home::discover()?;
        let reading = Reading::new(&self.place, &home, self.offline)?;
        reading.warn()?;
        let mut e = reading.choose(&self.name, self.version.as_deref())?.clone();
        let listing = self.questions.then(|| reading.download(&e)).transpose()?;
        if let Some(listing) = &listing {
            // In full, and also when an older list does not say it.
            [e.earlier_author, e.earlier_terms] = listing.earlier();
        }
        writeln!(out, "{}\n{}\n", e.title, e.summary)?;
        for (key, value) in facts(&e, &reading.catalog, &home) {
            writeln!(out, "{key:<12} {value}")?;
        }
        if e.community.as_ref().and_then(Recent::of).is_some() {
            writeln!(out, "{SIGNS}")?;
        }
        if let Some(listing) = listing {
            questions(out, &listing.pack)?;
            writeln!(out)?;
        } else {
            writeln!(out, "\nSample question\n{}\n", plain(&e.sample))?;
        }
        writeln!(out, "{TRUST}")?;
        if e.community.as_ref().is_some_and(|c| c.ratings > 0) {
            writeln!(
                out,
                "Read the ratings with modelshot marketplace ratings {}{}",
                e.name, reading.again
            )?;
        }
        if reading.catalog.accounts {
            writeln!(
                out,
                "Report a problem to the moderators with modelshot marketplace report {}@{}{} --reason REASON --detail TEXT",
                e.name, e.version, reading.again
            )?;
        }
        let path = library_path(&home, &e);
        // `get` repairs a damaged copy and says what to do about a changed one.
        if matches!(kept(&path, &e), Ok(Kept::Whole)) {
            writeln!(out, "{}", try_it(&short(&home, &path)))?;
        } else {
            let name = format!("{}@{}{}", e.name, e.version, reading.again);
            if !self.questions {
                writeln!(
                    out,
                    "Read all of its questions with modelshot marketplace show {name} --questions"
                )?;
            }
            writeln!(
                out,
                "Add it to your library with modelshot marketplace get {name}"
            )?;
        }
        Ok(())
    }
}

/// The description of a benchmark, one fact per line.
fn facts(e: &Entry, catalog: &Catalog, home: &Home) -> Vec<(&'static str, String)> {
    let [easy, medium, hard] = e.levels;
    let asked = if e.fixed {
        "fixed. Every snapshot asks the same ones."
    } else {
        "rotating. Each has variants, so a recheck can ask new ones."
    };
    let earlier = [e.earlier_author.as_deref(), e.earlier_terms.as_deref()];
    let mut author = e.author.clone();
    if let Some(name) = earlier[0] {
        author += &format!(" · earlier author: {}", plain(name));
    }
    let mut rows = vec![
        ("Name", format!("{} {}", e.name, e.version)),
        ("Versions", catalog.versions(&e.name).join(", ")),
        ("Author", author),
    ];
    if let Some(community) = &e.community {
        rows.push(("Published by", format!("{} on GitHub", community.publisher)));
    }
    let since = catalog.since(e);
    rows.push(("Published", since.to_owned()));
    if since != e.added {
        rows.push(("Updated", e.added.clone()));
    }
    if let Some(community) = &e.community {
        let rated = rating(e).unwrap_or_else(|| "Not rated yet".into());
        rows.push(("Rating", rated));
        rows.push(("Downloads", downloads(community, false)));
        if let Some(recent) = Recent::of(community) {
            let bars = chart(&recent, recent.scale());
            let (most, until) = (grouped(recent.peak()), recent.date(RECENT - 1));
            rows.push(("", format!("{bars}  at most {most} a day, until {until}")));
        }
    }
    rows.extend([
        ("Terms", terms(&e.license, earlier)),
        ("Language", language(&e.language)),
        ("Topics", e.tags.join(", ")),
        ("Questions", format!("{}, {asked}", e.questions)),
        (
            "Levels",
            format!("{easy} easy, {medium} medium, {hard} hard"),
        ),
    ]);
    let skills = names::apart(&e.skills);
    if !skills.is_empty() {
        rows.push(("Skills", skills.join(", ")));
    }
    for (i, key) in e.grading.iter().enumerate() {
        let text = format!("{}. {}", grading_name(key), grading_detail(key));
        rows.push((if i == 0 { "Grading" } else { "" }, text));
    }
    let library = if owned(home, e) {
        "yes".into()
    } else if let Some(other) = other_version(e, catalog, home) {
        format!("no, but version {other} is")
    } else {
        "no".into()
    };
    rows.extend([
        ("Size", format!("{} KB", e.bytes.div_ceil(1000))),
        ("In library", library),
        ("SHA-256", e.sha256.clone()),
    ]);
    rows
}

/// What to type after `--pack`: the name, or as much more as it takes to
/// mean this very file.
fn short(home: &Home, path: &Path) -> String {
    let saved = home.benchmarks().unwrap_or_default();
    let this = saved.iter().find(|s| s.path == path);
    this.map_or_else(|| typed_path(path), |this| library::typed(&saved, this))
}

/// Where else a benchmark of the library is.
const LISTED: &str = "The desktop app shows it under Benchmarks";

fn try_it(pack: &str) -> String {
    format!("Try it offline with modelshot snapshot --model mock:perfect --pack {pack}")
}

/// What to do with a benchmark that was downloaded.
fn next(out: &mut impl Write, pack: &str) -> Result<()> {
    writeln!(
        out,
        "Read the questions first with modelshot benchmark show {pack} --questions"
    )?;
    writeln!(out, "{}", try_it(pack))?;
    Ok(())
}

#[derive(Args)]
pub struct Get {
    /// The name in the list, or NAME@VERSION
    name: String,
    /// An earlier version instead of the newest one
    #[arg(long)]
    version: Option<String>,
    /// Write the benchmark to a new file instead of the library
    #[arg(long, value_name = "FILE")]
    out: Option<PathBuf>,
    /// Add it although another benchmark has the same name and version
    #[arg(long)]
    keep_both: bool,
    #[command(flatten)]
    place: Place,
}

/// What the library has where this benchmark belongs.
enum Kept {
    Nothing,
    Whole,
    Damaged,
}

fn kept(path: &Path, entry: &Entry) -> Result<Kept> {
    if !path.is_file() {
        return Ok(Kept::Nothing);
    }
    match load_pack(path) {
        Ok(pack) if pack.fingerprint()? == entry.digest => Ok(Kept::Whole),
        Ok(_) => Err(format!(
            "somebody changed the copy in your library, {}. Move it to another folder first, or use --out FILE",
            shown(path)
        )
        .into()),
        Err(_) => Ok(Kept::Damaged),
    }
}

impl Get {
    fn run(self, out: &mut impl Write) -> Result<()> {
        preflight_kind(self.out.as_deref(), library::PACK)?;
        let home = Home::discover()?;
        let reading = Reading::new(&self.place, &home, false)?;
        let entry = reading.choose(&self.name, self.version.as_deref())?;
        let what = format!(
            "{} ({}, {})",
            entry.title,
            counted(entry.questions as usize, "question"),
            entry.license
        );
        let place = library_path(&home, entry);
        let kept = match self.out {
            Some(_) => Kept::Nothing,
            None => kept(&place, entry)?,
        };
        if matches!(kept, Kept::Whole) {
            writeln!(out, "{what} is already in your library. {LISTED}")?;
            return next(out, &short(&home, &place));
        }
        // An old copy of the list is enough to find a benchmark that is here.
        // Anything else needs the marketplace itself.
        if let Some(problem) = &reading.problem {
            return Err(problem.to_string().into());
        }
        let alone = self.out.is_none() && !self.keep_both;
        let free = || {
            unique(
                &home.benchmarks()?,
                [&entry.name, &entry.version, &entry.digest],
                "Write this one to a file with --out FILE",
            )
        };
        if alone {
            free()?;
        }
        let listing = reading.download(entry)?;
        let mut before = Vec::new();
        let (goal, pack, backup) = if let Some(path) = self.out {
            save_pack(&path, &listing.pack)?;
            (shown(&path), typed_path(&path), None)
        } else {
            // Only now, because nobody else can save while this is held.
            let _held = home.lock()?;
            if alone {
                free()?;
            }
            before = home.benchmarks()?;
            let (path, backup) = home.add_pack_with_backup(&listing.pack)?;
            // Its path would read as a file that has to be imported by hand.
            (
                format!("your library. {LISTED}"),
                short(&home, &path),
                backup,
            )
        };
        if let Some(backup) = backup {
            let aside = shown(&backup);
            writeln!(
                out,
                "The copy in your library was damaged. It is now {aside}"
            )?;
        }
        writeln!(out, "Saved {what} to {goal}")?;
        // The file knows this also when the list does not say it.
        let earlier = listing.earlier();
        if earlier != [None, None] {
            if let Some(name) = &earlier[0] {
                writeln!(out, "Earlier author · {}", plain(name))?;
            }
            let earlier = earlier.each_ref().map(Option::as_deref);
            writeln!(out, "Terms · {}", terms(&entry.license, earlier))?;
        }
        if !before.is_empty() {
            replaced(out, &before, &home.benchmarks()?, &listing.pack)?;
        }
        next(out, &pack)
    }
}

#[derive(Args)]
pub struct Prepare {
    /// Your benchmark: a file, a NAME or NAME@VERSION of your library, or example
    #[arg(value_name = "BENCHMARK")]
    pack: PathBuf,
    /// The title in the list, in 3 to 80 characters
    #[arg(long)]
    title: String,
    /// A description in one or two sentences
    #[arg(long)]
    summary: String,
    /// The name shown as author, public. Without it, the author that the benchmark names
    #[arg(long)]
    author: Option<String>,
    /// Up to five topics, such as "math, logic"
    #[arg(long)]
    topics: String,
    /// The language of the questions, by its code or its English name, such as es or Spanish
    #[arg(long, default_value = "en")]
    language: String,
    /// CC-BY-4.0, CC0-1.0, CC-BY-SA-4.0, MIT or Apache-2.0. Without it, the terms of the
    /// benchmark, or CC-BY-4.0 when it has none of these
    #[arg(long)]
    terms: Option<String>,
    /// Publish it under this name instead of its own
    #[arg(long)]
    name: Option<String>,
    /// Publish it as this version, for example for a correction
    #[arg(long)]
    version: Option<String>,
    /// It is your own work, so leave out the earlier author that the benchmark names
    #[arg(long)]
    own_work: bool,
    /// The new .json file to write. Needed unless you give --dry-run
    #[arg(long, value_name = "FILE", required_unless_present = "dry_run")]
    out: Option<PathBuf>,
    /// Check everything and write nothing
    #[arg(long)]
    dry_run: bool,
}

impl Prepare {
    fn run(self, out: &mut impl Write) -> Result<()> {
        preflight_kind(self.out.as_deref(), "json")?;
        let file = self.out.clone().filter(|_| !self.dry_run);
        let home = Home::discover()?;
        let mut pack = match home.benchmark_file(&self.pack)? {
            Some(path) => catalog::unprepared(&path)?,
            None => library::example()?,
        };
        let own = self.own_work;
        if let Some(manifest) = pack.manifest.as_mut().filter(|_| own) {
            manifest.author.clear();
        }
        let before = pack.manifest.clone().unwrap_or_default();
        let listing = self.listing(pack)?;
        let remarks = listing.remarks();
        let secrets = remarks.iter().filter(|r| r.secret);
        let secrets: Vec<_> = secrets.map(|r| format!("{r}.")).collect();
        if !secrets.is_empty() {
            let found = secrets.join(" ");
            return Err(format!("{found} Remove it first. Nothing was saved.").into());
        }
        keys::none_saved_in(&listing)?;
        if let Some(path) = file {
            catalog::save(&listing, &path)?;
            writeln!(out, "Saved {}. It contains {PUBLIC}", shown(&path))?;
        } else {
            catalog::encode(&listing)?;
            writeln!(
                out,
                "Checked, and nothing was saved. The file would contain {PUBLIC}"
            )?;
        }
        writeln!(
            out,
            "{} {} · {} · {} · {} · by {}",
            listing.pack.name,
            listing.pack.version,
            counted(listing.pack.families.len(), "question"),
            language(&listing.language),
            listing.tags.join(", "),
            plain(listing.author().unwrap_or("nobody"))
        )?;
        let earlier = listing.earlier();
        let earlier = earlier.each_ref().map(Option::as_deref);
        writeln!(out, "Terms · {}", terms(&listing.license, earlier))?;
        for remark in &remarks {
            writeln!(out, "Check before you share it: {remark}.")?;
        }
        for remark in credited(&listing, &before, own) {
            writeln!(out, "Check before you share it: {}", plain(&remark))?;
        }
        Ok(())
    }

    /// The benchmark with its description, or everything that is missing.
    fn listing(self, pack: Pack) -> Result<Listing> {
        let mut listing = Listing::new(pack);
        // Pasted text often brings a space along.
        listing.title = self.title.trim().into();
        listing.summary = self.summary.trim().into();
        listing.language = language_code(&self.language);
        listing.tags = topics(&self.topics);
        if let Some(typed) = self.terms {
            let typed = typed.trim();
            let mut all = LICENSES.iter();
            let known = all.find(|(id, _)| id.eq_ignore_ascii_case(typed));
            listing.license = known.map_or(typed, |(id, _)| id).into();
        }
        listing.pack.name = self.name.unwrap_or(listing.pack.name);
        listing.pack.version = self.version.unwrap_or(listing.pack.version);
        let author = self.author.or_else(|| listing.author().map(str::to_owned));
        let author = author.unwrap_or_default();
        match listing.credit(&author) {
            Ok(()) => Ok(listing),
            Err(e) => Err(incomplete(&listing).unwrap_or_else(|| e.to_string()).into()),
        }
    }
}

/// What the file already says about its author and its terms, for whoever is
/// about to share it. `before` are its credits before the new ones, and `own`
/// says that all of it is the work of this person.
fn credited(listing: &Listing, before: &Manifest, own: bool) -> Vec<String> {
    const YOURS: &str = "Share it only if the questions are yours or their author agrees.";
    let mut found = Vec::new();
    let [author, terms] = listing.earlier();
    if let Some(name) = author {
        let mut remark = format!(
            "the file already names the author “{name}”, who stays in the credits beside you."
        );
        if earlier_author(before, listing.author().unwrap_or_default()).is_some() {
            remark += " If that is you, prepare it again with --own-work.";
        }
        found.push(remark);
    }
    if let Some(terms) = terms {
        found.push(format!(
            "the file already has the terms “{terms}”. They still apply, so share it only if they allow that."
        ));
    }
    let said = before.license.trim();
    let kept = listing.pack.manifest.as_ref();
    if own {
        // Its author needs nobody else to agree.
    } else if said.is_empty() {
        found.push(format!("the file says nothing about its terms. {YOURS}"));
    } else if !kept.is_some_and(|m| m.license.contains(said)) {
        found.push(format!("the file says “{said}” about its terms. {YOURS}"));
    }
    found
}

/// Everything that is wrong with a description, each with the option that
/// puts it right.
fn incomplete(listing: &Listing) -> Option<String> {
    let problems = listing.problems();
    if problems.is_empty() {
        return None;
    }
    let mut text = "this description is not complete. Nothing was saved.".to_owned();
    for (part, problem) in problems {
        text += &format!("\n  {}  {problem}", option(part));
        let wrong: Vec<_> = listing.tags.iter().filter(|t| !topic(t)).collect();
        if part == Part::Topics && !wrong.is_empty() {
            let wrong: Vec<_> = wrong.iter().map(|t| format!("{t:?}")).collect();
            text += &format!(" Not usable: {}.", wrong.join(", "));
        }
        if part == Part::Topics {
            text += "\n    See the topics of others with modelshot marketplace list --topics";
        }
        if part == Part::Terms {
            for (id, meaning) in LICENSES {
                text += &format!("\n    {id} · {meaning}");
            }
        }
    }
    Some(text)
}

fn option(part: Part) -> &'static str {
    match part {
        Part::Title => "--title",
        Part::Summary => "--summary",
        Part::Language => "--language",
        Part::Topics => "--topics",
        Part::Author => "--author",
        Part::Terms => "--terms",
        Part::Name => "--name, --version",
    }
}

#[derive(Args)]
pub struct Accept {
    /// The file that modelshot marketplace prepare wrote
    file: PathBuf,
    /// The folder of the marketplace, with index.json and the folder listings
    #[arg(long, value_name = "FOLDER")]
    catalog: PathBuf,
}

impl Accept {
    fn run(self, out: &mut impl Write) -> Result<()> {
        let entry = Shelf(&self.catalog).accept(&self.file, &today()?)?;
        writeln!(
            out,
            "Published {} {} · {} · {}",
            entry.name, entry.version, entry.title, entry.sha256
        )?;
        Ok(())
    }
}

#[derive(Args)]
pub struct Index {
    /// The folder of the marketplace, with index.json and the folder listings
    #[arg(long, value_name = "FOLDER")]
    catalog: PathBuf,
    /// Only verify that every file and the list agree
    #[arg(long)]
    check: bool,
}

impl Index {
    fn run(self, out: &mut impl Write) -> Result<()> {
        let shelf = Shelf(&self.catalog);
        if self.check {
            let n = shelf.check()?.len();
            writeln!(out, "Verified {}", counted(n, "listing"))?;
        } else {
            let (entries, changed) = shelf.rebuild(&today()?)?;
            writeln!(
                out,
                "{}. The list {}.",
                counted(entries.len(), "listing"),
                if changed { "changed" } else { "was up to date" }
            )?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const READ_SQL: &str = include_str!("../../../catalog/listings/read-sql@1.json");

    #[test]
    fn the_credits_are_shown_before_the_questions_and_cannot_hide_anything() {
        let mut pack = Listing::decode(READ_SQL.as_bytes()).unwrap().pack;
        let credits = pack.manifest.as_mut().unwrap();
        credits.author = "Eve".into();
        credits.license = "CC-BY-4.0, and \u{202e}Jane is a thief".into();
        credits.source = "https://example.org/\u{1b}[2J".into();
        credits.selection = "Phone 555 0100".into();
        let mut out = Vec::new();
        questions(&mut out, &pack).unwrap();
        let expected = "\nCredits in the file\nAuthor       Eve\nTerms        CC-BY-4.0, and \u{fffd}Jane is a thief\nSource       https://example.org/\u{fffd}[2J\nSelection    Phone 555 0100\n\nQuestion 1 · ";
        let said = String::from_utf8(out).unwrap();
        assert!(said.starts_with(expected), "{said}");
    }
}
