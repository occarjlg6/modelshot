//! Drafts are separate from validated, shareable selections. Opening a file
//! never adds it to the library, runs it or changes the current capture.
use super::*;
use egui::Ui;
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

    fn show(&mut self, ui: &mut Ui) -> bool {
        let Some(m) = &mut self.pack.manifest else {
            return false;
        };
        let mut preview = false;
        panel(ui, |ui| {
            sub(
                ui,
                if m.fixed {
                    "Fixed problems · Replay only"
                } else {
                    "Families · Replay and Fresh"
                },
            );
            hint(
                ui,
                "Names, versions, IDs, categories and skills use 1–64 letters (ASCII), digits, hyphens, underscores or dots. Save edits under a new version.",
            );
            egui::Grid::new("authoring").num_columns(2).show(ui, |ui| {
                for (title, value) in [
                    ("Name", &mut self.pack.name),
                    ("Version", &mut self.pack.version),
                ] {
                    ui.label(title);
                    ui.add(egui::TextEdit::singleline(value).desired_width(460.));
                    ui.end_row();
                }
            });
            ui.collapsing("Credits and reuse terms", |ui| {
                egui::Grid::new("authoring-credits")
                    .num_columns(2)
                    .show(ui, |ui| {
                        for (title, value) in [
                            ("Author / credits", &mut m.author),
                            ("Source", &mut m.source),
                            ("Reuse terms", &mut m.license),
                            ("Selection", &mut m.selection),
                        ] {
                            ui.label(title);
                            ui.add(egui::TextEdit::singleline(value).desired_width(460.));
                            ui.end_row();
                        }
                    });
            });
            ui.horizontal_wrapped(|ui| {
                if ui.button("Select all").clicked() {
                    self.checked.fill(true);
                }
                if ui.button("Clear selection").clicked() {
                    self.checked.fill(false);
                }
                ui.label(format!(
                    "{} of {} selected",
                    self.checked.iter().filter(|v| **v).count(),
                    self.checked.len()
                ));
                preview = primary(ui, "Validate and preview");
            });
        });
        let mut remove = None;
        let mut move_up = None;
        for (i, f) in self.pack.families.iter_mut().enumerate() {
            ui.push_id(("problem", i), |ui| {
                let title = format!(
                    "{} · {} / {} · {} variants",
                    m.ids[i],
                    f.category,
                    f.skill,
                    f.variants.len()
                );
                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.checked[i], "Include");
                    if i > 0 && ui.button("Move up").clicked() {
                        move_up = Some(i);
                    }
                    if ui.button("Remove problem").clicked() {
                        remove = Some(i);
                    }
                });
                egui::CollapsingHeader::new(title)
                    .id_salt("fields")
                    .default_open(self.checked.len() == 1)
                    .show(ui, |ui| {
                        panel(ui, |ui| {
                            problem_fields(ui, &mut m.ids[i], m.fixed, f);
                        });
                    });
            });
        }
        if let Some(i) = remove {
            self.pack.families.remove(i);
            m.ids.remove(i);
            self.checked.remove(i);
        } else if let Some(i) = move_up {
            self.pack.families.swap(i, i - 1);
            m.ids.swap(i, i - 1);
            self.checked.swap(i, i - 1);
        }
        ui.horizontal(|ui| {
            if self.checked.len() < 50 && ui.button("Add problem").clicked() {
                self.add();
            }
            preview |= primary(ui, "Preview selected problems");
        });
        preview
    }
}

fn problem_fields(ui: &mut Ui, id: &mut String, fixed: bool, f: &mut Family) {
    ui.horizontal_wrapped(|ui| {
        for (label, text) in [
            ("ID", id),
            ("Category", &mut f.category),
            ("Skill", &mut f.skill),
        ] {
            ui.label(label);
            ui.add(egui::TextEdit::singleline(text).desired_width(140.));
        }
        ui.label("Level");
        ui.add(egui::DragValue::new(&mut f.difficulty).range(1..=3));
    });
    ui.horizontal_wrapped(|ui| {
        ui.label("Grading");
        ui.selectable_value(&mut f.rubric, Rubric::Exact, "Exact");
        ui.selectable_value(&mut f.rubric, Rubric::JsonFields, "JSON fields");
        ui.selectable_value(&mut f.rubric, Rubric::BbehV1, "BBEH v1");
        let written = matches!(f.rubric, Rubric::Written { .. });
        if ui.selectable_label(written, "Written review").clicked() && !written {
            f.rubric = Rubric::Written {
                criteria: vec![String::new()],
            };
        }
    });
    match &mut f.rubric {
        Rubric::Written { criteria } => {
            hint(ui, "One criterion per field. Requires review.");
            for c in criteria.iter_mut() {
                ui.text_edit_singleline(c);
            }
            ui.horizontal(|ui| {
                if criteria.len() < 12 && ui.button("Add criterion").clicked() {
                    criteria.push(String::new());
                }
                if criteria.len() > 1 && ui.button("Remove last criterion").clicked() {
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
            ui.horizontal(|ui| {
                sub(ui, format!("Variant {}", j + 1));
                if ui.button("Remove variant").clicked() {
                    delete = Some(j);
                }
            });
        }
        for (title, text) in [
            ("Prompt sent to model", &mut e.prompt),
            ("Reference (private during evaluation)", &mut e.reference),
            ("Explanation", &mut e.rationale),
        ] {
            ui.label(title);
            ui.add(
                egui::TextEdit::multiline(text)
                    .desired_rows(2)
                    .desired_width(f32::INFINITY),
            );
        }
    }
    if let Some(j) = delete {
        f.variants.remove(j);
    }
    if !fixed && f.variants.len() < 128 && ui.button("Add variant").clicked() {
        f.variants.push(empty());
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
            let mut back = false;
            let mut save = false;
            let mut use_pack = false;
            panel(ui, |ui| {
                sub(
                    ui,
                    format!(
                        "{} · v{} · {} problems",
                        pack.name,
                        pack.version,
                        pack.families.len()
                    ),
                );
                if let Some(m) = &pack.manifest {
                    ui.label(format!("{} · {}", m.author, m.license));
                    ui.collapsing("Source and verification", |ui| {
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
                        ui.monospace(format!("Verified SHA-256 · {}", m.sha256));
                        hint(ui, "Check authorship and redistribution rights separately.");
                    });
                } else {
                    hint(
                        ui,
                        "Legacy pack · no embedded digest. Check author and redistribution terms.",
                    );
                }
                hint(
                    ui,
                    if pack.fixed() {
                        "Replay only · every selected problem runs."
                    } else {
                        "One Replay and one Fresh task per family. Check variants for equivalent difficulty."
                    },
                );

                ui.horizontal_wrapped(|ui| {
                    back = ui.button("Back").clicked();
                    edit = ui.button("Edit or select subset").clicked();
                    save = ui.button("Add to library").clicked();
                    use_pack = primary(ui, "Use in new snapshot");
                });
                ui.collapsing("Share a copy",|ui|{
                    ui.colored_label(BAD,"Shared files include prompts, references, explanations and criteria. Check for private text and reuse restrictions.");
                    if ui.button("Export pack…").clicked() {
                        self.action = Some(Action::Dialog(Picker::ExportPack));
                    }
                });
            });
            for (i, f) in pack.families.iter().enumerate() {
                let id = pack
                    .manifest
                    .as_ref()
                    .map_or_else(|| format!("#{}", i + 1), |m| m.ids[i].clone());
                ui.collapsing(
                    format!(
                        "{id} · {} / {} · level {} · {} variant(s)",
                        f.category,
                        f.skill,
                        f.difficulty,
                        f.variants.len()
                    ),
                    |ui| {
                        ui.label(format!("Grading · {:?}", f.rubric));
                        for e in &f.variants {
                            label(ui, "PROMPT");
                            ui.monospace(&e.prompt);
                            label(ui, "REFERENCE");
                            ui.monospace(&e.reference);
                            hint(ui, &e.rationale);
                        }
                    },
                );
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
                self.library.draft = self.library.review.take().map(Draft::edit);
            }
            if back {
                self.library.review = None;
            }
            return Ok(());
        }
        if let Some(draft) = &mut self.library.draft {
            if ui.button("Discard draft and return to library").clicked() {
                self.library.draft = None;
                return Ok(());
            }
            if draft.show(ui) {
                let selection = draft.selection()?;
                self.guard_pack(&selection)?;
                self.library.review = Some(selection);
            }
            return Ok(());
        }
        title(ui, "Benchmarks");
        panel(ui, |ui| {
            sub(ui, "Create a benchmark or open a shared file");
            hint(ui, "Preview questions locally before choosing a model.");
            ui.horizontal_wrapped(|ui| {
                if primary(ui, "New collection") {
                    self.library.draft = Some(Draft::new(true));
                }
                if ui
                    .button("New rotating collection")
                    .on_hover_text("Use variants for Replay and Fresh.")
                    .clicked()
                {
                    self.library.draft = Some(Draft::new(false));
                }
                if ui.button("Import pack…").clicked() {
                    self.action = Some(Action::Dialog(Picker::ImportPack));
                }
            });
        });
        sub(ui, "Public example");
        if ui
            .button("Review BBEH · Modelshot subset · 30 problems")
            .clicked()
        {
            let pack: Pack =
                serde_json::from_str(include_str!("../../../examples/bbeh-30.modelshot-pack"))?;
            pack.validate()?;
            self.library.review = Some(pack);
        }
        hint(
            ui,
            "10 each of multi-step arithmetic, spatial reasoning and temporal sequences. Unofficial fixed subset. Public material can be familiar to a model.",
        );
        ui.horizontal(|ui| {
            sub(ui, "Local library");
            if ui.button("Refresh").clicked() {
                self.library.files = None;
            }
        });
        if self.library.files.is_none() {
            self.library.files = Some(self.home.library()?);
        }
        if let Some(files) = &self.library.files {
            if files.is_empty() {
                hint(
                    ui,
                    "Use Add to library from a preview to keep a local version.",
                );
            }
            for path in files {
                if ui
                    .button(path.file_name().unwrap_or_default().to_string_lossy())
                    .clicked()
                {
                    self.library.review = Some(modelshot_engine::load_pack(path)?);
                }
            }
        }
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
