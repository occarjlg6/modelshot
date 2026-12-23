//! Shows a saved file in the file manager. The suggested folder for saved
//! files is one that every system hides, so its path alone is little help.
use modelshot_lang::{same, t};
use std::{ffi::OsString, io, path::Path, process::Command};

/// The file manager and what it is told. Windows and macOS select the file.
/// Linux has no common way to do that, so there the folder opens, as it does
/// for a file that is `gone`.
fn manager(path: &Path, gone: bool) -> (OsString, Vec<OsString>) {
    let folder = path.parent().unwrap_or(path);
    if cfg!(windows) {
        let root =
            std::env::var_os(same!("SystemRoot")).unwrap_or_else(|| same!("C:\\Windows").into());
        let (word, shown) = if gone {
            ("\"", folder)
        } else {
            ("/select,\"", path)
        };
        let mut select = OsString::from(word);
        select.push(plain(&shown.to_string_lossy()));
        select.push("\"");
        (Path::new(&root).join("explorer.exe").into(), vec![select])
    } else if cfg!(target_os = "macos") {
        let words = if gone {
            vec![folder.into()]
        } else {
            vec!["-R".into(), path.into()]
        };
        ("/usr/bin/open".into(), words)
    } else {
        ("xdg-open".into(), vec![folder.into()])
    }
}

/// A path as Explorer knows it. A folder of the network comes from the file
/// dialog in the long form of Windows, which Explorer does not open.
fn plain(path: &str) -> String {
    match path.strip_prefix(same!(r"\\?\UNC\")) {
        Some(share) => format!(r"\\{share}"),
        None => path.strip_prefix(r"\\?\").unwrap_or(path).into(),
    }
}

pub fn show(path: &Path) -> io::Result<()> {
    let gone = path.symlink_metadata().is_err();
    if gone {
        // Explorer would open another folder without a word.
        path.parent().unwrap_or(path).symlink_metadata()?;
    }
    let (program, words) = manager(path, gone);
    let name = program.to_string_lossy().into_owned();
    let mut command = Command::new(program);
    // Explorer reads its own command line, with the quotation marks inside.
    #[cfg(windows)]
    for word in words {
        std::os::windows::process::CommandExt::raw_arg(&mut command, word);
    }
    #[cfg(not(windows))]
    command.args(words);
    let mut child = command.spawn().map_err(|e| match e.kind() {
        // Else it reads as if the folder did not exist.
        io::ErrorKind::NotFound => {
            io::Error::other(t!("The program {name} is not installed.", name = name))
        }
        _ => e,
    })?;
    // Its answer says nothing: Explorer always ends with an error.
    std::thread::spawn(move || child.wait());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_manager_gets_the_path_as_one_piece() {
        let file = Path::new("/a folder/with it/report 1.html");
        let told = |gone| {
            let (program, words) = manager(file, gone);
            let words = words.into_iter().map(|w| w.into_string().unwrap());
            (program, words.collect::<Vec<_>>())
        };
        let (program, words) = told(false);
        let (_, folder) = told(true);
        if cfg!(windows) {
            assert!(Path::new(&program).ends_with("explorer.exe"));
            assert_eq!(words, ["/select,\"/a folder/with it/report 1.html\""]);
            assert_eq!(folder, ["\"/a folder/with it\""]);
        } else if cfg!(target_os = "macos") {
            assert_eq!(words, ["-R", "/a folder/with it/report 1.html"]);
            assert_eq!(folder, ["/a folder/with it"]);
        } else {
            assert_eq!(words, ["/a folder/with it"]);
            assert_eq!(folder, words);
        }
    }

    #[test]
    fn explorer_gets_the_short_form_of_a_path() {
        for (long, short) in [
            (r"\\?\UNC\server\share\a.html", r"\\server\share\a.html"),
            (r"\\?\C:\Users\me\a.html", r"C:\Users\me\a.html"),
            (r"\\server\share\a.html", r"\\server\share\a.html"),
            (r"D:\a.html", r"D:\a.html"),
        ] {
            assert_eq!(plain(long), short);
        }
    }

    #[test]
    fn a_folder_that_is_gone_is_an_error() {
        let gone = std::env::temp_dir().join("modelshot-no-such-folder/a.html");
        assert_eq!(show(&gone).unwrap_err().kind(), io::ErrorKind::NotFound);
    }
}
