use std::fs::{File, TryLockError};

use super::*;

fn shared_lock_refused(path: &Path) -> bool {
    matches!(
        File::open(path).unwrap().try_lock_shared(),
        Err(TryLockError::WouldBlock)
    )
}

#[test]
fn the_lock_is_held_while_the_guard_lives() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("drakeflake-fleet-busy.lock");

    let busy = FleetBusy::hold_at(&path).unwrap();

    assert!(shared_lock_refused(&path));

    drop(busy);

    assert!(!shared_lock_refused(&path));
}

#[test]
fn a_second_holder_gives_up() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("drakeflake-fleet-busy.lock");

    let _first = FleetBusy::hold_at(&path).unwrap();

    assert!(FleetBusy::hold_at(&path).is_none());
}

#[test]
fn a_missing_folder_runs_without_the_lock() {
    let dir = tempfile::tempdir().unwrap();

    assert!(FleetBusy::hold_at(&dir.path().join("gone/busy.lock")).is_none());
}
