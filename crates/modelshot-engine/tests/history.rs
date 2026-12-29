use modelshot_core::{
    bench::{Plan, Settings},
    study::{Model, Provider},
};
use modelshot_engine::{
    Capture, Permissions,
    storage::{Entry, Home, ago, since, utc},
};
use std::fs;
use std::io::Write;

#[test]
fn history_is_rebuildable_and_invalid_documents_are_visible() {
    let root = std::env::temp_dir().join(format!(
        "modelshot-cache-test-{}-{}",
        std::process::id(),
        modelshot_core::study::now_ms().unwrap()
    ));
    fs::create_dir(&root).unwrap();
    let home = Home(root.clone());
    home.init().unwrap();
    home.init().unwrap();
    let record = Capture {
        model: Model::new(Provider::Mock, "perfect".into()),
        plan: Plan::new(Settings::default(), 42, 1).unwrap(),
        parent_id: None,
        answers: None,
    }
    .run(Permissions::default(), |_, _, _| {})
    .unwrap();
    let path = home.save(&record, None).unwrap();
    let baseline = fs::read(&path).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for private in [path.clone(), home.index_path(), home.preferences_path()] {
            assert_eq!(
                fs::metadata(private).unwrap().permissions().mode() & 0o077,
                0
            );
        }
    }
    let pending = home.snapshots().join("unfinished.pending");
    fs::write(&pending, b"an in-progress capture").unwrap();
    let bad = home.snapshots().join("broken.modelshot");
    fs::write(&bad, b"bad").unwrap();
    // What macOS puts beside a copy on a drive of another system.
    let mut double = std::ffi::OsString::from("._");
    double.push(path.file_name().unwrap());
    fs::write(home.snapshots().join(double), b"Mac OS X").unwrap();
    for _ in 0..2 {
        let history = home.history(false).unwrap();
        assert!(history.cache_available);
        assert_eq!(history.entries.len(), 1);
        assert_eq!(history.pending, std::slice::from_ref(&pending));

        assert_eq!(history.entries[0].id, record.id());
        assert_eq!(history.invalid.as_slice(), std::slice::from_ref(&bad));
    }
    // Simulate an in-place replacement that preserves every metadata cache key.
    let modified = path.metadata().unwrap().modified().unwrap();
    let mut damaged = baseline.clone();
    damaged[0] = b'!';
    fs::write(&path, &damaged).unwrap();
    let file = fs::OpenOptions::new().write(true).open(&path).unwrap();
    file.set_modified(modified).unwrap();
    drop(file);
    assert_eq!(path.metadata().unwrap().modified().unwrap(), modified);
    let listing = home.history(false).unwrap();
    assert!(listing.entries.is_empty() && listing.invalid.contains(&path));
    fs::write(&path, &baseline).unwrap();
    assert_eq!(home.history(false).unwrap().entries.len(), 1);
    fs::remove_file(home.index_path()).unwrap();
    assert_eq!(home.history(false).unwrap().entries.len(), 1);
    fs::write(home.index_path(), b"invalid database").unwrap();
    assert!(!home.history(false).unwrap().cache_available);
    let restored = home.history(true).unwrap();
    assert!(restored.cache_available);
    let kept = restored.damaged.unwrap();
    assert_eq!(fs::read(kept).unwrap(), b"invalid database");
    assert_eq!(restored.entries.len(), 1);
    assert_eq!(fs::read(&path).unwrap(), baseline);
    let copy = home.snapshots().join("z-copy.modelshot");
    let mut reformatted = baseline.clone();
    reformatted.push(b'\n');
    fs::write(&copy, &reformatted).unwrap();
    for rebuild in [true, false] {
        let listing = home.history(rebuild).unwrap();
        assert_eq!(listing.entries.len(), 1);
        assert_eq!(listing.duplicates, std::slice::from_ref(&copy));
        assert_eq!(listing.entries[0].id, record.id());
    }
    fs::remove_file(&path).unwrap();
    let remaining = home.history(false).unwrap();
    assert_eq!(remaining.entries[0].path, copy);
    assert!(remaining.duplicates.is_empty());
    assert_eq!(fs::read(&copy).unwrap(), reformatted);
    fs::remove_file(copy).unwrap();
    assert!(home.history(false).unwrap().entries.is_empty());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_score_that_changed_inside_the_index_is_read_again_from_its_file() {
    let root = std::env::temp_dir().join(format!(
        "modelshot-row-test-{}-{}",
        std::process::id(),
        modelshot_core::study::now_ms().unwrap()
    ));
    fs::create_dir(&root).unwrap();
    let home = Home(root.clone());
    home.init().unwrap();
    let job = Capture {
        model: Model::new(Provider::Mock, "perfect".into()),
        plan: Plan::new(Settings::default(), 42, 1).unwrap(),
        parent_id: None,
        answers: None,
    };
    let record = job.run(Permissions::default(), |_, _, _| {}).unwrap();
    home.save(&record, None).unwrap();
    let row = |sql: &str| -> (i64, String) {
        let db = rusqlite::Connection::open(home.index_path()).unwrap();
        db.execute_batch(sql).unwrap();
        let read = "SELECT rowid, summary FROM snapshots";
        db.query_row(read, [], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
    };
    let score = || home.history(false).unwrap().entries[0].replay;
    assert_eq!(score(), Some(1.0));
    let kept = row("");
    // The row is used as it is while nothing changed.
    assert_eq!(score(), Some(1.0));
    assert_eq!(row(""), kept);
    // A valid database and a score in range, but not the one of the file.
    let forged =
        row("UPDATE snapshots SET summary = replace(summary, '\"replay\":1.0', '\"replay\":0.0')");
    assert_ne!(forged.1, kept.1);
    assert_eq!(score(), Some(1.0));
    let mended = row("");
    assert_eq!(mended.1, kept.1);
    assert_ne!(mended.0, kept.0);
    // An earlier version counted the answers in another way.
    let earlier = row("UPDATE snapshots SET modified = replace(modified, 'sha256-v', 'sha256-v1')");
    assert_eq!(score(), Some(1.0));
    assert_ne!(row("").0, earlier.0);
    fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn history_accepts_an_aliased_parent_but_never_a_linked_database() {
    use std::os::unix::fs::symlink;
    let root = std::env::temp_dir().join(format!(
        "modelshot-alias-{}-{}",
        std::process::id(),
        modelshot_core::study::now_ms().unwrap()
    ));
    fs::create_dir(&root).unwrap();
    fs::create_dir(root.join("private")).unwrap();
    symlink("private", root.join("alias")).unwrap();
    let home = Home(root.join("alias/data"));
    home.init().unwrap();
    assert!(home.history(false).unwrap().cache_available);
    let real = root.join("private/data/history.sqlite3");
    assert!(real.is_file());
    fs::remove_file(real).unwrap();

    let other = root.join("unrelated");
    fs::write(&other, b"").unwrap();
    symlink(&other, home.index_path()).unwrap();
    for rebuild in [false, true] {
        assert!(!home.history(rebuild).unwrap().cache_available);
        assert!(home.index_path().is_symlink());
        assert_eq!(fs::metadata(&other).unwrap().len(), 0);
    }
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_run_in_progress_is_not_an_interrupted_one() {
    let root = std::env::temp_dir().join(format!(
        "modelshot-live-test-{}-{}",
        std::process::id(),
        modelshot_core::study::now_ms().unwrap()
    ));
    fs::create_dir(&root).unwrap();
    let home = Home(root.clone());
    home.init().unwrap();
    let pending = home.snapshots().join("capture-1-1.pending");
    let mut writer = fs::File::create(&pending).unwrap();
    // Not yet locked, and a look must leave the lock to the run.
    assert!(home.history(true).unwrap().pending.is_empty());
    writer.lock().unwrap();
    writer.write_all(b"the first row").unwrap();
    assert!(home.history(true).unwrap().pending.is_empty());
    drop(writer);
    assert_eq!(home.history(true).unwrap().pending, [pending]);
    fs::remove_dir_all(root).unwrap();
}

/// Open windows follow the folder, so one new snapshot makes all of them read
/// it at the same moment.
#[test]
fn windows_that_read_at_the_same_moment_all_have_the_index() {
    let root = std::env::temp_dir().join(format!(
        "modelshot-windows-test-{}-{}",
        std::process::id(),
        modelshot_core::study::now_ms().unwrap()
    ));
    fs::create_dir(&root).unwrap();
    let home = Home(root.clone());
    home.init().unwrap();
    for seed in 0..12 {
        let (run, _) = modelshot_engine::simulated(seed).unwrap();
        home.save(&run, None).unwrap();
        let start = std::sync::Barrier::new(4);
        std::thread::scope(|threads| {
            for _ in 0..4 {
                threads.spawn(|| {
                    start.wait();
                    let history = home.history(false).unwrap();
                    assert!(history.cache_available);
                    assert_eq!(history.entries.len() as u64, seed + 1);
                });
            }
        });
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_snapshot_is_found_by_the_words_that_either_client_shows() {
    let record = Capture {
        model: Model::new(Provider::Mock, "regressed".into()),
        plan: Plan::new(Settings::default(), 42, 1).unwrap(),
        parent_id: None,
        answers: None,
    };
    let record = record.run(Permissions::default(), |_, _, _| {}).unwrap();
    let mut entry = Entry::from_record(&record, "x".into()).unwrap();
    entry.benchmark = Some("Lógica básica".into());
    entry.time_ms = 1_764_547_200_000;
    for typed in [
        "",
        "REGRESSED mock",
        "some incorrect",
        "simulation logica",
        "baseline 2025-12",
        "first run",
    ] {
        assert!(entry.matches(typed), "{typed}");
    }
    assert!(!entry.matches("regressed ollama"));
    entry.provider = "gemini".into();
    assert!(entry.matches("google"));
    assert_eq!(entry.short(), &record.id()[..8]);
}

#[test]
fn an_age_and_a_date_name_a_time_and_a_time_has_an_age() {
    const DAY: u64 = 86_400_000;
    let day = 1_764_547_200_000;
    assert_eq!(utc(day), "2025-12-01T00:00:00Z");
    let now = day + 10 * DAY;
    assert_eq!(since("7d", now), Some(now - 7 * DAY));
    assert_eq!(since(" 2025-12-01 ", now), Some(day));
    assert_eq!(since(&utc(day + 5), now), Some(day + 5));
    // Unlike the time between two runs, an age has no limit.
    assert_eq!(since("400d", now), Some(now - 400 * DAY));
    assert_eq!(since("99999999w", now), Some(0));
    for wrong in ["", "7", "0d", "2025-13-01", "yesterday", "1969-01-01"] {
        assert_eq!(since(wrong, now), None, "{wrong}");
    }
    for (age, words) in [
        (59_999, "just now"),
        (60_000, "1 min ago"),
        (DAY - 1, "23 h ago"),
        (DAY, "1 day ago"),
        (40 * DAY, "40 days ago"),
    ] {
        assert_eq!(ago(now - age, now).as_deref(), Some(words));
    }
    assert_eq!(ago(now + 1, now), None);
}

#[test]
fn only_the_named_snapshots_are_deleted_with_their_copies() {
    let root = std::env::temp_dir().join(format!(
        "modelshot-delete-test-{}-{}",
        std::process::id(),
        modelshot_core::study::now_ms().unwrap()
    ));
    fs::create_dir(&root).unwrap();
    let home = Home(root.clone());
    home.init().unwrap();
    let take = |seed| {
        let job = Capture {
            model: Model::new(Provider::Mock, "perfect".into()),
            plan: Plan::new(Settings::default(), seed, 1).unwrap(),
            parent_id: None,
            answers: None,
        };
        job.run(Permissions::default(), |_, _, _| {}).unwrap()
    };
    let (gone, stays) = (take(1), take(2));
    let file = home.save(&gone, None).unwrap();
    let other = home.save(&stays, None).unwrap();
    let copy = home.snapshots().join("a-copy.modelshot");
    fs::copy(&file, &copy).unwrap();
    // A file from elsewhere, and two that are no snapshot.
    let elsewhere = root.join("elsewhere.modelshot");
    fs::copy(&file, &elsewhere).unwrap();
    let bad = home.snapshots().join("bad.modelshot");
    fs::write(&bad, "bad").unwrap();
    let pending = home.snapshots().join("unfinished.pending");
    fs::write(&pending, "the first row").unwrap();
    home.pin(Some(stays.id())).unwrap();

    let ids = [gone.id().to_owned(), "f".repeat(64)].into();
    assert!(!home.delete(&ids).unwrap());
    assert!(!file.exists() && !copy.exists());
    for kept in [&other, &elsewhere, &bad, &pending] {
        assert!(kept.is_file(), "{}", kept.display());
    }
    assert_eq!(home.pinned_id().as_deref(), Some(stays.id()));
    let left = home.history(false).unwrap();
    assert_eq!(left.entries.len(), 1);
    assert_eq!(left.entries[0].id, stays.id());
    // What is gone already is no failure.
    assert!(!home.delete(&ids).unwrap());

    let last = [stays.id().to_owned()].into();
    // A folder that takes no change keeps the file, and the baseline with it.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = |mode| {
            let mode = fs::Permissions::from_mode(mode);
            fs::set_permissions(home.snapshots(), mode).unwrap();
        };
        mode(0o500);
        // An administrator may change it all the same.
        if fs::write(home.snapshots().join("trial"), "").is_err() {
            let error = home.delete(&last).unwrap_err().to_string();
            assert!(error.contains("cannot delete the file"), "{error}");
            assert!(other.is_file());
            assert_eq!(home.pinned_id().as_deref(), Some(stays.id()));
        }
        mode(0o700);
    }
    assert!(home.delete(&last).unwrap());
    assert!(!other.exists() && home.pinned_id().is_none());
    fs::remove_dir_all(root).unwrap();
}
