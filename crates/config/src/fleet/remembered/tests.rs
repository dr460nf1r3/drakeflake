use std::collections::BTreeMap;

use super::*;
use crate::Config;

fn node(goal: DeployGoal, place: BuildOnTarget) -> NodeDeploy {
    NodeDeploy {
        goal: Some(goal),
        build_on_target: Some(place),
        ..NodeDeploy::default()
    }
}

/// Two flakes with a node of the same name must never share its options.
fn two_flakes() -> Config {
    let mut config = Config::default();
    let deploy = &mut config.fleet.deploy;

    deploy.nodes.insert(
        "/home/user/my flake".to_owned(),
        BTreeMap::from([(
            "alpha".to_owned(),
            node(DeployGoal::Boot, BuildOnTarget::Never),
        )]),
    );
    deploy.nodes.insert(
        "/srv/other".to_owned(),
        BTreeMap::from([(
            "alpha".to_owned(),
            NodeDeploy {
                upload_keys: Some(false),
                reboot: Some(true),
                ..node(DeployGoal::Test, BuildOnTarget::Always)
            },
        )]),
    );
    deploy.flakes.insert(
        "/srv/other".to_owned(),
        FlakeDeploy {
            parallel: Some(2),
            nix_options: Some(vec![DeployNixOption {
                name: "cores".to_owned(),
                value: "2".to_owned(),
            }]),
            ..FlakeDeploy::default()
        },
    );
    deploy.nix_options.push(DeployNixOption {
        name: "max-jobs".to_owned(),
        value: "4".to_owned(),
    });
    config
}

#[test]
fn the_options_of_two_flakes_survive_saving_apart() {
    let config = two_flakes();
    let text = toml::to_string(&config).unwrap();
    let read = toml::from_str::<Config>(&text).unwrap();

    assert!(
        text.contains("[fleet.deploy.nodes.\"/home/user/my flake\".alpha]"),
        "{text}"
    );
    assert_eq!(read, config);
    assert_eq!(
        read.fleet.deploy.nodes["/home/user/my flake"]["alpha"].goal,
        Some(DeployGoal::Boot)
    );
    assert_eq!(
        read.fleet.deploy.nodes["/srv/other"]["alpha"].goal,
        Some(DeployGoal::Test)
    );
    assert_eq!(
        read.fleet.deploy.nodes["/srv/other"]["alpha"].reboot,
        Some(true)
    );
    assert_eq!(
        read.fleet.deploy.nodes["/home/user/my flake"]["alpha"].reboot, None,
        "the reboot of one flake reached the same node of another"
    );
    assert!(!read.fleet.deploy.flakes.contains_key("/home/user/my flake"));
}

#[test]
fn unset_fields_are_not_written() {
    let text = toml::to_string(&Config::default()).unwrap();
    let flake = toml::to_string(&FlakeDeploy {
        impure: Some(true),
        ..FlakeDeploy::default()
    })
    .unwrap();

    assert!(
        !text.contains("nodes") && !text.contains("flakes"),
        "{text}"
    );
    assert_eq!(flake.trim(), "impure = true");
}

#[test]
fn unknown_fields_and_words_are_rejected_on_load() {
    for text in [
        "[fleet.deploy.nodes.\"/f\".alpha]\nparallel = 2\n",
        "[fleet.deploy.nodes.\"/f\".alpha]\nbuild_on_target = \"sometimes\"\n",
        "[fleet.deploy.flakes.\"/f\"]\nverbose = true\n",
    ] {
        toml::from_str::<Config>(text).unwrap_err();
    }
}

#[test]
fn a_node_without_an_option_is_empty() {
    assert!(NodeDeploy::default().is_empty());
    assert!(!node(DeployGoal::Boot, BuildOnTarget::Hive).is_empty());
    assert!(
        !NodeDeploy {
            reboot: Some(false),
            ..NodeDeploy::default()
        }
        .is_empty()
    );
}
