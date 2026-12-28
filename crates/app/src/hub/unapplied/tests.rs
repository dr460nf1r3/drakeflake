use std::sync::Arc;

use super::*;
use crate::hub::Hub;
use crate::hub::test_support::{bool_state, local_target};

fn entry(target: &Target, attempt: Attempt, running: Option<PathBuf>) -> Entry {
    Entry {
        flake: target.flake.clone(),
        host: target.host.clone(),
        running,
        applied: bool_state(&[("a.enable", "true")]),
        own: false,
        attempt,
        tried: None,
        built: None,
        replaced: None,
    }
}

#[test]
fn an_entry_ends_when_the_running_system_changes() {
    let dir = tempfile::tempdir().unwrap();
    let file = UnappliedFile(dir.path().join(FILE));
    let target = local_target(dir.path());

    let now = entry(&target, Attempt::Failed, running(target.kind));
    file.set(&target, Some(now.clone()));
    assert_eq!(file.entry(&target), Some(now));

    let other = entry(&target, Attempt::Failed, Some("/another/system".into()));
    file.set(&target, Some(other));
    assert_eq!(file.entry(&target), None);
}

#[test]
fn settings_that_are_back_as_applied_end_the_entry_unless_an_own_file_changed() {
    let dir = tempfile::tempdir().unwrap();
    let target = local_target(dir.path());
    let on = bool_state(&[("a.enable", "true")]);
    let off = bool_state(&[("a.enable", "false")]);

    let save = |kept, before: &ManagedState, now, own| {
        Entry::after_save(kept, &target, before.clone(), now, own)
    };

    let changed = save(None, &on, &off, false);
    assert_eq!(changed.as_ref().unwrap().applied, on);
    assert_eq!(save(changed, &off, &on, false), None);

    let own = save(None, &on, &on, true);
    let own = save(own, &on, &off, false);
    assert!(save(own, &off, &on, false).is_some());
}

#[test]
fn a_build_that_waits_is_known_again_once_its_settings_are_back() {
    let dir = tempfile::tempdir().unwrap();
    let target = local_target(dir.path());
    let off = bool_state(&[("a.enable", "false")]);
    let built = Entry {
        built: serde_json::from_str(r#"{ "system": "/nix/store/new", "newest": 3 }"#).unwrap(),
        ..entry(&target, Attempt::None, None)
    };

    let on = built.applied.clone();
    let changed = Entry::after_save(Some(built.clone()), &target, on.clone(), &off, false).unwrap();
    assert_eq!(changed.built, None);

    let back = Entry::after_save(Some(changed), &target, off, &on, false).unwrap();
    assert_eq!(back.built, built.built);
}

#[test]
fn targets_keep_their_own_entries() {
    let dir = tempfile::tempdir().unwrap();
    let file = UnappliedFile(dir.path().join(FILE));
    let target = local_target(dir.path());
    let other = Target {
        host: "other".into(),
        ..target.clone()
    };

    for of in [&target, &other] {
        file.set(of, Some(entry(of, Attempt::None, running(of.kind))));
    }

    file.set(&target, None);
    assert_eq!(file.entry(&target), None);
    assert!(file.entry(&other).is_some());
}

#[test]
fn a_damaged_file_holds_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let file = UnappliedFile(dir.path().join(FILE));
    std::fs::write(&file.0, "{").unwrap();

    assert_eq!(file.read(), []);
}

#[test]
fn a_refused_try_is_offered_again_the_way_it_was_chosen() {
    let dir = tempfile::tempdir().unwrap();
    let hub = Arc::new(Hub::default());
    let target = local_target(dir.path());
    let file = UnappliedFile::for_hub(hub.services().caches).unwrap();
    file.set(
        &target,
        Some(entry(&target, Attempt::None, running(target.kind))),
    );

    ended(
        &Exclusive::detached(&hub),
        &target,
        Mode::Boot,
        Outcome::Cancelled,
    );

    assert_eq!(
        read(hub.services(), &target),
        Some(Unapplied {
            attempt: Attempt::Cancelled,
            tried: Some(Mode::Boot),
        })
    );
}
