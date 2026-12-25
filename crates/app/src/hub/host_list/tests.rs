use drakeflake_exec::testing::{ScriptedRunner, failure, success};

use super::*;
use crate::hub::Hub;

#[test]
fn a_list_without_the_homes_is_asked_for_again() {
    let dir = tempfile::tempdir().unwrap();
    let flake = dir.path().to_string_lossy().into_owned();
    std::fs::write(dir.path().join("flake.nix"), "{ }").unwrap();

    let cached = |homes: &'static str| {
        let (_runner, exec) = ScriptedRunner::start(move |call| {
            let asks_homes = call
                .args
                .iter()
                .any(|arg| arg.to_string_lossy().ends_with("#homeConfigurations"));

            Ok(if asks_homes && homes.starts_with("error") {
                failure(homes)
            } else {
                success(homes)
            })
        });

        let hub = Hub::with_context(exec);
        hosts_of(hub.services(), &hub.nix(), &flake, CacheUse::Reuse).ok();
        hub.caches().for_flake(&flake).last_hosts().is_some()
    };

    assert!(cached("[]"));
    assert!(!cached("error: a broken home"));
}
