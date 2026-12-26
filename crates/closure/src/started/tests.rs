use std::fs;
use std::os::unix::fs::symlink;
use std::time::{SystemTime, UNIX_EPOCH};

use super::*;

/// A machine whose files lie in a temporary folder. It started an hour from now, so after its links.
struct Machine {
    root: tempfile::TempDir,
}

impl Machine {
    /// Generations 41 and 42, of which 42 is the default and 41 was started.
    fn rescued() -> Self {
        let root = tempfile::tempdir().unwrap();
        for folder in ["run", "proc", "nix/var/nix/profiles", "store"] {
            fs::create_dir_all(root.path().join(folder)).unwrap();
        }

        let machine = Self { root };
        machine.generation(41, "old");
        machine.generation(42, "new");
        machine.set_default(42);
        machine.runs("booted-system", "old");
        machine.runs("current-system", "old");
        machine.starts_in(3600);
        machine
    }

    fn system(&self, name: &str) -> PathBuf {
        let folder = self.root.path().join("store").join(name);
        fs::create_dir_all(&folder).unwrap();
        folder.canonicalize().unwrap()
    }

    fn specialisation(&self, system: &str, name: &str) {
        let folder = self.system(system).join("specialisation");
        fs::create_dir_all(&folder).unwrap();
        symlink(self.system(name), folder.join(name)).unwrap();
    }

    fn generation(&self, id: u32, system: &str) {
        let link = self.profiles().join(format!("system-{id}-link"));
        symlink(self.system(system), link).unwrap();
    }

    fn profiles(&self) -> PathBuf {
        self.root.path().join("nix/var/nix/profiles")
    }

    fn set_default(&self, id: u32) {
        replace(
            &self.profiles().join("system"),
            Path::new(&format!("system-{id}-link")),
        );
    }

    fn runs(&self, link: &str, system: &str) {
        replace(
            &self.root.path().join("run").join(link),
            &self.system(system),
        );
    }

    fn starts_in(&self, seconds: i64) {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let at = now.as_secs().checked_add_signed(seconds).unwrap();
        fs::write(
            self.root.path().join("proc/stat"),
            format!("cpu  1 2 3\nbtime {at}\nprocesses 4\n"),
        )
        .unwrap();
    }

    fn found(&self) -> Option<(u32, u32)> {
        OlderStart::read(self.root.path()).map(|start| (start.generation, start.default_generation))
    }
}

fn replace(link: &Path, target: &Path) {
    fs::remove_file(link).ok();
    symlink(target, link).unwrap();
}

#[test]
fn an_older_generation_that_was_started_is_found() {
    let machine = Machine::rescued();

    assert_eq!(
        OlderStart::read(machine.root.path()),
        Some(OlderStart {
            generation: 41,
            system: machine.system("old"),
            default_generation: 42,
            default_system: machine.system("new"),
        })
    );
}

#[test]
fn a_switch_after_the_start_is_no_rescue() {
    let machine = Machine::rescued();
    machine.starts_in(-3600);
    machine.runs("current-system", "new");
    assert_eq!(machine.found(), None);

    machine.starts_in(3600);
    assert_eq!(machine.found(), None, "another system runs by now");
}

#[test]
fn a_system_for_the_next_start_is_no_rescue() {
    let machine = Machine::rescued();
    machine.starts_in(-3600);
    assert_eq!(machine.found(), None);
}

#[test]
fn a_default_that_went_back_is_no_rescue() {
    let machine = Machine::rescued();
    machine.set_default(41);
    assert_eq!(machine.found(), None);
}

#[test]
fn a_second_number_for_the_started_system_is_no_rescue() {
    let machine = Machine::rescued();
    machine.generation(43, "old");
    machine.set_default(43);
    assert_eq!(machine.found(), None);
}

#[test]
fn a_specialisation_counts_as_its_generation() {
    let machine = Machine::rescued();
    machine.specialisation("old", "old-gaming");
    machine.runs("booted-system", "old-gaming");
    assert_eq!(machine.found(), Some((41, 42)), "the parent runs");

    machine.runs("current-system", "old-gaming");
    assert_eq!(machine.found(), Some((41, 42)));

    machine.specialisation("new", "new-gaming");
    machine.runs("booted-system", "new-gaming");
    machine.runs("current-system", "new-gaming");
    assert_eq!(machine.found(), None, "it is part of the default");
}

#[test]
fn a_started_generation_without_a_number_is_no_rescue() {
    let machine = Machine::rescued();
    fs::remove_file(machine.profiles().join("system-41-link")).unwrap();
    assert_eq!(machine.found(), None);
}

#[test]
fn a_start_without_a_time_is_no_rescue() {
    let machine = Machine::rescued();
    fs::remove_file(machine.root.path().join("proc/stat")).unwrap();
    assert_eq!(machine.found(), None);
}

/// The start then seems to be older than the default.
#[test]
fn a_clock_that_was_set_back_gives_no_rescue() {
    let machine = Machine::rescued();
    machine.starts_in(-365 * 24 * 3600);
    assert_eq!(machine.found(), None);
}

#[test]
fn each_pair_of_systems_is_asked_about_once() {
    let machine = Machine::rescued();
    let file = machine.root.path().join("rescue-asked");
    let start = OlderStart::read(machine.root.path()).unwrap();
    assert!(!start.was_asked_in(&file));

    start.remember_asked_in(&file).unwrap();
    assert!(start.was_asked_in(&file));

    let newer = OlderStart {
        default_system: machine.system("newest"),
        ..start
    };

    assert!(!newer.was_asked_in(&file));
}
