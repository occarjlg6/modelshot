//! The keys of the hosted providers and the models a provider offers.
//!
//! A key is entered where its provider is chosen. It stays in memory, bound to
//! that provider, until it is removed or the application closes. It outlives
//! that only if the person ticks the box beside it, and then in the password
//! store of the system, never in a file of Modelshot. A model list is asked
//! for by a press of its button or by Enter in the key field above it, and by
//! nothing else. It carries no question of a benchmark.
use super::*;
use crate::icons::{self, Icon};
use eframe::egui::{
    self, Id, Key, Margin, Modifiers, Rect, Role, ScrollArea, Sense, TextWrapMode, Ui, WidgetInfo,
    pos2, vec2,
};
pub(super) use modelshot_engine::keys::HOSTED;
use modelshot_engine::{
    Error, SessionKey, key_in_environment, key_name,
    keys::{self, Notice, flaw, is_key, usable},
    model_list::{self, Catalog, Listed, Trouble},
    names,
    vault::{self, Found, Store},
};
use std::collections::BTreeMap;
use zeroize::Zeroizing;

const ROW: f32 = 32.;
/// What a filled key field shows. It says nothing about the key.
pub(crate) const DOTS: &str = "••••••••••••••••••••";
/// What stands above the models that take no question.
pub(crate) const OTHER_USES: &str = mark!("Other uses, like images, sound or batches");

type Answer = std::result::Result<Catalog, Error>;

pub(super) struct Connections {
    all: BTreeMap<Provider, Connection>,
    home: Home,
    /// Where a key can be kept, if this system has such a place.
    pub store: Option<Arc<dyn Store>>,
    /// The kept keys were asked for. Nothing asks when none is kept.
    opened: bool,
    /// When the note of the kept keys was last read.
    noted: Option<Instant>,
    /// Providers with a key in the environment, which cannot change while the
    /// application runs.
    pub environment: Vec<Provider>,
    /// Providers whose variable holds something else.
    pub unusable: Vec<Provider>,
}

#[derive(Default)]
struct Connection {
    key: Zeroizing<String>,
    list: List,
    /// The address the list belongs to, for a server on this computer.
    endpoint: String,
    /// A list came in and has not been shown yet.
    arrived: bool,
    /// Enter in the key field asked for it, which left the keyboard nowhere.
    entered: bool,
    /// The provider refused the key and the field does not show it yet.
    refused: bool,
    /// The provider refused the key of the environment, which stays the same
    /// for as long as the application runs.
    turned_down: bool,
    /// A run was started with the key as it is.
    sent: bool,
    open: bool,
    /// Narrow the open list to what was typed since it opened.
    typed: bool,
    /// The row the keyboard is on.
    index: Option<usize>,
    /// The button that asks for the list, to know whether it has the focus.
    button: Option<Id>,
    kept: Kept,
    /// Of the key in the store, when it was last read or written there.
    mark: Option<[u8; 32]>,
    work: Option<Work>,
    /// What the password store could not do.
    trouble: Option<Notice>,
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
    /// Of the key in the field at that moment.
    mark: [u8; 32],
    /// The store had a key of this provider before, as far as is written down.
    noted: bool,
    /// The key was edited since.
    edited: bool,
    /// What the person asked for meanwhile. It follows as soon as this ends.
    next: Option<Order>,
}

#[derive(Clone, Copy, PartialEq)]
enum Order {
    Keep,
    /// `asked` by the person, who may have to unlock the store for it and
    /// wants the key in the field. The start of the application is not.
    Open {
        asked: bool,
    },
    Forget,
}

/// The key a provider already has, as its tile shows it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Held {
    /// A request would use it.
    Ready,
    /// In the password store, which has not given it yet, and why.
    Shut(Option<Notice>),
}

impl Held {
    pub fn sign(self) -> (Icon, String) {
        match self {
            Self::Ready => (Icon::Key, t!("Key ready").into()),
            Self::Shut(None | Some(Notice::StayedLocked)) => (
                Icon::Lock,
                t!("Your key is saved. The password store is locked.").into(),
            ),
            Self::Shut(Some(other)) => (Icon::Lock, say(&other.to_string()).into()),
        }
    }
}

enum Done {
    Kept(std::result::Result<(), vault::Trouble>),
    Found(std::result::Result<Found, vault::Trouble>),
    Forgotten(std::result::Result<(), vault::Trouble>),
    /// Another program saved another key since, and nobody asked to delete it.
    Replaced,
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
        error: Error,
    },
}

impl Connection {
    fn forget_list(&mut self) {
        if let List::Asking { cancel, .. } = &self.list {
            cancel.store(true, Ordering::Release);
        }
        self.list = if self.turned_down && self.key.is_empty() {
            let error = Trouble::Key.into();
            List::Failed { key: true, error }
        } else {
            List::Unasked
        };
        self.fold();
    }

    fn fold(&mut self) {
        self.open = false;
        self.arrived = false;
        self.refused = false;
    }

    fn receive(&mut self, provider: Provider, answer: Answer) {
        let environment = self.key.is_empty();
        self.list = match answer {
            Ok(catalog) => {
                self.turned_down &= !environment;
                self.arrived = true;
                List::Known(catalog)
            }
            Err(e) => {
                self.refused = provider.remote()
                    && matches!(e, Error::ModelList(Trouble::Key) | Error::MissingKey(_));
                self.turned_down |= self.refused && environment;
                self.arrived = !self.refused;
                List::Failed {
                    key: self.refused,
                    error: e,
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
        let mut unusable = HOSTED.to_vec();
        unusable.retain(|provider| keys::unusable(*provider));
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
            noted: None,
            environment,
            unusable,
        }
    }

    fn of(&mut self, provider: Provider) -> &mut Connection {
        self.all.entry(provider).or_default()
    }

    /// The key entered for a provider, or nothing when the environment has to
    /// supply it. An unusable one is an error and never a silent fallback.
    pub fn key(&self, provider: Provider) -> Result<Option<SessionKey>> {
        let Some(typed) = self.all.get(&provider).map(|c| c.key.as_str()) else {
            return Ok(None);
        };
        if typed.is_empty() {
            return Ok(None);
        }
        if let Some(flaw) = flaw(provider, typed) {
            return Err(flaw.to_string().into());
        }
        Ok(Some(SessionKey::new(provider, typed.trim())?))
    }

    /// Whether a request to this provider would have a key.
    pub fn ready(&self, provider: Provider) -> bool {
        match self.key(provider) {
            Ok(Some(_)) => true,
            Ok(None) => self.environment.contains(&provider),
            Err(_) => false,
        }
    }

    /// The key a provider has, from what is known already. This contacts
    /// nobody and opens no password store. One that the provider refused or
    /// that cannot be a key does not count.
    pub fn held(&self, provider: Provider) -> Option<Held> {
        let environment = self.environment.contains(&provider);
        let Some(connection) = self.all.get(&provider) else {
            return environment.then_some(Held::Ready);
        };
        if matches!(connection.list, List::Failed { key: true, .. }) {
            None
        } else if !connection.key.is_empty() {
            usable(provider, &connection.key).then_some(Held::Ready)
        } else if environment {
            Some(Held::Ready)
        } else {
            (connection.kept == Kept::Locked).then_some(Held::Shut(connection.trouble))
        }
    }

    /// A run starts with the key in the field.
    pub fn sent(&mut self, provider: Provider) {
        self.of(provider).sent = true;
    }

    /// What the provider said about the key during that run. The field follows,
    /// unless it was edited since.
    pub fn answered(&mut self, provider: Provider, refused: bool) {
        let connection = self.of(provider);
        if !connection.sent {
            return;
        }
        if refused {
            connection.receive(provider, Err(Error::ModelList(Trouble::Key)));
        } else if matches!(connection.list, List::Failed { key: true, .. }) {
            // What an earlier answer said of the key is out of date.
            connection.turned_down &= !connection.key.is_empty();
            connection.forget_list();
        }
    }

    /// Every key of this session, to keep them out of saved data. One in the
    /// field of another provider is never used, and still a secret.
    pub fn entered(&self) -> impl Iterator<Item = SessionKey> {
        self.all.iter().filter_map(|(provider, connection)| {
            SessionKey::new(*provider, connection.key.trim()).ok()
        })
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
        self.opened = true;
        self.home
            .note_key(provider, !matches!(state, State::Refused))
            .unwrap();
        let connection = self.of(provider);
        let (sender, done) = mpsc::channel();
        match state {
            State::Saving => {
                // Never answers, and never hangs up either.
                std::mem::forget(sender);
                connection.work = Some(Work {
                    order: Order::Keep,
                    done,
                    mark: Default::default(),
                    noted: false,
                    edited: false,
                    next: None,
                });
            }
            State::Saved => connection.kept = Kept::This { readable: false },
            State::Readable => connection.kept = Kept::This { readable: true },
            State::Earlier => connection.kept = Kept::Earlier,
            State::Undeleted => {
                connection.kept = Kept::Earlier;
                connection.trouble = Some(keys::undeleted());
            }
            State::Locked => connection.kept = Kept::Locked,
            State::Refused => connection.trouble = Some(keys::unkept(vault::Trouble::Readable)),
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
                    self.order(ctx, provider, Order::Open { asked: false });
                }
            }
        }
        self.follow_note();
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
        let mut unlocked = false;
        for (provider, connection) in &mut self.all {
            let Some(work) = connection.work.take() else {
                continue;
            };
            let result = match work.done.try_recv() {
                Ok(result) => result,
                Err(mpsc::TryRecvError::Empty) => {
                    connection.work = Some(work);
                    continue;
                }
                Err(mpsc::TryRecvError::Disconnected) => match work.order {
                    Order::Keep => Done::Kept(Err(vault::Trouble::Refused)),
                    Order::Open { .. } => Done::Found(Err(vault::Trouble::Refused)),
                    Order::Forget => Done::Forgotten(Err(vault::Trouble::Refused)),
                },
            };
            // Saving or deleting a key opens the store as well.
            unlocked |= matches!(result, Done::Kept(Ok(())) | Done::Forgotten(Ok(())));
            let loaded = connection.settle(result, &work);
            unlocked |= loaded && work.order == (Order::Open { asked: true });
            let next = work.next.filter(|next| match next {
                Order::Keep => usable(*provider, &connection.key),
                _ => connection.kept != Kept::Nothing,
            });
            done.push((*provider, loaded, next));
        }
        for (provider, _, next) in &done {
            // The note follows what the store has, whatever just happened.
            if self.of(*provider).kept == Kept::Nothing {
                let _ = self.home.note_key(*provider, false);
            }
            if let Some(next) = next {
                self.order(ctx, *provider, *next);
            }
        }
        if unlocked {
            // One password opens the store for all of them.
            let locked = self.all.iter().filter(|(_, c)| c.kept == Kept::Locked);
            for provider in locked.map(|(provider, _)| *provider).collect::<Vec<_>>() {
                self.order(ctx, provider, Order::Open { asked: false });
            }
        }
        done.retain(|(_, loaded, _)| *loaded);
        done.into_iter().map(|(provider, ..)| provider).collect()
    }

    /// Another program can delete a saved key. The one in the field goes on
    /// until the application closes, and nothing says that it is saved.
    fn follow_note(&mut self) {
        let saved = |c: &Connection| c.kept != Kept::Nothing && c.work.is_none();
        let soon = |then: Instant| then.elapsed() < Duration::from_secs(1);
        if !self.all.values().any(saved) || self.noted.is_some_and(soon) {
            return;
        }
        self.noted = Some(Instant::now());
        let noted = self.home.kept_keys();
        for (provider, connection) in &mut self.all {
            if saved(connection) && !noted.contains(provider) {
                connection.kept = Kept::Nothing;
                connection.trouble = None;
            }
        }
    }

    /// Let a deletion that is under way end before the application does. That
    /// takes a moment, unless the system waits for a password.
    pub fn finish(&mut self) {
        let ctx = egui::Context::default();
        let end = Instant::now() + Duration::from_secs(2);
        let deleting = |c: &Connection| {
            let work = c.work.as_ref();
            work.is_some_and(|w| w.order == Order::Forget || w.next == Some(Order::Forget))
        };
        while self.all.values().any(deleting) && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(5));
            self.poll(&ctx);
        }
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
        // A deletion is for the key that this window knows of.
        let known = connection.mark;
        let noted = self.home.kept_keys().contains(&provider);
        // Noted before it is kept, so that a key can never be left behind in
        // the store without Modelshot knowing.
        if order == Order::Keep && self.home.note_key(provider, true).is_err() {
            self.of(provider).trouble = Some(Notice::NotNoted);
            return;
        }
        let (sender, done) = mpsc::channel();
        self.of(provider).work = Some(Work {
            order,
            done,
            mark: keys::mark(&key),
            noted,
            edited: false,
            next: None,
        });
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = match order {
                Order::Keep => Done::Kept(store.keep(provider, &key)),
                Order::Open { asked } => Done::Found(store.find(provider, asked)),
                Order::Forget => match known.map(|_| store.find(provider, true)) {
                    Some(Err(trouble)) => Done::Forgotten(Err(trouble)),
                    Some(Ok(Found::Key { key, .. })) if known != Some(keys::mark(&key)) => {
                        Done::Replaced
                    }
                    _ => Done::Forgotten(store.forget(provider)),
                },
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
        connection.entered = false;
        connection.endpoint = endpoint.to_owned();
        let (sender, answer) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        connection.list = List::Asking {
            answer,
            cancel: cancel.clone(),
        };
        // No test may contact a provider, whatever it presses.
        #[cfg(test)]
        if provider.remote() {
            std::mem::forget(sender);
            return;
        }
        let ctx = ctx.clone();
        let endpoint = (!endpoint.is_empty()).then(|| endpoint.to_owned());
        std::thread::spawn(move || {
            let stopped = || cancel.load(Ordering::Acquire);
            let answer =
                model_list::list(provider, endpoint.as_deref(), key.as_ref(), true, stopped);
            let _ = sender.send(answer);
            ctx.request_repaint();
        });
    }

    /// The key of a hosted provider and what is known about it.
    ///
    /// `offer` adds the box that keeps it. The review leaves it out, so that
    /// the only box to tick there is the one that allows the run. What the
    /// store could not do is said on every page.
    fn key_ui(&mut self, ui: &mut Ui, provider: Provider, focus: bool, offer: bool) -> Typed {
        let store = self.store.is_some();
        let mut order = None;
        let Some(variable) = key_name(provider) else {
            return Typed::default();
        };
        let environment = self.environment.contains(&provider);
        let unusable = self.unusable.contains(&provider);
        let connection = self.of(provider);
        let mut result = Typed::default();
        let spot = find::spot(ui, t!("API key"));
        let whole = ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 5.;
            let address = keys::page(provider);
            let page = address.trim_start_matches("https://");
            egui::Sides::new().height(18.).show(
                ui,
                |ui| {
                    let name = (t!("API key"), Topic::ApiKey).into();
                    help::named(ui, name, 16., |ui, text| caption(ui, text));
                },
                |ui| {
                    link(ui, t!("Get a key"), address)
                        .about(ui, Topic::ApiKey)
                        .on_hover_text(t!("Opens {address} in your browser.", address = page));
                },
            );
            let id = key_id(provider);
            // As full as with a key in it, until another one can be pasted.
            let filled = environment && !ui.memory(|m| m.has_focus(id));
            let prompt = if filled {
                DOTS.to_owned()
            } else {
                let name = editor::provider_label(provider);
                t!("Paste your {provider} key", provider = name)
            };
            let entered = enter_in(ui, id);
            let flaw = flaw(provider, &connection.key);
            let refused = matches!(connection.list, List::Failed { key: true, .. });
            // While a key is being typed it is not wrong yet. Enter ends that.
            let typing =
                !entered && ui.memory(|m| m.has_focus(id)) && connection.key.len() < 8;
            let flaw = flaw.filter(|_| !typing);
            let mut field = checked(ui, flaw.is_none() && !refused, |ui| {
                if filled {
                    let ink = colors(ui).ink;
                    ui.visuals_mut().weak_text_color = Some(ink);
                }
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
            if entered && (flaw.is_some() || connection.key.is_empty())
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
            if result.changed {
                connection.edited();
            }
            let typed = !connection.key.is_empty();
            result.entered = entered && typed;
            // Whoever removes a key expects no copy of it to stay.
            let copied = matches!(connection.kept, Kept::This { .. })
                || matches!(&connection.work, Some(w) if w.order == Order::Keep && !w.edited);
            let (mut remove, mut change) = (false, false);
            egui::Sides::new().height(18.).shrink_left().wrap().show(
                ui,
                |ui| {
                    ui.spacing_mut().item_spacing.x = 6.;
                    if let Some(flaw) = flaw {
                        problem(ui, &say(&flaw.to_string()));
                    } else if let List::Failed { key: true, error } = &connection.list {
                        problem(ui, &trouble(provider, &connection.endpoint, error));
                    } else if unusable && !typed && connection.kept != Kept::Locked {
                        small(
                            ui,
                            t!(
                                "{variable} in the environment holds no key of {provider}, so it is not used.",
                                variable,
                                provider = editor::provider_label(provider)
                            ),
                        );
                    } else if usable(provider, &connection.key) || !typed && environment {
                        // The box below tells where the key in the field is.
                        let boxed = store
                            && offer
                            && matches!(connection.kept, Kept::Nothing | Kept::This { .. });
                        let origin = if !typed {
                            t!("Using {variable} from the environment", variable)
                        } else if boxed {
                            String::new()
                        } else if matches!(connection.kept, Kept::This { .. }) {
                            t!("Your saved key. It is sent to this provider only.").into()
                        } else if store {
                            t!("Kept in memory until you close Modelshot.").into()
                        } else {
                            t!("Kept in memory until you close Modelshot. Never saved.").into()
                        };
                        let known = matches!(connection.list, List::Known(_));
                        key_line(ui, known, &origin);
                    } else if connection.kept != Kept::Nothing {
                        small(
                            ui,
                            t!("Paste another key to use it in this session instead."),
                        );
                    } else if !matches!(&connection.work, Some(w) if matches!(w.order, Order::Open { .. })) {
                        small(ui, t!("No key yet."));
                    }
                },
                |ui| {
                    if !typed {
                        if environment {
                            change = action(ui, t!("Change" as key)).clicked();
                        }
                        return;
                    }
                    remove = if copied {
                        action(ui, t!("Remove and delete"))
                            .on_hover_text(t!("Empties the field and deletes the saved copy."))
                    } else {
                        action(ui, t!("Remove key"))
                    }
                    .clicked();
                },
            );
            if change {
                field.response.request_focus();
            }
            if remove {
                if copied {
                    order = connection.want(Order::Forget);
                }
                connection.key = Default::default();
                connection.edited();
                result.changed = true;
                // The action is gone. The next key goes here.
                field.response.request_focus();
            }
            if store {
                let usable = usable(provider, &connection.key);
                let offer = offer && (typed || !environment || connection.kept != Kept::Nothing);
                let (wish, gone) = help::about(ui, Topic::RememberKey, |ui| {
                    connection.keep_ui(ui, usable, offer)
                });
                order = order.or(wish.and_then(|wish| connection.want(wish)));
                if gone {
                    field.response.request_focus();
                }
            }
        });
        find::reach(ui, spot, whole.response.rect);
        help::explains(ui, whole.response.rect, Topic::ApiKey);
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
        let spot = find::spot(ui, t!("Model identifier"));
        let whole = ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 5.;
            let label = (t!("Model identifier"), Topic::Model).into();
            help::named(ui, label, 16., |ui, text| caption(ui, text));
            ui.horizontal(|ui| {
                let button = ask_width(ui);
                let width = ui.available_width() - button - ui.spacing().item_spacing.x;
                connection.field(ui, provider, name, width, focus);
                let asking = matches!(connection.list, List::Asking { .. });
                let text = match &connection.list {
                    List::Asking { .. } => t!("Cancel"),
                    List::Known(_) => t!("Refresh" as action),
                    _ => t!("Load models"),
                };
                ui.add_enabled_ui(ready || asking, |ui| {
                    let button = Push::new(Look::Secondary, text).width(button).show(ui);
                    help::explains(ui, button.rect, Topic::ModelList);
                    connection.button = Some(button.id);
                    if button.clicked() {
                        if asking {
                            connection.forget_list();
                        } else {
                            ask = true;
                        }
                    }
                });
            });
            help::about(ui, Topic::ModelList, |ui| {
                connection.note(ui, provider, name.trim(), ready);
            });
        });
        find::reach(ui, spot, whole.response.rect);
        help::explains(ui, whole.response.rect, Topic::Model);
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
        self.sent = false;
        self.trouble = None;
        if let Some(work) = &mut self.work {
            work.edited = true;
        }
        if matches!(self.kept, Kept::This { .. }) {
            self.kept = Kept::Earlier;
        }
    }

    /// Give the password store something to do, now or after what it does.
    fn want(&mut self, order: Order) -> Option<Order> {
        let Some(work) = &mut self.work else {
            return Some(order);
        };
        work.next = (work.order != order).then_some(order);
        None
    }

    /// Take in what the password store did. Returns whether it gave a key.
    fn settle(&mut self, done: Done, work: &Work) -> bool {
        match done {
            Done::Kept(Ok(())) => {
                self.mark = Some(work.mark);
                self.kept = match work.edited {
                    true => Kept::Earlier,
                    false => Kept::This { readable: false },
                };
            }
            Done::Replaced => {
                // Asked once more, it is this one that has to go.
                self.mark = None;
                self.kept = Kept::Earlier;
                self.trouble = Some(Notice::Replaced);
            }
            Done::Found(Ok(Found::Key { key, readable })) => {
                self.mark = Some(keys::mark(&key));
                // Only the person can put it over what is in the field.
                let asked = work.order == Order::Open { asked: true };
                if work.edited || !asked && !self.key.is_empty() {
                    self.kept = Kept::Earlier;
                    return false;
                }
                self.key = key;
                self.forget_list();
                self.sent = false;
                self.kept = Kept::This { readable };
                return true;
            }
            Done::Found(Ok(Found::Locked)) => self.kept = Kept::Locked,
            Done::Found(Ok(Found::Nothing)) | Done::Forgotten(Ok(())) => {
                self.kept = Kept::Nothing;
            }
            Done::Kept(Err(trouble)) => {
                self.trouble = Some(keys::unkept(trouble));
                // One that another program saved is still there.
                if work.noted && self.kept == Kept::Nothing {
                    self.kept = Kept::Earlier;
                }
            }
            Done::Found(Err(trouble)) => {
                self.kept = Kept::Locked;
                self.trouble = Some(keys::unread(trouble));
            }
            Done::Forgotten(Err(_)) => {
                self.trouble = Some(keys::undeleted());
            }
        }
        false
    }

    /// The box that keeps the key after the application closes, and the only
    /// way to do so. It starts empty. Below it, what the store has or does.
    ///
    /// Returns what the person wants from the store, and whether the control
    /// that had the keyboard is gone.
    fn keep_ui(&mut self, ui: &mut Ui, usable: bool, offer: bool) -> (Option<Order>, bool) {
        let typed = !self.key.is_empty();
        let mut wish = None;
        let mut gone = false;
        let mut press = |ui: &mut Ui, text: &str, order: Order| {
            let button = action(ui, text);
            if button.clicked() {
                wish = Some(order);
                gone = button.has_focus();
            }
        };
        let closed = self.kept == Kept::Locked && !typed;
        let mut keep = None;
        if offer && !closed {
            // Shows what was asked for, also while the store works on it.
            let before = match &self.work {
                Some(work) => match work.next.unwrap_or(work.order) {
                    Order::Keep => true,
                    Order::Forget => false,
                    Order::Open { .. } => matches!(self.kept, Kept::This { .. }),
                },
                None => matches!(self.kept, Kept::This { .. }),
            };
            let mut ticked = before;
            line(ui, 18., |ui| {
                ui.spacing_mut().item_spacing.x = 7.;
                let room = ui.available_width() - 7. - help::SIDE;
                ui.add_enabled_ui(usable, |ui| {
                    ui.set_max_width(room);
                    ui.style_mut().wrap_mode = Some(TextWrapMode::Wrap);
                    ui.checkbox(&mut ticked, say(KEEP));
                });
                help::sign_saying(ui, Topic::RememberKey, &say(PLACE));
            });
            if ticked != before {
                keep = Some(if ticked { Order::Keep } else { Order::Forget });
            }
        }
        if let Some(work) = &self.work {
            // As high as the text it stands in for.
            under_way(
                ui,
                15.,
                match work.order {
                    Order::Keep => {
                        t!("Saving the key. Your system may ask for your password.")
                    }
                    Order::Open { .. } => {
                        t!("Reading your saved key. Your system may ask for your password.")
                    }
                    Order::Forget => {
                        t!("Deleting the saved key. Your system may ask for your password.")
                    }
                },
            );
            return (keep, false);
        }
        if let Some(trouble) = self.trouble.as_ref().filter(|_| !closed) {
            problem(ui, &say(&trouble.to_string()));
        }
        match self.kept {
            Kept::Nothing | Kept::This { .. } if !offer => {}
            Kept::Nothing | Kept::This { readable: false } if self.trouble.is_some() => {}
            Kept::Nothing if !usable => {
                small(
                    ui,
                    t!("Enter your key first. Then you can choose to keep it."),
                );
            }
            Kept::Nothing => {
                small(
                    ui,
                    t!("Optional. An unsaved key is lost when Modelshot closes."),
                );
            }
            Kept::This { readable: false } => {
                small(ui, t!("Saved and encrypted. Clear the box to delete it."));
            }
            Kept::This { readable: true } => problem(
                ui,
                t!(
                    "Your password store no longer has a password, so this key is readable in its file. Clear the box to delete it."
                ),
            ),
            Kept::Earlier | Kept::Locked => {
                let open = Order::Open { asked: true };
                egui::Sides::new().height(18.).shrink_left().wrap().show(
                    ui,
                    |ui| match &self.trouble {
                        Some(trouble) if closed => problem(ui, &say(&trouble.to_string())),
                        _ => {
                            small(
                                ui,
                                if closed {
                                    t!("Your key is saved. The password store is locked.")
                                } else if self.trouble == Some(Notice::Replaced) && usable && offer
                                {
                                    // Not an earlier one: another program has just saved it.
                                    t!("The newer key is not in use. Tick the box to replace it.")
                                } else if !typed || self.trouble == Some(Notice::Replaced) {
                                    t!("Your saved key is not in use.")
                                } else if usable && offer {
                                    t!("An earlier key is still saved. Tick the box to replace it.")
                                } else {
                                    t!("An earlier key is still saved.")
                                },
                            );
                        }
                    },
                    |ui| {
                        if !closed {
                            press(ui, t!("Delete it" as key), Order::Forget);
                            ui.add_space(space::S);
                            press(ui, t!("Use it" as key), open);
                        } else if self.trouble.is_some() {
                            press(ui, t!("Try again"), open);
                        } else {
                            press(ui, t!("Unlock"), open);
                        }
                    },
                );
            }
        }
        (keep.or(wish), gone)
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
            t!("Choose a model or type its exact ID")
        } else {
            t!("Exact model ID")
        };
        let sound =
            name.trim().is_empty() || model_list::askable(provider, name.trim()) && !is_key(name);
        let field = checked(ui, sound, |ui| {
            ui.add(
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
            )
        });
        if focus {
            field.request_focus();
        }
        tell_whole(ui, &field, name, if known { 39. } else { 18. });
        // A dialog or the manual over the form comes first.
        let covered = ui
            .memory(|m| m.top_modal_layer())
            .is_some_and(|top| top != ui.layer_id());
        if !covered && std::mem::take(&mut self.arrived) {
            // Open it for whoever is waiting, not for whoever went on.
            let waiting = [Some(id), Some(key_id(provider)), self.button];
            let focused = ui.memory(|m| m.focused());
            let elsewhere = focused.is_some_and(|other| !waiting.contains(&Some(other)));
            // Whoever scrolled away meanwhile is not pulled back.
            let here = self.entered || focused.is_some() || ui.is_rect_visible(field.rect);
            let chosen = self.listed(provider, name.trim()).is_some();
            if known && !elsewhere && here && !chosen {
                show(&mut self.open, &mut self.typed, &mut self.index);
                field.request_focus();
            } else if self.entered && focused.is_none() {
                // Enter took the keyboard away from the key field. Without a
                // list the identifier is typed here.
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
        if field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
            // What was typed is meant as it is.
            self.open = false;
        }
        if was_open && field.lost_focus() && ui.input(|i| i.key_pressed(Key::Escape)) {
            // Escape closes the list and nothing else.
            self.open = false;
            field.request_focus();
        }
        let c = colors(ui);
        let arrow = Rect::from_min_max(
            pos2(field.rect.right() - 30., field.rect.top()),
            field.rect.right_bottom(),
        );
        // Part of the field for the keyboard, which has the arrow keys.
        let toggle = ui.interact(arrow, id.with("arrow"), Sense::CLICK);
        toggle
            .widget_info(|| WidgetInfo::selected(Role::Button, true, was_open, t!("Show models")));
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
                            t!("No model in the list matches. What you typed is sent as it is."),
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
                let clicked = help::about(ui, Topic::ModelList, |ui| {
                    models(ui, id, &matching, index, current, show, room)
                });
                pick = pick.or(clicked);
            });
        if let Some(model) = pick.and_then(|i| matching.get(i)) {
            *name = model.id.clone();
            self.open = false;
            self.index = None;
            // Put the cursor behind the new text, where typing goes on.
            cursor_behind(&field, name);
        }
    }

    /// Ollama takes a name without a tag as the one tagged `latest`.
    fn listed(&self, provider: Provider, id: &str) -> Option<&Listed> {
        let List::Known(catalog) = &self.list else {
            return None;
        };
        let find = |id: &str| catalog.models.iter().find(|model| model.id == id);
        find(id).or_else(|| {
            let untagged = provider == Provider::Ollama && !id.is_empty() && !id.contains(':');
            untagged.then(|| find(&format!("{id}:latest")))?
        })
    }

    /// One line under the identifier: what the button does, how the request
    /// went, or what the provider says about the chosen model.
    fn note(&self, ui: &mut Ui, provider: Provider, name: &str, ready: bool) {
        let who = editor::provider_label(provider);
        let own = provider == Provider::Compatible;
        let asking = matches!(self.list, List::Asking { .. });
        if is_key(name) {
            problem(
                ui,
                t!(
                    "This looks like an API key. Every snapshot shows the name of its model, so type that here and the key in its own field."
                ),
            );
            return;
        }
        if !asking && !name.is_empty() && !model_list::askable(provider, name) {
            let text = if provider == Provider::Gemini {
                t!(
                    "Not a model identifier of Google Gemini. Write it without \"models/\" in front."
                )
            } else {
                t!("Not a model identifier. It is too long or has a hidden character.")
            };
            problem(ui, text);
            return;
        }
        match &self.list {
            List::Unasked if !ready => {
                small(
                    ui,
                    t!(
                        "Add your key to choose from the models of your account, or type the exact ID."
                    ),
                );
            }
            List::Unasked => {
                let load_models = t!("Load models");
                let text = if own {
                    t!(
                        "{load_models} asks your local server for its list. No question is sent.",
                        load_models
                    )
                } else if provider.local() {
                    t!(
                        "{load_models} asks {provider} for its list. No question is sent.",
                        load_models,
                        provider = who
                    )
                } else if self.key.is_empty() {
                    t!(
                        "{load_models} sends the key to {provider} to get its list. No question is sent.",
                        load_models,
                        provider = who
                    )
                } else {
                    t!(
                        "{load_models} sends the key to {provider} to get its list. No question is sent. Enter in the key field does the same.",
                        load_models,
                        provider = who
                    )
                };
                small(ui, text);
            }
            List::Asking { .. } if own => {
                under_way(ui, 18., t!("Asking your local server for its models…"));
            }
            List::Asking { .. } => {
                let text = t!("Asking {provider} for its models…", provider = who);
                under_way(ui, 18., &text);
            }
            List::Failed { key: true, .. } => {
                small(
                    ui,
                    t!(
                        "{load_models} tries the key again.",
                        load_models = t!("Load models")
                    ),
                );
            }
            List::Failed { error, .. } => {
                problem(ui, &trouble(provider, &self.endpoint, error));
            }
            List::Known(catalog) if catalog.models.is_empty() => {
                small(
                    ui,
                    if own {
                        t!("The list of your local server is empty. You can still type an exact ID.")
                            .into()
                    } else {
                        t!(
                            "The list of {provider} is empty. You can still type an exact ID.",
                            provider = who
                        )
                    },
                );
            }
            List::Known(catalog) => {
                let Some(model) = self.listed(provider, name) else {
                    let count = catalog.models.len();
                    small(
                        ui,
                        match (name.is_empty(), catalog.complete) {
                            (true, true) => plural!(
                                count,
                                "1 model to choose from.",
                                "{n} models to choose from."
                            ),
                            (true, false) => plural!(
                                count,
                                "The first model. Type the exact ID of any other.",
                                "The first {n} models. Type the exact ID of any other."
                            ),
                            (false, _) if own => t!(
                                "Not in the list of your local server. It is sent exactly as typed."
                            )
                            .into(),
                            (false, _) => t!(
                                "Not in the list of {provider}. It is sent exactly as typed.",
                                provider = who
                            ),
                        },
                    );
                    return;
                };
                let end = match (&model.retires, model.deprecated) {
                    (Some(date), _) => Some(t!(
                        "Retires {date}. Later rechecks may not find this model.",
                        date = day(date)
                    )),
                    (None, true) => {
                        Some(t!("Deprecated. Later rechecks may not find this model.").into())
                    }
                    (None, false) => None,
                };
                if let Some(end) = end {
                    let c = colors(ui);
                    line(ui, 18., |ui| {
                        ui.spacing_mut().item_spacing.x = 6.;
                        icons::icon(ui, Icon::Warning, 14., c.warn);
                        let end = words(end, Weight::Medium, size::SMALL, c.warn);
                        ui.add(egui::Label::new(end).wrap());
                    });
                }
                let tokens = model.context.map(whole);
                let released = model.released.as_deref().map(day);
                let facts = match (&model.name, released, tokens) {
                    (None, None, None) if own => t!("In the list of your local server.").into(),
                    (None, None, None) => t!("In the list of {provider}.", provider = who),
                    (None, Some(date), None) => t!("Released {date}.", date),
                    (None, None, Some(tokens)) => t!("Up to {tokens} input tokens.", tokens),
                    (None, Some(date), Some(tokens)) => t!(
                        "Released {date}, up to {tokens} input tokens.",
                        date,
                        tokens
                    ),
                    (Some(name), None, None) => name.clone(),
                    (Some(name), Some(date), None) => {
                        t!("{model}, released {date}.", model = name, date)
                    }
                    (Some(name), None, Some(tokens)) => {
                        t!(
                            "{model}, up to {tokens} input tokens.",
                            model = name,
                            tokens
                        )
                    }
                    (Some(name), Some(date), Some(tokens)) => t!(
                        "{model}, released {date}, up to {tokens} input tokens.",
                        model = name,
                        date,
                        tokens
                    ),
                };
                // A name can start with a small letter, and has no period.
                small(ui, names::sentence(&facts));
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
                let text = truncated(
                    ui,
                    &say(OTHER_USES),
                    medium(size::TINY),
                    c.muted,
                    first.width() - 20.,
                );
                let at = first.left_center() + vec2(10., 4. - text.size().y / 2.);
                ui.painter().galley(at, text, c.muted);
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
                // The list is sorted, so the names most like it are near.
                let near = matching.iter().enumerate();
                let near = near.filter(|(n, _)| *n != i).skip(i.saturating_sub(3));
                let near: Vec<&str> = near.take(6).map(|(_, m)| m.id.as_str()).collect();
                let left_out = model_row(ui, rect, model, &near, current == Some(i));
                if response.clicked() {
                    clicked = Some(i);
                }
                if let Some(all) = left_out {
                    response.on_hover_text(all);
                }
            }
        });
    clicked
}

/// Returns the whole text when the row has no room for all that decides.
fn model_row(ui: &Ui, rect: Rect, model: &Listed, near: &[&str], chosen: bool) -> Option<String> {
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
    let end = ending(model);
    // The end of a model matters more than its name or its age. The identifier
    // is what the person chooses, so the day goes before a part of it does.
    let wide = |text: &str| {
        let text = truncated(ui, text, regular(size::SMALL), c.warn, f32::INFINITY);
        text.size().x + 16.
    };
    let whole = ends(ui, &model.id, medium(size::BODY), c.ink, f32::INFINITY);
    let mut left_out = None;
    let end = end.map(|end| {
        if whole.size().x + wide(&end) <= right - left {
            return end;
        }
        left_out = Some(format!("{}\n{end}", model.id));
        t!("Retires" as model).to_owned()
    });
    let kept = end.as_deref().map_or(0., wide);
    let room = right - left - kept;
    // Models of one maker differ in what follows it, so the maker goes first.
    let id = if whole.size().x > room {
        let near: Vec<String> = near.iter().map(|id| short_maker(id)).collect();
        let id = short_maker(&model.id);
        ends_apart(ui, &id, &near, medium(size::BODY), c.ink, room)
    } else {
        whole.clone()
    };
    if id.size().x < whole.size().x {
        left_out.get_or_insert_with(|| model.id.clone());
    }
    let taken = id.size().x;
    painter.galley(pos2(left, middle - id.size().y / 2.), id, c.ink);
    let (detail, ink) = match (end, &model.name, &model.released) {
        (Some(end), ..) => (end, c.warn),
        (None, Some(name), _) => (name.clone(), c.muted),
        (None, None, Some(released)) => (day(released), c.muted),
        _ => return left_out,
    };
    let room = right - left - taken - 16.;
    if room < 48. && ink != c.warn {
        return left_out;
    }
    let detail = truncated(ui, &detail, regular(size::SMALL), ink, room);
    let at = pos2(right - detail.size().x, middle - detail.size().y / 2.);
    painter.galley(at, detail, ink);
    left_out
}

/// A model with the first letters of its maker.
fn short_maker(id: &str) -> String {
    match id.split_once('/') {
        Some((maker, own)) if maker.chars().count() > 4 => {
            let maker: String = maker.chars().take(3).collect();
            format!("{maker}…/{own}")
        }
        _ => id.to_owned(),
    }
}

/// What the provider announced about the end of a model.
fn ending(model: &Listed) -> Option<String> {
    match (&model.retires, model.deprecated) {
        (Some(date), _) => Some(t!("Retires {date}", date = day(date))),
        (None, true) => Some(t!("Deprecated" as model).into()),
        (None, false) => None,
    }
}

fn key_id(provider: Provider) -> Id {
    Id::unique(("api key", provider.name()))
}

/// The box that keeps a key names the place where it goes. A Mac shows no box
/// until the builds are signed.
pub(crate) const KEEP: &str = if cfg!(windows) {
    mark!("Save this key securely in Windows Credential Manager")
} else if cfg!(target_os = "macos") {
    mark!("Save this key securely in the macOS Keychain")
} else {
    mark!("Save this key securely in GNOME Keyring")
};

/// What that place is. The guide tells what it protects from.
const PLACE: &str = if cfg!(windows) {
    mark!("Credential Manager is the password store of Windows.")
} else if cfg!(target_os = "macos") {
    mark!("Keychain is the password store of macOS.")
} else {
    mark!("GNOME Keyring is the password store of most Linux desktops.")
};

/// What went wrong with a list and what to do about it.
fn trouble(provider: Provider, endpoint: &str, error: &Error) -> String {
    let name = editor::provider_label(provider);
    let own = provider == Provider::Compatible;
    let Error::ModelList(trouble) = error else {
        return sentence(&error.to_string());
    };
    match trouble {
        Trouble::Key if own => {
            t!("Your local server asks for a key, and Modelshot sends none to local servers.")
                .into()
        }
        Trouble::Key if provider.local() => t!(
            "{provider} asks for a key, and Modelshot sends none to local servers.",
            provider = name
        ),
        Trouble::Key => t!(
            "{provider} did not accept this key. Copy it again or create a new one.",
            provider = name
        ),
        Trouble::Forbidden if own => t!(
            "Your local server does not let this key list models. You can still type the exact ID."
        )
        .into(),
        Trouble::Forbidden => t!(
            "{provider} does not let this key list models. You can still type the exact ID.",
            provider = name
        ),
        Trouble::Limited if own => {
            t!("Your local server is limiting requests. Wait a moment and try again.").into()
        }
        Trouble::Limited => t!(
            "{provider} is limiting requests. Wait a moment and try again.",
            provider = name
        ),
        Trouble::Unreachable if provider.local() => {
            let usual = editor::usual_address(provider);
            t!(
                "No server responded at {address}. Start it, or change the address in {advanced_settings}.",
                address = if endpoint.is_empty() { usual } else { endpoint },
                advanced_settings = t!("Advanced settings")
            )
        }
        Trouble::Unreachable => t!(
            "Could not reach {provider}. Check the internet connection and try again.",
            provider = name
        ),
        Trouble::Timeout if own => {
            t!("Your local server did not answer in time. Try again.").into()
        }
        Trouble::Timeout => t!(
            "{provider} did not answer in time. Try again.",
            provider = name
        ),
        Trouble::Status(code) if own => t!(
            "Your local server answered with an error, HTTP {code}. You can still type the exact ID.",
            code
        ),
        Trouble::Status(code) => t!(
            "{provider} answered with an error, HTTP {code}. You can still type the exact ID.",
            provider = name,
            code
        ),
        Trouble::Unreadable if own => {
            t!("Your local server sent no readable model list. You can still type the exact ID.")
                .into()
        }
        Trouble::Unreadable => t!(
            "{provider} sent no readable model list. You can still type the exact ID.",
            provider = name
        ),
        Trouble::Cancelled => t!("Cancelled." as request).into(),
    }
}

/// As wide as the longest text of the button that asks for the list, so
/// nothing moves when it changes.
fn ask_width(ui: &Ui) -> f32 {
    [t!("Load models"), t!("Refresh" as action), t!("Cancel")]
        .map(|text| text_width(ui, text, medium(size::BODY)) + 26.)
        .into_iter()
        .fold(112., f32::max)
}

/// That there is a key and where it comes from. Only an accepted one is green,
/// because nobody has tried the other yet.
fn key_line(ui: &mut Ui, accepted: bool, origin: &str) {
    let c = colors(ui);
    let (icon, state, ink) = if accepted {
        (Icon::Check, t!("Key accepted"), c.good)
    } else {
        (Icon::Key, t!("Key ready"), c.ink)
    };
    icons::icon(ui, icon, 14., ink);
    let mut line = egui::text::LayoutJob::default();
    let text = |font, color| egui::TextFormat::simple(font, color);
    line.append(state, 0., text(medium(size::SMALL), ink));
    if !origin.is_empty() {
        // The space lets the line break here.
        let origin = format!(" {origin}");
        line.append(&origin, space::XS, text(regular(size::SMALL), c.muted));
    }
    ui.add(egui::Label::new(line).wrap());
}

/// What is being waited for.
fn under_way(ui: &mut Ui, height: f32, text: &str) {
    let c = colors(ui);
    line(ui, height, |ui| {
        ui.spacing_mut().item_spacing.x = 7.;
        ui.add(egui::Spinner::new().size(13.).color(c.accent));
        let text = words(text, Weight::Regular, size::SMALL, c.muted);
        ui.add(egui::Label::new(text).wrap());
    });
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
            let entered = self.key_ui(ui, chosen && unkeyed);
            if entered && self.connections.ready(provider) {
                let ctx = ui.ctx().clone();
                self.connections.ask(&ctx, provider, "");
                self.connections.of(provider).entered = true;
            }
            ui.add_space(space::XS);
        }
        self.identify(ui, chosen && !unkeyed);
    }

    /// The key field on its own, for a page or a moment without the model.
    /// Returns whether Enter was pressed on a key.
    pub(super) fn key_ui(&mut self, ui: &mut Ui, focus: bool) -> bool {
        let provider = self.editor.provider;
        let review = matches!(self.page, Page::Confirm { .. });
        let typed = self.connections.key_ui(ui, provider, focus, !review);
        if typed.changed {
            // A permission was given for the key that was there.
            self.editor.clear_permissions();
        }
        if self
            .timer
            .as_ref()
            .is_some_and(|t| t.key.is_some() && t.model.provider == provider)
        {
            small(
                ui,
                t!(
                    "The running schedule uses its own copy of the key it started with, until you stop it."
                ),
            );
        }
        typed.entered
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
