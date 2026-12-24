//! Models and groups of settings under a name, the same ones the app keeps.
use crate::{
    common::{Result, escaped, not_text, plain, study},
    options::{
        USUAL, contradiction, count, decimal, model_id, no_key, no_key_inside, provider, unset,
    },
};
use clap::{Args, Subcommand, ValueEnum};
use modelshot_core::{
    listing::unseen,
    study::{Model, Provider, read_bounded},
};
use modelshot_engine::{
    display::{counted, path as shown, settings, typed, typed_option},
    library, names,
    saved::{Profile, SavedModel},
    sendable,
    storage::Home,
};
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Subcommand)]
pub enum Saved {
    /// Keep the exact model IDs that you use, with a short name if you like
    Model {
        #[command(subcommand)]
        command: Models,
    },
    /// Keep groups of request settings under a name
    Profile {
        #[command(subcommand)]
        command: Profiles,
    },
    /// Put a saved.json that cannot be read aside and start with an empty list
    Reset,
}

impl Saved {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        let home = Home::discover()?;
        match self {
            Self::Model { command } => command.run(out, &home),
            Self::Profile { command } => command.run(out, &home),
            Self::Reset => reset(out, &home),
        }
    }
}

fn reset(out: &mut impl Write, home: &Home) -> Result<()> {
    if home.saved().is_ok() {
        return Err("your saved models and profiles can be read, so nothing was reset. Delete single ones with modelshot saved model delete or modelshot saved profile delete".into());
    }
    if let Some(path) = home.reset_saved()? {
        writeln!(out, "Kept the previous file at {}", shown(&path))?;
    }
    writeln!(out, "Your list of saved models and profiles is empty now.")?;
    Ok(())
}

/// Whether every shell reads this text between quotes as it is.
fn quotable(text: &str) -> bool {
    !text.chars().any(|c| "\"\\$`!%".contains(c) || hidden(c))
}

fn hidden(c: char) -> bool {
    c.is_control() || unseen(c)
}

#[derive(Subcommand)]
pub enum Models {
    /// List the saved models by provider
    List {
        /// Only the models of this provider
        #[arg(long, value_parser = provider)]
        provider: Option<Provider>,
        /// Print them as JSON
        #[arg(long)]
        json: bool,
    },
    /// Save a model. Nothing is asked of its provider
    Add(AddModel),
    /// Change what you give and leave the rest of a saved model alone
    Edit(EditModel),
    /// Delete a saved model. Snapshots stay as they are
    Delete {
        /// Its name, its ID, or PROVIDER:NAME
        #[arg(value_name = "NAME")]
        model: String,
    },
}

#[derive(Args)]
pub struct AddModel {
    /// ollama, compatible, openai, openrouter, anthropic or gemini. Needed unless you give --from
    #[arg(value_parser = provider, required_unless_present = "from")]
    provider: Option<Provider>,
    /// The exact ID of the model at that provider. Needed unless you give --from
    #[arg(required_unless_present = "from")]
    id: Option<String>,
    /// A short name of your own
    #[arg(long, value_name = "ALIAS")]
    name: Option<String>,
    /// Where your local server listens, when that is not its usual address
    #[arg(long, value_name = "URL")]
    endpoint: Option<String>,
    /// Save the model of this snapshot: a file, the start of an ID, latest or baseline
    #[arg(long, value_name = "SNAPSHOT", conflicts_with_all = ["provider", "id"])]
    from: Option<PathBuf>,
}

#[derive(Args)]
pub struct EditModel {
    /// Its name, its ID, or PROVIDER:NAME
    #[arg(value_name = "NAME")]
    model: String,
    /// The new short name
    #[arg(long, value_name = "ALIAS")]
    name: Option<String>,
    /// The new exact ID
    #[arg(long)]
    id: Option<String>,
    /// Where your local server listens now, or usual for its usual address
    #[arg(long, value_name = "URL")]
    endpoint: Option<String>,
    /// Take something away from the saved model. Repeat this for both
    #[arg(long, value_enum, value_name = "SETTING")]
    unset: Vec<ModelText>,
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ModelText {
    /// The short name
    Name,
    /// The address, so that the usual one counts again
    Endpoint,
}

/// The order of the providers in the lists of the app.
fn providers() -> impl Iterator<Item = Provider> {
    let local = [Provider::Ollama, Provider::Compatible, Provider::Manual];
    modelshot_engine::keys::HOSTED.into_iter().chain(local)
}

/// None of these texts may hold a key.
fn no_keys<const N: usize>(typed: [(&str, &Option<String>); N]) -> Result<()> {
    let mut typed = typed.into_iter();
    typed.try_for_each(|(what, text)| no_key(what, text.as_deref().unwrap_or_default()))
}

/// The usual address is the same as none, so a model is not saved twice.
fn address(provider: Provider, endpoint: Option<String>) -> Option<String> {
    let usual = [USUAL, names::usual_address(provider)];
    endpoint.filter(|at| !provider.local() || !usual.contains(&at.trim()))
}

/// A model with everything that tells it apart.
fn whole(model: &SavedModel) -> String {
    let mut parts = Vec::new();
    parts.extend(model.alias.as_deref().map(plain));
    parts.push(plain(&model.id));
    parts.extend(model.endpoint.as_deref().map(plain));
    parts.join(" · ")
}

impl Models {
    fn run(self, out: &mut impl Write, home: &Home) -> Result<()> {
        match self {
            Self::List { provider, json } => list_models(out, home, provider, json),
            Self::Add(args) => args.run(out, home),
            Self::Edit(args) => args.run(out, home),
            Self::Delete { model } => {
                let old = home.saved()?.find_model(&model)?.clone();
                home.change_saved(|saved| saved.change_model(&old, None))?;
                writeln!(
                    out,
                    "Deleted {} of {}. Add it again with\n  {}",
                    whole(&old),
                    names::provider(old.provider),
                    add_again(&old)
                )?;
                Ok(())
            }
        }
    }
}

fn list_models(
    out: &mut impl Write,
    home: &Home,
    only: Option<Provider>,
    json: bool,
) -> Result<()> {
    let saved = home.saved()?;
    let of = |provider| {
        saved
            .models()
            .iter()
            .filter(move |m| m.provider == provider)
    };
    let wanted: Vec<Provider> = providers()
        .filter(|p| only.is_none_or(|o| o == *p))
        .collect();
    let all: Vec<&SavedModel> = wanted.iter().flat_map(|p| of(*p)).collect();
    if json {
        writeln!(out, "{}", escaped(&serde_json::to_string_pretty(&all)?))?;
        return Ok(());
    }
    if all.is_empty() {
        let of = only.map(|p| format!(" of {}", names::provider(p)));
        writeln!(
            out,
            "No saved models{} yet. Save one with modelshot saved model add PROVIDER ID",
            of.unwrap_or_default()
        )?;
        return Ok(());
    }
    for provider in wanted.into_iter().filter(|p| of(*p).next().is_some()) {
        writeln!(out, "{}", names::provider(provider))?;
        for model in of(provider) {
            writeln!(out, "  {}", whole(model))?;
        }
    }
    writeln!(
        out,
        "\n{}. Ask one with modelshot snapshot --saved-model NAME",
        counted(all.len(), "saved model")
    )?;
    Ok(())
}

/// The command that saves this model as it was.
pub fn add_again(model: &SavedModel) -> String {
    let (first, last) = around(&model.id);
    let provider = model.provider.name();
    let mut text = format!("modelshot saved model add {provider}{first}");
    if let Some(alias) = &model.alias {
        text += &format!(" {}", typed_option("--name", alias));
    }
    if let Some(endpoint) = &model.endpoint {
        text += &format!(" --endpoint {}", typed(endpoint));
    }
    text + &last
}

/// What stands before the options of a command and what stands behind them. A
/// name that starts with a hyphen goes last, where it is no option.
fn around(name: &str) -> (String, String) {
    if name.starts_with('-') {
        (String::new(), format!(" -- {}", typed(name)))
    } else {
        (format!(" {}", typed(name)), String::new())
    }
}

impl AddModel {
    fn run(self, out: &mut impl Write, home: &Home) -> Result<()> {
        no_keys([
            ("the ID", &self.id),
            ("--name", &self.name),
            ("--endpoint", &self.endpoint),
        ])?;
        let (provider, id, recorded) = match (&self.from, self.provider, self.id) {
            (Some(path), ..) => {
                let asked = study(path)?.run().model.clone();
                (asked.provider, asked.requested, asked.endpoint)
            }
            (None, Some(provider), Some(id)) => (provider, id, None),
            _ => return Err("give a provider and the ID of a model".into()),
        };
        let model = SavedModel {
            alias: self.name,
            endpoint: address(provider, self.endpoint.or(recorded)),
            ..SavedModel::new(provider, &id)
        };
        let before = home.saved()?;
        let known = before.models().iter().find(|m| m.same(&model));
        let saved = home.save_model(model.clone())?;
        // As it is kept, which can differ from what was typed by its spaces.
        let kept = saved.models().iter().find(|m| m.same(&model));
        let kept = kept.unwrap_or(&model);
        let says = match known {
            None => "Saved",
            Some(known) if known == kept => "Already saved",
            Some(_) => "Saved under its new name",
        };
        writeln!(
            out,
            "{says} · {} · {}\nAsk it with modelshot snapshot {}",
            names::provider(provider),
            whole(kept),
            typed_option("--saved-model", &saved.name_of(kept))
        )?;
        Ok(())
    }
}

impl EditModel {
    fn run(self, out: &mut impl Write, home: &Home) -> Result<()> {
        no_keys([
            ("--id", &self.id),
            ("--name", &self.name),
            ("--endpoint", &self.endpoint),
        ])?;
        let before = home.saved()?;
        let old = before.find_model(&self.model)?.clone();
        let mut new = old.clone();
        for text in &self.unset {
            match text {
                ModelText::Name if self.name.is_some() => {
                    return Err(contradiction("--unset name", "--name").into());
                }
                ModelText::Endpoint if self.endpoint.is_some() => {
                    return Err(contradiction("--unset endpoint", "--endpoint").into());
                }
                ModelText::Name => new.alias = None,
                ModelText::Endpoint => new.endpoint = None,
            }
        }
        new.alias = self.name.or(new.alias);
        new.id = self.id.unwrap_or(new.id);
        if self.endpoint.is_some() {
            new.endpoint = address(new.provider, self.endpoint);
        }
        if new == old {
            return Err(format!(
                "nothing would change in {}. Give it another --name, --id or --endpoint, or take one away with --unset",
                typed(old.name())
            )
            .into());
        }
        let saved = home.change_saved(|saved| saved.change_model(&old, Some(new)))?;
        // As it is kept, without the spaces that were typed around it.
        let now = saved.models().iter().find(|m| !before.models().contains(m));
        let now = now.unwrap_or(&old);
        writeln!(
            out,
            "Changed {}\nto {} of {}",
            whole(&old),
            whole(now),
            names::provider(now.provider)
        )?;
        Ok(())
    }
}

#[derive(Subcommand)]
pub enum Profiles {
    /// List the saved profiles and what each one sets
    List {
        /// Print them as JSON
        #[arg(long)]
        json: bool,
    },
    /// Show a profile, or what a run with it would ask of a model
    Show(ShowProfile),
    /// Save settings under a name. What you leave out keeps its default
    Add(AddProfile),
    /// Change what you give and leave the rest of a profile alone
    Edit(EditProfile),
    /// Save a second profile with the same settings
    Copy {
        /// The profile to copy
        #[arg(value_name = "NAME")]
        profile: String,
        /// The name of the copy, chosen for you if omitted
        #[arg(value_name = "NEW")]
        name: Option<String>,
    },
    /// Delete a profile. Snapshots stay as they are
    Delete {
        /// The profile to delete
        #[arg(value_name = "NAME")]
        profile: String,
    },
}

/// The settings that a profile can hold, under the names that a run uses.
#[derive(Args)]
pub struct Settings {
    /// How freely the model chooses its words, 0 to 2. Not every model takes it
    #[arg(long, value_parser = decimal::<f64>, value_name = "NUMBER")]
    temperature: Option<f64>,
    /// Choose only among the likeliest words that add up to this share, 0 to 1
    #[arg(long, value_parser = decimal::<f64>, value_name = "NUMBER")]
    top_p: Option<f64>,
    /// How much the model should reason: none, minimal, low, medium, high or xhigh. Ollama and
    /// Anthropic take only none
    #[arg(long, value_name = "LEVEL")]
    reasoning_effort: Option<String>,
    /// The most tokens one answer may use, 1 to 32768
    #[arg(long, value_parser = count::<u32>, value_name = "NUMBER")]
    max_output_tokens: Option<u32>,
    /// How long to wait for one answer, 1 to 900
    #[arg(long, value_parser = count::<u32>, value_name = "SECONDS")]
    timeout_seconds: Option<u32>,
    /// How often to repeat a request that failed for a passing reason, 0 to 3
    #[arg(long, value_name = "NUMBER")]
    retries: Option<u8>,
    /// The most requests of one run, retries included
    #[arg(long, value_parser = count::<u32>, value_name = "NUMBER")]
    max_requests: Option<u32>,
    /// The system prompt: a text that is sent before every question. An empty one sends none
    #[arg(long, value_name = "TEXT")]
    system: Option<String>,
    /// Read the system prompt from a UTF-8 file of up to 16 KiB
    #[arg(long, value_name = "FILE", conflicts_with = "system")]
    system_file: Option<PathBuf>,
}

impl Settings {
    /// Put what was given in the place of what the profile has.
    fn put(self, profile: &mut Profile) -> Result<()> {
        no_keys([
            ("--system", &self.system),
            ("--reasoning-effort", &self.reasoning_effort),
        ])?;
        let system = match &self.system_file {
            Some(file) => Some(prompt(file)?),
            None => self.system,
        };
        let p = profile;
        p.temperature = self.temperature.or(p.temperature);
        p.top_p = self.top_p.or(p.top_p);
        p.reasoning_effort = self.reasoning_effort.or(p.reasoning_effort.take());
        p.max_output_tokens = self.max_output_tokens.or(p.max_output_tokens);
        p.timeout_seconds = self.timeout_seconds.or(p.timeout_seconds);
        p.retries = self.retries.or(p.retries);
        p.max_requests = self.max_requests.or(p.max_requests);
        p.system_prompt = system.or(p.system_prompt.take());
        Ok(())
    }
}

fn prompt(file: &Path) -> Result<String> {
    let bytes = read_bounded(file, 16 * 1024).map_err(|_| {
        format!(
            "cannot read --system-file {}. Give a file of up to 16 KiB",
            shown(file)
        )
    })?;
    let text = library::exact(bytes).ok_or_else(|| not_text(&shown(file)))?;
    no_key_inside("the text of --system-file", &text)?;
    Ok(text)
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Setting {
    /// The provider decides
    Temperature,
    /// The provider decides
    TopP,
    /// The provider decides
    ReasoningEffort,
    /// 4,096 tokens for each answer
    MaxOutputTokens,
    /// 90 seconds for each answer
    TimeoutSeconds,
    /// No request is repeated
    Retries,
    /// No limit
    MaxRequests,
    /// The profile brings no system prompt
    System,
}

impl Setting {
    fn unset(self, profile: &mut Profile) {
        match self {
            Self::Temperature => profile.temperature = None,
            Self::TopP => profile.top_p = None,
            Self::ReasoningEffort => profile.reasoning_effort = None,
            Self::MaxOutputTokens => profile.max_output_tokens = None,
            Self::TimeoutSeconds => profile.timeout_seconds = None,
            Self::Retries => profile.retries = None,
            Self::MaxRequests => profile.max_requests = None,
            Self::System => profile.system_prompt = None,
        }
    }
}

#[derive(Args)]
pub struct ShowProfile {
    /// The profile to show
    #[arg(value_name = "NAME")]
    profile: String,
    /// Show what a run would ask of this provider
    #[arg(long, value_parser = provider, requires = "model")]
    provider: Option<Provider>,
    /// The ID of the model to ask
    #[arg(long, value_name = "ID", requires = "provider")]
    model: Option<String>,
    /// Show what a run would ask of this saved model
    #[arg(long, value_name = "NAME", conflicts_with_all = ["provider", "model"])]
    saved_model: Option<String>,
}

#[derive(Args)]
pub struct AddProfile {
    /// The name of the new profile
    name: String,
    /// Start with the settings of this snapshot: a file, the start of an ID, latest or baseline
    #[arg(long, value_name = "SNAPSHOT")]
    from: Option<PathBuf>,
    /// Keep the system prompt of that snapshot too. Every run with this profile sends it
    #[arg(long, requires = "from")]
    with_system_prompt: bool,
    #[command(flatten)]
    settings: Settings,
}

#[derive(Args)]
pub struct EditProfile {
    /// The profile to change
    #[arg(value_name = "NAME")]
    profile: String,
    /// The new name
    #[arg(long, value_name = "NEW")]
    name: Option<String>,
    /// Let a setting go back to its default. Repeat this for several
    #[arg(long, value_enum, value_name = "SETTING")]
    unset: Vec<Setting>,
    #[command(flatten)]
    settings: Settings,
}

impl Profiles {
    fn run(self, out: &mut impl Write, home: &Home) -> Result<()> {
        match self {
            Self::List { json } => list_profiles(out, home, json),
            Self::Show(args) => args.run(out, home),
            Self::Add(args) => args.run(out, home),
            Self::Edit(args) => args.run(out, home),
            Self::Copy { profile, name } => {
                no_keys([("the new name", &name)])?;
                let saved = home.saved()?;
                let old = saved.find_profile(&profile)?;
                let name = name.unwrap_or_else(|| saved.copy_name(&old.name, "copy"));
                add(
                    out,
                    home,
                    Profile {
                        name,
                        ..old.clone()
                    },
                )
            }
            Self::Delete { profile } => {
                let old = home.saved()?.find_profile(&profile)?.clone();
                home.change_saved(|saved| saved.change_profile(&old, None))?;
                writeln!(out, "Deleted {}", line(&old))?;
                restore(out, &old)
            }
        }
    }
}

fn line(profile: &Profile) -> String {
    format!("{} · {}", plain(&profile.name), profile.summary())
}

fn list_profiles(out: &mut impl Write, home: &Home, json: bool) -> Result<()> {
    let saved = home.saved()?;
    let all = saved.profiles();
    if json {
        writeln!(out, "{}", escaped(&serde_json::to_string_pretty(all)?))?;
        return Ok(());
    }
    if all.is_empty() {
        writeln!(
            out,
            "No saved profiles yet. Save one with modelshot saved profile add NAME --temperature 0.2"
        )?;
        return Ok(());
    }
    for profile in all {
        writeln!(out, "{}", line(profile))?;
    }
    writeln!(
        out,
        "\n{}. Use one with modelshot snapshot --saved-profile NAME",
        counted(all.len(), "saved profile")
    )?;
    Ok(())
}

fn add(out: &mut impl Write, home: &Home, profile: Profile) -> Result<()> {
    let saved = home.change_saved(|saved| {
        saved.add_profile(profile);
        Ok(())
    })?;
    if let Some(kept) = saved.profiles().last() {
        // A simulation takes no settings, so the command would be refused.
        let simulated = home.settings().is_ok_and(|p| p.provider == Provider::Mock);
        writeln!(
            out,
            "Saved {}\nUse it with modelshot snapshot {}{}",
            line(kept),
            typed_option("--saved-profile", &kept.name),
            if simulated {
                " --provider PROVIDER --model ID"
            } else {
                ""
            }
        )?;
    }
    Ok(())
}

/// How to save a deleted profile again. A terminal has no undo.
fn restore(out: &mut impl Write, profile: &Profile) -> Result<()> {
    let (first, last) = around(&profile.name);
    let mut text = format!("modelshot saved profile add{first}");
    let mut option = |name: &str, value: Option<String>| {
        if let Some(value) = value {
            text += &format!(" --{name} {value}");
        }
    };
    option("temperature", profile.temperature.map(|n| n.to_string()));
    option("top-p", profile.top_p.map(|n| n.to_string()));
    option("reasoning-effort", profile.reasoning_effort.clone());
    option(
        "max-output-tokens",
        profile.max_output_tokens.map(|n| n.to_string()),
    );
    option(
        "timeout-seconds",
        profile.timeout_seconds.map(|n| n.to_string()),
    );
    option("retries", profile.retries.map(|n| n.to_string()));
    option("max-requests", profile.max_requests.map(|n| n.to_string()));
    // One line of plain words fits behind the option. Anything else goes
    // through a file, because every shell reads the signs in it differently.
    let prompt = profile.system_prompt.as_deref();
    let short = prompt.filter(|p| quotable(p));
    if prompt.is_some() && short.is_none() {
        option("system-file", Some("FILE".into()));
    }
    if let Some(prompt) = short {
        text += &format!(" {}", typed_option("--system", prompt));
    }
    writeln!(out, "Add it again with\n  {text}{last}")?;
    if let Some(prompt) = prompt.filter(|_| short.is_none()) {
        writeln!(
            out,
            "Put its system prompt into FILE first. It was\n{}",
            plain(prompt.trim_end())
        )?;
    }
    Ok(())
}

impl AddProfile {
    fn run(self, out: &mut impl Write, home: &Home) -> Result<()> {
        no_key("the name", &self.name)?;
        let mut profile = Profile {
            name: self.name.clone(),
            ..Profile::default()
        };
        let mut left_out = Vec::new();
        if let Some(path) = &self.from {
            let record = study(path)?;
            let asked = &record.run().model;
            if !asked.provider.remote() && !asked.provider.local() {
                return Err(format!(
                    "{} sends no requests, so this snapshot has no settings to save",
                    names::provider(asked.provider)
                )
                .into());
            }
            profile = Profile::of(&self.name, asked);
            if self.with_system_prompt {
                profile.system_prompt.clone_from(&asked.system_prompt);
            } else if asked.system_prompt.is_some() && self.settings.system_is_open() {
                left_out.push("The system prompt of this snapshot stays out. Add --with-system-prompt to keep it too.".to_owned());
            }
            if let Some(usd) = asked.stop_at_usd {
                left_out.push(format!(
                    "A profile holds no spending limit, so the stop at USD {usd} stays out."
                ));
            }
        }
        self.settings.put(&mut profile)?;
        add(out, home, profile)?;
        for note in left_out {
            writeln!(out, "{note}")?;
        }
        Ok(())
    }
}

impl Settings {
    fn system_is_open(&self) -> bool {
        self.system.is_none() && self.system_file.is_none()
    }

    /// The option that gives this setting a value, when it was typed.
    fn typed(&self, setting: Setting) -> Option<&'static str> {
        let (typed, option) = match setting {
            Setting::Temperature => (self.temperature.is_some(), "--temperature"),
            Setting::TopP => (self.top_p.is_some(), "--top-p"),
            Setting::ReasoningEffort => (self.reasoning_effort.is_some(), "--reasoning-effort"),
            Setting::MaxOutputTokens => (self.max_output_tokens.is_some(), "--max-output-tokens"),
            Setting::TimeoutSeconds => (self.timeout_seconds.is_some(), "--timeout-seconds"),
            Setting::Retries => (self.retries.is_some(), "--retries"),
            Setting::MaxRequests => (self.max_requests.is_some(), "--max-requests"),
            Setting::System if self.system_file.is_some() => (true, "--system-file"),
            Setting::System => (self.system.is_some(), "--system"),
        };
        typed.then_some(option)
    }
}

impl EditProfile {
    fn run(self, out: &mut impl Write, home: &Home) -> Result<()> {
        no_keys([("--name", &self.name)])?;
        let old = home.saved()?.find_profile(&self.profile)?.clone();
        let mut new = old.clone();
        for setting in &self.unset {
            if let Some(option) = self.settings.typed(*setting) {
                return Err(contradiction(&unset(option), option).into());
            }
            setting.unset(&mut new);
        }
        self.settings.put(&mut new)?;
        new.name = self.name.unwrap_or(new.name);
        if new == old {
            return Err(format!(
                "nothing would change in {}. Give another value, such as --temperature 0.2, or take one away with --unset temperature",
                typed(&old.name)
            )
            .into());
        }
        let name = new.name.clone();
        let saved = home.change_saved(|saved| saved.change_profile(&old, Some(new)))?;
        let now = saved.find_profile(&name)?;
        writeln!(out, "Changed {}\nto {}", line(&old), line(now))?;
        Ok(())
    }
}

impl ShowProfile {
    fn run(self, out: &mut impl Write, home: &Home) -> Result<()> {
        let saved = home.saved()?;
        let profile = saved.find_profile(&self.profile)?;
        let model = match (&self.saved_model, self.provider, self.model) {
            (Some(name), ..) => {
                let known = saved.find_model(name)?;
                let mut model = Model::new(known.provider, known.id.clone());
                model.endpoint.clone_from(&known.endpoint);
                Some(model)
            }
            (None, Some(provider), Some(id)) => {
                Some(Model::new(provider, model_id("--model", &id)?.into()))
            }
            _ => None,
        };
        writeln!(out, "{}", line(profile))?;
        let Some(model) = model else {
            if let Some(prompt) = &profile.system_prompt {
                writeln!(out, "System prompt\n{}", plain(prompt.trim_end()))?;
            }
            return Ok(());
        };
        preview(out, profile, &model)
    }
}

/// What a run with this profile would ask for. Nothing is sent.
fn preview(out: &mut impl Write, profile: &Profile, model: &Model) -> Result<()> {
    let name = names::provider(model.provider);
    if !model.provider.remote() && !model.provider.local() {
        writeln!(
            out,
            "{name} sends no requests, so a profile changes nothing there."
        )?;
        return Ok(());
    }
    let applied = profile.apply(model);
    writeln!(out, "A run with it asks {name} for")?;
    for row in settings(&applied.model) {
        writeln!(out, "  {row}")?;
    }
    if !applied.unsupported.is_empty() {
        let names = applied.unsupported.join(", ");
        writeln!(
            out,
            "{name} does not take the {names} of this profile, so it is left out."
        )?;
    }
    if let Err(why) = sendable(&applied.model) {
        writeln!(
            out,
            "Such a run is refused. {}",
            names::sentence(&why.to_string())
        )?;
    }
    Ok(())
}
