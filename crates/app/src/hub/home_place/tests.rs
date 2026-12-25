use std::sync::Arc;

use drakeflake_exec::testing::{Call, ScriptedRunner, failure, success};
use serde_json::json;

use super::*;
use crate::hub::Hub;
use crate::hub::test_support::hub_with;

fn home(dir: &std::path::Path) -> Target {
    Target {
        flake: dir.to_string_lossy().into_owned(),
        host: "alice@alpha".into(),
        kind: SystemKind::Home,
    }
}

fn of_another_user(call: &Call) -> bool {
    call.args
        .iter()
        .any(|arg| arg.to_string_lossy().contains("username"))
}

fn found(hub: &Hub, nix: &Nix, target: &Target, cache_use: CacheUse) -> HomePlace {
    find(hub.services(), nix, target, cache_use)
}

/// A home of someone else in a folder that git does not know.
fn elsewhere() -> (Arc<ScriptedRunner>, Nix) {
    let owner = json!({ "user": "nobody-here", "folder": "/x", "platform": "none" }).to_string();
    let (runner, exec) = ScriptedRunner::start(move |call| {
        Ok(if of_another_user(call) {
            success(&owner)
        } else {
            failure("not a git repository")
        })
    });

    (runner, Nix::new(exec))
}

fn times_asked(runner: &ScriptedRunner) -> usize {
    runner
        .calls()
        .iter()
        .filter(|call| of_another_user(call))
        .count()
}

#[test]
fn the_home_of_another_user_is_elsewhere_and_asked_for_once() {
    let dir = tempfile::tempdir().unwrap();
    let target = home(dir.path());
    let hub = hub_with(Some(target.clone()));
    let (runner, nix) = elsewhere();

    for cache_use in [CacheUse::Rebuild, CacheUse::Reuse] {
        assert_eq!(found(&hub, &nix, &target, cache_use), HomePlace::Elsewhere);
    }

    assert_eq!(times_asked(&runner), 1);
    assert!(!is_mine(&nix, &target));
}

#[test]
fn a_home_that_was_edited_is_asked_for_its_owner_again() {
    let dir = tempfile::tempdir().unwrap();
    let target = home(dir.path());
    let hub = hub_with(Some(target.clone()));
    let (runner, nix) = elsewhere();

    for text in ["{ }", "{ }", "{ home.username = \"nobody-here\"; }"] {
        std::fs::write(dir.path().join("home.nix"), text).unwrap();
        found(&hub, &nix, &target, CacheUse::Reuse);
    }

    assert_eq!(times_asked(&runner), 2);
}

#[test]
fn a_system_and_a_home_that_does_not_evaluate_stay_usable() {
    let dir = tempfile::tempdir().unwrap();
    let hub = hub_with(None);
    let (runner, exec) = ScriptedRunner::start(|_| Ok(failure("error: broken")));

    let nix = Nix::new(exec);
    let system = Target {
        kind: SystemKind::NixOs,
        ..home(dir.path())
    };

    assert_eq!(found(&hub, &nix, &system, CacheUse::Reuse), HomePlace::Here);
    assert!(runner.calls().is_empty());

    let broken = home(dir.path());
    assert_eq!(found(&hub, &nix, &broken, CacheUse::Reuse), HomePlace::Here);
    assert!(!is_mine(&nix, &broken), "nothing is compared with a guess");
}
