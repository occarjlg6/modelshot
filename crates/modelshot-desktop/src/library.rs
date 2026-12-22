//! Drafts are separate from validated, shareable selections. Opening a file
//! never adds it to the library, runs it or changes the current capture.
use super::*;
use crate::icons::{self, Icon};
use crate::reader::passage;
use crate::shell::{Edges, page_bar, page_bar_back, scroll_page};
use egui::{Align, Layout, Role, Ui, WidgetInfo};
use modelshot_core::bench::{Example, Family, Manifest, Pack, Preset, Rubric};

/// Width of the library, the preview and the editor.
const WIDTH: f32 = 920.;

#[derive(Default)]
pub(super) struct Library {
    pub files: Option<Vec<PathBuf>>,
    draft: Option<Draft>,
    pub review: Option<Pack>,
    origin: Origin,
    /// Editing the previewed benchmark would discard the open draft, and the
    /// author has not confirmed it yet.
    replace: bool,
}

/// Where the previewed benchmark comes from, and so where Back leads.
#[derive(Default, PartialEq)]
pub(super) enum Origin {
    #[default]
    File,
    Draft,
    Marketplace,
}

impl Library {
    pub fn preview(&mut self, pack: Pack, origin: Origin) {
        self.review = Some(pack);
        self.origin = origin;
        self.replace = false;
    }
}

struct Draft {
    pack: Pack,
    checked: Vec<bool>,
    serial: usize,
    view: View,
}

/// Presentation state of the draft editor. It never reaches the pack.
#[derive(Default)]
struct View {
    /// The author asked to leave and has not confirmed yet.
    discard: bool,
    /// Stable identities for the open rows, so they survive reordering.
    keys: Vec<usize>,
    next: usize,
    /// Separates the rows of this draft from those of an earlier one.
    token: usize,
}

enum Outcome {
    Stay,
    Preview,
    Discard,
}

fn empty() -> Example {
    Example {
        prompt: String::new(),
        reference: String::new(),
        rationale: String::new(),
    }
}
fn ids(n: usize) -> Vec<String> {
    (1..=n).map(|i| format!("item-{i}")).collect()
}

impl Draft {
    fn new(fixed: bool) -> Self {
        let mut d = Self {
            pack: Pack {
                name: "my-benchmark".into(),
                version: "1".into(),
                families: Vec::new(),
                manifest: Some(Manifest {
                    schema: 1,
                    fixed,
                    author: "Local author".into(),
                    license: "Private".into(),
                    source: "Original".into(),
                    selection: "Manual".into(),
                    ..Default::default()
                }),
            },
            checked: Vec::new(),
            serial: 0,
            view: View::default(),
        };
        d.add();
        d
    }
    fn edit(mut pack: Pack) -> Self {
        let n = pack.families.len();
        let fingerprint = pack.fingerprint().unwrap_or_default();
        let m = pack.manifest.get_or_insert_with(|| Manifest {
            schema: 1,
            ids: ids(n),
            author: "Unknown".into(),
            license: "Check original terms".into(),
            source: "Legacy private pack".into(),
            ..Default::default()
        });
        m.selection = format!("Manual selection or edit from SHA-256 {fingerprint}");
        m.sha256.clear();
        Self {
            pack,
            checked: vec![true; n],
            serial: n,
            view: View::default(),
        }
    }
    fn add(&mut self) {
        if let Some(m) = &mut self.pack.manifest {
            loop {
                self.serial += 1;
                let id = format!("item-{}", self.serial);
                if !m.ids.contains(&id) {
                    m.ids.push(id);
                    break;
                }
            }
            self.pack.families.push(Family {
                category: "reasoning".into(),
                skill: "custom".into(),
                difficulty: 2,
                rubric: Rubric::Exact,
                variants: vec![empty(); if m.fixed { 1 } else { 3 }],
            });
            self.checked.push(true);
        }
    }

    fn selection(&self) -> Result<Pack> {
        let mut pack = self.pack.clone();
        let m = pack.manifest.as_mut().ok_or("Missing metadata")?;
        for (i, &selected) in self.checked.iter().enumerate().rev() {
            if !selected {
                m.ids.remove(i);
                pack.families.remove(i);
            }
        }
        if pack.families.is_empty() {
            return Err("Select at least one problem.".into());
        }
        pack.seal()?;
        Ok(pack)
    }

    fn show(&mut self, ui: &mut Ui) -> Outcome {
        static DRAFTS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);
        if self.view.token == 0 {
            self.view.token = DRAFTS.fetch_add(1, Ordering::Relaxed);
        }
        self.view.keys.truncate(self.checked.len());
        while self.view.keys.len() < self.checked.len() {
            self.view.keys.push(self.view.next);
            self.view.next += 1;
        }
        let mut outcome = Outcome::Stay;
        let back = page_bar_back(
            ui,
            Edges::column(ui, WIDTH),
            |ui| title(ui, "Edit benchmark"),
            |ui| {
                if primary(ui, "Validate and preview").clicked() {
                    outcome = Outcome::Preview;
                }
            },
        );
        self.view.discard |= back;
        let mut add = false;
        scroll_page(ui, ("draft", self.view.token), WIDTH, |ui| {
            ui.spacing_mut().item_spacing.y = space::S;
            if self.view.discard {
                callout_with(
                    ui,
                    Tone::Warn,
                    "Discard this draft? Edits that were not added to the library are lost.",
                    |ui| {
                        ui.horizontal(|ui| {
                            if secondary(ui, "Discard draft").clicked() {
                                outcome = Outcome::Discard;
                            }
                            if quiet(ui, "Keep editing").clicked() {
                                self.view.discard = false;
                            }
                        });
                    },
                );
            }
            add = self.form(ui, &mut outcome);
        });
        if add {
            self.add();
        }
        outcome
    }

    /// Everything below the page bar. True to append a problem.
    fn form(&mut self, ui: &mut Ui, outcome: &mut Outcome) -> bool {
        let c = colors(ui);
        let Some(m) = &mut self.pack.manifest else {
            return false;
        };
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = space::M;
            cell(ui, 320., "Name", |ui| {
                ui.add(input(&mut self.pack.name).desired_width(f32::INFINITY));
            });
            cell(ui, 110., "Version", |ui| {
                ui.add(input(&mut self.pack.version).desired_width(f32::INFINITY));
            });
        });
        small(
            ui,
            "Names, versions, IDs, categories and skills use 1–64 letters (ASCII), digits, hyphens, underscores or dots. Save edits under a new version.",
        );
        disclosure(
            ui,
            ("draft-credits", self.view.token),
            "Credits and reuse terms",
            |ui| {
                for (title, value) in [
                    ("Author / credits", &mut m.author),
                    ("Source", &mut m.source),
                    ("Reuse terms", &mut m.license),
                    ("Selection", &mut m.selection),
                ] {
                    field(ui, title, |ui| {
                        // One paragraph that wraps, because the end of a source
                        // or of a checksum matters as much as its start.
                        let width = 460_f32.min(ui.available_width());
                        let area = text_area(value, 1).desired_width(width);
                        if ui.add(area.return_key(None)).changed() {
                            *value = value.replace('\n', " ");
                        }
                    });
                }
            },
        );
        section(ui, "Problems");
        hint(
            ui,
            if m.fixed {
                "Fixed problems, Replay only. Every selected problem is asked in every snapshot."
            } else {
                "Families of variants, for Replay and Fresh. One variant repeats and another is drawn fresh."
            },
        );
        ui.horizontal(|ui| {
            ui.label(words(
                format!(
                    "{} of {} selected",
                    self.checked.iter().filter(|v| **v).count(),
                    self.checked.len()
                ),
                Weight::Medium,
                size::BODY,
                c.secondary,
            ));
            if quiet(ui, "Select all").clicked() {
                self.checked.fill(true);
            }
            if quiet(ui, "Clear selection").clicked() {
                self.checked.fill(false);
            }
        });
        let mut remove = None;
        let mut move_up = None;
        let single = self.checked.len() == 1;
        let token = self.view.token;
        list(ui, |ui| {
            for (i, f) in self.pack.families.iter_mut().enumerate() {
                if i > 0 {
                    list_divider(ui);
                }
                let key = self.view.keys[i];
                let name = m.ids[i].clone();
                let detail = format!(
                    "{} / {}  ·  {} {}",
                    f.category,
                    f.skill,
                    f.variants.len(),
                    if f.variants.len() == 1 {
                        "variant"
                    } else {
                        "variants"
                    }
                );
                let checked = &mut self.checked[i];
                ui.push_id(("problem", token, key), |ui| {
                    fold(
                        ui,
                        ui.scope_id().with("fold"),
                        &name,
                        single,
                        |ui| {
                            let include = ui
                                .checkbox(checked, "")
                                .on_hover_text("Include this problem in the validated selection");
                            include.widget_info(|| {
                                let name = format!("Include {name}");
                                WidgetInfo::selected(Role::CheckBox, true, *checked, name)
                            });
                            ui.label(mono(&name, c.ink));
                            small(ui, detail);
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if icon_button(ui, Icon::Close, "Remove").clicked() {
                                    remove = Some(i);
                                }
                                if i > 0 && icon_button(ui, Icon::Up, "Move up").clicked() {
                                    move_up = Some(i);
                                }
                            });
                        },
                        |ui| {
                            list_detail(ui, |ui| {
                                problem_fields(ui, &mut m.ids[i], m.fixed, f);
                            });
                        },
                    );
                });
            }
        });
        if let Some(i) = remove {
            self.pack.families.remove(i);
            m.ids.remove(i);
            self.checked.remove(i);
            self.view.keys.remove(i);
        } else if let Some(i) = move_up {
            self.pack.families.swap(i, i - 1);
            m.ids.swap(i, i - 1);
            self.checked.swap(i, i - 1);
            self.view.keys.swap(i, i - 1);
        }
        ui.add_space(space::XS);
        let mut add = false;
        ui.horizontal(|ui| {
            add = self.checked.len() < 50
                && Push::new(Look::Secondary, "Add problem")
                    .icon(Icon::Plus)
                    .show(ui)
                    .clicked();
            if quiet(ui, "Preview selected problems").clicked() {
                *outcome = Outcome::Preview;
            }
        });
        add
    }
}

fn problem_fields(ui: &mut Ui, id: &mut String, fixed: bool, f: &mut Family) {
    ui.spacing_mut().item_spacing.y = 7.;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = space::M;
        for (label, text) in [
            ("ID", id),
            ("Category", &mut f.category),
            ("Skill", &mut f.skill),
        ] {
            cell(ui, if label == "ID" { 220. } else { 150. }, label, |ui| {
                ui.add(input(text).desired_width(f32::INFINITY));
            });
        }
        cell(ui, 100., "Level", |ui| {
            number(ui, &mut f.difficulty, 1..=3, 1.);
        });
    });
    caption(ui, "Grading");
    let current = match f.rubric {
        Rubric::Exact => 0,
        Rubric::JsonFields => 1,
        Rubric::BbehV1 => 2,
        Rubric::Written { .. } => 3,
        Rubric::Rust { .. } => 4,
    };
    let mut choice = current;
    segmented(
        ui,
        &mut choice,
        &[
            (0, "Exact".into()),
            (1, "JSON fields".into()),
            (2, "BBEH v1".into()),
            (3, "Written review".into()),
        ],
    );
    if choice != current {
        f.rubric = match choice {
            0 => Rubric::Exact,
            1 => Rubric::JsonFields,
            2 => Rubric::BbehV1,
            _ => Rubric::Written {
                criteria: vec![String::new()],
            },
        };
    }
    match &mut f.rubric {
        Rubric::Written { criteria } => {
            hint(ui, "One criterion per field. Requires review.");
            for c in criteria.iter_mut() {
                ui.add(input(c).desired_width(f32::INFINITY));
            }
            ui.horizontal(|ui| {
                if criteria.len() < 12 && secondary(ui, "Add criterion").clicked() {
                    criteria.push(String::new());
                }
                if criteria.len() > 1 && quiet(ui, "Remove last criterion").clicked() {
                    criteria.pop();
                }
            });
        }
        Rubric::JsonFields => hint(
            ui,
            "Use a JSON reference object with 1–12 keys. All variants need the same keys.",
        ),
        Rubric::BbehV1 => hint(
            ui,
            "Uses the BBEH final-answer extraction and normalization rules.",
        ),
        _ => hint(ui, "Require the exact reference, including whitespace."),
    }
    let mut delete = None;
    for (j, e) in f.variants.iter_mut().enumerate() {
        if !fixed {
            ui.add_space(space::XS);
            ui.horizontal(|ui| {
                heading(ui, format!("Variant {}", j + 1));
                if quiet(ui, "Remove variant").clicked() {
                    delete = Some(j);
                }
            });
        }
        let area = |ui: &mut Ui, text: &mut String, rows| {
            ui.add(text_area(text, rows).font(egui::TextStyle::Monospace));
        };
        field(ui, "Prompt sent to model", |ui| area(ui, &mut e.prompt, 3));
        let mut other = |ui: &mut Ui, i| match i {
            0 => field(ui, "Reference (private during evaluation)", |ui| {
                area(ui, &mut e.reference, 2);
            }),
            _ => field(ui, "Explanation", |ui| area(ui, &mut e.rationale, 2)),
        };
        if ui.available_width() >= 560. {
            beside(ui, 2, space::M, other);
        } else {
            other(ui, 0);
            other(ui, 1);
        }
    }
    if let Some(j) = delete {
        f.variants.remove(j);
    }
    if !fixed && f.variants.len() < 128 && secondary(ui, "Add variant").clicked() {
        f.variants.push(empty());
    }
}

fn rubric_name(rubric: &Rubric) -> String {
    match rubric {
        Rubric::Exact => "Exact match".into(),
        Rubric::JsonFields => "JSON fields".into(),
        Rubric::BbehV1 => "BBEH v1".into(),
        Rubric::Written { criteria } => {
            format!("Written review · {} criteria", criteria.len())
        }
        Rubric::Rust { .. } => "Rust submission".into(),
    }
}

/// A benchmark file that opens its preview.
fn pack_row(ui: &mut Ui, id: egui::Id, name: &str, detail: &str) -> bool {
    let c = colors(ui);
    row(ui, id, name, |ui| {
        icons::icon(ui, Icon::Benchmarks, 16., c.secondary);
        ui.add(egui::Label::new(words(name, Weight::Medium, size::BODY, c.ink)).truncate());
        small(ui, detail);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            icons::icon(ui, Icon::Forward, 14., c.muted);
        });
    })
    .on_hover_cursor(egui::CursorIcon::PointingHand)
    .clicked()
}

/// Every problem of a benchmark file, closed until it is needed.
fn pack_problems(ui: &mut Ui, pack: &Pack) {
    let c = colors(ui);
    list(ui, |ui| {
        for (i, f) in pack.families.iter().enumerate() {
            if i > 0 {
                list_divider(ui);
            }
            let id = pack
                .manifest
                .as_ref()
                .map_or_else(|| format!("#{}", i + 1), |m| m.ids[i].clone());
            let row = egui::Id::unique(("pack-problem", i));
            fold(
                ui,
                row,
                &id,
                false,
                |ui| {
                    ui.label(mono(&id, c.ink));
                    small(
                        ui,
                        format!("{} / {}", readable(&f.category), readable(&f.skill)),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        small(
                            ui,
                            format!(
                                "level {}, {}",
                                f.difficulty,
                                counted(f.variants.len(), "variant")
                            ),
                        );
                    });
                },
                |ui| {
                    list_detail(ui, |ui| {
                        hint(ui, format!("Grading · {}", rubric_name(&f.rubric)));
                        if let Rubric::Written { criteria } = &f.rubric {
                            for c in criteria {
                                hint(ui, format!("• {c}"));
                            }
                        }
                        for (j, e) in f.variants.iter().enumerate() {
                            passage(ui, row.with(("prompt", j)), "Prompt", &e.prompt, None);
                            passage(
                                ui,
                                row.with(("reference", j)),
                                "Reference",
                                &e.reference,
                                None,
                            );
                            selectable(ui, |ui| hint(ui, &e.rationale));
                        }
                    });
                },
            );
        }
    });
}

impl App {
    pub(super) fn library_page(&mut self, ui: &mut Ui) {
        let shown = if self.library.review.is_some() {
            self.pack_preview(ui)
        } else if let Some(draft) = &mut self.library.draft {
            let outcome = draft.show(ui);
            self.draft_outcome(outcome)
        } else {
            self.library_list(ui)
        };
        if let Err(e) = shown {
            self.status = Some((e.to_string(), true));
        }
    }

    fn draft_outcome(&mut self, outcome: Outcome) -> Result<()> {
        match outcome {
            Outcome::Discard => self.library.draft = None,
            Outcome::Preview => {
                let draft = self.library.draft.as_ref().ok_or("Open a draft first.")?;
                let selection = draft.selection()?;
                self.guard_pack(&selection)?;
                self.library.preview(selection, Origin::Draft);
            }
            Outcome::Stay => {}
        }
        Ok(())
    }

    /// A benchmark file before it is used, saved, edited or shared.
    fn pack_preview(&mut self, ui: &mut Ui) -> Result<()> {
        let Some(pack) = &self.library.review else {
            return Ok(());
        };
        let c = colors(ui);
        let mut edit = false;
        let mut discard = false;
        let mut save = false;
        let mut use_pack = false;
        let mut share = false;
        let back = page_bar_back(
            ui,
            Edges::column(ui, WIDTH),
            |ui| title(ui, "Benchmark"),
            |ui| {
                ui.spacing_mut().item_spacing.x = 7.;
                use_pack = primary(ui, "Use in new snapshot").clicked();
                save = companion(ui, "Add to library")
                    .on_hover_text("Keep this version in your local library.")
                    .clicked();
                edit = companion(ui, "Edit or select subset").clicked();
            },
        );
        let replace = &mut self.library.replace;
        scroll_page(ui, "pack-preview", WIDTH, |ui| {
            ui.spacing_mut().item_spacing.y = space::S;
            if *replace {
                callout_with(
                    ui,
                    Tone::Warn,
                    "You have an unfinished collection. Editing this one discards it.",
                    |ui| {
                        if secondary(ui, "Discard it and edit this one").clicked() {
                            discard = true;
                            edit = true;
                        }
                        if quiet(ui, "Keep it").clicked() {
                            *replace = false;
                        }
                    },
                );
            }
            selectable(ui, |ui| headline(ui, &pack.name));
            ui.horizontal_wrapped(|ui| {
                ui.label(words(
                    format!("v{} · {} problems", pack.version, pack.families.len()),
                    Weight::Medium,
                    size::BODY,
                    c.secondary,
                ));
                tag(
                    ui,
                    if pack.fixed() { "Fixed" } else { "Rotating" },
                    Tone::Neutral,
                );
            });
            if let Some(m) = &pack.manifest {
                selectable(ui, |ui| hint(ui, format!("{} · {}", m.author, m.license)));
            }
            hint(
                ui,
                if pack.fixed() {
                    "Replay only. Every selected problem runs in every snapshot."
                } else {
                    "One Replay and one Fresh task per family. Check variants for equivalent difficulty."
                },
            );
            ui.add_space(space::XS);
            if let Some(m) = &pack.manifest {
                disclosure(ui, "pack-source", "Source and verification", |ui| {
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
                    "Legacy pack · no embedded digest. Check author and redistribution terms.",
                );
            }
            disclosure(ui, "pack-share", "Share a copy", |ui| {
                callout_with(
                    ui,
                    Tone::Warn,
                    "Shared files include prompts, references, explanations and criteria. Check for private text and reuse restrictions.",
                    |ui| share = secondary(ui, "Export pack…").clicked(),
                );
            });
            section(ui, "Problems");
            pack_problems(ui, pack);
        });
        if share {
            self.action = Some(Action::Dialog(Picker::ExportPack));
        }
        if save || use_pack {
            self.guard_pack(pack)?;
            if save {
                self.home.add_pack(pack)?;
                self.library.files = None;
                self.status = Some(("Saved to the local library.".into(), false));
            }
            if use_pack {
                self.editor.use_pack(pack.clone());
                self.page = Page::New;
            }
        }
        if edit {
            let other = self.library.draft.is_some() && self.library.origin != Origin::Draft;
            if other && !discard {
                self.library.replace = true;
            } else {
                self.library.draft = self.library.review.take().map(Draft::edit);
            }
        }
        if back {
            self.library.review = None;
            if self.library.origin == Origin::Marketplace {
                self.page = Page::Marketplace;
            }
        }
        Ok(())
    }

    fn library_list(&mut self, ui: &mut Ui) -> Result<()> {
        let mut create = None;
        let mut import = false;
        page_bar(
            ui,
            Edges::column(ui, WIDTH),
            |ui| title(ui, "Benchmarks"),
            |ui| {
                ui.spacing_mut().item_spacing.x = 7.;
                if primary(ui, "New collection")
                    .on_hover_text("A fixed set of problems, asked again in every snapshot.")
                    .clicked()
                {
                    create = Some(true);
                }
                if companion(ui, "New rotating collection")
                    .on_hover_text("Use variants for Replay and Fresh.")
                    .clicked()
                {
                    create = Some(false);
                }
                import = Push::new(Look::Secondary, "Import pack…")
                    .icon(Icon::Folder)
                    .height(CONTROL + 2.)
                    .show(ui)
                    .on_hover_text(
                        "Open a shared benchmark file. It is previewed before anything is added.",
                    )
                    .clicked();
            },
        );
        if let Some(fixed) = create {
            self.library.draft = Some(Draft::new(fixed));
        }
        if import {
            self.action = Some(Action::Dialog(Picker::ImportPack));
        }
        if self.library.files.is_none() {
            self.library.files = Some(self.home.library()?);
        }
        let mut refresh = false;
        let mut browse = false;
        let mut open = None;
        let mut example = false;
        let mut preset = None;
        let files = self.library.files.as_deref().unwrap_or_default();
        scroll_page(ui, "library", WIDTH, |ui| {
            let c = colors(ui);
            ui.spacing_mut().item_spacing.y = space::S;
            hint(
                ui,
                "Question sets you can run against any model. Preview questions locally before choosing a model.",
            );
            section(ui, "Built in");
            list(ui, |ui| {
                let all = [Preset::Quick, Preset::Standard, Preset::Thorough];
                for (i, option) in all.into_iter().enumerate() {
                    if i > 0 {
                        list_divider(ui);
                    }
                    let (name, detail) = editor::preset_label(option, 0);
                    let id = egui::Id::unique(("built-in", name));
                    if pack_row(ui, id, name, &detail) {
                        preset = Some(option);
                    }
                }
            });
            hint(
                ui,
                "Generated questions on programming, math, reasoning, instructions and context. Choosing one opens a new snapshot with it.",
            );
            ui.add_space(space::M);
            egui::Sides::new().height(CONTROL).show(
                ui,
                |ui| heading(ui, "Your library"),
                |ui| {
                    browse = secondary(ui, "Browse the marketplace").clicked();
                    refresh = quiet(ui, "Refresh")
                        .on_hover_text("Read the library folder again.")
                        .clicked();
                },
            );
            if files.is_empty() {
                egui::Frame::new()
                    .fill(c.sunken)
                    .corner_radius(RADIUS_LARGE)
                    .inner_margin(18)
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.label(words(
                            "No saved benchmarks yet",
                            Weight::Medium,
                            size::BODY,
                            c.ink,
                        ));
                        hint(
                            ui,
                            "Use Add to library from a preview to keep a local version.",
                        );
                    });
            } else {
                list(ui, |ui| {
                    for (i, path) in files.iter().enumerate() {
                        if i > 0 {
                            list_divider(ui);
                        }
                        let name = path.file_name().unwrap_or_default().to_string_lossy();
                        let id = egui::Id::unique(("library-file", path));
                        if pack_row(ui, id, &name, "") {
                            open = Some(path.clone());
                        }
                    }
                });
            }
            section(ui, "Public example");
            list(ui, |ui| {
                example = pack_row(
                    ui,
                    egui::Id::unique("library-example"),
                    "BBEH · Modelshot subset",
                    "30 problems",
                );
            });
            hint(
                ui,
                "10 each of multi-step arithmetic, spatial reasoning and temporal sequences. Unofficial fixed subset. Public material can be familiar to a model.",
            );
        });
        if refresh {
            self.library.files = None;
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
        if let Some(key) = self.editor.key()? {
            key.check(pack)?;
        }
        self.guard_download(pack)
    }

    /// The same without the key of the form, which can be half typed when a
    /// download ends.
    pub(super) fn guard_download(&self, pack: &Pack) -> Result<()> {
        modelshot_engine::ensure_private(pack)?;
        if let Some(key) = self.timer.as_ref().and_then(|t| t.key.as_ref()) {
            key.check(pack)?;
        }
        Ok(())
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
            draft.checked.fill(false);
            draft.checked[..count].fill(true);
            let pack = draft.selection().unwrap();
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
    fn fixed_and_rotating_editor_require_valid_problems() {
        for fixed in [true, false] {
            let mut d = Draft::new(fixed);
            assert!(d.selection().is_err());
            for (i, e) in d.pack.families[0].variants.iter_mut().enumerate() {
                e.prompt = format!("Return {i}");
                e.reference = i.to_string();
                e.rationale = "Copy the digit".into();
            }
            let p = d.selection().unwrap();
            let plan = Plan::new(
                Settings {
                    pack: Some(p),
                    ..Default::default()
                },
                26,
                1,
            )
            .unwrap();
            assert_eq!(plan.requests(), if fixed { 1 } else { 2 });
            d.checked.fill(false);
            assert!(d.selection().is_err());
        }
    }
}
