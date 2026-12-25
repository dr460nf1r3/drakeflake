use drakeflake_config::{DeployGoal, FleetDeploy};
use drakeflake_fleet::DeployOptions;
use serde_json::{Value, json};

use super::super::tests::{node, saved_model};

#[test]
fn the_saved_defaults_have_the_shape_of_the_deploy_options() {
    let saved = serde_json::to_value(FleetDeploy::default()).unwrap();
    let deployed = serde_json::to_value(DeployOptions::default()).unwrap();

    assert_eq!(saved, deployed);
}

#[test]
fn every_option_word_reads_back_on_both_sides() {
    let words = [
        (
            "goal",
            [
                "build",
                "push",
                "switch",
                "boot",
                "test",
                "dry_activate",
                "upload_keys",
            ]
            .as_slice(),
        ),
        ("build_on_target", ["hive", "always", "never"].as_slice()),
        ("evaluator", ["chunked", "streaming"].as_slice()),
    ];

    for (key, values) in words {
        for value in values {
            let options = json!({ key: value });
            let saved = serde_json::to_value(
                serde_json::from_value::<FleetDeploy>(options.clone()).unwrap(),
            )
            .unwrap();

            let deployed =
                serde_json::to_value(serde_json::from_value::<DeployOptions>(options).unwrap())
                    .unwrap();

            assert_eq!(saved, deployed, "{key} = {value}");
            assert_eq!(saved[key], Value::from(*value));
        }
    }
}

#[test]
fn deploy_defaults_are_saved_and_shown() {
    let dir = tempfile::tempdir().unwrap();
    let mut model = saved_model(dir.path());

    assert_eq!(model.settings()["deploy"]["goal"], "switch");

    let options = json!({
        "goal": "boot",
        "parallel": 2_u32,
        "nix_options": [{ "name": "max-jobs", "value": "4" }],
    });

    assert_eq!(model.set_deploy_defaults(options), "");

    let written = drakeflake_config::load_from(&dir.path().join("config.toml")).unwrap();
    assert_eq!(written.fleet.deploy.goal, DeployGoal::Boot);
    assert_eq!(written.fleet.deploy.parallel, 2);
    assert_eq!(
        model.settings()["deploy"]["nix_options"][0]["name"],
        "max-jobs"
    );
}

#[test]
fn a_nix_option_that_reads_as_a_flag_is_not_saved() {
    let dir = tempfile::tempdir().unwrap();
    let mut model = saved_model(dir.path());

    let refusal = model.set_deploy_defaults(json!({
        "nix_options": [{ "name": "--option", "value": "x" }],
    }));

    assert!(
        refusal.starts_with("These deploy options cannot be used"),
        "{refusal}"
    );
    assert_eq!(model.settings()["deploy"]["nix_options"], json!([]));

    let unknown = model.set_deploy_defaults(json!({ "verbose": true }));
    assert!(unknown.contains("verbose"), "{unknown}");
}

#[test]
fn defaults_from_qml_with_float_numbers_are_saved() {
    let dir = tempfile::tempdir().unwrap();
    let mut model = saved_model(dir.path());

    assert_eq!(
        model.set_deploy_defaults(json!({ "parallel": 3.0_f64 })),
        ""
    );
    assert_eq!(model.settings()["deploy"]["parallel"], 3_i32);
    assert_ne!(
        model.set_deploy_defaults(json!({ "parallel": 2.5_f64 })),
        ""
    );
}

fn hive_model(dir: &std::path::Path, flake: &str) -> super::super::FleetModel {
    let mut model = saved_model(dir);

    model.handle(crate::hub::fleet::FleetMsg::Detected);
    model.handle(crate::hub::fleet::FleetMsg::Ready(
        crate::hub::fleet::FleetNodes {
            nodes: vec![node("alpha", Some("192.0.2.11"), &[])],
            local_host: None,
            version: "0.6.0".to_owned(),
            flake: flake.to_owned(),
        },
    ));
    model
}

#[test]
fn tray_checks_are_saved_for_the_loaded_hive_only() {
    let dir = tempfile::tempdir().unwrap();
    let mut model = hive_model(dir.path(), "/home/user/my flake");

    assert_eq!(model.settings()["flake"], "/home/user/my flake");
    assert_eq!(model.settings()["tray_checks"], json!([]));

    assert_eq!(
        model.set_tray_checks("/srv/other".to_owned(), true),
        "Only the loaded hive can be checked by the tray."
    );
    assert_eq!(
        model.set_tray_checks("/home/user/my flake".to_owned(), true),
        ""
    );

    let written = drakeflake_config::load_from(&dir.path().join("config.toml")).unwrap();

    assert_eq!(
        written.fleet.tray_checks.iter().collect::<Vec<_>>(),
        ["/home/user/my flake"]
    );
    assert_eq!(
        model.settings()["tray_checks"],
        json!(["/home/user/my flake"])
    );
}

#[test]
fn another_flake_keeps_its_tray_checks_and_can_drop_them() {
    let dir = tempfile::tempdir().unwrap();
    let mut second = hive_model(dir.path(), "/srv/other");

    second
        .config
        .update(|config| _ = config.fleet.tray_checks.insert("/srv/infra".to_owned()));

    assert_eq!(second.set_tray_checks("/srv/other".to_owned(), true), "");
    assert_eq!(
        second.settings()["tray_checks"],
        json!(["/srv/infra", "/srv/other"])
    );

    assert_eq!(second.set_tray_checks("/srv/infra".to_owned(), false), "");
    assert_eq!(second.settings()["tray_checks"], json!(["/srv/other"]));
}

#[test]
fn without_a_hive_nothing_is_added() {
    let dir = tempfile::tempdir().unwrap();
    let mut model = saved_model(dir.path());

    assert_ne!(model.set_tray_checks(String::new(), true), "");
    assert_eq!(model.settings()["tray_checks"], json!([]));
}

#[test]
fn the_rules_answer_a_form_with_the_words_of_the_options() {
    let model = super::super::FleetModel::default();
    let test = json!({ "goal": "test", "parallel": 4.0_f64, "nix_options": [] });

    assert_eq!(
        model.deploy_rules(test.clone(), json!({ "reboot": true })),
        json!({ "implied": { "goal": "boot" }, "keys_only": false })
    );
    assert_eq!(
        model.deploy_rules(json!({ "reboot": true }), json!({ "goal": "upload_keys" })),
        json!({ "implied": { "reboot": false }, "keys_only": true })
    );
    assert_eq!(
        model.deploy_rules(test, json!({ "parallel": 2.0_f64 })),
        json!({ "implied": {}, "keys_only": false })
    );
    assert_eq!(
        model.deploy_rules(json!({ "goal": "upload_keys" }), json!({}))["keys_only"],
        true
    );
}
