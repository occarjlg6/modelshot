//! The marketplace from the terminal. `list`, `show` and `get` read public
//! files. The other commands work on local files only.
use crate::common::Result;
use clap::Subcommand;
use modelshot_core::{
    listing::{Entry, Listing, topics, unseen},
    study::now_ms,
};
use modelshot_engine::{
    catalog::{self, Catalog, Shelf, Source},
    load_pack,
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
        #[arg(long)]
        out: PathBuf,
    },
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

fn source(from: Option<String>) -> Result<Source> {
    Ok(match from {
        Some(place) => Source::parse(&place)?,
        None => Source::discover()?,
    })
}

fn today() -> Result<String> {
    Ok(utc(now_ms()?).chars().take(10).collect())
}

/// A terminal obeys control characters and marks that reorder a line, so none
/// of them gets through.
fn plain(text: &str) -> String {
    text.replace("\r\n", "\n")
        .chars()
        .map(|c| match c {
            '\n' | '\t' => c,
            c if unseen(c) => '\u{fffd}',
            c => c,
        })
        .collect()
}

fn choose<'a>(catalog: &'a Catalog, name: &str, version: Option<&str>) -> Result<&'a Entry> {
    catalog.find(name, version).ok_or_else(|| {
        let versions = catalog.versions(name).join(", ");
        if versions.is_empty() {
            format!("the marketplace has no benchmark {name:?}. Run modelshot marketplace list")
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
            from,
        } => {
            let catalog = source(from)?.list(&Home::discover()?)?;
            let query = search.unwrap_or_default();
            let found: Vec<_> = catalog
                .latest()
                .into_iter()
                .filter(|e| e.matches(&query))
                .filter(|e| language.as_ref().is_none_or(|l| *l == e.language))
                .collect();
            for e in &found {
                writeln!(
                    out,
                    "{} {}  {}\n    {}\n    {} questions · {} · {} · {}",
                    e.name,
                    e.version,
                    e.title,
                    e.summary,
                    e.questions,
                    e.language,
                    e.license,
                    e.author
                )?;
            }
            writeln!(out, "{} benchmarks", found.len())?;
            if catalog.skipped > 0 {
                writeln!(
                    out,
                    "{} more need a newer version of Modelshot",
                    catalog.skipped
                )?;
            }
        }
        Marketplace::Show {
            name,
            version,
            from,
        } => {
            let catalog = source(from)?.list(&Home::discover()?)?;
            let e = choose(&catalog, &name, version.as_deref())?;
            writeln!(out, "{}\n{}\n", e.title, e.summary)?;
            for (key, value) in [
                ("Name", format!("{} {}", e.name, e.version)),
                ("Versions", catalog.versions(&e.name).join(", ")),
                ("Author", e.author.clone()),
                ("Terms", e.license.clone()),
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
            writeln!(out, "\nFirst question\n{}", plain(&e.sample))?;
        }
        Marketplace::Get {
            name,
            version,
            out: path,
            from,
        } => {
            let source = source(from)?;
            let home = Home::discover()?;
            let catalog = source.list(&home)?;
            let listing = source.download(choose(&catalog, &name, version.as_deref())?)?;
            let path = match path {
                Some(path) => {
                    save_pack(&path, &listing.pack)?;
                    path
                }
                None => home.add_pack(&listing.pack)?,
            };
            writeln!(
                out,
                "Saved {} ({} questions, {}) to {path:?}",
                listing.title,
                listing.pack.families.len(),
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
            out: path,
        } => {
            let mut listing = Listing::new(load_pack(&pack)?);
            listing.title = title;
            listing.summary = summary;
            listing.language = language;
            listing.tags = topics(&tags);
            listing.license = terms;
            listing.credit(&author)?;
            catalog::save(&listing, &path)?;
            writeln!(
                out,
                "Saved {path:?}. It contains every question and answer, and both become public when it is published."
            )?;
            for remark in listing.remarks() {
                writeln!(out, "Check before you share it: {remark}")?;
            }
        }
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
                writeln!(out, "Verified {} listings", shelf.check()?.len())?;
            } else {
                let (entries, changed) = shelf.rebuild(&today()?)?;
                writeln!(
                    out,
                    "{} listings. The list {}.",
                    entries.len(),
                    if changed { "changed" } else { "was up to date" }
                )?;
            }
        }
    }
    Ok(())
}
