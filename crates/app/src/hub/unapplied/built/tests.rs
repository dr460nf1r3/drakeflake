use std::os::unix::fs::symlink;

use super::*;

/// Generations 1 and 2, as after a switch to the second one.
struct Profile(tempfile::TempDir);

impl Profile {
    fn new() -> Self {
        let profile = Self(tempfile::tempdir().unwrap());
        profile.add(1, "old");
        profile.add(2, "new");
        profile.select(2);
        profile
    }

    fn system(&self, name: &str) -> PathBuf {
        let system = self.0.path().join(name);
        std::fs::create_dir_all(&system).unwrap();
        system.canonicalize().unwrap()
    }

    fn add(&self, id: u32, name: &str) {
        symlink(
            self.system(name),
            self.0.path().join(format!("system-{id}-link")),
        )
        .unwrap();
    }

    fn select(&self, id: u32) {
        let profile = self.0.path().join("system");
        std::fs::remove_file(&profile).ok();
        symlink(format!("system-{id}-link"), profile).unwrap();
    }

    fn machine(&self, running: &str) -> Machine {
        Machine::of(&self.0.path().join("system"), Some(self.system(running)))
    }
}

#[test]
fn a_system_for_the_next_boot_waits_until_it_runs() {
    let profile = Profile::new();
    let built = profile.machine("old").built(Mode::Boot).unwrap();

    assert_eq!(
        built.state(&profile.machine("old")),
        Some(Attempt::NextBoot)
    );
    assert_eq!(built.state(&profile.machine("new")), None);
}

#[test]
fn a_test_lasts_until_the_older_system_starts_again() {
    let profile = Profile::new();
    profile.system("tried");
    let built = profile.machine("tried").built(Mode::Test).unwrap();

    assert_eq!(
        built.state(&profile.machine("tried")),
        Some(Attempt::UntilReboot)
    );
    assert_eq!(built.state(&profile.machine("new")), Some(Attempt::Gone));
}

#[test]
fn a_roll_back_leaves_the_settings_behind_until_the_way_forward() {
    let profile = Profile::new();
    let built = profile.machine("new").built(Mode::Switch).unwrap();
    assert_eq!(built.state(&profile.machine("new")), None);

    profile.select(1);
    assert_eq!(
        built.state(&profile.machine("old")),
        Some(Attempt::OlderRuns)
    );

    profile.select(2);
    assert_eq!(built.state(&profile.machine("new")), None);
}

#[test]
fn a_deleted_generation_is_no_way_forward() {
    let profile = Profile::new();
    let built = profile.machine("new").built(Mode::Switch).unwrap();
    profile.select(1);
    std::fs::remove_file(profile.0.path().join("system-2-link")).unwrap();

    assert_eq!(built.state(&profile.machine("old")), Some(Attempt::Gone));
}

#[test]
fn a_rebuild_outside_of_the_app_ends_the_entry() {
    let profile = Profile::new();
    let built = profile.machine("new").built(Mode::Switch).unwrap();
    profile.add(3, "other");
    profile.select(3);

    assert_eq!(built.state(&profile.machine("other")), None);
}

#[test]
fn a_specialisation_counts_as_its_generation() {
    let profile = Profile::new();
    let special = profile.system("special");
    let folder = profile.system("new").join("specialisation");
    std::fs::create_dir_all(&folder).unwrap();
    symlink(&special, folder.join("quiet")).unwrap();

    let built = profile.machine("new").built(Mode::Switch).unwrap();
    assert_eq!(built.state(&profile.machine("special")), None);
}
