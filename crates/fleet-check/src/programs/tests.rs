use core::sync::atomic::{AtomicBool, Ordering};
use std::os::unix::fs::PermissionsExt as _;
use std::sync::Arc;

use drakeflake_exec::testing::{Call, ScriptedRunner, failure, success};

use super::*;

/// A flake folder whose colmena input builds to `out` once `added` is set.
struct Flake {
    folder: tempfile::TempDir,
    added: Arc<AtomicBool>,
    runner: Arc<ScriptedRunner>,
    nix: Nix,
}

impl Flake {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let out = folder.path().join("out");
        std::fs::create_dir_all(out.join("bin")).unwrap();
        std::fs::write(out.join("bin/colmena"), "").unwrap();

        let added = Arc::new(AtomicBool::new(false));
        let (runner, context) = ScriptedRunner::start({
            let added = Arc::clone(&added);

            move |call: &Call| {
                Ok(if call.has_arg("--version") {
                    success("Colmena 0.6.0\n")
                } else if added.load(Ordering::SeqCst) {
                    success(&format!("{}\n", out.display()))
                } else {
                    failure("error: attribute 'colmena' missing")
                })
            }
        });

        Self {
            folder,
            added,
            runner,
            nix: Nix::new(context),
        }
    }

    fn with_input() -> Self {
        let flake = Self::new();
        flake.added.store(true, Ordering::SeqCst);
        flake
    }

    fn dir(&self) -> &Path {
        self.folder.path()
    }

    fn program(&self) -> PathBuf {
        self.dir().join("out/bin/colmena")
    }

    /// What one check finds. Each one has its own `Programs`, as in the app and the tray.
    fn found(&self, dir: &Path) -> Option<PathBuf> {
        match programs(&self.nix, ProgramSource::FlakeInput)
            .with_env(|_| None)
            .colmena(dir)
        {
            Ok(found) => Some(found.colmena.program().to_path_buf()),
            Err(FleetProblem::Missing) => None,
            Err(problem) => panic!("{problem}"),
        }
    }

    fn builds(&self) -> usize {
        let calls = self.runner.calls();
        calls.iter().filter(|call| call.has_arg("build")).count()
    }
}

fn programs(nix: &Nix, colmena_source: ProgramSource) -> Programs<'_> {
    Programs::new(
        nix,
        &Fleet {
            colmena_source,
            ..Fleet::default()
        },
    )
}

fn versions(answer: &'static str) -> (Arc<ScriptedRunner>, Nix) {
    let (runner, context) = ScriptedRunner::start(move |_| Ok(success(answer)));
    (runner, Nix::new(context))
}

#[test]
fn an_unchanged_flake_is_built_once() {
    let flake = Flake::with_input();

    assert_eq!(flake.found(flake.dir()), Some(flake.program()));
    assert_eq!(flake.found(flake.dir()), Some(flake.program()));
    assert_eq!(flake.builds(), 1);
}

#[test]
fn a_forgotten_build_runs_again() {
    let flake = Flake::new();

    assert_eq!(flake.found(flake.dir()), None);
    flake.added.store(true, Ordering::SeqCst);
    assert_eq!(flake.found(flake.dir()), None);
    assert_eq!(flake.builds(), 1);

    forget_builds(flake.dir());

    assert_eq!(flake.found(flake.dir()), Some(flake.program()));
}

#[test]
fn a_changed_lock_or_a_deleted_program_builds_again() {
    let flake = Flake::new();

    assert_eq!(flake.found(flake.dir()), None);
    flake.added.store(true, Ordering::SeqCst);
    std::fs::write(flake.dir().join("flake.lock"), "{}").unwrap();
    assert_eq!(flake.found(flake.dir()), Some(flake.program()));
    flake.found(flake.dir());
    assert_eq!(flake.builds(), 2);

    std::fs::remove_file(flake.program()).unwrap();
    flake.found(flake.dir());
    assert_eq!(flake.builds(), 3);
}

/// An install runs in the real folder, the rest of the page in the one that was opened.
#[test]
fn a_linked_folder_shares_the_build() {
    let flake = Flake::with_input();
    let links = tempfile::tempdir().unwrap();
    let link = links.path().join("link");
    std::os::unix::fs::symlink(flake.dir(), &link).unwrap();

    assert_eq!(flake.found(&link), flake.found(flake.dir()));
    assert_eq!(flake.builds(), 1);
}

#[test]
fn a_failed_build_is_reported_and_tried_again() {
    let dir = tempfile::tempdir().unwrap();
    let (runner, context) = ScriptedRunner::start(|_| Ok(failure("error: builder failed")));
    let nix = Nix::new(context);
    let programs = programs(&nix, ProgramSource::FlakeInput).with_env(|_| None);

    for _ in 0..2_u8 {
        assert!(matches!(
            programs.colmena(dir.path()),
            Err(FleetProblem::InputBuild(_))
        ));
    }

    assert_eq!(runner.calls().len(), 2);
}

#[test]
fn an_override_runs_no_build() {
    let flake = Flake::with_input();

    let found = programs(&flake.nix, ProgramSource::FlakeInput)
        .with_env(|name| (name == COLMENA_ENV).then(|| "/stub/override/colmena".into()))
        .colmena(flake.dir())
        .unwrap();

    assert_eq!(found.colmena.program(), Path::new("/stub/override/colmena"));
    assert_eq!(flake.builds(), 0);
}

#[test]
fn a_flake_without_the_input_uses_the_path() {
    let flake = Flake::new();
    let bin = tempfile::tempdir().unwrap();
    let in_path = bin.path().join("colmena");
    std::fs::write(&in_path, "").unwrap();
    std::fs::set_permissions(&in_path, std::fs::Permissions::from_mode(0o755)).unwrap();

    let found = programs(&flake.nix, ProgramSource::FlakeInput)
        .with_env(|name| {
            Some(if name == "PATH" {
                bin.path().into()
            } else {
                OsString::new()
            })
        })
        .colmena(flake.dir())
        .unwrap();

    assert_eq!(found.colmena.program(), in_path);
    assert_eq!(flake.builds(), 1);
}

/// A profile link keeps its path when an update moves it to another colmena.
#[test]
fn a_link_to_a_newer_colmena_is_asked_again() {
    let dir = tempfile::tempdir().unwrap();
    let link = dir.path().join("colmena");
    let point_at = |name: &str| {
        let program = dir.path().join(name);
        std::fs::write(&program, "").unwrap();
        _ = std::fs::remove_file(&link);
        std::os::unix::fs::symlink(&program, &link).unwrap();
    };

    let ask = |nix: &Nix| {
        programs(nix, ProgramSource::Path)
            .with_env(|name| (name == COLMENA_ENV).then(|| link.clone().into()))
            .colmena(dir.path())
            .map(|found| found.version.to_string())
    };

    let (_, old) = versions("Colmena 0.5.0\n");
    let (runner, new) = versions("Colmena 0.6.0\n");

    point_at("old");
    assert!(matches!(ask(&old), Err(FleetProblem::Outdated(_))));

    point_at("new");
    assert_eq!(ask(&new).unwrap(), "0.6.0");
    assert_eq!(ask(&new).unwrap(), "0.6.0");
    assert_eq!(runner.calls().len(), 1);
}
