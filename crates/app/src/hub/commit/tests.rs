use std::process::Command;
use std::sync::Arc;

use super::*;
use crate::hub::Hub;

fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .unwrap();

    assert!(output.status.success(), "{args:?}");
    String::from_utf8(output.stdout).unwrap()
}

fn repository() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path();
    git(path, &["init", "-q"]);
    for (key, value) in [
        ("user.email", "t@example.com"),
        ("user.name", "T"),
        ("commit.gpgsign", "false"),
    ] {
        git(path, &["config", key, value]);
    }

    std::fs::write(path.join("drakeflake.nix"), "{ }\n").unwrap();
    std::fs::write(path.join("flake.lock"), "{}\n").unwrap();
    git(path, &["add", "-A"]);
    git(path, &["commit", "-qm", "start"]);
    dir
}

fn apply(path: &Path, lock_before: &str) -> String {
    let run = Exclusive::detached(&Arc::new(Hub::default()));
    let prepared = Prepared {
        dir: Some(path.to_path_buf()),
        created_repository: false,
        lock: Some(lock_before.as_bytes().to_vec()),
    };

    let mut written = WritePlan {
        entry: path.join("drakeflake.nix"),
        ..WritePlan::default()
    };

    written
        .write
        .insert(path.join("drakeflake.nix"), String::new());

    std::fs::write(path.join("drakeflake.nix"), "{ a = 1; }\n").unwrap();
    commit_applied(&run, &prepared, &written, None, &ManagedState::default());
    git(path, &["status", "--porcelain"])
}

#[test]
fn the_lock_is_committed_only_when_the_operation_changed_it() {
    let dir = repository();
    let path = dir.path();
    std::fs::write(path.join("flake.lock"), "{ \"mine\": 1 }\n").unwrap();
    std::fs::write(path.join("half-done.nix"), "{ c = \n").unwrap();

    assert_eq!(
        apply(path, "{ \"mine\": 1 }\n"),
        " M flake.lock\n?? half-done.nix\n",
        "the user's own lock edit stays out"
    );

    assert_eq!(
        apply(path, "{}\n"),
        "?? half-done.nix\n",
        "the rebuild wrote the lock"
    );
}
