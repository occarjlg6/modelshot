//! Empirical difficulty checks on fresh tasks for one fixed candidate.
//! Keep only prompt digests, task scores and source locations. Reading a
//! collection of large studies must not retain all of their answer text.

use super::{Identity, Interval, mean, operations, stats};
use crate::{
    bench::Track,
    study::{self, Method, Record, digest},
};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, thiserror::Error)]
pub enum CalibrationError {
    #[error(transparent)]
    Study(#[from] study::Error),
    #[error(
        "use the same model configuration, generator, pack, grader, repetitions and observed model identity for calibration"
    )]
    Mismatch,
    #[error("multiple returned model identities in one snapshot prevent calibration")]
    Mixed,
}

/// Locate each contribution in a saved file without embedding its private text.
#[derive(Debug, Serialize)]
pub struct Item {
    pub snapshot: String,
    pub task: String,
    pub attempts: usize,
    pub graded: usize,
    pub score: Option<f64>,
    pub pass_rate: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct Level {
    pub category: String,
    pub skill: String,
    pub difficulty: u8,
    pub graded_tasks: usize,
    pub mean: Option<f64>,
    pub pass_rate: Option<f64>,
    pub interval: Option<Interval>,
    pub items: Vec<Item>,
    pub saturation: Option<&'static str>,
}

#[derive(Debug, Serialize)]
pub struct Profile {
    pub model: String,
    pub simulated: bool,
    pub method: Method,
    pub duplicates: usize,
    pub levels: Vec<Level>,
    pub limitations: &'static str,
}

pub struct Calibration {
    model: String,
    simulated: bool,
    method: Method,
    scope: String,
    seen: BTreeSet<[u8; 32]>,
    duplicates: usize,
    groups: BTreeMap<(String, String, u8), Vec<Item>>,
}

fn scope(record: &Record) -> Result<String, CalibrationError> {
    let run = record.run();
    let plan = &run.plan;
    // The digest already says which weights these are, and an earlier version
    // did not record how they are compressed.
    let identities = operations(record).identities.into_iter();
    let identities: BTreeSet<_> = identities
        .map(|identity| Identity {
            quantization: None,
            ..identity
        })
        .collect();
    if identities.len() > 1 {
        return Err(CalibrationError::Mixed);
    }
    Ok(digest(&(
        &run.model.comparison_settings(),
        &plan.generator,
        &plan.settings.pack,
        plan.repeats,
        &run.grader,
        identities,
    ))?)
}

impl Calibration {
    pub fn new(first: &Record, method: Method) -> Result<Self, CalibrationError> {
        let mut data = Self {
            model: first.run().model.requested.clone(),
            simulated: first.run().simulated,
            method,
            scope: scope(first)?,
            seen: BTreeSet::new(),
            duplicates: 0,
            groups: BTreeMap::new(),
        };
        data.collect(first);
        Ok(data)
    }

    pub fn add(&mut self, record: &Record) -> Result<(), CalibrationError> {
        if self.scope != scope(record)? {
            return Err(CalibrationError::Mismatch);
        }
        self.collect(record);
        Ok(())
    }

    fn collect(&mut self, record: &Record) {
        let run = record.run();
        let n = usize::from(run.plan.repeats);
        for (task, attempts) in run.plan.tasks.iter().zip(run.observations.chunks(n)) {
            if task.track != Track::Fresh {
                continue;
            }
            if !self
                .seen
                .insert(Sha256::digest(task.prompt.as_bytes()).into())
            {
                self.duplicates += 1;
                continue;
            }
            let (graded, score, pass_rate) = super::task_scores(task, attempts, Some(self.method));
            let key = (task.category.clone(), task.skill.clone(), task.difficulty);
            self.groups.entry(key).or_default().push(Item {
                snapshot: record.id().into(),
                task: task.id.clone(),
                attempts: n,
                graded,
                score,
                pass_rate,
            });
        }
    }

    pub fn finish(self) -> Profile {
        let levels = self
            .groups
            .into_iter()
            .map(|((category, skill, difficulty), items)| {
                let scores: Vec<_> = items.iter().filter_map(|item| item.score).collect();
                let graded_tasks = scores.len();
                Level {
                    category,
                    skill,
                    difficulty,
                    graded_tasks,
                    mean: mean(scores.iter().sum(), graded_tasks),
                    pass_rate: mean(items.iter().filter_map(|i| i.pass_rate).sum(), graded_tasks),
                    saturation: if !self.simulated
                        && graded_tasks >= 12
                        && items.iter().all(|i| i.graded == i.attempts)
                    {
                        if scores.iter().all(|s| *s == 1.0) {
                            Some("Possible ceiling")
                        } else if scores.iter().all(|s| *s == 0.0) {
                            Some("Possible floor")
                        } else {
                            None
                        }
                    } else {
                        None
                    },
                    interval: stats::task_mean(&scores),
                    items,
                }
            })
            .collect();
        Profile {
            model: self.model,
            simulated: self.simulated,
            method: self.method,
            duplicates: self.duplicates,
            levels,
            limitations: "Fresh prompts only. First occurrence wins. Exploratory task-level intervals assume independence. Unknown revisions, shared templates, missing data and reviewer changes can bias these results. Levels remain unchanged.",
        }
    }
}
