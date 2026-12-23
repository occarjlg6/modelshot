//! The disk as the file dialog shows it. It leaves out what Windows keeps for
//! itself, as File Explorer does, and says in words why a folder stays closed.
use super::*;
use egui_file_dialog::{Disks, FileSystem, Metadata, NativeFileSystem, UserDirectories};
use std::path::{Component, Path};
use std::{fs, io};

#[derive(Default)]
pub(super) struct Files {
    /// The folder that the dialog opens in. It asks at once whether that is a
    /// file, and a server that is gone would hold up the window.
    pub start: PathBuf,
}

impl FileSystem for Files {
    fn read_dir(&self, path: &Path) -> io::Result<Vec<PathBuf>> {
        let entries = fs::read_dir(near(path)).map_err(|e| closed(&e))?;
        let shown = entries.filter_map(io::Result::ok).filter(|e| !kept_back(e));
        Ok(shown.map(|entry| entry.path()).collect())
    }

    fn is_path_hidden(&self, path: &Path) -> bool {
        hidden(path)
    }

    fn metadata(&self, path: &Path) -> io::Result<Metadata> {
        NativeFileSystem.metadata(&near(path))
    }

    fn is_dir(&self, path: &Path) -> bool {
        NativeFileSystem.is_dir(&near(path))
    }

    fn is_file(&self, path: &Path) -> bool {
        path != self.start && NativeFileSystem.is_file(&near(path))
    }

    /// One entry for each mount point would list the parts of the system and
    /// name them all by the same disk.
    #[cfg(target_os = "linux")]
    fn get_disks(&self, _: bool) -> Disks {
        let mounts = fs::read("/proc/self/mounts").unwrap_or_default();
        let disk = |(name, path, stick): (String, PathBuf, bool)| {
            egui_file_dialog::Disk::new(Some(&name), &path, stick, false)
        };
        Disks::new(places(&mounts).into_iter().map(disk).collect())
    }

    #[cfg(not(target_os = "linux"))]
    fn get_disks(&self, canonicalize_paths: bool) -> Disks {
        NativeFileSystem.get_disks(canonicalize_paths)
    }

    fn create_dir(&self, path: &Path) -> io::Result<()> {
        NativeFileSystem.create_dir(&near(path))
    }

    /// Elsewhere than on Windows, the list of these folders can name some that
    /// were deleted. They are left out when their paths are resolved.
    fn user_dirs(&self, _: bool) -> Option<UserDirectories> {
        NativeFileSystem.user_dirs(cfg!(not(windows)))
    }

    fn current_dir(&self) -> io::Result<PathBuf> {
        NativeFileSystem.current_dir()
    }

    fn load_text_file_preview(&self, path: &Path, max_chars: usize) -> io::Result<String> {
        NativeFileSystem.load_text_file_preview(&near(path), max_chars)
    }
}

/// The first button of the path is "C:" on Windows. That alone does not mean
/// the drive, but the folder on it where this program was started.
pub(super) fn rooted(path: &Path) -> PathBuf {
    let mut parts = path.components();
    let Some(drive @ Component::Prefix(_)) = parts.next().filter(|_| !path.has_root()) else {
        return path.into();
    };
    let mut whole = PathBuf::from(drive.as_os_str());
    whole.push(std::path::MAIN_SEPARATOR_STR);
    whole.extend(parts);
    whole
}

/// A path that was picked or typed, also one without the folder it starts in.
pub(super) fn whole(path: PathBuf) -> PathBuf {
    near(&path)
}

/// Someone who types "docs" means a folder of the one where this program was
/// started. The button for the parent folder then asks for a path with nothing
/// in it.
fn near(path: &Path) -> PathBuf {
    let path = rooted(path);
    match std::env::current_dir() {
        Ok(here) if path.as_os_str().is_empty() => here,
        Ok(here) if path.is_relative() => here.join(path),
        _ => path,
    }
}

/// Where people look for their files: this computer, and what is mounted where
/// a file manager or a person mounts disks. No disk is asked, because one that
/// was unplugged or a server that is gone would hold up the window.
#[cfg(target_os = "linux")]
pub(super) fn places(mounts: &[u8]) -> Vec<(String, PathBuf, bool)> {
    use std::os::unix::ffi::OsStringExt;
    let mut found = std::collections::BTreeMap::new();
    for line in mounts.split(|b| *b == b'\n') {
        let Some(name) = line.split(|b| *b == b' ').nth(1) else {
            continue;
        };
        let path = PathBuf::from(std::ffi::OsString::from_vec(unescaped(name)));
        let stick = ["/media", "/run/media"].iter().any(|f| path.starts_with(f));
        // Fedora Silverblue and its relatives keep /mnt below /var.
        let disk = ["/mnt", "/var/mnt"].iter().any(|f| path.starts_with(f));
        if (stick || disk) && !of_wsl(&path) {
            found.insert(path, stick);
        }
    }
    let mut places = vec![(t!("Computer").into(), "/".into(), false)];
    places.extend(found.into_iter().map(|(path, stick)| {
        let name = path.file_name().unwrap_or(path.as_os_str());
        (name.to_string_lossy().into_owned(), path, stick)
    }));
    places
}

/// Folders that WSL and the containers in it mount for themselves. The drives
/// of Windows are beside them, and a disk that a person attached is below
/// /mnt/wsl too.
#[cfg(target_os = "linux")]
fn of_wsl(path: &Path) -> bool {
    let Ok(inside) = path.strip_prefix("/mnt/wsl") else {
        return path.starts_with("/mnt/wslg");
    };
    let name = inside.to_string_lossy();
    let own = ["docker", "rancher", "podman"];
    name.is_empty() || own.iter().any(|tool| name.starts_with(tool))
}

/// The list of mount points writes a space as \040, and other signs that would
/// break a line in the same way.
#[cfg(target_os = "linux")]
fn unescaped(name: &[u8]) -> Vec<u8> {
    let mut whole = Vec::new();
    let mut rest = name;
    while let Some((&first, tail)) = rest.split_first() {
        let code = tail.get(..3).filter(|_| first == b'\\');
        let code = code.and_then(|digits| std::str::from_utf8(digits).ok());
        match code.and_then(|digits| u8::from_str_radix(digits, 8).ok()) {
            Some(byte) => {
                whole.push(byte);
                rest = &tail[3..];
            }
            None => {
                whole.push(first);
                rest = tail;
            }
        }
    }
    whole
}

/// Why a folder cannot be shown, in place of the words and the number of the
/// system.
pub(super) fn closed(error: &io::Error) -> io::Error {
    let why = match error.kind() {
        io::ErrorKind::PermissionDenied => {
            t!("You do not have permission to open this folder.").into()
        }
        _ => sentence(&error.to_string()),
    };
    io::Error::new(error.kind(), why)
}

#[cfg(windows)]
const HIDDEN: u32 = 0x2;
#[cfg(windows)]
const SYSTEM: u32 = 0x4;

/// Whether Windows marks it as its own: hidden and part of the system. Among
/// these are the folder names of Windows XP, such as "Application Data" beside
/// AppData. They are links that nobody may list, only old programs follow them.
#[cfg(windows)]
fn kept_back(entry: &fs::DirEntry) -> bool {
    use std::os::windows::fs::MetadataExt;
    let own = |m: fs::Metadata| m.file_attributes() & (HIDDEN | SYSTEM) == HIDDEN | SYSTEM;
    entry.metadata().is_ok_and(own)
}

#[cfg(not(windows))]
fn kept_back(_: &fs::DirEntry) -> bool {
    false
}

/// The mark of the entry itself. The dialog alone looks at where a link leads,
/// which is not hidden when the link is.
#[cfg(windows)]
fn hidden(path: &Path) -> bool {
    use std::os::windows::fs::MetadataExt;
    let marked = |m: fs::Metadata| m.file_attributes() & HIDDEN != 0;
    path.symlink_metadata().is_ok_and(marked)
}

#[cfg(not(windows))]
fn hidden(path: &Path) -> bool {
    NativeFileSystem.is_path_hidden(path)
}
