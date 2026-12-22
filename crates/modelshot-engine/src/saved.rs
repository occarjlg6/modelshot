//! Models and settings profiles that the owner of this computer names and
//! keeps for later runs.
//!
//! They live in `saved.json`, apart from the defaults both clients share.
//! The file holds choices only. A key, a permission, a benchmark or a result
//! has no field here, and a credential typed into one of the texts is refused.
//! Snapshots never refer to this file: each one keeps the settings it used.
use crate::{Error, ensure_private, looks_like_key, storage::Home};
use modelshot_core::study::{Model, Provider, read_bounded};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const VERSION: u32 = 1;
const MAX_FILE: u64 = 4 * 1024 * 1024;
const MAX_ENTRIES: usize = 200;
const MAX_NAME: usize = 80;

/// One exact model identifier at one provider, with an optional short name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedModel {
    pub provider: Provider,
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
    /// The address of a server on this computer, when it is not the usual one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub endpoint: Option<String>,
}

impl SavedModel {
    pub fn new(provider: Provider, id: &str) -> Self {
        Self {
            provider,
            id: id.trim().into(),
            alias: None,
            endpoint: None,
        }
    }

    /// The short name, or the identifier when there is none.
    pub fn name(&self) -> &str {
        self.alias.as_deref().unwrap_or(&self.id)
    }

    /// Whether both lead to the same requests, whatever they are called.
    pub fn same(&self, other: &Self) -> bool {
        (self.provider, &self.id, &self.endpoint) == (other.provider, &other.id, &other.endpoint)
    }

    fn validate(&self) -> Result<(), Error> {
        let mut model = Model::new(self.provider, self.id.clone());
        model.endpoint.clone_from(&self.endpoint);
        model.validate()?;
        self.alias.as_deref().map_or(Ok(()), named)
    }
}

/// Generation settings and limits, independent of any model or benchmark. A
/// setting that is left out keeps its default, which is the provider's own
/// for the temperature, top p and the reasoning effort.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_output_tokens: Option<u32>,
    /// The most requests of one run, retries included.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_requests: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_seconds: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retries: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning_effort: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub system_prompt: Option<String>,
}

/// A request with a profile applied to it.
#[derive(Clone, Debug, PartialEq)]
pub struct Applied {
    pub model: Model,
    /// Settings of the profile that this provider does not take. They are
    /// left out of `model`, never sent in another form.
    pub unsupported: Vec<&'static str>,
}

/// A bound that one choice of settings lifts above another. Without a value
/// nothing bounds it but the plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Raised {
    pub limit: &'static str,
    pub from: Option<u32>,
    pub to: Option<u32>,
}

impl Profile {
    /// The settings of a request. Its system prompt stays out, because it
    /// would travel with every run that uses the profile. Add it on purpose.
    pub fn of(name: &str, model: &Model) -> Self {
        Self {
            name: name.trim().into(),
            max_output_tokens: model.max_output_tokens,
            max_requests: model.max_requests,
            temperature: model.temperature,
            top_p: model.top_p,
            timeout_seconds: Some(model.timeout_seconds),
            retries: Some(model.retries),
            reasoning_effort: model.reasoning_effort.clone(),
            system_prompt: None,
        }
    }

    /// The same request with these settings. What the profile leaves out goes
    /// back to its default, so the result does not depend on what was chosen
    /// before. Two things stay as they are: a system prompt the profile does
    /// not replace, and the reported spending at which a run stops.
    pub fn apply(&self, model: &Model) -> Applied {
        let provider = model.provider;
        if !provider.remote() && !provider.local() {
            let unsupported = self.settings();
            return Applied {
                model: model.clone(),
                unsupported,
            };
        }
        let defaults = Model::new(provider, model.requested.clone());
        let effort = self.reasoning_effort.as_ref();
        let refused = effort.is_some() && !provider.reasoning_effort();
        Applied {
            model: Model {
                max_output_tokens: self.max_output_tokens.or(defaults.max_output_tokens),
                max_requests: self.max_requests,
                temperature: self.temperature,
                top_p: self.top_p,
                timeout_seconds: self.timeout_seconds.unwrap_or(defaults.timeout_seconds),
                retries: self.retries.unwrap_or(defaults.retries),
                reasoning_effort: effort.filter(|_| !refused).cloned(),
                system_prompt: self
                    .system_prompt
                    .clone()
                    .or_else(|| model.system_prompt.clone()),
                ..model.clone()
            },
            unsupported: if refused {
                vec!["reasoning effort"]
            } else {
                Vec::new()
            },
        }
    }

    /// The names of the settings this profile fixes.
    pub fn settings(&self) -> Vec<&'static str> {
        [
            ("output tokens", self.max_output_tokens.is_some()),
            ("request cap", self.max_requests.is_some()),
            ("temperature", self.temperature.is_some()),
            ("top p", self.top_p.is_some()),
            ("timeout", self.timeout_seconds.is_some()),
            ("retries", self.retries.is_some()),
            ("reasoning effort", self.reasoning_effort.is_some()),
            ("system prompt", self.system_prompt.is_some()),
        ]
        .into_iter()
        .filter_map(|(name, set)| set.then_some(name))
        .collect()
    }

    fn validate(&self) -> Result<(), Error> {
        named(&self.name)?;
        // This local provider takes every setting a profile can hold.
        let any = Model::new(Provider::Compatible, "model".into());
        self.apply(&any).model.validate()?;
        Ok(())
    }
}

/// The limits that `after` lifts above `before`, in the order they are shown.
pub fn raised(before: &Model, after: &Model) -> Vec<Raised> {
    let above = |from: Option<u32>, to: Option<u32>| match (from, to) {
        (Some(from), Some(to)) => to > from,
        (Some(_), None) => true,
        (None, _) => false,
    };
    [
        ("Request cap", before.max_requests, after.max_requests),
        (
            "Output tokens",
            before.max_output_tokens,
            after.max_output_tokens,
        ),
        (
            "Retries",
            Some(before.retries.into()),
            Some(after.retries.into()),
        ),
        (
            "Timeout in seconds",
            Some(before.timeout_seconds),
            Some(after.timeout_seconds),
        ),
    ]
    .into_iter()
    .filter(|&(_, from, to)| above(from, to))
    .map(|(limit, from, to)| Raised { limit, from, to })
    .collect()
}

fn named(name: &str) -> Result<(), Error> {
    if name.trim().is_empty() || name.trim() != name {
        return Err(Error::Saved("enter a name"));
    }
    if name.chars().count() > MAX_NAME || name.chars().any(char::is_control) {
        return Err(Error::Saved("use a name of at most 80 characters"));
    }
    Ok(())
}

fn alike(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Saved {
    version: u32,
    #[serde(default)]
    models: Vec<SavedModel>,
    #[serde(default)]
    profiles: Vec<Profile>,
}

impl Default for Saved {
    fn default() -> Self {
        Self {
            version: VERSION,
            models: Vec::new(),
            profiles: Vec::new(),
        }
    }
}

impl Saved {
    pub fn models(&self) -> &[SavedModel] {
        &self.models
    }

    pub fn profiles(&self) -> &[Profile] {
        &self.profiles
    }

    /// Everything that a person types to tell the entries apart.
    fn names(&self) -> impl Iterator<Item = &str> {
        let models = self.models.iter();
        let models = models.flat_map(|m| [Some(m.id.as_str()), m.alias.as_deref()]);
        let profiles = self.profiles.iter().map(|p| p.name.as_str());
        models.flatten().chain(profiles)
    }

    pub fn profile(&self, name: &str) -> Option<&Profile> {
        self.profiles.iter().find(|p| p.name == name)
    }

    /// Keep a model. One that is already there only takes the new alias.
    pub fn keep_model(&mut self, model: SavedModel) {
        match self.models.iter_mut().find(|m| m.same(&model)) {
            Some(known) => {
                if model.alias.is_some() {
                    known.alias = model.alias;
                }
            }
            None => self.models.push(model),
        }
    }

    /// Put `new` in the place of `old`, or remove it.
    pub fn change_model(&mut self, old: &SavedModel, new: Option<SavedModel>) -> Result<(), Error> {
        change(&mut self.models, old, new)
    }

    pub fn add_profile(&mut self, profile: Profile) {
        self.profiles.push(profile);
    }

    /// Put `new` in the place of `old`, or remove it.
    pub fn change_profile(&mut self, old: &Profile, new: Option<Profile>) -> Result<(), Error> {
        change(&mut self.profiles, old, new)
    }

    /// A name for a copy of a profile that no other profile has.
    pub fn copy_name(&self, name: &str) -> String {
        // Room for the ending, also under a name of the full length.
        let short: String = name.chars().take(MAX_NAME - 10).collect();
        let short = short.trim_end();
        let free = |name: &String| !self.profiles.iter().any(|p| alike(&p.name, name));
        let mut copies = (1..).map(|n| match n {
            1 => format!("{short} copy"),
            n => format!("{short} copy {n}"),
        });
        copies.find(free).unwrap_or_default()
    }

    fn validate(&self) -> Result<(), Error> {
        if self.version != VERSION {
            return Err(Error::SavedFile);
        }
        if self.models.len() > MAX_ENTRIES || self.profiles.len() > MAX_ENTRIES {
            return Err(Error::Saved("delete an entry first. 200 can be kept"));
        }
        for (i, model) in self.models.iter().enumerate() {
            model.validate()?;
            for other in &self.models[..i] {
                if model.same(other) {
                    return Err(Error::Saved("this model is already saved"));
                }
                if let (Some(a), Some(b)) = (&model.alias, &other.alias)
                    && model.provider == other.provider
                    && alike(a, b)
                {
                    return Err(Error::Saved(
                        "another model of this provider has the same alias",
                    ));
                }
            }
        }
        for (i, profile) in self.profiles.iter().enumerate() {
            profile.validate()?;
            if self.profiles[..i]
                .iter()
                .any(|p| alike(&p.name, &profile.name))
            {
                return Err(Error::Saved("another profile has the same name"));
            }
        }
        ensure_private(self)
    }
}

fn change<T: PartialEq>(list: &mut Vec<T>, old: &T, new: Option<T>) -> Result<(), Error> {
    let at = list
        .iter()
        .position(|entry| entry == old)
        .ok_or(Error::Saved(
            "this entry was changed in another window. Open the list again",
        ))?;
    match new {
        Some(new) => list[at] = new,
        None => {
            list.remove(at);
        }
    }
    Ok(())
}

impl Home {
    pub fn saved_path(&self) -> PathBuf {
        self.0.join("saved.json")
    }

    /// The saved models and profiles. A missing file is an empty list. A file
    /// that cannot be read stays as it is, and nothing is written over it.
    pub fn saved(&self) -> Result<Saved, Error> {
        let path = self.saved_path();
        match path.symlink_metadata() {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Saved::default()),
            Ok(meta) if meta.is_file() => {}
            _ => return Err(Error::SavedFile),
        }
        let bytes = read_bounded(&path, MAX_FILE).map_err(|_| Error::SavedFile)?;
        let saved: Saved = serde_json::from_slice(&bytes).map_err(|_| Error::SavedFile)?;
        saved.validate().map_err(|e| match e {
            Error::Credential(_) => e,
            _ => Error::SavedFile,
        })?;
        Ok(saved)
    }

    /// Read the file again, change it and replace it in one step. Another
    /// window may have saved something since this one read it.
    pub fn change_saved(
        &self,
        change: impl FnOnce(&mut Saved) -> Result<(), Error>,
    ) -> Result<Saved, Error> {
        let mut saved = self.saved()?;
        let before = saved.clone();
        change(&mut saved)?;
        saved.validate()?;
        // Only what is new. An entry of before can still be corrected.
        if saved
            .names()
            .any(|name| looks_like_key(name) && !before.names().any(|n| n == name))
        {
            return Err(Error::Saved(
                "this looks like an API key, and names are saved as plain text. Type a name instead",
            ));
        }
        let bytes = serde_json::to_vec_pretty(&saved)?;
        // A larger file could be written, but never read again.
        if bytes.len() as u64 > MAX_FILE {
            return Err(Error::Saved("delete an entry first. The list is full"));
        }
        self.keep(&self.saved_path(), "your models and profiles", &bytes)?;
        Ok(saved)
    }

    /// Keep one model. Nothing is asked of its provider.
    pub fn save_model(&self, model: SavedModel) -> Result<Saved, Error> {
        self.change_saved(|saved| {
            saved.keep_model(model);
            Ok(())
        })
    }

    /// Move an unreadable file aside, so a new one can be started. Returns
    /// where the old one is.
    pub fn reset_saved(&self) -> Result<Option<PathBuf>, Error> {
        self.set_aside(&self.saved_path(), "saved")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn a_failed_write_names_what_was_not_kept() {
        let folder = Folder::new("kept");
        let missing = folder.0.0.join("missing").join("saved.json");
        let failed = folder.0.keep(&missing, "your defaults", b"{}");
        let text = failed.unwrap_err().to_string();
        assert!(text.starts_with("could not save your defaults: "), "{text}");
    }

    #[test]
    fn a_key_kept_before_can_be_corrected_but_no_new_one_is_taken() {
        let folder = Folder::new("key-names");
        let key = SavedModel::new(Provider::Openai, "sk-ant-qa-synthetic-for-tests");
        let old = Saved {
            models: vec![key.clone()],
            ..Default::default()
        };
        fs::create_dir_all(&folder.0.0).unwrap();
        fs::write(folder.0.saved_path(), serde_json::to_vec(&old).unwrap()).unwrap();
        let alias = |name: &str| {
            let named = SavedModel {
                alias: Some(name.into()),
                ..key.clone()
            };
            folder.0.change_saved(|s| {
                s.keep_model(named);
                Ok(())
            })
        };
        assert!(alias("sk-or-qa-synthetic-for-tests").is_err());
        assert!(alias("Daily").is_ok());
        let fixed = SavedModel::new(Provider::Openai, "example-mini");
        let now = folder.0.saved().unwrap().models()[0].clone();
        let changed = folder.0.change_saved(|s| s.change_model(&now, Some(fixed)));
        assert_eq!(changed.unwrap().models()[0].id, "example-mini");
    }

    #[test]
    fn a_file_too_large_to_be_read_again_is_not_written() {
        let folder = Folder::new("large");
        let add = |n: usize| {
            folder.0.change_saved(|s| {
                s.add_profile(Profile {
                    name: format!("Profile {n}"),
                    // Each quote takes two bytes in the file.
                    system_prompt: Some("\"".repeat(16 * 1024)),
                    ..Default::default()
                });
                Ok(())
            })
        };
        let refused = (0..MAX_ENTRIES).find(|n| add(*n).is_err());
        let kept = refused.expect("a limit before the number of entries");
        assert!(kept > 100);
        assert_eq!(folder.0.saved().unwrap().profiles().len(), kept);
    }

    struct Folder(Home);
    impl Folder {
        fn new(name: &str) -> Self {
            let path =
                std::env::temp_dir().join(format!("modelshot-saved-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            Self(Home(path))
        }
    }
    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0.0);
        }
    }

    fn profile(name: &str) -> Profile {
        Profile {
            name: name.into(),
            ..Default::default()
        }
    }

    #[test]
    fn models_survive_a_restart_and_can_be_edited_and_deleted() {
        let folder = Folder::new("models");
        let home = &folder.0;
        assert_eq!(home.saved().unwrap(), Saved::default());
        assert!(!home.0.exists(), "reading must not create anything");

        let first = SavedModel::new(Provider::Anthropic, "  example-large  ");
        assert_eq!(first.id, "example-large");
        home.save_model(first.clone()).unwrap();
        let second = SavedModel {
            alias: Some("Fast".into()),
            ..SavedModel::new(Provider::Anthropic, "example-small")
        };
        home.save_model(second.clone()).unwrap();
        let local = SavedModel {
            endpoint: Some("http://127.0.0.1:1234".into()),
            ..SavedModel::new(Provider::Compatible, "example-small")
        };
        home.save_model(local.clone()).unwrap();
        // The same pair again changes nothing, and an alias is taken over.
        home.save_model(first.clone()).unwrap();
        let named = SavedModel {
            alias: Some("Careful".into()),
            ..first.clone()
        };
        home.save_model(named.clone()).unwrap();
        let read = home.saved().unwrap();
        assert_eq!(read.models(), [named.clone(), second.clone(), local]);
        assert_eq!(read.models()[0].name(), "Careful");

        // The text holds the choice and nothing else.
        let text = fs::read_to_string(home.saved_path()).unwrap();
        for word in ["key", "consent", "allow", "execute", "secret"] {
            assert!(!text.contains(word), "{text}");
        }

        let moved = SavedModel {
            id: "example-huge".into(),
            ..named.clone()
        };
        home.change_saved(|s| s.change_model(&named, Some(moved.clone())))
            .unwrap();
        home.change_saved(|s| s.change_model(&second, None))
            .unwrap();
        assert_eq!(home.saved().unwrap().models()[0], moved);
        assert_eq!(home.saved().unwrap().models().len(), 2);
        // An entry that is gone cannot be changed by a window that shows it.
        assert!(
            home.change_saved(|s| s.change_model(&second, Some(moved.clone())))
                .is_err()
        );
        assert_eq!(fs::read_dir(&home.0).unwrap().count(), 1, "leftover files");
    }

    #[test]
    fn invalid_entries_are_refused_and_leave_the_file_alone() {
        let folder = Folder::new("invalid");
        let home = &folder.0;
        let good = SavedModel {
            alias: Some("Daily".into()),
            ..SavedModel::new(Provider::Openai, "example")
        };
        home.save_model(good.clone()).unwrap();
        let before = fs::read(home.saved_path()).unwrap();
        for bad in [
            SavedModel::new(Provider::Openai, ""),
            SavedModel::new(Provider::Openai, "two\nlines"),
            SavedModel::new(Provider::Mock, "unknown"),
            SavedModel {
                alias: Some("daily".into()),
                ..SavedModel::new(Provider::Openai, "other")
            },
            SavedModel {
                alias: Some(" ".into()),
                ..SavedModel::new(Provider::Openai, "other")
            },
            SavedModel {
                endpoint: Some("http://192.0.2.1:80".into()),
                ..SavedModel::new(Provider::Ollama, "other")
            },
            SavedModel {
                endpoint: Some("http://127.0.0.1:8080".into()),
                ..SavedModel::new(Provider::Openai, "other")
            },
        ] {
            assert!(home.save_model(bad.clone()).is_err(), "{bad:?}");
        }
        for bad in [
            profile(""),
            profile(&"x".repeat(81)),
            Profile {
                temperature: Some(2.5),
                ..profile("Hot")
            },
            Profile {
                max_requests: Some(0),
                ..profile("None")
            },
            Profile {
                reasoning_effort: Some("extreme".into()),
                ..profile("Deep")
            },
            Profile {
                system_prompt: Some("x".repeat(16 * 1024 + 1)),
                ..profile("Long")
            },
        ] {
            let added = home.change_saved(|s| {
                s.add_profile(bad.clone());
                Ok(())
            });
            assert!(added.is_err(), "{bad:?}");
        }
        assert_eq!(fs::read(home.saved_path()).unwrap(), before);
        // The same alias at another provider is a different model.
        home.save_model(SavedModel {
            alias: Some("Daily".into()),
            ..SavedModel::new(Provider::Openrouter, "example")
        })
        .unwrap();
    }

    #[test]
    fn a_damaged_or_newer_file_is_never_overwritten() {
        let folder = Folder::new("damaged");
        let home = &folder.0;
        fs::create_dir_all(&home.0).unwrap();
        for text in [
            "{",
            r#"{"version":2,"models":[],"profiles":[]}"#,
            r#"{"version":1,"models":[],"profiles":[],"api_key":"x"}"#,
            r#"{"version":1,"models":[{"provider":"openai","id":"a","key":"x"}]}"#,
            r#"{"version":1,"profiles":[{"name":"a","consent":true}]}"#,
        ] {
            fs::write(home.saved_path(), text).unwrap();
            assert!(matches!(home.saved(), Err(Error::SavedFile)), "{text}");
            let model = SavedModel::new(Provider::Openai, "example");
            assert!(home.save_model(model).is_err());
            assert_eq!(fs::read_to_string(home.saved_path()).unwrap(), text);
        }
        let last = fs::read(home.saved_path()).unwrap();
        let old = home.reset_saved().unwrap().unwrap();
        assert_eq!(fs::read(&old).unwrap(), last);
        assert_eq!(home.saved().unwrap(), Saved::default());
        assert!(home.reset_saved().unwrap().is_none());
        home.save_model(SavedModel::new(Provider::Openai, "example"))
            .unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn the_file_is_private_and_a_link_is_not_followed() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let folder = Folder::new("private");
        let home = &folder.0;
        home.save_model(SavedModel::new(Provider::Openai, "example"))
            .unwrap();
        let mode = fs::metadata(home.saved_path())
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
        let target = home.0.join("elsewhere.json");
        fs::rename(home.saved_path(), &target).unwrap();
        symlink(&target, home.saved_path()).unwrap();
        assert!(matches!(home.saved(), Err(Error::SavedFile)));
    }

    #[test]
    fn a_profile_fixes_what_it_names_and_leaves_the_rest_to_the_defaults() {
        let mut model = Model::new(Provider::Openrouter, "example/model".into());
        model.system_prompt = Some("Answer briefly.".into());
        model.temperature = Some(0.7);
        model.max_requests = Some(1);
        model.retries = 2;
        model.stop_at_usd = Some("1.5".parse().unwrap());
        let economy = Profile {
            max_requests: Some(12),
            reasoning_effort: Some("low".into()),
            ..profile("Twelve")
        };
        let applied = economy.apply(&model);
        assert!(applied.unsupported.is_empty());
        let after = &applied.model;
        assert_eq!(after.max_requests, Some(12));
        assert_eq!(after.reasoning_effort.as_deref(), Some("low"));
        // Left out, so not sent, and not turned into a number either.
        assert_eq!((after.temperature, after.top_p), (None, None));
        assert_eq!((after.retries, after.timeout_seconds), (0, 90));
        assert_eq!(after.max_output_tokens, Some(512));
        // Neither belongs to this profile.
        assert_eq!(after.system_prompt, model.system_prompt);
        assert_eq!(after.stop_at_usd, model.stop_at_usd);
        assert_eq!(after.requested, model.requested);
        assert_eq!(
            raised(&model, after),
            [Raised {
                limit: "Request cap",
                from: Some(1),
                to: Some(12)
            }]
        );
        // The result is the same whatever was chosen before.
        assert_eq!(economy.apply(after).model, *after);

        let open = profile("Defaults").apply(after).model;
        assert_eq!(raised(after, &open)[0].to, None);
        assert!(raised(&open, after).is_empty());
    }

    #[test]
    fn a_setting_the_provider_refuses_is_named_and_left_out() {
        let deep = Profile {
            max_output_tokens: Some(4096),
            reasoning_effort: Some("high".into()),
            ..profile("Deep")
        };
        for provider in [Provider::Anthropic, Provider::Gemini, Provider::Ollama] {
            let applied = deep.apply(&Model::new(provider, "example".into()));
            assert_eq!(applied.unsupported, ["reasoning effort"]);
            assert_eq!(applied.model.reasoning_effort, None);
            assert_eq!(applied.model.max_output_tokens, Some(4096));
            applied.model.validate().unwrap();
        }
        // Nothing is requested here, so nothing in the profile has an effect.
        let mock = Model::new(Provider::Mock, "perfect".into());
        let applied = deep.apply(&mock);
        assert_eq!(applied.model, mock);
        assert_eq!(applied.unsupported, ["output tokens", "reasoning effort"]);
    }

    #[test]
    fn a_system_prompt_is_only_kept_on_purpose() {
        let mut model = Model::new(Provider::Openai, "example".into());
        model.system_prompt = Some("Answer briefly.".into());
        model.top_p = Some(0.9);
        let mut kept = Profile::of(" Brief ", &model);
        assert_eq!((kept.name.as_str(), &kept.system_prompt), ("Brief", &None));
        assert_eq!(kept.apply(&model).model, model);
        kept.system_prompt.clone_from(&model.system_prompt);
        let bare = Model::new(Provider::Openai, "example".into());
        assert_eq!(kept.apply(&bare).model, model);
    }

    #[test]
    fn copies_get_a_name_of_their_own() {
        let mut saved = Saved::default();
        saved.add_profile(profile("Quick"));
        assert_eq!(saved.copy_name("Quick"), "Quick copy");
        saved.add_profile(profile("quick COPY"));
        assert_eq!(saved.copy_name("Quick"), "Quick copy 2");
        let long = "x".repeat(MAX_NAME);
        saved.add_profile(profile(&long));
        saved.add_profile(profile(&saved.copy_name(&long)));
        saved.validate().unwrap();
        saved.add_profile(profile("Quick"));
        assert!(saved.validate().is_err());
    }
}
