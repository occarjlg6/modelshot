use crate::{Result, style::*};
use eframe::egui::{self, Ui};
use modelshot_core::{
    bench::{Plan, Preset, Settings},
    study::{Model, Provider, Record, now_ms},
};
use modelshot_engine::{billing_note, ensure_private, storage::Preferences};
use std::path::PathBuf;

pub struct Editor {
    pub provider: Provider,
    pub name: String,
    pub settings: Settings,
    pub repeats: u8,
    pub seed: String,
    pack: Option<PathBuf>,
    preview: Option<(String, Option<String>, Plan)>,
    pub paired: bool,
    pub execute: bool,
    pub consent: bool,
    pub temporary: zeroize::Zeroizing<String>,
    pub system: String,
    endpoint: String,
    pub max_output: u32,
    temperature: String,
    top_p: String,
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
            pack: None,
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
        self.pack = None;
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
            if !self.max_requests.is_empty() {
                m.max_requests = Some(
                    self.max_requests
                        .parse()
                        .map_err(|_| "Maximum requests must be a positive whole number")?,
                );
            }
            if self.provider.local() && !self.endpoint.is_empty() {
                m.endpoint = Some(self.endpoint.clone());
            }
            if self.provider == Provider::Openrouter && !self.stop_at.is_empty() {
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

    /// Load data once, so the preview and capture see the same version
    /// even if the source file changes while the editor is open.
    pub fn select_pack(&mut self, path: PathBuf) -> Result<()> {
        let pack = modelshot_engine::load_pack(&path)?;
        self.use_pack(pack, path);
        Ok(())
    }

    pub fn use_pack(&mut self, pack: modelshot_core::bench::Pack, path: PathBuf) {
        self.paired = false;
        if pack.fixed() {
            self.seed.clear();
        }
        self.settings = Settings {
            pack: Some(pack),
            ..Default::default()
        };
        self.pack = Some(path);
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
                .map_err(|_| "Seed must be an unsigned 64-bit whole number")?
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
        let old = self.provider;
        ui.columns(2, |cols| {
            label(&mut cols[0], "PROVIDER");
            let w = cols[0].available_width();
            egui::ComboBox::from_id_salt("provider")
                .width(w)
                .selected_text(self.provider.name())
                .show_ui(&mut cols[0], |ui| {
                    for p in [
                        Provider::Mock,
                        Provider::Manual,
                        Provider::Ollama,
                        Provider::Compatible,
                        Provider::Openai,
                        Provider::Openrouter,
                        Provider::Anthropic,
                        Provider::Gemini,
                    ] {
                        ui.selectable_value(&mut self.provider, p, p.name());
                    }
                });
            if old != self.provider {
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
                label(&mut cols[1], "SIMULATED PROFILE");
                let w = cols[1].available_width();
                egui::ComboBox::from_id_salt("profile")
                    .width(w)
                    .selected_text(&self.name)
                    .show_ui(&mut cols[1], |ui| {
                        for profile in ["perfect", "regressed", "flaky"] {
                            ui.selectable_value(&mut self.name, profile.to_owned(), profile);
                        }
                    });
            } else {
                label(&mut cols[1], "MODEL IDENTIFIER");
                cols[1].add(
                    egui::TextEdit::singleline(&mut self.name)
                        .hint_text("Model ID only")
                        .desired_width(f32::INFINITY),
                );
            }
        });
        if self.provider.local() {
            ui.horizontal(|ui| {
                ui.label("Loopback origin");
                ui.add(egui::TextEdit::singleline(&mut self.endpoint).hint_text(
                    if self.provider == Provider::Ollama {
                        "http://127.0.0.1:11434"
                    } else {
                        "http://127.0.0.1:8080"
                    },
                ));
            });
        }
        if self.provider.local() || self.provider.remote() {
            egui::CollapsingHeader::new("Generation and request limits").show(ui, |ui| {
                egui::Grid::new("parameters")
                    .num_columns(4)
                    .spacing([12., 8.])
                    .show(ui, |ui| {
                        ui.label("Output token cap");
                        ui.add_sized(
                            [110., 30.],
                            egui::DragValue::new(&mut self.max_output).range(1..=32768),
                        );
                        ui.label("Max requests");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.max_requests)
                                .hint_text("Full plan")
                                .desired_width(103.),
                        );
                        ui.end_row();
                        ui.label("Temperature");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.temperature)
                                .hint_text("Default")
                                .desired_width(103.),
                        );
                        ui.label("Top p");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.top_p)
                                .hint_text("Default")
                                .desired_width(103.),
                        );
                        ui.end_row();
                        ui.label("Timeout (s)");
                        ui.add(egui::DragValue::new(&mut self.timeout).range(1..=900));
                        ui.label("Retries");
                        ui.add(egui::DragValue::new(&mut self.retries).range(0..=3));
                        ui.end_row();
                    });
                if matches!(
                    self.provider,
                    Provider::Openai | Provider::Compatible | Provider::Openrouter
                ) {
                    ui.horizontal(|ui| {
                        ui.label("Reasoning effort");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.effort)
                                .hint_text("e.g. low, medium, high"),
                        );
                    });
                }
                ui.label("System prompt (optional, stored with the run)");
                ui.add(
                    egui::TextEdit::multiline(&mut self.system)
                        .desired_width(f32::INFINITY)
                        .desired_rows(2),
                );
            });
        }
        if self.provider == Provider::Openrouter {
            ui.horizontal(|ui| {
                ui.label("Stop after reported USD");
                ui.add(
                    egui::TextEdit::singleline(&mut self.stop_at)
                        .hint_text("Optional")
                        .desired_width(90.),
                );
            });
            hint(
                ui,
                "Post-call threshold. One request may exceed it. Missing spending data stops further calls when set.",
            );
        }
        hint(ui, billing_note(self.provider));
        if self.provider.remote() {
            let name = match self.provider {
                Provider::Openai => "OPENAI_API_KEY",
                Provider::Openrouter => "OPENROUTER_API_KEY",
                Provider::Anthropic => "ANTHROPIC_API_KEY",
                _ => "GEMINI_API_KEY",
            };
            let present = std::env::var_os(name).is_some_and(|s| !s.is_empty());
            ui.horizontal_wrapped(|ui| {
                ui.label("Temporary API key");
                let mut field = egui::TextEdit::singleline(&mut *self.temporary)
                    .password(true)
                    .hint_text(if present {
                        "Use environment key"
                    } else {
                        "Paste provider key"
                    })
                    .char_limit(4096)
                    .show(ui);
                field.state.clear_undoer();
                field.state.store(ui.ctx(), field.response.id);
                if field.response.changed() {
                    self.consent = false;
                }
                if ui.button("Clear key").clicked() {
                    self.temporary = Default::default();
                    self.consent = false;
                }
            });
            hint(
                ui,
                "Used for this capture or schedule only. Cleared on dispatch or provider change. Never saved. Authentication is unchecked.",
            );
            let entered = !self.temporary.is_empty();
            ui.colored_label(
                if present || entered { ACCENT } else { BAD },
                format!(
                    "{name} {}",
                    if entered {
                        "temporary key entered"
                    } else if present {
                        "detected in environment"
                    } else {
                        "missing from this app's environment"
                    }
                ),
            );
            ui.checkbox(&mut self.consent,"Allow sending these prompts and spending on my provider account for this operation.");
        }
    }

    pub fn suite_ui(&mut self, ui: &mut Ui, has_baseline: bool, fixed_baseline: bool) -> bool {
        let mut pick = false;
        if has_baseline {
            ui.checkbox(
                &mut self.paired,
                "Recheck pinned baseline with identical Replay prompts",
            );
        }
        if !self.paired {
            if let Some(path) = &self.pack {
                let text = format!("Benchmark pack  {}", path.display());
                ui.horizontal(|ui| {
                    ui.label(text);
                    if ui.button("Use built-in").clicked() {
                        self.pack = None;
                        self.settings.pack = None;
                        self.clear_permissions();
                    }
                });
            } else {
                ui.horizontal_wrapped(|ui| {
                    for (preset, name) in [
                        (Preset::Quick, "Quick · 6 Replay + 6 Fresh"),
                        (Preset::Standard, "Standard · 25 Replay + 25 Fresh"),
                        (Preset::Thorough, "Thorough · 50 Replay + 50 Fresh"),
                    ] {
                        ui.selectable_value(&mut self.settings.preset, preset, name);
                    }
                    pick = ui.button("Choose pack…").clicked();
                });
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut self.settings.writing, "Written rubric");
                    if ui
                        .checkbox(&mut self.settings.code, "Rust submission")
                        .changed()
                    {
                        self.execute = false;
                    }
                    ui.checkbox(&mut self.settings.repository, "Multi-file repair");
                    ui.label("Difficulty");
                    egui::ComboBox::from_id_salt("level")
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
        }
        ui.horizontal_wrapped(|ui| {
            if !(if self.paired {
                fixed_baseline
            } else {
                self.settings.pack.as_ref().is_some_and(|p| p.fixed())
            }) {
                ui.label(if self.paired { "Fresh seed" } else { "Seed" });
                ui.add(
                    egui::TextEdit::singleline(&mut self.seed)
                        .hint_text("Automatic")
                        .desired_width(170.),
                );
            }
            if !self.paired {
                ui.label("Attempts per task");
                ui.add(egui::DragValue::new(&mut self.repeats).range(1..=10));
            }
        });
        if self.settings.code && self.pack.is_none() {
            ui.checkbox(
                &mut self.execute,
                "Run Rust submissions only with verified Docker limits",
            );
        }
        pick
    }
}
