//! The benchmarks of this computer: the list, a new one, and one benchmark
//! before it is used, saved, edited or shared. Opening a file never adds it to
//! the library, runs it or changes the current capture.
use super::*;
use crate::icons::{self, Icon};
use crate::reader::passage;
use crate::shell::{Edges, page_bar, page_bar_back, scroll_page};
use crate::writer::{Begin, Outcome, Writing, begin};
use egui::Ui;
use modelshot_core::bench::{Pack, Preset, Rubric};
pub(super) use modelshot_engine::library::{EXAMPLE, KINDS, PACK, kind};
use modelshot_engine::{
    draft::{Draft, Grading, Pasted},
    library::{Apart, Saved, example as public_example, questions, taken},
    names::first_line,
};
use modelshot_lang::t;

/// Width of the library and of one benchmark.
const WIDTH: f32 = 920.;

#[derive(Default)]
pub(super) struct Library {
    /// What the folder holds. Read again after every change.
    saved: Option<Vec<Saved>>,
    /// Choosing how a new benchmark begins.
    beginning: bool,
    pub draft: Option<Writing>,
    pub review: Option<Arc<Pack>>,
    origin: Origin,
}

/// Where the previewed benchmark comes from, and so where Back leads.
#[derive(Clone, Copy, Default, PartialEq)]
pub(super) enum Origin {
    #[default]
    File,
    Marketplace,
    /// The same, before it is published. Only moderators can read it.
    Moderation,
}

/// What the page shows, for whoever comes back to it.
pub(super) enum Visit {
    List,
    Begin,
    /// A draft by its number, and whether its spreadsheet page is open. One that
    /// nobody has written in waits here while the page before it is on screen.
    Draft(usize, bool, Option<Box<Writing>>),
    Preview(Arc<Pack>, Origin),
}

impl Visit {
    /// Whether both are the same page.
    pub fn is(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::List, Self::List) | (Self::Begin, Self::Begin) => true,
            (Self::Draft(a, x, _), Self::Draft(b, y, _)) => (a, x) == (b, y),
            (Self::Preview(a, _), Self::Preview(b, _)) => Arc::ptr_eq(a, b) || a == b,
            _ => false,
        }
    }

    /// The pages that an open draft would hide, or lie below.
    pub fn before_draft(&self) -> bool {
        !matches!(self, Self::Draft(..))
    }

    /// The draft that waits here.
    pub fn waiting(&self) -> Option<usize> {
        match self {
            Self::Draft(number, _, Some(_)) => Some(*number),
            _ => None,
        }
    }

    /// Whether only moderators can read it.
    pub fn moderated(&self) -> bool {
        matches!(self, Self::Preview(_, Origin::Moderation))
    }

    /// Where this draft can wait.
    pub fn keeps(&mut self, draft: usize) -> Option<&mut Option<Box<Writing>>> {
        match self {
            Self::Draft(number, _, kept) if *number == draft => Some(kept),
            _ => None,
        }
    }

    /// A draft that is neither open nor waiting was saved or discarded.
    pub fn gone(&self, known: &[usize]) -> bool {
        matches!(self, Self::Draft(number, ..) if !known.contains(number))
    }
}

impl Library {
    /// The section about what the page shows now.
    pub fn subject(&self) -> Topic {
        if self.review.is_some() {
            Topic::Preview
        } else if self.draft.is_some() {
            Topic::Editor
        } else if self.beginning {
            Topic::NewBenchmark
        } else {
            Topic::Benchmarks
        }
    }
}

impl Library {
    /// What `saved_benchmarks` read last.
    pub fn saved(&self) -> &[Saved] {
        self.saved.as_deref().unwrap_or_default()
    }

    /// Read the folder again before it is shown the next time.
    pub fn reread(&mut self) {
        self.saved = None;
    }

    pub fn preview(&mut self, pack: impl Into<Arc<Pack>>, origin: Origin) {
        self.review = Some(pack.into());
        self.origin = origin;
    }

    pub fn visit(&self) -> Visit {
        if let Some(pack) = &self.review {
            Visit::Preview(pack.clone(), self.origin)
        } else if let Some(draft) = &self.draft {
            Visit::Draft(draft.number(), draft.importing(), None)
        } else if self.beginning {
            Visit::Begin
        } else {
            Visit::List
        }
    }

    /// Whether the page can show that again. An unfinished draft is never
    /// dropped for the list behind it.
    pub fn shows(&self, visit: &Visit) -> bool {
        match visit {
            Visit::List | Visit::Begin => self.draft.as_ref().is_none_or(|d| !d.changed()),
            Visit::Draft(number, importing, kept) => {
                let open = match &self.draft {
                    Some(draft) => Some(draft).filter(|d| d.number() == *number),
                    None => kept.as_deref(),
                };
                open.is_some_and(|draft| !importing || draft.can_import())
            }
            Visit::Preview(..) => true,
        }
    }

    pub fn return_to(&mut self, visit: Visit) {
        self.review = None;
        match visit {
            Visit::List => self.beginning = false,
            Visit::Begin => self.beginning = true,
            Visit::Draft(_, importing, kept) => {
                if self.draft.is_none() {
                    self.draft = kept.map(|draft| *draft);
                }
                if let Some(draft) = &mut self.draft {
                    draft.import(importing);
                }
            }
            Visit::Preview(pack, origin) => self.preview(pack, origin),
        }
    }

    /// Back to the list. An unfinished draft stays.
    pub fn leave(&mut self) {
        self.review = None;
        self.beginning &= self.draft.is_some();
    }
}

/// The version and the size of a saved benchmark, beside its name. What tells
/// it from another one stands first, where a narrow row never cuts it off.
pub(super) fn detail(saved: &Saved) -> String {
    let Some(n) = saved.questions else {
        return t!("This file cannot be read").into();
    };
    let detail = format!(
        "{} · {}",
        editor::version_name(&saved.version),
        plural!(n, "1 question", "{n} questions")
    );
    match &saved.apart {
        None => detail,
        Some(Apart::Author(own) | Apart::Terms(own)) => format!("{} · {detail}", credit(own)),
        Some(Apart::File(mark)) => format!("{} · {detail}", t!("file {mark}", mark)),
    }
}

pub fn rubric_name(rubric: &Rubric) -> &'static str {
    match rubric {
        Rubric::Exact => t!("Exact text"),
        Rubric::JsonFields => t!("JSON fields"),
        Rubric::BbehV1 => t!("Short answer (BBEH v1)"),
        Rubric::ShortV1 => t!("Short answer"),
        Rubric::Written { .. } => t!("Written answer"),
        Rubric::Rust { .. } => t!("Rust submission"),
    }
}

/// A benchmark that opens when it is chosen.
fn pack_row(ui: &mut Ui, id: egui::Id, name: &str, detail: &str, note: &str) -> bool {
    let c = colors(ui);
    row(ui, id, name, |ui| {
        icons::icon(ui, Icon::Benchmarks, 16., c.secondary);
        egui::Sides::new().shrink_left().truncate().show(
            ui,
            |ui| {
                let room = figures(ui, detail, &regular(size::SMALL), c.muted).size().x;
                yielding(ui, words(name, Weight::Medium, size::BODY, c.ink), room);
                small(ui, detail);
            },
            |ui| {
                icons::icon(ui, Icon::Forward, 14., c.muted);
                small(ui, note);
            },
        );
    })
    .on_hover_cursor(egui::CursorIcon::PointingHand)
    .clicked()
}

/// Every question of a benchmark, closed until it is needed.
fn pack_questions(ui: &mut Ui, pack: &Pack) {
    let c = colors(ui);
    list(ui, |ui| {
        for (i, f) in pack.families.iter().enumerate() {
            if i > 0 {
                list_divider(ui);
            }
            let row = egui::Id::unique(("pack-question", &pack.name, &pack.version, i));
            let several = f.variants.len() > 1;
            fold(
                ui,
                row,
                &t!("Question {number}", number = i + 1),
                false,
                |ui| {
                    egui::Sides::new().shrink_left().truncate().show(
                        ui,
                        |ui| {
                            let number = (i + 1).to_string();
                            ui.label(words(number, Weight::Medium, size::BODY, c.muted));
                            // A row that is cut off shows its text on hover, and
                            // some questions are one line of a whole page.
                            let line = f.variants.first().map_or("", |v| first_line(&v.prompt));
                            let line: String = line.chars().take(200).collect();
                            ui.label(words(line, Weight::Medium, size::BODY, c.ink));
                        },
                        |ui| {
                            small(ui, rubric_name(&f.rubric));
                        },
                    );
                },
                |ui| {
                    list_detail(ui, |ui| {
                        let id = pack.manifest.as_ref().and_then(|m| m.ids.get(i));
                        let mut facts = vec![
                            readable(&f.category),
                            readable(&f.skill),
                            t!("level {level}", level = f.difficulty),
                        ];
                        facts.dedup();
                        facts.extend(id.cloned());
                        small(ui, facts.join(" · "));
                        if let Rubric::Written { criteria } = &f.rubric {
                            caption(ui, t!("Criteria"));
                            for c in criteria {
                                hint(ui, format!("• {c}"));
                            }
                        }
                        for (j, e) in f.variants.iter().enumerate() {
                            if several {
                                heading(ui, t!("Version {number}", number = j + 1));
                            }
                            let id = row.with(("prompt", j));
                            passage(ui, id, t!("Question"), &e.prompt, None);
                            let id = row.with(("reference", j));
                            passage(ui, id, t!("Correct answer"), &authored(&e.reference), None);
                            selectable(ui, |ui| hint(ui, authored(&e.rationale)));
                        }
                    });
                },
            );
        }
    });
}

/// Why a second benchmark cannot begin.
pub(super) const OPEN_DRAFT: &str = mark!("Finish or discard the open draft first.");

/// The benchmarks that come with the application, by the names of their rows.
pub(super) fn own_benchmarks() -> [&'static str; 4] {
    let built_in = |preset| editor::preset_label(preset, 0).0;
    [
        built_in(Preset::Quick),
        built_in(Preset::Standard),
        built_in(Preset::Thorough),
        EXAMPLE,
    ]
}

/// Why no file takes the place of the text on the spreadsheet page.
const TYPED: &str =
    mark!("Add the questions you pasted or clear their text first. A file would replace them.");

fn keep_rows(draft: &Writing) -> Result<()> {
    if draft.typed() {
        return Err(TYPED.into());
    }
    Ok(())
}

impl App {
    pub(super) fn library_page(&mut self, ui: &mut Ui) {
        let shown = if self.library.review.is_some() {
            self.pack_preview(ui)
        } else if let Some(draft) = &mut self.library.draft {
            let outcome = draft.show(ui);
            if !draft.typed() {
                self.status.take_if(|(text, _)| *text == say(TYPED));
            }
            self.draft_outcome(outcome)
        } else if self.library.beginning {
            if let Some(chosen) = begin(ui) {
                self.begin(chosen);
            }
            Ok(())
        } else {
            self.library_list(ui)
        };
        if let Err(e) = shown {
            self.fail(&*e);
        }
    }

    /// What the library folder holds, read once.
    pub(super) fn saved_benchmarks(&mut self) -> &[Saved] {
        if self.library.saved.is_none() {
            self.note_library();
            let found = match self.home.benchmarks() {
                Ok(found) => found,
                Err(_) => {
                    let folder = self.home.0.join("benchmarks");
                    let text = t!(
                        "Your library cannot be read. Check that {folder} is a folder that you can open, then choose {refresh}.",
                        folder = folder.display(),
                        refresh = t!("Refresh" as action)
                    );
                    self.status = Some((text, true));
                    Vec::new()
                }
            };
            self.library.saved = Some(found);
        }
        self.library.saved()
    }

    /// The names and versions that a new file must not repeat.
    fn taken_versions(&mut self) -> Vec<(String, String)> {
        taken(self.saved_benchmarks())
    }

    /// Ask how a new benchmark begins. An unfinished one stays.
    pub(super) fn write_benchmark(&mut self) {
        self.page = Page::Library;
        self.shell.book.leave_page();
        self.library.review = None;
        self.library.beginning = true;
        self.status.take_if(|(_, error)| *error);
    }

    fn begin(&mut self, chosen: Begin) {
        self.status = None;
        let draft = match chosen {
            Begin::Back => {
                self.library.beginning = false;
                return;
            }
            Begin::Write(grading) => Draft::new(grading),
            Begin::Example => Draft::example(),
            Begin::Paste => Draft::new(Grading::Final),
        }
        .beside(self.taken_versions());
        let mut draft = Writing::from(draft);
        match chosen {
            Begin::Paste => draft.pasting(true),
            _ => draft.start(),
        }
        self.library.draft = Some(draft);
    }

    /// Open a file someone shares, or questions from a spreadsheet.
    pub(super) fn import_benchmark(&mut self, path: &std::path::Path) -> Result<()> {
        let ending = kind(path);
        match KINDS.iter().position(|kind| *kind == ending) {
            Some(1..) => {
                let (text, _) = questions(path)?;
                if self.library.draft.is_none() {
                    let saved = self.taken_versions();
                    let draft = Draft::new(Grading::Final).beside(saved);
                    let mut draft = Writing::from(draft);
                    draft.pasting(true);
                    self.library.draft = Some(draft);
                }
                if let Some(draft) = &mut self.library.draft {
                    if draft.content.rotating {
                        return Err(t!("A spreadsheet has one version of each question. To add it, turn off “Write several versions of each question”.").into());
                    }
                    keep_rows(draft)?;
                    let name = path.file_stem().unwrap_or_default();
                    draft.pasted(&name.to_string_lossy(), ending == "csv", text);
                }
                self.library.review = None;
            }
            _ => {
                let pack = modelshot_engine::load_pack(path)?;
                self.guard_pack(&pack)?;
                self.library.preview(pack, Origin::File);
            }
        }
        self.status = None;
        self.page = Page::Library;
        self.shell.book.leave_page();
        Ok(())
    }

    fn draft_outcome(&mut self, outcome: Outcome) -> Result<()> {
        match outcome {
            Outcome::Stay => {}
            Outcome::File => {
                if let Some(draft) = &self.library.draft {
                    keep_rows(draft)?;
                }
                self.action = Some(Action::Dialog(Picker::ImportPack));
            }
            Outcome::Leave => {
                // One step back from an empty draft, and out of a written one.
                let written = self.library.draft.take().is_some_and(|d| d.changed());
                self.library.beginning &= !written;
                // A note such as "Finish or discard the open draft first."
                self.status = None;
            }
            Outcome::Save => {
                // The terminal or another window may have saved this version
                // since the draft was opened. Nobody can from here on.
                let _held = self.home.lock()?;
                self.library.reread();
                let saved = taken(&self.home.benchmarks()?);
                let draft = self
                    .library
                    .draft
                    .as_mut()
                    .ok_or(mark!("Open a draft first."))?;
                draft.look_again(saved);
                // What was saved before is no answer to this.
                self.status = None;
                if !draft.check() {
                    return Ok(());
                }
                match draft.pack() {
                    Ok(pack) => {
                        // Kept until it is saved, which can fail.
                        let parent = draft.parent.clone();
                        self.keep_pack(&pack)?;
                        self.interface.benchmark_written = true;
                        let used = self.editor.settings.pack.as_ref();
                        let used = used.and_then(|p| p.fingerprint().ok());
                        if parent.is_some() && used == parent {
                            // A correction would be missed otherwise.
                            self.editor.use_pack(pack.clone());
                            self.status = Some((
                                t!(
                                    "Saved to your library. {new_snapshot} uses this version now.",
                                    new_snapshot = t!("New check")
                                ),
                                false,
                            ));
                        }
                        self.library.preview(pack, Origin::File);
                        self.library.draft = None;
                        self.library.beginning = false;
                    }
                    Err(gaps) => {
                        let gap = gaps.first().map(|gap| gap.problem.to_string());
                        return Err(gap.unwrap_or_default().into());
                    }
                }
            }
        }
        Ok(())
    }

    /// Keep what is being written, unless its author has just answered a
    /// question about it.
    pub(super) fn leave_draft(&self) {
        if self.checking || matches!(self.shell.closing, Some(Closing::Sure | Closing::Now)) {
            return;
        }
        if let Some(draft) = self.library.draft.as_ref().filter(|d| d.changed()) {
            // A key among the pasted text costs that text, not the questions.
            // Its empty place says so to the next window.
            let place = |pasted: Pasted| Pasted {
                text: String::new(),
                name: String::new(),
                ..pasted
            };
            for pasted in [draft.waits(), draft.waits().map(place)] {
                let all = format!("{:?}{pasted:?}", draft.content);
                if self.free_of_keys(|key| key.check(&all)).is_ok()
                    && self.home.leave_draft(draft, pasted).is_ok()
                {
                    return;
                }
            }
        }
        // Questions typed into the form of a new check come back as a set that
        // is being written.
        let sheet = &self.own_form().sheet;
        if sheet.unsaved() {
            let (draft, _) = sheet.draft(self.library.saved());
            let all = format!("{:?}", draft.content);
            if self.free_of_keys(|key| key.check(&all)).is_ok() {
                // There is no window left to tell of a failure.
                let _ = self.home.leave_draft(&draft, None);
            }
        }
    }

    /// Go on with a benchmark that the last window had to leave.
    pub(super) fn take_up_draft(&mut self) {
        let told = self.status.take();
        match self.home.left_draft() {
            None => {}
            Some(Err(error)) => self.fail(&error),
            Some(Ok((mut draft, pasted))) => {
                draft.look_again(self.taken_versions());
                let mut draft = Writing::from(draft);
                let mut news: String =
                    t!("Modelshot closed before you saved this question set. Here it is again.")
                        .into();
                if let Some(pasted) = pasted {
                    if pasted.text.is_empty() {
                        news.push(' ');
                        news.push_str(t!(
                            "The pasted text was not kept, because it may hold an API key."
                        ));
                    }
                    draft.waits_again(pasted);
                }
                self.library.draft = Some(draft);
                self.page = Page::Library;
                self.status = Some((news, false));
            }
        }
        // Both are said only once.
        self.status = match (told, self.status.take()) {
            (Some((first, bad)), Some((second, worse))) => {
                Some((format!("{first} {second}"), bad || worse))
            }
            (told, now) => now.or(told),
        };
        self.tell_of_drafts();
    }

    /// Say that a benchmark of an earlier window still waits.
    pub(super) fn tell_of_drafts(&mut self) {
        if self.home.first_left().is_none() {
            return;
        }
        let more = t!(
            "There is also an unsaved question set. It opens the next time you start Modelshot without a file."
        );
        self.status = Some(match self.status.take() {
            Some((before, bad)) => (format!("{before} {more}"), bad),
            None => (more.into(), false),
        });
    }

    /// Open a finished set in the editor.
    pub(super) fn edit_pack(&mut self, pack: Pack) {
        self.status = None;
        self.page = Page::Library;
        self.shell.book.leave_page();
        self.library.leave();
        if let Some(draft) = self.library.draft.as_mut().filter(|d| d.changed()) {
            // Back at the unfinished one, with the question on screen.
            draft.ask();
            return;
        }
        let saved = self.taken_versions();
        self.library.draft = Some(Draft::edit(pack).beside(saved).into());
    }

    pub(super) fn keep_pack(&mut self, pack: &Pack) -> Result<()> {
        self.guard_pack(pack)?;
        self.home.add_pack(pack)?;
        self.library.reread();
        self.status = Some((t!("Saved to your library.").into(), false));
        Ok(())
    }

    /// A benchmark before it is used, saved, edited or shared.
    fn pack_preview(&mut self, ui: &mut Ui) -> Result<()> {
        let Some(pack) = self.library.review.take() else {
            return Ok(());
        };
        let fingerprint = pack.fingerprint()?;
        let kept = self
            .saved_benchmarks()
            .iter()
            .any(|s| s.fingerprint == fingerprint);
        let c = colors(ui);
        let mut edit = false;
        let mut save = false;
        let mut use_pack = false;
        let mut share = false;
        let mut publish = false;
        self.market.restore(&self.home);
        let accounts = self.market.desk.service.is_some();
        let back = page_bar_back(
            ui,
            Edges::column(ui, WIDTH),
            (t!("Question set"), Topic::Preview),
            |ui| {
                ui.spacing_mut().item_spacing.x = 7.;
                use_pack = primary(ui, t!("Use in a new check"))
                    .about(ui, Topic::Preview)
                    .clicked();
                if !kept {
                    save = companion(ui, t!("Add to library"))
                        .about(ui, Topic::Library)
                        .on_hover_text(t!("Keep a copy on this computer."))
                        .clicked();
                }
                edit = companion(ui, t!("Edit"))
                    .about(ui, Topic::Editor)
                    .on_hover_text(t!(
                        "Change it or take some of its questions. This version stays."
                    ))
                    .clicked();
            },
        );
        let page = ("pack-preview", &pack.name, &pack.version);
        scroll_page(ui, page, WIDTH, |ui| {
            ui.spacing_mut().item_spacing.y = space::S;
            selectable(ui, |ui| headline(ui, &pack.name));
            ui.label(words(
                format!(
                    "{} · {}",
                    editor::version_name(&pack.version),
                    plural!(pack.families.len(), "1 question", "{n} questions")
                ),
                Weight::Medium,
                size::BODY,
                c.secondary,
            ));
            if let Some(m) = &pack.manifest {
                selectable(ui, |ui| {
                    hint(
                        ui,
                        format!("{} · {}", credit(&m.author), credit(&m.license)),
                    )
                });
            }
            hint(
                ui,
                if pack.fixed() {
                    t!("Each check asks the same questions.")
                } else {
                    t!(
                        "Each check repeats one version of every question and adds another that changes. All versions should be equally difficult."
                    )
                },
            );
            ui.add_space(space::XS);
            if let Some(m) = &pack.manifest {
                let source = (t!("Source and verification"), Topic::Preview);
                disclosure(ui, "pack-source", source, |ui| {
                    selectable(ui, |ui| {
                        hint(ui, credit(&m.source));
                        let seed = match m.seed {
                            Some(seed) => t!("Sampling seed {seed}", seed),
                            None => t!("Sampling seed unspecified").into(),
                        };
                        hint(ui, format!("{} · {seed}", credit(&m.selection)));
                        let checksum = format!("{} · {}", t!("Verified SHA-256"), m.sha256);
                        ui.label(mono(checksum, c.ink));
                    });
                    hint(
                        ui,
                        t!("Check authorship and redistribution rights separately."),
                    );
                });
            } else {
                callout(
                    ui,
                    Tone::Warn,
                    t!("This file has no checksum of its own. Check the author and the license."),
                );
                selectable(ui, |ui| {
                    let checksum = format!("{} · {fingerprint}", t!("Calculated SHA-256"));
                    ui.label(mono(checksum, c.ink));
                });
            }
            let copy = (t!("Share a copy"), Topic::ExportPack);
            disclosure(ui, "pack-share", copy, |ui| {
                callout_with(
                    ui,
                    Tone::Warn,
                    t!(
                        "The file includes every question, answer, explanation and criterion. Check for private text and reuse restrictions."
                    ),
                    |ui| {
                        ui.horizontal(|ui| {
                            share = secondary(ui, t!("Export question set…"))
                                .about(ui, Topic::ExportPack)
                                .clicked();
                            publish = accounts
                                && secondary(ui, t!("Publish to the marketplace…"))
                                    .about(ui, Topic::Publish)
                                    .clicked();
                        });
                    },
                );
            });
            section(ui, (t!("Questions"), Topic::Preview));
            help::about(ui, Topic::Preview, |ui| pack_questions(ui, &pack));
        });
        if share {
            self.action = Some(Action::Dialog(Picker::ExportPack));
        }
        if publish {
            self.publish((*pack).clone());
            self.library.review = Some(pack);
            return Ok(());
        }
        if edit {
            self.edit_pack(Arc::unwrap_or_clone(pack));
            return Ok(());
        }
        let done = if save {
            self.keep_pack(&pack)
        } else if use_pack {
            self.guard_pack(&pack).map(|()| {
                self.status = None;
                self.editor.use_pack((*pack).clone());
                self.ask_these();
            })
        } else {
            Ok(())
        };
        if !back {
            self.library.review = Some(pack);
        }
        if back && self.library.origin != Origin::File {
            self.page = Page::Marketplace;
        }
        done
    }

    fn library_list(&mut self, ui: &mut Ui) -> Result<()> {
        let mut create = false;
        let mut import = false;
        page_bar(
            ui,
            Edges::column(ui, WIDTH),
            |ui| titled(ui, t!("Question sets"), Topic::Benchmarks),
            |ui| {
                ui.spacing_mut().item_spacing.x = 7.;
                create = primary(ui, t!("New question set"))
                    .about(ui, Topic::NewBenchmark)
                    .on_hover_text(t!(
                        "Write your own questions, or paste them from a spreadsheet."
                    ))
                    .clicked();
                import = Push::new(Look::Secondary, t!("Import question set…"))
                    .icon(Icon::Folder)
                    .height(CONTROL + 2.)
                    .show(ui)
                    .about(ui, Topic::ImportPack)
                    .on_hover_text(t!(
                        "Open a file someone shared, or a CSV file with questions. You see it before anything is added."
                    ))
                    .clicked();
            },
        );
        if create {
            self.write_benchmark();
        }
        if import {
            self.action = Some(Action::Dialog(Picker::ImportPack));
        }
        let mut refresh = false;
        let mut browse = false;
        let mut open = None;
        let mut example = false;
        let mut preset = None;
        let now = now_ms().unwrap_or_default();
        let saved = self.saved_benchmarks();
        scroll_page(ui, "library", WIDTH, |ui| {
            let c = colors(ui);
            ui.spacing_mut().item_spacing.y = space::S;
            hint(
                ui,
                t!(
                    "A question set is a list of questions with their answers. You can ask any model the same ones, and ask them again later."
                ),
            );
            section(ui, (t!("Built in" as benchmark), Topic::BuiltIn));
            let presets = |ui: &mut Ui| {
                let all = [Preset::Quick, Preset::Standard, Preset::Thorough];
                for (i, option) in all.into_iter().enumerate() {
                    if i > 0 {
                        list_divider(ui);
                    }
                    let (name, detail) = editor::preset_label(option, 0);
                    let id = egui::Id::unique(("built-in", name));
                    if pack_row(ui, id, name, &detail, "") {
                        preset = Some(option);
                    }
                }
            };
            help::about(ui, Topic::BuiltIn, |ui| list(ui, presets));
            hint(
                ui,
                t!(
                    "Generated questions on programming, math, reasoning, instructions and context. Choosing one opens a new check with it."
                ),
            );
            ui.add_space(space::M);
            egui::Sides::new().height(CONTROL).show(
                ui,
                |ui| headed(ui, t!("Your library"), Topic::Library),
                |ui| {
                    browse = secondary(ui, t!("Browse the marketplace"))
                        .about(ui, Topic::Marketplace)
                        .clicked();
                    refresh = quiet(ui, t!("Refresh" as action))
                        .about(ui, Topic::Library)
                        .on_hover_text(t!("Read the library folder again."))
                        .clicked();
                },
            );
            if saved.is_empty() {
                let none = egui::Frame::new()
                    .fill(c.sunken)
                    .corner_radius(RADIUS_LARGE)
                    .inner_margin(18)
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.label(words(
                            t!("No question sets of your own yet"),
                            Weight::Medium,
                            size::BODY,
                            c.ink,
                        ));
                        hint(
                            ui,
                            t!(
                                "Write one with {new_benchmark}, or import a file that someone shared with you.",
                                new_benchmark = t!("New question set")
                            ),
                        );
                    });
                none.response.about(ui, Topic::Library);
            } else {
                let rows = |ui: &mut Ui| {
                    for (i, one) in saved.iter().enumerate() {
                        if i > 0 {
                            list_divider(ui);
                        }
                        let id = egui::Id::unique(("library-file", &one.path));
                        let age = match one.changed_ms {
                            0 => String::new(),
                            ms => ago(ms, now),
                        };
                        if pack_row(ui, id, &one.name, &detail(one), &age) {
                            open = Some(one.path.clone());
                        }
                    }
                };
                help::about(ui, Topic::Library, |ui| list(ui, rows));
            }
            section(ui, (t!("Public example"), Topic::PublicExample));
            let public = |ui: &mut Ui| {
                example = pack_row(
                    ui,
                    egui::Id::unique("library-example"),
                    EXAMPLE,
                    &plural!(30, "1 question", "{n} questions"),
                    "",
                );
            };
            help::about(ui, Topic::PublicExample, |ui| list(ui, public));
            hint(
                ui,
                t!(
                    "An unofficial selection from a public benchmark: arithmetic in several steps, positions in space and order in time. A model may have seen public questions before."
                ),
            );
        });
        if refresh || example || open.is_some() {
            // What failed before is tried again, and says so if it must.
            self.status.take_if(|(_, error)| *error);
        }
        if refresh {
            self.library.reread();
        }
        if browse {
            self.navigate(Page::Marketplace);
        }
        if let Some(preset) = preset {
            self.navigate(Page::New);
            self.editor.use_preset(preset);
            self.ask_these();
        }
        if let Some(path) = open {
            let pack = modelshot_engine::load_pack(&path)?;
            self.library.preview(pack, Origin::File);
        }
        if example {
            self.library.preview(public_example()?, Origin::File);
        }
        Ok(())
    }

    pub(super) fn guard_pack(&self, pack: &Pack) -> Result<()> {
        modelshot_engine::ensure_private(pack)?;
        self.free_of_keys(|key| key.check(pack))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use modelshot_core::bench::{Plan, Settings, Track};
    #[test]
    fn public_pack_and_subsets_preserve_order_identity_and_grading() {
        let public = public_example().unwrap();
        assert_eq!(public.families.len(), 30);
        for skill in [
            "spatial_reasoning",
            "multistep_arithmetic",
            "temporal_sequence",
        ] {
            assert_eq!(
                public.families.iter().filter(|f| f.skill == skill).count(),
                10
            );
        }
        let mut draft = Draft::edit(public);
        for count in [1, 10, 30] {
            for (i, question) in draft.content.questions.iter_mut().enumerate() {
                question.selected = i < count;
            }
            let pack = draft.pack().unwrap();
            let original = serde_json::to_vec(&pack).unwrap();
            let settings = Settings {
                pack: Some(pack),
                ..Default::default()
            };
            let plan = Plan::new(settings.clone(), 1, 1).unwrap();
            assert_eq!(plan.requests(), count);
            assert!(plan.tasks.iter().all(|t| t.track == Track::Replay));
            assert_eq!(
                plan.recheck(1234).unwrap(),
                Plan::new(settings, 9, 1).unwrap()
            );
            let mut first = None;
            for profile in ["perfect", "regressed"] {
                let capture = Capture {
                    model: Model::new(Provider::Mock, profile.into()),
                    plan: plan.clone(),
                    parent_id: None,
                    answers: None,
                };
                let r = capture.run(Permissions::default(), |_, _, _| {}).unwrap();
                let copy = Record::decode(&r.encode().unwrap()).unwrap();
                let s = analysis::summarize(&copy, None);
                assert!(s.track(Track::Fresh).is_none());
                assert_eq!(s.coverage().graded, count);
                if let Some(base) = &first {
                    let comparison = analysis::compare(base, &copy, None, 0.05).unwrap();
                    assert_eq!(comparison.paired.len(), count);
                    assert!(comparison.old_gap.is_none());
                    assert!(comparison.groups[0].effect.unwrap() < 0.);
                } else {
                    assert_eq!(s.track(Track::Replay).unwrap().mean, Some(1.));
                    first = Some(r);
                }
            }
            let mut changed: Pack = serde_json::from_slice(&original).unwrap();
            changed.families[0].variants[0].reference.push('!');
            assert!(changed.validate().is_err());
            changed.seal().unwrap();
            assert_ne!(changed, serde_json::from_slice::<Pack>(&original).unwrap());
        }
    }
}
