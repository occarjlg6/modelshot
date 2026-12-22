//! The keys of the hosted providers and the models a provider offers.
//!
//! A key is entered where its provider is chosen. It stays in memory, bound to
//! that provider, until it is removed or the application closes. It outlives
//! that only if the person ticks the box beside it, and then in the password
//! store of the system, never in a file of Modelshot. A model list is asked
//! for by a press of its button and by nothing else, and it carries no question
//! of a benchmark.
use super::vault::{Found, Store};
use super::*;
use crate::icons::{self, Icon};
use eframe::egui::{
    self, Align2, Id, Key, Margin, Modifiers, Rect, Role, ScrollArea, Sense, Ui, WidgetInfo, pos2,
    vec2,
};
use modelshot_engine::{
    Error, SessionKey,
    catalog::{self, Catalog, Listed, Trouble},
    key_in_environment, key_name,
};
use std::collections::BTreeMap;
use zeroize::Zeroizing;

/// Every provider that takes a key, in the order of the provider tiles.
pub(super) const HOSTED: [Provider; 4] = [
    Provider::Anthropic,
    Provider::Openai,
    Provider::Gemini,
    Provider::Openrouter,
];

const ROW: f32 = 32.;
/// As wide as its longest text, so nothing moves when it changes.
const ASK: f32 = 112.;

type Answer = std::result::Result<Catalog, Error>;

pub(super) struct Connections {
    all: BTreeMap<Provider, Connection>,
    home: Home,
    /// Where a key can be kept, if this system has such a place.
    pub store: Option<Arc<dyn Store>>,
    /// The kept keys were asked for. Nothing asks when none is kept.
    opened: bool,
    /// Providers with a key in the environment, which cannot change while the
    /// application runs.
    pub environment: Vec<Provider>,
}

#[derive(Default)]
struct Connection {
    key: Zeroizing<String>,
    list: List,
    /// The address the list belongs to, for a server on this computer.
    endpoint: String,
    /// A list came in and has not been shown yet.
    arrived: bool,
    /// The provider refused the key and the field does not show it yet.
    refused: bool,
    open: bool,
    /// Narrow the open list to what was typed since it opened.
    typed: bool,
    /// The row the keyboard is on.
    index: Option<usize>,
    kept: Kept,
    work: Option<Work>,
    /// What the password store could not do.
    trouble: Option<String>,
}

/// What the password store of the system has for a provider.
#[derive(Clone, Copy, Default, PartialEq)]
enum Kept {
    #[default]
    Nothing,
    /// The key in the field.
    This { readable: bool },
    /// A key from before the field was edited.
    Earlier,
    /// It cannot be read before the store is unlocked.
    Locked,
}

/// A call to the password store, which can wait for a password.
struct Work {
    order: Order,
    done: mpsc::Receiver<Done>,
    /// The key was edited since.
    edited: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Order {
    Keep,
    Open { unlock: bool },
    Forget,
}

enum Done {
    Kept(std::result::Result<(), vault::Trouble>),
    Found(std::result::Result<Found, vault::Trouble>),
    Forgotten(std::result::Result<(), vault::Trouble>),
}

#[derive(Default)]
enum List {
    #[default]
    Unasked,
    Asking {
        answer: mpsc::Receiver<Answer>,
        cancel: Arc<AtomicBool>,
    },
    Known(Catalog),
    Failed {
        /// The key is what has to change.
        key: bool,
        text: String,
    },
}

impl Connection {
    fn forget_list(&mut self) {
        if let List::Asking { cancel, .. } = &self.list {
            cancel.store(true, Ordering::Release);
        }
        self.list = List::Unasked;
        self.fold();
    }

    fn fold(&mut self) {
        self.open = false;
        self.arrived = false;
        self.refused = false;
    }

    fn receive(&mut self, provider: Provider, answer: Answer) {
        self.list = match answer {
            Ok(catalog) => {
                self.arrived = true;
                List::Known(catalog)
            }
            Err(e) => {
                self.refused = provider.remote()
                    && matches!(e, Error::Catalog(Trouble::Key) | Error::MissingKey(_));
                List::Failed {
                    key: self.refused,
                    text: trouble(provider, &self.endpoint, &e),
                }
            }
        };
    }
}

/// What the key field did in this frame.
#[derive(Default)]
struct Typed {
    changed: bool,
    entered: bool,
}

impl Connections {
    pub fn new(home: &Home) -> Self {
        let mut environment = HOSTED.to_vec();
        environment.retain(|provider| key_in_environment(*provider));
        // A test never reaches the passwords of whoever runs it.
        #[cfg(test)]
        let store: Option<Arc<dyn Store>> = Some(Arc::new(tests::connect::Fake::default()));
        #[cfg(not(test))]
        let store = vault::system();
        Self {
            all: BTreeMap::new(),
            home: home.clone(),
            store,
            opened: false,
            environment,
        }
    }

    fn of(&mut self, provider: Provider) -> &mut Connection {
        self.all.entry(provider).or_default()
    }

    /// The key entered for a provider, or nothing when the environment has to
    /// supply it. An unusable one is an error and never a silent fallback.
    pub fn key(&self, provider: Provider) -> Result<Option<SessionKey>> {
        let Some(typed) = self.all.get(&provider).map(|c| c.key.trim()) else {
            return Ok(None);
        };
        if typed.is_empty() {
            return Ok(None);
        }
        if let Some(flaw) = flaw(provider, typed) {
            return Err(flaw.into());
        }
        Ok(Some(SessionKey::new(provider, typed)?))
    }

    /// Whether a request to this provider would have a key.
    pub fn ready(&self, provider: Provider) -> bool {
        match self.key(provider) {
            Ok(Some(_)) => true,
            Ok(None) => self.environment.contains(&provider),
            Err(_) => false,
        }
    }

    /// Every usable key of this session, to keep them out of saved data.
    pub fn entered(&self) -> impl Iterator<Item = SessionKey> {
        let keys = self.all.keys().map(|provider| self.key(*provider));
        keys.filter_map(|key| key.ok().flatten())
    }

    #[cfg(test)]
    pub fn enter(&mut self, provider: Provider, key: &str) {
        let connection = self.of(provider);
        connection.key = Zeroizing::new(key.to_owned());
        connection.edited();
    }

    #[cfg(test)]
    pub fn answer(&mut self, provider: Provider, answer: Answer) {
        self.of(provider).receive(provider, answer);
    }

    /// Put a provider in a state of the password store that takes a while, or
    /// a failure, to reach.
    #[cfg(test)]
    pub fn keep(&mut self, provider: Provider, state: tests::connect::State) {
        use tests::connect::State;
        let connection = self.of(provider);
        let (sender, done) = mpsc::channel();
        match state {
            State::Saving => {
                // Never answers, and never hangs up either.
                std::mem::forget(sender);
                connection.work = Some(Work {
                    order: Order::Keep,
                    done,
                    edited: false,
                });
            }
            State::Saved => connection.kept = Kept::This { readable: false },
            State::Readable => connection.kept = Kept::This { readable: true },
            State::Earlier => connection.kept = Kept::Earlier,
            State::Locked => connection.kept = Kept::Locked,
            State::Refused => connection.trouble = Some(unkept(vault::Trouble::Readable)),
        }
    }

    /// Close what floats when the page or the provider changes. A request on
    /// its way for a provider that was left is of no use any more.
    pub fn leave(&mut self) {
        for connection in self.all.values_mut() {
            if matches!(connection.list, List::Asking { .. }) {
                connection.forget_list();
            }
            connection.fold();
        }
    }

    /// Take in what arrived since the last frame. Returns the providers that
    /// got a key they did not have before.
    pub fn poll(&mut self, ctx: &egui::Context) -> Vec<Provider> {
        if !std::mem::replace(&mut self.opened, true) {
            for provider in self.home.kept_keys() {
                if provider.remote() {
                    self.order(ctx, provider, Order::Open { unlock: false });
                }
            }
        }
        for (provider, connection) in &mut self.all {
            let List::Asking { answer, .. } = &connection.list else {
                continue;
            };
            let answer = match answer.try_recv() {
                Ok(answer) => answer,
                Err(mpsc::TryRecvError::Empty) => continue,
                Err(mpsc::TryRecvError::Disconnected) => Err(Trouble::Unreachable.into()),
            };
            connection.receive(*provider, answer);
        }
        let mut done = Vec::new();
        for (provider, connection) in &mut self.all {
            let Some(work) = &connection.work else {
                continue;
            };
            let result = match work.done.try_recv() {
                Ok(result) => result,
                Err(mpsc::TryRecvError::Empty) => continue,
                Err(mpsc::TryRecvError::Disconnected) => match work.order {
                    Order::Keep => Done::Kept(Err(vault::Trouble::Refused)),
                    Order::Open { .. } => Done::Found(Err(vault::Trouble::Refused)),
                    Order::Forget => Done::Forgotten(Err(vault::Trouble::Refused)),
                },
            };
            let edited = work.edited;
            connection.work = None;
            done.push((*provider, connection.settle(result, edited)));
        }
        for (provider, _) in &done {
            // The note follows what the store has, whatever just happened.
            if self.of(*provider).kept == Kept::Nothing {
                let _ = self.note(*provider, false);
            }
        }
        done.retain(|(_, loaded)| *loaded);
        done.into_iter().map(|(provider, _)| provider).collect()
    }

    /// Write down whether the store has a key of this provider, so that it is
    /// only ever opened for a person who asked for that.
    fn note(&self, provider: Provider, kept: bool) -> std::result::Result<(), Error> {
        let mut all = self.home.kept_keys();
        if all.contains(&provider) == kept {
            return Ok(());
        }
        all.retain(|other| *other != provider);
        if kept {
            all.push(provider);
        }
        self.home.save_kept_keys(&all)
    }

    /// Hand something to the password store, on a thread of its own.
    fn order(&mut self, ctx: &egui::Context, provider: Provider, order: Order) {
        let Some(store) = self.store.clone() else {
            return;
        };
        let connection = self.of(provider);
        if connection.work.is_some() {
            return;
        }
        connection.trouble = None;
        let key = Zeroizing::new(connection.key.trim().to_owned());
        // Noted before it is kept, so that a key can never be left behind in
        // the store without Modelshot knowing.
        if order == Order::Keep && self.note(provider, true).is_err() {
            self.of(provider).trouble =
                Some("The data folder cannot be written, so the key was not saved.".into());
            return;
        }
        let (sender, done) = mpsc::channel();
        self.of(provider).work = Some(Work {
            order,
            done,
            edited: false,
        });
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = match order {
                Order::Keep => Done::Kept(store.keep(provider, &key)),
                Order::Open { unlock } => Done::Found(store.find(provider, unlock)),
                Order::Forget => Done::Forgotten(store.forget(provider)),
            };
            let _ = sender.send(result);
            ctx.request_repaint();
        });
    }

    /// Ask for the models of a provider. Only a press of the button or Enter
    /// in the key field leads here, and that is the permission for it.
    fn ask(&mut self, ctx: &egui::Context, provider: Provider, endpoint: &str) {
        let Ok(key) = self.key(provider) else {
            return;
        };
        let connection = self.of(provider);
        connection.forget_list();
        connection.endpoint = endpoint.to_owned();
        let (sender, answer) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        connection.list = List::Asking {
            answer,
            cancel: cancel.clone(),
        };
        let ctx = ctx.clone();
        let endpoint = (!endpoint.is_empty()).then(|| endpoint.to_owned());
        std::thread::spawn(move || {
            let stopped = || cancel.load(Ordering::Acquire);
            let answer = catalog::list(provider, endpoint.as_deref(), key.as_ref(), true, stopped);
            let _ = sender.send(answer);
            ctx.request_repaint();
        });
    }

    /// The key of a hosted provider and what is known about it.
    ///
    /// `offer` adds the box that keeps it. The review leaves it out, so that
    /// the only box to tick there is the one that allows the run.
    fn key_ui(&mut self, ui: &mut Ui, provider: Provider, focus: bool, offer: bool) -> Typed {
        let store = self.store.is_some();
        let mut order = None;
        let Some(variable) = key_name(provider) else {
            return Typed::default();
        };
        let environment = self.environment.contains(&provider);
        let connection = self.of(provider);
        let mut result = Typed::default();
        let spot = find::spot(ui, "API key");
        let whole = ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 5.;
            let (page, address) = key_page(provider);
            egui::Sides::new().height(18.).show(
                ui,
                |ui| caption(ui, "API key"),
                |ui| {
                    link(ui, "Get a key", address)
                        .on_hover_text(format!("Opens {page} in your browser."));
                },
            );
            let prompt = if environment {
                format!("Using {variable} from the environment")
            } else {
                format!("Paste your {} key", editor::provider_label(provider))
            };
            let id = key_id(provider);
            let entered = ui.memory(|m| m.has_focus(id)) && ui.input(|i| i.key_pressed(Key::Enter));
            let flaw = flaw(provider, &connection.key);
            let refused = matches!(connection.list, List::Failed { key: true, .. });
            let mut field = checked(ui, flaw.is_none() && !refused, |ui| {
                input(&mut *connection.key)
                    .id(id)
                    .password(true)
                    .hint_text(prompt)
                    .char_limit(4096)
                    .desired_width(f32::INFINITY)
                    .show(ui)
            });
            // Nothing keeps earlier versions of a key.
            field.state.clear_undoer();
            let elsewhere = ui.memory(|m| m.focused()).is_some_and(|other| other != id);
            if entered && flaw.is_some()
                || std::mem::take(&mut connection.refused) && refused && !elsewhere
            {
                // The next key replaces the one that did not work.
                let end = egui::text::CCursor::new(connection.key.chars().count());
                let all = egui::text::CCursorRange::two(egui::text::CCursor::default(), end);
                field.state.cursor.set_char_range(Some(all));
                field.response.request_focus();
            }
            field.state.store(ui.ctx(), id);
            if focus {
                field.response.request_focus();
            }
            result.changed = field.response.changed();
            result.entered = entered;
            if result.changed {
                connection.edited();
            }
            let typed = !connection.key.trim().is_empty();
            let mut remove = false;
            egui::Sides::new().height(18.).shrink_left().wrap().show(
                ui,
                |ui| {
                    ui.spacing_mut().item_spacing.x = 6.;
                    // While a key is being typed it is not wrong yet.
                    let typing = field.response.has_focus() && connection.key.len() < 8;
                    if let Some(flaw) = flaw.filter(|_| !typing) {
                        problem(ui, &flaw);
                    } else if let List::Failed { key: true, text } = &connection.list {
                        problem(ui, text);
                    } else if matches!(connection.list, List::Known(_)) {
                        let c = colors(ui);
                        icons::icon(ui, Icon::Check, 14., c.good);
                        let name = editor::provider_label(provider);
                        ui.label(words(
                            format!("{name} accepted this key."),
                            Weight::Medium,
                            size::SMALL,
                            c.good,
                        ));
                    } else if matches!(connection.kept, Kept::This { .. }) {
                        small(ui, "Your saved key. It is sent to this provider only.");
                    } else if typed || !environment && connection.kept != Kept::Locked {
                        small(
                            ui,
                            if store {
                                "Kept in memory until you close Modelshot."
                            } else {
                                "Kept in memory until you close Modelshot. Never saved."
                            },
                        );
                    } else {
                        small(ui, "Paste another key to use it in this session instead.");
                    }
                },
                |ui| remove = typed && action(ui, "Remove key").clicked(),
            );
            if remove {
                // Whoever removes a key expects no copy of it to stay.
                order = (connection.kept != Kept::Nothing).then_some(Order::Forget);
                connection.key = Default::default();
                connection.edited();
                result.changed = true;
            }
            let locked = connection.kept == Kept::Locked && !typed;
            let ask = offer && (typed || !environment || connection.kept != Kept::Nothing);
            if store && (connection.work.is_some() || locked || ask) {
                let usable = self::flaw(provider, &connection.key).is_none();
                order = order.or(connection.keep_ui(ui, usable));
            }
        });
        find::reach(ui, spot, whole.response.rect);
        if let Some(order) = order {
            let ctx = ui.ctx().clone();
            self.order(&ctx, provider, order);
        }
        result
    }

    /// The exact identifier, which can be typed or chosen from the list of the
    /// provider.
    fn identifier_ui(
        &mut self,
        ui: &mut Ui,
        provider: Provider,
        endpoint: &str,
        name: &mut String,
        focus: bool,
    ) {
        let ready = provider.local() || self.ready(provider);
        let mut ask = false;
        let connection = self.of(provider);
        if connection.endpoint != endpoint {
            // Another server has other models.
            connection.forget_list();
            connection.endpoint = endpoint.to_owned();
        }
        let spot = find::spot(ui, "Model identifier");
        let whole = ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 5.;
            caption(ui, "Model identifier");
            ui.horizontal(|ui| {
                let width = ui.available_width() - ASK - ui.spacing().item_spacing.x;
                connection.field(ui, provider, name, width, focus);
                let asking = matches!(connection.list, List::Asking { .. });
                let text = match &connection.list {
                    List::Asking { .. } => "Cancel",
                    List::Known(_) => "Refresh",
                    _ => "Load models",
                };
                ui.add_enabled_ui(ready || asking, |ui| {
                    let button = Push::new(Look::Secondary, text).width(ASK).show(ui);
                    if button.clicked() {
                        if asking {
                            connection.forget_list();
                        } else {
                            ask = true;
                        }
                    }
                });
            });
            connection.note(ui, provider, name.trim(), ready);
        });
        find::reach(ui, spot, whole.response.rect);
        if ask {
            let ctx = ui.ctx().clone();
            self.ask(&ctx, provider, endpoint);
        }
    }
}

impl Connection {
    /// The key in the field is another one from here on.
    fn edited(&mut self) {
        self.forget_list();
        self.trouble = None;
        if let Some(work) = &mut self.work {
            work.edited = true;
        }
        if matches!(self.kept, Kept::This { .. }) {
            self.kept = Kept::Earlier;
        }
    }

    /// Take in what the password store did. Returns whether it gave a key.
    fn settle(&mut self, done: Done, edited: bool) -> bool {
        match done {
            Done::Kept(Ok(())) if edited => self.kept = Kept::Earlier,
            Done::Kept(Ok(())) => self.kept = Kept::This { readable: false },
            Done::Found(Ok(Found::Key { key, readable })) => {
                if !self.key.trim().is_empty() {
                    self.kept = Kept::Earlier;
                    return false;
                }
                self.key = key;
                self.forget_list();
                self.kept = Kept::This { readable };
                return true;
            }
            Done::Found(Ok(Found::Locked)) => self.kept = Kept::Locked,
            Done::Found(Ok(Found::Nothing)) | Done::Forgotten(Ok(())) => {
                self.kept = Kept::Nothing;
            }
            Done::Kept(Err(trouble)) => self.trouble = Some(unkept(trouble)),
            Done::Found(Err(trouble)) => {
                self.kept = Kept::Locked;
                self.trouble = Some(unread(trouble));
            }
            Done::Forgotten(Err(_)) => {
                self.trouble = Some(format!(
                    "The saved copy could not be deleted. Look for Modelshot in {STORE} to delete it."
                ));
            }
        }
        false
    }

    /// The box that keeps the key after the application closes, and the only
    /// way to do so. It starts empty.
    fn keep_ui(&mut self, ui: &mut Ui, usable: bool) -> Option<Order> {
        let mut order = None;
        let typed = !self.key.trim().is_empty();
        if let Some(work) = &self.work {
            line(ui, 18., |ui| {
                ui.spacing_mut().item_spacing.x = 7.;
                ui.add(egui::Spinner::new().size(13.).color(colors(ui).accent));
                small(
                    ui,
                    match work.order {
                        Order::Keep => "Saving the key. Your system may ask for your password.",
                        Order::Open { .. } => {
                            "Reading your saved key. Your system may ask for your password."
                        }
                        Order::Forget => "Deleting the saved key…",
                    },
                );
            });
            return None;
        }
        if self.kept == Kept::Locked && !typed {
            egui::Sides::new().height(18.).shrink_left().wrap().show(
                ui,
                |ui| match &self.trouble {
                    Some(trouble) => problem(ui, trouble),
                    None => {
                        small(ui, "Your key is saved. The password store is locked.");
                    }
                },
                |ui| {
                    let text = if self.trouble.is_some() {
                        "Try again"
                    } else {
                        "Unlock"
                    };
                    if action(ui, text).clicked() {
                        order = Some(Order::Open { unlock: true });
                    }
                },
            );
            return order;
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 7.;
            let before = matches!(self.kept, Kept::This { .. });
            let mut keep = before;
            // The review has a narrow column, where the text needs two lines.
            ui.vertical(|ui| {
                ui.set_max_width(ui.available_width() - 23.);
                ui.add_enabled_ui(typed && usable, |ui| {
                    ui.checkbox(&mut keep, "Remember this key on this computer");
                });
            });
            explain(ui, PROTECTION);
            if keep != before {
                order = Some(if keep { Order::Keep } else { Order::Forget });
            }
        });
        if let Some(trouble) = &self.trouble {
            problem(ui, trouble);
            return order;
        }
        match self.kept {
            Kept::Nothing => {
                small(
                    ui,
                    format!("Your choice. If you tick it, {STORE} keeps the key encrypted."),
                );
            }
            Kept::This { readable: false } => {
                small(ui, format!("Encrypted in {STORE}. Untick it to delete it."));
            }
            Kept::This { readable: true } => problem(
                ui,
                "Your password store has no password any more, so its file shows this key. Untick it to delete it.",
            ),
            Kept::Earlier | Kept::Locked => {
                egui::Sides::new().height(18.).shrink_left().wrap().show(
                    ui,
                    |ui| {
                        small(
                            ui,
                            "An earlier key is still saved. Tick the box to replace it.",
                        )
                    },
                    |ui| {
                        if action(ui, "Delete it").clicked() {
                            order = Some(Order::Forget);
                        }
                    },
                );
            }
        }
        order
    }

    /// The text field and, once a list is known, the list that opens below it.
    fn field(
        &mut self,
        ui: &mut Ui,
        provider: Provider,
        name: &mut String,
        width: f32,
        focus: bool,
    ) {
        let id = Id::unique(("model identifier", provider.name()));
        let known = matches!(&self.list, List::Known(all) if !all.models.is_empty());
        let has_focus = ui.memory(|m| m.has_focus(id));
        let pressed = |ui: &Ui, key| {
            known && has_focus && ui.input_mut(|i| i.consume_key(Modifiers::NONE, key))
        };
        let step = i32::from(pressed(ui, Key::ArrowDown)) - i32::from(pressed(ui, Key::ArrowUp));
        let chosen = self.open && self.index.is_some() && pressed(ui, Key::Enter);
        let show = |open: &mut bool, typed: &mut bool, index: &mut Option<usize>| {
            *open = true;
            *typed = false;
            *index = None;
        };

        let hint = if known {
            "Choose a model or type its exact ID"
        } else {
            "Exact model ID"
        };
        let field = ui.add(
            input(name)
                .id(id)
                .hint_text(hint)
                .margin(Margin {
                    left: 9,
                    right: if known { 30 } else { 9 },
                    top: 7,
                    bottom: 7,
                })
                .desired_width(width),
        );
        if focus {
            field.request_focus();
        }
        if std::mem::take(&mut self.arrived) && known {
            // Open it for whoever is waiting, not for whoever went on.
            let elsewhere = ui
                .memory(|m| m.focused())
                .is_some_and(|other| other != id && other != key_id(provider));
            if !elsewhere && self.listed(name.trim()).is_none() {
                show(&mut self.open, &mut self.typed, &mut self.index);
                field.request_focus();
            }
        }
        if !known {
            self.open = false;
            return;
        }
        let was_open = self.open;
        if field.changed() {
            self.open = true;
            self.typed = true;
            self.index = None;
        } else if field.clicked() || step != 0 && !self.open {
            show(&mut self.open, &mut self.typed, &mut self.index);
        }
        let c = colors(ui);
        let arrow = Rect::from_min_max(
            pos2(field.rect.right() - 30., field.rect.top()),
            field.rect.right_bottom(),
        );
        // Part of the field for the keyboard, which has the arrow keys.
        let toggle = ui.interact(arrow, id.with("arrow"), Sense::CLICK);
        toggle.widget_info(|| WidgetInfo::selected(Role::Button, true, was_open, "Show models"));
        if toggle.clicked() {
            show(&mut self.open, &mut self.typed, &mut self.index);
            field.request_focus();
        }
        let tint = if toggle.hovered() { c.ink } else { c.secondary };
        icons::chevron(
            ui.painter(),
            arrow.center(),
            if self.open { -1. } else { 1. },
            tint,
        );
        // Tab went on to another control.
        if ui.memory(|m| m.focused()).is_some_and(|other| other != id) {
            self.open = false;
        }

        let List::Known(catalog) = &self.list else {
            return;
        };
        let query = if self.typed {
            name.trim().to_lowercase()
        } else {
            String::new()
        };
        let matching: Vec<&Listed> = catalog
            .models
            .iter()
            .filter(|model| {
                let shown = model.name.as_deref().unwrap_or_default();
                let text = format!("{} {shown}", model.id).to_lowercase();
                query.split_whitespace().all(|word| text.contains(word))
            })
            .collect();
        if step != 0 && was_open && !matching.is_empty() {
            let last = matching.len() - 1;
            self.index = Some(match (self.index, step > 0) {
                (None, true) => 0,
                (None, false) => last,
                (Some(i), true) if i >= last => 0,
                (Some(i), true) => i + 1,
                (Some(i), false) => i.checked_sub(1).unwrap_or(last),
            });
        }
        let index = self.index.filter(|i| *i < matching.len());
        let mut pick = index.filter(|_| chosen);
        let window = ui.ctx().content_rect();
        let below = window.bottom() - field.rect.bottom();
        let above = field.rect.top() - window.top();
        let room = (below.max(above) - 34.).clamp(ROW * 2., ROW * 8.);
        let side = if below >= above.min(ROW * 8. + 34.) {
            egui::RectAlign::BOTTOM_START
        } else {
            egui::RectAlign::TOP_START
        };
        let just_opened = self.open && !was_open;
        egui::Popup::from_response(&field)
            .id(id.with("list"))
            .open_bool(&mut self.open)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .align(side)
            .align_alternatives(&[])
            .gap(4.)
            .width(field.rect.width())
            .show(|ui| {
                ui.set_width(field.rect.width() - 14.);
                if matching.is_empty() {
                    ui.add_space(space::S);
                    ui.horizontal(|ui| {
                        ui.add_space(space::S);
                        hint_line(
                            ui,
                            "No model in the list matches. What you typed is sent as it is.",
                        );
                    });
                    ui.add_space(space::S);
                    return;
                }
                let current = matching.iter().position(|model| model.id == name.trim());
                let show = if just_opened {
                    current
                } else {
                    index.filter(|_| step != 0)
                };
                let clicked = models(ui, id, &matching, index, current, show, room);
                pick = pick.or(clicked);
            });
        if let Some(model) = pick.and_then(|i| matching.get(i)) {
            *name = model.id.clone();
            self.open = false;
            self.index = None;
            // Put the cursor behind the new text, where typing goes on.
            let mut state = egui::text_edit::TextEditState::load(ui.ctx(), id).unwrap_or_default();
            let end = egui::text::CCursor::new(name.chars().count());
            let range = egui::text::CCursorRange::one(end);
            state.cursor.set_char_range(Some(range));
            state.store(ui.ctx(), id);
            field.request_focus();
        }
    }

    fn listed(&self, id: &str) -> Option<&Listed> {
        match &self.list {
            List::Known(catalog) => catalog.models.iter().find(|model| model.id == id),
            _ => None,
        }
    }

    /// One line under the identifier: what the button does, how the request
    /// went, or what the provider says about the chosen model.
    fn note(&self, ui: &mut Ui, provider: Provider, name: &str, ready: bool) {
        let who = who(provider);
        match &self.list {
            List::Unasked if !ready => {
                small(
                    ui,
                    "Add your key to choose from the models of your account, or type the exact ID.",
                );
            }
            List::Unasked => {
                small(
                    ui,
                    format!("Load models asks {who} for its list. No question is sent."),
                );
            }
            List::Asking { .. } => {
                line(ui, 18., |ui| {
                    ui.spacing_mut().item_spacing.x = 7.;
                    ui.add(egui::Spinner::new().size(13.).color(colors(ui).accent));
                    small(ui, format!("Asking {who} for its models…"));
                });
            }
            List::Failed { key: true, .. } => {
                small(ui, "Load models tries the key again.");
            }
            List::Failed { text, .. } => problem(ui, text),
            List::Known(catalog) if catalog.models.is_empty() => {
                small(
                    ui,
                    format!("The list of {who} is empty. You can still type an exact ID."),
                );
            }
            List::Known(catalog) => {
                let Some(model) = self.listed(name) else {
                    let count = counted(catalog.models.len(), "model");
                    small(
                        ui,
                        match (name.is_empty(), catalog.complete) {
                            (true, true) => format!("{count} to choose from."),
                            (true, false) => {
                                format!("The first {count}. Type the exact ID of any other.")
                            }
                            (false, _) => {
                                format!("Not in the list of {who}. It is sent exactly as typed.")
                            }
                        },
                    );
                    return;
                };
                let mut facts: Vec<String> = model.name.iter().cloned().collect();
                if let Some(day) = &model.released {
                    facts.push(format!("released {day}"));
                }
                if let Some(tokens) = model.context {
                    facts.push(format!("up to {} input tokens", grouped(tokens)));
                }
                if let Some(end) = ending(model) {
                    let c = colors(ui);
                    line(ui, 18., |ui| {
                        ui.spacing_mut().item_spacing.x = 6.;
                        icons::icon(ui, Icon::Warning, 14., c.warn);
                        ui.label(words(
                            format!("{end}. Later rechecks may not find this model."),
                            Weight::Medium,
                            size::SMALL,
                            c.warn,
                        ));
                    });
                }
                small(
                    ui,
                    if facts.is_empty() {
                        format!("In the list of {who}.")
                    } else {
                        sentence(&facts.join(", "))
                    },
                );
            }
        }
    }
}

/// The rows of the open list. Only the ones in view are laid out, because a
/// provider can offer hundreds. Returns the row that was clicked.
fn models(
    ui: &mut Ui,
    id: Id,
    matching: &[&Listed],
    index: Option<usize>,
    current: Option<usize>,
    show: Option<usize>,
    room: f32,
) -> Option<usize> {
    let c = colors(ui);
    // Other uses come last, under a line of their own.
    let first_other = matching.iter().position(|model| model.other);
    let extra = |i: usize| usize::from(first_other.is_some_and(|first| i >= first));
    let total = matching.len() + usize::from(first_other.is_some());
    let mut clicked = None;
    let height = (total as f32 * ROW).min(room);
    ScrollArea::vertical()
        .max_height(height)
        .min_scrolled_height(height)
        .auto_shrink([false, true])
        .show_viewport(ui, |ui, view| {
            let area = Rect::from_min_size(
                ui.max_rect().min,
                vec2(ui.available_width(), total as f32 * ROW),
            );
            ui.set_height(area.height());
            let place = |slot: usize| {
                let top = area.top() + slot as f32 * ROW;
                Rect::from_min_size(pos2(area.left(), top), vec2(area.width() - 4., ROW))
            };
            if let Some(i) = show {
                // What was chosen before shows with its neighbors. The
                // keyboard only moves the list when it has to.
                let align = index.is_none().then_some(egui::Align::Center);
                ui.scroll_to_rect(place(i + extra(i)), align);
            }
            let seen = |rect: Rect| {
                rect.bottom() >= area.top() + view.min.y && rect.top() <= area.top() + view.max.y
            };
            if let Some(first) = first_other.map(place).filter(|rect| seen(*rect)) {
                ui.painter().text(
                    first.left_center() + vec2(10., 4.),
                    Align2::LEFT_CENTER,
                    "Other uses, such as images, sound or embeddings",
                    medium(size::TINY),
                    c.muted,
                );
            }
            for (i, model) in matching.iter().enumerate() {
                let rect = place(i + extra(i));
                if !seen(rect) {
                    continue;
                }
                let response = ui.interact(rect, id.with(("row", i)), Sense::CLICK);
                let on = index == Some(i);
                response.widget_info(|| {
                    WidgetInfo::selected(Role::ListBoxOption, true, current == Some(i), &model.id)
                });
                let fill = if on {
                    Some(c.accent_soft)
                } else {
                    response.hovered().then_some(c.hover)
                };
                if let Some(fill) = fill {
                    ui.painter().rect_filled(rect, 6, fill);
                }
                model_row(ui, rect, model, current == Some(i));
                if response.clicked() {
                    clicked = Some(i);
                }
            }
        });
    clicked
}

fn model_row(ui: &Ui, rect: Rect, model: &Listed, chosen: bool) {
    let c = colors(ui);
    let painter = ui.painter();
    let middle = rect.center().y;
    let mut right = rect.right() - 10.;
    if chosen {
        icons::paint_at(
            painter,
            pos2(right - 6., middle),
            13.,
            Icon::Check,
            c.accent,
        );
        right -= 20.;
    }
    let left = rect.left() + 10.;
    let id = truncated(ui, &model.id, medium(size::BODY), c.ink, right - left);
    let taken = id.size().x;
    painter.galley(pos2(left, middle - id.size().y / 2.), id, c.ink);
    // The end of a model matters more than its name or its age.
    let (detail, ink) = match (ending(model), &model.name, &model.released) {
        (Some(end), ..) => (end, c.warn),
        (None, Some(name), _) => (name.clone(), c.muted),
        (None, None, Some(day)) => (day.clone(), c.muted),
        _ => return,
    };
    let room = right - left - taken - 16.;
    if room < 48. {
        return;
    }
    let detail = truncated(ui, &detail, regular(size::SMALL), ink, room);
    let at = pos2(right - detail.size().x, middle - detail.size().y / 2.);
    painter.galley(at, detail, ink);
}

/// What the provider announced about the end of a model.
fn ending(model: &Listed) -> Option<String> {
    match (&model.retires, model.deprecated) {
        (Some(day), _) => Some(format!("Retires {day}")),
        (None, true) => Some("Deprecated".into()),
        (None, false) => None,
    }
}

fn key_id(provider: Provider) -> Id {
    Id::unique(("api key", provider.name()))
}

/// The provider as the subject of a sentence.
fn who(provider: Provider) -> &'static str {
    match provider {
        Provider::Compatible => "your local server",
        _ => editor::provider_label(provider),
    }
}

/// Where an account creates its keys: how to name the page, and its address.
fn key_page(provider: Provider) -> (&'static str, &'static str) {
    let address = match provider {
        Provider::Openai => "https://platform.openai.com/api-keys",
        Provider::Gemini => "https://aistudio.google.com/apikey",
        Provider::Openrouter => "https://openrouter.ai/keys",
        _ => "https://platform.claude.com/keys/api-keys",
    };
    (address.trim_start_matches("https://"), address)
}

/// Why a key cannot be used as it was typed. A key that names another provider
/// is never sent to this one.
fn flaw(provider: Provider, typed: &str) -> Option<String> {
    const MARKS: [(&str, Provider); 3] = [
        ("sk-ant-", Provider::Anthropic),
        ("sk-or-", Provider::Openrouter),
        ("AIza", Provider::Gemini),
    ];
    let typed = typed.trim();
    if typed.is_empty() {
        return None;
    }
    let owner = MARKS.iter().find(|(mark, _)| typed.starts_with(mark));
    if let Some((_, owner)) = owner.filter(|(_, owner)| *owner != provider) {
        return Some(format!(
            "This looks like a key for {}, not for {}.",
            editor::provider_label(*owner),
            editor::provider_label(provider)
        ));
    }
    SessionKey::new(provider, typed)
        .is_err()
        .then(|| "This is not a whole key. Copy it again, without spaces.".into())
}

/// The place that keeps a key, in the middle of a sentence.
const STORE: &str = if cfg!(windows) {
    "Windows Credential Manager"
} else {
    "the password store of your system"
};

/// What keeping a key protects from, and what it does not.
const PROTECTION: &str = if cfg!(windows) {
    "Off until you tick it. Windows Credential Manager then keeps the key, encrypted with your \
     Windows sign-in. Modelshot never writes it to a file.\n\nThis protects the key if someone gets \
     your disk or a backup. It does not protect it from a program that runs with your account, \
     which can ask for it as Modelshot does. Leave it off on an account you share.\n\nUntick it to \
     delete the saved copy."
} else {
    "Off until you tick it. The password store of your system, such as GNOME Keyring, then keeps \
     the key, encrypted with your password. Modelshot never writes it to a file of its own. It \
     first tries the store with a made-up value and saves nothing if that can be read in the \
     files.\n\nThis protects the key if someone gets your disk or a backup. It does not protect it \
     from a program that runs with your account, which can ask for it as Modelshot does. Leave it \
     off on an account you share.\n\nUntick it to delete the saved copy."
};

/// Why a key was not kept. It stays in memory in every case.
fn unkept(trouble: vault::Trouble) -> String {
    match trouble {
        vault::Trouble::Missing => {
            "No password store answers on this computer, so the key was not saved."
        }
        vault::Trouble::Locked => "The password store stayed locked, so the key was not saved.",
        vault::Trouble::Readable => {
            "Your password store has no password, so it would keep the key as readable text. The key was not saved."
        }
        vault::Trouble::Refused => "The password store did not accept the key. It was not saved.",
    }
    .into()
}

fn unread(trouble: vault::Trouble) -> String {
    match trouble {
        vault::Trouble::Missing => "Your key is saved, but no password store answers.",
        vault::Trouble::Locked => "The password store stayed locked.",
        _ => "Your saved key could not be read.",
    }
    .into()
}

/// What went wrong with a list and what to do about it.
fn trouble(provider: Provider, endpoint: &str, error: &Error) -> String {
    let name = match provider {
        Provider::Compatible => "Your local server",
        _ => who(provider),
    };
    let Error::Catalog(trouble) = error else {
        return sentence(&error.to_string());
    };
    match trouble {
        Trouble::Key if provider.local() => {
            format!("{name} asks for a key, and Modelshot sends none to local servers.")
        }
        Trouble::Key => {
            format!("{name} did not accept this key. Copy it again or create a new one.")
        }
        Trouble::Forbidden => {
            format!("{name} does not let this key list models. You can still type the exact ID.")
        }
        Trouble::Limited => format!("{name} is limiting requests. Wait a moment and try again."),
        Trouble::Unreachable if provider.local() => {
            let usual = editor::usual_address(provider);
            let at = if endpoint.is_empty() { usual } else { endpoint };
            format!("Nothing answers at {at}. Start the server and try again.")
        }
        Trouble::Unreachable => {
            format!("Could not reach {name}. Check the internet connection and try again.")
        }
        Trouble::Timeout => format!("{name} did not answer in time. Try again."),
        Trouble::Status(code) => {
            format!("{name} answered with an error, HTTP {code}. You can still type the exact ID.")
        }
        Trouble::Unreadable => {
            format!("{name} sent no readable model list. You can still type the exact ID.")
        }
        Trouble::Cancelled => "Cancelled.".into(),
    }
}

fn hint_line(ui: &mut Ui, text: &str) {
    let muted = colors(ui).muted;
    ui.add(egui::Label::new(words(text, Weight::Regular, size::BODY, muted)).wrap());
}

impl App {
    /// The key and the model for the provider chosen above. `chosen` is true
    /// in the frame in which it was chosen, and puts the cursor on what is
    /// missing first.
    pub(super) fn model_ui(&mut self, ui: &mut Ui, chosen: bool) {
        let provider = self.editor.provider;
        let unkeyed = provider.remote() && !self.connections.ready(provider);
        if provider.remote() {
            self.key_ui(ui, chosen && unkeyed);
            ui.add_space(space::XS);
        }
        self.identify(ui, chosen && !unkeyed);
    }

    /// The key field on its own, for the pages that do not choose a model.
    pub(super) fn key_ui(&mut self, ui: &mut Ui, focus: bool) {
        let provider = self.editor.provider;
        let review = matches!(self.page, Page::Confirm { .. });
        let typed = self.connections.key_ui(ui, provider, focus, !review);
        if typed.changed {
            // A permission was given for the key that was there.
            self.editor.clear_permissions();
        }
        if typed.entered && !review {
            let ctx = ui.ctx().clone();
            if self.connections.ready(provider) {
                self.connections.ask(&ctx, provider, "");
            }
        }
    }

    /// What names the model: an identifier, a label or a simulated profile.
    pub(super) fn identify(&mut self, ui: &mut Ui, focus: bool) {
        let provider = self.editor.provider;
        if !provider.remote() && !provider.local() {
            self.editor.offline_model_ui(ui, focus);
            return;
        }
        let Editor {
            provider,
            name,
            endpoint,
            ..
        } = &mut self.editor;
        self.connections
            .identifier_ui(ui, *provider, endpoint, name, focus);
    }
}
