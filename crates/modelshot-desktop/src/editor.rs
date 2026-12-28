use crate::icons::{self, Icon};
use crate::{
    Result,
    connect::Connections,
    help::{self, Explained, Topic},
    library,
    steps::{Sheet, Step},
    style::*,
    widgets::*,
};
use eframe::egui::{self, Ui};
use modelshot_core::{
    bench::{Plan, Preset, Settings},
    study::{Model, Provider, Record, now_ms},
};
/// What the forms call these things, the same in the terminal.
pub use modelshot_engine::names::{usual_address, version as version_name};
use modelshot_engine::{
    ensure_private, example,
    library::Saved,
    names,
    saved::{Applied, Profile, SavedModel},
    storage::{Entry, Preferences},
};
use modelshot_lang::{figure, mark, name, plural, same, say, sentence, t};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{borrow::Cow, collections::BTreeMap};

/// A name of the engine in the language of the moment. It has no parts that
/// change, so the text is always one that exists already.
fn said(english: &str) -> &str {
    match name(english) {
        Cow::Borrowed(said) => said,
        Cow::Owned(_) => english,
    }
}

pub fn provider_label(provider: Provider) -> &'static str {
    said(names::provider(provider))
}

pub fn profile_label(name: &str) -> &str {
    said(names::simulation(name))
}

/// What was typed for one provider. It comes back with that provider.
struct Typed {
    name: String,
    endpoint: String,
    system: String,
}

pub struct Editor {
    pub provider: Provider,
    /// Somebody chose that provider. A form that nobody touched has none.
    pub chosen: bool,
    /// Which part of the form for a new check is on the screen.
    pub step: Step,
    /// The questions typed into that form, and whether they are the ones to
    /// ask. Otherwise the settings below say what is asked.
    pub sheet: Sheet,
    pub table: bool,
    /// The review of a repeated check was opened at once, without its form.
    pub straight: bool,
    /// The form was opened to ask another model the same questions.
    pub other: bool,
    pub name: String,
    pub settings: Settings,
    pub repeats: u8,
    pub seed: String,
    preview: Option<(String, Option<String>, Plan)>,
    pub paired: bool,
    /// Tells it from every other form that was paired.
    pub number: usize,
    pub execute: bool,
    pub consent: bool,
    pub system: String,
    pub endpoint: String,
    pub max_output: u32,
    pub temperature: String,
    pub top_p: String,
    effort: String,
    max_requests: String,
    pub stop_at: String,
    /// The spending stop as the baseline recorded it.
    inherited: String,
    retries: u8,
    timeout: u32,
    /// The profile chosen last. The fields above may have changed since.
    pub profile: Option<Profile>,
    /// The request before that choice, to tell which limits it raised.
    before: Option<Model>,
    /// The prompt that the profile's own one took the place of.
    replaced: Option<String>,
    /// Whether the fields followed the profile when a provider that sends
    /// something was last chosen. A simulation has no fields to tell.
    followed: bool,
    /// What was typed for the providers chosen before.
    typed: BTreeMap<Provider, Typed>,
    /// A prompt that stayed out when the provider changed, and the provider
    /// it was written for.
    left_behind: Option<(Provider, String)>,
    /// The extra tasks and the seed that an own benchmark took the place of.
    built_in: Option<(Settings, String)>,
    /// Why the prompt cannot be sent: it holds a key typed in this session.
    /// The engine only knows those of the environment.
    pub leak: Option<String>,
}

impl Editor {
    pub fn from(p: Preferences) -> Self {
        let plain = Preferences::default();
        let extras = p.desktop_code || p.desktop_writing || p.desktop_repository;
        Self {
            // The simulation is what a new installation begins with.
            chosen: p.provider != plain.provider || p.model != plain.model,
            step: Step::default(),
            sheet: Sheet::default(),
            table: p.preset == plain.preset && !extras,
            straight: false,
            other: false,
            provider: p.provider,
            name: p.model,
            repeats: p.repeats,
            max_output: p.max_output_tokens,
            settings: Settings {
                preset: p.preset,
                code: p.desktop_code,
                writing: p.desktop_writing,
                repository: p.desktop_repository,
                ..Default::default()
            },
            preview: None,
            seed: String::new(),
            paired: false,
            number: 0,
            execute: false,
            consent: false,
            system: String::new(),
            endpoint: p.desktop_endpoint.unwrap_or_default(),
            temperature: String::new(),
            top_p: String::new(),
            effort: String::new(),
            max_requests: String::new(),
            stop_at: String::new(),
            inherited: String::new(),
            retries: 0,
            timeout: 90,
            profile: None,
            before: None,
            replaced: None,
            followed: true,
            typed: BTreeMap::new(),
            left_behind: None,
            built_in: None,
            leak: None,
        }
    }

    pub fn clear_permissions(&mut self) {
        self.consent = false;
        self.execute = false;
    }

    pub fn prefs(&self) -> Preferences {
        Preferences {
            provider: self.provider,
            model: self.name.trim().into(),
            preset: self.settings.preset,
            repeats: self.repeats,
            max_output_tokens: self.max_output,
            desktop_endpoint: self.address(),
            desktop_code: self.settings.code,
            desktop_writing: self.settings.writing,
            desktop_repository: self.settings.repository,
        }
    }

    pub fn load_baseline(&mut self, record: &Record) {
        static PAIRS: AtomicUsize = AtomicUsize::new(1);
        let run = record.run();
        let m = &run.model;
        self.provider = m.provider;
        self.chosen = true;
        self.straight = false;
        self.other = false;
        self.name = m.requested.clone();
        self.repeats = run.plan.repeats;
        self.settings = run.plan.settings.clone();
        self.seed.clear();
        self.paired = true;
        self.number = PAIRS.fetch_add(1, Ordering::Relaxed);
        self.settings.pack = None;
        self.clear_permissions();
        self.endpoint = m.endpoint.clone().unwrap_or_default();
        self.stop_at = m.stop_at_usd.map(shown).unwrap_or_default();
        self.inherited.clone_from(&self.stop_at);
        self.typed.clear();
        self.start_from(m);
    }

    /// Ask the model of a saved check something else, with the settings that
    /// it had there.
    pub fn like(&mut self, m: &Model) {
        if m.provider != self.provider {
            self.choose(m.provider);
        }
        self.chosen = true;
        self.name.clone_from(&m.requested);
        self.endpoint = m.endpoint.clone().unwrap_or_default();
        self.clear_permissions();
        if self.sends() {
            self.start_from(m);
        }
    }

    /// Take the settings of a request that was made before. No profile chose
    /// them.
    fn start_from(&mut self, m: &Model) {
        self.profile = None;
        self.before = None;
        self.replaced = None;
        self.followed = true;
        self.left_behind = None;
        self.fill(m);
    }

    /// Put the settings a profile can hold into the fields.
    fn fill(&mut self, m: &Model) {
        let text = |value: Option<f64>| value.map(shown).unwrap_or_default();
        self.max_output = m.max_output_tokens.unwrap_or(512);
        self.max_requests = m.max_requests.map(|n| n.to_string()).unwrap_or_default();
        self.temperature = text(m.temperature);
        self.top_p = text(m.top_p);
        self.timeout = m.timeout_seconds;
        self.retries = m.retries;
        self.effort = m.reasoning_effort.clone().unwrap_or_default();
        self.system = m.system_prompt.clone().unwrap_or_default();
    }

    /// The address of a server on this computer, unless it is the usual one.
    fn address(&self) -> Option<String> {
        let address = self.endpoint.trim();
        (self.provider.local() && !address.is_empty()).then(|| address.into())
    }

    /// Whether this provider is sent anything.
    fn sends(&self) -> bool {
        self.provider.local() || self.provider.remote()
    }

    /// Change the provider. What belonged to the last one goes with it: the
    /// key, the name, the address, the permissions and the private texts. The
    /// name, the address and the texts return with it. The limits stay, also
    /// one that the new provider cannot use.
    fn choose(&mut self, provider: Provider) {
        self.chosen = true;
        let follows = self.follows();
        self.followed = follows;
        let system = self.own_prompt().unwrap_or_default();
        if !system.is_empty() {
            self.left_behind = Some((self.provider, system.clone()));
        }
        let last = Typed {
            name: std::mem::take(&mut self.name),
            endpoint: std::mem::take(&mut self.endpoint),
            system,
        };
        self.typed.insert(self.provider, last);
        self.provider = provider;
        self.clear_permissions();
        let known = self.typed.remove(&provider);
        let known = known.unwrap_or_else(|| Typed {
            name: match provider {
                Provider::Mock => "perfect".into(),
                _ => String::new(),
            },
            endpoint: String::new(),
            system: String::new(),
        });
        self.name = known.name;
        self.endpoint = known.endpoint;
        self.system = known.system;
        self.replaced = None;
        // A profile was chosen for every model, so it applies to this one.
        if follows && let Some(profile) = &self.profile {
            let request = self.request();
            let applied = profile.apply(&request);
            self.replaced = request.system_prompt;
            self.fill(&applied.model);
        }
    }

    /// Take a saved model. The benchmark, the seed and the settings stay, but
    /// a system prompt is not sent to another provider without being asked.
    pub fn use_model(&mut self, saved: &SavedModel) {
        if saved.provider != self.provider {
            self.choose(saved.provider);
        }
        self.chosen = true;
        self.name.clone_from(&saved.id);
        self.endpoint = saved.endpoint.clone().unwrap_or_default();
        self.clear_permissions();
    }

    /// The model in this form as an entry that can be saved.
    pub fn as_saved(&self) -> SavedModel {
        SavedModel {
            endpoint: self.address(),
            ..SavedModel::new(self.provider, &self.name)
        }
    }

    /// The prompt that did not come with the chosen profile. One that did
    /// leaves with it, and the one it replaced comes back.
    fn own_prompt(&self) -> Option<String> {
        let now = (!self.system.is_empty()).then(|| self.system.clone());
        match &self.profile {
            Some(p) if p.system_prompt.is_some() && p.system_prompt == now => self.replaced.clone(),
            _ => now,
        }
    }

    /// What a profile would make of this form, or the defaults would.
    pub fn with_profile(&self, profile: Option<&Profile>) -> Applied {
        let request = Model {
            system_prompt: self.own_prompt(),
            ..self.request()
        };
        profile.unwrap_or(&Profile::default()).apply(&request)
    }

    /// Take the settings of a profile, or go back to the defaults. Nothing
    /// is sent, and what was authorized before is asked again.
    pub fn use_profile(&mut self, profile: Option<&Profile>) {
        let applied = self.with_profile(profile);
        self.replaced = self.own_prompt();
        self.before = Some(self.request());
        self.fill(&applied.model);
        self.profile = profile.cloned();
        self.followed = true;
        self.clear_permissions();
    }

    /// A saved profile was changed or deleted. A form that uses it goes along.
    pub fn profile_changed(&mut self, old: &Profile, new: Option<&Profile>) {
        if self.profile.as_ref() != Some(old) {
            return;
        }
        let renamed = |new: &Profile| {
            let name = old.name.clone();
            Profile {
                name,
                ..new.clone()
            } == *old
        };
        match new {
            Some(new) if self.sends() && self.follows() && !renamed(new) => {
                self.use_profile(Some(new));
            }
            new => {
                // Without the entry the fields stay, and with them the limits.
                if new.is_none() {
                    self.before = None;
                }
                self.profile = new.cloned();
            }
        }
    }

    /// Whom the prompt that stayed out was written for, while the form has
    /// none and its provider could be sent one.
    pub fn left_behind(&self) -> Option<Provider> {
        let (provider, _) = self.left_behind.as_ref()?;
        (self.sends() && self.system.is_empty()).then_some(*provider)
    }

    /// Send that prompt to the provider in the form after all.
    pub fn bring_along(&mut self) {
        if let Some((_, prompt)) = self.left_behind.take() {
            self.system = prompt;
            self.clear_permissions();
        }
    }

    /// Whether the fields still hold what the chosen profile put there.
    pub fn follows(&self) -> bool {
        if !self.sends() {
            return self.followed;
        }
        let (now, problem) = self.typed(true);
        let profile = self.profile.as_ref();
        problem.is_none() && profile.is_none_or(|p| p.apply(&now).model == now)
    }

    /// Whether these are the settings of a form nobody has changed.
    pub fn plain(&self) -> bool {
        let (now, problem) = self.typed(true);
        problem.is_none()
            && now.system_prompt.is_none()
            && Profile::default().apply(&now).model == now
    }

    /// The request as typed so far. It may still lack a name, and a text that
    /// is not a number counts as empty.
    pub fn request(&self) -> Model {
        self.typed(true).0
    }

    /// The limits that the last choice of a profile raised and that are still
    /// above what they were.
    pub fn raised(&self) -> Vec<modelshot_engine::saved::Raised> {
        match &self.before {
            Some(before) => modelshot_engine::saved::raised(before, &self.request()),
            None => Vec::new(),
        }
    }

    pub fn model(&self) -> Result<Model> {
        self.described(true)
    }

    /// What the review page would refuse about this form, said here, where it
    /// can be corrected. The limits are entered on that page, so not those.
    pub fn refusal(&self) -> Option<String> {
        let refused = self.described(false).err()?;
        Some(sentence(&refused.to_string()))
    }

    fn described(&self, limits: bool) -> Result<Model> {
        let (m, problem) = self.typed(limits);
        if let Some(problem) = problem {
            return Err(problem.into());
        }
        modelshot_engine::sendable(&m)?;
        ensure_private(&m)?;
        if m.system_prompt.is_some()
            && let Some(leak) = &self.leak
        {
            return Err(leak.clone().into());
        }
        Ok(m)
    }

    /// The fields as a request, and the first text that is not a number.
    fn typed(&self, limits: bool) -> (Model, Option<&'static str>) {
        fn read<T: std::str::FromStr>(
            text: &str,
            message: &'static str,
            problem: &mut Option<&'static str>,
        ) -> Option<T> {
            // A pasted value often brings a blank or a line break along.
            let text = text.trim();
            let value = text.parse().ok();
            if value.is_none() && !text.is_empty() {
                problem.get_or_insert(message);
            }
            value
        }
        let mut m = Model::new(self.provider, self.name.trim().into());
        let mut problem = None;
        if self.provider.local() || self.provider.remote() {
            m.max_output_tokens = Some(self.max_output);
            m.system_prompt = (!self.system.is_empty()).then(|| self.system.clone());
            m.retries = self.retries;
            m.timeout_seconds = self.timeout;
            m.temperature = read(
                &typed(&self.temperature),
                mark!("Temperature must be a number from 0 to 2"),
                &mut problem,
            );
            m.top_p = read(
                &typed(&self.top_p),
                mark!("Top p must be a number from 0 to 1"),
                &mut problem,
            );
            let taken = self.provider.efforts().contains(&self.effort.as_str());
            m.reasoning_effort = taken.then(|| self.effort.clone());
            m.endpoint = self.address();
            if limits {
                m.max_requests = read(
                    &ungrouped(&self.max_requests),
                    mark!("Maximum requests must be a positive whole number"),
                    &mut problem,
                );
                if self.provider == Provider::Openrouter {
                    m.stop_at_usd = read(
                        &typed(&self.stop_at),
                        mark!("Stop threshold must be a positive USD amount, such as 0.05"),
                        &mut problem,
                    );
                }
            }
        }
        (m, problem)
    }

    /// Whether the engine takes this text for one setting, whatever the others
    /// say. An empty field leaves the setting out.
    fn accepts<T: std::str::FromStr>(
        &self,
        text: &str,
        set: impl FnOnce(&mut Model, Option<T>),
    ) -> bool {
        let text = text.trim();
        if text.is_empty() {
            return true;
        }
        let mut m = Model::new(self.provider, "model".into());
        let value = text.parse().ok();
        let read = value.is_some();
        set(&mut m, value);
        read && modelshot_engine::sendable(&m).is_ok()
            && modelshot_engine::ensure_private(&m).is_ok()
    }

    /// Whether the seed is a number, or left to the application.
    pub fn seeded(&self) -> bool {
        self.seed.trim().is_empty() || self.typed_seed().is_some()
    }

    fn typed_seed(&self) -> Option<u64> {
        ungrouped(&self.seed).trim().parse().ok()
    }

    /// Load data once, so the preview and capture see the same version
    /// even if the source file changes while the editor is open.
    pub fn select_pack(&mut self, path: std::path::PathBuf) -> Result<()> {
        let pack = modelshot_engine::load_pack(&path)?;
        self.use_pack(pack);
        Ok(())
    }

    pub fn use_pack(&mut self, pack: modelshot_core::bench::Pack) {
        self.paired = false;
        self.table = false;
        let before = self.settings.pack.as_ref().map(|pack| pack.fixed());
        match (before, &mut self.built_in) {
            // Fixed questions hid the seed, and here it is used again.
            (Some(true), Some((_, seed))) => self.seed.clone_from(seed),
            (Some(false), Some((_, seed))) => seed.clone_from(&self.seed),
            _ => self.built_in = Some((self.settings.clone(), self.seed.clone())),
        }
        if pack.fixed() {
            self.seed.clear();
        }
        self.settings = Settings {
            pack: Some(pack),
            ..Default::default()
        };
        self.clear_permissions();
    }

    // Bind the visible prompts to a single plan, even when the seed is automatic.
    fn planned(&mut self, old: Option<&Record>) -> Result<()> {
        let baseline = old.filter(|_| self.paired).map(Record::id);
        if self.preview.as_ref().is_none_or(|(seed, previous, p)| {
            seed != &self.seed
                || previous.as_deref() != baseline
                || self.paired != previous.is_some()
                || (!self.paired && (p.settings != self.settings || p.repeats != self.repeats))
        }) {
            self.preview = None;
            let (plan, parent) = self.build(old)?;
            self.preview = Some((self.seed.clone(), parent, plan));
        }
        Ok(())
    }

    pub fn preview(&mut self, old: Option<&Record>) -> Result<&Plan> {
        self.planned(old)?;
        Ok(&self.preview.as_ref().ok_or(mark!("Missing plan"))?.2)
    }

    /// The questions on screen, and the snapshot they repeat. They stay until
    /// `renew`, so a start that was refused can be tried again as reviewed.
    pub fn plan(&mut self, old: Option<&Record>) -> Result<(Plan, Option<String>)> {
        self.planned(old)?;
        let (_, parent, plan) = self.preview.clone().ok_or(mark!("Missing plan"))?;
        Ok((plan, parent))
    }

    /// The questions were used. The next plan draws new ones.
    pub fn renew(&mut self) {
        self.preview = None;
    }

    pub fn seed_note(&self, plan: &Plan) -> String {
        if self.paired
            && !plan.settings.pack.as_ref().is_some_and(|p| p.fixed())
            && let Some(requested) = self.typed_seed()
            && requested != plan.fresh_seed
        {
            return t!(
                "Fresh seed {requested} repeated prompts. Used {used} instead.",
                requested,
                used = plan.fresh_seed
            );
        }
        String::new()
    }

    fn build(&self, old: Option<&Record>) -> Result<(Plan, Option<String>)> {
        let seed = if self.seed.trim().is_empty() {
            now_ms()?
        } else {
            self.typed_seed().ok_or(mark!(
                "Seed must be a whole number from 0 to 18446744073709551615"
            ))?
        };
        if self.paired {
            let previous = old.ok_or(mark!("Choose a baseline first."))?;
            Ok((
                previous.run().plan.recheck(seed)?,
                Some(previous.id().to_owned()),
            ))
        } else {
            Ok((Plan::new(self.settings.clone(), seed, self.repeats)?, None))
        }
    }

    /// The provider tiles, all of them or only those that run a model. True in
    /// the frame in which another one was chosen.
    pub fn provider_ui(&mut self, ui: &mut Ui, keys: &Connections, all: bool) -> bool {
        let here: &[Provider] = match all {
            true => &[
                Provider::Mock,
                Provider::Ollama,
                Provider::Compatible,
                Provider::Manual,
            ],
            false => &[Provider::Ollama, Provider::Compatible],
        };
        let cloud = [
            Provider::Anthropic,
            Provider::Openai,
            Provider::Gemini,
            Provider::Openrouter,
        ];
        // Grouped by where the prompts go, which matters more than the brand.
        self.tiles(
            ui,
            keys,
            &[
                (
                    Icon::Cloud,
                    t!("Cloud"),
                    t!("may charge your account"),
                    &cloud,
                ),
                (Icon::Computer, t!("On this computer"), "", here),
            ],
        )
    }

    /// The other two, which ask no model.
    pub fn offline_ui(&mut self, ui: &mut Ui, keys: &Connections) -> bool {
        let providers = [Provider::Mock, Provider::Manual];
        self.tiles(
            ui,
            keys,
            &[(Icon::Simulation, t!("Without a model"), "", &providers)],
        )
    }

    fn tiles(&mut self, ui: &mut Ui, keys: &Connections, groups: &[Tiles]) -> bool {
        const GAP: f32 = 8.;
        let c = colors(ui);
        let old = (self.chosen, self.provider);
        let width = ui.available_width();
        // Full rows of four, or rows of two. Never a lonely tile.
        let columns = if width >= 540. { 4 } else { 2 };
        let widths = shares(width, columns, GAP);
        for (icon, place, detail, providers) in groups {
            help::about(ui, Topic::Provider, |ui| {
                line(ui, 20., |ui| {
                    ui.spacing_mut().item_spacing.x = 6.;
                    icons::icon(ui, *icon, 14., c.muted);
                    caption(ui, *place);
                    if !detail.is_empty() {
                        small(ui, *detail);
                    }
                });
            });
            let group = ui.scope_id().with(place);
            // One group, whether it takes one row or two.
            fixed(ui, group, |ui| {
                for providers in providers.chunks(columns) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = GAP;
                        for (provider, &width) in providers.iter().copied().zip(&widths) {
                            let (name, tip) = tile_label(provider);
                            let sign = keys.held(provider).map(|held| held.sign());
                            let tile = Tile {
                                id: group.with(name),
                                width,
                                selected: self.chosen && self.provider == provider,
                                mark: Some(provider.into()),
                                name,
                                detail: "",
                                sign: sign.as_ref().map(|(icon, words)| (*icon, &**words)),
                            };
                            let tile = tile.show(ui).about(ui, Topic::Provider);
                            let tip = match &sign {
                                Some((_, words)) => format!("{tip}\n{words}"),
                                None => tip.to_owned(),
                            };
                            if tile.on_hover_text(tip).clicked() {
                                if provider != self.provider {
                                    self.choose(provider);
                                }
                                self.chosen = true;
                            }
                        }
                    });
                }
            });
            ui.add_space(space::XS);
        }
        old != (self.chosen, self.provider)
    }

    /// What names the model where nothing is sent to one.
    pub fn offline_model_ui(&mut self, ui: &mut Ui, chosen: bool) {
        if self.provider == Provider::Mock {
            field(ui, (t!("Simulated responses"), Topic::Simulated), |ui| {
                // The model of the example answers its own questions, so only
                // a recheck of the example offers it.
                let example = self.name == example::MODEL || example::asks(&self.settings);
                let names = ["perfect", "regressed", "flaky", example::MODEL];
                let names = &names[..if example { 4 } else { 3 }];
                let mut profile = names.iter().position(|name| *name == self.name);
                let before = profile;
                let choices: Vec<_> = names
                    .iter()
                    .enumerate()
                    .map(|(i, name)| (Some(i), profile_label(name).into()))
                    .collect();
                segmented(ui, &mut profile, &choices);
                if profile != before
                    && let Some(index) = profile
                {
                    self.name = names[index].into();
                }
            });
        } else {
            field(ui, (t!("Model name"), Topic::Model), |ui| {
                let model = ui.add(
                    input(&mut self.name)
                        .hint_text(t!("Label for imported answers"))
                        .desired_width(f32::INFINITY),
                );
                if chosen {
                    // Only the name is missing now, so typing can start.
                    model.request_focus();
                }
                tell_whole(ui, &model, &self.name, 18.);
            });
        }
    }

    /// Choose a built-in benchmark, in place of a file if there was one.
    pub fn use_preset(&mut self, preset: Preset) {
        self.table = false;
        if let Some(pack) = self.settings.pack.take() {
            self.clear_permissions();
            if let Some((settings, seed)) = self.built_in.take() {
                self.settings = settings;
                // Elsewhere the reader saw the seed, and may have emptied it.
                if pack.fixed() {
                    self.seed = seed;
                }
            }
        }
        self.settings.preset = preset;
    }

    /// The built-in sizes. One of them is in use unless there are questions of
    /// one's own.
    pub fn benchmark_ui(&mut self, ui: &mut Ui) {
        const GAP: f32 = 8.;
        // The extra tasks come back with a built-in size.
        let back = match (&self.settings.pack, &self.built_in) {
            (Some(_), Some((settings, _))) => settings,
            _ => &self.settings,
        };
        let extras = [back.code, back.writing, back.repository]
            .into_iter()
            .filter(|v| *v)
            .count()
            * 2;
        let presets = [Preset::Quick, Preset::Standard, Preset::Thorough];
        let widths = shares(ui.available_width(), presets.len(), GAP);
        let own = self.table || self.settings.pack.is_some();
        let mut chosen = None;
        help::named(
            ui,
            (t!("Built-in questions"), Topic::BenchmarkSize).into(),
            16.,
            |ui, name| caption(ui, name),
        );
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for (preset, &width) in presets.into_iter().zip(&widths) {
                let (name, detail) = preset_label(preset, extras);
                let tile = Tile {
                    id: ui.scope_id().with(name),
                    width,
                    selected: !own && self.settings.preset == preset,
                    mark: None,
                    name,
                    detail: &detail,
                    sign: None,
                };
                if tile.show(ui).clicked() {
                    chosen = Some(preset);
                }
            }
        });
        if let Some(preset) = chosen {
            self.use_preset(preset);
        }
        hint(
            ui,
            t!("Larger sets take longer and can detect smaller changes."),
        );
    }

    /// What else decides the questions: extra tasks and a difficulty for the
    /// built-in ones, how often each is asked, and which new ones are drawn.
    pub fn plan_ui(&mut self, ui: &mut Ui, fixed: bool) {
        ui.spacing_mut().item_spacing.x = space::M;
        let built_in = !self.paired && !self.table && self.settings.pack.is_none();
            if built_in {
                let name = (
                    t!("Extra tasks · each adds two questions"),
                    Topic::ExtraTasks,
                );
                help::named(ui, name.into(), 16., |ui, name| caption(ui, name));
                let row = ui.horizontal_wrapped(|ui| {
                    tick(ui, &mut self.settings.writing, t!("Written rubric"));
                    if tick(ui, &mut self.settings.code, t!("Rust submission")).changed() {
                        self.execute = false;
                    }
                    tick(ui, &mut self.settings.repository, t!("Multi-file repair"));
                });
                row.response.about(ui, Topic::ExtraTasks);
            }
            ui.horizontal_wrapped(|ui| {
                if built_in {
                    cell(ui, 140., (t!("Difficulty"), Topic::Difficulty), |ui| {
                        let mixed = t!("Mixed" as difficulty);
                        combo("level")
                            .width(ui.available_width())
                            .selected_text(
                                self.settings
                                    .difficulty
                                    .map_or(mixed.into(), |x| x.to_string()),
                            )
                            .show_list(ui, |ui| {
                                option(ui, &mut self.settings.difficulty, None, mixed);
                                for i in 1..=3 {
                                    option(
                                        ui,
                                        &mut self.settings.difficulty,
                                        Some(i),
                                        i.to_string(),
                                    );
                                }
                                help::explains(ui, ui.min_rect(), Topic::Difficulty);
                            });
                    });
                }
                if !self.paired {
                    cell(ui, 140., (t!("Attempts per task"), Topic::Attempts), |ui| {
                        number(ui, &mut self.repeats, 1..=10, 1.);
                    });
                }
                if !fixed {
                    let label = if self.paired {
                        t!("Fresh seed")
                    } else {
                        t!("Seed")
                    };
                    let valid = self.seeded();
                    cell(ui, 200., (label, Topic::Seed), |ui| {
                        setting(ui, &mut self.seed, t!("Automatic" as seed), valid);
                    });
                }
            });
    }

    /// Where a server on this computer listens.
    pub fn address_ui(&mut self, ui: &mut Ui) {
        ui.spacing_mut().item_spacing.x = space::M;
        if self.provider.local() {
            let valid = self.accepts(&self.endpoint, |m, v| m.endpoint = v);
            ui.horizontal_wrapped(|ui| {
                let address = (t!("Server address on this computer"), Topic::ServerAddress);
                cell(ui, 300., address, |ui| {
                    let usual = usual_address(self.provider);
                    setting(ui, &mut self.endpoint, usual, valid);
                });
            });
        }
    }

    /// What bounds and shapes every request. A profile fills these fields.
    pub fn request_ui(&mut self, ui: &mut Ui) {
        if self.provider.local() || self.provider.remote() {
            ui.spacing_mut().item_spacing.x = space::M;
            ui.horizontal_wrapped(|ui| {
                cell(ui, 140., (t!("Output token cap"), Topic::OutputCap), |ui| {
                    number(ui, &mut self.max_output, 1..=32768, 128.);
                });
                cell(ui, 140., (t!("Retries"), Topic::Retries), |ui| {
                    number(ui, &mut self.retries, 0..=3, 1.);
                });
                cell(ui, 140., (t!("Timeout (s)"), Topic::Timeout), |ui| {
                    number(ui, &mut self.timeout, 1..=900, 10.);
                });
                let valid = self.accepts(&typed(&self.temperature), |m, v| m.temperature = v);
                cell(ui, 140., (t!("Temperature"), Topic::Temperature), |ui| {
                    setting(ui, &mut self.temperature, t!("Default" as setting), valid);
                });
                let valid = self.accepts(&typed(&self.top_p), |m, v| m.top_p = v);
                cell(ui, 140., (t!("Top p"), Topic::TopP), |ui| {
                    setting(ui, &mut self.top_p, t!("Default" as setting), valid);
                });
                let efforts = self.provider.efforts();
                if !efforts.is_empty() {
                    cell(ui, 140., (t!("Reasoning effort"), Topic::Effort), |ui| {
                        effort(ui, "effort", &mut self.effort, efforts);
                    });
                }
            });
            let valid =
                self.leak.is_none() && self.accepts(&self.system, |m, v| m.system_prompt = v);
            let name = (
                t!("System prompt (optional, saved with the snapshot)"),
                Topic::SystemPrompt,
            );
            field(ui, name, |ui| {
                checked(ui, valid, |ui| {
                    ui.add(text_area(&mut self.system, 2));
                });
            });
        }
    }

    /// Whether a limit was set that can end a run early.
    pub fn limited(&self) -> bool {
        let stop = self.provider == Provider::Openrouter && !self.stop_at.trim().is_empty();
        stop || !self.max_requests.trim().is_empty()
    }

    /// The request cap is visible at authorization time, including on rechecks.
    pub fn limits(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = space::M;
            let requests = ungrouped(&self.max_requests);
            let valid = self.accepts(&requests, |m, v| m.max_requests = v);
            drop(requests);
            cell(ui, 150., (t!("Max requests"), Topic::MaxRequests), |ui| {
                if setting(ui, &mut self.max_requests, t!("Full plan"), valid) {
                    self.clear_permissions();
                }
            });
            if self.provider == Provider::Openrouter {
                let valid = self.accepts(&typed(&self.stop_at), |m, v| m.stop_at_usd = v);
                cell(
                    ui,
                    190.,
                    (t!("Stop after reported USD"), Topic::StopAtUsd),
                    |ui| {
                        if setting(ui, &mut self.stop_at, t!("Optional" as setting), valid) {
                            self.clear_permissions();
                        }
                    },
                );
            }
        });
        if self.provider == Provider::Openrouter && !self.stop_at.is_empty() {
            hint(
                ui,
                t!(
                    "Checked after each call. The last call may exceed this amount. Missing charges stop the run, and nothing is retried."
                ),
            );
            if self.paired && self.stop_at == self.inherited {
                hint(
                    ui,
                    t!(
                        "This amount comes from the baseline. In a schedule that is the balance left for its last run."
                    ),
                );
            }
        }
    }

    /// What a run still lacks, in words. For a hosted provider that is a key
    /// and the consent given on this visit. Nothing can start before `None`.
    pub fn missing(&self, keyed: bool) -> Option<&'static str> {
        if !self.provider.remote() {
            return None;
        }
        match (keyed, self.consent) {
            (true, true) => None,
            (true, false) => Some(t!("Still needs your authorization.")),
            (false, true) => Some(t!("Still needs an API key.")),
            (false, false) => Some(t!("Still needs an API key and your authorization.")),
        }
    }

    /// The spending terms and the consent, beside the button they unlock.
    /// Providers on this computer need neither.
    pub fn authorize(&mut self, ui: &mut Ui, schedule: bool) {
        if !self.provider.remote() {
            return;
        }
        // Spending terms stay in view at the point of decision.
        callout(
            ui,
            Tone::Warn,
            &say(modelshot_engine::billing_note(self.provider)),
        );
        ui.add_space(space::XS);
        // Consent starts unchecked on every visit and is never restored.
        ui.checkbox(
            &mut self.consent,
            if schedule {
                t!("I authorize sending prompts and paying for all runs in this schedule.").into()
            } else {
                t!(
                    "I agree to send these questions to {provider} and to pay what it charges for the answers.",
                    provider = provider_label(self.provider)
                )
            },
        )
        .about(ui, Topic::Authorize);
    }
}

/// Providers under one name: its icon, what stands beside it, and which ones.
type Tiles<'a> = (Icon, &'a str, &'a str, &'a [Provider]);

/// Where the reader's own questions come from.
pub enum Own {
    Saved(std::path::PathBuf),
    Write,
    File,
}

pub fn own_menu(ui: &mut Ui, saved: &[Saved]) -> Option<Own> {
    let mut chosen = None;
    // Two of the same name need room for what tells them apart.
    let twins = saved.iter().any(|s| s.apart.is_some());
    ui.set_width(if twins { 440. } else { 280. });
    ui.spacing_mut().item_spacing.y = 1.;
    if !saved.is_empty() {
        egui::ScrollArea::vertical()
            .max_height(7. * CONTROL)
            .show(ui, |ui| {
                follow_focus(ui, |ui| {
                    for one in saved.iter().filter(|s| s.questions.is_some()) {
                        if menu_item(ui, &one.name, &library::detail(one)).clicked() {
                            chosen = Some(Own::Saved(one.path.clone()));
                        }
                    }
                });
            });
        setting_divider(ui);
    }
    if menu_item(ui, t!("Write a new benchmark"), "").clicked() {
        chosen = Some(Own::Write);
    }
    if menu_item(ui, t!("Choose a file…"), "").clicked() {
        chosen = Some(Own::File);
    }
    help::explains(ui, ui.min_rect(), Topic::BenchmarkSize);
    if chosen.is_some() {
        ui.close();
    }
    chosen
}

/// A choice among the efforts that a provider takes, in the words that the
/// engine records. Empty text leaves it to the provider. One that belongs to
/// another provider is not sent, so it is not shown either.
pub fn effort(ui: &mut Ui, salt: &str, chosen: &mut String, efforts: &[&str]) {
    let shown = match efforts.contains(&chosen.as_str()) {
        false => t!("Default" as setting),
        true => chosen.as_str(),
    }
    .to_owned();
    combo(salt)
        .width(ui.available_width())
        // Room for every level, so that the list does not scroll.
        .height(320.)
        .selected_text(shown)
        .show_list(ui, |ui| {
            option(ui, chosen, String::new(), t!("Default" as setting));
            for &effort in efforts {
                option(ui, chosen, effort.into(), effort);
            }
            help::explains(ui, ui.min_rect(), Topic::Effort);
        });
}

/// A text field as wide as its cell. True when its text changed.
pub fn setting(ui: &mut Ui, text: &mut String, hint: &str, valid: bool) -> bool {
    checked(ui, valid, |ui| {
        let field = input(text).hint_text(hint).desired_width(f32::INFINITY);
        ui.add(field).changed()
    })
}

/// A name short enough for a tile, and what choosing it means.
/// What a person chose, in the words of the choice, with what it means.
pub fn tile_label(provider: Provider) -> (&'static str, &'static str) {
    match provider {
        Provider::Mock => (
            t!("Simulation"),
            t!(
                "Scripted answers produced on this computer. Nothing is sent and nothing is billed."
            ),
        ),
        Provider::Manual => (
            t!("Manual import"),
            t!(
                "Collect the answers yourself and import them for grading. Modelshot sends nothing."
            ),
        ),
        Provider::Compatible => (
            t!("Local server"),
            t!("Any server on this computer with an OpenAI-compatible endpoint."),
        ),
        Provider::Ollama => (same!("Ollama"), t!("The Ollama server on this computer.")),
        Provider::Openai => (
            same!("OpenAI"),
            t!("Prompts are sent to OpenAI with your API key."),
        ),
        Provider::Gemini => (
            same!("Google Gemini"),
            t!("Prompts are sent to Google with your API key."),
        ),
        Provider::Openrouter => (
            same!("OpenRouter"),
            t!("Prompts are sent to OpenRouter with your API key."),
        ),
        Provider::Anthropic => (
            same!("Anthropic"),
            t!("Prompts are sent to Anthropic with your API key."),
        ),
    }
}

/// The model of a snapshot as the forms call it. The recorded names of the
/// scripted ones say nothing to a person.
pub fn model_name(entry: &Entry) -> &str {
    if entry.provider == "mock" {
        profile_label(&entry.model)
    } else {
        &entry.model
    }
}

/// The same for a model that is only chosen yet.
pub fn chosen_name(provider: Provider, name: &str) -> &str {
    if provider == Provider::Mock {
        profile_label(name)
    } else {
        name
    }
}

/// Where the answers of a snapshot came from and what was asked, in one line.
pub fn asked(entry: &Entry) -> String {
    let provider = provider_name(&entry.provider);
    match &entry.benchmark {
        Some(name) => format!("{}  ·  {provider}", benchmark_label(name)),
        None => provider.to_owned(),
    }
}

/// The name of a benchmark that a snapshot keeps. One of the built-in sizes is
/// saved by its English name.
pub fn benchmark_label(name: &str) -> &str {
    let sizes = [Preset::Quick, Preset::Standard, Preset::Thorough];
    let size = sizes.into_iter().map(names::preset).find(|s| *s == name);
    size.map_or(name, said)
}

/// A number of the engine as the language writes it in a field.
pub fn shown(number: impl ToString) -> String {
    figure(&number.to_string())
}

pub fn preset_label(preset: Preset, extras: usize) -> (&'static str, String) {
    let count = preset.per_track() * 2 + extras;
    (
        said(names::preset(preset)),
        plural!(count, "1 question", "{n} questions"),
    )
}
