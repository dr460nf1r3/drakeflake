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
        Err(NotStarted::NoLock(reason)) if reason.starts_with("cannot create")
    ));
    assert!(matches!(
        claim(dir.path(), SHORT),
        Err(NotStarted::NoLock(reason)) if reason.starts_with("cannot open")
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

    assert!(claim(&path, Duration::from_secs(5)).is_ok());
    released.join().unwrap();
}
