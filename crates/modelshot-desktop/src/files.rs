//! The disk as the file dialog shows it. It leaves out what Windows keeps for
//! itself, as File Explorer does, and says in words why a folder stays closed.
use super::*;
use egui_file_dialog::{Disks, FileSystem, Metadata, NativeFileSystem, UserDirectories};
use std::{fs, io, path::Path};

pub(super) struct Files;

impl FileSystem for Files {
    fn read_dir(&self, path: &Path) -> io::Result<Vec<PathBuf>> {
        let entries = fs::read_dir(path).map_err(|e| closed(&e))?;
        let shown = entries.filter_map(io::Result::ok).filter(|e| !kept_back(e));
        Ok(shown.map(|entry| entry.path()).collect())
    }

    fn is_path_hidden(&self, path: &Path) -> bool {
        hidden(path)
    }

    fn metadata(&self, path: &Path) -> io::Result<Metadata> {
        NativeFileSystem.metadata(path)
    }

    fn is_dir(&self, path: &Path) -> bool {
        NativeFileSystem.is_dir(path)
    }

    fn is_file(&self, path: &Path) -> bool {
        NativeFileSystem.is_file(path)
    }

    fn get_disks(&self, canonicalize_paths: bool) -> Disks {
        NativeFileSystem.get_disks(canonicalize_paths)
    }

    fn create_dir(&self, path: &Path) -> io::Result<()> {
        NativeFileSystem.create_dir(path)
    }

    fn user_dirs(&self, canonicalize_paths: bool) -> Option<UserDirectories> {
        NativeFileSystem.user_dirs(canonicalize_paths)
    }

    fn current_dir(&self) -> io::Result<PathBuf> {
        NativeFileSystem.current_dir()
    }

    fn load_text_file_preview(&self, path: &Path, max_chars: usize) -> io::Result<String> {
        NativeFileSystem.load_text_file_preview(path, max_chars)
    }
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
