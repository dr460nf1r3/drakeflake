use drakeflake_exec::testing::{ScriptedRunner, success};

use super::*;

/// Recorded from `tests/fixtures/testflake`.
const HOST: &str = include_str!("../../../../tests/fixtures/inputs/host-caches.json");
/// Recorded from Nix 2.36, cut down to the lists that are read.
const LOCAL: &str = include_str!("../../../../tests/fixtures/inputs/nix-config.json");

#[test]
fn the_caches_of_a_host_come_with_their_files() {
    let (runner, exec) = ScriptedRunner::start(|_| Ok(success(HOST)));
    let target = Target {
        flake: "/flake".to_owned(),
        host: "alpha".into(),
        ..Target::default()
    };

    let found = host_caches(&Nix::new(exec), &target).unwrap();

    assert!(found.enabled);
    assert_eq!(found.substituters[0].value, "https://cache.nixos.org/");
    assert!(found.keys[0].files[0].ends_with("nixos/modules/config/nix.nix"));
    assert!(runner.calls()[0].has_arg("/flake#nixosConfigurations.\"alpha\""));
}

#[test]
fn the_settings_of_this_machine_are_read_from_nix() {
    let (_runner, exec) = ScriptedRunner::start(|_| Ok(success(LOCAL)));
    let found = local_caches(&Nix::new(exec)).unwrap();

    assert_eq!(
        found.substituters.value,
        [
            "https://cache.nixos.org/",
            "https://nix-community.cachix.org"
        ]
    );
    assert_eq!(found.keys.value.len(), 1);
}
