//! How the desktop looks and where it opens, in `interface.json`.
//!
//! These choices are kept apart from `preferences.json`, which holds the
//! defaults of a capture and is shared with the command line. Losing this file
//! costs a few clicks, so a value that cannot be read falls back to its default
//! instead of stopping the application. It never holds a key, a permission or
//! consent.
use crate::{Error, storage::Home};
use modelshot_core::study::{now_ms, read_bounded};
use serde::{Deserialize, Deserializer, Serialize, de::DeserializeOwned};
use std::{fs, path::PathBuf};

const LIMIT: u64 = 64 * 1024;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    /// Whatever the operating system uses.
    #[default]
    System,
    Light,
    Dark,
}

/// Where the ways to the pages are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Navigation {
    /// In a menu at the top, which leaves the window to the page.
    #[default]
    Menu,
    Sidebar,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sidebar {
    /// Names as well as icons, as long as the window has room for them.
    #[default]
    Automatic,
    Compact,
}

/// How large text and controls are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextSize {
    /// Whatever suits the height of the display.
    Automatic,
    /// In percent, the same on every display.
    #[serde(untagged)]
    Percent(u16),
}

impl TextSize {
    /// The size of somebody who chose none, in percent.
    pub const USUAL: u16 = 110;
}

/// The page the application opens on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Start {
    #[default]
    Snapshots,
    New,
    Benchmarks,
}

/// The window as it was last left, in points of the display.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Window {
    pub width: u16,
    pub height: u16,
    #[serde(default)]
    pub maximized: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Interface {
    /// The code of the language on the screen, such as `es`. `None` is English,
    /// and nothing changes it but a person. Files and the command line are in
    /// English whatever it says.
    #[serde(deserialize_with = "or_default")]
    pub language: Option<String>,
    /// `None` is the usual size, and stays `None` in the file. So whoever never
    /// chose one follows a later version that has another usual size.
    #[serde(deserialize_with = "or_default")]
    pub text_size: Option<TextSize>,
    #[serde(deserialize_with = "or_default")]
    pub theme: Theme,
    #[serde(deserialize_with = "or_default")]
    pub navigation: Navigation,
    /// What the sidebar shows, when it is on the screen.
    #[serde(deserialize_with = "or_default")]
    pub sidebar: Sidebar,
    #[serde(deserialize_with = "or_default")]
    pub start: Start,
    #[serde(deserialize_with = "or_default")]
    pub reduce_motion: bool,
    #[serde(deserialize_with = "or_default")]
    pub forget_window: bool,
    #[serde(deserialize_with = "or_default")]
    pub window: Option<Window>,
    /// The width of the list of answers, once it was changed by hand.
    #[serde(deserialize_with = "or_default")]
    pub answer_list: Option<u16>,
    /// The guided tour was taken to its end.
    #[serde(deserialize_with = "or_default")]
    pub tour_taken: bool,
    /// The first steps were put away before they were all done.
    #[serde(deserialize_with = "or_default")]
    pub steps_hidden: bool,
    /// An own benchmark was written and kept.
    #[serde(deserialize_with = "or_default")]
    pub benchmark_written: bool,
}

impl Interface {
    /// The smallest and the largest size of text and controls, in percent.
    pub const TEXT_SIZES: std::ops::RangeInclusive<u16> = 80..=200;

    /// Everything a person chose back to its default. What the application
    /// noticed by itself, such as the size of the window, stays.
    pub fn reset(&mut self) {
        *self = Self {
            window: self.window,
            tour_taken: self.tour_taken,
            benchmark_written: self.benchmark_written,
            ..Self::default()
        };
    }

    /// The choices that differ from `before`, on top of those in `file`. So
    /// two open windows keep what was changed in each of them.
    fn over(&self, before: &Self, file: Self) -> Self {
        fn newer<T: Clone + PartialEq>(mine: &T, before: &T, file: T) -> T {
            if mine == before { file } else { mine.clone() }
        }
        macro_rules! merged {
            ($($field:ident),+) => {
                Self { $($field: newer(&self.$field, &before.$field, file.$field)),+ }
            };
        }
        merged!(
            language,
            text_size,
            theme,
            navigation,
            sidebar,
            start,
            reduce_motion,
            forget_window,
            window,
            answer_list,
            tour_taken,
            steps_hidden,
            benchmark_written
        )
    }

    fn sane(mut self) -> Self {
        if let Some(TextSize::Percent(size)) = &mut self.text_size {
            let (least, most) = Self::TEXT_SIZES.into_inner();
            *size = (*size).clamp(least, most);
        }
        self
    }
}

/// One value that is missing or not understood must not cost the others.
fn or_default<'de, D, T>(source: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned + Default,
{
    let value = serde_json::Value::deserialize(source)?;
    Ok(serde_json::from_value(value).unwrap_or_default())
}

impl Home {
    pub fn interface_path(&self) -> PathBuf {
        self.0.join("interface.json")
    }

    /// Never fails. Without a usable file the interface looks as it came.
    pub fn interface(&self) -> Interface {
        self.read_interface().unwrap_or_default().sane()
    }

    fn read_interface(&self) -> Option<Interface> {
        let path = self.interface_path();
        if !path.symlink_metadata().ok()?.is_file() {
            return None;
        }
        serde_json::from_slice(&read_bounded(&path, LIMIT).ok()?).ok()
    }

    /// Write what changed since `before`, and leave the rest as another window
    /// may have saved it. The file is replaced in one step. One that could not
    /// be read is put aside first, so nothing a person wrote by hand is lost.
    pub fn save_interface(&self, interface: &Interface, before: &Interface) -> Result<(), Error> {
        // Two windows that close together save at the same moment.
        let _lock = self.lock()?;
        let path = self.interface_path();
        let found = self.read_interface();
        let merged = match &found {
            Some(file) => interface.over(before, file.clone().sane()),
            None => interface.clone(),
        };
        if path.symlink_metadata().is_ok() && found.is_none() {
            let stamp = format!("{}-{}", std::process::id(), now_ms()?);
            fs::rename(
                &path,
                self.0.join(format!("interface-damaged-{stamp}.json")),
            )?;
        }
        self.replace(&path, &serde_json::to_vec_pretty(&merged)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choices_return_and_damage_costs_only_what_is_damaged() {
        let root = std::env::temp_dir().join(format!(
            "modelshot-interface-{}-{}",
            std::process::id(),
            now_ms().unwrap()
        ));
        let home = Home(root.clone());
        home.init().unwrap();
        assert_eq!(home.interface(), Interface::default());
        let chosen = Interface {
            language: Some("de".into()),
            text_size: Some(TextSize::Percent(150)),
            theme: Theme::Dark,
            navigation: Navigation::Sidebar,
            sidebar: Sidebar::Compact,
            start: Start::Benchmarks,
            reduce_motion: true,
            forget_window: true,
            window: Some(Window {
                width: 1400,
                height: 900,
                maximized: true,
            }),
            answer_list: Some(320),
            tour_taken: true,
            steps_hidden: true,
            benchmark_written: true,
        };
        home.save_interface(&chosen, &Interface::default()).unwrap();
        assert_eq!(home.interface(), chosen);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = home
                .interface_path()
                .metadata()
                .unwrap()
                .permissions()
                .mode();
            assert_eq!(mode & 0o077, 0);
        }

        // A later version may know more themes, sizes and settings.
        let edited =
            r#"{"theme":"sepia","language":7,"text_size":900,"sidebar":"compact","future":[1]}"#;
        fs::write(home.interface_path(), edited).unwrap();
        let read = home.interface();
        assert_eq!(read.language, None);
        assert_eq!(read.theme, Theme::System);
        assert_eq!(read.text_size, Some(TextSize::Percent(200)));
        assert_eq!(read.sidebar, Sidebar::Compact);

        fs::write(home.interface_path(), "{broken by hand").unwrap();
        assert_eq!(home.interface(), Interface::default());
        home.save_interface(&chosen, &chosen).unwrap();
        assert_eq!(home.interface(), chosen);
        let kept = fs::read_dir(&root).unwrap().flatten().find(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .starts_with("interface-damaged-")
        });
        let kept = fs::read_to_string(kept.unwrap().path()).unwrap();
        assert_eq!(kept, "{broken by hand");

        let mut reset = chosen.clone();
        reset.reset();
        assert_eq!(reset.language, None);
        assert_eq!(reset.text_size, None);
        assert_eq!(reset.theme, Theme::System);
        assert_eq!(reset.navigation, Navigation::Menu);
        assert_eq!(reset.window, chosen.window);
        assert!(reset.tour_taken);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_size_of_text_is_a_number_or_follows_the_display() {
        let read = |file: &str| {
            let interface: Interface = serde_json::from_str(file).unwrap();
            interface.sane().text_size
        };
        // Nobody chose one, or a later version knows more than a number.
        for file in ["{}", r#"{"text_size":null}"#, r#"{"text_size":"huge"}"#] {
            assert_eq!(read(file), None, "{file}");
        }
        assert_eq!(read(r#"{"text_size":140}"#), Some(TextSize::Percent(140)));
        assert_eq!(read(r#"{"text_size":10}"#), Some(TextSize::Percent(80)));
        for (size, written) in [
            (None, r#""text_size":null"#),
            (Some(TextSize::Automatic), r#""text_size":"automatic""#),
            (Some(TextSize::Percent(90)), r#""text_size":90"#),
        ] {
            let interface = Interface {
                text_size: size,
                ..Interface::default()
            };
            let file = serde_json::to_string(&interface).unwrap();
            assert!(file.contains(written), "{file}");
            assert_eq!(read(&file), size);
        }
    }

    #[test]
    fn two_windows_keep_what_each_of_them_changed() {
        let root = std::env::temp_dir().join(format!(
            "modelshot-windows-{}-{}",
            std::process::id(),
            now_ms().unwrap()
        ));
        let home = Home(root.clone());
        home.init().unwrap();
        let opened = home.interface();
        let mut first = opened.clone();
        let mut second = opened.clone();
        second.text_size = Some(TextSize::Percent(180));
        second.theme = Theme::Dark;
        home.save_interface(&second, &opened).unwrap();
        // The other window knows nothing of it and only changed its size.
        first.window = Some(Window {
            width: 1000,
            height: 700,
            maximized: false,
        });
        home.save_interface(&first, &opened).unwrap();
        let read = home.interface();
        assert_eq!(read.text_size, Some(TextSize::Percent(180)));
        assert_eq!(read.theme, Theme::Dark);
        assert_eq!(read.window, first.window);
        // The last word on the same choice counts.
        let before = first.clone();
        first.theme = Theme::Light;
        home.save_interface(&first, &before).unwrap();
        assert_eq!(home.interface().theme, Theme::Light);
        assert_eq!(home.interface().text_size, Some(TextSize::Percent(180)));

        // Both close at the same moment, and this takes the folder with it.
        fs::remove_dir_all(&root).unwrap();
        let wide = |width| Window {
            width,
            height: 700,
            maximized: false,
        };
        for round in 0..50 {
            let before = home.interface();
            let mut size = before.clone();
            size.window = Some(wide(900 + round));
            let mut list = before.clone();
            list.answer_list = Some(300 + round);
            std::thread::scope(|scope| {
                for mine in [&size, &list] {
                    scope.spawn(|| home.save_interface(mine, &before).unwrap());
                }
            });
            let read = home.interface();
            assert_eq!(read.window, size.window);
            assert_eq!(read.answer_list, list.answer_list);
        }
        fs::remove_dir_all(root).unwrap();
    }
}
