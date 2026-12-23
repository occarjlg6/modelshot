use crate::{Error, MAX_PROMPT, Rubric, Task, Track, short, stream::Stream};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

/// Community metadata travels with the exact selected families. No executable fields.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub schema: u8,
    pub fixed: bool,
    pub author: String,
    pub source: String,
    pub license: String,
    pub selection: String,
    pub seed: Option<u64>,
    pub ids: Vec<String>,
    pub sha256: String,
}

/// A pack is embedded in the run so it remains replayable when its author is offline.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pack {
    pub name: String,
    pub version: String,
    pub families: Vec<Family>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manifest: Option<Manifest>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Family {
    pub category: String,
    pub skill: String,
    pub difficulty: u8,
    pub rubric: Rubric,
    pub variants: Vec<Example>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Example {
    pub prompt: String,
    pub reference: String,
    pub rationale: String,
}

/// Whether a file with a benchmark that cannot be used comes from a newer
/// version of Modelshot: it has a later schema, or a rule for its answers that
/// this version does not know. It is not damaged then.
pub fn newer(pack: &Value) -> bool {
    let schema = pack["manifest"]["schema"].as_u64();
    let rules = pack["families"].as_array().into_iter().flatten();
    schema.is_some_and(|schema| schema > 1)
        || rules
            .filter_map(|family| family["rubric"]["type"].as_str())
            .any(|rule| !Rubric::NAMES.contains(&rule))
}

fn label(value: &str) -> bool {
    (1..=64).contains(&value.len())
        && value
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
}

/// Every variant of a JSON question asks for the same fields.
fn same_fields(f: &Family) -> Result<(), &'static str> {
    let mut first: Option<Vec<String>> = None;
    for ex in &f.variants {
        let fields = json_object(&ex.reference).ok_or("invalid JSON reference")?;
        match &first {
            Some(keys) if !fields.keys().eq(keys) => {
                return Err("json_fields variants in a family must use the same field names");
            }
            Some(_) => {}
            None => first = Some(fields.into_iter().map(|(key, _)| key).collect()),
        }
    }
    Ok(())
}

impl Pack {
    pub fn fixed(&self) -> bool {
        self.manifest.as_ref().is_some_and(|m| m.fixed)
    }

    /// The digest includes the selected IDs, their order, and all grading material.
    pub fn fingerprint(&self) -> Result<String, Error> {
        let metadata = self.manifest.as_ref().map(|m| {
            (
                m.schema,
                m.fixed,
                &m.author,
                &m.source,
                &m.license,
                &m.selection,
                m.seed,
                &m.ids,
            )
        });
        let data = serde_json::to_vec(&(&self.name, &self.version, &self.families, metadata))
            .map_err(|_| Error::Pack("cannot encode pack"))?;
        if data.len() > 4 * 1024 * 1024 {
            return Err(Error::Pack("pack exceeds 4 MiB"));
        }
        Ok(format!("{:x}", Sha256::digest(data)))
    }

    pub fn seal(&mut self) -> Result<(), Error> {
        let sha256 = self.fingerprint()?;
        self.manifest
            .as_mut()
            .ok_or(Error::Pack("missing manifest"))?
            .sha256 = sha256;
        self.validate()?;
        if serde_json::to_vec(self)
            .map_err(|_| Error::Pack("cannot encode pack"))?
            .len()
            > 4 * 1024 * 1024
        {
            return Err(Error::Pack("pack exceeds 4 MiB"));
        }
        Ok(())
    }

    /// New packs must have one consistent grading shape per family, and short
    /// answers that a reply can match.
    pub fn validate(&self) -> Result<(), Error> {
        self.validate_planned()?;
        for (i, f) in self.families.iter().enumerate() {
            let mut answers = f.variants.iter().map(|v| &v.reference);
            if f.rubric == Rubric::ShortV1
                && let Some(flaw) = answers.find_map(|answer| short::flaw(answer))
            {
                return Err(self.at(i, flaw.text()));
            }
        }
        Ok(())
    }

    /// What a plan asks of a pack with a manifest, also when it is read again.
    /// Nothing can be added here, because a saved plan would become unreadable.
    pub(crate) fn validate_planned(&self) -> Result<(), Error> {
        self.validate_recorded()?;
        for (i, f) in self.families.iter().enumerate() {
            if f.rubric == Rubric::JsonFields {
                same_fields(f).map_err(|what| self.at(i, what))?;
            }
        }
        Ok(())
    }

    /// The question that is wrong, by its ID or else by its place.
    fn at(&self, i: usize, what: &'static str) -> Error {
        let id = self.manifest.as_ref().and_then(|m| m.ids.get(i));
        Error::Question(id.cloned().unwrap_or_else(|| (i + 1).to_string()), what)
    }

    /// Retain the original schema-2 rules when verifying and replaying saved plans.
    pub(crate) fn validate_recorded(&self) -> Result<(), Error> {
        if !label(&self.name) || !label(&self.version) || !(1..=50).contains(&self.families.len()) {
            return Err(Error::Pack("supply a name, version and 1 to 50 families"));
        }
        if let Some(m) = &self.manifest {
            if m.schema != 1
                || m.ids.len() != self.families.len()
                || m.ids.iter().any(|id| !label(id))
                || m.ids.iter().collect::<BTreeSet<_>>().len() != m.ids.len()
            {
                return Err(Error::Pack(
                    "expected schema 1 and one unique identifier per problem",
                ));
            }
            if [&m.author, &m.license, &m.source, &m.selection]
                .iter()
                .any(|s| s.trim().is_empty() || s.len() > 4096 || s.chars().any(char::is_control))
            {
                return Err(Error::Pack(
                    "provide author, license, source and selection as single lines",
                ));
            }
            if self.fingerprint()? != m.sha256 {
                return Err(Error::Pack("community pack SHA-256 mismatch"));
            }
        }
        let mut prompts = BTreeSet::new();
        for (i, f) in self.families.iter().enumerate() {
            self.question(f, &mut prompts)
                .map_err(|what| self.at(i, what))?;
        }
        Ok(())
    }

    /// What keeps one question from being used. `prompts` holds those of the
    /// questions before it.
    fn question<'a>(
        &self,
        f: &'a Family,
        prompts: &mut BTreeSet<&'a str>,
    ) -> Result<(), &'static str> {
        if !label(&f.category) {
            return Err(
                "the category needs 1 to 64 letters (ASCII), digits, hyphens, underscores or dots",
            );
        }
        if !label(&f.skill) {
            return Err(
                "the skill needs 1 to 64 letters (ASCII), digits, hyphens, underscores or dots",
            );
        }
        if !(1..=3).contains(&f.difficulty) {
            return Err("the difficulty must be 1, 2 or 3");
        }
        if self.fixed() && f.variants.len() != 1 {
            return Err("a fixed benchmark has exactly 1 variant of each question");
        }
        if !self.fixed() && !(3..=128).contains(&f.variants.len()) {
            return Err("a rotating benchmark has 3 to 128 variants of each question");
        }
        match &f.rubric {
            Rubric::BbehV1 if self.manifest.is_none() => {
                return Err("BBEH requires a versioned manifest");
            }
            Rubric::Rust { .. } => {
                return Err("executable pack content is unsupported");
            }
            Rubric::Written { criteria }
                if !(1..=12).contains(&criteria.len())
                    || criteria
                        .iter()
                        .any(|c| c.trim().is_empty() || c.len() > 1024) =>
            {
                return Err("written tasks need 1 to 12 explicit criteria");
            }
            _ => {}
        }
        for ex in &f.variants {
            if ex.prompt.trim().is_empty()
                || ex.prompt.len() > MAX_PROMPT
                || ex.reference.trim().is_empty()
                || ex.reference.len() > 8192
                || ex.rationale.trim().is_empty()
                || ex.rationale.len() > 4096
                || !prompts.insert(ex.prompt.trim())
            {
                return Err("duplicate prompt, empty or oversized field");
            }
            if f.rubric == Rubric::JsonFields {
                let value = json_object(&ex.reference);
                if !value
                    .as_ref()
                    .is_some_and(|o| (1..=12).contains(&o.len()) && o.keys().all(|k| label(k)))
                {
                    return Err("json_fields expects an object with 1 to 12 named fields");
                }
            }
        }
        Ok(())
    }

    pub(crate) fn choose(
        &self,
        index: usize,
        stream: &mut Stream,
        used: &BTreeSet<String>,
        fresh: Option<u64>,
    ) -> Result<Task, Error> {
        let f = &self.families[index];
        let available: Vec<_> = f
            .variants
            .iter()
            .filter(|v| !used.contains(&v.prompt))
            .collect();
        if available.is_empty() {
            return Err(Error::Duplicates);
        }
        let choice = match fresh {
            None => stream.below(available.len()),
            // Cyclic selection ensures an offset of one changes every fresh slot.
            Some(seed) => ((seed % available.len() as u64) as usize + index) % available.len(),
        };
        let ex = available[choice];
        Ok(Task {
            id: String::new(),
            track: Track::Replay,
            category: f.category.clone(),
            skill: f.skill.clone(),
            difficulty: f.difficulty,
            prompt: ex.prompt.clone(),
            reference: ex.reference.clone(),
            rationale: ex.rationale.clone(),
            rubric: f.rubric.clone(),
        })
    }
}

/// A strict visitor detects duplicate top-level keys, which a JSON map would overwrite.
pub fn json_object(input: &str) -> Option<serde_json::Map<String, serde_json::Value>> {
    use serde::de::{Deserializer, MapAccess, Visitor};
    struct Object;
    impl<'de> Visitor<'de> for Object {
        type Value = serde_json::Map<String, serde_json::Value>;
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("a JSON object")
        }
        fn visit_map<A: MapAccess<'de>>(self, mut a: A) -> Result<Self::Value, A::Error> {
            let mut out = Self::Value::new();
            while let Some((k, v)) = a.next_entry()? {
                if out.insert(k, v).is_some() {
                    return Err(serde::de::Error::custom("duplicate key"));
                }
            }
            Ok(out)
        }
    }
    let mut de = serde_json::Deserializer::from_str(input);
    let value = (&mut de).deserialize_map(Object).ok()?;
    de.end().ok()?;
    Some(value)
}
