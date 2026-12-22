use super::*;

const SHORT: Duration = Duration::from_millis(100);

#[test]
fn a_second_tray_finds_the_lock_taken() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("run/user/drakeflake-tray.lock");

    let first = claim(&path, SHORT);
    assert!(first.is_ok(), "the first tray must get the lock");
    assert!(matches!(
        claim(&path, SHORT),
        Err(NotStarted::AlreadyRunning)
    ));

    drop(first);
    assert!(
        claim(&path, SHORT).is_ok(),
        "the lock is free again once the first tray is gone"
    );
}

#[test]
fn an_unusable_lock_path_is_not_mistaken_for_a_running_tray() {
    let dir = tempfile::tempdir().unwrap();
    let blocker = dir.path().join("file");
    std::fs::write(&blocker, "").unwrap();

    assert!(matches!(
        claim(&blocker.join("drakeflake-tray.lock"), SHORT),
        Err(NotStarted::NoLock {
            action: "create",
            path: _,
            source: _
        })
    ));
    assert!(matches!(
        claim(dir.path(), SHORT),
        Err(NotStarted::NoLock {
            action: "open",
            path: _,
            source: _
        })
    ));
}

#[test]
fn a_tray_waits_out_a_brief_probe_of_the_lock() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("drakeflake-tray.lock");
    let probe = File::create(&path).unwrap();
    probe.try_lock_shared().unwrap();

    let released = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(200));
        drop(probe);
    });

    claim(&path, Duration::from_secs(5)).unwrap();
    released.join().unwrap();
}

#[test]
fn only_an_unguarded_tray_fails() {
    let unguarded = NotStarted::NoLock {
        action: "open",
        path: PathBuf::from("/run/user/1000/drakeflake-tray.lock"),
        source: io::Error::from(io::ErrorKind::PermissionDenied),
    };

    assert_eq!(NotStarted::AlreadyRunning.exit_code(), 0_i32);
    assert_eq!(NotStarted::AlreadyRunning.to_string(), "already running");
    assert_eq!(unguarded.exit_code(), 1_i32);
    assert_eq!(
        unguarded.to_string(),
        "not starting: cannot open /run/user/1000/drakeflake-tray.lock: permission denied"
    );
}
