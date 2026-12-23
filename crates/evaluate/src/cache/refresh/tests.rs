use std::fs;

use super::*;
use crate::cache::{INSTALLED_FILE, OPTIONS_FILE, PACKAGES_FILE, VALUES_FILE};

fn complete_cache(fingerprint: &str) -> (tempfile::TempDir, Cache) {
    let dir = tempfile::tempdir().unwrap();
    let cache = Cache::at(dir.path().join("host"));

    for name in [OPTIONS_FILE, VALUES_FILE, PACKAGES_FILE, INSTALLED_FILE] {
        cache.write(name, "{}").unwrap();
    }

    cache
        .begin_refresh(Wait::No)
        .unwrap()
        .commit(fingerprint)
        .unwrap();

    (dir, cache)
}

#[test]
fn a_staged_commit_counts_only_once_published_and_keeps_the_lock() {
    let (dir, cache) = complete_cache("old");
    let staged = cache
        .begin_refresh(Wait::No)
        .unwrap()
        .stage_commit("new")
        .unwrap();

    assert!(!cache.is_current(Some("new")));
    drop(staged);
    assert!(!cache.is_current(Some("new")));
    let files = fs::read_dir(dir.path().join("host")).unwrap().count();

    let published = cache
        .begin_refresh(Wait::No)
        .unwrap()
        .stage_commit("new")
        .unwrap()
        .publish()
        .unwrap();

    assert!(cache.is_current(Some("new")));
    assert!(matches!(cache.lock_for_write(), Err(RefreshError::Busy)));
    published.sync().unwrap();

    assert_eq!(
        fs::read_dir(dir.path().join("host")).unwrap().count(),
        files + 1
    );
    let _lock = cache.lock_for_write().unwrap();
}

#[test]
fn a_refresh_that_stops_halfway_never_leaves_the_old_fingerprint() {
    let (_dir, cache) = complete_cache("old");

    let refresh = cache.begin_refresh(Wait::No).unwrap();
    assert_eq!(refresh.previous(), Some("old"));
    assert!(
        !cache.is_current(Some("old")),
        "removed before any data changes"
    );

    cache.write(OPTIONS_FILE, "{\"new\":1}").unwrap();
    drop(refresh);

    assert!(
        !cache.is_current(Some("old")),
        "a revert of the flake must not revive mixed data"
    );
}

#[test]
fn a_committed_refresh_is_current_for_its_fingerprint() {
    let (_dir, cache) = complete_cache("old");

    cache
        .begin_refresh(Wait::No)
        .unwrap()
        .commit("new")
        .unwrap();

    assert!(cache.is_current(Some("new")));
    assert!(!cache.is_current(Some("old")));
}

#[test]
fn a_second_refresh_is_refused_or_waits_until_cancelled() {
    let (_dir, cache) = complete_cache("old");
    let other = Cache::at(cache.dir().unwrap().to_path_buf());

    let held = cache.begin_refresh(Wait::No).unwrap();

    assert!(matches!(
        other.begin_refresh(Wait::No),
        Err(RefreshError::Busy)
    ));
    assert!(matches!(
        other.begin_refresh(Wait::UnlessCancelled(&|| true)),
        Err(RefreshError::Cancelled)
    ));
    assert!(matches!(other.adopt("old", "new"), Err(RefreshError::Busy)));

    held.clear().unwrap();
    assert!(
        matches!(other.begin_refresh(Wait::No), Err(RefreshError::Busy)),
        "clearing keeps the lock"
    );

    drop(held);
    drop(other.begin_refresh(Wait::No).unwrap());
}

#[test]
fn a_waiting_refresh_starts_once_the_holder_ends() {
    let (_dir, cache) = complete_cache("old");
    let holder = Cache::at(cache.dir().unwrap().to_path_buf());
    let held = holder.begin_refresh(Wait::No).unwrap();

    std::thread::scope(|scope| {
        scope.spawn(move || {
            std::thread::sleep(LOCK_POLL);
            held.commit("new").unwrap();
        });

        let refresh = cache
            .begin_refresh(Wait::UnlessCancelled(&|| false))
            .unwrap();

        assert_eq!(refresh.previous(), Some("new"));
    });
}

#[test]
fn adopting_needs_the_data_of_the_expected_fingerprint() {
    let (_dir, cache) = complete_cache("old");

    assert!(!cache.adopt("other", "new").unwrap());
    assert!(cache.is_current(Some("old")));

    assert!(cache.adopt("old", "new").unwrap());
    assert!(cache.is_current(Some("new")));

    fs::remove_file(cache.dir().unwrap().join(VALUES_FILE)).unwrap();
    assert!(
        !cache.adopt("new", "newer").unwrap(),
        "incomplete data belongs to no fingerprint"
    );
}

#[test]
fn after_a_change_only_the_skip_lists_of_values_are_set_aside() {
    let (_dir, cache) = complete_cache("old");
    let skip = |name: &str| cache.write_list(name, &["broken".to_owned()]).unwrap();
    let none: [&str; 0] = [];

    skip("values-skip.json");
    skip("hm-0000000000000000-values-skip.json");
    skip("hm-0000000000000000-options-skip.json");

    let same = cache.begin_refresh(Wait::No).unwrap();
    same.forget_skips_unless(Some("old")).unwrap();
    assert_eq!(cache.read_list("values-skip.json"), ["broken"]);
    same.commit("old").unwrap();

    let other = cache.begin_refresh(Wait::No).unwrap();
    other.forget_skips_unless(Some("new")).unwrap();
    assert_eq!(cache.read_list("values-skip.json"), none);
    assert_eq!(cache.read_list("values-skip-old.json"), ["broken"]);
    assert_eq!(
        cache.read_list("hm-0000000000000000-values-skip-old.json"),
        ["broken"]
    );
    assert_eq!(
        cache.read_list("hm-0000000000000000-options-skip.json"),
        none
    );
    assert!(cache.read(VALUES_FILE).is_some(), "only skip lists go");
}

#[test]
fn only_home_manager_users_and_values_are_forgotten() {
    let (_dir, cache) = complete_cache("old");
    let user = "hm-0000000000000000";

    for name in ["-values.json", "-options.json", "-values-skip.json"] {
        cache.write(&format!("{user}{name}"), "{}").unwrap();
    }

    cache.write(HOME_USERS_FILE, "[]").unwrap();

    let refresh = cache.begin_refresh(Wait::No).unwrap();
    refresh.forget_home().unwrap();
    refresh.commit("new").unwrap();

    assert!(cache.read(&format!("{user}-values.json")).is_none());
    assert!(cache.read(HOME_USERS_FILE).is_none());
    assert!(cache.read(&format!("{user}-options.json")).is_some());
    assert!(cache.read(&format!("{user}-values-skip.json")).is_some());
    assert!(cache.read(VALUES_FILE).is_some());
}

#[test]
fn a_write_lock_waits_for_no_refresh_and_blocks_one() {
    let (_dir, cache) = complete_cache("old");
    let other = Cache::at(cache.dir().unwrap().to_path_buf());

    let refresh = cache.begin_refresh(Wait::No).unwrap();
    assert!(matches!(other.lock_for_write(), Err(RefreshError::Busy)));
    refresh.commit("old").unwrap();

    let write = other.lock_for_write().unwrap();
    assert!(matches!(
        cache.begin_refresh(Wait::No),
        Err(RefreshError::Busy)
    ));
    drop(write);

    assert!(cache.is_current(Some("old")), "the fingerprint stays");
}

fn flake(lock: &str) -> (tempfile::TempDir, Target) {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("flake.lock"), lock).unwrap();
    let target = Target {
        flake: dir.path().to_string_lossy().into_owned(),
        ..Target::default()
    };

    (dir, target)
}

#[test]
fn an_input_update_keeps_the_names_of_the_older_options() {
    let (_dir, cache) = complete_cache("one");
    let (flake, target) = flake("first");
    let keep = || {
        let refresh = cache.begin_refresh(Wait::No).unwrap();
        refresh.keep_names_before_update(&target).unwrap();
    };

    let before = || cache.read_list(&before_file(OPTIONS_FILE));

    cache.write(OPTIONS_FILE, r#"{ "a": {} }"#).unwrap();
    cache.write("hm-1-options.json", r#"{ "h": {} }"#).unwrap();
    keep();
    assert_eq!(before(), Vec::<String>::new());

    fs::write(flake.path().join("flake.lock"), "second").unwrap();
    keep();
    assert_eq!(before(), ["a"]);
    assert_eq!(cache.read_list("hm-1-options-before.json"), ["h"]);

    cache
        .write(OPTIONS_FILE, r#"{ "a": {}, "b": {} }"#)
        .unwrap();
    keep();
    assert_eq!(before(), ["a"], "only a change of the lock moves them");
}
