use drakeflake_flake::{Host, SystemKind};

use super::super::SystemModel;
use crate::hub::{HomePlace, LoadGeneration, TargetInfo};

#[test]
fn the_kind_of_a_listed_host_is_saved_with_its_name() {
    let mut model = SystemModel::default();
    let saved = |of: &SystemModel| of.config.read(|config| config.targets.active().nix.clone());

    let info = |hosts: Vec<Host>| TargetInfo {
        generation: LoadGeneration::default(),
        flake: "/flakes/a".to_owned(),
        host: "alice".into(),
        kind: SystemKind::Home,
        hosts,
        managed_path: None,
        home_place: HomePlace::default(),
    };

    let homes = vec![Host {
        name: "alice".into(),
        kind: SystemKind::Home,
    }];

    model.retarget(
        "/flakes/a".to_owned(),
        "alice".to_owned(),
        String::new(),
        String::new(),
    );
    model.on_target(info(Vec::new()));
    assert_eq!(saved(&model).kind, None, "a guess is not saved");

    model.on_target(info(homes));
    assert_eq!(saved(&model).kind.as_deref(), Some("home"));

    model.retarget(
        "/flakes/a".to_owned(),
        "alice".to_owned(),
        String::new(),
        "nixos".to_owned(),
    );
    assert!(!model.target_ready(), "the system of the same name loads");
    assert_eq!(saved(&model).kind.as_deref(), Some("nixos"));
}
