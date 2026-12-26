use std::os::unix::fs::symlink;

use drakeflake_exec::testing::{commit, run_git};

use super::*;
use crate::hub::test_support::local_target;

struct Machine {
    root: tempfile::TempDir,
    flake: PathBuf,
}

impl Machine {
    /// Generations 41 to 43, of which 43 is the default and 41 was started.
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().canonicalize().unwrap();
        let flake = folder.join("flake");
        std::fs::create_dir_all(folder.join("nix/var/nix/profiles")).unwrap();
        std::fs::create_dir_all(&flake).unwrap();
        run_git(&flake, &["init", "-q"]);

        let machine = Self { root, flake };
        for id in 41..=43_u32 {
            let link = format!("nix/var/nix/profiles/system-{id}-link");
            std::fs::create_dir_all(machine.system(id)).unwrap();
            symlink(machine.system(id), folder.join(link)).unwrap();
        }

        machine
    }

    fn system(&self, id: u32) -> PathBuf {
        let folder = self.root.path().canonicalize().unwrap();
        folder.join(format!("system-{id}"))
    }

    fn save(&self, text: &str, generation: u32) -> Save {
        commit(&self.flake, "drakeflake.nix", text);
        let context = Context::system();

        Save {
            commit: Repository::at(&context, &self.flake)
                .commit("HEAD")
                .unwrap(),
            system: Some(self.system(generation)),
            ..Save::default()
        }
    }

    fn explained(&self, saves: &[Save]) -> Rescue {
        let start = OlderStart {
            generation: 41,
            system: self.system(41),
            default_generation: 43,
            default_system: self.system(43),
        };

        explained(
            &Context::system(),
            self.root.path(),
            start,
            &local_target(&self.flake),
            saves,
        )
    }
}

#[test]
fn the_saves_since_the_started_generation_are_listed() {
    let machine = Machine::new();
    let saves = [
        machine.save("one", 41),
        machine.save("two", 42),
        machine.save("three", 43),
    ];

    let found = machine.explained(&saves);
    let listed: Vec<_> = found
        .saves
        .iter()
        .map(|save| (save.commit.subject.as_str(), save.in_default))
        .collect();

    assert_eq!(listed, [("three", true), ("two", false)]);
    assert_eq!(found.others, []);
    assert_eq!(
        found.commits,
        Some((saves[0].commit.clone(), saves[2].commit.clone()))
    );
    assert_eq!(found.started.unwrap().id, 41);
    assert_eq!(found.default.unwrap().id, 43);
}

#[test]
fn a_generation_without_a_record_has_only_the_commits_of_its_time() {
    let machine = Machine::new();
    let context = Context::system();
    commit(&machine.flake, "own.nix", "by hand");

    // The links were made before the commit.
    let link = machine
        .root
        .path()
        .join("nix/var/nix/profiles/system-43-link");

    std::fs::remove_file(&link).unwrap();
    symlink(machine.system(43), &link).unwrap();

    let found = machine.explained(&[]);
    assert_eq!(found.saves.len(), 0);
    assert_eq!(found.commits, None);
    assert_eq!(found.others.len(), 1);
    assert_eq!(found.others[0].subject, "by hand");
    assert!(
        Repository::at(&context, &machine.flake)
            .revision(&found.others[0].hash)
            .is_some()
    );
}

#[test]
fn a_save_that_git_forgot_is_still_listed() {
    let machine = Machine::new();
    let lost = Save {
        commit: "0123456789abcdef".to_owned(),
        system: Some(machine.system(43)),
        ..Save::default()
    };

    let found = machine.explained(&[lost]);
    assert_eq!(found.saves[0].commit.short, "0123456");
    assert_eq!(found.saves[0].commit.date, 0);
}
