//! The benchmarks of this computer: the list, a new one, and one benchmark
//! before it is used, saved, edited or shared. Opening a file never adds it to
//! the library, runs it or changes the current capture.
use super::*;
use crate::draft::{Draft, Grading};
use crate::icons::{self, Icon};
use crate::reader::passage;
use crate::shell::{Edges, page_bar, page_bar_back, scroll_page};
use crate::writer::{Begin, Outcome, begin, first_line};
use egui::Ui;
use modelshot_core::{
    bench::{Pack, Preset, Rubric},
    listing::unseen,
    study::read_bounded,
};
use modelshot_lang::t;

/// Width of the library and of one benchmark.
const WIDTH: f32 = 920.;
/// More than fifty questions need, and little enough to show in a field.
const MAX_ROWS: u64 = 1024 * 1024;
/// How much of an author or of terms fits beside a name.
const CREDIT: usize = 28;

#[derive(Default)]
pub(super) struct Library {
    /// What the folder holds. Read again after every change.
    saved: Option<Vec<Saved>>,
    /// Choosing how a new benchmark begins.
    beginning: bool,
    pub draft: Option<Draft>,
    pub review: Option<Pack>,
    origin: Origin,
}

/// Where the previewed benchmark comes from, and so where Back leads.
#[derive(Default, PartialEq)]
pub(super) enum Origin {
    #[default]
    File,
    Marketplace,
}

impl Library {
    /// The section about what the page shows now.
    pub fn subject(&self) -> Topic {
        if self.review.is_some() {
            Topic::Preview
        } else if self.beginning {
            Topic::NewBenchmark
        } else if self.draft.is_some() {
            Topic::Editor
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

    pub fn preview(&mut self, pack: Pack, origin: Origin) {
        self.review = Some(pack);
        self.origin = origin;
    }

    /// Back to the list. An unfinished draft stays.
    pub fn leave(&mut self) {
        self.review = None;
        self.beginning &= self.draft.is_some();
    }
}

/// A benchmark file of the library, described by what is in it.
pub(super) struct Saved {
    pub path: PathBuf,
    pub name: String,
    pub version: String,
    /// `None` when the file cannot be used.
    pub questions: Option<usize>,
    author: String,
    terms: String,
    /// Which of its parts it shows, because another entry would look the same.
    apart: [bool; 3],
    changed_ms: u64,
    fingerprint: String,
}

/// An author or terms, short enough for a row.
fn brief(text: &str) -> String {
    let mut letters = text.trim().chars().filter(|c| !unseen(*c));
    let mut line: String = letters.by_ref().take(CREDIT).collect();
    if letters.next().is_some() {
        line.truncate(line.trim_end().len());
        line.push('…');
    }
    line
}

/// Entries that would look the same show what is different in them: the
/// author, then the terms, and only if nothing else helps a mark of the file.
fn tell_apart(saved: &mut [Saved]) {
    for part in 0..3 {
        let looks = saved.iter();
        let looks: Vec<_> = looks
            .map(|s| (s.name.clone(), s.detail(), s.part(part)))
            .collect();
        for (entry, (name, detail, own)) in saved.iter_mut().zip(&looks) {
            entry.apart[part] = looks
                .iter()
                .any(|(n, d, other)| n == name && d == detail && other != own);
        }
    }
}

impl Saved {
    fn read(path: PathBuf) -> Self {
        let changed_ms = path
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_millis() as u64);
        match modelshot_engine::load_pack(&path) {
            Ok(pack) => {
                let credits = pack.manifest.as_ref();
                Self {
                    fingerprint: pack.fingerprint().unwrap_or_default(),
                    questions: Some(pack.families.len()),
                    author: credits.map_or_else(String::new, |m| brief(&m.author)),
                    terms: credits.map_or_else(String::new, |m| brief(&m.license)),
                    apart: [false; 3],
                    name: pack.name,
                    version: pack.version,
                    changed_ms,
                    path,
                }
            }
            Err(_) => Self {
                name: path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into(),
                version: String::new(),
                questions: None,
                author: String::new(),
                terms: String::new(),
                apart: [false; 3],
                changed_ms,
                fingerprint: String::new(),
                path,
            },
        }
    }

    /// The version and the size, beside the name, and what tells the entry
    /// from another one.
    pub fn detail(&self) -> String {
        let Some(n) = self.questions else {
            return "This file cannot be read".into();
        };
        let version = editor::version_name(&self.version);
        let mut detail = format!("{version} · {}", counted(n, "question"));
        for part in (0..3).filter(|i| self.apart[*i]) {
            let part = self.part(part);
            if !part.is_empty() {
                detail = format!("{detail} · {part}");
            }
        }
        detail
    }

    fn part(&self, part: usize) -> String {
        match part {
            0 => self.author.clone(),
            1 => self.terms.clone(),
            _ => {
                let mark = self.fingerprint.get(..6).unwrap_or_default();
                t!("file {mark}", mark)
            }
        }
    }

    /// Whether another entry has the same name, version and size.
    pub fn has_twin(&self) -> bool {
        self.apart.contains(&true)
    }
}

fn rubric_name(rubric: &Rubric) -> &'static str {
    match rubric {
        Rubric::Exact => "Exact text",
        Rubric::JsonFields => "JSON fields",
        Rubric::BbehV1 => "Short answer",
        Rubric::Written { .. } => "Judged by a person",
        Rubric::Rust { .. } => "Rust submission",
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
                ui.label(words(name, Weight::Medium, size::BODY, c.ink));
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
            let row = egui::Id::unique(("pack-question", i));
            let several = f.variants.len() > 1;
            fold(
                ui,
                row,
                &format!("Question {}", i + 1),
                false,
                |ui| {
                    egui::Sides::new().shrink_left().truncate().show(
                        ui,
                        |ui| {
                            let number = (i + 1).to_string();
                            ui.label(words(number, Weight::Medium, size::BODY, c.muted));
                            let line = f.variants.first().map_or("", |v| first_line(&v.prompt));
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
                            format!("level {}", f.difficulty),
                        ];
                        facts.dedup();
                        facts.extend(id.cloned());
                        small(ui, facts.join(" · "));
                        if let Rubric::Written { criteria } = &f.rubric {
                            caption(ui, "What a good answer must do");
                            for c in criteria {
                                hint(ui, format!("• {c}"));
                            }
                        }
                        for (j, e) in f.variants.iter().enumerate() {
                            if several {
                                heading(ui, format!("Version {}", j + 1));
                            }
                            passage(ui, row.with(("prompt", j)), "Question", &e.prompt, None);
                            let id = row.with(("reference", j));
                            passage(ui, id, "Correct answer", &e.reference, None);
                            selectable(ui, |ui| hint(ui, &e.rationale));
                        }
                    });
                },
            );
        }
    });
}

/// What a file is, from its name.
pub(super) fn kind(path: &std::path::Path) -> String {
    let ending = path.extension().unwrap_or_default();
    ending.to_string_lossy().to_lowercase()
}

/// Files that `import_benchmark` reads, or knows a way for.
pub(super) const KINDS: [&str; 8] = [PACK, "csv", "tsv", "txt", "xlsx", "xls", "ods", "numbers"];

/// Text as spreadsheets write it. Older ones use the letters of Windows.
fn decode(bytes: &[u8]) -> String {
    if let Some(rest) = bytes.strip_prefix(&[0xff, 0xfe]) {
        let (pairs, _) = rest.as_chunks::<2>();
        let units = pairs.iter().map(|pair| u16::from_le_bytes(*pair));
        return char::decode_utf16(units)
            .map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER))
            .collect();
    }
    if let Ok(text) = std::str::from_utf8(bytes) {
        return text.to_owned();
    }
    const SIGNS: [char; 32] = [
        '€', ' ', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', ' ', 'Ž', ' ', ' ', '‘',
        '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', ' ', 'ž', 'Ÿ',
    ];
    bytes
        .iter()
        .map(|&b| match b {
            0x80..=0x9f => SIGNS[usize::from(b - 0x80)],
            _ => char::from(b),
        })
        .collect()
}
/// The benchmark that comes with the application as an example.
pub(super) const EXAMPLE: &str = "BIG-Bench Extra Hard";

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

/// A file takes the place of the text on the spreadsheet page.
fn keep_rows(draft: &Draft) -> Result<()> {
    if draft.pending() {
        return Err(
            "Add the questions you pasted or clear their text first. A file would replace them."
                .into(),
        );
    }
    Ok(())
}

impl App {
    pub(super) fn library_page(&mut self, ui: &mut Ui) {
        let shown = if self.library.review.is_some() {
            self.pack_preview(ui)
        } else if let Some(draft) = &mut self.library.draft {
            let outcome = draft.show(ui);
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
            let mut found: Vec<Saved> = match self.home.library() {
                Ok(files) => files.into_iter().map(Saved::read).collect(),
                Err(_) => {
                    let folder = self.home.0.join("benchmarks");
                    let text = format!(
                        "Your library cannot be read. Check that {} is a folder that you can open, then choose Refresh.",
                        folder.display()
                    );
                    self.status = Some((text, true));
                    Vec::new()
                }
            };
            // The newest first, with its earlier versions right after it.
            found.sort_by_key(|s| std::cmp::Reverse(s.changed_ms));
            let mut sorted: Vec<Saved> = Vec::with_capacity(found.len());
            for saved in found {
                let after = sorted.iter().rposition(|s| s.name == saved.name);
                sorted.insert(after.map_or(sorted.len(), |i| i + 1), saved);
            }
            tell_apart(&mut sorted);
            self.library.saved = Some(sorted);
        }
        self.library.saved()
    }

    /// The names and versions that a new file must not repeat.
    fn taken_versions(&mut self) -> Vec<(String, String)> {
        self.saved_benchmarks()
            .iter()
            .map(|s| (s.name.clone(), s.version.clone()))
            .collect()
    }

    /// Ask how a new benchmark begins. An unfinished one stays.
    pub(super) fn write_benchmark(&mut self) {
        self.page = Page::Library;
        self.library.review = None;
        self.library.beginning = true;
    }

    fn begin(&mut self, chosen: Begin) {
        self.status = None;
        let mut draft = match chosen {
            Begin::Back => {
                self.library.beginning = false;
                return;
            }
            Begin::Write(grading) => Draft::new(grading),
            Begin::Example => Draft::example(),
            Begin::Paste => Draft::new(Grading::Final),
        }
        .beside(self.taken_versions());
        match chosen {
            Begin::Paste => draft.pasting(true),
            _ => draft.start(),
        }
        self.library.draft = Some(draft);
    }

    /// Open a file someone shares, or questions from a spreadsheet.
    pub(super) fn import_benchmark(&mut self, path: &std::path::Path) -> Result<()> {
        match kind(path).as_str() {
            "csv" | "tsv" | "txt" => {
                if path.metadata().is_ok_and(|file| file.len() > MAX_ROWS) {
                    return Err("This file is larger than 1 MiB. A benchmark holds up to 50 questions, so keep only their rows.".into());
                }
                let text = decode(&read_bounded(path, MAX_ROWS)?);
                if self.library.draft.is_none() {
                    let saved = self.taken_versions();
                    let mut draft = Draft::new(Grading::Final).beside(saved);
                    draft.pasting(true);
                    self.library.draft = Some(draft);
                }
                if let Some(draft) = &mut self.library.draft {
                    if draft.content.rotating {
                        return Err("A spreadsheet has one version of each question. Switch off “Write several versions of each question” to add it.".into());
                    }
                    keep_rows(draft)?;
                    let name = path.file_stem().unwrap_or_default();
                    draft.pasted(&name.to_string_lossy(), text);
                }
                self.library.review = None;
            }
            "xlsx" | "xls" | "ods" | "numbers" => {
                return Err("Save the spreadsheet as CSV and choose that file, or copy its two columns and paste them in a new benchmark.".into());
            }
            _ => {
                let pack = modelshot_engine::load_pack(path)?;
                self.guard_pack(&pack)?;
                self.library.preview(pack, Origin::File);
            }
        }
        self.status = None;
        self.page = Page::Library;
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
                let draft = self.library.draft.as_mut().ok_or("Open a draft first.")?;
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
                                "Saved to your library. New snapshot uses this version now.".into(),
                                false,
                            ));
                        }
                        self.library.preview(pack, Origin::File);
                        self.library.draft = None;
                        self.library.beginning = false;
                    }
                    Err(gaps) => {
                        let text = gaps.first().map_or("", |gap| &gap.text);
                        return Err(text.into());
                    }
                }
            }
        }
        Ok(())
    }

    fn keep_pack(&mut self, pack: &Pack) -> Result<()> {
        self.guard_pack(pack)?;
        self.home.add_pack(pack)?;
        self.library.reread();
        self.status = Some(("Saved to your library.".into(), false));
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
            ("Benchmark", Topic::Preview),
            |ui| {
                ui.spacing_mut().item_spacing.x = 7.;
                use_pack = primary(ui, "Use in new snapshot")
                    .about(ui, Topic::Preview)
                    .clicked();
                if !kept {
                    save = companion(ui, "Add to library")
                        .about(ui, Topic::Library)
                        .on_hover_text("Keep a copy on this computer.")
                        .clicked();
                }
                edit = companion(ui, "Edit")
                    .about(ui, Topic::Editor)
                    .on_hover_text("Change it or take some of its questions. This version stays.")
                    .clicked();
            },
        );
        scroll_page(ui, "pack-preview", WIDTH, |ui| {
            ui.spacing_mut().item_spacing.y = space::S;
            selectable(ui, |ui| headline(ui, &pack.name));
            ui.label(words(
                format!(
                    "{} · {}",
                    editor::version_name(&pack.version),
                    counted(pack.families.len(), "question")
                ),
                Weight::Medium,
                size::BODY,
                c.secondary,
            ));
            if let Some(m) = &pack.manifest {
                selectable(ui, |ui| hint(ui, format!("{} · {}", m.author, m.license)));
            }
            hint(
                ui,
                if pack.fixed() {
                    "Each snapshot asks the same questions."
                } else {
                    "Each snapshot repeats one version of every question and asks another one that changes. The versions should be equally hard."
                },
            );
            ui.add_space(space::XS);
            if let Some(m) = &pack.manifest {
                let source = ("Source and verification", Topic::Preview);
                disclosure(ui, "pack-source", source, |ui| {
                    selectable(ui, |ui| {
                        hint(ui, &m.source);
                        hint(
                            ui,
                            format!(
                                "{} · Sampling seed {}",
                                m.selection,
                                m.seed
                                    .map_or_else(|| "unspecified".into(), |x| x.to_string())
                            ),
                        );
                        ui.label(mono(format!("Verified SHA-256 · {}", m.sha256), c.ink));
                    });
                    hint(ui, "Check authorship and redistribution rights separately.");
                });
            } else {
                callout(
                    ui,
                    Tone::Warn,
                    "This file has no checksum of its own. Check the author and the terms of reuse.",
                );
            }
            let copy = ("Share a copy", Topic::ExportPack);
            disclosure(ui, "pack-share", copy, |ui| {
                callout_with(
                    ui,
                    Tone::Warn,
                    "The file includes every question, answer, explanation and criterion. Check for private text and reuse restrictions.",
                    |ui| {
                        ui.horizontal(|ui| {
                            share = secondary(ui, "Export benchmark…")
                                .about(ui, Topic::ExportPack)
                                .clicked();
                            publish = accounts
                                && secondary(ui, "Publish to the marketplace…")
                                    .about(ui, Topic::Publish)
                                    .clicked();
                        });
                    },
                );
            });
            section(ui, ("Questions", Topic::Preview));
            help::about(ui, Topic::Preview, |ui| pack_questions(ui, &pack));
        });
        if share {
            self.action = Some(Action::Dialog(Picker::ExportPack));
        }
        if publish {
            self.publish(pack.clone());
            self.library.review = Some(pack);
            return Ok(());
        }
        if edit {
            self.status = None;
            if let Some(draft) = self.library.draft.as_mut().filter(|d| d.changed()) {
                // Back at the unfinished one, with the question on screen.
                draft.ask();
                self.library.review = None;
                return Ok(());
            }
            let saved = self.taken_versions();
            self.library.draft = Some(Draft::edit(pack).beside(saved));
            return Ok(());
        }
        let done = if save {
            self.keep_pack(&pack)
        } else if use_pack {
            self.guard_pack(&pack).map(|()| {
                self.status = None;
                self.editor.use_pack(pack.clone());
                self.page = Page::New;
            })
        } else {
            Ok(())
        };
        if !back {
            self.library.review = Some(pack);
        }
        if back && self.library.origin == Origin::Marketplace {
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
            |ui| titled(ui, "Benchmarks", Topic::Benchmarks),
            |ui| {
                ui.spacing_mut().item_spacing.x = 7.;
                create = primary(ui, "New benchmark")
                    .about(ui, Topic::NewBenchmark)
                    .on_hover_text("Write your own questions, or paste them from a spreadsheet.")
                    .clicked();
                import = Push::new(Look::Secondary, "Import benchmark…")
                    .icon(Icon::Folder)
                    .height(CONTROL + 2.)
                    .show(ui)
                    .about(ui, Topic::ImportPack)
                    .on_hover_text(
                        "Open a file someone shared, or a CSV file with questions. You see it before anything is added.",
                    )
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
                "A benchmark is a list of questions with their answers. Every model can take it, and the same model can take it again later.",
            );
            section(ui, ("Built in", Topic::BuiltIn));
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
                "Generated questions on programming, math, reasoning, instructions and context. Choosing one opens a new snapshot with it.",
            );
            ui.add_space(space::M);
            egui::Sides::new().height(CONTROL).show(
                ui,
                |ui| headed(ui, "Your library", Topic::Library),
                |ui| {
                    browse = secondary(ui, "Browse the marketplace")
                        .about(ui, Topic::Marketplace)
                        .clicked();
                    refresh = quiet(ui, "Refresh")
                        .about(ui, Topic::Library)
                        .on_hover_text("Read the library folder again.")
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
                            "No benchmarks of your own yet",
                            Weight::Medium,
                            size::BODY,
                            c.ink,
                        ));
                        hint(
                            ui,
                            "Write one with New benchmark, or import a file that someone shared with you.",
                        );
                    });
                none.response.about(ui, Topic::Library);
            } else {
                let rows = |ui: &mut Ui| {
                    for (i, saved) in saved.iter().enumerate() {
                        if i > 0 {
                            list_divider(ui);
                        }
                        let id = egui::Id::unique(("library-file", &saved.path));
                        let age = match saved.changed_ms {
                            0 => String::new(),
                            ms => ago(ms, now),
                        };
                        if pack_row(ui, id, &saved.name, &saved.detail(), &age) {
                            open = Some(saved.path.clone());
                        }
                    }
                };
                help::about(ui, Topic::Library, |ui| list(ui, rows));
            }
            section(ui, ("Public example", Topic::PublicExample));
            let public = |ui: &mut Ui| {
                example = pack_row(
                    ui,
                    egui::Id::unique("library-example"),
                    EXAMPLE,
                    "30 questions",
                    "",
                );
            };
            help::about(ui, Topic::PublicExample, |ui| list(ui, public));
            hint(
                ui,
                "An unofficial selection from a public benchmark: arithmetic in several steps, positions in space and order in time. A model may have seen public questions before.",
            );
        });
        if refresh {
            self.library.reread();
        }
        if browse {
            self.navigate(Page::Marketplace);
        }
        if let Some(preset) = preset {
            self.navigate(Page::New);
            self.editor.use_preset(preset);
        }
        if let Some(path) = open {
            let pack = modelshot_engine::load_pack(&path)?;
            self.library.preview(pack, Origin::File);
        }
        if example {
            let pack: Pack =
                serde_json::from_str(include_str!("../../../examples/bbeh-30.modelshot-pack"))?;
            pack.validate()?;
            self.library.preview(pack, Origin::File);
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
        let public: Pack =
            serde_json::from_str(include_str!("../../../examples/bbeh-30.modelshot-pack")).unwrap();
        public.validate().unwrap();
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

    #[test]
    fn a_file_from_any_spreadsheet_keeps_its_accents() {
        for bytes in [
            "¿Año?;1 €".as_bytes().to_vec(),
            b"\xbfA\xf1o?;1 \x80".to_vec(),
            [0xff, 0xfe]
                .into_iter()
                .chain("¿Año?;1 €".encode_utf16().flat_map(u16::to_le_bytes))
                .collect(),
        ] {
            assert_eq!(decode(&bytes), "¿Año?;1 €", "{bytes:?}");
        }
    }
}
