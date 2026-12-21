use crate::{Result, style::*, widgets::*};
use eframe::egui::{self, Ui};
use modelshot_core::{
    bench::{Plan, Preset, Settings},
    study::{Model, Provider, Record, now_ms},
};
use modelshot_engine::{ensure_private, storage::Preferences};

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
            cols[0].spacing_mut().item_spacing.y = 5.;
            cols[1].spacing_mut().item_spacing.y = 5.;
            field_label(&mut cols[0], "Provider");
            combo("provider")
                .height(385.)
                .width(cols[0].available_width())
                .selected_text(provider_label(self.provider))
                .show_ui(&mut cols[0], |ui| {
                    for p in [
                        Provider::Mock,
                        Provider::Anthropic,
                        Provider::Openai,
                        Provider::Gemini,
                        Provider::Openrouter,
                        Provider::Ollama,
                        Provider::Compatible,
                        Provider::Manual,
                    ] {
                        ui.selectable_value(&mut self.provider, p, provider_label(p));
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
                field_label(&mut cols[1], "Simulated responses");
                combo("profile")
                    .width(cols[1].available_width())
                    .selected_text(profile_label(&self.name))
                    .show_ui(&mut cols[1], |ui| {
                        for profile in ["perfect", "regressed", "flaky"] {
                            ui.selectable_value(
                                &mut self.name,
                                profile.to_owned(),
                                profile_label(profile),
                            );
                        }
                    });
            } else {
                let manual = self.provider == Provider::Manual;
                field_label(
                    &mut cols[1],
                    if manual {
                        "Model name"
                    } else {
                        "Model identifier"
                    },
                );
                cols[1].add(
                    input(&mut self.name)
                        .hint_text(if manual {
                            "Label for imported answers"
                        } else {
                            "Exact model ID"
                        })
                        .desired_width(f32::INFINITY),
                );
            }
        });
        // One plain sentence on where the prompts go, before any choice is made.
        let name = provider_label(self.provider);
        let note = match self.provider {
            Provider::Mock => {
                "Scripted answers produced on this computer. Nothing is sent and nothing is billed.".to_owned()
            }
            Provider::Manual => {
                "You collect the answers yourself and import them for grading. Modelshot sends nothing.".to_owned()
            }
            p if p.local() => {
                "Requests go to a model server on this computer. You review them before anything is sent.".to_owned()
            }
            _ => format!(
                "Prompts are sent to {name}, which may charge your account. You review the requests and limits before anything is sent."
            ),
        };
        hint(ui, note);
    }

    pub fn benchmark_ui(&mut self, ui: &mut Ui) -> bool {
        if let Some(pack) = &self.settings.pack {
            let name = format!("{} · v{}", pack.name, pack.version);
            let detail = format!(
                "{} problems · {}",
                pack.families.len(),
                if pack.fixed() {
                    "fixed questions"
                } else {
                    "rotating variants"
                }
            );
            let mut builtin = false;
            egui::Frame::new()
                .fill(SURFACE)
                .stroke(egui::Stroke::new(1.0_f32, LINE_STRONG))
                .corner_radius(8)
                .inner_margin(egui::Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        ui.label(name);
                        ui.label(egui::RichText::new(detail).size(13.).color(MUTED));
                        builtin = quiet(ui, "Use built-in")
                            .on_hover_text(
                                "Return to the built-in Quick, Standard and Thorough benchmarks.",
                            )
                            .clicked();
                    });
                });
            if builtin {
                self.settings.pack = None;
                self.clear_permissions();
            }
            return false;
        }
        let extras = [
            self.settings.code,
            self.settings.writing,
            self.settings.repository,
        ]
        .into_iter()
        .filter(|v| *v)
        .count()
            * 2;
        let gap = ui.spacing().item_spacing.x;
        let width = ((ui.available_width() - 2. * gap) / 3.).floor().max(96.);
        ui.horizontal(|ui| {
            for preset in [Preset::Quick, Preset::Standard, Preset::Thorough] {
                let (name, detail) = preset_label(preset, extras);
                if tile(ui, width, self.settings.preset == preset, name, &detail).clicked() {
                    self.settings.preset = preset;
                }
            }
        });
        let mut pick = false;
        ui.horizontal_wrapped(|ui| {
            hint(
                ui,
                "More questions take longer and give narrower uncertainty.",
            );
            pick = ui
                .link(egui::RichText::new("Choose pack…").size(13.))
                .on_hover_text("Use your own benchmark file instead of a built-in one.")
                .clicked();
        });
        pick
    }

    pub fn advanced(&mut self, ui: &mut Ui, scheduling: bool, fixed: bool) {
        ui.spacing_mut().item_spacing.x = space::M;
        if !scheduling {
            if !self.paired && self.settings.pack.is_none() {
                field_label(ui, "Extra tasks · each adds two questions");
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
                        number(ui, &mut self.repeats, 1..=10);
                    });
                }
                if !fixed {
                    let label = if self.paired { "Fresh seed" } else { "Seed" };
                    cell(ui, 200., label, |ui| {
                        ui.add(
                            input(&mut self.seed)
                                .hint_text("Automatic")
                                .desired_width(f32::INFINITY),
                        );
                    });
                }
            });
        }
        if self.provider.local() {
            ui.horizontal_wrapped(|ui| {
                cell(ui, 300., "Loopback origin", |ui| {
                    ui.add(
                        input(&mut self.endpoint)
                            .hint_text(if self.provider == Provider::Ollama {
                                "http://127.0.0.1:11434"
                            } else {
                                "http://127.0.0.1:8080"
                            })
                            .desired_width(f32::INFINITY),
                    );
                });
            });
        }
        if self.provider.local() || self.provider.remote() {
            ui.horizontal_wrapped(|ui| {
                cell(ui, 140., "Output token cap", |ui| {
                    number(ui, &mut self.max_output, 1..=32768);
                });
                cell(ui, 140., "Retries", |ui| {
                    number(ui, &mut self.retries, 0..=3);
                });
                cell(ui, 140., "Timeout (s)", |ui| {
                    number(ui, &mut self.timeout, 1..=900);
                });
                cell(ui, 140., "Temperature", |ui| {
                    ui.add(
                        input(&mut self.temperature)
                            .hint_text("Default")
                            .desired_width(f32::INFINITY),
                    );
                });
                cell(ui, 140., "Top p", |ui| {
                    ui.add(
                        input(&mut self.top_p)
                            .hint_text("Default")
                            .desired_width(f32::INFINITY),
                    );
                });
                if matches!(
                    self.provider,
                    Provider::Openai | Provider::Compatible | Provider::Openrouter
                ) {
                    cell(ui, 140., "Reasoning effort", |ui| {
                        ui.add(
                            input(&mut self.effort)
                                .hint_text("Default")
                                .desired_width(f32::INFINITY),
                        );
                    });
                }
            });
            field_label(ui, "System prompt (optional, saved with the snapshot)");
            ui.add(text_area(&mut self.system, 2));
        }
    }

    /// The request cap is visible at authorization time, including on rechecks.
    pub fn limits(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = space::M;
            cell(ui, 150., "Max requests", |ui| {
                if ui
                    .add(
                        input(&mut self.max_requests)
                            .hint_text("Full plan")
                            .desired_width(f32::INFINITY),
                    )
                    .changed()
                {
                    self.clear_permissions();
                }
            });
            if self.provider == Provider::Openrouter {
                cell(ui, 190., "Stop after reported USD", |ui| {
                    if ui
                        .add(
                            input(&mut self.stop_at)
                                .hint_text("Optional")
                                .desired_width(f32::INFINITY),
                        )
                        .changed()
                    {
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

    pub fn authorize(&mut self, ui: &mut Ui, schedule: bool) -> bool {
        let name = match self.provider {
            Provider::Openai => "OPENAI_API_KEY",
            Provider::Openrouter => "OPENROUTER_API_KEY",
            Provider::Anthropic => "ANTHROPIC_API_KEY",
            Provider::Gemini => "GEMINI_API_KEY",
            _ => return true,
        };
        let present = std::env::var_os(name).is_some_and(|s| !s.is_empty());
        ui.add_space(space::XS);
        card(ui, |ui| {
            heading(ui, "Authorize");
            ui.add_space(2.);
            field_label(ui, "Temporary API key");
            ui.horizontal(|ui| {
                let width = (ui.available_width() - 96.).clamp(160., 380.);
                let mut field = input(&mut *self.temporary)
                    .password(true)
                    .hint_text(if present {
                        "Use environment key"
                    } else {
                        "Paste provider key"
                    })
                    .char_limit(4096)
                    .desired_width(width)
                    .show(ui);
                field.state.clear_undoer();
                field.state.store(ui.ctx(), field.response.id);
                if field.response.changed() {
                    self.clear_permissions();
                }
                if !self.temporary.is_empty() && secondary(ui, "Clear key").clicked() {
                    self.temporary = Default::default();
                    self.clear_permissions();
                }
            });
            let entered = !self.temporary.is_empty();
            let source = if entered {
                "Temporary key · never saved".to_owned()
            } else if present {
                format!("Using {name} from the environment")
            } else {
                format!("Enter a key or set {name}")
            };
            hint(ui, format!("{source}. Authentication is unchecked."));
            ui.add_space(space::XS);
            divider(ui);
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
            self.consent && (entered || present)
        })
    }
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

fn profile_label(name: &str) -> &str {
    match name {
        "perfect" => "All correct",
        "regressed" => "Some incorrect",
        "flaky" => "Some unavailable",
        _ => name,
    }
}

fn preset_label(preset: Preset, extras: usize) -> (&'static str, String) {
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
