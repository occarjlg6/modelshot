#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod editor;
mod pages;
mod style;
#[cfg(test)]
mod tests;

use editor::Editor;
use eframe::egui;
use egui_file_dialog::FileDialog;
use modelshot_core::{
    analysis::{self, Comparison, Summary},
    bench::{Plan, Settings},
    study::{Mark, Model, Provider, Record, Review, Verdict, now_ms, write_new},
};
use modelshot_engine::{
    Capture, Permissions, manual, report,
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

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1160., 815.])
            .with_min_inner_size([880., 600.]),
        ..Default::default()
    };
    eframe::run_native(
        "Modelshot",
        options,
        Box::new(|cc| {
            install(&cc.egui_ctx);
            App::new()
                .map(|app| Box::new(app) as Box<dyn eframe::App>)
                .map_err(|e| e.to_string().into())
        }),
    )
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Page {
    Overview,
    New,
    History,
    Inspect,
    Compare,
    Schedule,
}
impl Page {
    fn title(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::New => "New snapshot",
            Self::History => "History",
            Self::Inspect => "Evidence",
            Self::Compare => "Compare",
            Self::Schedule => "Schedule",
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
        let document = Document::load(&path)?;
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
    Pin(PathBuf),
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
    Prepare,
    Import,
}

struct ReviewForm {
    task: String,
    attempt: u8,
    name: String,
    rules: Vec<String>,
    marks: Vec<Mark>,
}

struct Timer {
    clock: Schedule,
    model: Model,
    permissions: Permissions,
    previous: Arc<Opened>,
}

struct Job {
    events: mpsc::Receiver<Event>,
    cancel: Arc<AtomicBool>,
    scheduled: bool,
    progress: usize,
    total: usize,
    base: Option<Arc<Opened>>,
}
enum Event {
    Progress(usize, usize),
    Done(std::result::Result<PathBuf, String>),
}

struct App {
    home: Home,
    history: History,
    editor: Editor,
    preferences_issue: bool,
    page: Page,
    current: Option<Arc<Opened>>,
    baseline: Option<Arc<Opened>>,
    comparison: Option<Comparison>,
    status: Option<(String, bool)>,
    job: Option<Job>,
    timer: Option<Timer>,
    file_dialog: FileDialog,
    picker: Option<Picker>,
    action: Option<Action>,
    search: String,
    filter: String,
    failed_only: bool,
    redact: bool,
    include_history: bool,
    every: String,
    count: u32,
    start_now: bool,
    review: Option<ReviewForm>,
}

impl App {
    fn new() -> Result<Self> {
        Self::from_home(
            Home::discover()?,
            std::env::args_os().nth(1).map(PathBuf::from),
        )
    }

    fn from_home(home: Home, startup: Option<PathBuf>) -> Result<Self> {
        home.init()?;
        let prefs = home.settings();
        let preferences_issue = prefs.is_err();
        let editor = Editor::from(prefs.unwrap_or_default());
        let history = home.history(false)?;
        let mut app = Self {
            home,
            history,
            editor,
            preferences_issue,
            page: Page::Overview,
            current: None,
            baseline: None,
            comparison: None,
            status: None,
            job: None,
            timer: None,
            file_dialog: FileDialog::new(),
            picker: None,
            action: None,
            search: String::new(),
            filter: String::new(),
            failed_only: false,
            redact: false,
            include_history: false,
            every: "24h".into(),
            count: 7,
            start_now: false,
            review: None,
        };
        if let Some(path) = startup
            && let Err(error) = app.perform(Action::Open(path))
        {
            app.status = Some((error.to_string(), true));
        }
        Ok(app)
    }

    fn set_current(&mut self, opened: Arc<Opened>) {
        self.current = Some(opened);
        self.page = Page::Inspect;
        self.review = None;
        self.filter.clear();
        self.failed_only = false;
        self.update_comparison();
    }

    fn update_comparison(&mut self) {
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
        let (sender, events) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        let home = self.home.clone();
        let total = capture.plan.requests();
        self.job = Some(Job {
            events,
            cancel,
            scheduled,
            progress: 0,
            total,
            base,
        });
        self.editor.clear_permissions();
        self.status = None;
        std::thread::spawn(move || {
            let result = capture
                .save(
                    &home,
                    None,
                    permissions,
                    |i, n, _| {
                        let _ = sender.send(Event::Progress(i, n));
                    },
                    || flag.load(Ordering::Acquire),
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
            if let Some(result) = finished {
                let Some(job) = self.job.take() else {
                    return Ok(());
                };
                let opened = Arc::new(Opened::load(result?)?);
                if job.scheduled
                    && let Some(timer) = self.timer.as_mut()
                    && let Some(summary) = &opened.summary
                {
                    timer.clock.finish(Instant::now(), &summary.operations);
                    timer.previous = opened.clone();
                    if let Some(message) = timer.clock.stop_reason() {
                        self.status = Some((message.into(), false));
                        self.timer = None;
                    }
                }
                if let Some(base) = job.base {
                    self.baseline = Some(base);
                }
                self.set_current(opened);
                if self.comparison.is_some() {
                    self.page = Page::Compare;
                }
                self.history = self.home.history(false)?;
            }
        }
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
                let base = timer.previous.clone();
                let permissions = timer.permissions;
                self.start(job, permissions, Some(base), true)?;
            }
        }
        Ok(())
    }

    fn show_dialog(&mut self, picker: Picker) {
        self.picker = Some(picker);
        self.file_dialog = FileDialog::new().initial_directory(self.home.snapshots());
        match picker {
            Picker::Export | Picker::Prepare => {
                self.file_dialog =
                    std::mem::take(&mut self.file_dialog).default_file_name(match picker {
                        Picker::Export => "modelshot.html",
                        _ => "answers.json",
                    });
                self.file_dialog.save_file();
            }
            _ => self.file_dialog.pick_file(),
        }
    }

    fn picked(&mut self, picker: Picker, path: PathBuf) -> Result<()> {
        match picker {
            Picker::Open => {
                let comparing = self.page == Page::Compare;
                self.perform(Action::Open(path))?;
                if comparing {
                    self.page = Page::Compare;
                }
            }
            Picker::Pin => self.perform(Action::Pin(path))?,
            Picker::SelectPack => {
                self.editor.select_pack(path)?;
            }
            Picker::Export => {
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
                write_new(&path, &data)?;
                self.status = Some((format!("Saved report to {}", path.display()), false));
            }
            Picker::Prepare => {
                let (plan, parent) = self
                    .editor
                    .plan(self.baseline.as_deref().and_then(Opened::study))?;
                manual::prepare(&path, plan, parent)?;
                self.status=Some(("Answer sheet saved. Keep the .private.json companion local and share only individual prompts.".into(),false));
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
            Action::Pin(path) => {
                let old = Arc::new(Opened::load(path)?);
                if let Some(r) = old.study() {
                    self.editor.load_baseline(r);
                } else {
                    self.editor.paired = false;
                    self.editor.clear_permissions();
                }
                self.baseline = Some(old);
                self.update_comparison();
                self.status = Some((
                    "Baseline pinned. Open another run to compare or start a recheck.".into(),
                    false,
                ));
            }
            Action::Dialog(p) => self.show_dialog(p),
            Action::SaveDefaults => {
                self.home.save_settings(&self.editor.prefs())?;
                self.status=Some(("Saved provider, model, preset, repetitions and token cap. Permissions are never saved.".into(),false));
            }
            Action::ResetDefaults => {
                let backup = self.home.reset_settings()?;
                self.editor = Editor::from(self.home.settings()?);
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
                self.status = Some(("Re-read snapshot files and rebuilt history.".into(), false));
            }
            Action::Recover(file) => {
                let recovered = modelshot_engine::checkpoint::recover(&file)?;
                let saved = self.home.save(&recovered, None)?;
                self.history = self.home.history(false)?;
                self.set_current(Arc::new(Opened::load(saved)?));
                self.status = Some(("Recovered offline. The original checkpoint is unchanged. An interrupted request may have incurred a charge.".into(),false));
            }
            Action::Demo => {
                let first = Capture {
                    model: Model::new(Provider::Mock, "perfect".into()),
                    plan: Plan::new(Settings::default(), 42, 1)?,
                    parent_id: None,
                    answers: None,
                }
                .run(Permissions::default(), |_, _, _| {})?;
                let old = Arc::new(Opened::load(self.home.save(&first, None)?)?);
                let job = Capture {
                    model: Model::new(Provider::Mock, "regressed".into()),
                    plan: first.run().plan.recheck(43)?,
                    parent_id: Some(first.id().into()),
                    answers: None,
                };
                self.start(job, Permissions::default(), Some(old), false)?;
            }
            Action::Recheck => {
                let base = self.current.clone().ok_or("Choose a snapshot.")?;
                self.editor
                    .load_baseline(base.study().ok_or("Use a v2 record to recheck.")?);
                self.baseline = Some(base);
                self.page = Page::New;
                self.update_comparison();
            }
            Action::Capture => {
                let (plan, parent_id) = self
                    .editor
                    .plan(self.baseline.as_deref().and_then(Opened::study))?;
                let job = Capture {
                    model: self.editor.model()?,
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
                let clock = Schedule::new(
                    Instant::now(),
                    schedule::interval(&self.every)?,
                    Some(self.count),
                    &model,
                    self.start_now,
                )?;
                self.timer = Some(Timer {
                    clock,
                    model,
                    previous,
                    permissions: self.permissions(),
                });
                self.editor.clear_permissions();
            }
            Action::Stop => {
                if let Some(job) = &self.job {
                    job.cancel.store(true, Ordering::Release);
                }
                self.timer = None;
                self.status = Some((
                    "Stopped. An in-flight request may still complete.".into(),
                    false,
                ));
            }
            Action::Regrade => {
                let record = self
                    .current
                    .as_deref()
                    .and_then(Opened::study)
                    .ok_or("Select a v2 record.")?
                    .regrade()?;
                let path = self.home.save(&record, None)?;
                self.history = self.home.history(false)?;
                self.set_current(Arc::new(Opened::load(path)?));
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
                });
            }
            Action::SubmitReview => {
                let form = self.review.as_ref().ok_or("Choose an answer first.")?;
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
                let path = self.home.save(&updated, None)?;
                self.history = self.home.history(false)?;
                self.set_current(Arc::new(Opened::load(path)?));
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
    }
}

impl App {
    fn tick(&mut self, ctx: &egui::Context) {
        // A close request wins a race against a newly due paid run.
        if ctx.input(|i| i.viewport().close_requested()) {
            self.timer = None;
            if self.job.is_some() {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                let _ = self.perform(Action::Stop);
            }
        }
        if let Err(e) = self.poll(ctx) {
            self.timer = None;
            self.status = Some((e.to_string(), true));
        }
    }

    fn frame(&mut self, ui: &mut egui::Ui) {
        let previous_page = self.page;
        self.display(ui);
        let ctx = ui.ctx();
        if let Some(action) = self.action.take()
            && let Err(e) = self.perform(action)
        {
            self.status = Some((e.to_string(), true));
        }
        self.file_dialog.update(ctx);
        if let Some(path) = self.file_dialog.take_picked()
            && let Some(picker) = self.picker.take()
            && let Err(e) = self.picked(picker, path)
        {
            self.status = Some((e.to_string(), true));
        }
        if self.job.is_none()
            && let Some(path) =
                ctx.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_owned()))
            && let Err(e) = self.perform(Action::Open(path))
        {
            self.status = Some((e.to_string(), true));
        }
        // Neither network nor sandbox permission carries over to another operation.
        if self.page != previous_page {
            self.editor.clear_permissions();
        }
    }
}
