//! Taking a model off the start page, with every check in its row. The files
//! go for good, so nothing is deleted before somebody has read what goes.
use super::*;
use crate::home::group;
use crate::overlay::Dialog;
use eframe::egui::{self, Ui};
use std::collections::BTreeSet;

/// What the question names. A check that is saved while it is asked stays.
pub(super) struct Removal {
    ids: BTreeSet<String>,
    facts: Vec<String>,
}

impl App {
    /// Ask before the checks of the row that holds this one are deleted.
    pub(super) fn ask_to_delete(&mut self, id: &str) -> Result<()> {
        let entries = &self.history.entries;
        let entry = entries.iter().find(|e| e.id == id);
        let entry = entry.ok_or(t!("This check is not in your list."))?;
        self.idle(entry)?;
        let row = entries.iter().filter(|e| group(e) == group(entry));
        let ids: BTreeSet<String> = row.map(|e| e.id.clone()).collect();
        let model = model_name(entry);
        let mut facts = vec![match &entry.benchmark {
            Some(set) => plural!(
                ids.len(),
                "{model} and its check with the questions “{set}” will be deleted from this computer.",
                "{model} and its {n} checks with the questions “{set}” will be deleted from this computer.",
                model,
                set = editor::benchmark_label(set)
            ),
            None => plural!(
                ids.len(),
                "{model} and its check will be deleted from this computer.",
                "{model} and its {n} checks will be deleted from this computer.",
                model
            ),
        }];
        let same_model = |e: &&Entry| (&e.provider, &e.model) == (&entry.provider, &entry.model);
        if entries.iter().filter(same_model).count() > ids.len() {
            facts.push(t!("Its checks with other questions stay.").into());
        }
        let own = self.own_baseline().map(|own| &own.entry.id);
        if own.is_some_and(|own| ids.contains(own)) {
            let text =
                t!("Later checks are compared with one of them. After this, none is chosen.");
            facts.push(text.into());
        }
        facts.push(t!("This cannot be undone.").into());
        self.removal = Some(Removal { ids, facts });
        self.shell.dialog = Some(Dialog::Delete);
        Ok(())
    }

    /// A check in progress and a schedule would bring the model back.
    fn idle(&self, entry: &Entry) -> Result<()> {
        let scheduled = self.timer.as_ref().map(|timer| &timer.base.entry);
        if scheduled.is_some_and(|base| group(base) == group(entry)) {
            return Err(t!("This model has an active schedule. Stop it first.").into());
        }
        // The last check of a schedule that was stopped can be of any model.
        if self.job.is_some() && scheduled.is_none() {
            return Err(t!("A check is still in progress. Wait until it has ended.").into());
        }
        Ok(())
    }

    /// The question, and what goes with a yes.
    pub(super) fn delete_dialog(&mut self, ui: &mut Ui) -> bool {
        let Some(removal) = &self.removal else {
            return true;
        };
        ui.spacing_mut().item_spacing.y = space::S;
        for fact in &removal.facts {
            let ink = colors(ui).secondary;
            ui.label(words(fact, Weight::Regular, size::BODY, ink));
        }
        ui.add_space(space::XS);
        let (mut delete, mut keep) = (false, false);
        egui::Sides::new().height(CONTROL + 2.).show(
            ui,
            |_| {},
            |ui| {
                keep = primary(ui, t!("Keep it"))
                    .about(ui, Topic::Delete)
                    .clicked();
                delete = companion(ui, t!("Delete model"))
                    .about(ui, Topic::Delete)
                    .clicked();
            },
        );
        if delete {
            self.action = Some(Action::Delete);
        }
        delete || keep
    }

    /// The answer was yes.
    pub(super) fn delete_model(&mut self) -> Result<()> {
        let Some(Removal { ids, .. }) = self.removal.take() else {
            return Ok(());
        };
        // A schedule can have started its next check since the question.
        let first = self.history.entries.iter().find(|e| ids.contains(&e.id));
        first.map_or(Ok(()), |entry| self.idle(entry))?;
        let deleted = self.home.delete(&ids);
        self.read_history(false)?;
        // Of files that could not be deleted, everything stays as it was.
        let kept = |id: &String| self.in_history(id);
        let gone: BTreeSet<String> = ids.into_iter().filter(|id| !kept(id)).collect();
        self.navigate(Page::Home);
        self.visits.forget(&gone);
        let lost = |open: &Option<Arc<Opened>>| {
            let open = open.as_ref();
            open.is_some_and(|open| gone.contains(&open.entry.id))
        };
        if lost(&self.current) {
            self.current = None;
            self.review = None;
            self.reading = Default::default();
        }
        if lost(&self.baseline) {
            self.baseline = None;
            // Another program may have chosen a new one, which is taken over.
            if self.home.pinned_id().is_none() {
                self.note_pin(None);
            }
        }
        self.update_comparison();
        deleted?;
        self.status = Some((t!("The model and its checks were deleted.").into(), false));
        Ok(())
    }
}
