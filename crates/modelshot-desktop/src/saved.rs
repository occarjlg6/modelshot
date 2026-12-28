//! Models and settings profiles that the reader keeps by name: the choices in
//! the forms and the two dialogs that manage them. Choosing one fills a form.
//! It contacts nobody, and it never brings back a key or a permission.
use super::*;
use crate::brands::Mark;
use crate::editor::{effort, provider_label, setting, shown};
use crate::icons::{self, Icon};
use crate::overlay::Dialog;
use crate::steps::{self, Step};
use eframe::egui::{self, Align, Id, Layout, Ui};
use modelshot_core::{
    bench::Plan,
    study::{EFFORTS, MAX_OUTPUT},
};
use modelshot_engine::names;
use modelshot_engine::saved::{Applied, Profile, Raised, Saved, SavedModel, raised};

/// The order of the provider tiles.
const PROVIDERS: [Provider; 7] = [
    Provider::Anthropic,
    Provider::Openai,
    Provider::Gemini,
    Provider::Openrouter,
    Provider::Ollama,
    Provider::Compatible,
    Provider::Manual,
];

/// What is kept, and what the reader is doing with it.
#[derive(Default)]
pub(super) struct Shelf {
    pub data: Saved,
    /// Why the file cannot be used, in English. It stays as it is until it is
    /// put aside.
    pub problem: Option<String>,
    model: Option<ModelForm>,
    profile: Option<ProfileForm>,
    /// The entry deleted last, while the dialog stays open.
    deleted: Option<Deleted>,
    /// It was deleted with the keyboard, which goes on at Undo.
    undoing: bool,
    error: Option<String>,
    /// How many forms have been opened.
    forms: u32,
}

#[derive(Clone)]
enum Deleted {
    Model(SavedModel),
    Profile(Profile),
}

struct ModelForm {
    old: SavedModel,
    alias: String,
    id: String,
    endpoint: String,
    /// It has just opened, so the cursor goes to the alias.
    opened: bool,
    /// Its fields are new, so Undo does not bring the words of another entry.
    number: u32,
}

/// The fields of a profile as text. An empty one leaves the setting out.
struct ProfileForm {
    /// The profile being edited, or nothing for a new one.
    old: Option<Profile>,
    name: String,
    output: String,
    requests: String,
    retries: String,
    timeout: String,
    temperature: String,
    top_p: String,
    effort: String,
    /// Starts off for a new profile, whatever the form behind it holds.
    include: bool,
    system: String,
    /// It has just opened, so the cursor goes to the name.
    opened: bool,
    /// The same as for a model.
    number: u32,
}

impl ProfileForm {
    fn new(old: Option<Profile>, from: &Profile, system: String, number: u32) -> Self {
        fn text(value: Option<impl ToString>) -> String {
            value.map(|v| v.to_string()).unwrap_or_default()
        }
        Self {
            old,
            name: from.name.clone(),
            output: text(from.max_output_tokens),
            requests: text(from.max_requests),
            retries: text(from.retries),
            timeout: text(from.timeout_seconds),
            temperature: from.temperature.map(shown).unwrap_or_default(),
            top_p: from.top_p.map(shown).unwrap_or_default(),
            effort: from.reasoning_effort.clone().unwrap_or_default(),
            include: from.system_prompt.is_some(),
            system: from.system_prompt.clone().unwrap_or(system),
            opened: true,
            number,
        }
    }

    fn read(&self) -> Result<Profile> {
        fn value<T: std::str::FromStr>(text: &str, name: &str) -> Result<Option<T>> {
            match text.trim() {
                "" => Ok(None),
                text => match text.parse() {
                    Ok(value) => Ok(Some(value)),
                    Err(_) => {
                        Err(t!("{setting} is not a number that can be used", setting = name).into())
                    }
                },
            }
        }
        if self.include && self.system.trim().is_empty() {
            return Err(t!("Write the system prompt or leave it out").into());
        }
        Ok(Profile {
            name: self.name.trim().into(),
            max_output_tokens: value(&ungrouped(&self.output), t!("Output token cap"))?,
            max_requests: value(&ungrouped(&self.requests), t!("Max requests"))?,
            retries: value(&self.retries, t!("Retries"))?,
            timeout_seconds: value(&self.timeout, t!("Timeout" as setting))?,
            temperature: value(&typed(&self.temperature), t!("Temperature"))?,
            top_p: value(&typed(&self.top_p), t!("Top p"))?,
            reasoning_effort: (!self.effort.is_empty()).then(|| self.effort.clone()),
            system_prompt: self.include.then(|| self.system.clone()),
        })
    }
}

/// What a click in one of the dialogs asks for.
enum Ask {
    UseModel(SavedModel),
    EditModel(SavedModel),
    ChangeModel(SavedModel, Option<SavedModel>),
    UseProfile(Profile),
    EditProfile(Option<Profile>, Profile, String),
    ChangeProfile(Profile, Option<Profile>),
    AddProfile(Profile),
    Undo,
    /// A form that cannot be saved yet, and why.
    Refuse(String),
    Cancel,
    StartOver,
}

impl Shelf {
    pub fn load(home: &Home) -> Self {
        let mut shelf = Self::default();
        shelf.refresh(home);
        shelf
    }

    /// Read the file again. Another window may have changed it.
    pub fn refresh(&mut self, home: &Home) {
        match home.saved() {
            Ok(data) => {
                self.data = data;
                self.problem = None;
            }
            Err(e) => {
                self.data = Saved::default();
                self.problem = Some(e.to_string());
            }
        }
    }

    /// What the open form is for, as the title of its dialog.
    pub fn form_title(&self) -> Option<&'static str> {
        if self.model.is_some() {
            return Some(t!("Edit saved model"));
        }
        let form = self.profile.as_ref()?;
        Some(match form.old {
            Some(_) => t!("Edit profile"),
            None => t!("New profile"),
        })
    }

    /// The dialog of the entry being edited.
    pub fn form_dialog(&self) -> Option<Dialog> {
        let model = self.model.as_ref().map(|_| Dialog::Models);
        model.or(self.profile.as_ref().map(|_| Dialog::Profiles))
    }

    /// Whether an entry is being edited.
    pub fn in_form(&self) -> bool {
        self.model.is_some() || self.profile.is_some()
    }

    /// Leave the entry being edited. True when there was one.
    pub fn leave_form(&mut self) -> bool {
        self.error = None;
        self.model.take().is_some() | self.profile.take().is_some()
    }
}

impl App {
    /// Refuse to keep text that contains a key typed in this session: the ones
    /// of the form, or the one a running schedule holds. The engine checks the
    /// keys of the environment by itself.
    pub(super) fn free_of_keys(
        &self,
        check: impl Fn(
            &modelshot_engine::SessionKey,
        ) -> std::result::Result<(), modelshot_engine::Error>,
    ) -> Result<()> {
        for key in self.connections.entered() {
            check(&key)?;
        }
        if let Some(key) = self.timer.as_ref().and_then(|t| t.key.as_ref()) {
            check(key)?;
        }
        Ok(())
    }

    pub(super) fn open_shelf(&mut self, dialog: Dialog) {
        self.shelf.leave_form();
        self.shelf.deleted = None;
        self.shelf.refresh(&self.home);
        self.shell.dialog = Some(dialog);
    }

    /// The saved models of every provider in one list, above the tiles that
    /// it can change.
    pub(super) fn saved_models(&mut self, ui: &mut Ui) {
        if self.shelf.problem.is_some() {
            callout_with(
                ui,
                Tone::Warn,
                t!("The saved models and profiles cannot be read."),
                |ui| {
                    if quiet(ui, t!("Details"))
                        .about(ui, Topic::SavedModels)
                        .clicked()
                    {
                        self.open_shelf(Dialog::Models);
                    }
                },
            );
            return;
        }
        if self.shelf.data.models().is_empty() {
            return;
        }
        let now = self.editor.as_saved();
        let known = self.shelf.data.models().iter().find(|m| m.same(&now));
        let shown = known.map_or(t!("Choose a saved model").into(), titled);
        // Names often differ only in the middle or at the end.
        let line = |ui: &Ui, model: &SavedModel, room: f32| {
            let models = self.shelf.data.models().iter();
            let others = models.filter(|m| m.provider == model.provider && *m != model);
            let others: Vec<String> = others.map(titled).collect();
            let font = egui::TextStyle::Button.resolve(ui.style());
            let ink = egui::Color32::PLACEHOLDER;
            ends_apart(ui, &titled(model), &others, font, ink, room)
        };
        let mut chosen = None;
        let mut manage = false;
        ui.horizontal(|ui| {
            // The sign and the button stand beside the choice.
            let button = text_width(ui, t!("Manage…"), medium(size::BODY)) + 18.;
            let beside = help::SIDE + button + 2. * ui.spacing().item_spacing.x;
            let room = (ui.available_width() - beside.max(134.)).clamp(160., 420.);
            let padding = 2. * ui.spacing().button_padding.x;
            let choice = |ui: &mut Ui| {
                // The width of a list is only its least one.
                ui.set_max_width(room);
                let list = combo("saved-model").width(room).truncate();
                list.selected_text(shown).height(320.).show_list(ui, |ui| {
                    ui.set_max_width(room);
                    for provider in PROVIDERS {
                        let models = self.shelf.data.models().iter();
                        let mut models = models.filter(|m| m.provider == provider).peekable();
                        if models.peek().is_none() {
                            continue;
                        }
                        group(ui, provider);
                        for model in models {
                            let on = model.same(&now);
                            let text = line(ui, model, ui.available_width() - padding);
                            let entry = ui.add(egui::Button::selectable(on, text));
                            let role = egui::Role::Button;
                            entry.widget_info(|| {
                                egui::WidgetInfo::selected(role, true, on, titled(model))
                            });
                            if entry.on_hover_text(titled(model)).clicked() {
                                chosen = Some(model.clone());
                            }
                        }
                    }
                    help::explains(ui, ui.min_rect(), Topic::SavedModels);
                    if chosen.is_some() {
                        ui.close();
                    }
                });
            };
            ui.scope(choice);
            help::sign(ui, Topic::SavedModels);
            manage = quiet(ui, t!("Manage…")).clicked();
        })
        .response
        .about(ui, Topic::SavedModels);
        if let Some(model) = chosen {
            self.editor.use_model(&model);
            self.status = None;
        }
        if manage {
            self.open_shelf(Dialog::Models);
        }
        ui.add_space(space::XS);
    }

    /// Keep the model in the form, or tell that it is already kept.
    pub(super) fn keep_model(&mut self, ui: &mut Ui) {
        if self.editor.provider == Provider::Mock || self.shelf.problem.is_some() {
            return;
        }
        let now = self.editor.as_saved();
        let known = self.shelf.data.models().iter().find(|m| m.same(&now));
        let known = known.cloned();
        let mut save = false;
        let mut edit = false;
        ui.horizontal(|ui| match &known {
            Some(model) => {
                let c = colors(ui);
                icons::icon(ui, Icon::Check, 14., c.good);
                let text = match &model.alias {
                    Some(alias) => t!("Saved as {alias}" as model, alias),
                    None => t!("Saved on this computer" as model).into(),
                };
                // The button keeps its place beside a long alias.
                let font = regular(size::SMALL);
                let button = truncated(ui, t!("Edit…"), medium(size::BODY), c.ink, f32::INFINITY);
                let room = ui.available_width() - button.size().x - 48.;
                let line = ends(ui, &text, font, c.muted, room.max(80.));
                let cut = line.text() != text;
                let line = ui.label(line);
                if cut {
                    line.on_hover_text(text);
                }
                edit = quiet(ui, t!("Edit…")).clicked();
            }
            // Modelshot never asks a model whose answers are imported.
            None if now.provider == Provider::Manual => {}
            None => {
                let named = !now.id.is_empty() && !modelshot_engine::keys::is_key(&now.id);
                ui.add_enabled_ui(named, |ui| {
                    save = Push::new(Look::Quiet, t!("Save this model"))
                        .icon(Icon::Plus)
                        .show(ui)
                        .on_hover_text(t!(
                            "Keep it on this computer for later runs. No key is saved."
                        ))
                        .clicked();
                });
            }
        })
        .response
        .about(ui, Topic::SavedModels);
        if save {
            let result = self
                .free_of_keys(|key| key.check(&now))
                .and_then(|()| Ok(self.home.save_model(now)?));
            match result {
                Ok(data) => {
                    self.shelf.data = data;
                    self.status = None;
                }
                Err(e) => self.status = Some((sentence(&e.to_string()), true)),
            }
        }
        if edit && let Some(model) = known {
            self.open_shelf(Dialog::Models);
            self.ask(Ask::EditModel(model));
        }
    }

    /// Say that a system prompt stayed out when the provider changed, and
    /// offer it. Another provider would read it, so that is asked.
    pub(super) fn prompt_left_behind(&mut self, ui: &mut Ui) {
        let Some(from) = self.editor.left_behind() else {
            return;
        };
        let mut bring = false;
        let text = t!(
            "The system prompt was for {old_provider}. {new_provider} does not get it.",
            old_provider = editor::tile_label(from).0,
            new_provider = editor::tile_label(self.editor.provider).0
        );
        ui.add_space(space::XS);
        help::about(ui, Topic::SystemPrompt, |ui| {
            callout_with(ui, Tone::Neutral, &text, |ui| {
                bring = secondary(ui, t!("Send it here too")).clicked();
            });
        });
        if bring {
            self.editor.bring_along();
        }
    }

    /// The choice of a profile above the settings it fills, and what that
    /// choice means for the benchmark in the form.
    pub(super) fn profile_ui(&mut self, ui: &mut Ui, scheduling: bool, base: Option<&Record>) {
        let provider = self.editor.provider;
        if !provider.local() && !provider.remote() || self.shelf.problem.is_some() {
            return;
        }
        // The entry may have been changed or deleted in another window.
        let known = |p: &Profile| self.shelf.data.profile(&p.name) == Some(p);
        let follows = self.editor.follows() && self.editor.profile.as_ref().is_none_or(known);
        let shown = match &self.editor.profile {
            Some(profile) if follows => profile.name.clone(),
            Some(profile) => t!("{profile}, changed", profile = profile.name),
            None if self.editor.plain() => t!("Default settings").into(),
            None => t!("Your own settings").into(),
        };
        let mut chosen = None;
        let mut keep = false;
        let mut manage = false;
        let row = |ui: &mut Ui| {
            ui.spacing_mut().item_spacing.x = space::S;
            combo("settings-profile")
                .width(240.)
                .truncate()
                .selected_text(&shown)
                .height(320.)
                .show_list(ui, |ui| {
                    ui.set_max_width(320.);
                    let named = |p: &Profile| self.editor.profile.as_ref() == Some(p) && follows;
                    let plain = self.editor.profile.is_none() && self.editor.plain();
                    if ui.selectable_label(plain, t!("Default settings")).clicked() {
                        chosen = Some(None);
                    }
                    for profile in self.shelf.data.profiles() {
                        let label =
                            egui::Button::selectable(named(profile), &profile.name).truncate();
                        if ui.add(label).on_hover_text(summary(profile)).clicked() {
                            chosen = Some(Some(profile.clone()));
                        }
                    }
                    help::explains(ui, ui.min_rect(), Topic::Profiles);
                    if chosen.is_some() {
                        ui.close();
                    }
                });
            keep = secondary(ui, t!("Save as profile…")).clicked();
            manage = quiet(ui, t!("Manage…")).clicked();
        };
        field(ui, (t!("Settings profile"), Topic::Profiles), |ui| {
            ui.horizontal_wrapped(row)
        });
        if let Some(profile) = chosen {
            self.editor.use_profile(profile.as_ref());
            self.status = None;
        }
        let mut notes = Vec::new();
        if let Some(profile) = &self.editor.profile {
            hint(ui, sets(profile));
            let applied = profile.apply(&self.editor.request());
            notes.extend(left_out(&applied, provider));
        }
        notes.extend(lifted(&self.editor.raised()));
        if self.editor.profile.is_some() {
            let request = self.editor.request();
            let plan = if scheduling {
                base.map(|r| &r.run().plan)
            } else {
                self.editor.preview(base).ok()
            };
            notes.extend(plan.and_then(|plan| uncovered(&request, plan)));
        }
        if !notes.is_empty() {
            callout(ui, Tone::Warn, &notes.join(" "));
        }
        ui.add_space(space::XS);
        if keep {
            let request = self.editor.request();
            self.open_shelf(Dialog::Profiles);
            let system = request.system_prompt.clone().unwrap_or_default();
            self.ask(Ask::EditProfile(None, Profile::of("", &request), system));
        } else if manage {
            self.open_shelf(Dialog::Profiles);
        }
    }

    pub(super) fn models_dialog(&mut self, ui: &mut Ui) {
        if let Some(form) = &mut self.shelf.model {
            let error = self.shelf.error.clone();
            if let Some(ask) = model_form(ui, form, error.as_deref()) {
                self.ask(ask);
            }
            return;
        }
        hint(
            ui,
            t!("Exact identifiers for later runs. Keys and permissions are never saved."),
        );
        let cursor = std::mem::take(&mut self.shelf.undoing);
        let notices = |ui: &mut Ui| self.shelf_notices(ui, cursor);
        let mut ask = help::about(ui, Topic::SavedModels, notices);
        if self.shelf.problem.is_none() && self.shelf.data.models().is_empty() {
            nothing(
                ui,
                t!("No saved models yet"),
                &t!(
                    "Enter a model in {new_snapshot} and choose {save_this_model}.",
                    new_snapshot = t!("New snapshot"),
                    save_this_model = t!("Save this model")
                ),
            );
        }
        let now = self.editor.as_saved();
        let data = &self.shelf.data;
        scrolling(ui, Topic::SavedModels, |ui| {
            let mut first = true;
            for provider in PROVIDERS {
                for model in data.models() {
                    if model.provider != provider {
                        continue;
                    }
                    if !std::mem::take(&mut first) {
                        list_divider(ui);
                    }
                    // Named after the model. With a number, the row that moves
                    // up after a deletion would take the next click.
                    ui.push_id(("model", row_key(model)), |ui| {
                        if let Some(asked) = model_row(ui, model, model.same(&now)) {
                            ask = Some(asked);
                        }
                    });
                }
            }
        });
        if let Some(ask) = ask {
            self.ask_from(ui, ask);
        }
    }

    pub(super) fn profiles_dialog(&mut self, ui: &mut Ui) {
        if let Some(form) = &mut self.shelf.profile {
            let error = self.shelf.error.clone();
            let ask = ui.push_id(form.number, |ui| profile_form(ui, form, error.as_deref()));
            if let Some(ask) = ask.inner {
                self.ask(ask);
            }
            return;
        }
        hint(
            ui,
            t!("Settings for any model and benchmark. Keys and permissions are never saved."),
        );
        let cursor = std::mem::take(&mut self.shelf.undoing);
        let notices = |ui: &mut Ui| self.shelf_notices(ui, cursor);
        let mut ask = help::about(ui, Topic::Profiles, notices);
        if self.shelf.problem.is_none() && self.shelf.data.profiles().is_empty() {
            nothing(
                ui,
                t!("No profiles yet"),
                t!("A profile keeps limits and generation settings under a name."),
            );
        }
        // Shown for the model and the benchmark that stand in the form now.
        let request = self.editor.request();
        let base = self.baseline.clone();
        let base = base.as_deref().and_then(Opened::study);
        let data = &self.shelf.data;
        let profiles = data.profiles();
        let applied = profiles.iter().map(|p| self.editor.with_profile(Some(p)));
        let applied: Vec<_> = applied.collect();
        let plan = self.editor.preview(base).ok();
        scrolling(ui, Topic::Profiles, |ui| {
            for (i, (profile, applied)) in profiles.iter().zip(&applied).enumerate() {
                if i > 0 {
                    list_divider(ui);
                }
                let id = Id::unique(("profile", &profile.name));
                fold(
                    ui,
                    id,
                    &profile.name,
                    profiles.len() == 1,
                    |ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.;
                            let ink = colors(ui).ink;
                            let name = words(&profile.name, Weight::Medium, size::BODY, ink);
                            ui.add(egui::Label::new(name).truncate());
                            let muted = colors(ui).muted;
                            let line = words(
                                names::sentence(&summary(profile)),
                                Weight::Regular,
                                size::SMALL,
                                muted,
                            );
                            ui.add(egui::Label::new(line).truncate());
                        });
                    },
                    |ui| {
                        list_detail(ui, |ui| {
                            let asked = profile_detail(ui, profile, &request, applied, plan);
                            if let Some(asked) = asked {
                                ask = Some(match asked {
                                    // A copy opens for editing and is not kept
                                    // before it is saved.
                                    Ask::EditProfile(None, copy, system) => {
                                        let word = t!("copy" as profile);
                                        let name = data.copy_name(&copy.name, word);
                                        Ask::EditProfile(None, Profile { name, ..copy }, system)
                                    }
                                    asked => asked,
                                });
                            }
                        });
                    },
                );
            }
        });
        if self.shelf.problem.is_none() {
            ui.add_space(space::XS);
            let new = Push::new(Look::Secondary, t!("New profile")).icon(Icon::Plus);
            if new.show(ui).about(ui, Topic::Profiles).clicked() {
                ask = Some(Ask::EditProfile(None, Profile::default(), String::new()));
            }
        }
        if let Some(ask) = ask {
            let used = matches!(ask, Ask::UseProfile(_));
            self.ask_from(ui, ask);
            if used {
                // Show what it did. The choice and its notices are folded away
                // in a form that was not opened for them.
                let scheduling = self.page == Page::Schedule;
                let options = match self.editor.paired {
                    true => disclosure_id(("advanced-settings", scheduling)),
                    false => steps::more_id(Step::Model),
                };
                unfold(ui.ctx(), options);
                find::point_at(ui.ctx(), t!("Settings profile"));
            }
        }
    }

    /// What went wrong, and the way back from the last deletion.
    fn shelf_notices(&self, ui: &mut Ui, cursor: bool) -> Option<Ask> {
        let mut ask = None;
        if let Some(problem) = &self.shelf.problem {
            ui.add_space(space::XS);
            callout_with(ui, Tone::Warn, &sentence(problem), |ui| {
                if secondary(ui, t!("Keep old file and start over")).clicked() {
                    ask = Some(Ask::StartOver);
                }
            });
        }
        if let Some(error) = &self.shelf.error {
            callout(ui, Tone::Bad, error);
        }
        if let Some(deleted) = &self.shelf.deleted {
            let text = match deleted {
                Deleted::Model(model) => t!("Deleted {model}.", model = model.name()),
                Deleted::Profile(profile) => t!("Deleted {profile}.", profile = profile.name),
            };
            callout_with(ui, Tone::Neutral, &text, |ui| {
                let undo = quiet(ui, t!("Undo"));
                if cursor {
                    undo.request_focus();
                }
                if undo.clicked() {
                    ask = Some(Ask::Undo);
                }
            });
        }
        ui.add_space(space::XS);
        ask
    }

    /// The same from a list. A button that was pressed with the keyboard is
    /// gone after a deletion, so the cursor goes to the way back.
    fn ask_from(&mut self, ui: &Ui, ask: Ask) {
        self.ask(ask);
        let mouse = ui.input(|i| i.pointer.any_released());
        self.shelf.undoing = self.shelf.deleted.is_some() && !mouse;
    }

    fn ask(&mut self, ask: Ask) {
        self.shelf.error = None;
        if let Err(e) = self.answer(ask) {
            self.shelf.error = Some(sentence(&e.to_string()));
        }
    }

    fn answer(&mut self, ask: Ask) -> Result<()> {
        if !matches!(ask, Ask::Undo) {
            self.shelf.deleted = None;
        }
        match ask {
            Ask::Refuse(reason) => return Err(reason.into()),
            Ask::Cancel => {
                self.shelf.leave_form();
            }
            Ask::UseModel(model) => {
                self.show_form();
                self.editor.use_model(&model);
            }
            Ask::UseProfile(profile) => {
                self.show_form();
                self.editor.use_profile(Some(&profile));
            }
            Ask::EditModel(old) => {
                self.shelf.forms += 1;
                self.shelf.model = Some(ModelForm {
                    alias: old.alias.clone().unwrap_or_default(),
                    id: old.id.clone(),
                    endpoint: old.endpoint.clone().unwrap_or_default(),
                    old,
                    opened: true,
                    number: self.shelf.forms,
                });
            }
            Ask::ChangeModel(old, new) => {
                self.free_of_keys(|key| key.check(&new))?;
                let deleted = new.is_none().then(|| Deleted::Model(old.clone()));
                self.shelf.data = self.home.change_saved(|s| s.change_model(&old, new))?;
                self.shelf.model = None;
                self.shelf.deleted = deleted;
            }
            Ask::EditProfile(old, from, system) => {
                self.shelf.forms += 1;
                let form = ProfileForm::new(old, &from, system, self.shelf.forms);
                self.shelf.profile = Some(form);
            }
            Ask::ChangeProfile(old, new) => {
                self.free_of_keys(|key| key.check(&new))?;
                let deleted = new.is_none().then(|| Deleted::Profile(old.clone()));
                let kept = new.clone();
                self.shelf.data = self.home.change_saved(|s| s.change_profile(&old, new))?;
                let forms = std::iter::once(&mut self.editor).chain(&mut self.draft);
                for form in forms.chain(self.visits.forms()) {
                    form.profile_changed(&old, kept.as_ref());
                }
                self.shelf.profile = None;
                self.shelf.deleted = deleted;
            }
            Ask::AddProfile(new) => {
                self.free_of_keys(|key| key.check(&new))?;
                self.shelf.data = self.home.change_saved(|s| {
                    s.add_profile(new);
                    Ok(())
                })?;
                self.shelf.profile = None;
            }
            Ask::Undo => {
                let Some(deleted) = self.shelf.deleted.clone() else {
                    return Ok(());
                };
                self.shelf.data = self.home.change_saved(|s| {
                    match deleted {
                        Deleted::Model(model) => s.keep_model(model),
                        Deleted::Profile(profile) => s.add_profile(profile),
                    }
                    Ok(())
                })?;
                // Only now. If it could not be kept, it can be tried again.
                self.shelf.deleted = None;
            }
            Ask::StartOver => {
                // Another window may have done it already, and saved more.
                self.shelf.refresh(&self.home);
                if self.shelf.problem.is_some() {
                    self.home.reset_saved()?;
                    self.shelf.refresh(&self.home);
                    self.status = None;
                }
            }
        }
        Ok(())
    }

    /// Close the dialog over a form, and open one when there is none. Over a
    /// review it is the form that is being reviewed.
    fn show_form(&mut self) {
        self.shell.dialog = None;
        match self.page.form() {
            Page::New => {
                self.page = Page::New;
                self.editor.straight = false;
                self.editor.step = Step::Model;
            }
            Page::Schedule if self.schedule_gap().is_none() => self.page = Page::Schedule,
            _ => self.navigate(Page::New),
        }
        self.shell.book.leave_page();
        self.status = None;
    }
}

/// The provider of the entries below it in a list. Its height is fixed,
/// because a menu keeps the height it had when it opened.
fn group(ui: &mut Ui, provider: Provider) {
    let muted = colors(ui).muted;
    let size = egui::vec2(ui.available_width(), 26.);
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let painter = ui.painter();
    let at = rect.left_center();
    Mark::from(provider).paint_at(painter, at + egui::vec2(12., 0.), muted);
    painter.text(
        at + egui::vec2(29., 0.),
        egui::Align2::LEFT_CENTER,
        provider_label(provider),
        medium(size::SMALL),
        muted,
    );
}

/// What tells this entry apart from the others for the search. Two providers
/// can have a model of the same name.
pub(super) fn row_key(model: &SavedModel) -> String {
    let endpoint = model.endpoint.as_deref().unwrap_or_default();
    format!("{} {} {endpoint}", model.provider.name(), model.id)
}

/// An alias with the identifier it stands for.
fn titled(model: &SavedModel) -> String {
    match &model.alias {
        Some(alias) => format!("{alias}  ·  {}", model.id),
        None => model.id.clone(),
    }
}

/// The message of an empty dialog. A page has more room for its own.
fn nothing(ui: &mut Ui, title: &str, detail: &str) {
    ui.add_space(space::M);
    ui.vertical_centered(|ui| {
        heading(ui, title);
        hint(ui, detail);
    });
    ui.add_space(space::M);
}

/// The entries of a dialog, as tall as the window allows.
fn scrolling(ui: &mut Ui, topic: Topic, contents: impl FnOnce(&mut Ui)) {
    let room = (ui.ctx().content_rect().height() - 330.).max(200.);
    egui::ScrollArea::vertical()
        .id_salt(("saved", topic))
        .max_height(room)
        .min_scrolled_height(room)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.;
            help::about(ui, topic, |ui| follow_focus(ui, contents));
        });
}

fn model_row(ui: &mut Ui, model: &SavedModel, current: bool) -> Option<Ask> {
    let c = colors(ui);
    let mut ask = None;
    let spot = find::spot(ui, &row_key(model));
    let row = ui.horizontal(|ui| {
        ui.set_min_height(48.);
        ui.spacing_mut().item_spacing.x = space::S;
        ui.add_space(space::S);
        Mark::from(model.provider).show(ui, c.secondary);
        ui.add_space(2.);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(space::XS);
            if icon_button(ui, Icon::Close, t!("Delete")).clicked() {
                ask = Some(Ask::ChangeModel(model.clone(), None));
            }
            if quiet(ui, t!("Edit")).clicked() {
                ask = Some(Ask::EditModel(model.clone()));
            }
            if current {
                tag(ui, t!("In the form"), Tone::Accent);
            } else if secondary(ui, t!("Use" as action)).clicked() {
                ask = Some(Ask::UseModel(model.clone()));
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.vertical(|ui| {
                    ui.add_space(6.);
                    ui.spacing_mut().item_spacing.y = 1.;
                    let name = words(model.name(), Weight::Medium, size::BODY, c.ink);
                    ui.add(egui::Label::new(name).truncate())
                        .on_hover_text(&model.id);
                    let mut detail = provider_label(model.provider).to_owned();
                    if model.alias.is_some() {
                        detail += &format!("  ·  {}", model.id);
                    }
                    if let Some(endpoint) = &model.endpoint {
                        detail += &format!("  ·  {endpoint}");
                    }
                    let detail = words(detail, Weight::Regular, size::SMALL, c.muted);
                    ui.add(egui::Label::new(detail).truncate());
                });
            });
        });
    });
    find::reach(ui, spot, row.response.rect.shrink(5.));
    ask
}

fn model_form(ui: &mut Ui, form: &mut ModelForm, error: Option<&str>) -> Option<Ask> {
    let provider = form.old.provider;
    let number = form.number;
    let mut ask = None;
    let mut entered = false;
    // Enter in any of the fields saves the entry.
    let mut line = |ui: &mut Ui, name: &str, field: egui::TextEdit<'_>| {
        let id = Id::unique(("saved-model", number, name));
        entered |= enter_in(ui, id);
        ui.add(field.id(id).desired_width(f32::INFINITY))
    };
    ui.spacing_mut().item_spacing.y = space::S;
    field(ui, (t!("Alias (optional)"), Topic::SavedModels), |ui| {
        let alias = input(&mut form.alias).hint_text(t!("A short name of your own"));
        let alias = line(ui, "alias", alias);
        if std::mem::take(&mut form.opened) {
            cursor_behind(&alias, &form.alias);
        }
    });
    let name = if provider == Provider::Compatible {
        t!("Model identifier on your local server").to_owned()
    } else {
        t!(
            "Model identifier at {provider}",
            provider = provider_label(provider)
        )
    };
    field(ui, (name.as_str(), Topic::Model), |ui| {
        line(ui, "id", input(&mut form.id));
    });
    if provider.local() {
        let name = t!("Server address on this computer");
        field(ui, (name, Topic::ServerAddress), |ui| {
            let address = input(&mut form.endpoint).hint_text(editor::usual_address(provider));
            line(ui, "address", address);
        });
    }
    if let Some(error) = error {
        callout(ui, Tone::Bad, error);
    }
    ui.add_space(space::XS);
    ui.horizontal(|ui| {
        if primary(ui, t!("Save changes")).clicked() || entered {
            let text = |s: &str| Some(s.trim().to_owned()).filter(|s| !s.is_empty());
            let new = SavedModel {
                alias: text(&form.alias),
                endpoint: text(&form.endpoint),
                ..SavedModel::new(provider, &form.id)
            };
            ask = Some(Ask::ChangeModel(form.old.clone(), Some(new)));
        }
        if companion(ui, t!("Cancel")).clicked() {
            ask = Some(Ask::Cancel);
        }
    })
    .response
    .about(ui, Topic::SavedModels);
    ask
}

/// What a profile would do to the request in the form, before it is chosen.
fn profile_detail(
    ui: &mut Ui,
    profile: &Profile,
    request: &Model,
    applied: &Applied,
    plan: Option<&Plan>,
) -> Option<Ask> {
    let mut ask = None;
    let provider = request.provider;
    let live = provider.remote() || provider.local();
    if live {
        caption(
            ui,
            if provider == Provider::Compatible {
                t!("Requested from your local server" as setting).to_owned()
            } else {
                t!(
                    "Requested from {provider}" as setting,
                    provider = provider_label(provider)
                )
            },
        );
        let (mut rows, unset) = stats::request(&applied.model);
        rows.retain(|(name, _)| ![t!("Endpoint"), t!("Tools" as setting)].contains(name));
        if !unset.is_empty() {
            rows.push((t!("Provider default"), unset.join(", ")));
        }
        stats::facts(ui, &rows);
        let mut notes = Vec::from_iter(left_out(applied, provider));
        notes.extend(lifted(&raised(request, &applied.model)));
        notes.extend(plan.and_then(|plan| uncovered(&applied.model, plan)));
        if !notes.is_empty() {
            callout(ui, Tone::Warn, &notes.join(" "));
        }
        small(
            ui,
            t!(
                "A provider can ignore or change a setting. Each snapshot keeps what was requested apart from what the provider reported."
            ),
        );
    } else {
        hint(ui, sets(profile));
        small(
            ui,
            t!(
                "{provider} sends no requests, so a profile changes nothing there. Choose another provider to use it.",
                provider = provider_label(provider)
            ),
        );
    }
    ui.add_space(space::XS);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = space::S;
        ui.add_enabled_ui(live, |ui| {
            if secondary(ui, t!("Use this profile")).clicked() {
                ask = Some(Ask::UseProfile(profile.clone()));
            }
        });
        if quiet(ui, t!("Edit")).clicked() {
            let old = Some(profile.clone());
            ask = Some(Ask::EditProfile(old, profile.clone(), String::new()));
        }
        if quiet(ui, t!("Duplicate" as action)).clicked() {
            ask = Some(Ask::EditProfile(None, profile.clone(), String::new()));
        }
        if quiet(ui, t!("Delete")).clicked() {
            ask = Some(Ask::ChangeProfile(profile.clone(), None));
        }
    });
    ask
}

fn profile_form(ui: &mut Ui, form: &mut ProfileForm, error: Option<&str>) -> Option<Ask> {
    let mut ask = None;
    let mut entered = false;
    let room = (ui.ctx().content_rect().height() - 250.).max(220.);
    egui::ScrollArea::vertical()
        .id_salt("profile-form")
        .max_height(room)
        .min_scrolled_height(room)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            follow_focus(ui, |ui| {
                ui.spacing_mut().item_spacing.y = space::S;
                field(ui, (t!("Profile name"), Topic::Profiles), |ui| {
                    let id = Id::unique(("profile-name", form.number));
                    entered = enter_in(ui, id);
                    let name = input(&mut form.name).hint_text(t!("For example Single request"));
                    let name = ui.add(name.id(id).desired_width(f32::INFINITY));
                    if std::mem::take(&mut form.opened) {
                        cursor_behind(&name, &form.name);
                    }
                });
                hint(ui, t!("An empty field keeps the default shown in it."));
                let valid = |text: &str, set: fn(&mut Model, f64)| {
                    let mut m = Model::new(Provider::Compatible, "model".into());
                    text.trim().is_empty()
                        || typed(text).parse().is_ok_and(|value| {
                            set(&mut m, value);
                            m.validate().is_ok()
                        })
                };
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = space::M;
                    let ok = number_in(&form.output, 1..=32768);
                    cell(ui, 140., (t!("Output token cap"), Topic::OutputCap), |ui| {
                        setting(ui, &mut form.output, &whole(MAX_OUTPUT as u64), ok);
                    });
                    let ok = number_in(&form.requests, 1..=u32::MAX);
                    cell(ui, 140., (t!("Max requests"), Topic::MaxRequests), |ui| {
                        setting(ui, &mut form.requests, t!("Full plan"), ok);
                    });
                    let ok = number_in(&form.retries, 0..=3);
                    cell(ui, 140., (t!("Retries"), Topic::Retries), |ui| {
                        setting(ui, &mut form.retries, "0", ok);
                    });
                    let ok = number_in(&form.timeout, 1..=900);
                    cell(ui, 140., (t!("Timeout (s)"), Topic::Timeout), |ui| {
                        setting(ui, &mut form.timeout, "90", ok);
                    });
                    let ok = valid(&form.temperature, |m, v| m.temperature = Some(v));
                    cell(ui, 140., (t!("Temperature"), Topic::Temperature), |ui| {
                        setting(ui, &mut form.temperature, t!("Provider default"), ok);
                    });
                    let ok = valid(&form.top_p, |m, v| m.top_p = Some(v));
                    cell(ui, 140., (t!("Top p"), Topic::TopP), |ui| {
                        setting(ui, &mut form.top_p, t!("Provider default"), ok);
                    });
                    cell(ui, 140., (t!("Reasoning effort"), Topic::Effort), |ui| {
                        effort(ui, "profile-effort", &mut form.effort, &EFFORTS);
                    });
                });
                small(
                    ui,
                    t!(
                        "Retries count toward {max_requests}.",
                        max_requests = t!("Max requests")
                    ),
                );
                tick(ui, &mut form.include, t!("Include a system prompt"))
                    .about(ui, Topic::SystemPrompt);
                if form.include {
                    ui.add(text_area(&mut form.system, 3))
                        .about(ui, Topic::SystemPrompt);
                    small(
                        ui,
                        t!(
                            "It is sent with every request that uses this profile and saved in each snapshot. Never put a key in it."
                        ),
                    );
                } else if !form.system.is_empty() {
                    small(ui, t!("The system prompt in the form is left out."));
                }
            });
        });
    if let Some(error) = error {
        callout(ui, Tone::Bad, error);
    }
    ui.add_space(space::XS);
    let ends = ui.horizontal(|ui| {
        if primary(ui, t!("Save profile")).clicked() || entered {
            ask = Some(match form.read() {
                Ok(new) => match form.old.clone() {
                    Some(old) => Ask::ChangeProfile(old, Some(new)),
                    None => Ask::AddProfile(new),
                },
                Err(e) => Ask::Refuse(e.to_string()),
            });
        }
        if companion(ui, t!("Cancel")).clicked() {
            ask = Some(Ask::Cancel);
        }
    });
    help::explains(ui, ends.response.rect, Topic::Profiles);
    ask
}

/// Whether a field is empty or holds a whole number within these limits.
fn number_in(text: &str, limits: std::ops::RangeInclusive<u32>) -> bool {
    let text = ungrouped(text);
    text.is_empty() || text.parse().is_ok_and(|n| limits.contains(&n))
}

/// What a profile fixes, as a sentence.
fn sets(profile: &Profile) -> String {
    if profile.settings().is_empty() {
        t!("Sets every setting to its default.").into()
    } else {
        t!("Sets {settings}.", settings = summary(profile))
    }
}

/// What a profile fixes, in one line.
fn summary(profile: &Profile) -> String {
    let mut parts = Vec::new();
    if let Some(n) = profile.max_requests {
        parts.push(plural!(n, "at most 1 request", "at most {n} requests"));
    }
    if let Some(n) = profile.max_output_tokens {
        parts.push(match n {
            1 => t!("1 output token").into(),
            n => t!("{tokens} output tokens", tokens = whole(n)),
        });
    }
    if let Some(value) = profile.temperature {
        let value = figure(&value.to_string());
        parts.push(t!("temperature {value}", value));
    }
    if let Some(value) = profile.top_p {
        let value = figure(&value.to_string());
        parts.push(t!("top p {value}", value));
    }
    if let Some(effort) = &profile.reasoning_effort {
        parts.push(t!("{effort} reasoning effort", effort));
    }
    if let Some(seconds) = profile.timeout_seconds {
        parts.push(t!("{seconds} s timeout", seconds));
    }
    if let Some(n) = profile.retries {
        parts.push(plural!(n, "1 retry", "{n} retries"));
    }
    if profile.system_prompt.is_some() {
        parts.push(t!("a system prompt").into());
    }
    if parts.is_empty() {
        return t!("every setting to its default").into();
    }
    parts.join(", ")
}

fn left_out(applied: &Applied, provider: Provider) -> Option<String> {
    // Only this setting is refused by a provider that requests are sent to.
    (!applied.unsupported.is_empty()).then(|| {
        t!(
            "{provider} does not take this reasoning effort, so it is left out.",
            provider = provider_label(provider)
        )
    })
}

/// The limits a choice raised, in words. A higher one can cost more.
fn lifted(raised: &[Raised]) -> Vec<String> {
    raised
        .iter()
        .map(|r| {
            let from = whole(r.from.unwrap_or_default());
            let Some(to) = r.to.map(whole) else {
                // Only these two limits can be left out.
                return match r.limit {
                    same!("Request cap") => t!("Removes the request cap of {limit}.", limit = from),
                    _ => t!("Removes the output token cap of {limit}.", limit = from),
                };
            };
            match r.limit {
                same!("Request cap") => t!("Raises the request cap from {from} to {to}.", from, to),
                same!("Output tokens") => {
                    t!("Raises the output token cap from {from} to {to}.", from, to)
                }
                same!("Retries") => t!(
                    "Raises the number of retries from {from} to {to}.",
                    from,
                    to
                ),
                _ => t!(
                    "Raises the timeout in seconds from {from} to {to}.",
                    from,
                    to
                ),
            }
        })
        .collect()
}

/// How much of the benchmark a request cap leaves out.
fn uncovered(request: &Model, plan: &Plan) -> Option<String> {
    let planned = plan.requests() as u64;
    let most = u64::from(request.max_requests?);
    (most < planned).then(|| {
        t!(
            "Partial: asks at most {requests} of the {planned} planned questions and attempts.",
            requests = whole(most),
            planned = whole(planned)
        )
    })
}
