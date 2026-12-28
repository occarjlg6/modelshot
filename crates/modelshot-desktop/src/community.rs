//! What needs an account: signing in, publishing, rating and moderating.
//! Everything here starts with a click, and only the benchmark or the words
//! that someone chose to send leave the computer.
use super::*;
use crate::icons::Icon;
use crate::marketplace::{Answer, SETTLE, WIDTH, finished, language, topic_name, work};
use crate::moderation::{Refusal, Target};
use crate::refusals::told;
use crate::shell::{Edges, page_bar_back, scroll_page};
use egui::Ui;
use library::Origin;
use modelshot_core::bench::{Manifest, Pack};
use modelshot_core::listing::{
    Community, Entry as Item, LICENSES, Listing, Part, Remark, earlier_author, topics,
};
use modelshot_engine::{
    Error,
    account::{
        DEVICE_PAGE, Decision, Given, Login, Mine, Opinions, Pending, Profile, REASONS, Service,
        Session, State,
    },
    load_pack,
};
use modelshot_lang::{plural, say, t};
use std::collections::BTreeMap;

/// The languages of the form. A file can name any other one.
const LANGUAGES: [&str; 20] = [
    "en", "es", "ar", "eu", "ca", "zh", "nl", "fr", "gl", "de", "hi", "it", "ja", "ko", "pl", "pt",
    "ru", "tr", "uk", "mul",
];

/// The same with their names, in the order of a reader who looks for one: the
/// language of the window, the others by name and at last more than one.
fn languages() -> Vec<(&'static str, String)> {
    let mut named = LANGUAGES.map(|code| (code, language(code))).to_vec();
    named.sort_by_cached_key(|(code, name)| {
        let own = *code == modelshot_lang::current().code();
        (*code == "mul", !own, modelshot_lang::folded(name))
    });
    named
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum View {
    SignIn,
    Account,
    Publish,
    Moderation,
}

impl View {
    /// The section of the manual about the page.
    pub fn subject(self) -> Topic {
        match self {
            Self::SignIn => Topic::SignIn,
            Self::Account => Topic::Account,
            Self::Publish => Topic::Publish,
            Self::Moderation => Topic::Moderation,
        }
    }
}

/// A page of the account, for whoever comes back to it.
pub(super) struct Visit {
    pub view: View,
    /// Where its sign-in leads.
    next: Option<View>,
    /// The number of the form that publishes.
    form: Option<usize>,
}

/// What a worker is doing. A second click on the same thing starts nothing.
#[derive(Clone, PartialEq, Debug)]
pub(super) enum Task {
    Code,
    SignIn,
    /// On every computer, or only on this one.
    SignOut(bool),
    Leave,
    Profile,
    /// The name and version that are published.
    Publish(String, String),
    Withdraw(String, String),
    Ratings(String),
    /// The name of the benchmark, and the stars unless they are taken back.
    Rate(String, Option<u8>),
    /// The name of the benchmark.
    Report(String),
    Unreport(u64),
    Pending,
    /// The file that a moderator opens.
    Preview(File),
    Decide,
}

/// One exact file: name, version and digest.
pub(super) type File = [String; 3];

pub(super) enum Reply {
    Code(Login),
    Session(Session),
    Profile(Profile),
    Ratings(Opinions),
    Pending(Pending),
    Listing(Box<Listing>),
    Published(State),
    Done,
}

#[derive(Default)]
pub(super) struct Desk {
    /// Missing where the marketplace has no accounts.
    pub service: Option<Service>,
    pub session: Option<Session>,
    /// The one that ended last.
    ended: Option<Session>,
    pub profile: Option<Profile>,
    /// Something has changed since. What is shown stays until the new answer
    /// arrives, so that the page does not jump under the pointer.
    old_profile: bool,
    pub view: Option<View>,
    /// When its page took the place of another one.
    opened: Option<Instant>,
    /// Where a sign-in leads.
    next: Option<View>,
    /// The code to enter on GitHub, and how to stop waiting for it.
    code: Option<(Login, Arc<AtomicBool>)>,
    /// What runs, and the session it uses.
    tasks: Vec<(Task, Option<Session>, Answer<Reply>)>,
    /// Why the account or the ratings could not be read.
    pub problem: Option<Error>,
    pub form: Option<Form>,
    /// The forms of other benchmarks, as they were left.
    kept: Vec<Form>,
    /// The benchmark whose page was opened last. The next one starts without
    /// its problem.
    about: String,
    pub ratings: Option<(String, Opinions)>,
    old_ratings: bool,
    /// Ratings and reports stay as they were left, each with its benchmark.
    opinions: Vec<Opinion>,
    complaints: BTreeMap<String, Complaint>,
    pub pending: Option<Pending>,
    pub old_pending: bool,
    /// What a moderator has opened and may approve.
    pub read: Vec<File>,
    pub refusals: Vec<Refusal>,
    /// The account that a moderator is about to close, and the entry where
    /// that was asked.
    pub ban: Option<(u64, Target)>,
    /// What waits for a second click.
    pub sure: Option<Task>,
    /// Someone deleted the account, and no answer says whether it is gone.
    pub gone: bool,
    /// What the line for messages says next.
    told: Option<String>,
}

/// The rating that someone is giving.
struct Opinion {
    login: String,
    name: String,
    /// The one that the marketplace has.
    given: (u8, String),
    stars: u8,
    text: String,
}

impl Opinion {
    /// Whether it says something else than the marketplace has.
    fn begun(&self) -> bool {
        (self.stars, self.text.trim()) != (self.given.0, self.given.1.as_str())
    }

    fn is(&self, name: &str) -> bool {
        self.name.eq_ignore_ascii_case(name)
    }
}

/// The report that someone is writing.
#[derive(Default)]
struct Complaint {
    /// Whoever was signed in while it was written.
    login: String,
    reason: usize,
    detail: String,
    /// Without the name of the account.
    nameless: bool,
}

/// A benchmark on its way to the marketplace.
#[derive(Default)]
pub(super) struct Form {
    /// Tells it from every other form of this window.
    number: usize,
    /// Whose form it is, once someone has signed in.
    login: String,
    /// The benchmark as the library keeps it, and the file it was chosen from.
    pack: Option<Pack>,
    file: Option<PathBuf>,
    remarks: Vec<Remark>,
    /// What the author writes, with a pack that has no questions.
    listing: Option<Listing>,
    topics: String,
    /// The author that the benchmark names already is the same person.
    own: bool,
    rights: bool,
    /// The terms that were accepted, by their date.
    accepted: Option<String>,
    /// Problems are shown after the first attempt, not while typing.
    tried: bool,
}

impl Form {
    /// What stands in the form before anyone has written in it.
    fn blank(pack: &Pack, login: &str) -> Listing {
        let mut before = pack.manifest.clone().unwrap_or_else(|| Manifest {
            schema: 1,
            ..Default::default()
        });
        let nobody = ["", same!("Local author"), same!("Unknown")];
        if nobody.contains(&before.author.trim()) {
            before.author = login.into();
        }
        let terms = LICENSES.iter().find(|(id, _)| before.license == *id);
        let mut listing = Listing::new(Pack {
            name: pack.name.clone(),
            version: pack.version.clone(),
            families: Vec::new(),
            manifest: Some(before),
        });
        if let Some((id, _)) = terms {
            listing.license = (*id).into();
        }
        listing
    }

    pub fn new(pack: Pack, file: Option<PathBuf>, login: &str) -> Self {
        static FORMS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);
        Self {
            number: FORMS.fetch_add(1, Ordering::Relaxed),
            login: login.into(),
            listing: Some(Self::blank(&pack, login)),
            remarks: Listing::new(pack.clone()).remarks(),
            pack: Some(pack),
            file,
            ..Default::default()
        }
    }

    /// Whether something was written that is not published yet.
    fn begun(&self) -> bool {
        let (Some(pack), Some(listing)) = (&self.pack, &self.listing) else {
            return false;
        };
        !self.topics.trim().is_empty() || *listing != Self::blank(pack, &self.login)
    }

    #[cfg(test)]
    pub fn confirm(&mut self, terms: &str) {
        (self.rights, self.accepted) = (true, Some(terms.into()));
    }

    #[cfg(test)]
    pub fn confirmed(&self) -> bool {
        self.rights || self.accepted.is_some()
    }

    #[cfg(test)]
    pub fn entitle(&mut self, title: &str) {
        self.listing.as_mut().unwrap().title = title.into();
    }

    #[cfg(test)]
    pub fn license(&mut self, terms: &str) {
        self.listing.as_mut().unwrap().license = terms.into();
    }

    /// Everything that a listing needs.
    #[cfg(test)]
    pub fn describe(&mut self, title: &str) {
        self.entitle(title);
        let listing = self.listing.as_mut().unwrap();
        listing.summary = "What a query returns, worked out by reading it.".into();
        listing.tags = topics("SQL");
    }

    /// The title and the author.
    #[cfg(test)]
    pub fn facts(&self) -> (&str, &str) {
        let listing = self.listing.as_ref().unwrap();
        (&listing.title, author(listing))
    }

    /// Nothing is confirmed for longer than the page is open.
    fn doubt(&mut self) {
        (self.rights, self.accepted) = (false, None);
    }

    /// Whoever signs in goes on with a form that nobody owned.
    fn belong(&mut self, login: &str) {
        self.login = login.into();
        let manifest = self.listing.as_mut().and_then(|l| l.pack.manifest.as_mut());
        if let Some(manifest) = manifest.filter(|m| m.author.is_empty()) {
            manifest.author = login.into();
        }
    }

    /// Its number, once a benchmark was chosen.
    fn chosen(&self) -> Option<usize> {
        self.pack.as_ref().map(|_| self.number)
    }

    fn is(&self, name: &str, version: &str) -> bool {
        let listing = self.listing.as_ref();
        listing.is_some_and(|l| l.pack.name == name && l.pack.version == version)
    }

    /// The file to publish under these terms, or nothing while something is
    /// missing.
    fn finish(&self, terms: &str) -> Result<Option<Listing>> {
        let (Some(pack), Some(listing)) = (&self.pack, &self.listing) else {
            return Ok(None);
        };
        let accepted = self.accepted.as_deref() == Some(terms);
        if !(self.rights && accepted && listing.problems().is_empty()) {
            return Ok(None);
        }
        let author = author(listing).to_owned();
        let mut listing = listing.clone();
        listing.pack = Pack {
            families: pack.families.clone(),
            manifest: pack.manifest.clone(),
            ..listing.pack
        };
        if let Some(manifest) = listing.pack.manifest.as_mut().filter(|_| self.own) {
            manifest.author.clear();
        }
        listing.credit(&author)?;
        listing.validate()?;
        if let Some(remark) = listing.remarks().into_iter().find(|r| r.secret) {
            let finding = sentence(&remark.to_string());
            return Err(t!("{finding} Remove it before you publish.", finding).into());
        }
        Ok(Some(listing))
    }
}

fn author(listing: &Listing) -> &str {
    let manifest = listing.pack.manifest.as_ref();
    manifest.map_or("", |m| m.author.as_str())
}

/// The terms that a file keeps beside the chosen ones, as the marketplace will
/// show them.
fn earlier_terms(before: &Manifest, listing: &Listing) -> Option<String> {
    let mut file = listing.clone();
    file.pack.manifest = Some(before.clone());
    // It writes the credits first. What else is missing does not matter here.
    let _ = file.credit(author(listing));
    file.entry(&[], "").ok()?.earlier_terms
}

fn signed_in(session: &Session) -> String {
    t!("You are signed in as {account}.", account = session.login)
}

/// Whether the answer to a change was lost, which may have been made then.
fn unanswered(error: &Error) -> bool {
    matches!(error, Error::Service(refusal) if refusal.code.starts_with("unanswered"))
}

impl Desk {
    /// What people think of a benchmark, and how many gave each number of
    /// stars. The list has new ratings some minutes later than its page.
    pub fn heard(&self, entry: &Item) -> (Option<Community>, Option<[u32; 5]>) {
        let mut community = entry.community.clone();
        let loaded = self.ratings.as_ref().filter(|(n, _)| *n == entry.name);
        let counts = loaded.and_then(|(_, found)| found.counts);
        if let (Some(community), Some(counts), false) = (&mut community, counts, self.old_ratings) {
            community.ratings = counts.iter().sum();
            community.stars = (1..).zip(counts).map(|(stars, n)| stars * n).sum();
        }
        (community, counts)
    }

    /// The marketplace says that it has accounts.
    pub fn connect(&mut self, service: Option<Service>, home: &Home) {
        let first = self.service.is_none();
        if first {
            self.service = service;
        }
        // Whoever is signing in has a code on the screen.
        if self.view != Some(View::SignIn) {
            self.look(home);
        }
        if first {
            self.told = None;
        }
    }

    /// Take up a sign-in that was made in the terminal.
    fn look(&mut self, home: &Home) {
        if self.session.is_none()
            && let Some(session) = self.kept_session(home)
        {
            self.told = Some(self.adopt_and_tell(session));
        }
    }

    /// The session that this computer keeps. The file of the last one can stay
    /// a while after it ended.
    fn kept_session(&self, home: &Home) -> Option<Session> {
        let kept = self.service.as_ref()?.session(home);
        kept.filter(|kept| self.ended.as_ref() != Some(kept))
    }

    /// What was written and not sent, which would be lost with the window or
    /// the session.
    pub fn unsent(&self) -> Vec<&'static str> {
        let written = |c: &Complaint| !c.detail.trim().is_empty();
        let mut facts = Vec::new();
        if self.form.iter().chain(&self.kept).any(Form::begun) {
            facts.push(t!("You have an unsent publication."));
        }
        if self.opinions.iter().any(Opinion::begun) {
            facts.push(t!("You have an unsent rating."));
        }
        if self.complaints.values().any(written) {
            facts.push(t!("You have an unsent report."));
        }
        if self.refusals.iter().any(Refusal::begun) {
            facts.push(t!("You have an unsent moderation reason."));
        }
        facts
    }

    pub fn busy(&self, task: &Task) -> bool {
        self.tasks.iter().any(|(t, ..)| t == task)
    }

    #[cfg(test)]
    pub fn working(&self) -> bool {
        // Someone else ends a sign-in, on a page of GitHub.
        self.tasks.iter().any(|(t, ..)| *t != Task::SignIn)
    }

    #[cfg(test)]
    pub fn complain(&mut self, detail: &str) {
        let about = self.about.clone();
        self.complaints.entry(about).or_default().detail = detail.into();
    }

    #[cfg(test)]
    pub fn opine(&mut self, stars: u8, text: &str) {
        let about = &self.about;
        let opinion = self.opinions.iter_mut().find(|o| o.is(about)).unwrap();
        (opinion.stars, opinion.text) = (stars, text.into());
    }

    fn ask(
        &mut self,
        task: Task,
        ask: impl FnOnce(Service, Option<Session>) -> std::result::Result<Reply, Error> + Send + 'static,
    ) {
        let Some(service) = self.service.clone().filter(|_| !self.busy(&task)) else {
            return;
        };
        let used = self.session.clone();
        let session = used.clone();
        let answer = work(move || ask(service, session));
        self.tasks.push((task, used, answer));
    }

    /// The same for what only an account can do.
    pub fn signed(
        &mut self,
        task: Task,
        ask: impl FnOnce(Service, Session) -> std::result::Result<Reply, Error> + Send + 'static,
    ) {
        if self.session.is_some() {
            self.ask(task, |service, session| match session {
                Some(session) => ask(service, session),
                None => Err(Error::SignedOut),
            });
        }
    }

    /// The buttons at the top of a page stand where those of the page before
    /// stood, so a second click there must not press them. In moderation the
    /// next entry moves to the place of the one that was decided.
    pub fn settling(&self) -> bool {
        self.opened.is_some_and(|at| at.elapsed() < SETTLE)
    }

    #[cfg(test)]
    pub fn settle(&mut self) {
        self.opened = None;
    }

    /// Open a page of the account, after a sign-in when it needs one.
    pub fn open(&mut self, view: View, home: &Home) {
        self.leave_page();
        self.look(home);
        self.opened = Some(Instant::now());
        if self.session.is_some() {
            self.view = Some(view);
            if view == View::Account {
                // Something may have been approved since the last visit.
                self.refresh();
            }
            if let Some(form) = self.form.as_mut().filter(|_| view == View::Publish) {
                form.doubt();
            }
        } else {
            self.next = Some(view);
            self.view = Some(View::SignIn);
        }
    }

    /// What the page shows, unless it is the marketplace itself.
    pub fn visit(&self) -> Option<Visit> {
        let form = self
            .form
            .as_ref()
            .filter(|_| self.view == Some(View::Publish));
        Some(Visit {
            view: self.view?,
            next: self.next,
            form: form.and_then(Form::chosen),
        })
    }

    /// Whether that page still has something to show. Nobody signs in twice, and
    /// what was published has no form any more.
    pub fn shows(&self, visit: &Visit) -> bool {
        let signed_in = self.session.is_some();
        let mut forms = self.form.iter().chain(&self.kept).filter_map(Form::chosen);
        self.service.is_some()
            && signed_in == (visit.view != View::SignIn)
            && (visit.view != View::Moderation || self.profile.as_ref().is_none_or(|p| p.moderator))
            && visit
                .form
                .is_none_or(|form| forms.any(|number| number == form))
    }

    pub fn moderates(&self) -> bool {
        self.profile.as_ref().is_some_and(|p| p.moderator)
    }

    /// Show that page again. What was confirmed in a form is asked again.
    pub fn return_to(&mut self, visit: &Visit, home: &Home) {
        if visit.form.is_some() && self.form.as_ref().and_then(Form::chosen) != visit.form {
            let known = self.kept.iter().position(|f| f.chosen() == visit.form);
            let form = known.map(|i| self.kept.swap_remove(i));
            let before = std::mem::replace(&mut self.form, form);
            self.kept.extend(before.filter(|f| f.pack.is_some()));
        }
        if self.view != Some(visit.view) {
            self.open(visit.next.unwrap_or(visit.view), home);
            self.next = visit.next;
        } else if let Some(form) = &mut self.form {
            form.doubt();
        }
    }

    /// Stop waiting for a code and forget half-made decisions.
    pub fn leave_page(&mut self) {
        if let Some((_, stop)) = self.code.take() {
            stop.store(true, Ordering::Relaxed);
        }
        // One that hangs would keep the next code from being asked for.
        self.tasks
            .retain(|(t, ..)| !matches!(t, Task::Code | Task::SignIn));
        self.view = None;
        self.problem = None;
        self.sure = None;
        self.ban = None;
    }

    /// Read the account again. An answer that is on its way may be older than
    /// the change.
    fn refresh(&mut self) {
        self.tasks.retain(|(t, ..)| *t != Task::Profile);
        self.old_profile = true;
    }

    /// The same with everything that a change without an answer may have
    /// touched, so that the page shows whether it was made.
    fn look_again(&mut self) {
        self.refresh();
        self.tasks
            .retain(|(t, ..)| !matches!(t, Task::Ratings(_) | Task::Pending));
        self.old_ratings = true;
        self.old_pending = true;
        self.problem = None;
    }

    fn forget(&mut self) {
        // What was asked for this account must not appear in the next one.
        self.tasks.retain(|(t, ..)| {
            !matches!(
                t,
                Task::Profile | Task::Pending | Task::Ratings(_) | Task::Preview(_)
            )
        });
        self.ended = self.session.take().or(self.ended.take());
        self.profile = None;
        self.pending = None;
        self.ratings = None;
        self.read.clear();
    }

    /// The same when the person leaves, and nobody goes on with their words.
    fn leave(&mut self) {
        self.forget();
        self.leave_page();
        self.drop_words();
    }

    /// Whether words of someone else would not outlast a sign-in as `login`.
    fn others(&self, login: &str) -> bool {
        let written = |c: &Complaint| !c.detail.trim().is_empty();
        let foreign = |name: &str| !name.is_empty() && name != login;
        let mut forms = self.form.iter().chain(&self.kept);
        if forms.any(|f| foreign(&f.login)) {
            // Then everything goes.
            return !self.unsent().is_empty();
        }
        let mut opinions = self.opinions.iter();
        let mut complaints = self.complaints.values();
        let mut refusals = self.refusals.iter();
        opinions.any(|o| o.begun() && o.login != login)
            || complaints.any(|c| written(c) && foreign(&c.login))
            || refusals.any(|r| r.begun() && r.author != login)
    }

    fn drop_words(&mut self) {
        self.form = None;
        self.kept.clear();
        self.opinions.clear();
        self.complaints.clear();
        self.refusals.clear();
    }

    /// Go on as whoever has signed in, on the page that needed it.
    fn enter(&mut self, session: Session, home: &Home) -> String {
        let told = self.adopt_and_tell(session);
        self.code = None;
        self.view = None;
        if let Some(next) = self.next.take() {
            self.open(next, home);
        }
        told
    }

    /// Someone has signed in, here or in the terminal. Nothing goes out under a
    /// name that nobody was told, and no word is lost in silence.
    fn adopt_and_tell(&mut self, session: Session) -> String {
        let told = signed_in(&session);
        let lost = self.others(&session.login);
        self.adopt(session);
        match lost {
            true => format!(
                "{told} {}",
                t!("What the other account had not sent yet was discarded.")
            ),
            false => told,
        }
    }

    pub fn adopt(&mut self, session: Session) {
        let mut forms = self.form.iter().chain(&self.kept);
        if forms.any(|f| !f.login.is_empty() && f.login != session.login) {
            self.drop_words();
        }
        for form in self.form.iter_mut().chain(&mut self.kept) {
            form.belong(&session.login);
        }
        self.opinions.retain(|o| o.login == session.login);
        self.complaints
            .retain(|_, c| c.login.is_empty() || c.login == session.login);
        self.refusals.retain(|r| r.author == session.login);
        self.tasks.retain(|(t, ..)| !matches!(t, Task::Ratings(_)));
        self.ratings = None;
        self.session = Some(session);
        self.gone = false;
    }

    /// Show the form of a benchmark, as it was left if it was open before.
    pub fn choose(&mut self, pack: Pack, file: Option<PathBuf>) {
        let same = |f: &Form| f.pack.as_ref() == Some(&pack);
        if self.form.as_ref().is_some_and(same) {
            return;
        }
        let known = self.kept.iter().position(same);
        let known = known.map(|i| self.kept.swap_remove(i));
        let login = self.session.as_ref().map_or("", |s| &s.login);
        let next = known.unwrap_or_else(|| Form::new(pack, file, login));
        let before = self.form.replace(next);
        self.kept.extend(before.filter(|f| f.pack.is_some()));
    }

    /// Keep the reasons of whoever is signed in.
    pub fn keep_refusals(&mut self, mut refusals: Vec<Refusal>) {
        if let Some(session) = &self.session {
            let new = refusals.iter_mut().filter(|r| r.author.is_empty());
            new.for_each(|r| r.author.clone_from(&session.login));
        }
        self.refusals = refusals;
    }

    pub fn read_profile(&mut self) {
        if (self.profile.is_none() || self.old_profile) && self.problem.is_none() {
            self.signed(Task::Profile, |service, session| {
                service.profile(&session).map(Reply::Profile)
            });
        }
    }
}

/// Two buttons that ask again before something is gone.
pub(super) fn confirm(
    ui: &mut Ui,
    topic: Topic,
    text: &str,
    (act, keep): (&str, &str),
) -> Option<bool> {
    let mut answer = None;
    // Another question can have the same words elsewhere on the page.
    let new = passes_shown(ui, ui.next_auto_id().with(("question", text))) < 2;
    let question = ui.scope(|ui| {
        callout_with(ui, Tone::Warn, text, |ui| {
            ui.horizontal(|ui| {
                if secondary(ui, act).about(ui, topic).clicked() {
                    answer = Some(true);
                }
                if quiet(ui, keep).about(ui, topic).clicked() {
                    answer = Some(false);
                }
            });
        });
    });
    if new {
        // It can open below what the window shows.
        ui.scroll_to_rect(question.response.rect, None);
    }
    answer
}

/// A few words after a button. They move to the next line together, because a
/// text that breaks inside a row of buttons is drawn over them.
fn trailing(ui: &mut Ui, text: impl Into<String>) {
    let muted = colors(ui).muted;
    let text = words(text, Weight::Regular, size::BODY, muted);
    ui.add(egui::Label::new(text).extend());
}

/// The same under a line of the account, about what waits for the answer. The
/// task itself after a yes.
fn asked(ui: &mut Ui, sure: &mut Option<Task>, text: &str, answers: (&str, &str)) -> Option<Task> {
    let mut answer = None;
    aside(ui, |ui| {
        answer = confirm(ui, Topic::Account, text, answers);
    });
    let task = answer.and_then(|_| sure.take());
    task.filter(|_| answer == Some(true))
}

/// What to ask before a rating is deleted.
fn delete_question(given: &Given) -> String {
    let name = &given.name;
    if given.hidden {
        t!(
            "Delete your comment on {name}? This cannot be undone.",
            name
        )
    } else {
        t!("Delete your rating of {name}? This cannot be undone.", name)
    }
}

/// Text that someone wrote, on as many lines as it needs.
pub(super) fn written(ui: &mut Ui, text: &str) {
    let ink = colors(ui).ink;
    let text = words(text, Weight::Regular, size::BODY, ink);
    ui.add(egui::Label::new(text).wrap());
}

impl App {
    /// Take in what the workers for the account have done.
    pub(super) fn desk_poll(&mut self, ctx: &egui::Context) {
        let desk = &mut self.market.desk;
        if let Some(told) = desk.told.take() {
            self.status = Some((told, false));
        }
        if desk.tasks.is_empty() {
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(100));
        let mut done = Vec::new();
        desk.tasks.retain(|(task, used, answer)| {
            let result = finished(answer);
            let waiting = result.is_none();
            done.extend(result.map(|r| (task.clone(), used.clone(), r)));
            waiting
        });
        for (task, used, result) in done {
            match result {
                Ok(reply) => {
                    if let Err(e) = self.desk_received(task, reply) {
                        self.status = Some((sentence(&e.to_string()), true));
                    }
                }
                Err(Error::SignedOut) => self.desk_ended(used),
                Err(e) => self.desk_failed(&task, e),
            }
        }
    }

    /// The marketplace no longer knows this session.
    fn desk_ended(&mut self, used: Option<Session>) {
        let desk = &mut self.market.desk;
        // An answer to an earlier session says nothing about this one.
        let Some(ended) = used.filter(|used| desk.session.as_ref() == Some(used)) else {
            return;
        };
        // Whoever signs in again goes on with the words they had.
        desk.forget();
        desk.refusals.iter_mut().for_each(|r| r.sent = false);
        let mut left = false;
        if let Some(service) = &desk.service {
            left = service.session(&self.home).is_none();
            let _ = service.forget(&self.home, &ended);
        }
        // Someone may have signed in again from the terminal.
        let text = if let Some(newer) = desk.kept_session(&self.home) {
            let other = newer.login != ended.login;
            let told = desk.adopt_and_tell(newer);
            if other {
                self.status = Some((told, true));
                return;
            }
            t!("You signed in again on this computer. Try once more.")
        } else {
            if let Some(view) = desk.view {
                desk.open(view, &self.home);
            }
            if desk.gone || left {
                // The page that signs in says what that would do now. The
                // terminal may have deleted the account.
                t!("Your session has ended.")
            } else {
                t!("Your session has ended. Sign in again.")
            }
        };
        self.status = Some((text.into(), true));
    }

    fn desk_failed(&mut self, task: &Task, error: Error) {
        let text = match &error {
            // Its publisher chooses another title, not the moderator.
            Error::Service(refusal) if *task == Task::Decide && refusal.code == "title-taken" => t!(
                "Another public question set already has this title. Reject this one and ask for another title."
            )
            .into(),
            _ => told(&error),
        };
        let desk = &mut self.market.desk;
        let lost = unanswered(&error);
        if lost {
            desk.look_again();
            desk.gone |= *task == Task::Leave;
        }
        match task {
            Task::SignOut(false) if matches!(error, Error::Io(_)) => {
                let text = t!(
                    "This computer could not delete the session, so you are signed in again when the program starts. {reason}",
                    reason = text
                );
                self.status = Some((text, true));
            }
            Task::SignOut(false) => {
                let text = t!(
                    "You are signed out on this computer. The marketplace did not answer, so the session ends there on its own within 90 days."
                );
                self.status = Some((text.into(), false));
            }
            Task::SignOut(true) if !lost => {
                let text = t!(
                    "Your other computers are still signed in. {reason}",
                    reason = text
                );
                self.status = Some((text, true));
            }
            // Whoever has gone to another page no longer asks for it.
            Task::Ratings(name) if *name != desk.about || desk.view.is_some() => {}
            Task::Pending if desk.view != Some(View::Moderation) => {}
            Task::Profile | Task::Ratings(_) | Task::Pending => {
                match task {
                    Task::Profile => desk.profile = None,
                    Task::Pending => desk.pending = None,
                    _ => {}
                }
                desk.problem = Some(error);
            }
            _ => {
                match task {
                    Task::Code | Task::SignIn => desk.code = None,
                    // The terms may have changed.
                    Task::Publish(..) => desk.refresh(),
                    Task::Decide => {
                        desk.old_pending = true;
                        desk.refusals.iter_mut().for_each(|r| r.sent = false);
                    }
                    _ => {}
                }
                self.status = Some((text, true));
            }
        }
    }

    fn desk_received(&mut self, task: Task, reply: Reply) -> Result<()> {
        let desk = &mut self.market.desk;
        let mut told = None;
        let mut changed = false;
        match (task, reply) {
            (_, Reply::Code(login)) if desk.view == Some(View::SignIn) => {
                let stop = Arc::new(AtomicBool::new(false));
                desk.code = Some((login.clone(), stop.clone()));
                desk.ask(Task::SignIn, move |service, _| {
                    let session = service.wait(&login, &stop)?;
                    Ok(session.map_or(Reply::Done, Reply::Session))
                });
            }
            // Whoever left the page before the code was used is not signed in.
            (_, Reply::Session(session)) if desk.code.is_some() => {
                desk.code = None;
                if let Some(service) = &desk.service {
                    service.keep(&self.home, &session)?;
                }
                told = Some(desk.enter(session, &self.home));
            }
            (_, Reply::Profile(profile)) => {
                if profile.moderator && desk.profile.is_none() {
                    // Those on screen came without what hides one of them.
                    desk.tasks.retain(|(t, ..)| !matches!(t, Task::Ratings(_)));
                    desk.old_ratings = true;
                }
                desk.profile = Some(profile);
                desk.old_profile = false;
                desk.gone = false;
            }
            (Task::Ratings(name), Reply::Ratings(found)) => {
                desk.refusals.retain(|r| r.rated(&name, &found.ratings));
                desk.ratings = Some((name, found));
                desk.old_ratings = false;
            }
            (_, Reply::Pending(pending)) => {
                if desk.pending.is_some() && desk.view == Some(View::Moderation) {
                    desk.opened = Some(Instant::now());
                }
                desk.refusals.retain(|r| r.listed(&pending));
                desk.pending = Some(pending);
                desk.old_pending = false;
            }
            (Task::Preview(file), Reply::Listing(listing)) => {
                if desk.view == Some(View::Moderation) && self.page == Page::Marketplace {
                    desk.read.push(file);
                    self.guard_pack(&listing.pack)?;
                    self.library.preview(listing.pack, Origin::Moderation);
                    self.page = Page::Library;
                }
            }
            (Task::Publish(name, version), Reply::Published(state)) => {
                desk.kept.retain(|f| !f.is(&name, &version));
                if desk.form.as_ref().is_some_and(|f| f.is(&name, &version)) {
                    desk.form = None;
                    if desk.view == Some(View::Publish) {
                        desk.open(View::Account, &self.home);
                    }
                }
                desk.refresh();
                changed = state == State::Public;
                told = Some(match state {
                    State::Public => t!(
                        "{benchmark} {version} is published.",
                        benchmark = name,
                        version
                    ),
                    _ => t!(
                        "{benchmark} {version} was sent. It is published after a moderator approves it.",
                        benchmark = name,
                        version
                    ),
                });
            }
            (Task::Withdraw(name, version), _) => {
                let others = desk.profile.as_ref().is_some_and(|p| {
                    let same =
                        |m: &&Mine| m.name.eq_ignore_ascii_case(&name) && m.version != version;
                    p.listings
                        .iter()
                        .filter(same)
                        .any(|m| m.state == State::Public)
                });
                desk.refresh();
                changed = true;
                told = Some(if others {
                    t!(
                        "{benchmark} {version} is no longer in the marketplace. Other versions of it still are.",
                        benchmark = name,
                        version
                    )
                } else {
                    t!(
                        "{benchmark} {version} is no longer in the marketplace.",
                        benchmark = name,
                        version
                    )
                });
            }
            (Task::Rate(name, stars), _) => {
                let mut before = None;
                if let Some(profile) = &mut desk.profile {
                    let same = |r: &Given| r.name.eq_ignore_ascii_case(&name);
                    let given = profile.ratings.iter().position(same);
                    before = given.map(|i| profile.ratings.swap_remove(i));
                    let mut opinions = desk.opinions.iter_mut();
                    let opinion = opinions.find(|o| o.is(&name));
                    if let (Some(stars), Some(opinion)) = (stars, opinion) {
                        opinion.given = (stars, opinion.text.trim().into());
                        let (hidden, note) = before
                            .as_ref()
                            .map_or_else(Default::default, |b| (b.hidden, b.note.clone()));
                        profile.ratings.push(Given {
                            name: name.clone(),
                            stars,
                            text: opinion.text.trim().into(),
                            hidden,
                            note,
                        });
                    }
                }
                if stars.is_none() {
                    desk.opinions.retain(|o| !o.is(&name));
                }
                desk.refresh();
                desk.old_ratings = true;
                // The average never counted one that a moderator has hidden.
                let hidden = before.as_ref().is_some_and(|b| b.hidden);
                if !hidden {
                    self.market.rated(&name, before.map(|b| b.stars), stars);
                }
                let text = match (stars, hidden) {
                    (Some(_), false) => t!("Your rating is public."),
                    (None, false) => t!("Your rating is deleted."),
                    (Some(_), true) => t!("Your rating stays hidden."),
                    (None, true) => t!("Your comment is deleted."),
                };
                told = Some(text.into());
            }
            (Task::Report(name), _) => {
                desk.complaints.remove(&name);
                told = Some(t!("Report sent. A moderator will review it.").into());
            }
            (Task::Unreport(_), _) => desk.refresh(),
            (Task::SignOut(true), _) => {
                desk.leave();
                told = Some(t!("You are signed out on every computer.").into());
            }
            (Task::Leave, _) => {
                desk.leave();
                desk.gone = false;
                changed = true;
                told =
                    Some(t!("Your account and everything you published there are deleted.").into());
            }
            (Task::Decide, _) => {
                // A list that is on its way does not know the decision yet.
                desk.tasks.retain(|(t, ..)| *t != Task::Pending);
                desk.old_pending = true;
                desk.old_ratings = true;
                desk.refusals.retain(|r| !r.sent);
                desk.ban = None;
                changed = true;
            }
            _ => {}
        }
        if let Some(told) = told {
            self.status = Some((told, false));
        }
        if changed {
            self.market.read_again(&self.home);
        }
        Ok(())
    }

    /// Start publishing a benchmark that someone is reading.
    pub(super) fn publish(&mut self, pack: Pack) {
        let desk = &mut self.market.desk;
        desk.choose(pack, None);
        desk.open(View::Publish, &self.home);
        self.page = Page::Marketplace;
    }

    pub(super) fn desk_page(&mut self, ui: &mut Ui, view: View) {
        let shown = match view {
            View::SignIn => {
                self.sign_in_page(ui);
                Ok(())
            }
            View::Account => {
                self.account_page(ui);
                Ok(())
            }
            View::Publish => self.publish_page(ui),
            View::Moderation => {
                self.moderation_page(ui);
                Ok(())
            }
        };
        if let Err(e) = shown {
            self.status = Some((sentence(&say(&e.to_string())), true));
        }
    }

    fn sign_in_page(&mut self, ui: &mut Ui) {
        let c = colors(ui);
        let desk = &mut self.market.desk;
        let asking = desk.busy(&Task::Code);
        let code = desk.code.as_ref().map(|(login, _)| login.user_code.clone());
        let mut start = false;
        let mut browse = false;
        let back = page_bar_back(
            ui,
            Edges::column(ui, WIDTH),
            (t!("Sign in"), Topic::SignIn),
            |ui| {
                if code.is_some() {
                    browse = primary(ui, t!("Copy the code and open GitHub"))
                        .about(ui, Topic::SignIn)
                        .clicked();
                } else {
                    let text = if asking {
                        t!("Asking for a code…")
                    } else {
                        t!("Continue with GitHub")
                    };
                    start = ui
                        .add_enabled_ui(!asking, |ui| primary(ui, text))
                        .inner
                        .about(ui, Topic::SignIn)
                        .clicked();
                }
            },
        );
        let host = desk.service.as_ref().map_or("", Service::host);
        let mut page = None;
        scroll_page(ui, "sign-in", WIDTH, |ui| {
            ui.spacing_mut().item_spacing.y = space::S;
            if desk.gone {
                callout(
                    ui,
                    Tone::Warn,
                    t!(
                        "You asked to delete your account and no answer arrived, so it may be gone already. Signing in would then make a new one."
                    ),
                );
            }
            if let Some(code) = &code {
                headline(ui, t!("Enter this code on GitHub"));
                ui.add_space(space::S);
                selectable(ui, |ui| {
                    ui.label(mono(code, c.ink).size(size::DISPLAY));
                });
                ui.add_space(space::S);
                written(
                    ui,
                    &t!(
                        "GitHub shows the name of the application that asks. Go on only if it is {application} and it asks for your public data alone.",
                        application = same!("Modelshot Marketplace")
                    ),
                );
                ui.horizontal(|ui| {
                    ui.add(egui::Spinner::new().size(15.).color(c.accent));
                    hint(ui, t!("The page continues after you enter the code."));
                });
                small(ui, DEVICE_PAGE);
            } else {
                headline(ui, t!("Publish and rate question sets"));
                written(
                    ui,
                    t!(
                        "An account is required to publish and rate question sets, but not to find or download them."
                    ),
                );
                ui.add_space(space::S);
                fact(
                    ui,
                    t!("Sign in" as label),
                    t!("With your GitHub account. Modelshot never sees your password."),
                );
                fact(
                    ui,
                    t!("Data shared with the marketplace"),
                    t!(
                        "Your GitHub name, account ID and the date you joined. No permissions are requested."
                    ),
                );
                fact(
                    ui,
                    t!("Visible to others"),
                    t!(
                        "Your GitHub name beside what you publish and rate. Moderators also see it beside what you report."
                    ),
                );
                fact(ui, t!("Run by" as marketplace), host);
                ui.add_space(space::S);
                ui.horizontal(|ui| {
                    if quiet(ui, t!("Terms")).about(ui, Topic::SignIn).clicked() {
                        page = Some("terms");
                    }
                    if quiet(ui, t!("Privacy")).about(ui, Topic::SignIn).clicked() {
                        page = Some("privacy");
                    }
                });
            }
        });
        if let Some(page) = page.and_then(|p| desk.service.as_ref().map(|s| s.page(p))) {
            ui.ctx().open_url(egui::OpenUrl::new_tab(page));
        }
        if let Some(code) = code.filter(|_| browse) {
            ui.ctx().copy_text(code);
            ui.ctx().open_url(egui::OpenUrl::new_tab(DEVICE_PAGE));
        }
        if start && !desk.settling() {
            // Someone may have signed in from the terminal in the meantime.
            self.status = desk
                .kept_session(&self.home)
                .map(|session| (desk.enter(session, &self.home), false));
            if self.status.is_none() {
                desk.ask(Task::Code, |service, _| service.start().map(Reply::Code));
            }
        }
        if back {
            desk.leave_page();
            desk.next = None;
        }
    }

    /// The account while it is read, or why it could not be. True to retry.
    pub(super) fn desk_reading(ui: &mut Ui, topic: Topic, problem: Option<&Error>) -> bool {
        match problem {
            Some(problem) => {
                empty(
                    ui,
                    Icon::Cloud,
                    t!("Your account is not available"),
                    &told(problem),
                );
                help::about(ui, topic, |ui| way_out(ui, t!("Try again")))
            }
            None => {
                empty(
                    ui,
                    Icon::Cloud,
                    t!("Reading your account…"),
                    t!("This takes a moment."),
                );
                false
            }
        }
    }

    pub(super) fn account_page(&mut self, ui: &mut Ui) {
        let desk = &mut self.market.desk;
        desk.read_profile();
        let settling = desk.settling();
        let mut publish = false;
        let mut moderate = false;
        let mut sign_out = false;
        let mut everywhere = false;
        let mut privacy = false;
        let back = page_bar_back(
            ui,
            Edges::column(ui, WIDTH),
            (t!("Your account"), Topic::Account),
            |ui| {
                ui.spacing_mut().item_spacing.x = 7.;
                publish = primary(ui, t!("Publish a question set"))
                    .about(ui, Topic::Publish)
                    .clicked();
                if desk.profile.as_ref().is_some_and(|p| p.moderator) {
                    moderate = companion(ui, t!("Moderation"))
                        .about(ui, Topic::Moderation)
                        .clicked();
                }
                sign_out = companion(ui, t!("Sign out"))
                    .about(ui, Topic::SignIn)
                    .clicked();
            },
        );
        if settling {
            (publish, moderate, sign_out) = (false, false, false);
        }
        let mut act = None;
        let mut again = false;
        let mut sure = desk.sure.take();
        // What nobody has sent ends with the session.
        let unsent = desk.unsent().join(" ");
        if unsent.is_empty() {
            sure.take_if(|task| matches!(task, Task::SignOut(_)));
        }
        let question = format!("{unsent} {}", t!("Signing out discards everything unsent."));
        let answers = (t!("Sign out"), t!("Stay signed in"));
        if sign_out && !unsent.is_empty() {
            sign_out = false;
            sure = Some(Task::SignOut(false));
        }
        scroll_page(ui, "account", WIDTH, |ui| {
            ui.spacing_mut().item_spacing.y = space::S;
            if sure == Some(Task::SignOut(false))
                && let Some(yes) = confirm(ui, Topic::SignIn, &question, answers)
            {
                sure = None;
                sign_out = yes;
            }
            let Some(profile) = &desk.profile else {
                again = Self::desk_reading(ui, Topic::Account, desk.problem.as_ref());
                return;
            };
            selectable(ui, |ui| {
                headline(ui, &profile.login);
                small(
                    ui,
                    t!(
                        "GitHub account {number}, created on {date}.",
                        number = profile.id,
                        date = day(&profile.since)
                    ),
                );
                let terms = profile.listings.first().map(|m| m.terms.as_str());
                if let Some(date) = terms.filter(|t| !t.is_empty()) {
                    small(
                        ui,
                        t!(
                            "You accepted the terms of {date} when you last published.",
                            date = day(date)
                        ),
                    );
                }
            });
            if profile.banned {
                callout(
                    ui,
                    Tone::Bad,
                    t!("A moderator has closed this account. It can no longer publish or rate."),
                );
            }
            section(ui, t!("Your question sets"));
            if profile.listings.is_empty() {
                hint(ui, t!("You have not published anything yet."));
            } else {
                list(ui, |ui| {
                    for (i, mine) in profile.listings.iter().enumerate() {
                        if i > 0 {
                            list_divider(ui);
                        }
                        let task = Task::Withdraw(mine.name.clone(), mine.version.clone());
                        let (state, tone) = match mine.state {
                            State::Waiting => {
                                (t!("Waiting for approval" as benchmark), Tone::Accent)
                            }
                            State::Public => (t!("Public" as benchmark), Tone::Good),
                            State::Hidden => (t!("Hidden by a moderator" as benchmark), Tone::Bad),
                            State::Withdrawn => (t!("Withdrawn" as benchmark), Tone::Neutral),
                        };
                        let detail = format!("{} {}", mine.name, mine.version);
                        let gone = mine.state == State::Withdrawn;
                        let (title, detail) = match gone {
                            true => (&detail, ""),
                            false => (&mine.title, detail.as_str()),
                        };
                        let label = (!gone).then_some(t!("Withdraw…"));
                        let (salt, ready) = (("mine", i), !desk.busy(&task));
                        if item(ui, salt, title, detail, (state, tone), label, ready) {
                            sure = Some(task.clone());
                        }
                        if mine.state == State::Hidden {
                            aside(ui, |ui| written(ui, &mine.note));
                        }
                        if sure.as_ref() == Some(&task) {
                            let text = t!(
                                "Withdraw version {version} of {title}? It can no longer be downloaded, but existing copies remain. A published version number cannot be reused.",
                                version = mine.version,
                                title = mine.title
                            );
                            let answers = (t!("Withdraw it"), t!("Keep it"));
                            act = asked(ui, &mut sure, &text, answers);
                        }
                    }
                });
            }
            section(ui, t!("Your ratings"));
            if profile.ratings.is_empty() {
                hint(ui, t!("You have not rated anything yet."));
            } else {
                list(ui, |ui| {
                    for (i, given) in profile.ratings.iter().enumerate() {
                        if i > 0 {
                            list_divider(ui);
                        }
                        let state = t!("{stars} of 5", stars = given.stars);
                        let state = (state.as_str(), Tone::Neutral);
                        let task = Task::Rate(given.name.clone(), None);
                        let ready = !desk.busy(&task);
                        let salt = ("given", i);
                        let (name, text) = (&given.name, &given.text);
                        let label = match (given.hidden, text.is_empty()) {
                            (false, _) => Some(t!("Delete…")),
                            (true, false) => Some(t!("Delete comment…")),
                            (true, true) => None,
                        };
                        if item(ui, salt, name, text, state, label, ready) {
                            sure = Some(task.clone());
                        }
                        if given.hidden {
                            aside(ui, |ui| {
                                written(
                                    ui,
                                    &t!("A moderator has hidden it. {note}", note = given.note),
                                );
                            });
                        }
                        if sure.as_ref() == Some(&task) {
                            let text = delete_question(given);
                            let answers = (t!("Delete it"), t!("Keep it"));
                            act = asked(ui, &mut sure, &text, answers);
                        }
                    }
                });
            }
            if !profile.reports.is_empty() {
                section(ui, t!("Your reports"));
                list(ui, |ui| {
                    for (i, sent) in profile.reports.iter().enumerate() {
                        if i > 0 {
                            list_divider(ui);
                        }
                        let task = Task::Unreport(sent.id);
                        let ready = !desk.busy(&task);
                        let name = format!("{} {}", sent.name, sent.version);
                        let state = match sent.closed_ms {
                            None => (t!("Open" as report), Tone::Accent),
                            Some(_) => (t!("Closed" as report), Tone::Neutral),
                        };
                        let salt = ("sent", i);
                        let label = Some(t!("Delete…"));
                        if item(ui, salt, &name, &sent.detail, state, label, ready) {
                            sure = Some(task.clone());
                        }
                        if sure.as_ref() == Some(&task) {
                            let text = t!(
                                "Delete your report about {name}? The moderators can no longer read it.",
                                name
                            );
                            let answers = (t!("Delete it"), t!("Keep it"));
                            act = asked(ui, &mut sure, &text, answers);
                        }
                    }
                });
            }
            ui.add_space(space::L);
            if profile.sessions > 1 {
                let text = plural!(
                    profile.sessions,
                    "This account is signed in on 1 computer.",
                    "This account is signed in on {n} computers."
                );
                ui.horizontal_wrapped(|ui| {
                    written(ui, &text);
                    let ready = !desk.busy(&Task::SignOut(true));
                    everywhere = ui
                        .add_enabled_ui(ready, |ui| quiet(ui, t!("Sign out everywhere")))
                        .inner
                        .about(ui, Topic::SignIn)
                        .clicked();
                });
                if everywhere && !unsent.is_empty() {
                    everywhere = false;
                    sure = Some(Task::SignOut(true));
                }
                if sure == Some(Task::SignOut(true))
                    && let Some(yes) = confirm(ui, Topic::SignIn, &question, answers)
                {
                    sure = None;
                    everywhere = yes;
                }
            }
            let delete = (t!("Delete your account"), Topic::Account);
            disclosure(ui, "account-delete", delete, |ui| {
                hint(
                    ui,
                    t!(
                        "It removes your name, your ratings and every question set you have published there. The names of question sets that were public stay taken, also for you. Copies that people have downloaded stay with them. Nothing on this computer changes."
                    ),
                );
                if sure == Some(Task::Leave) {
                    let text = t!("Delete the account now? This cannot be undone.");
                    if let Some(yes) = confirm(
                        ui,
                        Topic::Account,
                        text,
                        (t!("Delete everything"), t!("Keep my account")),
                    ) {
                        sure = None;
                        act = yes.then_some(Task::Leave);
                    }
                    return;
                }
                ui.horizontal(|ui| {
                    let ready = !desk.busy(&Task::Leave);
                    let delete =
                        ui.add_enabled_ui(ready, |ui| secondary(ui, t!("Delete my account…")));
                    if delete.inner.about(ui, Topic::Account).clicked() {
                        sure = Some(Task::Leave);
                    }
                    privacy = quiet(ui, t!("What is kept"))
                        .about(ui, Topic::Account)
                        .clicked();
                });
            });
        });
        desk.sure = sure;
        if again {
            desk.problem = None;
        }
        let home = self.home.clone();
        if act.is_some() {
            self.status = None;
        }
        match act {
            Some(Task::Withdraw(name, version)) => {
                let task = Task::Withdraw(name.clone(), version.clone());
                desk.signed(task, move |service, session| {
                    service.withdraw(&session, &name, &version)?;
                    Ok(Reply::Done)
                });
            }
            Some(Task::Rate(name, _)) => desk.unrate(name),
            Some(Task::Unreport(id)) => desk.signed(Task::Unreport(id), move |service, session| {
                service.unreport(&session, id)?;
                Ok(Reply::Done)
            }),
            Some(Task::Leave) => desk.signed(Task::Leave, move |service, session| {
                service.leave(&home, &session)?;
                Ok(Reply::Done)
            }),
            _ => {}
        }
        if privacy && let Some(service) = &desk.service {
            ui.ctx()
                .open_url(egui::OpenUrl::new_tab(service.page("privacy")));
        }
        if everywhere {
            // It stays signed in here until the marketplace has confirmed it.
            self.status = None;
            let home = self.home.clone();
            desk.signed(Task::SignOut(true), move |service, session| {
                service.sign_out_everywhere(&home, &session)?;
                Ok(Reply::Done)
            });
        }
        if sign_out {
            let home = self.home.clone();
            desk.signed(Task::SignOut(false), move |service, session| {
                service.sign_out(&home, &session)?;
                Ok(Reply::Done)
            });
            desk.leave();
            self.status = Some((t!("You are signed out.").into(), false));
        } else if back {
            desk.leave_page();
        } else if moderate {
            desk.pending = None;
            desk.open(View::Moderation, &self.home);
        } else if publish {
            desk.open(View::Publish, &self.home);
        }
    }

    fn publish_page(&mut self, ui: &mut Ui) -> Result<()> {
        let files = self.saved_benchmarks().iter().map(|s| s.path.clone());
        let files: Vec<PathBuf> = files.collect();
        let desk = &mut self.market.desk;
        desk.read_profile();
        let busy = desk
            .tasks
            .iter()
            .any(|(t, ..)| matches!(t, Task::Publish(..)));
        let terms = desk.profile.as_ref().map(|p| p.terms.clone());
        let ready = terms.is_some() && !busy;
        let mut form = desk.form.take().unwrap_or_default();
        let mut send = false;
        let back = page_bar_back(
            ui,
            Edges::column(ui, WIDTH),
            (t!("Publish a question set"), Topic::Publish),
            |ui| {
                let text = if busy {
                    t!("Publishing…")
                } else {
                    t!("Publish")
                };
                let enabled = ready && form.pack.is_some();
                send = ui
                    .add_enabled_ui(enabled, |ui| primary(ui, text))
                    .inner
                    .about(ui, Topic::Publish)
                    .clicked()
                    && !desk.settling();
            },
        );
        let mut chosen = None;
        let mut again = false;
        let mut create = false;
        let mut read = false;
        let mut read_terms = false;
        scroll_page(ui, "publish", WIDTH, |ui| {
            ui.spacing_mut().item_spacing.y = space::S;
            hint(
                ui,
                t!(
                    "Anyone can read, download and rate it. Modelshot sends only this question set."
                ),
            );
            if let Some(problem) = &desk.problem {
                callout_with(ui, Tone::Bad, &told(problem), |ui| {
                    again = secondary(ui, t!("Try again"))
                        .about(ui, Topic::Publish)
                        .clicked();
                });
            }
            if files.is_empty() && form.pack.is_none() {
                empty(
                    ui,
                    Icon::Benchmarks,
                    t!("Your library has no question sets"),
                    t!("Write one, add it to your library and come back."),
                );
                let go = t!("Go to {benchmarks}", benchmarks = t!("Question sets"));
                create = help::about(ui, Topic::Publish, |ui| way_out(ui, &go));
                return;
            }
            let benchmark = |ui: &mut Ui| {
                field(ui, t!("Question set"), |ui| {
                    let shown = match (&form.pack, &form.file) {
                        (Some(_), Some(file)) => told_apart(file, &files),
                        (Some(pack), None) => format!("{} {}", pack.name, pack.version),
                        (None, _) => t!("Choose one from your library").into(),
                    };
                    ui.horizontal_wrapped(|ui| {
                        combo("publish-pack")
                            .width(380.)
                            .selected_text(shown)
                            .show_list(ui, |ui| {
                                for path in &files {
                                    let label = told_apart(path, &files);
                                    if ui.selectable_label(false, label).clicked() {
                                        chosen = Some(path.clone());
                                        ui.close();
                                    }
                                }
                                help::explains(ui, ui.min_rect(), Topic::Publish);
                            });
                        if let Some(pack) = &form.pack {
                            read = secondary(ui, t!("View all questions")).clicked();
                            let count = pack.families.len();
                            trailing(ui, plural!(count, "1 question", "{n} questions"));
                        }
                    });
                })
            };
            help::about(ui, Topic::Publish, benchmark);
            if form.pack.is_some() {
                ui.add_enabled_ui(!busy, |ui| {
                    read_terms = help::about(ui, Topic::Publish, |ui| {
                        form.fields(ui, desk.service.as_ref(), terms.as_deref())
                    });
                });
                let known = desk
                    .profile
                    .as_ref()
                    .is_some_and(|p| p.trusted || p.moderator);
                if !known {
                    hint(
                        ui,
                        t!(
                            "The first question set of each account is published after a moderator approves it."
                        ),
                    );
                }
            }
        });
        let mut result = Ok(());
        if send {
            self.status = None;
            form.tried = true;
            let accepted = terms.unwrap_or_default();
            match form.finish(&accepted) {
                Ok(Some(listing)) => {
                    result = modelshot_engine::ensure_private(&listing)
                        .map_err(Into::into)
                        .and_then(|()| self.free_of_keys(|key| key.check(&listing)));
                    if result.is_ok() {
                        let pack = &listing.pack;
                        let task = Task::Publish(pack.name.clone(), pack.version.clone());
                        self.market.desk.signed(task, move |service, session| {
                            let state = service.publish(&session, &listing, &accepted)?;
                            Ok(Reply::Published(state))
                        });
                    }
                }
                Ok(None) => result = Err(mark!("Complete the fields marked in red.").into()),
                Err(e) => result = Err(e),
            }
        }
        let shown = form.pack.clone().filter(|_| read);
        let desk = &mut self.market.desk;
        desk.form = Some(form);
        if let Some(path) = chosen {
            match load_pack(&path) {
                Ok(pack) => desk.choose(pack, Some(path)),
                Err(e) => result = Err(e.into()),
            }
        }
        if again {
            desk.problem = None;
        }
        if read_terms && let Some(service) = &desk.service {
            let page = service.page("terms");
            ui.ctx().open_url(egui::OpenUrl::new_tab(page));
        }
        if back {
            desk.leave_page();
        }
        if let Some(pack) = shown {
            // Back leads to this page.
            self.library.preview(pack, Origin::Marketplace);
            self.page = Page::Library;
        }
        if create {
            self.navigate(Page::Library);
        }
        result
    }

    /// Ask for the ratings of the benchmark on this page.
    pub(super) fn hear(&mut self, name: &str) {
        let desk = &mut self.market.desk;
        if desk.service.is_none() {
            return;
        }
        if desk.about != *name {
            name.clone_into(&mut desk.about);
            desk.problem = None;
            desk.sure = None;
        }
        let old = desk.old_ratings || desk.ratings.as_ref().is_none_or(|(n, _)| n != name);
        if old && desk.problem.is_none() {
            let wanted = name.to_owned();
            // Only moderators need to say who they are, to hide a rating.
            let moderator = desk.profile.as_ref().is_some_and(|p| p.moderator);
            desk.ask(Task::Ratings(name.to_owned()), move |service, session| {
                let session = session.filter(|_| moderator);
                service
                    .ratings(session.as_ref(), &wanted)
                    .map(Reply::Ratings)
            });
        }
        desk.read_profile();
    }

    /// Ratings of a benchmark, the reader's own one and a way to report it.
    pub(super) fn opinions(&mut self, ui: &mut Ui, entry: &Item) {
        let c = colors(ui);
        let desk = &mut self.market.desk;
        if desk.service.is_none() {
            return;
        }
        let name = &entry.name;
        section(ui, (t!("Ratings"), Topic::Ratings));
        if let Some(problem) = desk.problem.as_ref().map(told) {
            callout_with(ui, Tone::Warn, &problem, |ui| {
                let again = secondary(ui, t!("Try again"));
                if again.about(ui, Topic::Ratings).clicked() {
                    desk.problem = None;
                }
            });
        }
        let publisher = entry.community.as_ref().map(|c| c.publisher.as_str());
        let mut sign_in = false;
        let me = desk.session.as_ref().map(|s| s.login.clone());
        match &me {
            None => {
                sign_in = secondary(ui, t!("Sign in to rate it"))
                    .about(ui, Topic::Ratings)
                    .clicked();
            }
            Some(me) if publisher == Some(me) => {
                hint(
                    ui,
                    t!("You published this question set, so others rate it."),
                );
            }
            Some(_) => {
                if help::about(ui, Topic::Ratings, |ui| desk.opinion(ui, name)) {
                    self.status = None;
                }
            }
        }
        let moderator = desk.profile.as_ref().is_some_and(|p| p.moderator);
        let mut refusals = std::mem::take(&mut desk.refusals);
        let deciding = desk.busy(&Task::Decide);
        let mut decisions = Vec::new();
        if let Some((_, found)) = desk.ratings.as_ref().filter(|(n, _)| n == name) {
            // The reader's own rating is already in the form above.
            let others = found.ratings.iter();
            let others = others.filter(|r| Some(&r.login) != me.as_ref());
            let others: Vec<_> = others.collect();
            if !others.is_empty() {
                let now = now_ms().unwrap_or_default();
                list(ui, |ui| {
                    for (i, rating) in others.into_iter().enumerate() {
                        if i > 0 {
                            list_divider(ui);
                        }
                        let target = rating.account.map(|account| Target::Rating {
                            name: name.clone(),
                            account,
                        });
                        egui::Frame::new().inner_margin(10).show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.spacing_mut().item_spacing.y = 5.;
                            egui::Sides::new()
                                .height(20.)
                                .shrink_left()
                                .truncate()
                                .show(
                                    ui,
                                    |ui| {
                                        stars(ui, f32::from(rating.stars));
                                        ui.label(words(
                                            &rating.login,
                                            Weight::Medium,
                                            size::BODY,
                                            c.ink,
                                        ));
                                        small(ui, ago(rating.written_ms, now));
                                    },
                                    |ui| {
                                        if moderator
                                            && let Some(target) = &target
                                            && quiet(ui, t!("Hide…"))
                                                .about(ui, Topic::Moderation)
                                                .clicked()
                                        {
                                            Refusal::open(&mut refusals, target, &rating.login);
                                        }
                                    },
                                );
                            if !rating.text.is_empty() {
                                selectable(ui, |ui| written(ui, &rating.text));
                            }
                            if let Some(target) = &target {
                                ui.add_enabled_ui(!deciding, |ui| {
                                    Refusal::show(&mut refusals, ui, target, &mut decisions);
                                });
                            }
                        });
                    }
                });
            }
        }
        desk.keep_refusals(refusals);
        desk.decide(decisions);
        if sign_in {
            desk.look(&self.home);
            if desk.session.is_none() {
                desk.open(View::SignIn, &self.home);
                desk.next = None;
            }
        }
        if desk.report(ui, entry) {
            self.status = None;
        }
    }
}

/// The name of a library file without what only tells copies apart.
fn short(path: &std::path::Path) -> String {
    let name = path.file_stem().unwrap_or_default().to_string_lossy();
    let name = name.strip_prefix("pack-").unwrap_or(&name);
    match name.rsplit_once('-') {
        Some((name, mark)) if mark.len() == 16 => name.into(),
        _ => name.into(),
    }
}

/// The line of a library file. Two edits of one version need more than their
/// name, because only one of them is the right one to publish.
pub(super) fn told_apart(path: &std::path::Path, files: &[PathBuf]) -> String {
    let name = short(path);
    if files.iter().filter(|p| short(p) == name).count() < 2 {
        return name;
    }
    let saved = std::fs::metadata(path).and_then(|m| m.modified()).ok();
    let saved = saved.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let mark: String = stem.chars().rev().take(16).collect();
    let mark: String = mark.chars().rev().take(6).collect();
    match saved {
        Some(at) => t!(
            "{benchmark}, saved {date}, file {code}",
            benchmark = name,
            date = when(at.as_millis() as u64),
            code = mark
        ),
        None => t!("{benchmark}, file {code}", benchmark = name, code = mark),
    }
}

/// One line of the account: what it is, its state and one thing to do.
fn item(
    ui: &mut Ui,
    salt: impl std::hash::Hash + std::fmt::Debug,
    name: &str,
    detail: &str,
    (state, tone): (&str, Tone),
    act: Option<&str>,
    ready: bool,
) -> bool {
    let c = colors(ui);
    let mut clicked = false;
    let row = ui.push_id(salt, |ui| {
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(10, 5))
            .show(ui, |ui| {
                egui::Sides::new()
                    .height(CONTROL)
                    .shrink_left()
                    .truncate()
                    .show(
                        ui,
                        |ui| {
                            ui.label(words(name, Weight::Medium, size::BODY, c.ink));
                            small(ui, detail.replace('\n', " "));
                        },
                        |ui| {
                            if let Some(act) = act {
                                clicked = ui
                                    .add_enabled_ui(ready, |ui| quiet(ui, act))
                                    .inner
                                    .clicked();
                            }
                            tag(ui, state, tone);
                        },
                    );
            });
    });
    row.response.about(ui, Topic::Account);
    clicked
}

fn wide(text: &mut String) -> egui::TextEdit<'_> {
    input(text).desired_width(f32::INFINITY)
}

/// Something about the line above it.
fn aside(ui: &mut Ui, contents: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .inner_margin(egui::Margin {
            left: 10,
            right: 10,
            top: 2,
            bottom: 10,
        })
        .show(ui, contents);
}

impl Form {
    /// Everything below the chosen benchmark. True to read the terms.
    fn fields(&mut self, ui: &mut Ui, service: Option<&Service>, terms: Option<&str>) -> bool {
        let Some(listing) = &mut self.listing else {
            return false;
        };
        let problems = if self.tried {
            listing.problems()
        } else {
            Vec::new()
        };
        let wrong = |part: Part| problems.iter().find(|(p, _)| *p == part).map(|(_, t)| *t);
        let under = |ui: &mut Ui, part| {
            if let Some(text) = wrong(part) {
                problem(ui, &say(text));
            }
        };
        section(ui, t!("Listing"));
        field(ui, t!("Title"), |ui| {
            let value = &mut listing.title;
            checked(ui, wrong(Part::Title).is_none(), |ui| ui.add(wide(value)));
            under(ui, Part::Title);
        });
        field(ui, t!("Description"), |ui| {
            let value = &mut listing.summary;
            checked(ui, wrong(Part::Summary).is_none(), |ui| {
                // One paragraph that wraps.
                if ui.add(text_area(value, 2).return_key(None)).changed() {
                    *value = value.replace('\n', " ");
                }
            });
            under(ui, Part::Summary);
        });
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = space::M;
            cell(ui, 180., t!("Language of the questions"), |ui| {
                combo("publish-language")
                    .width(180.)
                    .selected_text(language(&listing.language))
                    .show_list(ui, |ui| {
                        for (code, name) in languages() {
                            option(ui, &mut listing.language, code.into(), name);
                        }
                        help::explains(ui, ui.min_rect(), Topic::Publish);
                    });
            });
            cell(ui, 380., t!("Topics, separated by commas"), |ui| {
                checked(ui, wrong(Part::Topics).is_none(), |ui| {
                    let edit = wide(&mut self.topics).hint_text(t!("Math, everyday life"));
                    if ui.add(edit).changed() {
                        listing.tags = topics(&self.topics);
                    }
                });
            });
        });
        if wrong(Part::Topics).is_some() {
            // The field writes them as the marketplace wants them.
            problem(
                ui,
                t!(
                    "Add 1 to 5 different topics of 2 to 24 letters or digits, separated by commas."
                ),
            );
        } else if !listing.tags.is_empty() {
            // They lose their accents, so nobody should have to guess the rest.
            let names: Vec<_> = listing.tags.iter().map(|t| topic_name(t)).collect();
            let topics = names.join(", ");
            small(ui, t!("Shown in the marketplace as {topics}.", topics));
        }

        section(ui, t!("Credits and license"));
        if let Some(manifest) = &mut listing.pack.manifest {
            field(ui, t!("Author, shown to everyone"), |ui| {
                checked(ui, wrong(Part::Author).is_none(), |ui| {
                    ui.add(wide(&mut manifest.author));
                });
                under(ui, Part::Author);
            });
        }
        if let Some(before) = self.pack.as_ref().and_then(|p| p.manifest.as_ref()) {
            if let Some(name) = earlier_author(before, author(listing)) {
                ui.checkbox(
                    &mut self.own,
                    t!(
                        "This is my own work. Do not credit the earlier author, {author}.",
                        author = name
                    ),
                );
                if !self.own {
                    hint(
                        ui,
                        t!(
                            "The file also names its earlier author, {author}.",
                            author = name
                        ),
                    );
                }
            }
            selectable(ui, |ui| {
                // What the editor writes on its own tells nobody anything.
                let usual = [
                    "",
                    same!("Original"),
                    same!("Complete pack"),
                    same!("Manual"),
                ];
                for text in [&before.source, &before.selection] {
                    if !usual.contains(&text.as_str()) {
                        hint(
                            ui,
                            t!(
                                "Everyone can also read this in the file: {credit}",
                                credit = credit(text)
                            ),
                        );
                    }
                }
            });
        }
        field(ui, t!("License"), |ui| {
            let named = |id: &str| {
                let known = LICENSES.iter().find(|(key, _)| *key == id);
                known.map_or_else(
                    || id.to_owned(),
                    |(id, text)| format!("{id}. {}", sentence(text)),
                )
            };
            combo("publish-terms")
                .width(ui.available_width().min(520.))
                .selected_text(named(&listing.license))
                .show_list(ui, |ui| {
                    // They are whole sentences, and longer in some languages
                    // than the smallest window is wide.
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                    ui.set_max_width(ui.available_width());
                    for (id, _) in LICENSES {
                        option(ui, &mut listing.license, id.into(), named(id));
                    }
                    help::explains(ui, ui.min_rect(), Topic::Publish);
                });
        });
        let before = self.pack.as_ref().and_then(|p| p.manifest.as_ref());
        if let Some(terms) = before.and_then(|m| earlier_terms(m, listing)) {
            hint(
                ui,
                t!(
                    "The file also names its earlier terms, {terms}. They can still hold for the questions and ask for more.",
                    terms
                ),
            );
        }

        section(ui, t!("Name and version"));
        let valid = wrong(Part::Name).is_none();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = space::M;
            cell(ui, 320., t!("Name"), |ui| {
                checked(ui, valid, |ui| ui.add(wide(&mut listing.pack.name)));
            });
            cell(ui, 110., t!("Version"), |ui| {
                checked(ui, valid, |ui| ui.add(wide(&mut listing.pack.version)));
            });
        });
        under(ui, Part::Name);
        hint(
            ui,
            t!(
                "The name belongs to you once it is published. Publish a correction under the same name and a higher version, such as 1.1 after 1."
            ),
        );

        section(ui, t!("Before you publish"));
        // Those of the questions do not change while someone writes.
        let mut remarks = listing.remarks();
        remarks.retain(|r| !self.remarks.contains(r));
        remarks.extend(self.remarks.iter().cloned());
        if !remarks.is_empty() {
            let mut found = vec![t!("Check the following.").to_owned()];
            found.extend(remarks.iter().take(8).map(|r| sentence(&r.to_string())));
            if remarks.len() > 8 {
                let more = remarks.len() - 8;
                found.push(plural!(more, "And 1 more place.", "And {n} more places."));
            }
            callout(ui, Tone::Warn, &found.join(" "));
        }
        let site = service.map_or("", Service::host);
        let missing = |ui: &mut Ui, done: bool, wanted: &str| {
            if self.tried && !done {
                problem(ui, wanted);
            }
        };
        ui.checkbox(
            &mut self.rights,
            t!("I wrote these questions or may share them under these terms, and they hold nothing private."),
        );
        missing(ui, self.rights, t!("Required to publish."));
        let mut read = false;
        ui.horizontal_wrapped(|ui| {
            // New terms need a new answer.
            let mut accepted = terms.is_some() && self.accepted.as_deref() == terms;
            let date = terms.map_or("…".into(), day);
            let text = t!("I accept the terms of {site} of {date}.", site, date);
            let ready = terms.is_some();
            ui.add_enabled_ui(ready, |ui| ui.checkbox(&mut accepted, text));
            self.accepted = terms.filter(|_| accepted).map(Into::into);
            read = quiet(ui, t!("Read the terms")).clicked();
        });
        // A long language puts it below the button.
        let wanted = t!("Accept the terms to publish.");
        missing(ui, self.accepted.is_some(), wanted);
        read
    }
}

impl Desk {
    fn unrate(&mut self, name: String) {
        self.signed(Task::Rate(name.clone(), None), move |service, session| {
            service.unrate(&session, &name)?;
            Ok(Reply::Done)
        });
    }

    /// The reader's own rating of a benchmark. True when it is on its way.
    fn opinion(&mut self, ui: &mut Ui, name: &str) -> bool {
        let Some(profile) = &self.profile else {
            return false;
        };
        let login = &profile.login;
        // The list may write the name with other capitals than its first version.
        let same = |r: &&Given| r.name.eq_ignore_ascii_case(name);
        let given = profile.ratings.iter().find(same).cloned();
        let now = given
            .as_ref()
            .map_or_else(Default::default, |g| (g.stars, g.text.clone()));
        match self.opinions.iter_mut().find(|o| o.is(name)) {
            Some(opinion) => {
                if opinion.given != now {
                    if !opinion.begun() {
                        (opinion.stars, opinion.text) = now.clone();
                    }
                    opinion.given = now;
                }
            }
            None => self.opinions.push(Opinion {
                login: login.clone(),
                name: name.into(),
                given: now.clone(),
                stars: now.0,
                text: now.1,
            }),
        }
        let busy = self.tasks.iter().any(|(t, ..)| matches!(t, Task::Rate(..)));
        if let Some(given) = given.as_ref().filter(|g| g.hidden) {
            let text = t!(
                "A moderator has hidden your rating, so nobody else sees it. {note}",
                note = given.note
            );
            let mut delete = false;
            callout_with(ui, Tone::Neutral, &text, |ui| {
                if !given.text.is_empty() {
                    let button =
                        ui.add_enabled_ui(!busy, |ui| secondary(ui, t!("Delete comment…")));
                    delete = button.inner.clicked();
                }
            });
            return self.unrate_after_question(ui, name, given, delete);
        }
        let Some(opinion) = self.opinions.iter_mut().find(|o| o.is(name)) else {
            return false;
        };
        let sending = self.tasks.iter().any(|(t, ..)| {
            let Task::Rate(name, Some(_)) = t else {
                return false;
            };
            opinion.is(name)
        });
        let mut save = false;
        let mut delete = false;
        ui.add_enabled_ui(!busy, |ui| {
            ui.horizontal(|ui| {
                ui.label(if given.is_some() {
                    t!("Your rating")
                } else {
                    t!("Rate it")
                });
                choose_stars(ui, &mut opinion.stars);
            });
            if opinion.stars == 0 {
                return;
            }
            field(ui, t!("Comment (optional)"), |ui| {
                ui.add(text_area(&mut opinion.text, 2));
            });
            ui.horizontal_wrapped(|ui| {
                let fresh = given
                    .as_ref()
                    .is_none_or(|g| g.stars != opinion.stars || g.text != opinion.text.trim());
                let text = if sending {
                    t!("Sending…")
                } else if given.is_some() {
                    t!("Change my rating")
                } else {
                    t!("Publish my rating")
                };
                save = ui
                    .add_enabled_ui(fresh, |ui| secondary(ui, text))
                    .inner
                    .clicked();
                delete = given.is_some() && quiet(ui, t!("Delete…")).clicked();
                trailing(ui, t!("Your GitHub name appears beside it."));
            });
        });
        if save {
            // It asked about the rating that changes now.
            self.sure = None;
            let (name, stars, text) = (name.to_owned(), opinion.stars, opinion.text.clone());
            self.signed(
                Task::Rate(name.clone(), Some(stars)),
                move |service, session| {
                    service.rate(&session, &name, stars, &text)?;
                    Ok(Reply::Done)
                },
            );
        }
        let deleted = given
            .as_ref()
            .is_some_and(|given| self.unrate_after_question(ui, name, given, delete));
        save || deleted
    }

    /// Ask below the rating that is about to be deleted, once `delete` has
    /// been pressed there. True after a yes.
    fn unrate_after_question(
        &mut self,
        ui: &mut Ui,
        name: &str,
        given: &Given,
        delete: bool,
    ) -> bool {
        let task = Task::Rate(name.into(), None);
        if delete {
            self.sure = Some(task.clone());
        }
        if self.sure.as_ref() != Some(&task) {
            return false;
        }
        let answers = (t!("Delete it"), t!("Keep it"));
        let answer = confirm(ui, Topic::Ratings, &delete_question(given), answers);
        if answer.is_some() {
            self.sure = None;
        }
        if answer == Some(true) {
            self.unrate(name.into());
        }
        answer == Some(true)
    }

    /// The report about a benchmark. True when it is on its way.
    fn report(&mut self, ui: &mut Ui, entry: &Item) -> bool {
        let task = Task::Report(entry.name.clone());
        let busy = self.busy(&task);
        let known = self.session.is_some();
        let Complaint {
            login,
            reason,
            detail,
            nameless,
        } = self.complaints.entry(entry.name.clone()).or_default();
        if let Some(session) = &self.session {
            login.clone_from(&session.login);
        } else if detail.is_empty() && !login.is_empty() {
            // Nothing is left to send, and the next person starts anew.
            login.clear();
            (*reason, *nameless) = Default::default();
        }
        let mut send = false;
        disclosure(
            ui,
            ("market-report", &entry.name),
            (t!("Report a problem"), Topic::Report),
            |ui| {
                // What is added now would not be sent any more.
                if busy {
                    ui.disable();
                }
                help::about(ui, Topic::Report, |ui| {
                    combo("report-reason")
                        .width(300.)
                        .selected_text(say(REASONS[*reason].1))
                        .show_list(ui, |ui| {
                            for (i, (_, text)) in REASONS.iter().enumerate() {
                                option(ui, reason, i, say(text));
                            }
                            help::explains(ui, ui.min_rect(), Topic::Report);
                        });
                    field(ui, t!("Details for the moderators"), |ui| {
                        ui.add(text_area(detail, 3));
                    });
                    if known {
                        let mut named = !*nameless;
                        ui.checkbox(&mut named, t!("Send it with my GitHub name"));
                        *nameless = !named;
                    }
                    let ready = !busy && detail.trim().chars().count() >= 10;
                    let text = if busy {
                        t!("Sending…")
                    } else {
                        t!("Send the report")
                    };
                    send = ui
                        .add_enabled_ui(ready, |ui| secondary(ui, text))
                        .inner
                        .on_disabled_hover_text(t!(
                            "Write at least {least} characters.",
                            least = 10
                        ))
                        .clicked();
                    hint(
                        ui,
                        match (known, *nameless) {
                            (true, false) => {
                                t!(
                                    "Only the moderators read it and see your name. You can delete it in your account."
                                )
                            }
                            (true, true) => t!(
                                "Only the moderators read it, without your name. You cannot delete it later."
                            ),
                            (false, _) => {
                                t!(
                                    "Only the moderators read it. You can send it without an account."
                                )
                            }
                        },
                    );
                });
            },
        );
        if send {
            let (reason, detail) = (REASONS[*reason].0, detail.clone());
            let nameless = *nameless;
            let entry = entry.clone();
            self.ask(task, move |service, session| {
                let session = session.filter(|_| !nameless);
                service.report(session.as_ref(), &entry, reason, &detail)?;
                Ok(Reply::Done)
            });
        }
        send
    }

    /// Carry out decisions one after another. The first failure stops them.
    pub fn decide(&mut self, decisions: Vec<Decision>) {
        if decisions.is_empty() {
            return;
        }
        self.signed(Task::Decide, move |service, session| {
            for decision in &decisions {
                service.decide(&session, decision)?;
            }
            Ok(Reply::Done)
        });
    }
}
