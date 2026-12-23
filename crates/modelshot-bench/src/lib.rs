//! Versioned, data-only benchmark construction. No provider, filesystem or process access.
//! Only the prompt is public to the candidate. Keep keys, tests and seeds local.

mod builtin;
mod code;
pub mod number;
mod pack;
mod repository;
pub mod short;
mod stream;

pub use code::{Case, Program, cases, reductions};
pub use pack::{Example, Family, Manifest, Pack, json_object, newer};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use stream::Stream;

pub const GENERATOR: &str = "modelshot/2";
pub const MAX_PROMPT: usize = 96 * 1024;
pub const MAX_REPEATS: u8 = 10;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum Error {
    #[error("unsupported benchmark version")]
    Version,
    #[error("invalid benchmark settings, repetitions or difficulty")]
    Settings,
    #[error("invalid benchmark: {0}")]
    Pack(&'static str),
    /// One question, by its ID or its place, and what is wrong with it.
    #[error("invalid benchmark: question {0}: {1}")]
    Question(String, &'static str),
    #[error("cannot generate a distinct challenge. Provide more variants or another seed")]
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
    /// The first rule for short answers. BBEH-Modelshot-30 uses it, and so does
    /// every benchmark that was made with it.
    BbehV1,
    /// The final answer of a reply. See `short`.
    ShortV1,
    /// Free text requires deliberate review. Never infer prose quality from keyword overlap.
    Written {
        criteria: Vec<String>,
    },
    Rust {
        problem: Program,
    },
}

impl Rubric {
    /// The names of all rules, as files write them.
    const NAMES: [&str; 6] = [
        "exact",
        "json_fields",
        "bbeh_v1",
        "short_v1",
        "written",
        "rust",
    ];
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
    fn generator(&self, legacy: bool) -> &'static str {
        if let Some(pack) = &self.pack {
            return if pack.manifest.is_some() {
                "community/1"
            } else {
                "modelshot/1"
            };
        }
        match (legacy, self.repository) {
            (true, false) => "modelshot/1",
            (true, true) => "modelshot/1+repository/1",
            (false, true) => "modelshot/2+repository/1",
            (false, false) => GENERATOR,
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
        let fixed = settings.pack.as_ref().is_some_and(Pack::fixed);
        let seed = if fixed { 0 } else { seed };
        let fresh = if fixed {
            0
        } else {
            Stream::new(seed, "fresh").next()
        };
        Self::build(settings, seed, fresh, repeats, false)
    }

    fn build(
        settings: Settings,
        replay_seed: u64,
        fresh_seed: u64,
        repeats: u8,
        legacy: bool,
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
            if pack.manifest.is_some() {
                pack.validate_planned()?;
                if pack.fixed() && (fresh_seed != 0 || replay_seed != 0) {
                    return Err(Error::Settings);
                }
            } else {
                pack.validate_recorded()?;
            }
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
            if track == Track::Fresh && settings.pack.as_ref().is_some_and(Pack::fixed) {
                break;
            }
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
                    let mut candidate = builtin::generate(
                        &settings,
                        index,
                        &mut stream,
                        (!legacy).then_some(replay_seed),
                    );
                    for _ in 0..32 {
                        if !used.contains(&candidate.prompt) {
                            break;
                        }
                        candidate = builtin::generate(
                            &settings,
                            index,
                            &mut stream,
                            (!legacy).then_some(replay_seed),
                        );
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
            generator: settings.generator(legacy).into(),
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
        if self.settings.pack.as_ref().is_some_and(Pack::fixed) {
            return Ok(self.clone());
        }
        let previous: BTreeSet<_> = self.tasks.iter().map(|t| t.prompt.as_str()).collect();
        let mut stream = Stream::new(seed, "resample");
        // The seed beside the last one changes every question of a pack, so it
        // always fits. It comes last, because it is the same for every `seed`.
        let beside = self.settings.pack.as_ref().map(|_| {
            let next = self.fresh_seed.checked_add(1);
            next.unwrap_or(self.fresh_seed.saturating_sub(1))
        });
        let others = std::iter::repeat_with(|| stream.next()).take(31);
        for fresh in std::iter::once(seed).chain(others).chain(beside) {
            let plan = Self::build(
                self.settings.clone(),
                self.replay_seed,
                fresh,
                self.repeats,
                self.generator == self.settings.generator(true),
            )?;
            if plan
                .tasks
                .iter()
                .filter(|t| t.track == Track::Fresh)
                .all(|t| !previous.contains(t.prompt.as_str()))
            {
                return Ok(plan);
            }
        }
        Err(Error::Overlap)
    }

    pub fn validate(&self) -> Result<(), Error> {
        let legacy = self.generator == self.settings.generator(true);
        if !legacy && self.generator != self.settings.generator(false) {
            return Err(Error::Version);
        }
        let generated = Self::build(
            self.settings.clone(),
            self.replay_seed,
            self.fresh_seed,
            self.repeats,
            legacy,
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

impl Plan {
    /// Recognize the operation in verified built-in prompts, including imported v1 runs.
    /// Pack labels and user text must never enter aggregate diagnostic messages.
    pub fn fresh_mix(&self) -> std::collections::BTreeMap<String, usize> {
        let mut counts = std::collections::BTreeMap::new();
        if self.settings.pack.is_some() {
            return counts;
        }
        for t in self.tasks.iter().filter(|t| t.track == Track::Fresh) {
            let p = &t.prompt;
            let subtype = match t.skill.as_str() {
                "integer-reasoning" if p.starts_with("Solve ") => "equation",
                "integer-reasoning" if p.contains("median") => "median",
                "integer-reasoning" => "pair count",
                "inventory-flow" if p.contains("Expiry:") => "expiry",
                "inventory-flow" if p.contains("Replenishment:") => "replenishment",
                "inventory-flow" => "standard",
                "rust-iterators" if p.contains("wrapping_add") => "wrapping",
                "rust-iterators" if p.contains("saturating_add") => "saturating",
                "rust-iterators" if p.contains("into_iter().take") => "take first",
                "rust-iterators" => "filter first",
                "json-constraints" => match (p.contains("only even"), p.contains("ascending")) {
                    (true, true) => "even ascending",
                    (true, false) => "even descending",
                    (false, true) => "odd ascending",
                    (false, false) => "odd descending",
                },
                _ => continue,
            };
            *counts
                .entry(format!("{} L{} / {subtype}", t.skill, t.difficulty))
                .or_default() += 1;
        }
        counts
    }
}
