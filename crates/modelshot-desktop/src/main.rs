#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod answers;
mod capture;
mod charts;
mod diff;
mod editor;
mod icons;
mod library;
mod map;
mod overlay;
mod overview;
mod pages;
mod reader;
mod results;
mod shell;
mod stats;
mod style;
#[cfg(test)]
mod tests;
mod view;
mod widgets;

use charts::*;
use editor::Editor;
use eframe::egui;
use egui_file_dialog::FileDialog;
use modelshot_core::{
    analysis::{self, Comparison, Summary},
    study::{Mark, Model, Provider, Record, Review, Verdict, now_ms, write_new},
};
use modelshot_engine::{
    Capture, Permissions, manual, no_completions, report, require_new,
    schedule::{self, Schedule},
    storage::{Document, Entry, History, Home},
};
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
        let _ = writeln!(std::io::stderr(), "Modelshot desktop · {message}");
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::SUCCESS
}

fn launch() -> Result<()> {
    #[cfg(target_os = "linux")]
    {
        let wayland = ["WAYLAND_DISPLAY", "WAYLAND_SOCKET"]
            .iter()
            .any(|key| std::env::var_os(key).is_some_and(|s| !s.is_empty()));
        if !wayland && std::env::var_os("DISPLAY").is_none_or(|s| s.is_empty()) {
            return Err("A graphical session is required. Start this app from X11 or Wayland, or use the modelshot CLI.".into());
        }
        if xkbcommon_dl::xkbcommon_option().is_none()
            || (!wayland && xkbcommon_dl::x11::xkbcommon_x11_option().is_none())
        {
            return Err("Missing Linux keyboard libraries. On Debian or Ubuntu install libxkbcommon0 libxkbcommon-x11-0 libegl1 libgl1-mesa-dri. See docs/INSTALL.md.".into());
        }
    }
    let first = std::env::args_os().nth(1);
    match first.as_deref().and_then(std::ffi::OsStr::to_str) {
        Some("--help" | "-h") => {
            println!(
                "Modelshot, desktop application

Usage: modelshot-desktop [SNAPSHOT]

Opens the window, with a .modelshot file when one is given. MODELSHOT_HOME names the data folder.

  -h, --help          Print this help
  -V, --version       Print the version
      --check-window  Paint the window once, check it and close"
            );
            return Ok(());
        }
        Some("--version" | "-V") => {
            println!("modelshot-desktop {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        _ => {}
    }
    let check_window = first.as_deref() == Some(std::ffi::OsStr::new("--check-window"));
    let startup = first.filter(|_| !check_window).map(PathBuf::from);
    let (sender, outcome) = mpsc::channel();
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/modelshot.png"))?;
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_icon(icon)
            .with_inner_size([1160., 815.])
            .with_min_inner_size([880., 600.]),
        ..Default::default()
    };
    let home = Home::discover()?;
    eframe::run_native(
        "Modelshot",
        options,
        Box::new(move |cc| {
            #[cfg(windows)]
            if check_window {
                use std::io::Write;
                let state = cc
                    .wgpu_render_state
                    .as_ref()
                    .ok_or("Missing Windows renderer")?;
                let info = state.adapter.get_info();
                if info.backend != wgpu::Backend::Dx12 {
                    return Err("The Windows desktop requires Direct3D 12.".into());
                }
                let _ = writeln!(
                    std::io::stdout(),
                    "Modelshot window check: Direct3D 12 ({:?})",
                    info.device_type
                );
            }
            install(&cc.egui_ctx);
            if check_window {
                // The check below expects a light page beside a tinted sidebar.
                cc.egui_ctx.set_theme(egui::Theme::Light);
            }
            let mut app = App::from_home(home, startup).map_err(|e| e.to_string())?;
            app.window_check = check_window.then_some(sender);
            Ok(Box::new(app))
        }),
    )?;
    if check_window && outcome.try_recv() != Ok(true) {
        return Err("The renderer did not draw the navigation bar and main panel.".into());
    }
    Ok(())
}

// The first rendered frame must contain the tinted navigation sidebar beside
// a lighter work area. Compare the two medians on one empty row, with loose
// thresholds so the check also works on scaled and color-managed displays.
fn window_visible(frame: &egui::ColorImage) -> bool {
    let [width, height] = frame.resolution();
    if width < 200 || height < 150 {
        return false;
    }
    let row = &frame.pixels()[(height * 3 / 4) * width..][..width];
    let median = |pixels: &[egui::Color32]| {
        let mut levels = pixels
            .iter()
            .map(|p| u32::from(p.r()) + u32::from(p.g()) + u32::from(p.b()))
            .collect::<Vec<_>>();
        levels.sort_unstable();
        levels[levels.len() / 2]
    };
    let sidebar = median(&row[2..(width / 20).clamp(8, 40)]);
    let work = median(&row[width / 2..]);
    sidebar > 3 * 150 && work > 3 * 200 && work >= sidebar + 3 * 4
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
enum Page {
    Snapshots,
    New,
    Library,
    Inspect,
    Compare,
    Schedule,
    Confirm { schedule: bool },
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
                sentence(&e.to_string())
            } else {
                "There is no such file. If the list still shows it, choose Rebuild index in Tools."
                    .into()
            };
            format!("Could not open {}. {why}", name.to_string_lossy())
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
    CompareWith(PathBuf),
    Pin(PathBuf),
    Unpin,
    Dialog(Picker),
    SaveDefaults,
    ResetDefaults,
    Refresh,
    Recover(PathBuf),
    Demo,
    Capture,
    Arm,
    Stop,
    Recheck,
    Regrade,
    SubmitReview,
    PrepareReview(String, u8),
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
}

struct ReviewForm {
    task: String,
    attempt: u8,
    name: String,
    rules: Vec<String>,
    marks: Vec<Mark>,
    error: Option<String>,
}

impl ReviewForm {
    /// Whether closing it would lose something the reviewer entered.
    fn written(&self) -> bool {
        let marked = |mark: &Mark| mark.pass || !mark.evidence.is_empty();
        !self.name.is_empty() || self.marks.iter().any(marked)
    }
}

struct Timer {
    clock: Schedule,
    key: Option<modelshot_engine::SessionKey>,
    model: Model,
    permissions: Permissions,
    previous: Arc<Opened>,
}

struct Job {
    events: mpsc::Receiver<Event>,
    cancel: Arc<AtomicBool>,
    provider: Provider,
    scheduled: bool,
    progress: usize,
    total: usize,
    base: Option<Arc<Opened>>,
}
impl Job {
    /// Whether the reader asked to stop. The request being answered may still
    /// finish, so the run ends a moment later.
    fn stopping(&self) -> bool {
        self.cancel.load(Ordering::Acquire)
    }
}
enum Event {
    Progress(usize, usize),
    Done(std::result::Result<PathBuf, String>),
}

struct App {
    window_check: Option<mpsc::Sender<bool>>,
    home: Home,
    history: History,
    editor: Editor,
    // Preserve the user's independent new-snapshot form during a recheck.
    draft: Option<Editor>,
    /// The baseline before a recheck was opened, which may be none. It comes
    /// back when the form is left without a run.
    replaced: Option<Option<Arc<Opened>>>,
    library: library::Library,
    preferences_issue: bool,
    page: Page,
    current: Option<Arc<Opened>>,
    baseline: Option<Arc<Opened>>,
    comparison: Option<Comparison>,
    status: Option<(String, bool)>,
    job: Option<Job>,
    timer: Option<Timer>,
    /// How the last schedule ended, and whether that was a failure.
    schedule_end: Option<(String, bool)>,
    file_dialog: FileDialog,
    picker: Option<Picker>,
    action: Option<Action>,
    search: String,
    filter: String,
    reading: results::Reading,
    shell: shell::Shell,
    redact: bool,
    include_history: bool,
    every: String,
    count: u32,
    start_now: bool,
    review: Option<ReviewForm>,
}

impl App {
    fn from_home(home: Home, startup: Option<PathBuf>) -> Result<Self> {
        home.init()?;
        let prefs = home.settings();
        let preferences_issue = prefs.is_err();
        let editor = Editor::from(prefs.unwrap_or_default());
        let history = home.history(false)?;
        let mut app = Self {
            window_check: None,
            home,
            history,
            editor,
            draft: None,
            replaced: None,
            library: Default::default(),
            preferences_issue,
            page: Page::Snapshots,
            current: None,
            baseline: None,
            comparison: None,
            status: None,
            job: None,
            timer: None,
            schedule_end: None,
            file_dialog: FileDialog::new(),
            picker: None,
            action: None,
            search: String::new(),
            filter: String::new(),
            reading: Default::default(),
            shell: Default::default(),
            redact: false,
            include_history: false,
            every: "24h".into(),
            count: 7,
            start_now: false,
            review: None,
        };
        // Only a verified ID in this personal history may be restored.
        // Leave the editor, execution permission and remote consent alone.
        if let Some(id) = app.home.pinned_id() {
            if let Some(entry) = app.history.entries.iter().find(|e| e.id == id)
                && let Ok(opened) = Opened::load(entry.path.clone())
                && opened.entry.id == id
            {
                app.baseline = Some(Arc::new(opened));
            } else {
                // Told once. There is nothing left to unpin by hand.
                let _ = app.home.pin(None);
                app.status = Some((
                    "The pinned snapshot is missing or changed, so nothing is pinned now. Choose a baseline in Snapshots."
                        .into(),
                    true,
                ));
            }
        }
        if let Some(path) = startup {
            let pin = app.status.take();
            match app.perform(Action::Open(path)) {
                Err(error) => app.fail(&*error),
                // The file is open, and the missing pin still has to be read.
                Ok(()) => app.status = app.status.take().or(pin),
            }
        }
        Ok(app)
    }

    /// Say what went wrong, as a sentence above the page.
    fn fail(&mut self, error: &dyn std::error::Error) {
        self.status = Some((sentence(&error.to_string()), true));
    }

    fn edit_recheck(&mut self, base: &Record) {
        if self.draft.is_none() {
            self.editor.clear_permissions();
            self.editor.temporary = Default::default();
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
            self.editor = editor;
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
        self.review = None;
        self.filter.clear();
        let width = self.reading.list_width;
        self.reading = Default::default();
        self.reading.list_width = width;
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
            return Err("A run is already in progress.".into());
        }
        if capture.model.provider.remote() && !permissions.allow_remote {
            return Err("Enable provider access explicitly for this run.".into());
        }
        let key = if scheduled {
            self.timer.as_ref().and_then(|t| t.key.clone())
        } else {
            let key = self.editor.key()?;
            self.editor.temporary = Default::default();
            key
        };
        let (sender, events) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        let home = self.home.clone();
        let total = capture.plan.requests();
        self.job = Some(Job {
            events,
            cancel,
            provider: capture.model.provider,
            scheduled,
            progress: 0,
            total,
            base,
        });
        if !scheduled {
            self.editor.clear_permissions();
            self.status = None;
        }
        std::thread::spawn(move || {
            let result = capture
                .save_with_key(
                    &home,
                    None,
                    permissions,
                    |i, n, _| {
                        let _ = sender.send(Event::Progress(i, n));
                    },
                    || flag.load(Ordering::Acquire),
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
                    }
                    Ok(Event::Done(result)) => break Some(result),
                    Err(mpsc::TryRecvError::Disconnected) => {
                        break Some(Err("Worker disconnected.".into()));
                    }
                    Err(mpsc::TryRecvError::Empty) => break None,
                }
            };
            if let Some(result) = finished
                && let Some(job) = self.job.take()
            {
                let scheduled = job.scheduled;
                if let Err(e) = self.finish(job, result) {
                    // A run started by hand fails alone. The schedule goes on.
                    if scheduled {
                        let why = format!("The schedule stopped. {}", sentence(&e.to_string()));
                        self.end_schedule(why, true);
                        return Ok(());
                    }
                    return Err(e);
                }
            }
        }
        if let Err(e) = self.start_due(ctx) {
            let why = format!("The schedule stopped. {}", sentence(&e.to_string()));
            self.end_schedule(why, true);
        }
        Ok(())
    }

    /// The reason stays on the Schedule page until the next one starts,
    /// because the message above the page goes with the next step.
    fn end_schedule(&mut self, why: String, failed: bool) {
        self.timer = None;
        // Its own page already says it. Said twice it reads as two problems.
        if self.page != Page::Schedule {
            self.status = Some((why.clone(), failed));
        }
        self.schedule_end = Some((why, failed));
    }

    /// Take in the snapshot of a run that ended, stopped or not.
    fn finish(&mut self, job: Job, result: std::result::Result<PathBuf, String>) -> Result<()> {
        let stopped = job.stopping();
        if stopped {
            self.status = None;
        }
        let path = match result {
            Ok(path) => path,
            Err(why) => return Err(self.unsaved_run(&job, &why)),
        };
        let opened = Arc::new(Opened::load(path)?);
        self.history = self.home.history(false)?;
        let failed = opened.study().is_some_and(no_completions);
        if job.scheduled {
            // Advance the watch's private parent only. A scheduled
            // capture must not steal focus or change an open review.
            if let Some(timer) = self.timer.as_mut()
                && let Some(summary) = &opened.summary
            {
                timer.clock.finish(Instant::now(), &summary.operations);
                timer.previous = opened.clone();
                let runs = timer.clock.count();
                match timer.clock.stop_reason() {
                    Some(schedule::COMPLETE) => {
                        let text = if runs == 1 {
                            "The schedule is complete. Its run is saved in Snapshots.".into()
                        } else {
                            format!(
                                "The schedule is complete. Its {runs} runs are saved in Snapshots."
                            )
                        };
                        self.end_schedule(text, false);
                    }
                    Some(why) => {
                        self.end_schedule(format!("The schedule stopped. {why}"), true);
                    }
                    None => {}
                }
            }
        } else {
            let recheck = job.base.is_some();
            let mut pinned = Ok(());
            if let Some(base) = job.base {
                // It served as the baseline, so it is remembered like one. The
                // example and outside files leave the saved pin alone.
                if self.in_history(&base.entry.id) {
                    pinned = self.home.pin(Some(&base.entry.id));
                }
                self.baseline = Some(base);
                self.replaced = None;
            }
            self.set_current(opened.clone());
            if recheck && self.comparison.is_some() && !failed {
                self.page = Page::Compare;
            }
            pinned?;
        }
        if stopped {
            let text = if failed {
                "Stopped before an answer arrived. The snapshot lists every question as unanswered."
            } else {
                "Stopped. The answers that arrived are saved in this snapshot."
            };
            self.status = Some((text.into(), false));
        } else if let Some(why) = opened.study().and_then(modelshot_engine::failure) {
            let text = format!("{why} The evidence is saved in Snapshots.");
            if job.scheduled && self.timer.is_none() {
                self.end_schedule(format!("The schedule stopped. {text}"), true);
            } else {
                self.status = Some((text, true));
            }
        }
        Ok(())
    }

    /// A run that ended without a snapshot. Answers that already arrived are
    /// in its checkpoint, and that is where the reader is taken.
    fn unsaved_run(&mut self, job: &Job, why: &str) -> Box<dyn std::error::Error> {
        let known = std::mem::take(&mut self.history.pending);
        if let Ok(history) = self.home.history(false) {
            self.history = history;
        }
        if self.history.pending.iter().all(|file| known.contains(file)) {
            return why.into();
        }
        if !job.scheduled {
            self.navigate(Page::Snapshots);
        }
        format!(
            "{} The run was not saved as a snapshot, but the answers that arrived are kept. Solve the problem and choose Recover offline in Snapshots.",
            sentence(why)
        )
        .into()
    }

    /// Begin the next run of the schedule when its time has come.
    fn start_due(&mut self, ctx: &egui::Context) -> Result<()> {
        if self.job.is_none()
            && let Some(timer) = &mut self.timer
        {
            let now = Instant::now();
            ctx.request_repaint_after(Duration::from_secs(1));
            if timer.clock.start(now) {
                let last = timer.previous.study().ok_or("Select a v2 baseline.")?;
                let mut model = timer.model.clone();
                model.stop_at_usd = timer.clock.remaining();
                let job = Capture {
                    model,
                    plan: last.run().plan.recheck(now_ms()?)?,
                    parent_id: Some(last.id().into()),
                    answers: None,
                };
                let permissions = timer.permissions;
                self.start(job, permissions, None, true)?;
            }
        }
        Ok(())
    }

    fn show_dialog(&mut self, picker: Picker) -> Result<()> {
        let destination = if matches!(picker, Picker::Open | Picker::Pin) {
            self.home.snapshots()
        } else {
            self.home.exports()?
        };
        self.picker = Some(picker);
        let title = match picker {
            Picker::Open => "Open snapshot",
            Picker::Pin => "Choose baseline snapshot",
            Picker::Export => "Export report",
            Picker::SelectPack => "Choose benchmark pack",
            Picker::ImportPack => "Import benchmark pack",
            Picker::ExportPack => "Export benchmark pack",
            Picker::Prepare => "Save answer sheet",
            Picker::Import => "Import answer sheet",
        };
        // Presentation only: a named dialog in the middle of the window.
        self.file_dialog = FileDialog::new()
            .title(title)
            .anchor(egui::Align2::CENTER_CENTER, [0., 0.])
            .modal_overlay_color(LIGHT.backdrop)
            .initial_directory(destination)
            .allow_file_overwrite(false);
        match picker {
            Picker::Export | Picker::ExportPack | Picker::Prepare => {
                self.file_dialog =
                    std::mem::take(&mut self.file_dialog).default_file_name(match picker {
                        Picker::Export => "modelshot.html",
                        Picker::ExportPack => "benchmark.modelshot-pack",
                        _ => "answers.json",
                    });
                self.file_dialog.save_file();
            }
            _ => self.file_dialog.pick_file(),
        }
        Ok(())
    }

    fn picked(&mut self, picker: Picker, path: PathBuf) -> Result<()> {
        match picker {
            Picker::Open => {
                self.perform(if self.page == Page::Compare {
                    Action::CompareWith(path)
                } else {
                    Action::Open(path)
                })?;
            }
            Picker::Pin => self.perform(Action::Pin(path))?,
            Picker::ImportPack => {
                let pack = modelshot_engine::load_pack(&path)?;
                self.guard_pack(&pack)?;
                self.library.review = Some(pack);
                self.page = Page::Library;
            }
            Picker::ExportPack => {
                let pack = self
                    .library
                    .review
                    .as_ref()
                    .ok_or("Preview the pack before exporting.")?;
                self.guard_pack(pack)?;
                modelshot_engine::storage::save_pack(&path, pack)?;
                self.status = Some((format!("Saved benchmark to {}", path.display()), false));
            }
            Picker::SelectPack => {
                self.editor.select_pack(path)?;
            }
            Picker::Export => {
                require_new(&path)?;
                let current = self.current.as_ref().ok_or("Open a snapshot.")?;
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
                write_new(&path, &data).map_err(|e| match e {
                    modelshot_core::study::Error::Io(err)
                        if err.kind() == std::io::ErrorKind::AlreadyExists =>
                    {
                        "Report already exists. Choose a different filename.".to_string()
                    }
                    modelshot_core::study::Error::Io(err) => {
                        format!("Could not save report {path:?}. {err}")
                    }
                    _ => "Could not write this report.".into(),
                })?;
                self.status = Some((format!("Saved report to {}", path.display()), false));
            }
            Picker::Prepare => {
                let (plan, parent) = self
                    .editor
                    .plan(self.baseline.as_deref().and_then(Opened::study))?;
                let note = self.editor.seed_note(&plan);
                manual::prepare(&path, plan, parent)?;
                self.editor.renew();
                self.status = Some((
                    format!(
                        "Answer sheet saved. Keep the .private.json companion local and share only individual prompts. {note}"
                    ),
                    false,
                ));
            }
            Picker::Import => {
                let job = manual::import(&path, self.editor.model()?)?;
                let base = self
                    .baseline
                    .clone()
                    .filter(|b| Some(&b.entry.id) == job.parent_id.as_ref());
                self.start(job, self.permissions(), base, false)?;
            }
        }
        Ok(())
    }

    /// Open a file that was dropped on the window. What is being written or
    /// answered on screen stays, so the file waits for its end.
    fn dropped(&mut self, path: PathBuf) -> Result<()> {
        if self.job.as_ref().is_some_and(|job| !job.scheduled) {
            return Err("Wait for the end of this run, then drop the file again.".into());
        }
        if let Some(form) = &mut self.review {
            form.error = Some("Save or cancel this review, then drop the file again.".into());
            return Ok(());
        }
        if self.picker.is_some() {
            return Ok(());
        }
        if path.extension().is_some_and(|e| e == "modelshot-pack") {
            return self.picked(Picker::ImportPack, path);
        }
        self.perform(Action::Open(path))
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
            Action::CompareWith(path) => {
                self.set_current(Arc::new(Opened::load(path)?));
                self.page = Page::Compare;
            }
            Action::Pin(path) => {
                let old = Arc::new(Opened::load(path)?);
                let in_history = self.in_history(&old.entry.id);
                self.home.pin(in_history.then_some(old.entry.id.as_str()))?;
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
                self.update_comparison();
                let kept = if in_history {
                    "Baseline pinned. Open another run to compare or start a recheck."
                } else {
                    "Pinned for this session. Only personal snapshot pins are restored on restart."
                };
                let message = match (partial, in_history) {
                    (false, _) => kept.to_owned(),
                    (true, true) => {
                        "PARTIAL baseline pinned. Missing answers may bias comparisons.".into()
                    }
                    (true, false) => {
                        format!("PARTIAL baseline. Missing answers may bias comparisons. {kept}")
                    }
                };
                self.status = Some((message, partial));
            }
            Action::Unpin => {
                self.home.pin(None)?;
                self.baseline = None;
                self.replaced = None;
                self.editor.paired = false;
                self.editor.clear_permissions();
                self.update_comparison();
            }
            Action::Dialog(p) => self.show_dialog(p)?,
            Action::SaveDefaults => {
                if self.editor.name.trim().is_empty() {
                    return Err("Enter a model name before saving these defaults.".into());
                }
                if let Some(key) = self.editor.key()? {
                    key.check(&self.editor.prefs())?;
                }
                self.home.save_settings(&self.editor.prefs())?;
                self.status=Some(("Saved model, endpoint, preset, extra tasks, repetitions and token cap. Permissions are never saved.".into(),false));
            }
            Action::ResetDefaults => {
                let backup = self.home.reset_settings()?;
                self.restore_draft();
                self.editor = Editor::from(self.home.settings()?);
                if matches!(self.page, Page::Confirm { .. }) {
                    self.page = Page::New;
                }
                self.preferences_issue = false;
                let message = match backup {
                    Some(path) => format!(
                        "Restored offline defaults. Previous settings saved at {}",
                        path.display()
                    ),
                    None => "Restored offline defaults.".into(),
                };
                self.status = Some((message, false));
            }
            Action::Refresh => {
                self.history = self.home.history(true)?;
                let done = if self.history.cache_available {
                    "Re-read snapshot files and rebuilt history."
                } else {
                    "Re-read snapshot files. The index could not be written, so they are read every time."
                };
                self.status = Some((done.into(), false));
            }
            Action::Recover(file) => {
                let recovered = self.home.recover_and_archive(&file);
                self.history = self.home.history(false)?;
                let (saved, archive) = match recovered {
                    // Another window saved or recovered it in the meantime.
                    Err(_) if !file.exists() => {
                        self.status = Some((
                            "This run is no longer waiting. It ended or was recovered in another window, and the list is up to date now.".into(),
                            false,
                        ));
                        return Ok(());
                    }
                    other => other?,
                };
                self.set_current(Arc::new(Opened::load(saved)?));
                self.status = Some((
                    format!(
                        "Recovered offline. Checkpoint archived at {}. Interrupted requests may incur charges.",
                        archive.display()
                    ),
                    false,
                ));
            }
            Action::Demo => {
                let (first, last) = modelshot_engine::example(42)?;
                let dir = self.home.0.join("examples").join(format!(
                    "{}-{}",
                    first.run().created_ms,
                    std::process::id()
                ));
                modelshot_engine::storage::new_private_directory(&dir)?;
                let a = self
                    .home
                    .save(&first, Some(&dir.join("baseline.modelshot")))?;
                let b = self.home.save(&last, Some(&dir.join("latest.modelshot")))?;
                let example = Arc::new(Opened::load(a)?);
                self.set_current(Arc::new(Opened::load(b)?));
                // A pin of your own comes back when the example is left.
                if let Some(own) = self.baseline.replace(example) {
                    self.replaced = Some(Some(own));
                }
                self.update_comparison();
                self.editor.paired = false;
                self.editor.clear_permissions();
                self.page = Page::Compare;
            }
            Action::Recheck => {
                let base = self.current.clone().ok_or("Choose a snapshot.")?;
                let record = base.study().ok_or("Use a v2 record to recheck.")?;
                self.edit_recheck(record);
                // It is the baseline of this form. Only the run makes it the
                // baseline of the application.
                let before = self.baseline.replace(base);
                self.replaced.get_or_insert(before);
                self.page = Page::New;
                self.update_comparison();
            }
            Action::Capture => {
                if self.job.is_some() {
                    return Err("A run is already in progress.".into());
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
                self.editor.renew();
                if !note.is_empty() {
                    self.status = Some((note, false));
                }
            }
            Action::Arm => {
                let previous = self.baseline.clone().ok_or("Pin a baseline to schedule.")?;
                let base = previous.study().ok_or("Select a v2 baseline.")?;
                let model = self.editor.model()?;
                if model.provider.remote() && !self.editor.consent {
                    return Err("A paid schedule requires your explicit permission.".into());
                }
                if model.provider == Provider::Mock && !base.run().simulated
                    || model.provider != Provider::Mock && base.run().simulated
                {
                    return Err(
                        "Choose a baseline and provider of the same simulation type.".into(),
                    );
                }
                modelshot_engine::estimate(&model, &base.run().plan)?;
                let clock = Schedule::new(
                    Instant::now(),
                    schedule::interval(&self.every)?,
                    Some(self.count),
                    &model,
                    self.start_now,
                )?;
                self.schedule_end = None;
                self.timer = Some(Timer {
                    key: self.editor.key()?,
                    clock,
                    model,
                    previous,
                    permissions: self.permissions(),
                });
                self.editor.temporary = Default::default();
                self.editor.clear_permissions();
                self.page = Page::Schedule;
            }
            Action::Stop => {
                // Stopping a run made by hand leaves an active schedule alone.
                if self.job.as_ref().is_none_or(|job| job.scheduled) {
                    self.timer = None;
                    self.schedule_end = None;
                    self.status = Some(("Schedule stopped.".into(), false));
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
                    .ok_or("Select a v2 record.")?;
                let record = source.regrade()?;
                if record.run().observations == source.run().observations {
                    self.status = Some((
                        "Offline regrade verified every recorded score. No changes to save.".into(),
                        false,
                    ));
                } else {
                    let path = self.home.save(&record, None)?;
                    self.history = self.home.history(false)?;
                    self.set_current(Arc::new(Opened::load(path)?));
                }
            }
            Action::PrepareReview(task, attempt) => {
                let record = self
                    .current
                    .as_deref()
                    .and_then(Opened::study)
                    .ok_or("Select a v2 record.")?;
                let (t, _) = record.run().find(&task, attempt)?;
                let rules = modelshot_core::study::review_criteria(t);
                self.review = Some(ReviewForm {
                    task,
                    attempt,
                    name: String::new(),
                    marks: vec![
                        Mark {
                            pass: false,
                            evidence: String::new()
                        };
                        rules.len()
                    ],
                    rules,
                    error: None,
                });
            }
            Action::SubmitReview => {
                let form = self.review.as_ref().ok_or("Choose an answer first.")?;
                if form.name.trim().is_empty() || form.name.len() > 256 {
                    return Err("Enter a reviewer name (up to 256 bytes).".into());
                }
                if let Some(index) = form
                    .marks
                    .iter()
                    .position(|m| m.evidence.trim().is_empty() || m.evidence.len() > 2048)
                {
                    return Err(format!(
                        "Add evidence to criterion {} (up to 2048 bytes).",
                        index + 1
                    )
                    .into());
                }
                let record = self
                    .current
                    .as_deref()
                    .and_then(Opened::study)
                    .ok_or("Select a v2 record.")?;
                let review = Review {
                    reviewer: form.name.clone(),
                    recorded_ms: now_ms()?,
                    verdict: Verdict {
                        marks: form.marks.clone(),
                    },
                    judge: None,
                };
                let updated = record.review(&form.task, form.attempt, review)?;
                let answer = (form.task.clone(), form.attempt);
                let path = self.home.save(&updated, None)?;
                self.history = self.home.history(false)?;
                self.resume(Arc::new(Opened::load(path)?), answer);
                self.status = Some((
                    "Review saved in a new snapshot. The earlier one stays as it was.".into(),
                    false,
                ));
            }
        }
        Ok(())
    }
}

impl eframe::App for App {
    // Poll in logic so a minimized window can still finish a capture or
    // service an explicitly armed foreground timer without painting a frame.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.tick(ctx);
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
    fn tick(&mut self, ctx: &egui::Context) {
        let closing = ctx.input(|i| i.viewport().close_requested());
        if closing && self.job.is_none() && !self.shell.leaving && !self.unsaved().is_empty() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.shell.jump = None;
            self.shell.dialog = Some(overlay::Dialog::Leave);
        } else if closing {
            // A close request wins a race against a newly due paid run.
            self.timer = None;
            if self.job.is_some() {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                let _ = self.perform(Action::Stop);
            }
        }
        if let Err(e) = self.poll(ctx) {
            self.fail(&*e);
        }
    }

    /// Work on screen that no file holds yet, in words.
    fn unsaved(&self) -> Vec<&'static str> {
        let mut work = Vec::new();
        if self.library.unsaved() {
            work.push("Your benchmark draft was not added to the library.");
        }
        if self.review.as_ref().is_some_and(ReviewForm::written) {
            work.push("The review you are writing was not saved.");
        }
        work
    }

    fn frame(&mut self, ui: &mut egui::Ui) {
        let previous_page = self.page;
        if self.picker.is_some() {
            // The file dialog owns the keyboard, not the page behind it.
            let window = self.file_dialog.get_window_id();
            let layer = egui::LayerId::new(egui::Order::Middle, window);
            ui.ctx().memory_mut(|m| m.set_modal_layer(layer));
        }
        self.display(ui);
        let ctx = ui.ctx();
        if let Some(action) = self.action.take() {
            let reviewing = matches!(action, Action::SubmitReview);
            if let Err(e) = self.perform(action) {
                self.editor.clear_permissions();
                if reviewing && let Some(form) = &mut self.review {
                    form.error = Some(e.to_string());
                } else {
                    self.fail(&*e);
                }
            }
        }
        if self.picker.is_some() {
            let room = ctx.content_rect().size();
            self.file_dialog.config_mut().default_size = egui::vec2(room.x - 120., room.y - 120.)
                .clamp([720., 460.].into(), [920., 580.].into());
            self.file_dialog.update(ctx);
            overlay::recolor_dialog(ctx, self.file_dialog.get_window_id());
            if matches!(
                self.file_dialog.state(),
                egui_file_dialog::DialogState::Cancelled
            ) {
                self.picker = None;
            }
        }
        if let Some(path) = self.file_dialog.take_picked()
            && let Some(picker) = self.picker.take()
            && let Err(e) = self.picked(picker, path)
        {
            self.fail(&*e);
        }
        if let Some(path) = ctx.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_owned()))
            && let Err(e) = self.dropped(path)
        {
            self.fail(&*e);
        }
        // Neither network nor sandbox permission carries over to another operation.
        if self.page != previous_page {
            // The example is read with its own baseline until it is left.
            if matches!(self.page, Page::Snapshots | Page::Library) {
                self.restore_draft();
            }
            self.editor.clear_permissions();
            self.editor.temporary = Default::default();
        }
    }
}
