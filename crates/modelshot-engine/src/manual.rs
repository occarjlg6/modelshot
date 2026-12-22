//! The editable sheet contains public prompts only. The private sibling
//! contains the reproducibility data and never goes to the candidate.

use crate::{
    Capture, Error,
    display::path as shown,
    ensure_private,
    storage::{self, unwritable},
};
use modelshot_core::{
    bench::Plan,
    study::{MAX_DOCUMENT, MAX_RESPONSE, Model, Provider, digest, write_new},
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PrivatePlan {
    plan: Plan,
    parent_id: Option<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Sheet {
    plan_id: String,
    responses: Vec<Entry>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    task: String,
    attempt: u8,
    prompt: String,
    answer: Option<String>,
}

pub fn companion(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(".private.json");
    name.into()
}

/// A name for a sheet in this folder. Neither it nor its private half exists,
/// which can stay behind when a sheet is moved.
pub fn free_name(folder: &Path) -> String {
    storage::first_name("answers", "json", |name| {
        let sheet = folder.join(name);
        storage::taken(&sheet) || storage::taken(&companion(&sheet))
    })
}

pub fn prepare(path: &Path, plan: Plan, parent_id: Option<String>) -> Result<(), Error> {
    plan.validate()?;
    ensure_private(&plan)?;
    let mut responses = Vec::with_capacity(plan.requests());
    for task in &plan.tasks {
        for attempt in 1..=plan.repeats {
            responses.push(Entry {
                task: task.id.clone(),
                attempt,
                prompt: task.prompt.clone(),
                answer: None,
            });
        }
    }
    let private = PrivatePlan { plan, parent_id };
    let sheet = Sheet {
        plan_id: digest(&private)?,
        responses,
    };
    let both = [
        serde_json::to_vec_pretty(&private)?,
        serde_json::to_vec_pretty(&sheet)?,
    ];
    crate::require_new(path)?;
    crate::require_new(&companion(path))?;
    if both.iter().any(|b| b.len() as u64 > MAX_DOCUMENT) {
        return Err(Error::Manual);
    }
    for (file, bytes) in [companion(path).as_path(), path].into_iter().zip(&both) {
        write_new(file, bytes).map_err(|e| unwritable(file, e))?;
    }
    Ok(())
}

pub fn import(path: &Path, model: Model) -> Result<Capture, Error> {
    if model.provider != Provider::Manual {
        return Err(Error::Manual);
    }
    // The sheet goes first, so that an error names the file that was typed.
    let sheet: Sheet = crate::read_input(path, MAX_DOCUMENT)?;
    let beside = companion(path);
    if !beside.exists() {
        return Err(Error::Input(
            path.into(),
            format!(
                "it needs the file {} that was made with it. Put both in one folder",
                shown(&beside)
            ),
        ));
    }
    let private: PrivatePlan = crate::read_input(&beside, MAX_DOCUMENT)?;
    private.plan.validate()?;
    if sheet.plan_id != digest(&private)? {
        return Err(Error::SheetPair(path.into()));
    }
    if sheet.responses.len() != private.plan.requests() {
        let found = sheet.responses.len();
        let wanted = private.plan.requests();
        return Err(Error::SheetEntries(path.into(), found, wanted));
    }
    let mut answers = Vec::with_capacity(sheet.responses.len());
    let repeats = usize::from(private.plan.repeats);
    for (i, entry) in sheet.responses.into_iter().enumerate() {
        let task = &private.plan.tasks[i / repeats];
        if entry.task != task.id
            || entry.prompt != task.prompt
            || usize::from(entry.attempt) != 1 + i % repeats
            || entry
                .answer
                .as_ref()
                .is_some_and(|s| s.len() > MAX_RESPONSE)
        {
            return Err(Error::ManualEntry(i + 1, task.id.clone()));
        }
        answers.push(entry.answer);
    }
    Ok(Capture {
        model,
        plan: private.plan,
        parent_id: private.parent_id,
        answers: Some(answers),
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_free_name_has_room_for_both_halves() {
        let folder = std::env::temp_dir().join(format!("modelshot-sheet-{}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        assert_eq!(super::free_name(&folder), "answers.json");
        std::fs::write(folder.join("answers.json.private.json"), "").unwrap();
        std::fs::write(folder.join("answers-2.json"), "").unwrap();
        assert_eq!(super::free_name(&folder), "answers-3.json");
        std::fs::remove_dir_all(folder).unwrap();
    }
}
