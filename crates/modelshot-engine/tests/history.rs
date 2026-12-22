use modelshot_core::{
    bench::{Plan, Settings},
    study::{Model, Provider},
};
use modelshot_engine::{Capture, Permissions, storage::Home};
use std::fs;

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
    let writer = fs::File::create(&pending).unwrap();
    writer.lock().unwrap();
    assert!(home.history(true).unwrap().pending.is_empty());
    drop(writer);
    assert_eq!(home.history(true).unwrap().pending, [pending]);
    fs::remove_dir_all(root).unwrap();
}
