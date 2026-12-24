use core::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use drakeflake_exec::testing::{Call, ScriptedRunner, failure, success};

use super::super::read_again;
use super::*;
use crate::hub::Hub;
use crate::hub::test_support::local_target;

/// Builds with the scripted `nix`, and names a program that exists.
const INPUT: Program = Program {
    build: |nix, dir| {
        Ok(drakeflake_flake::colmena_from_input(nix, dir)?.map(|_built| dir.join("colmena")))
    },
    ..COLMENA
};

/// A flake whose colmena input exists once `added` is set. It never has a hive.
fn hub_with_input(added: &Arc<AtomicBool>) -> (Arc<ScriptedRunner>, Hub) {
    let added = Arc::clone(added);
    let (runner, context) = ScriptedRunner::start(move |call: &Call| {
        Ok(if call.has_arg("build") && added.load(Ordering::SeqCst) {
            success("/nix/store/35f8f2nyfl2zqd74w0gdw5pf79a7h960-colmena-0.6.0\n")
        } else if call.has_arg("build") {
            failure("error: attribute 'colmena' missing")
        } else {
            failure("error: flake does not provide attribute 'colmenaHive'")
        })
    });

    (runner, Hub::with_context(context))
}

fn built(hub: &Hub, dir: &Path) -> Option<PathBuf> {
    flake_input(&hub.nix(), hub.console(), dir, &INPUT).unwrap()
}

fn folder() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("colmena"), "").unwrap();
    dir
}

fn builds(runner: &ScriptedRunner) -> usize {
    runner
        .calls()
        .iter()
        .filter(|call| call.has_arg("build"))
        .count()
}

#[test]
fn reading_the_hive_again_builds_the_input_again() {
    let dir = folder();
    let added = Arc::new(AtomicBool::new(false));
    let (runner, hub) = hub_with_input(&added);

    assert_eq!(built(&hub, dir.path()), None);
    added.store(true, Ordering::SeqCst);
    assert_eq!(built(&hub, dir.path()), None);
    assert_eq!(builds(&runner), 1);

    let target = local_target(dir.path());
    read_again(&hub, &hub.nix(), &target, hub.session().generation());

    assert_eq!(built(&hub, dir.path()), Some(dir.path().join("colmena")));
}

#[test]
fn a_changed_lock_or_a_deleted_program_builds_again() {
    let dir = folder();
    let added = Arc::new(AtomicBool::new(false));
    let (runner, hub) = hub_with_input(&added);

    assert_eq!(built(&hub, dir.path()), None);
    added.store(true, Ordering::SeqCst);
    std::fs::write(dir.path().join("flake.lock"), "{}").unwrap();
    assert_eq!(built(&hub, dir.path()), Some(dir.path().join("colmena")));
    built(&hub, dir.path());
    assert_eq!(builds(&runner), 2);

    std::fs::remove_file(dir.path().join("colmena")).unwrap();
    built(&hub, dir.path());
    assert_eq!(builds(&runner), 3);
}

/// An install runs in the real folder, the rest of the page in the one that was opened.
#[test]
fn a_linked_folder_shares_the_build() {
    let dir = tempfile::tempdir().unwrap();
    let real = dir.path().join("real");
    let link = dir.path().join("link");
    std::fs::create_dir_all(&real).unwrap();
    std::fs::write(real.join("colmena"), "").unwrap();
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let (runner, hub) = hub_with_input(&Arc::new(AtomicBool::new(true)));

    assert_eq!(built(&hub, &link), built(&hub, &real));
    assert_eq!(builds(&runner), 1);
}
