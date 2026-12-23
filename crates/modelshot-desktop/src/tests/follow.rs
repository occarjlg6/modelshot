//! The lists while the terminal or another window writes to the same folder,
//! and what the file dialog shows of the disk.
use super::runs::pretend;
use super::*;
use crate::files::Files;
use egui_file_dialog::FileSystem;
use modelshot_engine::library::example;

#[test]
fn what_the_terminal_saves_appears_without_a_click() {
    let w = Workspace::new("follow");
    let mut app = w.app();
    let ctx = test_context();
    let (wake, woken) = mpsc::channel();
    app.page = Page::Library;
    assert!(visible(&mut app, &ctx).contains("No benchmarks of your own yet"));
    let wake = std::sync::Mutex::new(wake);
    ctx.set_request_repaint_callback(move |_| {
        let _ = wake.lock().unwrap().send(());
    });
    app.follow(&ctx);
    // The program of the terminal, which knows nothing of this window.
    let terminal = Home(w.0.clone());
    let until = |app: &mut App, done: &dyn Fn(&mut App) -> bool| {
        while !done(app) {
            // Nothing but the folder makes the window paint again.
            let news = woken.recv_timeout(Duration::from_secs(30));
            news.expect("the window was not told");
            frame(app, &ctx, vec![]);
        }
    };
    let mut pack = example().unwrap();
    pack.name = "from-the-terminal".into();
    pack.seal().unwrap();
    let file = terminal.add_pack(&pack).unwrap();
    until(&mut app, &|app| !app.library.saved().is_empty());
    assert!(visible(&mut app, &ctx).contains("from-the-terminal"));
    fs::remove_file(file).unwrap();
    until(&mut app, &|app| app.library.saved().is_empty());

    app.page = Page::Snapshots;
    let (run, _) = modelshot_engine::example(42).unwrap();
    terminal.save(&run, None).unwrap();
    until(&mut app, &|app| app.in_history(run.id()));
    assert_eq!(app.status, None);
}

#[test]
fn news_waits_for_the_search_and_for_an_open_list() {
    let w = Workspace::new("follow-waits");
    let mut app = w.app();
    let ctx = test_context();
    let terminal = Home(w.0.clone());
    let (first, second) = modelshot_engine::example(42).unwrap();

    // Enter opens the row that is lit, so no other one may take its place.
    app.shell.jump = Some(Default::default());
    terminal.save(&first, None).unwrap();
    app.follower.tell(&terminal);
    app.keep_up(&ctx);
    assert!(!app.in_history(first.id()));
    app.shell.jump = None;
    app.keep_up(&ctx);
    assert!(app.in_history(first.id()));

    // The same for a list that is open.
    let list = egui::Id::unique("list");
    egui::Popup::open_id(&ctx, list);
    terminal.save(&second, None).unwrap();
    app.follower.tell(&terminal);
    app.keep_up(&ctx);
    assert!(!app.in_history(second.id()));
    egui::Popup::close_id(&ctx, list);
    app.keep_up(&ctx);
    assert!(app.in_history(second.id()));
}

#[test]
fn a_run_is_interrupted_only_when_nobody_writes_its_answers() {
    let w = Workspace::new("follow-runs");
    let mut app = w.app();
    let ctx = test_context();
    let terminal = Home(w.0.clone());
    let file = w.0.join("snapshots/run.pending");
    let answers = fs::File::create_new(&file).unwrap();
    answers.lock().unwrap();
    app.follower.tell(&terminal);
    app.keep_up(&ctx);
    assert!(!visible(&mut app, &ctx).contains("A run was interrupted"));
    // Nobody writes any more. A run in this window can be the one that ended,
    // and its snapshot is on its way.
    fs::write(&file, "1").unwrap();
    drop(answers);
    let _events = pretend(&mut app, false);
    app.follower.tell(&terminal);
    app.keep_up(&ctx);
    assert!(app.history.pending.is_empty());
    app.job = None;
    app.follower.tell(&terminal);
    app.keep_up(&ctx);
    assert_eq!(app.history.pending, [file.as_path()]);
    assert!(visible(&mut app, &ctx).contains("A run was interrupted"));
    fs::remove_file(file).unwrap();
    app.follower.tell(&terminal);
    app.keep_up(&ctx);
    assert!(app.history.pending.is_empty());
}

#[test]
fn a_change_of_its_own_is_no_news() {
    let w = Workspace::new("follow-own");
    let mut app = w.app();
    let ctx = test_context();
    let (run, _) = modelshot_engine::example(42).unwrap();
    app.home.save(&run, None).unwrap();
    app.read_history(false).unwrap();
    app.saved_benchmarks();
    // Would come back if the folder was read again.
    app.history.entries.clear();
    app.follower.tell(&Home(w.0.clone()));
    app.keep_up(&ctx);
    assert!(app.history.entries.is_empty());
    // A look from before the snapshots were read says nothing about them.
    let (_, second) = modelshot_engine::example(42).unwrap();
    app.follower.tell(&Home(w.0.clone()));
    app.home.save(&second, None).unwrap();
    app.read_history(false).unwrap();
    app.history.entries.clear();
    app.keep_up(&ctx);
    assert!(app.history.entries.is_empty());
}

#[test]
fn models_saved_in_the_terminal_reach_the_form() {
    let w = Workspace::new("follow-models");
    let mut app = w.app();
    let ctx = test_context();
    let terminal = Home(w.0.clone());
    let profile = modelshot_engine::saved::Profile {
        name: "Long answers".into(),
        max_output_tokens: Some(4096),
        ..Default::default()
    };
    terminal
        .change_saved(|saved| {
            saved.add_profile(profile);
            Ok(())
        })
        .unwrap();
    app.follower.tell(&terminal);
    app.keep_up(&ctx);
    assert_eq!(app.shelf.data.profiles().len(), 1);
}

/// The names in the file dialog that opens in this folder.
fn listed(app: &mut App, folder: &std::path::Path, known: &str) -> String {
    let ctx = test_context();
    app.folder = Some(folder.into());
    app.perform(Action::Dialog(Picker::ImportPack)).unwrap();
    let end = Instant::now() + Duration::from_secs(30);
    loop {
        // The folder is read on another thread.
        let shown = visible(app, &ctx);
        if shown.contains(known) {
            return shown;
        }
        assert!(Instant::now() < end, "{shown}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn a_folder_that_stays_closed_says_so_in_words() {
    let w = Workspace::new("dialog-closed");
    let refused = std::io::Error::from(std::io::ErrorKind::PermissionDenied);
    let words = "You do not have permission to open this folder.";
    assert_eq!(files::closed(&refused).to_string(), words);
    let gone = Files.read_dir(&w.0.join("gone")).unwrap_err();
    assert_eq!(gone.kind(), std::io::ErrorKind::NotFound);
    fs::create_dir(w.0.join("Shared files")).unwrap();
    listed(&mut w.app(), &w.0, "Shared files");
}

/// Windows keeps the folder names of Windows XP as links that are hidden, that
/// belong to the system and that nobody may list.
#[cfg(windows)]
#[test]
fn the_file_dialog_leaves_out_what_windows_keeps_for_itself() {
    use std::process::Command;
    let w = Workspace::new("dialog-links");
    let folder = w.0.join("person");
    let real = folder.join("AppData");
    fs::create_dir_all(&real).unwrap();
    fs::create_dir(folder.join("Shared files")).unwrap();
    let link = folder.join("Application Data");
    let run = |command: &mut Command| assert!(command.status().unwrap().success());
    run(Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .args([&link, &real]));
    run(Command::new("attrib")
        .args(["+H", "+S"])
        .arg(&link)
        .arg("/L"));
    // Where the link leads is not hidden, and the dialog alone looks there.
    assert!(!egui_file_dialog::NativeFileSystem.is_path_hidden(&link));
    assert!(Files.is_path_hidden(&link));
    let shown = listed(&mut w.app(), &folder, "Shared files");
    assert!(shown.contains("AppData"), "{shown}");
    assert!(!shown.contains("Application Data"), "{shown}");

    // The same in the folder of whoever runs this.
    let own = std::env::var_os("USERPROFILE").unwrap();
    let names = |found: Vec<PathBuf>| -> Vec<String> {
        let name = |path: &PathBuf| path.file_name().unwrap().to_string_lossy().into_owned();
        found.iter().map(name).collect()
    };
    let shown = names(Files.read_dir(own.as_ref()).unwrap());
    println!("{shown:?}");
    assert!(shown.iter().any(|name| name == "AppData"));
    assert!(!shown.iter().any(|name| name == "Application Data"));
}
