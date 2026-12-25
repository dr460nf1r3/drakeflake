use core::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use drakeflake_config::Config;
use drakeflake_flake::SystemKind;

use super::*;
use crate::hub::{HomePlace, Hub, LoadGeneration};
use crate::models::config::{SaveTo, SavedConfig};
use crate::startup::Overrides;

fn target(host: &str) -> Target {
    Target {
        flake: "/etc/nixos".to_owned(),
        host: host.into(),
        kind: SystemKind::NixOs,
    }
}

fn loaded(session: &Session, host: &str) -> LoadGeneration {
    let generation = session.begin_load(None, |_| false).generation;

    assert!(session.store_target_if_current(generation, &target(host), HomePlace::Here));
    assert!(session.set_index_key(generation, Some(&format!("index of {host}"))));
    assert!(session.mark_fresh(generation, Some(&format!("fingerprint of {host}"))));
    generation
}

#[test]
fn a_new_load_forgets_everything_of_the_old_one_at_once() {
    let session = Session::default();
    let loaded_generation = loaded(&session, "box");

    let start = session.begin_load(Some("  ".to_owned()), |current| {
        current.is_some_and(|loaded| loaded.host == "box")
    });

    let state = session.snapshot();
    assert_eq!(start.generation, loaded_generation.next());
    assert_eq!(start.reload, Reload::SameFlake);
    assert_eq!(state.target, None);
    assert_eq!(state.fresh, None);
    assert_eq!(state.index_key, None);
    assert_eq!(state.managed_setting, None, "blank means the default file");
}

/// The fleet rows belong to the flake, so a second reload before the target is known keeps them.
#[test]
fn a_reload_during_a_reload_still_reads_the_same_flake() {
    let session = Session::default();
    loaded(&session, "box");
    let same = |current: Option<&Target>| current.is_some_and(|loaded| loaded.host == "box");

    let epoch = session.read(|state| state.target_epoch);
    let first = session.begin_load(None, same);
    let second = session.begin_load(None, same);
    assert!(session.post_if_same_target(epoch, || {}));

    let other = session.begin_load(None, |_| false);
    assert!(
        !session.post_if_same_target(epoch, || panic!("posted about the target that was left"))
    );

    assert_eq!(first.reload, Reload::SameFlake);
    assert_eq!(second.reload, Reload::SameFlake);
    assert_eq!(other.reload, Reload::OtherFlake);
}

#[test]
fn a_superseded_load_cannot_store_its_target() {
    let session = Session::default();
    let first = session.begin_load(None, |_| false).generation;
    let second = session.begin_load(None, |_| false).generation;

    assert!(!session.is_current(first));
    assert!(!session.store_target_if_current(first, &target("old"), HomePlace::Here));
    assert_eq!(session.target(), None);

    assert!(session.store_target_if_current(second, &target("new"), HomePlace::Here));
    assert_eq!(
        session.target().map(|loaded| loaded.host),
        Some("new".into())
    );
}

#[test]
fn a_reader_never_sees_a_target_with_the_fingerprint_of_another() {
    let session = Arc::new(Session::default());
    let stop = Arc::new(AtomicBool::new(false));

    let writer = {
        let session = Arc::clone(&session);
        let stop = Arc::clone(&stop);

        std::thread::spawn(move || {
            let mut round = 0_u32;
            while !stop.load(Ordering::SeqCst) {
                round += 1;
                let stale = loaded(&session, &format!("host{}", round % 7));
                session.begin_load(None, |_| false);
                assert!(
                    !session.set_index_key(stale, Some("index of stale")),
                    "round {round}"
                );
                assert!(
                    !session.mark_fresh(stale, Some("fingerprint of stale")),
                    "round {round}"
                );
            }
        })
    };

    for _ in 0_u32..20_000 {
        let state = session.snapshot();

        if let Some(target) = state.target {
            let host = target.host;
            assert!(
                state
                    .fresh
                    .is_none_or(|fresh| fresh == format!("fingerprint of {host}")),
                "another host's fingerprint next to {host}"
            );
            assert!(
                state
                    .index_key
                    .is_none_or(|key| key == format!("index of {host}")),
                "another host's index key next to {host}"
            );
        } else {
            assert_eq!(state.fresh, None, "a fingerprint without its target");
            assert_eq!(state.index_key, None, "an index key without its target");
        }
    }

    stop.store(true, Ordering::SeqCst);
    writer.join().unwrap();
}

#[test]
fn the_written_layout_reports_a_change_once() {
    let session = Session::default();

    assert!(
        session.note_written_layout(),
        "the first write has no layout before"
    );
    assert!(!session.note_written_layout());

    session.set_layout(LayoutConfig {
        mode: LayoutMode::Single,
        rules: Vec::new(),
    });
    assert!(session.note_written_layout());
}

#[test]
fn the_managed_file_needs_a_target() {
    let session = Session::default();
    assert!(matches!(session.managed_file(), Err(HubError::NoTarget)));

    let dir = tempfile::tempdir().unwrap();
    session.update(|state| {
        state.target = Some(Target {
            flake: dir.path().to_string_lossy().into_owned(),
            host: "box".into(),
            kind: SystemKind::NixOs,
        });
    });

    assert_eq!(
        session.managed_file().unwrap(),
        dir.path().join("drakeflake.nix")
    );
}

#[test]
fn a_newer_load_cancels_the_evaluations_of_the_older_one() {
    let session = Session::default();
    let first = session.begin_load(None, |_| false).token;
    let second = session.begin_load(None, |_| false).token;

    assert!(first.is_cancelled());
    assert!(!second.is_cancelled());

    session.cancel_load();
    assert!(second.is_cancelled());
}

#[test]
fn only_the_token_of_the_current_generation_survives_concurrent_loads() {
    let session = Arc::new(Session::default());
    let barrier = Arc::new(std::sync::Barrier::new(8));

    let starts: Vec<LoadStart> = core::iter::repeat_with(|| {
        let session = Arc::clone(&session);
        let barrier = Arc::clone(&barrier);

        std::thread::spawn(move || {
            barrier.wait();
            session.begin_load(None, |_| false)
        })
    })
    .take(8)
    .collect::<Vec<_>>()
    .into_iter()
    .map(|thread| thread.join().unwrap())
    .collect();

    for start in starts {
        assert_eq!(
            start.token.is_cancelled(),
            !session.is_current(start.generation),
            "generation {} has the wrong token state",
            start.generation
        );
    }
}

#[test]
fn a_superseded_loader_changes_nothing() {
    let session = Session::default();
    let old = loaded(&session, "old");
    let current = loaded(&session, "new");

    assert!(!session.mark_fresh(old, None));
    assert!(!session.set_index_key(old, None));
    assert!(!session.set_package_fingerprint(old, Some("old")));
    assert!(!session.select_home_user(old, "alice".into()));
    assert_eq!(session.next_home_epoch(old), None);

    let state = session.snapshot();
    assert_eq!(state.fresh.as_deref(), Some("fingerprint of new"));
    assert_eq!(state.index_key.as_deref(), Some("index of new"));
    assert_eq!(state.package_fingerprint, None);
    assert_eq!(state.home_user, None);
    assert_eq!(session.next_home_epoch(current), Some(HomeEpoch::from(1)));
}

#[test]
fn the_session_knows_the_entry_of_every_saved_target() {
    let dir = tempfile::tempdir().unwrap();
    let hub = Arc::new(Hub::default());
    let config = SavedConfig::new(
        Arc::clone(&hub),
        Config::default(),
        Overrides::default(),
        SaveTo::File(dir.path().join("config.toml")),
    );

    let nix = |flake: &str, output: Option<&str>| Nix {
        flake_path: flake.to_owned(),
        host: None,
        kind: None,
        managed_path: output.map(str::to_owned),
    };

    config.update(|config| {
        config.targets.set_active_nix(nix("/srv/alpha", None));
        config
            .targets
            .add("beta", nix("/srv/alpha", Some("/srv/alpha/modules/")))
            .unwrap();
        config
            .targets
            .add("gamma", nix("github:owner/repo", None))
            .unwrap();
    });

    assert_eq!(
        hub.session().saved_entries(),
        [
            PathBuf::from("/srv/alpha/drakeflake.nix"),
            PathBuf::from("/srv/alpha/modules/default.nix")
        ]
    );
}
