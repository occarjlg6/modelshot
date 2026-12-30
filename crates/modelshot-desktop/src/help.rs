//! Help beside every option. A page says which section of the manual explains
//! each part of it, and that is all a page has to do. From then on
//!
//! - the "?" beside a label shows the first sentence of the section, and a
//!   click opens the manual there,
//! - a click with Ctrl held (Command on a Mac) does the same anywhere on the
//!   option, its title or its control, and never activates what it lands on,
//! - holding Ctrl for a moment outlines everything that can be asked about,
//! - F1 opens the section for whatever the keyboard is on.
//!
//! `book` draws the manual itself.
use crate::icons;
use crate::style::*;
use crate::widgets::line;
use eframe::egui::{
    self, Align2, Context, CursorIcon, Event, Id, Key, LayerId, Order, PointerButton, Pos2,
    RawInput, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, vec2,
};
use modelshot_guide::{Manual, Place};
use modelshot_lang::t;

/// The sections that some part of the application leads to, each with the
/// address of its heading in `docs/MANUAL.md`. The tests check that all of
/// them exist, that all of them are on some screen, and that every control
/// belongs to one.
macro_rules! topics {
    ($($name:ident $address:literal,)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum Topic {
            $($name,)*
        }

        impl Topic {
            #[cfg(test)]
            pub const ALL: &'static [Self] = &[$(Self::$name,)*];

            pub fn address(self) -> &'static str {
                match self {
                    $(Self::$name => $address,)*
                }
            }
        }
    };
}

topics! {
    Window "interface-overview",
    Visits "back-and-forward",
    Search "search",
    Tour "guided-tour",
    FirstSteps "first-steps",
    Closing "closing-modelshot",
    Asking "contextual-help",

    Home "your-models",
    Menu "menu",
    Snapshots "all-checks",
    Welcome "quickstart",
    Delete "delete-a-model",
    OpenFile "open-a-check-file",
    ScoreHistory "score-history",
    Baseline "earlier-check",
    Tags "simulated-and-partial-tags",
    FileProblems "interrupted-damaged-and-duplicate-files",

    NewSnapshot "new-check",
    OwnQuestions "your-questions",
    Provider "provider",
    ApiKey "api-key",
    RememberKey "remember-a-key",
    Model "model-identifier",
    ModelList "model-list",
    SavedModels "saved-models",
    Profiles "settings-profiles",
    Simulated "simulated-responses",
    BenchmarkSize "question-set-size",
    ExtraTasks "extra-tasks",
    Difficulty "difficulty",
    Attempts "attempts-per-task",
    Seed "seed",
    ServerAddress "server-address",
    OutputCap "output-token-cap",
    Retries "retries",
    Timeout "timeout",
    Temperature "temperature",
    TopP "top-p",
    Effort "reasoning-effort",
    SystemPrompt "system-prompt",
    Advanced "advanced-settings",
    SaveDefaults "save-defaults",
    Questions "questions-in-a-check",
    Destination "data-sent-to-providers",
    CodeExecution "code-execution",
    ManualImport "manual-import",

    Review "review-requests",
    MaxRequests "max-requests",
    StopAtUsd "stop-after-reported-usd",
    RequestDetails "review-requests",
    Authorize "authorize-a-check",
    Running "check-progress",

    Recheck "check-again",
    Schedule "schedule",
    Interval "interval",
    Runs "number-of-checks",
    FirstRun "first-check",
    ActiveSchedule "active-schedule",

    Result "result",
    Results "statistics-and-details",
    Compare "compare-two-checks",
    ReplayScore "replay-score",
    FreshScore "fresh-score",
    Coverage "graded-coverage",
    WrongFormat "format-only-answers",
    Certainty "interpreting-score-changes",
    Clues "model-and-reasoning-changes",
    AnswerMap "answer-map",
    Conclude "limits-of-a-comparison",
    Answers "answers",
    Evidence "answer-details",
    Statuses "response-statuses",
    Grading "grading",
    HumanReview "review-an-answer",
    Record "record",
    Regrade "regrade-offline",
    AiJudge "ai-judge",
    Skills "scores-by-skill",
    Configuration "model-and-configuration",
    TaskGroups "changes-by-task-group",
    Limits "limits-of-a-comparison",
    Operations "limits-of-a-comparison",
    Export "export-a-report",
    Share "share-an-image",

    Benchmarks "question-sets-page",
    BuiltIn "question-set-size",
    Library "your-library",
    ImportPack "import-a-question-set",
    PublicExample "public-example",
    Preview "preview-a-question-set",
    ExportPack "export-a-question-set",
    Marketplace "marketplace-page",
    MarketFilters "find-a-shared-question-set",
    MarketEntry "question-set-details",
    MarketDownload "download-a-shared-question-set",
    SignIn "sign-in-to-a-marketplace",
    Account "marketplace-account",
    Publish "publish-a-question-set",
    Ratings "rate-a-shared-question-set",
    Report "report-a-shared-question-set",
    Moderation "moderation-page",

    NewBenchmark "new-question-set",
    Editor "question-set-editor",
    Paste "import-from-a-spreadsheet",
    Question "question-and-answer",
    Checking "grading-method",
    TryAnswer "test-an-answer",
    Versions "question-versions",
    Labels "topic-level-and-id",
    PackOptions "version-and-credits",
    SavePack "save-a-question-set",

    Settings "settings-page",
    Language "language",
    TextSize "text-size",
    Theme "theme",
    Navigation "navigation",
    Sidebar "sidebar",
    Motion "reduce-motion",
    FirstPage "startup-page",
    KeepWindow "restore-window-size",
    DataFolder "data-folder",
    RestoreDefaults "restore-defaults",
    Tools "tools-menu",
    Keys "keyboard-shortcuts",
    RebuildIndex "rebuild-index",
    Preferences "damaged-preferences",
}

/// The manual in the language of the screen.
pub fn manual() -> &'static Manual {
    modelshot_guide::manual_in(modelshot_lang::current().code())
}

impl Topic {
    pub fn place(self) -> Option<Place> {
        manual().find(self.address())
    }

    /// The heading and the first paragraph of the section.
    fn words(self) -> (String, String) {
        let section = self.place().and_then(|place| manual().section(place));
        section.map_or_else(Default::default, |s| (s.title.clone(), s.summary()))
    }
}

/// A name on the screen, with the section that explains it if there is one.
#[derive(Clone, Copy)]
pub struct Label<'a> {
    pub text: &'a str,
    pub topic: Option<Topic>,
}

impl<'a> From<&'a str> for Label<'a> {
    fn from(text: &'a str) -> Self {
        Self { text, topic: None }
    }
}

impl<'a> From<&'a String> for Label<'a> {
    fn from(text: &'a String) -> Self {
        Self { text, topic: None }
    }
}

impl<'a> From<(&'a str, Topic)> for Label<'a> {
    fn from((text, topic): (&'a str, Topic)) -> Self {
        Self {
            text,
            topic: Some(topic),
        }
    }
}

/// A part of the screen that a section explains.
#[derive(Clone, Copy, Debug)]
pub struct Target {
    pub topic: Topic,
    pub rect: Rect,
    pub layer: LayerId,
    pub kind: Kind,
    /// None of it is cut off by the edge of what scrolls.
    whole: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A control, a title or a group of them.
    Part,
    /// A "?", which marks itself.
    Sign,
    /// A whole page, which answers only where nothing else does.
    Page,
}

/// Keeps track of the targets of a frame and answers a click with Ctrl held.
/// It works as a plugin of the toolkit, because it has to see a click before
/// the control below the pointer does.
#[derive(Default)]
pub struct Help {
    /// The targets of this frame, and of the last one while this one is drawn.
    targets: Vec<Target>,
    before: Vec<Target>,
    asked: Option<Topic>,
    /// The section on screen, whose sign is filled.
    reading: Option<Place>,
    /// Bring the option into view once the manual has taken its room.
    reveal: Option<Topic>,
    /// For how many frames that is still tried. After them the page belongs
    /// to whoever scrolls it.
    tries: u8,
    held_since: Option<f64>,
    /// Ctrl belongs to a shortcut or to zooming, not to a question.
    busy: bool,
    swallowed: bool,
}

/// How long Ctrl is held before the page shows what can be asked about.
const HOLD: f64 = 0.35;

impl Help {
    /// The smallest target at a point, on the layer that is on top there.
    pub fn at(targets: &[Target], layer: LayerId, pos: Pos2) -> Option<Target> {
        let area = |t: &Target| (t.kind == Kind::Page, t.rect.area());
        targets
            .iter()
            .filter(|t| t.layer == layer && t.rect.contains(pos))
            .min_by(|a, b| {
                let (a, b) = (area(a), area(b));
                a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))
            })
            .copied()
    }
}

/// Ctrl alone, or Command on a Mac.
fn asks(modifiers: egui::Modifiers) -> bool {
    modifiers.command && !modifiers.shift && !modifiers.alt
}

fn layer_at(ctx: &Context, pos: Pos2) -> LayerId {
    ctx.layer_id_at(pos).unwrap_or(LayerId::background())
}

impl egui::Plugin for Help {
    fn debug_name(&self) -> &'static str {
        "help"
    }

    fn input_hook(&mut self, ctx: &Context, input: &mut RawInput) {
        input.events.retain(|event| match *event {
            Event::ModifiersChanged(now) => {
                self.busy &= now.command;
                true
            }
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers,
            } => {
                if !pressed {
                    // The press never arrived, so its end would confuse.
                    return !std::mem::take(&mut self.swallowed);
                }
                self.swallowed = false;
                if !asks(modifiers) {
                    return true;
                }
                match Self::at(&self.targets, layer_at(ctx, pos), pos) {
                    Some(target) => {
                        self.asked = Some(target.topic);
                        self.swallowed = true;
                        false
                    }
                    None => true,
                }
            }
            // The key that asks is reported like any other key.
            Event::Key {
                key: Key::ControlLeft | Key::ControlRight | Key::SuperLeft | Key::SuperRight,
                ..
            } => true,
            Event::Key { modifiers, .. } | Event::MouseWheel { modifiers, .. } => {
                self.busy |= modifiers.command;
                true
            }
            _ => true,
        });
    }

    fn on_begin_pass(&mut self, _ui: &mut Ui) {
        self.before = std::mem::take(&mut self.targets);
        self.tries = self.tries.saturating_sub(1);
        if self.tries == 0 {
            self.reveal = None;
        }
    }

    fn on_end_pass(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let (held, now, pointer) =
            ctx.input(|i| (asks(i.modifiers), i.time, i.pointer.latest_pos()));
        let since = *self.held_since.get_or_insert(now);
        if !held || self.busy {
            self.held_since = None;
            ctx.animate_bool_with_time(Id::unique("help-marks"), false, 0.);
            return;
        }
        let hovered = pointer.and_then(|pos| Self::at(&self.targets, layer_at(&ctx, pos), pos));
        if let Some(target) = hovered {
            ctx.set_cursor_icon(CursorIcon::Help);
            if target.kind != Kind::Page {
                spot(&ctx, target, colors(ui));
            }
        }
        if now - since < HOLD {
            let rest = std::time::Duration::from_secs_f64(HOLD - (now - since));
            ctx.request_repaint_after(rest);
            return;
        }
        let time = ui.style().animation_time;
        let near = ctx.animate_bool_with_time(Id::unique("help-marks"), true, time);
        let c = colors(ui);
        for target in &self.targets {
            // What lies under an open dialog cannot be asked about.
            if target.kind == Kind::Part && layer_at(&ctx, target.rect.center()) == target.layer {
                let outline = Stroke::new(1.0_f32, c.accent.gamma_multiply(0.5 * near));
                ctx.layer_painter(target.layer)
                    .with_clip_rect(target.rect.expand(3.))
                    .rect_stroke(target.rect.expand(2.), 6, outline, StrokeKind::Inside);
            }
        }
    }
}

/// The option under the pointer while Ctrl is held, with the name of the
/// section that a click opens.
fn spot(ctx: &Context, target: Target, c: &Palette) {
    let around = target.rect.expand(3.);
    let painter = ctx.layer_painter(target.layer);
    painter.rect(
        around,
        7,
        c.accent.gamma_multiply(0.08),
        Stroke::new(1.5_f32, c.accent),
        StrokeKind::Inside,
    );
    let name = t!("Manual: {section}", section = target.topic.words().0);
    let top = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::unique("help-name")));
    let galley = top.layout_no_wrap(name, medium(size::SMALL), c.on_primary);
    let window = ctx.content_rect().shrink(4.);
    let area = Align2::LEFT_BOTTOM.anchor_size(
        around.left_top() - vec2(0., 3.),
        galley.size() + vec2(14., 8.),
    );
    let shift = vec2(
        (window.right() - area.right()).min(0.) + (window.left() - area.left()).max(0.),
        // Above the option, or under it at the top of the window.
        if area.top() < window.top() {
            around.height() + area.height() + 6.
        } else {
            0.
        },
    );
    let area = area.translate(shift);
    top.rect_filled(area, 6, c.primary);
    top.galley(area.min + vec2(7., 4.), galley, c.on_primary);
}

fn with<R: Default>(ctx: &Context, f: impl FnOnce(&mut Help) -> R) -> R {
    ctx.with_plugin(f).unwrap_or_default()
}

fn add(ui: &Ui, rect: Rect, topic: Topic, kind: Kind) {
    let visible = rect.intersect(ui.clip_rect());
    let target = Target {
        topic,
        rect: visible,
        layer: ui.layer_id(),
        kind,
        whole: visible.contains_rect(rect),
    };
    let reveal = with(ui.ctx(), |help| {
        if visible.is_positive() {
            help.targets.push(target);
        }
        // One of them in view is enough. Many rows can share a section.
        let seen = |t: &Target| t.topic == topic && t.whole && t.kind != Kind::Page;
        kind != Kind::Page && help.reveal == Some(topic) && !help.before.iter().any(seen)
    });
    if reveal && !target.whole {
        ui.scroll_to_rect(rect.expand2(vec2(0., space::XXL)), None);
    }
}

/// Say which section explains an area. Where areas overlap the smallest one
/// answers, so a group can have a section and an option in it another.
pub fn explains(ui: &Ui, rect: Rect, topic: Topic) {
    add(ui, rect, topic, Kind::Part);
}

/// Say which section explains a page as a whole.
pub fn page(ui: &Ui, rect: Rect, topic: Topic) {
    add(ui, rect, topic, Kind::Page);
}

/// The same for whatever a function draws.
pub fn about<R>(ui: &mut Ui, topic: Topic, contents: impl FnOnce(&mut Ui) -> R) -> R {
    let drawn = ui.scope(contents);
    explains(ui, drawn.response.rect, topic);
    drawn.inner
}

/// The same for a single control.
pub trait Explained {
    fn about(self, ui: &Ui, topic: Topic) -> Self;
}

impl Explained for Response {
    fn about(self, ui: &Ui, topic: Topic) -> Self {
        explains(ui, self.rect, topic);
        self
    }
}

/// The "?" beside a label. It stays out of the way of Tab, which would
/// otherwise stop twice at every option. F1 does the same from the option.
pub fn sign(ui: &mut Ui, topic: Topic) {
    let (rect, _) = ui.allocate_exact_size(vec2(SIDE, SIDE), Sense::hover());
    sign_in(ui, rect, topic);
}

/// The same with words of its own instead of the first ones of the section,
/// where somebody decides about something and has to know more at once.
pub fn sign_saying(ui: &mut Ui, topic: Topic, text: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(SIDE, SIDE), Sense::hover());
    draw(ui, rect, topic, Some(text));
}

/// The side of a sign.
pub const SIDE: f32 = 16.;

/// Between a name and its sign.
pub const GAP: f32 = 5.;

/// The same at a place of its own, beside text that is painted.
pub fn sign_in(ui: &mut Ui, rect: Rect, topic: Topic) {
    draw(ui, rect, topic, None);
}

fn draw(ui: &mut Ui, rect: Rect, topic: Topic, says: Option<&str>) {
    let c = colors(ui);
    let id = ui.scope_id().with(("help", topic, ui.next_auto_id()));
    let response = ui.interact(rect.expand(4.), id, Sense::CLICK);
    let (name, summary) = topic.words();
    response.widget_info(|| {
        WidgetInfo::labeled(Role::Button, true, t!("Help: {section}", section = name))
    });
    if ui.is_rect_visible(rect) {
        let time = ui.style().animation_time;
        let near = ui
            .ctx()
            .animate_bool_with_time(id.with("near"), response.hovered(), time);
        let open = with(ui.ctx(), |help| {
            help.reading.is_some() && help.reading == topic.place()
        });
        if open {
            ui.painter().circle_filled(rect.center(), 7.4, c.accent);
            icons::question(ui.painter(), rect.shrink(0.5), c.sheet);
        } else {
            let ground = c.accent_soft.gamma_multiply(near);
            ui.painter().circle_filled(rect.center(), 8., ground);
            let ink = c.muted.lerp_to_gamma(c.accent, near);
            icons::paint(ui.painter(), rect.shrink(0.5), icons::Icon::Help, ink);
        }
    }
    add(ui, rect, topic, Kind::Sign);
    if response.clicked() {
        with(ui.ctx(), |help| help.asked = Some(topic));
    }
    response
        .on_hover_cursor(CursorIcon::Help)
        .on_hover_ui(|ui| {
            ui.set_max_width(300.);
            ui.spacing_mut().item_spacing.y = 5.;
            ui.label(words(name, Weight::Semibold, size::BODY, c.ink));
            let text = says.unwrap_or(&summary);
            ui.label(words(text, Weight::Regular, size::BODY, c.secondary));
            let key = crate::shell::command_key(ui);
            small(
                ui,
                t!(
                    "Click to read more in the manual. {key} and a click does the same on any option.",
                    key
                ),
            );
        });
}

/// A name with its sign, on one line.
pub fn named(ui: &mut Ui, label: Label<'_>, height: f32, name: impl FnOnce(&mut Ui, &str)) {
    match label.topic {
        None => name(ui, label.text),
        Some(topic) => {
            let drawn = ui.scope(|ui| {
                line(ui, height, |ui| {
                    ui.spacing_mut().item_spacing.x = GAP;
                    // A long name wraps early enough to leave the sign its room.
                    let room = ui.available_width() - SIDE - GAP;
                    ui.scope(|ui| {
                        ui.set_max_width(room);
                        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                        name(ui, label.text);
                    });
                    sign(ui, topic);
                });
            });
            explains(ui, drawn.response.rect, topic);
        }
    }
}

/// The section somebody asked for since the last frame.
pub fn asked(ctx: &Context) -> Option<Topic> {
    with(ctx, |help| help.asked.take())
}

/// The section for whatever the keyboard is on, or for the page, and whether
/// it is the first of these.
pub fn here(ctx: &Context) -> Option<(Topic, bool)> {
    let focused = ctx.memory(|m| m.focused()).and_then(|id| {
        ctx.viewport(|v| {
            let widgets = &v.prev_pass.widgets;
            let layer = widgets.order(id)?.0;
            Some((layer, widgets.get(id)?.interact_rect.center()))
        })
    });
    let top = ctx.memory(|m| m.top_modal_layer());
    with(ctx, |help| {
        let at_focus = focused.and_then(|(layer, pos)| Help::at(&help.before, layer, pos));
        let whole = || {
            let layer = top.unwrap_or(LayerId::background());
            let mut pages = help
                .before
                .iter()
                .filter(|t| t.kind == Kind::Page && t.layer == layer);
            pages.next_back().copied()
        };
        let one = at_focus.is_some();
        at_focus.or_else(whole).map(|t| (t.topic, one))
    })
}

/// Tell the signs which section is on screen.
pub fn reading(ctx: &Context, place: Option<Place>) {
    with(ctx, |help| help.reading = place);
}

/// Keep an option in view while the page makes room for the manual.
pub fn reveal(ctx: &Context, topic: Option<Topic>) {
    with(ctx, |help| (help.reveal, help.tries) = (topic, 5));
}

pub fn install(ctx: &Context) {
    ctx.add_plugin(Help::default());
}

/// What the last frame can explain, for the tests.
#[cfg(test)]
pub fn targets(ctx: &Context) -> Vec<Target> {
    with(ctx, |help| help.targets.clone())
}
