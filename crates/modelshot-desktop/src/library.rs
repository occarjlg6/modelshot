//! Drafts are separate from validated, shareable selections. Opening a file
//! never adds it to the library, runs it or changes the current capture.
use super::*;
use crate::icons::Icon;
use egui::{Align, Layout, RichText, Ui};
use modelshot_core::bench::{Example, Family, Manifest, Pack, Rubric};

#[derive(Default)]
pub(super) struct Library {
    files: Option<Vec<PathBuf>>,
    draft: Option<Draft>,
    pub review: Option<Pack>,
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
        let Some(m) = &mut self.pack.manifest else {
            return Outcome::Stay;
        };
        let mut outcome = Outcome::Stay;
        if icon_button(ui, Icon::Back, "All benchmarks", false)
            .on_hover_text("Leave this draft")
            .clicked()
        {
            self.view.discard = true;
        }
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
        page_header(ui, "Edit benchmark", |ui| {
            if primary(ui, "Validate and preview").clicked() {
                outcome = Outcome::Preview;
            }
        });
        ui.horizontal_wrapped(|ui| {
            tag(
                ui,
                if m.fixed {
                    "Fixed problems · Replay only"
                } else {
                    "Families · Replay and Fresh"
                },
                Tone::Neutral,
            );
            hint(
                ui,
                if m.fixed {
                    "Every selected problem is asked in every snapshot."
                } else {
                    "Each problem holds several variants. One repeats and another is drawn fresh."
                },
            );
        });
        ui.add_space(space::XS);
        card(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = space::M;
                cell(ui, 300., "Name", |ui| {
                    ui.add(input(&mut self.pack.name).desired_width(f32::INFINITY));
                });
                cell(ui, 120., "Version", |ui| {
                    ui.add(input(&mut self.pack.version).desired_width(f32::INFINITY));
                });
            });
            hint(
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
                            ui.add(input(value).desired_width(460_f32.min(ui.available_width())));
                        });
                    }
                },
            );
        });
        section(ui, "Problems");
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(format!(
                    "{} of {} selected",
                    self.checked.iter().filter(|v| **v).count(),
                    self.checked.len()
                ))
                .color(SECONDARY),
            );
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
                        single,
                        |ui| {
                            ui.checkbox(checked, "")
                                .on_hover_text("Include this problem in the validated selection");
                            ui.label(mono(name));
                            ui.label(RichText::new(detail).size(13.).color(MUTED));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if quiet(ui, "Remove").clicked() {
                                    remove = Some(i);
                                }
                                if i > 0 && quiet(ui, "Move up").clicked() {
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
            add = self.checked.len() < 50 && secondary(ui, "Add problem").clicked();
            if secondary(ui, "Preview selected problems").clicked() {
                outcome = Outcome::Preview;
            }
        });
        if add {
            self.add();
        }
        outcome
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
        cell(ui, 70., "Level", |ui| {
            number(ui, &mut f.difficulty, 1..=3);
        });
    });
    field_label(ui, "Grading");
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
                ui.label(
                    RichText::new(format!("Variant {}", j + 1))
                        .size(15.)
                        .color(INK),
                );
                if quiet(ui, "Remove variant").clicked() {
                    delete = Some(j);
                }
            });
        }
        for (title, text) in [
            ("Prompt sent to model", &mut e.prompt),
            ("Reference (private during evaluation)", &mut e.reference),
            ("Explanation", &mut e.rationale),
        ] {
            field(ui, title, |ui| {
                ui.add(text_area(text, 2).font(egui::TextStyle::Monospace));
            });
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

impl App {
    pub(super) fn library_page(&mut self, ui: &mut Ui) {
        if let Err(e) = self.show_library(ui) {
            self.status = Some((e.to_string(), true));
        }
    }

    fn show_library(&mut self, ui: &mut Ui) -> Result<()> {
        if let Some(pack) = &self.library.review {
            let mut edit = false;
            let mut save = false;
            let mut use_pack = false;
            let back = icon_button(ui, Icon::Back, "Back", false).clicked();
            selectable(ui, |ui| title(ui, &pack.name));
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(format!(
                        "v{} · {} problems",
                        pack.version,
                        pack.families.len()
                    ))
                    .color(SECONDARY),
                );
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
                    "Replay only · every selected problem runs."
                } else {
                    "One Replay and one Fresh task per family. Check variants for equivalent difficulty."
                },
            );
            ui.add_space(space::XS);
            ui.horizontal_wrapped(|ui| {
                use_pack = primary(ui, "Use in new snapshot").clicked();
                save = companion(ui, "Add to library")
                    .on_hover_text("Keep this version in your local library.")
                    .clicked();
                edit = companion(ui, "Edit or select subset").clicked();
            });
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
                        ui.label(mono(format!("Verified SHA-256 · {}", m.sha256)));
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
                    |ui| {
                        if secondary(ui, "Export pack…").clicked() {
                            self.action = Some(Action::Dialog(Picker::ExportPack));
                        }
                    },
                );
            });
            section(ui, "Problems");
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
                        false,
                        |ui| {
                            ui.label(mono(&id));
                            ui.label(
                                RichText::new(format!("{} / {}", f.category, f.skill))
                                    .color(SECONDARY),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "level {} · {} variant(s)",
                                        f.difficulty,
                                        f.variants.len()
                                    ))
                                    .size(13.)
                                    .color(MUTED),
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
                                    overline(ui, "Prompt");
                                    code(ui, row.with(("prompt", j)), &e.prompt, None);
                                    overline(ui, "Reference");
                                    code(ui, row.with(("reference", j)), &e.reference, None);
                                    selectable(ui, |ui| hint(ui, &e.rationale));
                                }
                            });
                        },
                    );
                }
            });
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
                self.library.draft = self.library.review.take().map(Draft::edit);
            }
            if back {
                self.library.review = None;
            }
            return Ok(());
        }
        if let Some(draft) = &mut self.library.draft {
            match draft.show(ui) {
                Outcome::Discard => self.library.draft = None,
                Outcome::Preview => {
                    let selection = draft.selection()?;
                    self.guard_pack(&selection)?;
                    self.library.review = Some(selection);
                }
                Outcome::Stay => {}
            }
            return Ok(());
        }
        page_header(ui, "Benchmarks", |ui| {
            if primary(ui, "New collection").clicked() {
                self.library.draft = Some(Draft::new(true));
            }
            if secondary(ui, "New rotating collection")
                .on_hover_text("Use variants for Replay and Fresh.")
                .clicked()
            {
                self.library.draft = Some(Draft::new(false));
            }
            if icon_button(ui, Icon::Folder, "Import pack…", false)
                .on_hover_text(
                    "Open a shared benchmark file. It is previewed before anything is added.",
                )
                .clicked()
            {
                self.action = Some(Action::Dialog(Picker::ImportPack));
            }
        });
        hint(
            ui,
            "Question sets you can run against any model. Preview questions locally before choosing a model.",
        );
        if self.library.files.is_none() {
            self.library.files = Some(self.home.library()?);
        }
        ui.add_space(space::XS);
        egui::Sides::new().height(CONTROL).show(
            ui,
            |ui| ui.label(RichText::new("Your library").size(size::HEADING).color(INK)),
            |ui| {
                if quiet(ui, "Refresh")
                    .on_hover_text("Read the library folder again.")
                    .clicked()
                {
                    self.library.files = None;
                }
            },
        );
        let mut open = None;
        if let Some(files) = &self.library.files {
            if files.is_empty() {
                egui::Frame::new()
                    .fill(SUNKEN)
                    .corner_radius(RADIUS_LARGE)
                    .inner_margin(16)
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.label(RichText::new("No saved benchmarks yet").color(INK));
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
                        let response = row(ui, egui::Id::unique(("library-file", path)), |ui| {
                            crate::icons::icon(ui, Icon::Benchmarks, 16., SECONDARY);
                            ui.add(egui::Label::new(RichText::new(name).color(INK)).truncate());
                        });
                        if response
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .clicked()
                        {
                            open = Some(path.clone());
                        }
                    }
                });
            }
        }
        if let Some(path) = open {
            self.library.review = Some(modelshot_engine::load_pack(&path)?);
        }
        section(ui, "Public example");
        let mut example = false;
        list(ui, |ui| {
            example = row(ui, egui::Id::unique("library-example"), |ui| {
                crate::icons::icon(ui, Icon::Benchmarks, 16., SECONDARY);
                ui.label(RichText::new("BBEH · Modelshot subset").color(INK));
                ui.label(RichText::new("30 problems").size(13.).color(MUTED));
            })
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked();
        });
        if example {
            let pack: Pack =
                serde_json::from_str(include_str!("../../../examples/bbeh-30.modelshot-pack"))?;
            pack.validate()?;
            self.library.review = Some(pack);
        }
        hint(
            ui,
            "10 each of multi-step arithmetic, spatial reasoning and temporal sequences. Unofficial fixed subset. Public material can be familiar to a model.",
        );
        Ok(())
    }

    pub(super) fn guard_pack(&self, pack: &Pack) -> Result<()> {
        modelshot_engine::ensure_private(pack)?;
        if let Some(key) = self.editor.key()? {
            key.check(pack)?;
        }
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
