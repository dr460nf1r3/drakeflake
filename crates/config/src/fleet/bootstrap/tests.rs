use std::collections::BTreeMap;

use super::*;
use crate::{Config, ProgramSource};

/// Two flakes with a node of the same name must never share its bootstrap options.
fn two_flakes() -> Config {
    let mut config = Config::default();
    let bootstrap = &mut config.fleet.bootstrap;

    bootstrap.nodes.insert(
        "/home/user/my flake".to_owned(),
        BTreeMap::from([(
            "alpha".to_owned(),
            NodeBootstrap {
                hardware_config: Some(HardwareConfig::NixosFacter),
                hardware_path: Some("/home/user/my flake/hosts/alpha/facter.json".to_owned()),
                ..NodeBootstrap::default()
            },
        )]),
    );
    bootstrap.nodes.insert(
        "/srv/other".to_owned(),
        BTreeMap::from([(
            "alpha".to_owned(),
            NodeBootstrap {
                phases: Some(vec![BootstrapPhase::Kexec, BootstrapPhase::Install]),
                build_on: Some(BootstrapBuildOn::Remote),
                copy_host_keys: Some(false),
                ..NodeBootstrap::default()
            },
        )]),
    );
    config.fleet.nixos_anywhere_source = ProgramSource::FlakeInput;
    config
}

#[test]
fn the_bootstrap_options_of_two_flakes_survive_saving_apart() {
    let config = two_flakes();
    let text = toml::to_string(&config).unwrap();
    let read = toml::from_str::<Config>(&text).unwrap();
    let nodes = &read.fleet.bootstrap.nodes;

    assert!(
        text.contains("[fleet.bootstrap.nodes.\"/home/user/my flake\".alpha]"),
        "{text}"
    );
    assert_eq!(read, config);
    assert_eq!(
        nodes["/home/user/my flake"]["alpha"].hardware_config,
        Some(HardwareConfig::NixosFacter)
    );
    assert_eq!(nodes["/srv/other"]["alpha"].hardware_config, None);
    assert_eq!(
        nodes["/home/user/my flake"]["alpha"].build_on, None,
        "the build place of one flake reached the same node of another"
    );
    assert_eq!(nodes["/srv/other"]["alpha"].copy_host_keys, Some(false));
    assert_eq!(read.fleet.nixos_anywhere_source, ProgramSource::FlakeInput);
}

#[test]
fn the_defaults_are_all_phases_and_path() {
    let fleet = crate::Fleet::default();
    let text = toml::to_string(&Config::default()).unwrap();

    assert_eq!(fleet.bootstrap.phases.len(), 4);
    assert!(fleet.bootstrap.copy_host_keys);
    assert_eq!(fleet.nixos_anywhere_source, ProgramSource::Path);
    assert!(text.contains("[fleet.bootstrap]"), "{text}");
    assert!(!text.contains("bootstrap.nodes"), "{text}");
}

#[test]
fn unknown_bootstrap_fields_and_words_are_rejected_on_load() {
    for text in [
        "[fleet.bootstrap]\nwipe = true\n",
        "[fleet.bootstrap]\nphases = [\"format\"]\n",
        "[fleet.bootstrap.nodes.\"/f\".alpha]\nextra_files = \"/tmp\"\n",
        "[fleet]\nnixos_anywhere_source = \"nix\"\n",
    ] {
        toml::from_str::<Config>(text).unwrap_err();
    }
}
