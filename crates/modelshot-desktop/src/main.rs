#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod answers;
mod book;
mod brands;
mod capture;
mod charts;
mod clicks;
mod community;
mod connect;
mod editor;
mod files;
mod find;
mod folder;
mod follow;
mod guide;
mod help;
mod home;
mod icons;
mod keyboard;
mod library;
mod map;
mod marketplace;
mod moderation;
mod outcome;
mod overlay;
mod overview;
mod pages;
mod reader;
mod refusals;
mod removal;
mod results;
mod saved;
mod settings;
mod share;
mod shell;
mod stats;
mod steps;
mod style;
#[cfg(test)]
mod tests;
mod visits;
mod widgets;
mod window;
mod writer;

use charts::*;
use editor::{Editor, model_name};
use eframe::egui;
use egui_file_dialog::{FileDialog, FileDialogLabels};
use help::{Explained, Topic};
use modelshot_core::{
    analysis::{self, Comparison, Summary},
    study::{Mark, Model, Provider, Record, Review, Verdict, now_ms, write_new},
};
use modelshot_engine::{
    Capture, Control, Permissions, display,
    interface::{Interface, Navigation, Start},
    keys, manual, no_completions, report, require_new, rows,
    schedule::{self, Schedule},
    storage::{Document, Entry, History, Home, downloads, free_name, report_name, timed_name},
};
use modelshot_lang::{decimal, figure, mark, percent, plural, same, say, sentence, t, whole};
use shell::{Closing, READ};
use std::path::PathBuf;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc,
};
use std::time::{Duration, Instant};
use style::*;
use widgets::*;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> std::process::ExitCode {
    if let Err(message) = launch() {
        use std::io::Write;
        let _ = writeln!(std::io::stderr(), same!("Modelshot desktop · {}"), message);
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::SUCCESS
}

/// A message that has to outlive a change of the language, so it is worded
/// anew whenever it is shown.
type Told = Box<dyn Fn() -> String>;

/// Why a schedule ended with an error.
fn broken(error: &dyn std::error::Error) -> Told {
    let error = error.to_string();
    Box::new(move || t!("The schedule stopped. {reason}", reason = sentence(&error)))
}

/// Whether the window belongs to a Wayland session, decided as winit does.
/// There no file can be dropped on it.
fn wayland() -> bool {
    cfg!(target_os = "linux")
        && [same!("WAYLAND_DISPLAY"), same!("WAYLAND_SOCKET")]
            .iter()
            .any(|key| std::env::var_os(key).is_some_and(|s| !s.is_empty()))
}

fn launch() -> Result<()> {
    let first = std::env::args_os().nth(1);
    match first.as_deref().and_then(std::ffi::OsStr::to_str) {
        Some("--help" | "-h") => {
            println!(same!(
                "Modelshot, desktop application

Usage: modelshot-desktop [SNAPSHOT]

Opens the window, with a .modelshot file when one is given. MODELSHOT_HOME names the data folder.

  -h, --help          Print this help
  -V, --version       Print the version
      --check-window  Paint the window once, check it and close"
            ));
            return Ok(());
        }
        Some("--version" | "-V") => {
            println!("modelshot-desktop {}", modelshot_core::VERSION);
            return Ok(());
        }
        _ => {}
    }
    #[cfg(target_os = "linux")]
    {
        let wayland = wayland();
        if !wayland && std::env::var_os(same!("DISPLAY")).is_none_or(|s| s.is_empty()) {
            return Err(same!("A graphical session is required. Start this app from X11 or Wayland, or use the modelshot CLI.").into());
        }
        if xkbcommon_dl::xkbcommon_option().is_none()
            || (!wayland && xkbcommon_dl::x11::xkbcommon_x11_option().is_none())
        {
            return Err(same!("Missing Linux keyboard libraries. On Debian or Ubuntu install libxkbcommon0 libxkbcommon-x11-0 libegl1 libgl1-mesa-dri. See docs/INSTALL.md.").into());
        }
    }
    let check_window = first.as_deref() == Some(std::ffi::OsStr::new("--check-window"));
    let startup = first.filter(|_| !check_window).map(PathBuf::from);
    let (sender, outcome) = mpsc::channel();
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/modelshot.png"))?;
    let home = Home::discover()?;
    let interface = home.interface();
    let before = interface.window.filter(|_| !check_window);
    let known = window::known_size(&interface).filter(|_| !check_window);
    let size = known.unwrap_or_else(|| {
        before.map_or(window::OPENING, |w| {
            egui::vec2(w.width.into(), w.height.into())
        })
    });
    let mut viewport = egui::ViewportBuilder::default()
        .with_icon(icon)
        .with_inner_size(size)
        .with_maximized(before.is_some_and(|w| w.maximized));
    if before.is_none() {
        // A window that was left smaller had smaller text. The right limit
        // follows once that is applied.
        viewport = viewport.with_min_inner_size(window::LEAST);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        same!("Modelshot"),
        options,
        Box::new(move |cc| {
            #[cfg(windows)]
            if check_window {
                use std::io::Write;
                let state = cc
                    .wgpu_render_state
                    .as_ref()
                    .ok_or(same!("Missing Windows renderer"))?;
                let info = state.adapter.get_info();
                if info.backend != wgpu::Backend::Dx12 {
                    return Err(same!("The Windows desktop requires Direct3D 12.").into());
                }
                let _ = writeln!(
                    std::io::stdout(),
                    same!("Modelshot window check: Direct3D 12 ({:?})"),
                    info.device_type
                );
            }
            install(&cc.egui_ctx);
            if check_window {
                // The check below expects a light page under a tinted bar.
                cc.egui_ctx.set_theme(egui::Theme::Light);
            }
            let app = match check_window {
                // It must close by itself, so it leaves a kept draft alone.
                true => App::opened(home),
                false => App::from_home(home, startup),
            };
            let mut app = app.map_err(|e| e.to_string())?;
            app.checking = check_window;
            if check_window {
                app.interface.navigation = Navigation::Menu;
            }
            app.window.sized = known.is_some();
            app.market.connect();
            if !check_window {
                app.follow(&cc.egui_ctx);
            }
            app.window_check = check_window.then_some(sender);
            Ok(Box::new(app))
        }),
    )?;
    if check_window && outcome.try_recv() != Ok(true) {
        return Err(same!("The renderer did not draw the top bar and the page.").into());
    }
    Ok(())
}

// The first rendered frame must contain the tinted bar above a lighter work
// area. Compare the medians of two empty rows, with loose thresholds so the
// check also works on scaled and color-managed displays.
fn window_visible(frame: &egui::ColorImage) -> bool {
    let [width, height] = frame.resolution();
    if width < 200 || height < 150 {
        return false;
    }
    let row = |y: usize| &frame.pixels()[y * width..][..width];
    let median = |pixels: &[egui::Color32]| {
        let mut levels = pixels
            .iter()
            .map(|p| u32::from(p.r()) + u32::from(p.g()) + u32::from(p.b()))
            .collect::<Vec<_>>();
        levels.sort_unstable();
        levels[levels.len() / 2]
    };
    let bar = median(row(4));
    let work = median(row(height * 3 / 4));
    bar > 3 * 150 && work > 3 * 200 && work >= bar + 3 * 4
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
enum Page {
    /// The models, each with what its newest check says.
    Home,
    /// Every saved check.
    Snapshots,
    New,
    Library,
    Marketplace,
    Inspect,
    Compare,
    Schedule,
    Settings,
    Confirm {
        schedule: bool,
    },
}

impl Page {
    /// The form that a review belongs to. Any other page is its own.
    fn form(self) -> Self {
        match self {
            Self::Confirm { schedule: true } => Self::Schedule,
            Self::Confirm { schedule: false } => Self::New,
            page => page,
        }
    }
}

struct Opened {
    document: Document,
    entry: Entry,
    summary: Option<Summary>,
}
impl Opened {
    fn load(path: PathBuf) -> Result<Self> {
        let document = Document::load(&path).map_err(|e| {
            let name = path.file_name().unwrap_or(path.as_os_str());
            let why = if path.exists() {
                match &e {
                    // It can be good JSON, such as a report.
                    modelshot_engine::Error::Json(_) => {
                        t!("The file is not a check of Modelshot, or it is damaged.").into()
                    }
                    _ => sentence(&e.to_string()),
                }
            } else {
                t!(
                    "There is no such file. If the list still shows it, choose {rebuild_index} in {settings}.",
                    rebuild_index = t!("Rebuild index"),
                    settings = t!("Settings")
                )
            };
            t!(
                "Could not open {file}. {reason}",
                file = name.to_string_lossy(),
                reason = why
            )
        })?;
        let entry = Entry::from_document(&document, path)?;
        let summary = match &document {
            Document::Demo(_) => None,
            Document::Study(s) => Some(analysis::summarize(s, None)),
        };
        Ok(Self {
            document,
            entry,
            summary,
        })
    }
    fn study(&self) -> Option<&Record> {
        match &self.document {
            Document::Study(s) => Some(s),
            Document::Demo(_) => None,
        }
    }
}

enum Action {
    Open(PathBuf),
    /// Open a check with the one that it is compared with.
    Result(PathBuf),
    CompareWith(PathBuf),
    Pin(PathBuf),
    Unpin,
    Dialog(Picker),
    SaveDefaults,
    ResetDefaults,
    Refresh,
    Recover(PathBuf),
    Demo,
    Tour,
    Capture,
    Arm,
    Stop,
    Recheck,
    Regrade,
    SubmitReview,
    PrepareReview(String, u8),
    Share,
    /// Ask whether to delete the model of this check, by its ID.
    AskToDelete(String),
    /// The answer was yes.
    Delete,
}
#[derive(Clone, Copy)]
enum Picker {
    Open,
    Pin,
    Export,
    SelectPack,
    ImportPack,
    ExportPack,
    Prepare,
    Import,
    Manual,
    Picture,
}

/// What a reviewer says about one criterion. No verdict is chosen for them.
#[derive(Clone, Default)]
struct Judgment {
    pass: Option<bool>,
    evidence: String,
}

struct ReviewForm {
    task: String,
    attempt: u8,
    name: String,
    rules: Vec<String>,
    marks: Vec<Judgment>,
    error: Option<String>,
}

impl ReviewForm {
    /// Whether something was written that is not saved yet.
    fn begun(&self) -> bool {
        let marked = |m: &Judgment| m.pass.is_some() || !m.evidence.trim().is_empty();
        !self.name.trim().is_empty() || self.marks.iter().any(marked)
    }
}

struct Timer {
    clock: Schedule,
    key: Option<modelshot_engine::SessionKey>,
    model: Model,
    permissions: Permissions,
    /// The snapshot that every run repeats and is compared with.
    base: Arc<Opened>,
}

struct Job {
    events: mpsc::Receiver<Event>,
    cancel: Arc<AtomicBool>,
    provider: Provider,
    scheduled: bool,
    progress: usize,
    total: usize,
    /// When the next question goes out, while the provider limits requests.
    waiting: Option<Instant>,
    base: Option<Arc<Opened>>,
}

/// Outlasts one request at the default timeout of 90 seconds. The painted tests
/// have no worker, and one that fails should not wait that long to say so.
const IN_FLIGHT: Duration = Duration::from_secs(if cfg!(test) { 5 } else { 120 });

// winit panics when its X11 window disappears without a close request, so tick()
// never stops the run. Save the answer in flight while the panic unwinds. The
// app drops before the X11 connection, and closing a broken one exits at once.
impl Drop for Job {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            return;
        }
        let say = |text: &str| {
            use std::io::Write;
            let _ = writeln!(std::io::stderr(), same!("Modelshot desktop · {}"), text);
        };
        self.cancel.store(true, Ordering::Release);
        say(same!(
            "Stopped by an error during a check. Waiting for the request in flight."
        ));
        let limit = Instant::now() + IN_FLIGHT;
        let result = loop {
            let left = limit.saturating_duration_since(Instant::now());
            match self.events.recv_timeout(left) {
                Ok(Event::Progress(..) | Event::Waits(_)) => {}
                Ok(Event::Done(result)) => break result,
                Err(_) => break Err(same!("The request did not finish.").into()),
            }
        };
        match result {
            Ok(path) => say(&format!(
                same!("Saved the answers so far to {}"),
                path.display()
            )),
            Err(e) => say(&format!(
                same!("{} Recover the earlier answers in “All checks”."),
                e
            )),
        }
    }
}

impl Job {
    /// Whether the reader asked to stop. The request being answered may still
    /// finish, so the run ends a moment later.
    fn stopping(&self) -> bool {
        self.cancel.load(Ordering::Acquire)
    }

    /// Why nothing arrives for a while, and how long that lasts.
    fn waits(&self) -> Option<String> {
        let until = self.waiting.filter(|_| !self.stopping())?;
        let left = until.checked_duration_since(Instant::now())?;
        let seconds = left.as_millis().div_ceil(1000);
        let time = format!("{}:{:02}", seconds / 60, seconds % 60);
        Some(t!(
            "The provider limits requests. Resuming in {time}.",
            time
        ))
    }
}
enum Event {
    Progress(usize, usize),
    /// The provider limits requests, so nothing is sent before this moment.
    Waits(Instant),
    Done(std::result::Result<PathBuf, String>),
}

/// The end of a run that its worker holds.
struct Link {
    cancel: Arc<AtomicBool>,
    events: mpsc::Sender<Event>,
}

impl Control for Link {
    fn stopped(&self) -> bool {
        self.cancel.load(Ordering::Acquire)
    }

    fn waits(&self, time: Duration) {
        let _ = self.events.send(Event::Waits(Instant::now() + time));
    }
}

struct App {
    window_check: Option<mpsc::Sender<bool>>,
    /// The window is only looked at, as it comes. No choice is applied to it
    /// and nothing about it is kept.
    checking: bool,
    home: Home,
    /// How the person wants the application to look. Applied in `window`.
    interface: Interface,
    window: window::Keeper,
    history: History,
    board: home::Board,
    follower: follow::Follower,
    editor: Editor,
    connections: connect::Connections,
    shelf: saved::Shelf,
    // Preserve the user's independent new-snapshot form during a recheck.
    draft: Option<Editor>,
    /// The baseline before a recheck was opened, which may be none. It comes
    /// back when the form is left without a run.
    replaced: Option<Option<Arc<Opened>>>,
    library: library::Library,
    market: marketplace::Market,
    preferences_issue: bool,
    page: Page,
    current: Option<Arc<Opened>>,
    baseline: Option<Arc<Opened>>,
    comparison: Option<Comparison>,
    status: Option<(String, bool)>,
    job: Option<Job>,
    timer: Option<Timer>,
    /// How the last schedule ended, and whether that was a failure.
    schedule_end: Option<(Told, bool)>,
    file_dialog: FileDialog,
    picker: Option<Picker>,
    sharing: Option<share::Sharing>,
    removal: Option<removal::Removal>,
    clipboard: Option<share::Clipboard>,
    /// The keyboard is on a control of the file dialog that takes no text.
    on_button: bool,
    /// Nothing was typed or pressed in the file dialog since it opened.
    untouched: bool,
    /// What was typed since a dialog that asks for a name opened, for at most
    /// this many more frames.
    early: Option<(u8, Vec<egui::Event>)>,
    /// Where the last benchmark was opened from, for the next one.
    folder: Option<PathBuf>,
    action: Option<Action>,
    search: String,
    filter: String,
    reading: results::Reading,
    shell: shell::Shell,
    visits: visits::Visits,
    redact: bool,
    include_history: bool,
    every: String,
    count: u32,
    start_now: bool,
    review: Option<ReviewForm>,
}

impl App {
    /// The window with a file on it, or with what the last one had to leave.
    fn from_home(home: Home, startup: Option<PathBuf>) -> Result<Self> {
        let mut app = Self::opened(home)?;
        let Some(path) = startup else {
            app.take_up_draft();
            return Ok(app);
        };
        let pin = app.status.take();
        match app.dropped(path) {
            Err(error) => app.fail(&*error),
            // The file is open, and the missing pin still has to be read.
            Ok(()) => app.status = app.status.take().or(pin),
        }
        app.tell_of_drafts();
        Ok(app)
    }

    fn opened(home: Home) -> Result<Self> {
        home.init()?;
        let interface = home.interface();
        // Before anything is said.
        window::speak_from_now(settings::language(&interface));
        let prefs = home.settings();
        let preferences_issue = prefs.is_err();
        let editor = Editor::from(prefs.unwrap_or_default());
        let follower = follow::Follower::new(&home);
        let history = home.history(false)?;
        let connections = connect::Connections::new(&home);
        let shelf = saved::Shelf::load(&home);
        let mut app = Self {
            window_check: None,
            checking: false,
            home,
            window: window::Keeper::new(interface.clone()),
            history,
            board: Default::default(),
            follower,
            editor,
            connections,
            shelf,
            draft: None,
            replaced: None,
            library: Default::default(),
            market: Default::default(),
            preferences_issue,
            page: match interface.start {
                Start::Snapshots => Page::Home,
                Start::New => Page::New,
                Start::Benchmarks => Page::Library,
            },
            interface,
            current: None,
            baseline: None,
            comparison: None,
            status: None,
            job: None,
            timer: None,
            schedule_end: None,
            file_dialog: FileDialog::new(),
            picker: None,
            sharing: None,
            removal: None,
            clipboard: None,
            on_button: false,
            untouched: false,
            early: None,
            folder: None,
            action: None,
            search: String::new(),
            filter: String::new(),
            reading: Default::default(),
            shell: Default::default(),
            visits: Default::default(),
            redact: false,
            include_history: false,
            every: "24h".into(),
            count: 7,
            start_now: false,
            review: None,
        };
        // Only a verified ID in this personal history may be restored.
        // Leave the editor, execution permission and remote consent alone.
        let mut pinned = app.home.pinned_id();
        if let Some(id) = &pinned {
            if let Some(entry) = app.history.entries.iter().find(|e| e.id == *id)
                && let Ok(opened) = Opened::load(entry.path.clone())
                && opened.entry.id == *id
            {
                app.baseline = Some(Arc::new(opened));
            } else {
                // Told once. There is nothing left to unpin by hand.
                let _ = app.home.pin(None);
                pinned = None;
                app.status = Some((
                    t!(
                        "The check that new ones are compared with is missing or changed, so none is chosen now. Choose another in {snapshots}.",
                        snapshots = t!("All checks")
                    ),
                    true,
                ));
            }
        }
        app.note_pin(pinned);
        Ok(app)
    }

    /// Say what went wrong, as a sentence above the page.
    fn fail(&mut self, error: &dyn std::error::Error) {
        self.status = Some((sentence(&error.to_string()), true));
    }

    fn edit_recheck(&mut self, base: &Record) {
        if self.draft.is_none() {
            self.editor.clear_permissions();
            self.draft = Some(std::mem::replace(
                &mut self.editor,
                Editor::from(Default::default()),
            ));
        }
        self.editor.load_baseline(base);
    }

    /// Leave a recheck or schedule form as if it had not been opened.
    fn restore_draft(&mut self) {
        if let Some(editor) = self.draft.take() {
            let form = std::mem::replace(&mut self.editor, editor);
            self.visits.put_away(form, self.baseline.clone());
        }
        if let Some(baseline) = self.replaced.take() {
            self.baseline = baseline;
            self.update_comparison();
        }
    }

    fn in_history(&self, id: &str) -> bool {
        self.history.entries.iter().any(|e| e.id == id)
    }

    fn set_current(&mut self, opened: Arc<Opened>) {
        self.restore_draft();
        self.current = Some(opened);
        self.page = Page::Inspect;
        self.shell.book.leave_page();
        self.review = None;
        self.filter.clear();
        self.reading = Default::default();
        self.update_comparison();
    }

    fn update_comparison(&mut self) {
        // Pinning a snapshot does not move the reader of a single one.
        if self.page == Page::Compare {
            self.reading.restart();
        }
        self.comparison = None;
        if let (Some(a), Some(b)) = (
            self.baseline.as_deref().and_then(Opened::study),
            self.current.as_deref().and_then(Opened::study),
        ) {
            self.comparison = analysis::compare(a, b, None, 0.05).ok();
        }
    }

    fn start(
        &mut self,
        capture: Capture,
        permissions: Permissions,
        base: Option<Arc<Opened>>,
        scheduled: bool,
    ) -> Result<()> {
        if self.job.is_some() {
            return Err(t!("A check is already in progress.").into());
        }
        if capture.model.provider.remote() && !permissions.allow_remote {
            return Err(t!("Enable provider access explicitly for this check.").into());
        }
        // The engine only knows the key of this run and those of the environment.
        self.free_of_keys(|key| key.check(&(&capture.model, &capture.plan, &capture.answers)))?;
        let key = if scheduled {
            self.timer.as_ref().and_then(|t| t.key.clone())
        } else {
            self.connections.key(capture.model.provider)?
        };
        let (sender, events) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        let home = self.home.clone();
        let total = capture.plan.requests();
        let provider = capture.model.provider;
        self.job = Some(Job {
            events,
            cancel,
            provider,
            scheduled,
            progress: 0,
            total,
            waiting: None,
            base,
        });
        if !scheduled {
            self.editor.clear_permissions();
            self.status = None;
            self.connections.sent(provider);
        }
        let link = Link {
            cancel: flag,
            events: sender.clone(),
        };
        std::thread::spawn(move || {
            let result = capture
                .save_with_key(
                    &home,
                    None,
                    permissions,
                    |i, n, status| {
                        // What a stop leaves out did not arrive.
                        if status != modelshot_core::study::Status::Cancelled {
                            let _ = sender.send(Event::Progress(i, n));
                        }
                    },
                    link,
                    key.as_ref(),
                )
                .map(|(_, path)| path)
                .map_err(|e| e.to_string());
            let _ = sender.send(Event::Done(result));
        });
        Ok(())
    }

    fn poll(&mut self, ctx: &egui::Context) -> Result<()> {
        if let Some(job) = &mut self.job {
            ctx.request_repaint_after(Duration::from_millis(100));
            let finished = loop {
                match job.events.try_recv() {
                    Ok(Event::Progress(i, n)) => {
                        job.progress = i;
                        job.total = n;
                        job.waiting = None;
                    }
                    Ok(Event::Waits(until)) => job.waiting = Some(until),
                    Ok(Event::Done(result)) => break Some(result),
                    Err(mpsc::TryRecvError::Disconnected) => {
                        break Some(Err(t!("The check ended unexpectedly.").into()));
                    }
                    Err(mpsc::TryRecvError::Empty) => break None,
                }
            };
            if let Some(result) = finished
                && let Some(job) = self.job.take()
            {
                // A run started by hand fails alone, and so does the last run
                // of a schedule that was stopped. The one that is set goes on.
                let ends = job.scheduled
                    && (self.timer.as_ref()).is_none_or(|timer| timer.clock.running());
                if let Err(e) = self.finish(job, result) {
                    if ends {
                        self.end_schedule(broken(&*e), true);
                        return Ok(());
                    }
                    return Err(e);
                }
            }
        }
        if let Err(e) = self.start_due(ctx) {
            self.end_schedule(broken(&*e), true);
        }
        Ok(())
    }

    /// The reason stays on the Schedule page until the next one starts,
    /// because the message above the page goes with the next step.
    fn end_schedule(&mut self, why: Told, failed: bool) {
        self.timer = None;
        if failed {
            // Nobody would see it in a window that closes.
            self.stay_open();
        }
        // Its own page already says it. Said twice it reads as two problems.
        if self.page == Page::Schedule {
            // At the top of the form, which may have been left scrolled.
            self.shell.open_form();
        } else {
            self.status = Some((why(), failed));
        }
        self.schedule_end = Some((why, failed));
    }

    /// Take in the snapshot of a run that ended, stopped or not.
    fn finish(&mut self, mut job: Job, result: std::result::Result<PathBuf, String>) -> Result<()> {
        let stopped = job.stopping();
        if stopped {
            self.status = None;
        }
        let path = match result {
            Ok(path) => path,
            Err(why) => return Err(self.unsaved_run(&job, &why)),
        };
        if !job.scheduled {
            self.editor.renew();
        }
        // Nothing is in flight any more. A panic below must not say so.
        let (scheduled, base) = (job.scheduled, job.base.take());
        let provider = job.provider;
        drop(job);
        let opened = Arc::new(Opened::load(path)?);
        self.read_history(false)?;
        let failed = opened.study().is_some_and(no_completions);
        let refused = opened.study().is_some_and(modelshot_engine::key_refused);
        if !scheduled && (refused || !failed) {
            self.connections.answered(provider, refused);
        }
        if scheduled {
            // A scheduled capture must not steal focus or change an open
            // review. The last run of a schedule that was stopped says nothing
            // to the next one.
            let timer = self.timer.as_mut();
            if let Some(timer) = timer.filter(|timer| timer.clock.running())
                && let Some(summary) = &opened.summary
            {
                timer.clock.finish(Instant::now(), &summary.operations);
                let runs = timer.clock.count();
                match timer.clock.stop_reason() {
                    Some(schedule::COMPLETE) => {
                        let text = move || {
                            plural!(
                                runs,
                                "The schedule is complete. Its check is saved in {snapshots}.",
                                "The schedule is complete. Its {n} checks are saved in {snapshots}.",
                                snapshots = t!("All checks")
                            )
                        };
                        self.end_schedule(Box::new(text), false);
                    }
                    Some(why) => {
                        let why = move || t!("The schedule stopped. {reason}", reason = say(why));
                        self.end_schedule(Box::new(why), true);
                    }
                    None => {}
                }
            }
        } else {
            let recheck = base.is_some();
            let mut pinned = Ok(());
            let mut own = None;
            if let Some(base) = base {
                own = self.replaced.take();
                // It served as the baseline, so it is remembered like one. The
                // example and outside files leave the saved pin alone, and so
                // does a run that took longer than the choice of another one.
                // One whose file is gone since then is no choice any more.
                let newer = self.newer_pin();
                if newer.is_some_and(|id| id.is_none_or(|id| self.in_history(&id))) {
                    own.get_or_insert_with(|| self.baseline.clone());
                } else {
                    own = None;
                    if self.in_history(&base.entry.id) {
                        pinned = self.pin(Some(&base.entry.id));
                    }
                }
                self.baseline = Some(base);
            }
            self.set_current(opened.clone());
            if recheck {
                // The one that was chosen meanwhile comes after this result.
                self.replaced = own;
            }
            if recheck && self.comparison.is_some() && !failed {
                self.page = Page::Compare;
            }
            pinned?;
        }
        if stopped {
            let text = match (scheduled, failed) {
                (true, _) if self.timer.is_some() => t!(
                    "The schedule you stopped has ended. Its last check is saved in {snapshots}.",
                    snapshots = t!("All checks")
                ),
                (false, true) => t!(
                    "Stopped before an answer arrived. The check lists every question as unanswered."
                )
                .into(),
                (false, false) => {
                    t!("Stopped. The answers that arrived are saved in this check.").into()
                }
                (true, true) => t!(
                    "Schedule stopped. Its last check is saved in {snapshots}, but no answer had arrived.",
                    snapshots = t!("All checks")
                ),
                (true, false) => t!(
                    "Schedule stopped. The answers of its last check are saved in {snapshots}.",
                    snapshots = t!("All checks")
                ),
            };
            self.status = Some((text, false));
        } else if let Some(why) = opened.study().and_then(|run| {
            modelshot_engine::failure(run).or_else(|| modelshot_engine::gave_up(run))
        }) {
            let text = move || {
                t!(
                    "{reason} The evidence is saved in {snapshots}.",
                    reason = say(&why),
                    snapshots = t!("All checks")
                )
            };
            if scheduled && self.timer.is_none() {
                let why = move || t!("The schedule stopped. {reason}", reason = text());
                self.end_schedule(Box::new(why), true);
            } else {
                self.status = Some((text(), true));
            }
        }
        Ok(())
    }

    /// A run that ended without a snapshot. Answers that already arrived are
    /// in its checkpoint, and that is where the reader is taken.
    fn unsaved_run(&mut self, job: &Job, why: &str) -> Box<dyn std::error::Error> {
        let known = std::mem::take(&mut self.history.pending);
        let _ = self.read_history(false);
        if self.history.pending.iter().all(|file| known.contains(file)) {
            return why.into();
        }
        if !job.scheduled {
            self.editor.renew();
            self.navigate(Page::Snapshots);
        }
        t!(
            "{reason} The answers were not saved as a check. Solve the problem and choose {recover_offline} in {snapshots} to save the ones that are kept.",
            reason = sentence(why),
            recover_offline = t!("Recover offline"),
            snapshots = t!("All checks")
        )
        .into()
    }

    /// Begin the next run of the schedule when its time has come.
    fn start_due(&mut self, ctx: &egui::Context) -> Result<()> {
        if let Some(timer) = &mut self.timer {
            timer
                .clock
                .follow(Instant::now(), std::time::SystemTime::now());
        }
        if self.job.is_none()
            && let Some(timer) = &mut self.timer
        {
            ctx.request_repaint_after(Duration::from_secs(1));
            if timer.clock.start(Instant::now()) {
                let base = timer
                    .base
                    .study()
                    .ok_or(t!("Choose a check in the current format first."))?;
                let mut model = timer.model.clone();
                model.stop_at_usd = timer.clock.remaining();
                let job = Capture {
                    model,
                    plan: base.run().plan.recheck(now_ms()?)?,
                    parent_id: Some(base.id().into()),
                    answers: None,
                };
                let permissions = timer.permissions;
                self.start(job, permissions, None, true)?;
            }
        }
        Ok(())
    }

    fn show_dialog(&mut self, picker: Picker) -> Result<()> {
        let destination = match picker {
            Picker::Open | Picker::Pin => self.home.snapshots(),
            // These come from someone else, or from another program.
            Picker::SelectPack | Picker::ImportPack => match &self.folder {
                Some(folder) => folder.clone(),
                None => downloads().unwrap_or_else(|| self.home.snapshots()),
            },
            _ => self.home.exports()?,
        };
        self.picker = Some(picker);
        self.untouched = true;
        let title = match picker {
            Picker::Open => t!("Open check"),
            Picker::Pin => t!("Choose the earlier check"),
            Picker::Export => t!("Export report"),
            Picker::SelectPack => t!("Choose question set file"),
            Picker::ImportPack => t!("Import question set"),
            Picker::ExportPack => t!("Export question set"),
            Picker::Prepare => t!("Save answer sheet"),
            Picker::Import => t!("Import answer sheet"),
            Picker::Manual => t!("Save the manual as PDF"),
            Picker::Picture => t!("Save image"),
        };
        // Presentation only: a named dialog in the middle of the window.
        let start = files::whole(destination.clone());
        let disk = files::Files {
            start: start.clone(),
        };
        self.file_dialog = FileDialog::with_file_system(Arc::new(disk))
            // On Windows, resolving a path waits for every drive, also for a
            // server that is gone, and turns drive letters into names nobody
            // can paste. Elsewhere it completes what is typed, such as "..".
            .canonicalize_paths(cfg!(not(windows)))
            .title(title)
            .labels(dialog_labels())
            .anchor(egui::Align2::CENTER_CENTER, [0., 0.])
            .modal_overlay_color(LIGHT.backdrop)
            .initial_directory(start)
            .allow_file_overwrite(false)
            .add_quick_access(same!("Modelshot"), |places| {
                for (name, folder) in [
                    (t!("All checks"), "snapshots"),
                    (t!("Question sets"), "benchmarks"),
                    (t!("Exports"), "exports"),
                ] {
                    let folder = self.home.0.join(folder);
                    if folder.is_dir() {
                        places.add_path(name, folder);
                    }
                }
            });
        let known = match picker {
            Picker::ImportPack => Some((t!("Question sets, CSV files"), &library::KINDS[..4])),
            Picker::SelectPack => Some((t!("Question sets"), &library::KINDS[..1])),
            _ => None,
        };
        if let Some((name, extensions)) = known {
            self.file_dialog = std::mem::take(&mut self.file_dialog)
                .add_file_filter(
                    name,
                    // Some programs write the ending in capitals.
                    egui_file_dialog::Filter::new(|path: &std::path::Path| {
                        extensions.contains(&library::kind(path).as_str())
                    }),
                )
                .default_file_filter(name);
        }
        match picker {
            Picker::Export
            | Picker::ExportPack
            | Picker::Prepare
            | Picker::Manual
            | Picker::Picture => {
                let name = match picker {
                    // Every report gets a name of its own, by the time it was
                    // exported. It can be edited, and never replaces a file.
                    Picker::Export => report_name(&destination, now_ms()?)?,
                    Picker::ExportPack => {
                        let pack = self.library.review.as_deref();
                        let pack = pack.ok_or(t!("Open a question set before exporting it."))?;
                        free_name(
                            &destination,
                            &format!("{}-{}", pack.name, pack.version),
                            library::PACK,
                        )
                    }
                    Picker::Manual => free_name(&destination, "modelshot-manual", "pdf"),
                    Picker::Picture => timed_name(&destination, now_ms()?, "png")?,
                    _ => manual::free_name(&destination),
                };
                self.file_dialog = std::mem::take(&mut self.file_dialog).default_file_name(&name);
                self.file_dialog.save_file();
                self.early = Some((10, Vec::new()));
            }
            _ => self.file_dialog.pick_file(),
        }
        Ok(())
    }

    fn picked(&mut self, picker: Picker, path: PathBuf) -> Result<()> {
        let path = files::whole(path);
        if matches!(picker, Picker::ImportPack | Picker::SelectPack) {
            self.folder = path.parent().map(Into::into);
        }
        // A name that was typed without its ending gets it.
        let path = match picker {
            Picker::ExportPack => ending(path, library::PACK),
            Picker::Export => ending(path, "html"),
            Picker::Prepare => ending(path, "json"),
            Picker::Manual => ending(path, "pdf"),
            Picker::Picture => ending(path, "png"),
            _ => path,
        };
        let written = matches!(
            picker,
            Picker::ExportPack
                | Picker::Export
                | Picker::Prepare
                | Picker::Manual
                | Picker::Picture
        )
        .then(|| path.clone());
        match picker {
            Picker::Open if benchmark(&path) => self.import_benchmark(&path)?,
            Picker::Open => {
                self.perform(if self.page == Page::Compare {
                    Action::CompareWith(path)
                } else {
                    Action::Open(path)
                })?;
            }
            Picker::Pin => self.perform(Action::Pin(path))?,
            Picker::ImportPack => self.import_benchmark(&path)?,
            Picker::ExportPack => {
                let pack = self
                    .library
                    .review
                    .as_deref()
                    .ok_or(t!("Open a question set before exporting it."))?;
                self.guard_pack(pack)?;
                modelshot_engine::storage::save_pack(&path, pack)?;
                self.status = Some((
                    t!("Saved question set to {file}", file = path.display()),
                    false,
                ));
            }
            Picker::SelectPack => {
                self.editor.select_pack(path)?;
                self.ask_these();
            }
            Picker::Picture => {
                self.status = None;
                self.save_picture(&path);
            }
            Picker::Export => {
                require_new(&path)?;
                let current = self.current.as_ref().ok_or(t!("Open a check."))?;
                let old = if self.page == Page::Compare {
                    self.baseline.as_ref().map(|b| &b.document)
                } else {
                    None
                };
                let series = if self.include_history && !self.redact {
                    // Verify the source records again before exporting history.
                    self.history = self.home.history(true)?;
                    &self.history.entries[..]
                } else {
                    &[]
                };
                let data = report::render(
                    &current.document,
                    old,
                    series,
                    report::Options {
                        redact: self.redact,
                        ..Default::default()
                    },
                )?;
                // A report is made to be shared.
                let text = String::from_utf8_lossy(&data);
                self.free_of_keys(|key| key.check(&text))?;
                write_new(&path, &data).map_err(|e| match e {
                    modelshot_core::study::Error::Io(err)
                        if err.kind() == std::io::ErrorKind::AlreadyExists =>
                    {
                        t!("Report already exists. Choose a different filename.").to_string()
                    }
                    modelshot_core::study::Error::Io(err) => {
                        t!(
                            "Could not save report {file}. {reason}",
                            file = display::path(&path),
                            reason = say(&err.to_string())
                        )
                    }
                    _ => t!("Could not write this report.").into(),
                })?;
                self.status = Some((t!("Saved report to {file}", file = path.display()), false));
            }
            Picker::Prepare => {
                let (plan, parent) = self
                    .editor
                    .plan(self.baseline.as_deref().and_then(Opened::study))?;
                let note = self.editor.seed_note(&plan);
                manual::prepare(&path, plan, parent)?;
                self.editor.renew();
                self.keep_questions()?;
                let saved = t!(
                    "Answer sheet saved. Keep the .private.json companion local and share only individual prompts."
                );
                let message = if note.is_empty() {
                    saved.into()
                } else {
                    format!("{saved} {note}")
                };
                self.status = Some((message, false));
            }
            Picker::Manual => {
                require_new(&path)?;
                write_new(&path, &Self::book_pdf()).map_err(|e| match e {
                    modelshot_core::study::Error::Io(e) => t!(
                        "Could not save the manual to {file}. {reason}",
                        file = display::path(&path),
                        reason = say(&e.to_string())
                    )
                    .into(),
                    e => Box::<dyn std::error::Error>::from(e),
                })?;
                self.status = Some((
                    t!("Saved the manual to {file}", file = path.display()),
                    false,
                ));
                self.shell.book.told = 3;
            }
            Picker::Import => {
                let job = manual::import(&path, self.editor.model()?)?;
                let base = job.parent_id.as_ref().and_then(|id| self.repeated(id));
                self.start(job, self.permissions(), base, false)?;
            }
        }
        if let (Some((text, false)), Some(path)) = (&self.status, written) {
            self.shell.written = Some((text.clone(), path));
        }
        Ok(())
    }

    /// The snapshot that a sheet of answers repeats. Collecting them can take
    /// days, so it need not be the baseline any more.
    fn repeated(&self, id: &str) -> Option<Arc<Opened>> {
        let open = [&self.baseline, &self.current].into_iter().flatten();
        if let Some(open) = open.into_iter().find(|b| b.entry.id == id) {
            return Some(open.clone());
        }
        let entry = self.history.entries.iter().find(|e| e.id == id)?;
        Opened::load(entry.path.clone()).ok().map(Arc::new)
    }

    /// A file dropped on the window opens as what it is. What is being written
    /// or answered on screen stays, so the file waits for its end.
    fn dropped(&mut self, path: PathBuf) -> Result<()> {
        if self.job.as_ref().is_some_and(|job| !job.scheduled) {
            return Err(t!("Wait for the end of this check, then drop the file again.").into());
        }
        if let Some(form) = &mut self.review {
            form.error = Some(
                t!("Save or cancel the review of the answer, then drop the file again.").into(),
            );
            return Ok(());
        }
        if self.picker.is_some() {
            return Ok(());
        }
        if benchmark(&path) {
            self.import_benchmark(&path)
        } else {
            self.perform(Action::Open(path))
        }
    }

    fn permissions(&self) -> Permissions {
        Permissions {
            allow_remote: self.editor.consent,
            execute_code: self.editor.execute,
        }
    }

    fn perform(&mut self, action: Action) -> Result<()> {
        self.status = None;
        match action {
            Action::Open(path) => self.set_current(Arc::new(Opened::load(path)?)),
            Action::Result(path) => self.show_result(Arc::new(Opened::load(path)?)),
            Action::CompareWith(path) => {
                // Another choice in the lists of the page shows the same part
                // of the new pair.
                let tab = (self.page == Page::Compare).then_some(self.reading.tab);
                self.set_current(Arc::new(Opened::load(path)?));
                self.page = Page::Compare;
                self.reading.tab = tab.unwrap_or_default();
            }
            Action::Pin(path) => {
                let old = Arc::new(Opened::load(path)?);
                let mut in_history = self.in_history(&old.entry.id);
                if !in_history {
                    // The terminal can have saved it a moment ago.
                    self.read_history(false)?;
                    in_history = self.in_history(&old.entry.id);
                }
                self.pin(in_history.then_some(old.entry.id.as_str()))?;
                let partial = old.entry.gaps();
                // Selecting a file for comparison must not silently adopt its
                // model, system prompt, private pack or endpoint for a new run.
                self.editor.clear_permissions();
                self.editor.paired = false;
                if self.page == Page::Schedule
                    && let Some(r) = old.study()
                {
                    self.edit_recheck(r);
                }
                self.baseline = Some(old);
                self.replaced = None;
                self.shell.choosing = false;
                self.update_comparison();
                let message = match (partial, in_history) {
                    (false, true) => {
                        t!(
                            "Later checks are compared with this one. Open another one to compare them now, or check the model again."
                        )
                    }
                    (false, false) => t!(
                        "Later checks are compared with this one until you close Modelshot. Only a check of your own is remembered after a restart."
                    ),
                    (true, true) => {
                        t!(
                            "Later checks are compared with this one. It is PARTIAL, and missing answers may bias comparisons."
                        )
                    }
                    (true, false) => t!(
                        "Later checks are compared with this one until you close Modelshot. It is PARTIAL, and missing answers may bias comparisons. Only a check of your own is remembered after a restart."
                    ),
                };
                // A partial baseline is a caution, not a failure.
                self.shell.caution = partial.then_some(message);
                self.status = Some((message.into(), partial));
            }
            Action::Unpin => {
                self.unpin()?;
                self.baseline = None;
                self.replaced = None;
                self.editor.paired = false;
                self.editor.clear_permissions();
                self.update_comparison();
            }
            Action::Dialog(p) => self.show_dialog(p)?,
            Action::SaveDefaults => {
                if self.editor.name.trim().is_empty() {
                    return Err(t!("Enter a model name before saving these defaults.").into());
                }
                if keys::is_key(&self.editor.name) {
                    return Err(t!("The model identifier looks like an API key. Type the name of a model before saving these defaults.").into());
                }
                self.free_of_keys(|key| key.check(&self.editor.prefs()))?;
                // The terminal changes one value at a time and may be at it.
                let _held = self.home.lock()?;
                self.home.save_settings(&self.editor.prefs())?;
                self.status=Some((t!("Saved the model, server address, question set, extra tasks, attempts and token cap. Keys and permissions are never saved.").into(),false));
            }
            Action::ResetDefaults => {
                let held = self.home.lock()?;
                let backup = self.home.reset_settings()?;
                drop(held);
                self.restore_draft();
                self.editor = Editor::from(self.home.settings()?);
                if matches!(self.page, Page::Confirm { .. }) {
                    self.page = Page::New;
                }
                self.preferences_issue = false;
                let message = match backup {
                    Some(path) => t!(
                        "Restored offline defaults. Previous settings saved at {file}",
                        file = path.display()
                    ),
                    None => t!("Restored offline defaults.").into(),
                };
                self.status = Some((message, false));
            }
            Action::Refresh => {
                self.read_history(true)?;
                let done = if self.history.cache_available {
                    t!("Read the files of the checks again and rebuilt the history.")
                } else {
                    t!(
                        "Read the files of the checks again. The index could not be written, so they are read every time."
                    )
                };
                self.status = Some((done.into(), false));
            }
            Action::Recover(file) => {
                let recovered = self.home.recover_and_archive(&file);
                self.read_history(false)?;
                let (saved, archive) = match recovered {
                    // Another window saved or recovered it in the meantime.
                    Err(_) if !file.exists() => {
                        self.status = Some((
                            t!("This check is no longer waiting. It ended or was recovered in another window, and the list is up to date now.").into(),
                            false,
                        ));
                        return Ok(());
                    }
                    other => other?,
                };
                self.set_current(Arc::new(Opened::load(saved)?));
                self.status = Some((
                    t!(
                        "Recovered offline. Checkpoint archived at {file}. Interrupted requests may incur charges.",
                        file = archive.display()
                    ),
                    false,
                ));
            }
            Action::Demo => {
                let (first, last) = modelshot_engine::example::pair()?;
                let dir = self.home.0.join("examples").join(format!(
                    "{}-{}",
                    last.run().created_ms,
                    std::process::id()
                ));
                modelshot_engine::storage::new_private_directory(&dir)?;
                let a = self
                    .home
                    .save(&first, Some(&dir.join("baseline.modelshot")))?;
                let b = self.home.save(&last, Some(&dir.join("latest.modelshot")))?;
                let example = Arc::new(Opened::load(a)?);
                self.set_current(Arc::new(Opened::load(b)?));
                // It goes with the example. A pin of your own comes back.
                self.replaced = Some(self.baseline.replace(example));
                self.update_comparison();
                self.editor.paired = false;
                self.editor.clear_permissions();
                self.page = Page::Compare;
            }
            Action::Tour => self.take_tour()?,
            Action::Share => self.share()?,
            Action::AskToDelete(id) => self.ask_to_delete(&id)?,
            Action::Delete => self.delete_model()?,
            Action::Recheck => {
                let current = self.current.clone().ok_or(t!("Choose a check."))?;
                let base = self.repeats(&current);
                self.recheck(base)?;
                if self.complete() {
                    // Nothing has to be filled in, so only the review is left.
                    self.editor.straight = true;
                    self.page = Page::Confirm { schedule: false };
                }
            }
            Action::Capture => {
                if self.job.is_some() {
                    return Err(t!("A check is already in progress.").into());
                }
                let model = self.editor.model()?;
                let (plan, parent_id) = self
                    .editor
                    .plan(self.baseline.as_deref().and_then(Opened::study))?;
                let note = self.editor.seed_note(&plan);
                let job = Capture {
                    model,
                    plan,
                    parent_id,
                    answers: None,
                };
                let base = if self.editor.paired {
                    self.baseline.clone()
                } else {
                    None
                };
                self.start(job, self.permissions(), base, false)?;
                if !note.is_empty() {
                    self.status = Some((note, false));
                }
                self.keep_questions()?;
                if !self.editor.paired {
                    // Whoever adds another model begins with its name.
                    self.editor.step = steps::Step::Model;
                }
            }
            Action::Arm => {
                let opened = self
                    .baseline
                    .clone()
                    .ok_or(t!("Choose the check to repeat first."))?;
                let base = opened
                    .study()
                    .ok_or(t!("Choose a check in the current format first."))?;
                let model = self.editor.model()?;
                if model.provider.remote() && !self.editor.consent {
                    return Err(t!("A paid schedule requires your explicit permission.").into());
                }
                if model.provider == Provider::Mock && !base.run().simulated
                    || model.provider != Provider::Mock && base.run().simulated
                {
                    return Err(t!(
                        "The earlier check and the provider must both be simulated or both be real."
                    )
                    .into());
                }
                modelshot_engine::estimate(&model, &base.run().plan)?;
                // Said now, and not when the first run is due.
                self.free_of_keys(|key| key.check(&(&model, &base.run().plan)))?;
                let clock = Schedule::new(
                    Instant::now(),
                    capture::interval(&self.every)?,
                    Some(self.count),
                    &model,
                    self.start_now,
                )?;
                self.schedule_end = None;
                self.timer = Some(Timer {
                    key: self.connections.key(model.provider)?,
                    clock,
                    model,
                    base: opened,
                    permissions: self.permissions(),
                });
                self.editor.clear_permissions();
                self.page = Page::Schedule;
            }
            Action::Stop => {
                // Stopping a run made by hand leaves an active schedule alone.
                if self.job.as_ref().is_none_or(|job| job.scheduled) {
                    self.timer = None;
                    self.schedule_end = None;
                    self.status = Some((t!("Schedule stopped.").into(), false));
                }
                if let Some(job) = &self.job {
                    job.cancel.store(true, Ordering::Release);
                }
            }
            Action::Regrade => {
                let source = self
                    .current
                    .as_deref()
                    .and_then(Opened::study)
                    .ok_or(t!("Select a v2 record."))?;
                let record = source.regrade()?;
                if record.run().observations == source.run().observations {
                    self.status = Some((
                        t!("Offline regrade verified every recorded score. No changes to save.")
                            .into(),
                        false,
                    ));
                } else {
                    let path = self.home.save(&record, None)?;
                    self.read_history(false)?;
                    self.set_current(Arc::new(Opened::load(path)?));
                }
            }
            Action::PrepareReview(task, attempt) => {
                let record = self
                    .current
                    .as_deref()
                    .and_then(Opened::study)
                    .ok_or(t!("Select a v2 record."))?;
                let (t, _) = record.run().find(&task, attempt)?;
                let rules = modelshot_core::study::review_criteria(t);
                self.review = Some(ReviewForm {
                    task,
                    attempt,
                    name: String::new(),
                    marks: vec![Judgment::default(); rules.len()],
                    rules,
                    error: None,
                });
            }
            Action::SubmitReview => {
                let form = self.review.as_ref().ok_or(t!("Choose an answer first."))?;
                if form.name.trim().is_empty() || form.name.len() > 256 {
                    return Err(t!("Enter a reviewer name (up to 256 bytes).").into());
                }
                let mut marks = Vec::new();
                for (i, mark) in form.marks.iter().enumerate() {
                    marks.push(Mark {
                        pass: mark.pass.ok_or_else(|| {
                            t!(
                                "Say whether the answer passed criterion {number}.",
                                number = i + 1
                            )
                        })?,
                        evidence: mark.evidence.clone(),
                    });
                }
                if let Some(index) = marks
                    .iter()
                    .position(|m| m.evidence.trim().is_empty() || m.evidence.len() > 2048)
                {
                    return Err(t!(
                        "Say why for criterion {number} (up to 2048 bytes).",
                        number = index + 1
                    )
                    .into());
                }
                let record = self
                    .current
                    .as_deref()
                    .and_then(Opened::study)
                    .ok_or(t!("Select a v2 record."))?;
                let review = Review {
                    reviewer: form.name.clone(),
                    recorded_ms: now_ms()?,
                    verdict: Verdict { marks },
                    judge: None,
                };
                self.free_of_keys(|key| key.check(&review))?;
                let evidence = review.verdict.marks.iter().map(|m| m.evidence.as_str());
                keys::none_in(evidence.chain([review.reviewer.as_str()]))?;
                let updated = record.review(&form.task, form.attempt, review)?;
                let answer = (form.task.clone(), form.attempt);
                let path = self.home.save(&updated, None)?;
                self.read_history(false)?;
                self.resume(Arc::new(Opened::load(path)?), answer);
                self.status = Some((
                    t!("Review saved in a new check. The earlier one stays as it was.").into(),
                    false,
                ));
            }
        }
        Ok(())
    }
}

/// Whether somebody did something in a dialog that is more than leaving it.
fn used(event: &egui::Event) -> bool {
    use egui::Event as E;
    match event {
        E::Key { key, pressed, .. } => *pressed && *key != egui::Key::Escape,
        E::PointerButton { pressed, .. } => *pressed,
        E::Text(_) | E::Paste(_) | E::Cut => true,
        // Letters that an input method put together.
        E::Ime(egui::ImeEvent::Commit(text)) => !text.is_empty(),
        _ => false,
    }
}

/// Whether a file belongs to Benchmarks instead of Snapshots.
fn benchmark(path: &std::path::Path) -> bool {
    library::KINDS.contains(&library::kind(path).as_str())
}

/// What the file dialog says itself. The rest is for uses it does not have here.
fn dialog_labels() -> FileDialogLabels {
    FileDialogLabels {
        reload: format!("⟲  {}", t!("Reload")),
        working_directory: format!("↗  {}", t!("Go to working folder")),
        show_hidden: format!(" {}", t!("Show hidden")),
        show_system_files: format!(" {}", t!("Show system files")),
        heading_pinned: t!("Pinned" as folder).into(),
        heading_places: t!("Places").into(),
        heading_devices: t!("Devices").into(),
        heading_removable_devices: t!("Removable devices").into(),
        home_dir: format!("🏠  {}", t!("Home" as folder)),
        desktop_dir: format!("🖵  {}", t!("Desktop" as folder)),
        documents_dir: format!("🗐  {}", t!("Documents" as folder)),
        downloads_dir: format!("📥  {}", t!("Downloads" as folder)),
        audio_dir: format!("🎵  {}", t!("Audio" as folder)),
        pictures_dir: format!("🖼  {}", t!("Pictures" as folder)),
        videos_dir: format!("🎞  {}", t!("Videos" as folder)),
        pin_folder: format!("📌 {}", t!("Pin" as folder)),
        unpin_folder: format!("✖ {}", t!("Unpin" as folder)),
        rename_pinned_folder: format!("✏ {}", t!("Rename")),
        selected_file: t!("Selected file:").into(),
        file_name: t!("File name:").into(),
        file_filter_all_files: t!("All files").into(),
        open_button: format!("🗀  {}", t!("Open" as action)),
        save_button: format!("📥  {}", t!("Save")),
        cancel_button: format!("🚫 {}", t!("Cancel")),
        err_empty_file_name: t!("The file name cannot be empty").into(),
        err_directory_exists: t!("A folder with this name already exists").into(),
        err_file_exists: t!("A file with this name already exists").into(),
        ..Default::default()
    }
}

fn ending(path: PathBuf, kind: &str) -> PathBuf {
    if library::kind(&path) == kind {
        return path;
    }
    let mut name = path.into_os_string();
    name.push(".");
    name.push(kind);
    name.into()
}

impl eframe::App for App {
    // Poll in logic so a minimized window can still finish a capture or
    // service an explicitly armed foreground timer without painting a frame.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.adapt(ctx);
        self.tick(ctx);
    }

    // A Mac ends the program without asking the window: with Cmd+Q, from the
    // Dock and when its user signs out.
    #[cfg(not(windows))]
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.leave_draft();
    }

    #[cfg(windows)]
    fn on_exit(&mut self) {
        self.leave_draft();
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.frame(ui);
        if let Some(result) = self.window_check.take() {
            let ctx = ui.ctx().clone();
            ui.ctx().request_screenshot(move |frame| {
                // In-memory readback only. No desktop screenshots are saved.
                let _ = result.send(window_visible(&frame));
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            });
        }
    }
}

impl App {
    /// Whether a request to close the window has to wait for an answer about
    /// what ends with it. Closing it once more, later, is an answer too.
    fn close_waits(&mut self, ctx: &egui::Context) -> bool {
        match &mut self.shell.closing {
            Some(Closing::Sure | Closing::Now) => false,
            Some(Closing::Asked(seen)) => {
                let read = seen.is_some_and(|seen| seen.elapsed() >= READ);
                // Keys that are held down repeat. Only a pause makes the next
                // request a new one.
                *seen = seen.map(|_| Instant::now());
                if read {
                    self.shell.closing = Some(Closing::Sure);
                }
                !read
            }
            None => {
                let ends = !self.ends_with_window().is_empty();
                if ends {
                    self.uncover(ctx);
                    self.shell.closing = Some(Closing::Asked(None));
                }
                ends
            }
        }
    }

    /// The window stays, and with it a form that has words nobody saved yet.
    pub(crate) fn stay_open(&mut self) {
        if self.shell.closing.take().is_some() {
            self.shell.dialog = self.shelf.form_dialog();
        }
    }

    /// Put away what floats above the page, so a question can be answered.
    fn uncover(&mut self, ctx: &egui::Context) {
        self.end_tour(ctx, false);
        self.shell.jump = None;
        if self.shell.dialog.take().is_some() && self.shelf.in_form() {
            // The manual over the form keeps the field in mind until the field
            // has the cursor again.
            let book = &mut self.shell.book;
            let covered = book.over && (book.is_open() || book.focus.is_some());
            let field = match covered {
                true => book.focus.take(),
                false => ctx.memory(|m| m.focused()),
            };
            self.shell.behind = Some(field);
        }
        self.picker = None;
        // The manual too, if it explained one of these.
        if self.shell.book.over {
            self.close_book(ctx);
        }
    }

    fn tick(&mut self, ctx: &egui::Context) {
        let loaded = self.connections.poll(ctx);
        if loaded.contains(&self.editor.provider) {
            // A permission was given for the key that was there.
            self.editor.clear_permissions();
        }
        self.market_poll(ctx);
        self.desk_poll(ctx);
        self.keep_up(ctx);
        // A close request wins a race against a newly due paid run.
        let requested = ctx.input(|i| i.viewport().close_requested());
        if requested {
            if self.close_waits(ctx) {
                // The window stays, and with it a schedule. No run starts in
                // the moment of the question, which has to be seen.
                for command in [
                    egui::ViewportCommand::CancelClose,
                    egui::ViewportCommand::Minimized(false),
                    egui::ViewportCommand::Focus,
                ] {
                    ctx.send_viewport_cmd(command);
                }
                return;
            }
            // One yes is for everything that the question named.
            if self.job.is_some() && self.shell.closing != Some(Closing::Now) {
                // The answers that arrived are saved first, and the window
                // waits for that.
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                let _ = self.perform(Action::Stop);
                self.timer = None;
                self.shell.closing = Some(Closing::Sure);
            } else {
                self.timer = None;
                self.connections.finish();
            }
        }
        if let Err(e) = self.poll(ctx) {
            self.fail(&*e);
            // Nobody would see it in a window that closes.
            self.stay_open();
        }
        if !requested && self.job.is_none() && self.shell.closing == Some(Closing::Sure) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    /// What is typed before the file dialog has its cursor belongs to the name
    /// of the file.
    fn type_ahead(&mut self, ctx: &egui::Context) {
        let Some((left, mut early)) = self.early.take() else {
            return;
        };
        if self.picker.is_none() {
            return;
        }
        let ready = ctx.text_edit_focused() || left == 0;
        ctx.input_mut(|i| {
            if ready {
                early.append(&mut i.events);
                i.events = early;
            } else {
                let typed = |event: &mut egui::Event| matches!(event, egui::Event::Text(_));
                early.extend(i.events.extract_if(.., typed));
                self.early = Some((left - 1, early));
            }
        });
    }

    fn frame(&mut self, ui: &mut egui::Ui) {
        let previous_page = self.page;
        if !ui.ctx().text_edit_focused() && !runs_on(ui.ctx()) {
            // A button counts every repeat of a key that is held as one more
            // click, which opens and closes a panel until the key is let go.
            let held = |event: &egui::Event| {
                matches!(
                    event,
                    egui::Event::Key {
                        key: egui::Key::Enter | egui::Key::Space,
                        repeat: true,
                        ..
                    }
                )
            };
            ui.ctx()
                .input_mut(|i| i.events.retain(|event| !held(event)));
        }
        let choosing = self.picker.is_some();
        if choosing {
            // The file dialog owns the keyboard, not the page behind it.
            let window = self.file_dialog.get_window_id();
            let layer = egui::LayerId::new(egui::Order::Middle, window);
            ui.ctx().memory_mut(|m| m.set_modal_layer(layer));
        }
        self.type_ahead(ui.ctx());
        self.tab_goes_on(ui.ctx());
        if matches!(self.page.form(), Page::New | Page::Schedule) {
            let system = &self.editor.system;
            let held = self
                .free_of_keys(|key| key.check(system))
                .and_then(|()| Ok(keys::none_in([system.as_str()])?));
            self.editor.leak = held.err().map(|e| e.to_string());
        }
        self.display(ui);
        let ctx = ui.ctx();
        let choosing = self.picker.is_some();
        if let Some(action) = self.action.take() {
            let reviewing = matches!(action, Action::SubmitReview);
            if let Err(e) = self.perform(action) {
                self.editor.clear_permissions();
                if reviewing && let Some(form) = &mut self.review {
                    form.error = Some(sentence(&e.to_string()));
                } else {
                    self.fail(&*e);
                }
            }
        }
        if self.picker.is_some() {
            // The key that pressed the button must not press the one of the
            // file dialog too, which would save without asking. Somebody can
            // still hold it, with Ctrl or without.
            let still = |event: &egui::Event| match event {
                egui::Event::Key {
                    key: egui::Key::Enter,
                    pressed: true,
                    repeat,
                    ..
                } => !choosing || *repeat,
                _ => false,
            };
            ctx.input_mut(|i| i.events.retain(|event| !still(event)));
            if choosing && ctx.input(|i| i.events.iter().any(used)) {
                self.untouched = false;
            }
            let room = ctx.content_rect().size();
            self.file_dialog.config_mut().default_size = egui::vec2(room.x - 120., room.y - 120.)
                .clamp([720., 460.].into(), [920., 580.].into());
            // The dialog spends an Escape on leaving the control in use. Only
            // a text field needs that, and only once something was typed.
            let escape = ctx.input(|i| i.key_pressed(egui::Key::Escape));
            let left = self.on_button || self.untouched;
            let listed = egui::Popup::is_any_open(ctx);
            let closes = escape && left && !listed;
            if escape && listed {
                // It closes the list and not the dialog around it.
                egui::Popup::close_all(ctx);
                ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
            }
            // egui keeps everything below a modal window out of reach for one
            // more frame. The field of the file dialog that asks for the
            // cursor in that time does not get it.
            let window = self.file_dialog.get_window_id();
            let layer = egui::LayerId::new(egui::Order::Middle, window);
            let waits = ctx.memory(|m| {
                let top = m.top_modal_layer();
                top.is_some_and(|top| top != layer) && !m.areas().visible_last_frame(&layer)
            });
            if waits {
                ctx.request_repaint();
            } else if !closes {
                self.file_dialog.update(ctx);
                overlay::recolor_dialog(ctx, self.file_dialog.get_window_id());
            }
            let cancelled = matches!(
                self.file_dialog.state(),
                egui_file_dialog::DialogState::Cancelled
            );
            if (closes || cancelled)
                && let Some(Picker::Picture) = self.picker.take()
            {
                // Nothing was saved, so the picture is still being shared.
                self.shell.dialog = Some(overlay::Dialog::Share);
            }
            self.on_button = ctx.memory(|m| m.focused().is_some()) && !ctx.text_edit_focused();
        }
        if let Some(path) = self.file_dialog.take_picked()
            && let Some(picker) = self.picker.take()
            && let Err(e) = self.picked(picker, path)
        {
            self.fail(&*e);
        }
        if self.picker.is_none() {
            let book = &mut self.shell.book;
            book.back_from_dialog |= std::mem::take(&mut book.returns);
        }
        if let Some(path) = ctx.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_owned()))
        {
            self.end_tour(ctx, false);
            if let Err(e) = self.dropped(path) {
                self.fail(&*e);
            }
        }
        // Neither network nor sandbox permission carries over to another operation.
        if self.page != previous_page {
            // The example is read with its own baseline until it is left.
            if matches!(self.page, Page::Home | Page::Snapshots | Page::Library) {
                self.restore_draft();
            }
            self.editor.clear_permissions();
            self.connections.leave();
        }
        self.note_visit(ctx);
    }
}
