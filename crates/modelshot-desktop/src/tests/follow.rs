//! The lists while the terminal or another window writes to the same folder,
//! and what the file dialog shows of the disk.
use super::runs::{pretend, wait};
use super::*;
use crate::files::Files;
use egui_file_dialog::FileSystem;
use modelshot_engine::library::example;
use std::io::Write;

#[test]
fn what_the_terminal_saves_appears_without_a_click() {
    let w = Workspace::new("follow");
    let mut app = w.app();
    let ctx = test_context();
    let (wake, woken) = mpsc::channel();
    app.page = Page::Library;
    assert!(visible(&mut app, &ctx).contains("No question sets of your own yet"));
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
            // What arrives during a frame asks for the next one in its output.
            let again = |output: egui::FullOutput| {
                let mut windows = output.viewport_output.values();
                windows.any(|window| window.repaint_delay.is_zero())
            };
            while again(frame(app, &ctx, vec![])) {}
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

    // One that is gone before the next look, but not before the window read it.
    std::thread::sleep(Duration::from_millis(1500));
    frame(&mut app, &ctx, vec![]);
    let file = terminal.add_pack(&pack).unwrap();
    app.library.reread();
    assert_eq!(app.saved_benchmarks().len(), 1);
    fs::remove_file(file).unwrap();
    until(&mut app, &|app| app.library.saved().is_empty());

    app.page = Page::Snapshots;
    let (run, _) = modelshot_engine::simulated(42).unwrap();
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
    let (first, second) = modelshot_engine::simulated(42).unwrap();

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
    let mut answers = fs::File::create_new(&file).unwrap();
    answers.lock().unwrap();
    app.follower.tell(&terminal);
    app.keep_up(&ctx);
    assert!(!visible(&mut app, &ctx).contains("A check was interrupted"));
    // Nobody writes any more. A run in this window can be the one that ended,
    // and its snapshot is on its way.
    answers.write_all(b"the first row").unwrap();
    drop(answers);
    let _events = pretend(&mut app, false);
    app.follower.tell(&terminal);
    app.keep_up(&ctx);
    assert!(app.history.pending.is_empty());
    app.job = None;
    app.follower.tell(&terminal);
    app.keep_up(&ctx);
    assert_eq!(app.history.pending, [file.as_path()]);
    assert!(visible(&mut app, &ctx).contains("A check was interrupted"));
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
    let (run, _) = modelshot_engine::simulated(42).unwrap();
    app.home.save(&run, None).unwrap();
    app.read_history(false).unwrap();
    app.saved_benchmarks();
    // Would come back if the folder was read again.
    app.history.entries.clear();
    app.follower.tell(&Home(w.0.clone()));
    app.keep_up(&ctx);
    assert!(app.history.entries.is_empty());
    // A look from before the snapshots were read says nothing about them.
    let (_, second) = modelshot_engine::simulated(42).unwrap();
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

#[test]
fn the_baseline_of_the_terminal_reaches_the_window() {
    let w = Workspace::new("follow-baseline");
    let terminal = Home(w.0.clone());
    let (a, b) = modelshot_engine::simulated(42).unwrap();
    let path = terminal.save(&a, None).unwrap();
    terminal.save(&b, None).unwrap();
    let mut app = w.app();
    let ctx = test_context();
    let shown = |app: &App| app.baseline.as_ref().map(|b| b.entry.id.clone());
    let own = |app: &App| Some(app.replaced.as_ref()?.as_ref()?.entry.id.clone());
    app.perform(Action::Pin(path.clone())).unwrap();
    app.status = None;

    let look = |app: &mut App| {
        app.follower.tell(&terminal);
        app.keep_up(&ctx);
    };
    terminal.pin(Some(b.id())).unwrap();
    look(&mut app);
    assert_eq!(shown(&app).as_deref(), Some(b.id()));
    let text = "The check that new ones are compared with was changed in the terminal or in another window.";
    assert_eq!(app.status, Some((text.into(), false)));

    // A form goes on with what it shows until somebody leaves it, also for
    // the other form.
    for left in [Page::Snapshots, Page::Schedule] {
        app.page = Page::New;
        app.keep_up(&ctx);
        let (before, now) = match left {
            Page::Schedule => (&a, &b),
            _ => (&b, &a),
        };
        terminal.pin(Some(now.id())).unwrap();
        for page in [Page::New, Page::Confirm { schedule: false }, Page::New] {
            app.page = page;
            look(&mut app);
            assert_eq!(shown(&app).as_deref(), Some(before.id()));
        }
        app.page = left;
        app.keep_up(&ctx);
        assert_eq!(shown(&app).as_deref(), Some(now.id()));
    }
    app.page = Page::Snapshots;
    terminal.pin(Some(a.id())).unwrap();
    look(&mut app);

    // The example has a baseline of its own, and the saved one waits.
    app.perform(Action::Demo).unwrap();
    let example = shown(&app);
    terminal.pin(Some(b.id())).unwrap();
    look(&mut app);
    assert_eq!(shown(&app), example);
    assert_eq!(own(&app).as_deref(), Some(b.id()));
    app.restore_draft();
    assert_eq!(shown(&app).as_deref(), Some(b.id()));

    // A look from before a choice in this window does not undo it.
    app.follower.tell(&terminal);
    app.perform(Action::Pin(path)).unwrap();
    app.keep_up(&ctx);
    assert_eq!(shown(&app).as_deref(), Some(a.id()));
    terminal.pin(None).unwrap();
    look(&mut app);
    assert_eq!(shown(&app), None);
}

#[test]
fn a_baseline_that_has_another_name_since_a_moment_is_found() {
    let w = Workspace::new("follow-renamed");
    let terminal = Home(w.0.clone());
    let (a, b) = modelshot_engine::simulated(42).unwrap();
    let first = terminal.save(&a, None).unwrap();
    let second = terminal.save(&b, None).unwrap();
    terminal.pin(Some(a.id())).unwrap();
    let mut app = w.app();
    let ctx = test_context();
    assert_eq!(app.baseline.as_ref().unwrap().entry.path, first);
    app.follow(&ctx);
    // The list of the window has the old name when the news arrives.
    let good = second.with_file_name("good.modelshot");
    fs::rename(second, &good).unwrap();
    terminal.pin(Some(b.id())).unwrap();
    let end = Instant::now() + Duration::from_secs(30);
    while app.baseline.as_ref().unwrap().entry.path != good {
        assert!(Instant::now() < end, "still the earlier one");
        std::thread::sleep(Duration::from_millis(20));
        app.keep_up(&ctx);
    }

    // The row of the baseline opens it also after one more name.
    let best = good.with_file_name("best.modelshot");
    fs::rename(&good, &best).unwrap();
    app.perform(Action::Refresh).unwrap();
    app.navigate(Page::Snapshots);
    app.status = None;
    let output = frame(&mut app, &ctx, vec![]);
    // Beside the entry in the sidebar.
    let row = output.shapes.iter().find_map(|s| match &s.shape {
        Shape::Text(t) if t.pos.x > 300. && t.galley.text() == "Some incorrect" => Some(t.pos),
        _ => None,
    });
    press_at(&mut app, &ctx, WINDOW, row.unwrap() + vec2(4., 4.));
    assert_eq!(app.current.as_ref().unwrap().entry.path, best);
}

#[test]
fn news_of_the_baseline_does_not_hide_how_a_run_ended() {
    let w = Workspace::new("follow-message");
    let terminal = Home(w.0.clone());
    let (a, _) = modelshot_engine::simulated(42).unwrap();
    terminal.save(&a, None).unwrap();
    let mut app = w.app();
    let ctx = test_context();
    let failed = Some(("The answers were not saved as a check.".to_owned(), true));
    app.status.clone_from(&failed);
    terminal.pin(Some(a.id())).unwrap();
    app.follower.tell(&terminal);
    app.keep_up(&ctx);
    assert!(app.baseline.is_some());
    assert_eq!(app.status, failed);
    app.status = None;
    app.keep_up(&ctx);
    assert!(
        app.status
            .take()
            .unwrap()
            .0
            .contains("was changed in the terminal")
    );
    app.keep_up(&ctx);
    assert_eq!(app.status, None);
}

#[test]
fn a_recheck_leaves_a_baseline_that_was_chosen_while_it_ran() {
    let w = Workspace::new("follow-recheck");
    let terminal = Home(w.0.clone());
    let (a, b) = modelshot_engine::simulated(42).unwrap();
    let path = terminal.save(&a, None).unwrap();
    terminal.save(&b, None).unwrap();
    let mut app = w.app();
    let ctx = test_context();
    let shown = |app: &App| app.baseline.as_ref().map(|b| b.entry.id.clone());
    app.perform(Action::Open(path.clone())).unwrap();
    app.perform(Action::Recheck).unwrap();
    app.perform(Action::Capture).unwrap();
    terminal.pin(Some(b.id())).unwrap();
    wait(&mut app);
    app.follower.tell(&terminal);
    app.keep_up(&ctx);
    // The result is read beside what it repeated.
    assert_eq!(app.page, Page::Compare);
    assert_eq!(shown(&app).as_deref(), Some(a.id()));
    assert_eq!(terminal.pinned_id().as_deref(), Some(b.id()));
    assert_eq!(app.status, None);
    let latest = app.current.as_ref().unwrap().entry.path.clone();
    app.perform(Action::Open(latest)).unwrap();
    assert_eq!(shown(&app).as_deref(), Some(b.id()));
    app.keep_up(&ctx);
    let told = app.status.take().unwrap().0;
    assert!(told.contains("was changed in the terminal"), "{told}");

    // The file of the other one is gone, so there is nothing to come back to.
    terminal.pin(Some(&"0".repeat(64))).unwrap();
    app.follower.tell(&terminal);
    app.keep_up(&ctx);
    app.perform(Action::Open(path)).unwrap();
    app.perform(Action::Recheck).unwrap();
    app.perform(Action::Capture).unwrap();
    wait(&mut app);
    assert_eq!(terminal.pinned_id().as_deref(), Some(a.id()));
}

#[test]
fn a_choice_in_the_window_keeps_what_the_terminal_did_a_moment_ago() {
    let w = Workspace::new("follow-pins");
    let terminal = Home(w.0.clone());
    let mut app = w.app();
    let ctx = test_context();
    let (a, b) = modelshot_engine::simulated(42).unwrap();
    let first = terminal.save(&a, None).unwrap();
    let second = terminal.save(&b, None).unwrap();
    // The list of the window does not have them yet.
    app.perform(Action::Pin(first)).unwrap();
    assert_eq!(terminal.pinned_id().as_deref(), Some(a.id()));
    // Unpin is meant for the one that the window shows.
    terminal.pin(Some(b.id())).unwrap();
    app.perform(Action::Unpin).unwrap();
    assert_eq!(terminal.pinned_id().as_deref(), Some(b.id()));
    app.keep_up(&ctx);
    assert_eq!(app.baseline.as_ref().unwrap().entry.path, second);
    app.perform(Action::Unpin).unwrap();
    assert_eq!(terminal.pinned_id(), None);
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
    let gone = Files::default().read_dir(&w.0.join("gone")).unwrap_err();
    assert_eq!(gone.kind(), std::io::ErrorKind::NotFound);
    fs::create_dir(w.0.join("Shared files")).unwrap();
    listed(&mut w.app(), &w.0, "Shared files");
}

#[cfg(target_os = "linux")]
#[test]
fn the_file_dialog_names_the_places_where_people_have_files() {
    let mounts = r"/dev/vda1 / ext4 rw 0 0
/dev/vda15 /boot/efi vfat rw 0 0
overlay /var/lib/docker/overlay2/1f/merged overlay rw 0 0
/dev/sdb1 /run/media/ana/My\040disk vfat rw 0 0
C:\134 /mnt/c 9p rw 0 0
none /mnt/wsl tmpfs rw 0 0
/dev/sdd1 /mnt/wsl/PHYSICALDRIVE2p1 ext4 rw 0 0
/dev/sde /mnt/wsl/docker-desktop-bind-mounts/Ubuntu ext4 rw 0 0
none /mnt/wslg tmpfs rw 0 0
/dev/vda1 /mnt/wslg/distro ext4 ro 0 0
/dev/sdc1 /var/mnt/games ext4 rw 0 0
server:/files /mnt/Pr\303\274fung\0401 nfs rw 0 0
damaged";
    let place = |name: &str, path: &str, stick| (name.to_owned(), PathBuf::from(path), stick);
    let expected = [
        place("Computer", "/", false),
        place("Prüfung 1", "/mnt/Prüfung 1", false),
        place("c", "/mnt/c", false),
        place("PHYSICALDRIVE2p1", "/mnt/wsl/PHYSICALDRIVE2p1", false),
        place("My disk", "/run/media/ana/My disk", true),
        place("games", "/var/mnt/games", false),
    ];
    assert_eq!(files::places(mounts.as_bytes()), expected);
    let disks = Files::default().get_disks(false);
    assert_eq!(disks.into_iter().next().unwrap().display_name(), "Computer");
}

#[test]
fn a_picked_path_is_a_whole_one() {
    let here = std::env::current_dir().unwrap();
    assert_eq!(files::whole("report.html".into()), here.join("report.html"));
    let whole = here.join("a.html");
    assert_eq!(files::whole(whole.clone()), whole);
    // The parent of a folder that was typed without the way to it.
    let entries = Files::default().read_dir("".as_ref()).unwrap();
    assert_eq!(
        entries.len(),
        Files::default().read_dir(&here).unwrap().len()
    );
}

/// "C:" is the folder where the program was started, and "C:\" the drive.
#[cfg(windows)]
#[test]
fn a_drive_without_a_folder_is_its_top() {
    for (path, whole) in [
        (r"C:", r"C:\"),
        (r"C:report.html", r"C:\report.html"),
        (r"C:\a\b", r"C:\a\b"),
        (r"\\server\share\a", r"\\server\share\a"),
        (r"a\b", r"a\b"),
    ] {
        assert_eq!(files::rooted(path.as_ref()), PathBuf::from(whole));
    }
    assert_eq!(
        files::whole("C:report.html".into()),
        PathBuf::from(r"C:\report.html")
    );
    let top = Files::default().read_dir(r"C:\".as_ref()).unwrap();
    assert!(top.contains(&PathBuf::from(r"C:\Windows")), "{top:?}");
    assert_eq!(Files::default().read_dir("C:".as_ref()).unwrap(), top);
}

/// The names of the first folders in the dialog, in its order.
fn first_folders(folder: &std::path::Path) -> Vec<String> {
    let disk = Files::default();
    let found = disk.read_dir(folder).unwrap().into_iter();
    let folders = found.filter(|path| path.is_dir() && !disk.is_path_hidden(path));
    let mut names: Vec<String> = folders
        .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names.truncate(5);
    names
}

#[test]
fn the_first_button_of_the_path_leads_to_the_top() {
    // A short path, so that its first button is not scrolled away.
    let (start, button, top) = if cfg!(windows) {
        (r"C:\Windows", "C:", r"C:\")
    } else {
        ("/usr", "/", "/")
    };
    let known = first_folders(start.as_ref());
    let wanted = first_folders(top.as_ref());
    let shows = |page: &str, names: &[String]| {
        let line = |name: &String| page.lines().any(|line| line.ends_with(&format!(" {name}")));
        names.iter().all(line)
    };
    let w = Workspace::new("dialog-top");
    let mut app = w.app();
    let ctx = test_context();
    let page = listed(&mut app, start.as_ref(), &known[0]);
    assert!(shows(&page, &known), "{page}");
    assert!(!shows(&page, &wanted), "{page}");
    click(&mut app, &ctx, button);
    let end = Instant::now() + Duration::from_secs(30);
    loop {
        let page = visible(&mut app, &ctx);
        if shows(&page, &wanted) {
            break;
        }
        assert!(Instant::now() < end, "{wanted:?} in {page}");
        std::thread::sleep(Duration::from_millis(20));
    }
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
    assert!(Files::default().is_path_hidden(&link));
    let shown = listed(&mut w.app(), &folder, "Shared files");
    assert!(shown.contains("AppData"), "{shown}");
    assert!(!shown.contains("Application Data"), "{shown}");

    // The same in the folder of whoever runs this.
    let own = std::env::var_os("USERPROFILE").unwrap();
    let names = |found: Vec<PathBuf>| -> Vec<String> {
        let name = |path: &PathBuf| path.file_name().unwrap().to_string_lossy().into_owned();
        found.iter().map(name).collect()
    };
    let shown = names(Files::default().read_dir(own.as_ref()).unwrap());
    println!("{shown:?}");
    assert!(shown.iter().any(|name| name == "AppData"));
    assert!(!shown.iter().any(|name| name == "Application Data"));
}
