//! Preparing this computer: the data folder, the defaults, the offline
//! example, the sandbox and the manual.
use crate::{
    common::{Result, escaped, preflight_output, study},
    legacy,
    options::{mock_profile, model_id, preset, provider},
    render,
    wrap::wrapped,
};
use clap::{Args, ValueEnum};
use modelshot_core::{
    bench::Preset,
    study::{self, Provider},
};
use modelshot_engine::{
    display::{path as shown, typed_option, typed_path},
    model_list::askable,
    sandbox as docker,
    storage::Home,
};
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};

pub fn init(out: &mut impl Write) -> Result<()> {
    let home = Home::discover()?;
    home.init()?;
    Paths { only: None }.run(out)?;
    home.settings()?;
    if home.history(false)?.entries.is_empty() {
        writeln!(
            out,
            "\nWhat to do first:\n  modelshot demo      compares a simulated pair, without a network or a key\n  modelshot snapshot  asks the questions and saves the answers\n  modelshot manual    explains everything"
        )?;
    }
    Ok(())
}

#[derive(Args)]
pub struct Paths {
    /// Print one path and nothing else, for scripts
    #[arg(long, value_name = "NAME")]
    only: Option<Place>,
}

#[derive(Clone, Copy, PartialEq, ValueEnum)]
enum Place {
    /// The data folder, which holds all the others
    Data,
    /// The file with your defaults
    Preferences,
    /// The folder of your snapshots
    Snapshots,
    /// The file that makes the history fast. It can be deleted
    Index,
    /// The folder of your benchmarks
    Benchmarks,
    /// The file with your saved models and profiles
    Saved,
    /// The folder of your reports
    Exports,
}

impl Paths {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        let home = Home::discover()?;
        for (place, name, path) in [
            (Place::Data, "Personal data", home.0.clone()),
            (Place::Preferences, "Preferences", home.preferences_path()),
            (Place::Snapshots, "Snapshots", home.snapshots()),
            (Place::Index, "History index", home.index_path()),
            (Place::Benchmarks, "Benchmarks", home.0.join("benchmarks")),
            (Place::Saved, "Saved models and settings", home.saved_path()),
            (Place::Exports, "Reports", home.0.join("exports")),
        ] {
            match &self.only {
                Some(only) if *only == place => writeln!(out, "{}", path.display())?,
                Some(_) => {}
                None => writeln!(out, "{name}: {}", shown(&path))?,
            }
        }
        Ok(())
    }
}

#[derive(Args)]
pub struct Config {
    /// Put the old file aside and go back to the offline defaults
    #[arg(long, exclusive = true)]
    reset: bool,
    /// Ask this provider unless a command names another
    #[arg(long, value_parser = provider)]
    provider: Option<Provider>,
    /// Ask this model unless a command names another. It takes the exact ID
    #[arg(long)]
    model: Option<String>,
    /// Take the provider, the ID and the address of a model you saved, by its name or ID
    #[arg(long, value_name = "NAME", conflicts_with_all = ["provider", "model", "endpoint"])]
    saved_model: Option<String>,
    /// Where Ollama or your local server listens, or usual for its usual address
    #[arg(long, value_name = "URL")]
    endpoint: Option<String>,
    /// How many built-in questions: quick has 12, standard 50 and thorough 100
    #[arg(long, value_parser = preset, value_name = "SIZE")]
    preset: Option<Preset>,
    /// Attempts per question, 1 to 10
    #[arg(long, value_name = "NUMBER")]
    repeats: Option<u8>,
    /// The most tokens one answer may use, 1 to 32768
    #[arg(long, value_name = "NUMBER")]
    max_output_tokens: Option<u32>,
    /// Whether to add the Rust programs: true or false
    #[arg(long, value_name = "BOOL")]
    code: Option<bool>,
    /// Whether to add the open questions that a person grades: true or false
    #[arg(long, value_name = "BOOL")]
    writing: Option<bool>,
    /// Whether to add the repair of a small repository: true or false
    #[arg(long, value_name = "BOOL")]
    repository: Option<bool>,
}

impl Config {
    /// Whether anything is asked for but to see the settings.
    fn changes(&self) -> bool {
        let Self {
            reset,
            provider,
            model,
            saved_model,
            endpoint,
            preset,
            repeats,
            max_output_tokens,
            code,
            writing,
            repository,
        } = self;
        *reset
            || provider.is_some()
            || model.is_some()
            || saved_model.is_some()
            || endpoint.is_some()
            || preset.is_some()
            || repeats.is_some()
            || max_output_tokens.is_some()
            || code.is_some()
            || writing.is_some()
            || repository.is_some()
    }

    pub fn run(mut self, out: &mut impl Write) -> Result<()> {
        let home = Home::discover()?;
        // Two changes at the same time are both kept. To see the settings
        // writes nothing, so it also works where nothing can be written.
        let _held = self.changes().then(|| home.lock()).transpose()?;
        if self.reset
            && let Some(path) = home.reset_settings()?
        {
            writeln!(out, "Kept previous preferences at {}", shown(&path))?;
        }
        let before = home.settings()?;
        let mut prefs = before.clone();
        if let Some(name) = &self.saved_model {
            let saved = home.saved()?;
            let model = saved.find_model(model_id("--saved-model", name)?)?;
            // The entry says where its server is, also when it is the usual place.
            let address = model.endpoint.clone().unwrap_or_else(|| "usual".into());
            self.provider = Some(model.provider);
            self.model = Some(model.id.clone());
            self.endpoint = model.provider.local().then_some(address);
        } else if let Some(model) = &self.model {
            tell_short_name(&home, model);
        }
        let asked = self.model.as_deref();
        let asked = asked.map(|m| model_id("--model", m)).transpose()?;
        // Accept the same spelling as snapshot and recheck.
        let profile = asked.and_then(mock_profile);
        let (provider, model) = match (self.provider, profile.map(str::to_owned)) {
            (None | Some(Provider::Mock), Some(name)) => (Some(Provider::Mock), Some(name)),
            _ => (self.provider, asked.map(str::to_owned)),
        };
        if provider == Some(Provider::Manual) {
            return Err("manual answers come from prepare and import, so manual cannot be a default provider".into());
        }
        if provider.is_some_and(|p| p != prefs.provider) {
            if model.is_none() {
                return Err("supply --model when changing the default provider".into());
            }
            prefs.desktop_endpoint = None;
        }
        prefs.provider = provider.unwrap_or(prefs.provider);
        prefs.model = model.unwrap_or(prefs.model);
        if prefs.provider != Provider::Mock && !askable(prefs.provider, &prefs.model) {
            return Err(modelshot_engine::Error::InvalidModel.into());
        }
        if let Some(address) = self.endpoint {
            if !prefs.provider.local() {
                return Err(
                    "--endpoint is for ollama and compatible, the servers on this computer".into(),
                );
            }
            prefs.desktop_endpoint = (address != "usual").then_some(address);
        }
        prefs.preset = self.preset.unwrap_or(prefs.preset);
        prefs.repeats = self.repeats.unwrap_or(prefs.repeats);
        prefs.max_output_tokens = self.max_output_tokens.unwrap_or(prefs.max_output_tokens);
        prefs.desktop_code = self.code.unwrap_or(prefs.desktop_code);
        prefs.desktop_writing = self.writing.unwrap_or(prefs.desktop_writing);
        prefs.desktop_repository = self.repository.unwrap_or(prefs.desktop_repository);
        if serde_json::to_string(&prefs)? != serde_json::to_string(&before)? {
            home.save_settings(&prefs)?;
        }
        writeln!(
            out,
            "{}\n{}",
            shown(&home.preferences_path()),
            escaped(&serde_json::to_string_pretty(&prefs)?)
        )?;
        Ok(())
    }
}

/// A provider would be asked for a model of that name. The settings go to
/// standard output, so this does not.
fn tell_short_name(home: &Home, id: &str) {
    let Ok(saved) = home.saved() else {
        return;
    };
    let id = id.trim();
    let same = |alias: &str| alias.to_lowercase() == id.to_lowercase();
    let mut models = saved.models().iter();
    let named = models.find(|m| m.alias.as_deref().is_some_and(same));
    if let Some(model) = named.filter(|_| saved.models().iter().all(|m| m.id != id)) {
        let _ = writeln!(
            io::stderr(),
            "modelshot: {id:?} is the short name of a model you saved, and --model takes the exact ID. To use the saved one, run modelshot config {}",
            typed_option("--saved-model", &saved.name_of(model))
        );
    }
}

#[derive(Args)]
pub struct Demo {
    /// Make the example of the first version, with three questions
    #[arg(long)]
    legacy: bool,
    /// The number that decides the questions
    #[arg(long, default_value_t = 42, value_name = "NUMBER")]
    seed: u64,
    /// New folder for the pair (default: one named by the time, inside modelshot-runs)
    #[arg(long, value_name = "FOLDER")]
    out: Option<PathBuf>,
}

impl Demo {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        let seed = self.seed;
        if self.legacy {
            return legacy::demo_pair(out, seed, self.out);
        }
        let (a, b) = modelshot_engine::example(seed)?;
        let dir = self.out.unwrap_or_else(|| {
            Path::new("modelshot-runs").join(format!(
                "{}-{}",
                a.run().created_ms,
                std::process::id()
            ))
        });
        modelshot_engine::storage::new_private_directory(&dir)?;
        let first = dir.join("baseline.modelshot");
        let last = dir.join("latest.modelshot");
        a.save(&first)?;
        b.save(&last)?;
        let (a, b) = (study(&first)?, study(&last)?);
        writeln!(
            out,
            "SIMULATED offline demo · no API charges\nSaved {}\nSaved {}",
            shown(&first),
            shown(&last)
        )?;
        let (first, last) = (typed_path(&first), typed_path(&last));
        writeln!(
            out,
            "Reproduced all {} baseline questions independently with seed {seed}.",
            a.run().plan.tasks.len()
        )?;
        render::demo(out, &a, &b)?;
        writeln!(
            out,
            "\nInspect all evidence with modelshot inspect {last}\nRepeat the baseline with modelshot recheck {first}\nSee statistics with modelshot compare {first} {last}"
        )?;
        Ok(())
    }
}

pub fn sandbox(out: &mut impl Write) -> Result<()> {
    writeln!(out, "Required image: {}", docker::IMAGE)?;
    if let Some(why) = docker::Sandbox::detect(true).unready() {
        return Err(format!("no Rust program can run here. {why}").into());
    }
    writeln!(
        out,
        "Docker is ready. Its limits are checked again inside each container, before anything is compiled."
    )?;
    Ok(())
}

#[derive(Args)]
pub struct Manual {
    /// Name of a section or a chapter, or words to look for (default: the contents)
    #[arg(conflicts_with = "out")]
    topic: Vec<String>,
    /// List the sections with these words, even if one has them as its name
    #[arg(long, requires = "topic")]
    search: bool,
    /// Print the whole manual
    #[arg(long, conflicts_with_all = ["topic", "out"])]
    all: bool,
    /// New PDF file with the whole manual. Its name ends in .pdf
    #[arg(long, value_name = "FILE")]
    out: Option<PathBuf>,
}

impl Manual {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        let Some(path) = self.out else {
            return read_manual(out, self.topic.join(" ").trim(), self.search, self.all);
        };
        if !path
            .extension()
            .is_some_and(|ending| ending.eq_ignore_ascii_case("pdf"))
        {
            return Err("the manual is saved as a PDF file, so its name has to end in .pdf. Use a name such as manual.pdf".into());
        }
        preflight_output(Some(&path))?;
        let pdf = modelshot_guide::pdf(modelshot_guide::manual(), env!("CARGO_PKG_VERSION"));
        study::write_new(&path, &pdf).map_err(|e| match e {
            study::Error::Io(e) => {
                format!("could not save the manual to {}. {e}", shown(&path)).into()
            }
            e => Box::<dyn std::error::Error>::from(e),
        })?;
        writeln!(out, "Saved {}", shown(&path))?;
        Ok(())
    }
}

/// The manual in a terminal: its contents, one section, what matches or all.
fn read_manual(out: &mut impl Write, topic: &str, search: bool, all: bool) -> Result<()> {
    let text = modelshot_guide::manual();
    // A person reads lines as wide as a page, a program whole paragraphs.
    let width = io::stdout().is_terminal().then_some(78);
    let mut show = |text: String| match width {
        Some(width) => writeln!(out, "{}", wrapped(&text, width)),
        None => writeln!(out, "{text}"),
    };
    if all {
        for chapter in &text.chapters {
            show(chapter.whole())?;
        }
        return Ok(());
    }
    if topic.is_empty() {
        writeln!(out, "{}", text.title)?;
        for chapter in &text.chapters {
            writeln!(out, "\n{}", chapter.title)?;
            for section in &chapter.sections {
                writeln!(out, "  {}", section.title)?;
            }
        }
        writeln!(out, "\nRead one with modelshot manual NAME")?;
        return Ok(());
    }
    let named = text.find(&modelshot_guide::address(topic));
    let hits = text.search(topic);
    // One match needs no choice.
    let only = hits.first().filter(|_| hits.len() == 1).map(|h| h.place);
    if let Some(place) = named.or(only).filter(|_| !search) {
        let chapter = &text.chapters[place.chapter];
        let section = text.section(place);
        show(section.map_or_else(|| chapter.printed(), |s| s.printed()))?;
        return Ok(());
    }
    if hits.is_empty() {
        return Err(format!("nothing in the manual matches {topic:?}").into());
    }
    for hit in &hits {
        if let Some(section) = text.section(hit.place) {
            let chapter = &text.chapters[hit.place.chapter].title;
            show(format!("{} ({chapter})\n  {}", section.title, hit.excerpt))?;
        }
    }
    Ok(())
}
