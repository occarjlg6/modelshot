//! Versioned, data-only benchmark construction. No provider, filesystem or process access.
//! Only the prompt is public to the candidate. Keep keys, tests and seeds local.

mod builtin;
mod code;
mod pack;
mod repository;
mod stream;

pub use code::{Case, Program, cases, reductions};
pub use pack::{Example, Family, Pack, json_object};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use stream::Stream;

pub const GENERATOR: &str = "modelshot/1";
pub const MAX_PROMPT: usize = 96 * 1024;
pub const MAX_REPEATS: u8 = 10;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum Error {
    #[error("unsupported benchmark version")]
    Version,
    #[error("invalid benchmark settings, repetitions or difficulty")]
    Settings,
    #[error("invalid private pack: {0}")]
    Pack(&'static str),
    #[error("cannot generate a distinct challenge; provide more variants or another seed")]
    Duplicates,
    #[error("the saved tasks differ from the generator output")]
    Mismatch,
    #[error("fresh tasks must differ from the preceding run")]
    Overlap,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Preset {
    #[default]
    Quick,
    Standard,
    Thorough,
}

impl Preset {
    pub fn per_track(self) -> usize {
        match self {
            Self::Quick => 6,
            Self::Standard => 25,
            Self::Thorough => 50,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Track {
    Replay,
    Fresh,
}

impl Track {
    pub fn label(self) -> &'static str {
        match self {
            Self::Replay => "replay",
            Self::Fresh => "fresh",
        }
    }
}

/// A single answer can have multiple criteria. It remains one statistical observation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Rubric {
    Exact,
    JsonFields,
    /// Free text requires deliberate review. Never infer prose quality from keyword overlap.
    Written {
        criteria: Vec<String>,
    },
    Rust {
        problem: Program,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Task {
    pub id: String,
    pub track: Track,
    pub category: String,
    pub skill: String,
    pub difficulty: u8,
    pub prompt: String,
    pub reference: String,
    pub rationale: String,
    pub rubric: Rubric,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub preset: Preset,
    /// None cycles through levels 1..=3 within a family.
    pub difficulty: Option<u8>,
    pub code: bool,
    pub writing: bool,
    /// Omit disabled extensions to preserve existing v2 content IDs.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub repository: bool,
    pub pack: Option<Pack>,
}

impl Settings {
    fn generator(&self) -> &'static str {
        if self.repository {
            "modelshot/1+repository/1"
        } else {
            GENERATOR
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub generator: String,
    pub settings: Settings,
    pub replay_seed: u64,
    pub fresh_seed: u64,
    pub repeats: u8,
    pub tasks: Vec<Task>,
}

impl Plan {
    pub fn new(settings: Settings, seed: u64, repeats: u8) -> Result<Self, Error> {
        if let Some(pack) = &settings.pack {
            pack.validate()?;
        }
        Self::build(settings, seed, Stream::new(seed, "fresh").next(), repeats)
    }

    fn build(
        settings: Settings,
        replay_seed: u64,
        fresh_seed: u64,
        repeats: u8,
    ) -> Result<Self, Error> {
        if !(1..=MAX_REPEATS).contains(&repeats)
            || settings.difficulty.is_some_and(|d| !(1..=3).contains(&d))
        {
            return Err(Error::Settings);
        }
        let count = if let Some(pack) = &settings.pack {
            if settings.code
                || settings.writing
                || settings.repository
                || settings.difficulty.is_some()
                || settings.preset != Preset::Quick
            {
                return Err(Error::Settings);
            }
            pack.validate_recorded()?;
            pack.families.len()
        } else {
            settings.preset.per_track()
                + usize::from(settings.code)
                + usize::from(settings.writing)
                + usize::from(settings.repository)
        };

        let mut tasks = Vec::with_capacity(2 * count);
        let mut used = BTreeSet::new();
        for (track, seed) in [(Track::Replay, replay_seed), (Track::Fresh, fresh_seed)] {
            for index in 0..count {
                let id = format!("{}-{:03}", track.label(), index + 1);
                let mut stream = Stream::new(seed, &id);
                let mut task = if let Some(pack) = &settings.pack {
                    pack.choose(
                        index,
                        &mut stream,
                        &used,
                        (track == Track::Fresh).then_some(seed),
                    )?
                } else {
                    let mut candidate = builtin::generate(&settings, index, &mut stream);
                    for _ in 0..32 {
                        if !used.contains(&candidate.prompt) {
                            break;
                        }
                        candidate = builtin::generate(&settings, index, &mut stream);
                    }
                    candidate
                };
                if !used.insert(task.prompt.clone()) {
                    return Err(Error::Duplicates);
                }
                task.track = track;
                task.id = id;
                tasks.push(task);
            }
        }
        Ok(Self {
            generator: settings.generator().into(),
            settings,
            replay_seed,
            fresh_seed,
            repeats,
            tasks,
        })
    }

    /// Keep replay fixed. Fresh variants must differ from *all* prior prompts.
    /// Search over deterministic seed candidates and store the accepted seed.
    pub fn recheck(&self, seed: u64) -> Result<Self, Error> {
        self.validate()?;
        let previous: BTreeSet<_> = self.tasks.iter().map(|t| t.prompt.as_str()).collect();
        let mut stream = Stream::new(seed, "resample");
        let mut fresh = seed;
        for _ in 0..32 {
            let plan = Self::build(self.settings.clone(), self.replay_seed, fresh, self.repeats)?;
            if plan
                .tasks
                .iter()
                .filter(|t| t.track == Track::Fresh)
                .all(|t| !previous.contains(t.prompt.as_str()))
            {
                return Ok(plan);
            }
            fresh = if self.settings.pack.is_some() {
                self.fresh_seed
                    .checked_add(1)
                    .unwrap_or(self.fresh_seed.saturating_sub(1))
            } else {
                stream.next()
            };
        }
        Err(Error::Overlap)
    }

    pub fn validate(&self) -> Result<(), Error> {
        if self.generator != self.settings.generator() {
            return Err(Error::Version);
        }
        let generated = Self::build(
            self.settings.clone(),
            self.replay_seed,
            self.fresh_seed,
            self.repeats,
        )?;
        if generated.tasks != self.tasks {
            return Err(Error::Mismatch);
        }
        Ok(())
    }

    pub fn requests(&self) -> usize {
        self.tasks.len() * usize::from(self.repeats)
    }
}
