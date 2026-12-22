use crate::icons::{self, Icon};
use crate::{Result, library::Saved, style::*, widgets::*};
use eframe::egui::{self, Ui};
use modelshot_core::{
    bench::{Plan, Preset, Settings},
    study::{Model, Provider, Record, now_ms},
};
use modelshot_engine::{
    ensure_private,
    storage::{Entry, Preferences},
};

pub struct Editor {
    pub provider: Provider,
    pub name: String,
    pub settings: Settings,
    pub repeats: u8,
    pub seed: String,
    preview: Option<(String, Option<String>, Plan)>,
    pub paired: bool,
    pub execute: bool,
    pub consent: bool,
    pub temporary: zeroize::Zeroizing<String>,
    pub system: String,
    pub endpoint: String,
    pub max_output: u32,
    pub temperature: String,
    pub top_p: String,
    effort: String,
    max_requests: String,
    stop_at: String,
    retries: u8,
    timeout: u32,
}

impl Editor {
    pub fn from(p: Preferences) -> Self {
        Self {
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
            execute: false,
            consent: false,
            temporary: Default::default(),
            system: String::new(),
            endpoint: p.desktop_endpoint.unwrap_or_default(),
            temperature: String::new(),
            top_p: String::new(),
            effort: String::new(),
            max_requests: String::new(),
            stop_at: String::new(),
            retries: 0,
            timeout: 90,
        }
    }

    pub fn key(&self) -> Result<Option<modelshot_engine::SessionKey>> {
        if self.temporary.is_empty() {
            return Ok(None);
        }
        Ok(Some(modelshot_engine::SessionKey::new(
            self.provider,
            &self.temporary,
        )?))
    }

    /// Take over a model that was typed in another form. What was set for the
    /// one before it does not fit another provider.
    pub fn choose(&mut self, provider: Provider, name: String, endpoint: String) {
        if self.provider != provider {
            self.effort.clear();
            self.stop_at.clear();
            self.system.clear();
        }
        self.provider = provider;
        self.name = name;
        self.endpoint = endpoint;
        self.temporary = Default::default();
        self.clear_permissions();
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
            desktop_endpoint: (self.provider.local() && !self.endpoint.is_empty())
                .then(|| self.endpoint.clone()),
            desktop_code: self.settings.code,
            desktop_writing: self.settings.writing,
            desktop_repository: self.settings.repository,
        }
    }

    pub fn load_baseline(&mut self, record: &Record) {
        let run = record.run();
        let m = &run.model;
        self.temporary = Default::default();
        self.provider = m.provider;
        self.name = m.requested.clone();
        self.repeats = run.plan.repeats;
        self.settings = run.plan.settings.clone();
        self.seed.clear();
        self.paired = true;
        self.settings.pack = None;
        self.clear_permissions();
        self.max_output = m.max_output_tokens.unwrap_or(512);
        self.system = m.system_prompt.clone().unwrap_or_default();
        self.temperature = m.temperature.map(|v| v.to_string()).unwrap_or_default();
        self.top_p = m.top_p.map(|v| v.to_string()).unwrap_or_default();
        self.effort = m.reasoning_effort.clone().unwrap_or_default();
        self.endpoint = m.endpoint.clone().unwrap_or_default();
        self.retries = m.retries;
        self.timeout = m.timeout_seconds;
        self.max_requests = m.max_requests.map(|n| n.to_string()).unwrap_or_default();
        self.stop_at = m.stop_at_usd.map(|v| v.to_string()).unwrap_or_default();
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
        let mut m = Model::new(self.provider, self.name.trim().into());
        if self.provider.local() || self.provider.remote() {
            m.max_output_tokens = Some(self.max_output);
            m.system_prompt = (!self.system.is_empty()).then(|| self.system.clone());
            m.retries = self.retries;
            m.timeout_seconds = self.timeout;
            if !self.temperature.is_empty() {
                m.temperature = Some(
                    self.temperature
                        .parse()
                        .map_err(|_| "Temperature must be a number from 0 to 2")?,
                );
            }
            if !self.top_p.is_empty() {
                m.top_p = Some(
                    self.top_p
                        .parse()
                        .map_err(|_| "Top-p must be a number from 0 to 1")?,
                );
            }
            if !self.effort.is_empty() {
                m.reasoning_effort = Some(self.effort.clone());
            }
            if limits && !self.max_requests.is_empty() {
                m.max_requests = Some(
                    self.max_requests
                        .parse()
                        .map_err(|_| "Maximum requests must be a positive whole number")?,
                );
            }
            if self.provider.local() && !self.endpoint.is_empty() {
                m.endpoint = Some(self.endpoint.clone());
            }
            if limits && self.provider == Provider::Openrouter && !self.stop_at.is_empty() {
                m.stop_at_usd = Some(
                    self.stop_at
                        .parse()
                        .map_err(|_| "Stop threshold must be a positive USD amount")?,
                );
            }
        }
        m.validate()?;
        ensure_private(&m)?;
        Ok(m)
    }

    /// Whether the engine takes this text for one setting, whatever the others
    /// say. An empty field leaves the setting out.
    fn accepts<T: std::str::FromStr>(
        &self,
        text: &str,
        set: impl FnOnce(&mut Model, Option<T>),
    ) -> bool {
        if text.is_empty() {
            return true;
        }
        let mut m = Model::new(self.provider, "model".into());
        let value = text.parse().ok();
        let read = value.is_some();
        set(&mut m, value);
        read && m.validate().is_ok()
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
        Ok(&self.preview.as_ref().ok_or("Missing plan")?.2)
    }

    pub fn plan(&mut self, old: Option<&Record>) -> Result<(Plan, Option<String>)> {
        self.planned(old)?;
        let (_, parent, plan) = self.preview.take().ok_or("Missing plan")?;
        Ok((plan, parent))
    }

    pub fn seed_note(&self, plan: &Plan) -> String {
        if self.paired
            && !plan.settings.pack.as_ref().is_some_and(|p| p.fixed())
            && let Ok(requested) = self.seed.parse::<u64>()
            && requested != plan.fresh_seed
        {
            return format!(
                "Fresh seed {requested} repeated prompts. Used {} instead.",
                plan.fresh_seed
            );
        }
        String::new()
    }

    fn build(&self, old: Option<&Record>) -> Result<(Plan, Option<String>)> {
        let seed = if self.seed.is_empty() {
            now_ms()?
        } else {
            self.seed
                .parse()
                .map_err(|_| "Seed must be a whole number of at most 19 digits")?
        };
        if self.paired {
            let previous = old.ok_or("Choose a baseline first.")?;
            Ok((
                previous.run().plan.recheck(seed)?,
                Some(previous.id().to_owned()),
            ))
        } else {
            Ok((Plan::new(self.settings.clone(), seed, self.repeats)?, None))
        }
    }

    pub fn provider_ui(&mut self, ui: &mut Ui) {
        const GAP: f32 = 8.;
        let c = colors(ui);
        let old = self.provider;
        let width = ui.available_width();
        // Two full rows of four, or four rows of two. Never a lonely tile.
        let columns = if width >= 540. { 4 } else { 2 };
        let widths = shares(width, columns, GAP);
        // Grouped by where the prompts go, which matters more than the brand.
        for (icon, place, detail, providers) in [
            (
                Icon::Cloud,
                "Cloud",
                "may charge your account",
                [
                    Provider::Anthropic,
                    Provider::Openai,
                    Provider::Gemini,
                    Provider::Openrouter,
                ],
            ),
            (
                Icon::Computer,
                "On this computer",
                "",
                [
                    Provider::Mock,
                    Provider::Ollama,
                    Provider::Compatible,
                    Provider::Manual,
                ],
            ),
        ] {
            line(ui, 20., |ui| {
                ui.spacing_mut().item_spacing.x = 6.;
                icons::icon(ui, icon, 14., c.muted);
                caption(ui, place);
                if !detail.is_empty() {
                    small(ui, detail);
                }
            });
            let group = ui.scope_id().with(place);
            // One group, whether it takes one row or two.
            fixed(ui, group, |ui| {
                for providers in providers.chunks(columns) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = GAP;
                        for (provider, &width) in providers.iter().copied().zip(&widths) {
                            let (name, tip) = tile_label(provider);
                            let tile = Tile {
                                id: group.with(name),
                                width,
                                selected: self.provider == provider,
                                icon: None,
                                name,
                                detail: "",
                            };
                            if tile.show(ui).on_hover_text(tip).clicked() {
                                self.provider = provider;
                            }
                        }
                    });
                }
            });
            ui.add_space(space::XS);
        }
        let chosen = old != self.provider;
        if chosen {
            self.temporary = Default::default();
            self.name = if self.provider == Provider::Mock {
                "perfect".into()
            } else {
                String::new()
            };
            self.clear_permissions();
            self.endpoint.clear();
            self.effort.clear();
            self.stop_at.clear();
            self.system.clear();
        }
        if self.provider == Provider::Mock {
            field(ui, "Simulated responses", |ui| {
                let mut profile = ["perfect", "regressed", "flaky"]
                    .into_iter()
                    .position(|name| name == self.name);
                let before = profile;
                segmented(
                    ui,
                    &mut profile,
                    &[
                        (Some(0), profile_label("perfect").into()),
                        (Some(1), profile_label("regressed").into()),
                        (Some(2), profile_label("flaky").into()),
                    ],
                );
                if profile != before
                    && let Some(index) = profile
                {
                    self.name = ["perfect", "regressed", "flaky"][index].into();
                }
            });
        } else {
            let (name, prompt) = if self.provider == Provider::Manual {
                ("Model name", "Label for imported answers")
            } else {
                ("Model identifier", "Exact model ID")
            };
            field(ui, name, |ui| {
                let model = ui.add(
                    input(&mut self.name)
                        .hint_text(prompt)
                        .desired_width(f32::INFINITY),
                );
                if chosen {
                    // Only the name is missing now, so typing can start.
                    model.request_focus();
                }
            });
        }
    }

    /// Choose a built-in benchmark, in place of a file if there was one.
    pub fn use_preset(&mut self, preset: Preset) {
        if self.settings.pack.take().is_some() {
            self.clear_permissions();
        }
        self.settings.preset = preset;
    }

    /// The built-in sizes and a place for the reader's own questions. Returns
    /// where those should come from, once chosen.
    pub fn benchmark_ui(&mut self, ui: &mut Ui, saved: &[Saved]) -> Option<Own> {
        const GAP: f32 = 8.;
        let extras = [
            self.settings.code,
            self.settings.writing,
            self.settings.repository,
        ]
        .into_iter()
        .filter(|v| *v)
        .count()
            * 2;
        let width = ui.available_width();
        let columns = if width >= 480. { 4 } else { 2 };
        let widths = shares(width, columns, GAP);
        let own = self
            .settings
            .pack
            .as_ref()
            .map(|pack| (pack.name.clone(), counted(pack.families.len(), "question")));
        let mut pick = None;
        let mut preset = None;
        let choices = [
            Some(Preset::Quick),
            Some(Preset::Standard),
            Some(Preset::Thorough),
            None,
        ];
        let group = ui.scope_id().with("questions");
        fixed(ui, group, |ui| {
            for (row, choices) in choices.chunks(columns).enumerate() {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = GAP;
                    for (i, (choice, &width)) in choices.iter().copied().zip(&widths).enumerate() {
                        let (selected, name, detail) = match (choice, &own) {
                            (Some(option), _) => {
                                let (name, detail) = preset_label(option, extras);
                                let selected = own.is_none() && self.settings.preset == option;
                                (selected, name.to_owned(), detail)
                            }
                            (None, Some((name, detail))) => (true, name.clone(), detail.clone()),
                            (None, None) => (false, "Your own".into(), "Choose one…".into()),
                        };
                        let tile = Tile {
                            id: group.with(row * columns + i),
                            width,
                            selected,
                            icon: None,
                            name: &name,
                            detail: &detail,
                        }
                        .show(ui);
                        match choice {
                            Some(option) if tile.clicked() => preset = Some(option),
                            Some(_) => {}
                            None => {
                                let tile = tile.on_hover_text("Ask your own questions.");
                                egui::Popup::menu(&tile).show(|ui| pick = own_menu(ui, saved));
                            }
                        }
                    }
                });
            }
        });
        if let Some(preset) = preset {
            self.use_preset(preset);
        }
        match &self.settings.pack {
            Some(pack) => hint(
                ui,
                format!(
                    "{} {}{}. Choose a built-in size to stop using it.",
                    pack.name,
                    version_name(&pack.version),
                    if pack.fixed() {
                        ""
                    } else {
                        ", with several versions of each question"
                    }
                ),
            ),
            None => hint(
                ui,
                "More questions take longer, and make small changes easier to notice.",
            ),
        }
        pick
    }

    pub fn advanced(&mut self, ui: &mut Ui, scheduling: bool, fixed: bool) {
        ui.spacing_mut().item_spacing.x = space::M;
        if !scheduling {
            if !self.paired && self.settings.pack.is_none() {
                caption(ui, "Extra tasks · each adds two questions");
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut self.settings.writing, "Written rubric");
                    if ui
                        .checkbox(&mut self.settings.code, "Rust submission")
                        .changed()
                    {
                        self.execute = false;
                    }
                    ui.checkbox(&mut self.settings.repository, "Multi-file repair");
                });
            }
            ui.horizontal_wrapped(|ui| {
                if !self.paired && self.settings.pack.is_none() {
                    cell(ui, 140., "Difficulty", |ui| {
                        combo("level")
                            .width(ui.available_width())
                            .selected_text(
                                self.settings
                                    .difficulty
                                    .map_or("Mixed".into(), |x| x.to_string()),
                            )
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.settings.difficulty, None, "Mixed");
                                for i in 1..=3 {
                                    ui.selectable_value(
                                        &mut self.settings.difficulty,
                                        Some(i),
                                        i.to_string(),
                                    );
                                }
                            });
                    });
                }
                if !self.paired {
                    cell(ui, 140., "Attempts per task", |ui| {
                        number(ui, &mut self.repeats, 1..=10, 1.);
                    });
                }
                if !fixed {
                    let label = if self.paired { "Fresh seed" } else { "Seed" };
                    let valid = self.seed.is_empty() || self.seed.parse::<u64>().is_ok();
                    cell(ui, 200., label, |ui| {
                        setting(ui, &mut self.seed, "Automatic", valid);
                    });
                }
            });
        }
        if self.provider.local() {
            let valid = self.accepts(&self.endpoint, |m, v| m.endpoint = v);
            ui.horizontal_wrapped(|ui| {
                cell(ui, 300., "Server address on this computer", |ui| {
                    let usual = if self.provider == Provider::Ollama {
                        "http://127.0.0.1:11434"
                    } else {
                        "http://127.0.0.1:8080"
                    };
                    setting(ui, &mut self.endpoint, usual, valid);
                });
            });
        }
        if self.provider.local() || self.provider.remote() {
            ui.horizontal_wrapped(|ui| {
                cell(ui, 140., "Output token cap", |ui| {
                    number(ui, &mut self.max_output, 1..=32768, 128.);
                });
                cell(ui, 140., "Retries", |ui| {
                    number(ui, &mut self.retries, 0..=3, 1.);
                });
                cell(ui, 140., "Timeout (s)", |ui| {
                    number(ui, &mut self.timeout, 1..=900, 10.);
                });
                let valid = self.accepts(&self.temperature, |m, v| m.temperature = v);
                cell(ui, 140., "Temperature", |ui| {
                    setting(ui, &mut self.temperature, "Default", valid);
                });
                let valid = self.accepts(&self.top_p, |m, v| m.top_p = v);
                cell(ui, 140., "Top p", |ui| {
                    setting(ui, &mut self.top_p, "Default", valid);
                });
                if matches!(
                    self.provider,
                    Provider::Openai | Provider::Compatible | Provider::Openrouter
                ) {
                    cell(ui, 140., "Reasoning effort", |ui| {
                        let chosen = match self.effort.as_str() {
                            "" => "Default",
                            effort => effort,
                        };
                        combo("effort")
                            .width(ui.available_width())
                            .selected_text(chosen)
                            .show_ui(ui, |ui| {
                                let mut choose = |effort: &str, name| {
                                    ui.selectable_value(&mut self.effort, effort.into(), name);
                                };
                                choose("", "Default");
                                for effort in EFFORTS {
                                    choose(effort, effort);
                                }
                            });
                    });
                }
            });
            caption(ui, "System prompt (optional, saved with the snapshot)");
            ui.add(text_area(&mut self.system, 2));
        }
    }

    /// The request cap is visible at authorization time, including on rechecks.
    pub fn limits(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = space::M;
            let valid = self.accepts(&self.max_requests, |m, v| m.max_requests = v);
            cell(ui, 150., "Max requests", |ui| {
                if setting(ui, &mut self.max_requests, "Full plan", valid) {
                    self.clear_permissions();
                }
            });
            if self.provider == Provider::Openrouter {
                let valid = self.accepts(&self.stop_at, |m, v| m.stop_at_usd = v);
                cell(ui, 190., "Stop after reported USD", |ui| {
                    if setting(ui, &mut self.stop_at, "Optional", valid) {
                        self.clear_permissions();
                    }
                });
            }
        });
        if self.provider == Provider::Openrouter && !self.stop_at.is_empty() {
            hint(
                ui,
                "Checked after each call. The last call may exceed this amount. Missing charges stop the run.",
            );
        }
    }

    /// The environment variable that may hold the key of a hosted provider.
    fn variable(&self) -> Option<&'static str> {
        match self.provider {
            Provider::Openai => Some("OPENAI_API_KEY"),
            Provider::Openrouter => Some("OPENROUTER_API_KEY"),
            Provider::Anthropic => Some("ANTHROPIC_API_KEY"),
            Provider::Gemini => Some("GEMINI_API_KEY"),
            _ => None,
        }
    }

    /// What a run still lacks, in words. For a hosted provider that is a key
    /// and the consent given on this visit. Nothing can start before `None`.
    pub fn missing(&self) -> Option<&'static str> {
        let name = self.variable()?;
        let present = std::env::var_os(name).is_some_and(|s| !s.is_empty());
        let key = present || !self.temporary.is_empty();
        match (key, self.consent) {
            (true, true) => None,
            (true, false) => Some("Still needs your authorization."),
            (false, true) => Some("Still needs an API key."),
            (false, false) => Some("Still needs an API key and your authorization."),
        }
    }

    /// The key, the spending terms and the consent, beside the button they
    /// unlock. Providers on this computer need none of them.
    pub fn authorize(&mut self, ui: &mut Ui, schedule: bool) {
        let Some(name) = self.variable() else {
            return;
        };
        let present = std::env::var_os(name).is_some_and(|s| !s.is_empty());
        field(ui, "Temporary API key", |ui| {
            let mut field = input(&mut *self.temporary)
                .password(true)
                .hint_text(if present {
                    "Use environment key"
                } else {
                    "Paste provider key"
                })
                .char_limit(4096)
                .desired_width(f32::INFINITY)
                .show(ui);
            field.state.clear_undoer();
            field.state.store(ui.ctx(), field.response.id);
            if field.response.changed() {
                self.clear_permissions();
            }
        });
        let entered = !self.temporary.is_empty();
        let source = if entered {
            "Temporary key, never saved".to_owned()
        } else if present {
            format!("Using {name} from the environment")
        } else {
            format!("Enter a key or set {name}")
        };
        small(ui, format!("{source}. Authentication is unchecked."));
        if !entered {
            // The consent below stays itself while this button comes and goes.
            ui.skip_ahead_auto_ids(1);
        } else if secondary(ui, "Clear key").clicked() {
            self.temporary = Default::default();
            self.clear_permissions();
        }
        ui.add_space(space::XS);
        // Spending terms stay in view at the point of decision.
        callout(
            ui,
            Tone::Warn,
            modelshot_engine::billing_note(self.provider),
        );
        ui.add_space(space::XS);
        // Consent starts unchecked on every visit and is never restored.
        ui.checkbox(
            &mut self.consent,
            if schedule {
                "I authorize sending prompts and paying for all runs in this schedule."
            } else {
                "I authorize sending these prompts and paying for this run."
            },
        );
    }
}

/// Where the reader's own questions come from.
pub enum Own {
    Saved(std::path::PathBuf),
    Write,
    File,
}

fn own_menu(ui: &mut Ui, saved: &[Saved]) -> Option<Own> {
    let mut chosen = None;
    ui.set_width(280.);
    ui.spacing_mut().item_spacing.y = 1.;
    if !saved.is_empty() {
        egui::ScrollArea::vertical()
            .max_height(7. * CONTROL)
            .show(ui, |ui| {
                for saved in saved.iter().filter(|s| s.questions.is_some()) {
                    if menu_item(ui, &saved.name, &saved.detail()).clicked() {
                        chosen = Some(Own::Saved(saved.path.clone()));
                    }
                }
            });
        setting_divider(ui);
    }
    if menu_item(ui, "Write a new benchmark", "").clicked() {
        chosen = Some(Own::Write);
    }
    if menu_item(ui, "Choose a file…", "").clicked() {
        chosen = Some(Own::File);
    }
    chosen
}

/// What the engine accepts as reasoning effort, in the words it records.
const EFFORTS: [&str; 5] = ["minimal", "low", "medium", "high", "xhigh"];

/// A text field as wide as its cell. True when its text changed.
fn setting(ui: &mut Ui, text: &mut String, hint: &str, valid: bool) -> bool {
    checked(ui, valid, |ui| {
        let field = input(text).hint_text(hint).desired_width(f32::INFINITY);
        ui.add(field).changed()
    })
}

pub fn provider_label(provider: Provider) -> &'static str {
    match provider {
        Provider::Mock => "Simulation (offline)",
        Provider::Manual => "Manual import",
        Provider::Compatible => "Local OpenAI-compatible",
        Provider::Ollama => "Ollama",
        Provider::Openai => "OpenAI",
        Provider::Gemini => "Google Gemini",
        Provider::Openrouter => "OpenRouter",
        Provider::Anthropic => "Anthropic",
    }
}

/// A name short enough for a tile, and what choosing it means.
fn tile_label(provider: Provider) -> (&'static str, &'static str) {
    match provider {
        Provider::Mock => (
            "Simulation",
            "Scripted answers produced on this computer. Nothing is sent and nothing is billed.",
        ),
        Provider::Manual => (
            "Manual import",
            "Collect the answers yourself and import them for grading. Modelshot sends nothing.",
        ),
        Provider::Compatible => (
            "Local server",
            "Any server on this computer with an OpenAI-compatible endpoint.",
        ),
        Provider::Ollama => ("Ollama", "The Ollama server on this computer."),
        Provider::Openai => ("OpenAI", "Prompts are sent to OpenAI with your API key."),
        Provider::Gemini => (
            "Google Gemini",
            "Prompts are sent to Google with your API key.",
        ),
        Provider::Openrouter => (
            "OpenRouter",
            "Prompts are sent to OpenRouter with your API key.",
        ),
        Provider::Anthropic => (
            "Anthropic",
            "Prompts are sent to Anthropic with your API key.",
        ),
    }
}

fn profile_label(name: &str) -> &str {
    match name {
        "perfect" => "All correct",
        "regressed" => "Some incorrect",
        "flaky" => "Some unavailable",
        _ => name,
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
        Some(name) => format!("{name}  ·  {provider}"),
        None => provider.to_owned(),
    }
}

/// A version as people write it, once with its v.
pub fn version_name(version: &str) -> String {
    let mut signs = version.chars();
    let marked =
        matches!(signs.next(), Some('v' | 'V')) && signs.next().is_some_and(|c| c.is_ascii_digit());
    if marked {
        version.to_owned()
    } else {
        format!("v{version}")
    }
}

pub fn preset_label(preset: Preset, extras: usize) -> (&'static str, String) {
    let name = match preset {
        Preset::Quick => "Quick",
        Preset::Standard => "Standard",
        Preset::Thorough => "Thorough",
    };
    (
        name,
        format!("{} questions", preset.per_track() * 2 + extras),
    )
}
