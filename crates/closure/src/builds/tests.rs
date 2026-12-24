use std::fs::{self, File};
use std::path::PathBuf;

use drakeflake_exec::testing::{ScriptedRunner, success};

use super::*;
use crate::read::read;

const SYSTEM: &str = "/nix/store/a-nixos-system-alpha";
const ANSWER: &str = r#"{
  "/nix/store/a-nixos-system-alpha": {"narSize": 1, "ultimate": true, "deriver": "/nix/store/aa-system.drv", "ca": null, "references": ["/nix/store/b-system-path"]},
  "/nix/store/b-system-path": {"narSize": 1, "ultimate": true, "deriver": "/nix/store/bb-system-path.drv", "ca": null, "references": ["/nix/store/c-boost-1.89.0-dev", "/nix/store/c-boost-1.89.0", "/nix/store/d-source-1", "/nix/store/e-vim-9.1", "/nix/store/f-zfs-2.4.0"]},
  "/nix/store/c-boost-1.89.0-dev": {"narSize": 1, "ultimate": true, "deriver": "/nix/store/cc-boost-1.89.0.drv", "ca": null, "references": []},
  "/nix/store/c-boost-1.89.0": {"narSize": 1, "ultimate": true, "deriver": "/nix/store/cc-boost-1.89.0.drv", "ca": null, "references": []},
  "/nix/store/d-source-1": {"narSize": 1, "ultimate": true, "deriver": "/nix/store/dd-source-1.drv", "ca": "fixed:r:sha256:0", "references": []},
  "/nix/store/e-vim-9.1": {"narSize": 1, "ultimate": false, "deriver": "/nix/store/ee-vim-9.1.drv", "ca": null, "references": []},
  "/nix/store/f-zfs-2.4.0": {"narSize": 1, "ultimate": true, "deriver": "/nix/store/ff-zfs-2.4.0.drv", "ca": null, "references": []}
}"#;

struct Machine {
    closure: Closure,
    logs: tempfile::TempDir,
}

impl Machine {
    fn new() -> Self {
        let (_, exec) = ScriptedRunner::answering(vec![Ok(success(ANSWER))]);

        Self {
            closure: read(&exec, &[PathBuf::from(SYSTEM)], None).unwrap(),
            logs: tempfile::tempdir().unwrap(),
        }
    }

    fn log(&self, folder: &str, file: &str) -> File {
        let folder = self.logs.path().join(folder);
        fs::create_dir_all(&folder).unwrap();
        File::create(folder.join(file)).unwrap()
    }

    /// As if the build started now and ended `seconds` later.
    fn built(&self, deriver: &str, seconds: u64) {
        let (folder, file) = deriver.split_at(2);
        let log = self.log(folder, file);
        let born = log.metadata().unwrap().created().unwrap();

        log.set_modified(born + Duration::from_secs(seconds))
            .unwrap();
    }

    fn builds(&self) -> Builds {
        Builds::of(&self.closure, self.logs.path())
    }
}

fn listed(builds: &Builds) -> Vec<(&str, Option<u64>)> {
    builds
        .long
        .iter()
        .map(|build| (build.path.as_str(), build.took.map(|took| took.as_secs())))
        .collect()
}

#[test]
fn long_builds_are_listed_once_and_short_ones_are_added_up() {
    let machine = Machine::new();
    machine.built("aa-system.drv", 2);
    machine.built("bb-system-path.drv", 3);
    machine.built("cc-boost-1.89.0.drv.bz2", 60);
    machine.built("dd-source-1.drv.bz2", 600);
    machine.built("ee-vim-9.1.drv.bz2", 600);
    machine.built("ff-zfs-2.4.0.drv.bz2", 90);

    let builds = machine.builds();

    assert_eq!(
        listed(&builds),
        [
            ("/nix/store/f-zfs-2.4.0", Some(90)),
            ("/nix/store/c-boost-1.89.0", Some(60)),
        ]
    );
    assert_eq!(builds.short, 2);
    assert_eq!(builds.short_total, Duration::from_secs(5));
    assert_eq!(builds.total(), Duration::from_secs(155));
    assert_eq!(builds.untimed, 0);
}

#[test]
fn a_package_without_a_time_is_listed_and_a_unit_is_only_counted() {
    let machine = Machine::new();
    machine.built("cc-boost-1.89.0.drv.bz2", 60);

    let builds = machine.builds();

    assert_eq!(
        listed(&builds),
        [
            ("/nix/store/c-boost-1.89.0", Some(60)),
            ("/nix/store/f-zfs-2.4.0", None),
        ]
    );
    assert!(!builds.long[1].has_log);
    assert_eq!(builds.untimed, 2);
}

/// macOS moves the birth time back together with the last change, so such a log cannot exist there.
#[cfg(not(target_os = "macos"))]
#[test]
fn a_log_restored_from_a_backup_gives_no_time() {
    let machine = Machine::new();
    machine
        .log("ff", "-zfs-2.4.0.drv.bz2")
        .set_modified(SystemTime::UNIX_EPOCH)
        .unwrap();

    let builds = machine.builds();
    let zfs = builds
        .long
        .iter()
        .find(|build| build.path == "/nix/store/f-zfs-2.4.0")
        .unwrap();

    assert!(zfs.has_log);
    assert_eq!(zfs.took, None);
}

#[test]
fn the_last_build_is_found_for_another_version_of_the_same_part() {
    let machine = Machine::new();
    machine.built("cc-boost-1.89.0.drv.bz2", 60);
    let last = LastBuilds::of(&machine.closure, machine.logs.path());
    let took = |name| last.took(&StoreName::of(name));

    assert_eq!(took("x-boost-1.91.0"), Some(Duration::from_secs(60)));
    assert_eq!(took("x-boost-1.91.0_fish-completions"), None);
    assert_eq!(took("x-zfs-2.5.0"), None);
}
