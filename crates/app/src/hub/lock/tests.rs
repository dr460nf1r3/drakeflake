use std::fs;
use std::os::unix::fs::PermissionsExt as _;

use drakeflake_exec::testing::{ScriptedRunner, success};
use drakeflake_flake::Target;

use super::super::test_support::{console_lines, hub_with, local_target};
use super::*;

const LOCK: &str = r#"{
  "nodes": {
    "nixpkgs": {
      "locked": { "type": "github", "owner": "NixOS", "repo": "nixpkgs", "rev": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "lastModified": 1, "narHash": "sha256-x" },
      "original": { "type": "github", "owner": "NixOS", "repo": "nixpkgs" }
    },
    "root": { "inputs": { "nixpkgs": "nixpkgs" } }
  },
  "root": "root",
  "version": 7
}"#;

const TWO_INPUTS: &str = r#"{
  "nodes": {
    "alpha": {
      "locked": { "type": "github", "owner": "alpha", "repo": "alpha", "rev": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "lastModified": 1, "narHash": "sha256-x" },
      "original": { "type": "github", "owner": "alpha", "repo": "alpha" }
    },
    "beta": {
      "locked": { "type": "github", "owner": "beta", "repo": "beta", "rev": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "lastModified": 1, "narHash": "sha256-x" },
      "original": { "type": "github", "owner": "beta", "repo": "beta" }
    },
    "root": { "inputs": { "alpha": "alpha", "beta": "beta" } }
  },
  "root": "root",
  "version": 7
}"#;

#[test]
fn messages_name_the_inputs_or_all() {
    assert_eq!(describe_inputs(requested(&[])), "all inputs");
    assert_eq!(
        describe_inputs(requested(&[
            "nixpkgs".to_owned(),
            "home-manager".to_owned()
        ])),
        "nixpkgs, home-manager"
    );
}

#[test]
fn updates_need_valid_names_and_a_local_flake() {
    let flake = tempfile::tempdir().unwrap();
    let local = hub_with(Some(local_target(flake.path())));

    for bad in ["", "--commit-lock-file", "a b", "../x", "x/y"] {
        assert!(matches!(
            local.update_lock(vec!["nixpkgs".to_owned(), bad.to_owned()]),
            Err(HubError::Invalid(reason)) if *reason == format!("\"{bad}\" is not an input name")
        ));
    }

    assert!(
        !local.operations().is_running(),
        "a rejected update started anyway"
    );

    let not_local = "Flake inputs can only be updated for a local flake directory.".to_owned();
    let remote = hub_with(Some(Target {
        flake: "github:owner/repo".to_owned(),
        ..local_target(flake.path())
    }));

    assert!(matches!(
        hub_with(None).update_lock(Vec::new()),
        Err(HubError::Invalid(reason)) if *reason == not_local
    ));
    assert!(matches!(
        remote.update_lock(Vec::new()),
        Err(HubError::Invalid(reason)) if *reason == not_local
    ));
}

#[test]
fn only_local_lock_files_are_read() {
    let flake = tempfile::tempdir().unwrap();
    let dir = flake.path().to_string_lossy().into_owned();

    read_flake_lock("github:owner/repo").unwrap_err();
    assert!(
        read_flake_lock(&dir).is_err(),
        "a missing flake.lock is no error"
    );
    fs::write(flake.path().join("flake.lock"), LOCK).unwrap();
    let inputs = read_flake_lock(&format!("path:{dir}")).unwrap();
    assert_eq!(
        inputs
            .iter()
            .map(|input| input.name.as_str())
            .collect::<Vec<_>>(),
        vec!["nixpkgs"]
    );
}

#[test]
fn the_write_probe_leaves_a_file_of_its_name_alone() {
    let dir = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let target = outside.path().join("kept");
    fs::write(&target, "kept").unwrap();
    let probe = dir.path().join(".drakeflake-write-test");
    std::os::unix::fs::symlink(&target, &probe).unwrap();

    assert!(
        !lock_writable(dir.path()),
        "a leftover probe counts as read-only"
    );

    assert_eq!(fs::read_to_string(&target).unwrap(), "kept");
    assert!(fs::symlink_metadata(&probe).is_ok(), "the link was removed");
}

#[test]
fn a_read_only_lock_is_updated_elsewhere() {
    let dir = tempfile::tempdir().unwrap();
    let lock = dir.path().join("flake.lock");

    assert!(lock_writable(dir.path()), "a new lock can be created here");
    assert_eq!(
        fs::read_dir(dir.path()).unwrap().count(),
        0,
        "the write probe was left behind"
    );

    fs::write(&lock, LOCK).unwrap();
    assert!(lock_writable(dir.path()));

    if rustix::process::getuid().is_root() {
        return;
    }

    fs::set_permissions(&lock, fs::Permissions::from_mode(0o444)).unwrap();
    assert!(!lock_writable(dir.path()));

    fs::set_permissions(&lock, fs::Permissions::from_mode(0o644)).unwrap();
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o555)).unwrap();
    let (writable, replaceable) = (lock_writable(dir.path()), lock_replaceable(dir.path()));
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o755)).unwrap();
    assert!(writable && !replaceable, "a new file has no place in there");

    let sealed = tempfile::tempdir().unwrap();
    fs::set_permissions(sealed.path(), fs::Permissions::from_mode(0o555)).unwrap();
    let creatable = lock_writable(sealed.path());
    fs::set_permissions(sealed.path(), fs::Permissions::from_mode(0o755)).unwrap();
    assert!(!creatable, "no lock can be created in a read-only folder");
}

#[test]
fn inputs_that_kept_their_old_revision_fail_the_update() {
    let dir = tempfile::tempdir().unwrap();
    let hub = hub_with(None);
    let run = Exclusive::detached(&hub);
    let nixpkgs = LockedInput {
        name: "nixpkgs".to_owned(),
        ..LockedInput::default()
    };

    let expecting = |rev: char| {
        let rev = rev.to_string().repeat(40);
        let check = UpdateCheck::Available {
            lock_url: Some(format!("github:NixOS/nixpkgs/{rev}")),
            rev,
            compare_url: None,
        };

        UpdatePlan::new(&[(&nixpkgs, check)], Inputs::All)
    };

    assert!(!run.verify_update(dir.path(), &expecting('a')).is_success());
    let lines = console_lines(&hub);
    assert!(
        lines.len() == 1
            && lines
                .iter()
                .all(|line| line.starts_with("Cannot read the updated flake.lock")),
        "{lines:?}"
    );

    fs::write(dir.path().join("flake.lock"), LOCK).unwrap();
    assert!(run.verify_update(dir.path(), &expecting('a')).is_success());
    assert_eq!(console_lines(&hub), Vec::<String>::new());

    assert!(!run.verify_update(dir.path(), &expecting('b')).is_success());
    let stale = console_lines(&hub);
    assert!(
        stale.len() == 1
            && stale
                .iter()
                .all(|line| line.starts_with("Not updated: nixpkgs.")),
        "{stale:?}"
    );
}

#[test]
fn only_the_wanted_inputs_are_checked() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("flake.lock"), TWO_INPUTS).unwrap();

    let (runner, context) =
        ScriptedRunner::start(|_| Ok(success(&format!("{}\tHEAD\n", "a".repeat(40)))));

    let run = Exclusive::detached(&Arc::new(Hub::with_context(context)));

    let outcome = run.update_lock(dir.path(), Inputs::Named(&["alpha".to_owned()]));

    assert_eq!(outcome, Outcome::Succeeded);
    let calls = format!("{:?}", runner.calls());
    assert!(
        calls.contains("alpha") && !calls.contains("beta"),
        "{calls}"
    );
}

#[test]
fn a_changed_lock_is_announced_even_after_a_failure() {
    let dir = tempfile::tempdir().unwrap();
    let hub = hub_with(None);
    let run = Exclusive::detached(&hub);
    fs::write(dir.path().join("flake.lock"), "new").unwrap();

    let announced = |before: &[u8], outcome| {
        run.announce_update(dir.path(), Some(before), outcome);
        (
            hub.mail().inputs.take().len(),
            hub.mail().system.take().len(),
        )
    };

    assert_eq!(announced(b"new", Outcome::Succeeded), (0, 0));
    assert_eq!(announced(b"old", Outcome::Failed), (1, 0));
    assert_eq!(console_lines(&hub), Vec::<String>::new());
    assert_eq!(announced(b"old", Outcome::Succeeded), (1, 1));
}
