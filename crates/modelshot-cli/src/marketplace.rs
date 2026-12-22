//! The marketplace from the terminal. `list`, `show` and `get` read public
//! files, and `prepare`, `accept` and `index` work on local files only.
//! `account` holds what needs an account.
use crate::Result;
use crate::account::{self, Account};
use crate::render::counted;
use clap::Subcommand;
use modelshot_core::{
    bench::{Pack, Rubric},
    listing::{Entry, Listing, Order, earlier_author, grading_key, topics, unseen},
    study::now_ms,
};
use modelshot_engine::{
    catalog::{self, Catalog, Shelf, Source},
    storage::{Home, save_pack, utc},
};
use std::io::Write;
use std::path::PathBuf;

#[derive(Subcommand)]
pub enum Marketplace {
    /// List the published benchmarks
    List {
        /// Show only benchmarks that mention every one of these words
        #[arg(long)]
        search: Option<String>,
        /// Show only one language, such as en or es
        #[arg(long)]
        language: Option<String>,
        /// newest, downloads or rating
        #[arg(long, value_parser = order, default_value = "newest")]
        sort: Order,
        /// Another marketplace: an https address or a local folder
        #[arg(long)]
        from: Option<String>,
    },
    /// Describe one benchmark and show its first question
    Show {
        name: String,
        /// An earlier version instead of the newest one
        #[arg(long)]
        version: Option<String>,
        /// Show every question and answer, without adding it to your library
        #[arg(long)]
        questions: bool,
        #[arg(long)]
        from: Option<String>,
    },
    /// Download one benchmark, verify it and add it to your library
    Get {
        name: String,
        #[arg(long)]
        version: Option<String>,
        /// Write the benchmark to a new file instead of the library
        #[arg(long)]
        out: Option<PathBuf>,
        #[arg(long)]
        from: Option<String>,
    },
    /// Describe one of your benchmarks and write the file that a marketplace publishes
    Prepare {
        /// A benchmark pack
        pack: PathBuf,
        #[arg(long)]
        title: String,
        /// What it tests, in one or two sentences
        #[arg(long)]
        summary: String,
        /// The name shown as author, public
        #[arg(long)]
        author: String,
        /// Up to five topics, such as "math, logic"
        #[arg(long)]
        topics: String,
        /// The language of the questions
        #[arg(long, default_value = "en")]
        language: String,
        /// CC-BY-4.0, CC0-1.0, CC-BY-SA-4.0, MIT or Apache-2.0
        #[arg(long, default_value = "CC-BY-4.0")]
        terms: String,
        /// Another name than the one in the pack
        #[arg(long)]
        name: Option<String>,
        /// Another version than the one in the pack
        #[arg(long)]
        version: Option<String>,
        /// It is your own work, so leave out the earlier author that the pack names
        #[arg(long)]
        own_work: bool,
        #[arg(long)]
        out: PathBuf,
    },
    #[command(flatten)]
    Account(Account),
    /// Add a prepared file to a marketplace folder and update its list
    Accept {
        file: PathBuf,
        #[arg(long)]
        catalog: PathBuf,
    },
    /// Rebuild the list of a marketplace folder from its files
    Index {
        #[arg(long)]
        catalog: PathBuf,
        /// Only verify that every file and the list agree
        #[arg(long)]
        check: bool,
    },
}

pub fn source(from: Option<&str>) -> Result<Source> {
    Ok(match from {
        Some(place) => Source::parse(place)?,
        None => Source::discover()?,
    })
}

/// A command for someone to run, in the same marketplace as this one. Without
/// `--from` it would go to another one.
pub fn command(what: &str, from: Option<&str>) -> String {
    let from = from.map(|place| format!(" --from {}", quoted(place)));
    format!("modelshot marketplace {what}{}", from.unwrap_or_default())
}

/// A value as a shell takes it. The brackets of an address and the spaces of a
/// folder mean something else to it.
fn quoted(value: &str) -> String {
    let bare = |c: char| c.is_ascii_alphanumeric() || "-_./:@%+=,".contains(c);
    if !value.is_empty() && value.chars().all(bare) {
        value.into()
    } else if cfg!(windows) {
        format!("\"{value}\"")
    } else {
        format!("'{}'", value.replace('\'', r"'\''"))
    }
}

fn today() -> Result<String> {
    Ok(utc(now_ms()?).chars().take(10).collect())
}

fn order(name: &str) -> std::result::Result<Order, String> {
    match name {
        "newest" => Ok(Order::Newest),
        "downloads" => Ok(Order::Downloads),
        "rating" => Ok(Order::Rating),
        _ => Err("use newest, downloads or rating".into()),
    }
}

/// What people think of it, "4.5 of 5, 12 ratings". Only a marketplace with
/// accounts knows it.
fn opinion(entry: &Entry) -> Option<String> {
    let community = entry.community.as_ref()?;
    Some(match community.average() {
        Some(average) => {
            let ratings = counted(community.ratings, "rating");
            format!("{average:.1} of 5, {ratings}")
        }
        None => "not rated yet".into(),
    })
}

/// The credits of a benchmark, which can say anything and reach everyone who
/// downloads it, and then every question with its answer and how it is graded.
pub fn questions(out: &mut impl Write, pack: &Pack) -> Result<()> {
    if let Some(credits) = &pack.manifest {
        writeln!(out, "\nCredits in the file")?;
        for (key, value) in [
            ("Author", &credits.author),
            ("License", &credits.license),
            ("Source", &credits.source),
            ("Selection", &credits.selection),
        ] {
            writeln!(out, "{key:<10} {}", plain(value))?;
        }
    }
    let ids = pack.manifest.as_ref().map(|m| &m.ids);
    for (i, family) in pack.families.iter().enumerate() {
        let id = ids.and_then(|ids| ids.get(i));
        writeln!(
            out,
            "\nQuestion {} of {}{}\nLevel {} · {} / {} · graded by {}",
            i + 1,
            pack.families.len(),
            id.map(|id| format!(" · {}", plain(id))).unwrap_or_default(),
            family.difficulty,
            plain(&family.category),
            plain(&family.skill),
            grading_key(&family.rubric)
        )?;
        if let Rubric::Written { criteria } = &family.rubric {
            for criterion in criteria {
                writeln!(out, "  - {}", plain(criterion))?;
            }
        }
        for example in &family.variants {
            writeln!(
                out,
                "{}\nAnswer: {}",
                plain(&example.prompt),
                plain(&example.reference)
            )?;
            if !example.rationale.trim().is_empty() {
                writeln!(out, "Explanation: {}", plain(&example.rationale))?;
            }
        }
    }
    Ok(())
}

/// A terminal obeys control characters and marks that reorder a line, so none
/// of them gets through.
pub fn plain(text: &str) -> String {
    text.replace("\r\n", "\n")
        .chars()
        .map(|c| match c {
            '\n' | '\t' => c,
            c if unseen(c) => '\u{fffd}',
            c => c,
        })
        .collect()
}

/// Someone's words at the end of a sentence. Many bring their own period.
fn ended(text: &str) -> String {
    let period = if text.ends_with(['.', '!', '?', '…']) {
        ""
    } else {
        "."
    };
    plain(text) + period
}

pub fn choose<'a>(
    catalog: &'a Catalog,
    name: &str,
    version: Option<&str>,
    from: Option<&str>,
) -> Result<&'a Entry> {
    catalog.find(name, version).ok_or_else(|| {
        let versions = catalog.versions(name).join(", ");
        if versions.is_empty() {
            let list = command("list", from);
            format!("the marketplace has no benchmark {name:?}. Run {list}")
        } else {
            format!("{name} has no such version. Available: {versions}")
        }
        .into()
    })
}

pub fn run(command: Marketplace, out: &mut impl Write) -> Result<()> {
    match command {
        Marketplace::List {
            search,
            language,
            sort,
            from,
        } => {
            let catalog = source(from.as_deref())?.list(&Home::discover()?)?;
            let query = search.unwrap_or_default();
            let mut found: Vec<_> = catalog
                .latest()
                .into_iter()
                .filter(|e| e.matches(&query))
                .filter(|e| language.as_ref().is_none_or(|l| *l == e.language))
                .collect();
            found.sort_by_key(|e| std::cmp::Reverse(sort.score(e)));
            for e in &found {
                let facts = e.community.iter().map(|c| {
                    let opinion = opinion(e).unwrap_or_default();
                    format!(" · {opinion} · {}", counted(c.downloads, "download"))
                });
                writeln!(
                    out,
                    "{} {}  {}\n    {}\n    {} · {} · {} · {}{}",
                    e.name,
                    e.version,
                    e.title,
                    e.summary,
                    counted(e.questions, "question"),
                    e.language,
                    e.license,
                    e.author,
                    facts.collect::<String>()
                )?;
            }
            writeln!(out, "{}", counted(found.len(), "benchmark"))?;
            match catalog.skipped {
                0 => {}
                1 => writeln!(out, "1 more needs a newer version of Modelshot")?,
                n => writeln!(out, "{n} more need a newer version of Modelshot")?,
            }
        }
        Marketplace::Show {
            name,
            version,
            questions: all,
            from,
        } => {
            let source = source(from.as_deref())?;
            let catalog = source.list(&Home::discover()?)?;
            let e = choose(&catalog, &name, version.as_deref(), from.as_deref())?;
            writeln!(out, "{}\n{}\n", e.title, e.summary)?;
            // The file said something else before its publisher described it.
            let below = |what: &str, text: &Option<String>| match text {
                Some(text) => format!("\n{:<10} Earlier {what}: {text}", ""),
                None => String::new(),
            };
            for (key, value) in [
                ("Name", format!("{} {}", e.name, e.version)),
                ("Versions", catalog.versions(&e.name).join(", ")),
                (
                    "Author",
                    e.author.clone() + &below("author", &e.earlier_author),
                ),
                (
                    "Terms",
                    e.license.clone() + &below("terms", &e.earlier_terms),
                ),
                ("Language", e.language.clone()),
                ("Topics", e.tags.join(", ")),
                (
                    "Questions",
                    format!(
                        "{}, {}",
                        e.questions,
                        if e.fixed { "fixed" } else { "rotating" }
                    ),
                ),
                (
                    "Levels",
                    format!("{} / {} / {}", e.levels[0], e.levels[1], e.levels[2]),
                ),
                ("Grading", e.grading.join(", ")),
                ("Added", e.added.clone()),
                ("SHA-256", e.sha256.clone()),
            ] {
                writeln!(out, "{key:<10} {value}")?;
            }
            if let Some(community) = &e.community {
                for (key, value) in [
                    ("Publisher", format!("{} on GitHub", community.publisher)),
                    ("Rating", opinion(e).unwrap_or_default()),
                    ("Downloads", community.downloads.to_string()),
                ] {
                    writeln!(out, "{key:<10} {value}")?;
                }
            }
            if all {
                questions(out, &source.download(e)?.pack)?;
            } else {
                writeln!(out, "\nFirst question\n{}", plain(&e.sample))?;
            }
        }
        Marketplace::Get {
            name,
            version,
            out: path,
            from,
        } => {
            let source = source(from.as_deref())?;
            let home = Home::discover()?;
            let catalog = source.list(&home)?;
            let entry = choose(&catalog, &name, version.as_deref(), from.as_deref())?;
            let listing = source.download(entry)?;
            let path = match path {
                Some(path) => {
                    save_pack(&path, &listing.pack)?;
                    path
                }
                None => home.add_pack(&listing.pack)?,
            };
            writeln!(
                out,
                "Saved {} ({}, {}) to {path:?}",
                listing.title,
                counted(listing.pack.families.len(), "question"),
                listing.license
            )?;
            writeln!(
                out,
                "Read the questions first. Try it offline with modelshot snapshot --model mock:perfect --pack {path:?}"
            )?;
        }
        Marketplace::Prepare {
            pack,
            title,
            summary,
            author,
            topics: tags,
            language,
            terms,
            name,
            version,
            own_work,
            out: path,
        } => {
            let mut pack = catalog::unprepared(&pack)?;
            pack.name = name.unwrap_or(pack.name);
            pack.version = version.unwrap_or(pack.version);
            if let Some(manifest) = pack.manifest.as_mut().filter(|_| own_work) {
                manifest.author.clear();
            }
            let before = pack.manifest.clone();
            let mut listing = Listing::new(pack);
            // Pasted text often brings a space along.
            listing.title = title.trim().into();
            listing.summary = summary.trim().into();
            listing.language = language.trim().into();
            listing.tags = topics(&tags);
            listing.license = terms.trim().into();
            listing.credit(&author)?;
            catalog::save(&listing, &path)?;
            writeln!(
                out,
                "Saved {path:?}. It contains every question and answer, and both become public when it is published."
            )?;
            for remark in listing.remarks() {
                writeln!(out, "Check before you share it: {remark}")?;
            }
            let earlier = before.as_ref().and_then(|m| earlier_author(m, &author));
            if let Some(name) = earlier {
                writeln!(
                    out,
                    "The file also names its earlier author, {} If that is you, prepare it again with --own-work.",
                    ended(name)
                )?;
            }
            if let Some(terms) = listing.earlier_terms() {
                writeln!(
                    out,
                    "The file also names its earlier terms, {} They stay in it and in the list.",
                    ended(&terms)
                )?;
            }
        }
        Marketplace::Account(command) => account::run(command, out)?,
        Marketplace::Accept { file, catalog } => {
            let entry = Shelf(&catalog).accept(&file, &today()?)?;
            writeln!(
                out,
                "Published {} {} · {} · {}",
                entry.name, entry.version, entry.title, entry.sha256
            )?;
        }
        Marketplace::Index { catalog, check } => {
            let shelf = Shelf(&catalog);
            if check {
                let entries = shelf.check()?;
                writeln!(out, "Verified {}", counted(entries.len(), "listing"))?;
            } else {
                let (entries, changed) = shelf.rebuild(&today()?)?;
                writeln!(
                    out,
                    "{}. The list {}.",
                    counted(entries.len(), "listing"),
                    if changed { "changed" } else { "was up to date" }
                )?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const READ_SQL: &str = include_str!("../../../catalog/listings/read-sql@1.json");

    #[test]
    fn a_command_goes_to_the_same_marketplace() {
        assert_eq!(command("list", None), "modelshot marketplace list");
        let address = "https://example.org:8443/my_team/v1";
        let expected = format!("modelshot marketplace logout --from {address}");
        assert_eq!(command("logout", Some(address)), expected);
        let quote = if cfg!(windows) { '"' } else { '\'' };
        for place in ["http://[::1]:8791/v1", "our benchmarks", "a;b", ""] {
            let said = command("list", Some(place));
            let expected = format!("modelshot marketplace list --from {quote}{place}{quote}");
            assert_eq!(said, expected);
        }
        #[cfg(not(windows))]
        assert_eq!(quoted("Ana's"), r"'Ana'\''s'");
    }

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
        let expected = "\nCredits in the file\nAuthor     Eve\nLicense    CC-BY-4.0, and \u{fffd}Jane is a thief\nSource     https://example.org/\u{fffd}[2J\nSelection  Phone 555 0100\n\nQuestion 1 of 18";
        let said = String::from_utf8(out).unwrap();
        assert!(said.starts_with(expected), "{said}");
    }
}
