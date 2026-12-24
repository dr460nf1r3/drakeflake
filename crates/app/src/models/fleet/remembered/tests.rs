use drakeflake_config::{BuildOnTarget as Saved, DeployGoal, NodeDeploy};

use super::super::tests::{node, saved_model};
use super::*;
use crate::hub::fleet::{FleetMsg, FleetNodes};

fn model_of(dir: &std::path::Path, flake: &str) -> FleetModel {
    let mut model = saved_model(dir);
    let mut beta = node("beta", Some("192.0.2.12"), &[]);
    beta.build_on_target = true;

    model.handle(FleetMsg::Detected);
    model.handle(FleetMsg::Ready(FleetNodes {
        nodes: vec![node("alpha", Some("192.0.2.11"), &[]), beta],
        local_host: None,
        version: "0.6.0".to_owned(),
        flake: flake.to_owned(),
    }));
    model
}

fn config(dir: &std::path::Path) -> drakeflake_config::Config {
    drakeflake_config::load_from(&dir.join("config.toml")).unwrap()
}

fn save_nodes(model: &FleetModel, nodes: &[(&str, NodeDeploy)]) {
    model.config.update(|config| {
        config.fleet.deploy.nodes.insert(
            "/flake".to_owned(),
            nodes
                .iter()
                .map(|(name, options)| ((*name).to_owned(), options.clone()))
                .collect(),
        );
    });
}

fn options_of(plan: &Value, node: &str) -> Value {
    plan["node_options"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["name"] == node)
        .unwrap()
        .clone()
}

/// QML sends numbers as floats, also inside the options of one node.
#[test]
fn a_node_option_changed_in_the_sheet_makes_its_own_run() {
    let dir = tempfile::tempdir().unwrap();
    let model = model_of(dir.path(), "/flake");

    let plan = model.deploy_plan(
        json!([]),
        json!({ "parallel": 10.0_f64, "goal": "switch" }),
        json!({ "alpha": { "build_on_target": "never", "goal": "boot" } }),
    );

    assert_eq!(plan["error"], "");
    assert_eq!(plan["runs"], 2_i32);
    assert_eq!(
        plan["command"],
        "colmena --color never apply --verbose --no-build-on-target --on alpha boot\n\
         colmena --color never apply --verbose --on beta switch"
    );
    assert_eq!(options_of(&plan, "alpha")["own"], true);
    assert_eq!(options_of(&plan, "alpha")["options"]["goal"], "boot");
    assert_eq!(options_of(&plan, "beta")["own"], false);
    assert_eq!(options_of(&plan, "beta")["hive"], true);
}

#[test]
fn saved_options_come_back_for_the_same_flake_only() {
    let dir = tempfile::tempdir().unwrap();
    let model = model_of(dir.path(), "/home/user/my flake");

    let saved = model.remember_deploy(
        json!([]),
        json!({ "parallel": 3.0_f64 }),
        json!({ "alpha": { "upload_keys": false } }),
    );

    assert_eq!(saved, "");

    let written = config(dir.path());
    assert_eq!(
        written.fleet.deploy.nodes["/home/user/my flake"]["alpha"],
        NodeDeploy {
            upload_keys: Some(false),
            ..NodeDeploy::default()
        }
    );
    assert!(!written.fleet.deploy.nodes["/home/user/my flake"].contains_key("beta"));
    assert_eq!(
        written.fleet.deploy.flakes["/home/user/my flake"].parallel,
        Some(3)
    );

    let reopened = model.deploy_plan(json!([]), model.deploy_defaults(), json!({}));
    assert_eq!(model.deploy_defaults()["parallel"], 3_i32);
    assert_eq!(
        options_of(&reopened, "alpha")["options"]["upload_keys"],
        false
    );

    let other = model_of(dir.path(), "/srv/other");
    let elsewhere = other.deploy_plan(json!([]), other.deploy_defaults(), json!({}));
    assert_eq!(other.deploy_defaults()["parallel"], 10_i32);
    assert_eq!(
        options_of(&elsewhere, "alpha")["options"]["upload_keys"],
        true
    );
}

/// A remembered switch or reboot would restart services now.
#[test]
fn a_deploy_for_the_next_boot_takes_no_remembered_activation_and_is_not_remembered() {
    let dir = tempfile::tempdir().unwrap();
    let model = model_of(dir.path(), "/flake");
    save_nodes(
        &model,
        &[(
            "alpha",
            NodeDeploy {
                goal: Some(DeployGoal::Switch),
                reboot: Some(true),
                gzip: Some(false),
                ..NodeDeploy::default()
            },
        )],
    );

    let before = config(dir.path());
    let options = json!({ "goal": "boot", "reboot": false, "next_boot": true });
    let plan = model.deploy_plan(json!([]), options.clone(), json!({}));

    assert_eq!(plan["error"], "");
    assert_eq!(options_of(&plan, "alpha")["options"]["goal"], "boot");
    assert_eq!(options_of(&plan, "alpha")["options"]["reboot"], false);
    assert_eq!(options_of(&plan, "alpha")["options"]["gzip"], false);

    assert_eq!(model.remember_deploy(json!([]), options, json!({})), "");
    assert_eq!(config(dir.path()), before);
}

#[test]
fn a_reset_node_loses_its_entry_and_other_nodes_keep_theirs() {
    let dir = tempfile::tempdir().unwrap();
    let model = model_of(dir.path(), "/flake");

    save_nodes(
        &model,
        &[
            (
                "alpha",
                NodeDeploy {
                    goal: Some(DeployGoal::Boot),
                    ..NodeDeploy::default()
                },
            ),
            (
                "gone",
                NodeDeploy {
                    build_on_target: Some(Saved::Never),
                    ..NodeDeploy::default()
                },
            ),
        ],
    );

    let before = model.deploy_plan(json!(["alpha"]), json!({}), json!({}));
    assert_eq!(options_of(&before, "alpha")["options"]["goal"], "boot");

    assert_eq!(
        model.remember_deploy(json!(["alpha"]), json!({}), json!({ "alpha": null })),
        ""
    );

    let nodes = &config(dir.path()).fleet.deploy.nodes["/flake"];
    assert!(!nodes.contains_key("alpha"));
    assert!(nodes.contains_key("gone"));
}

/// The sheet sends every option it sets for a node, so a remembered one it leaves out is gone.
#[test]
fn options_edited_in_the_sheet_replace_the_remembered_ones() {
    let dir = tempfile::tempdir().unwrap();
    let model = model_of(dir.path(), "/flake");
    let boot = NodeDeploy {
        goal: Some(DeployGoal::Boot),
        ..NodeDeploy::default()
    };

    save_nodes(&model, &[("alpha", boot)]);

    let plan = model.deploy_plan(
        json!(["alpha"]),
        json!({}),
        json!({ "alpha": { "gzip": false } }),
    );

    let alpha = options_of(&plan, "alpha");

    assert_eq!(alpha["options"]["goal"], "switch");
    assert_eq!(alpha["changed"], json!({ "gzip": false }));
}

#[test]
fn the_remembered_maps_stay_out_of_the_defaults_and_survive_saving_them() {
    let dir = tempfile::tempdir().unwrap();
    let mut model = model_of(dir.path(), "/flake");

    model.remember_deploy(
        json!([]),
        json!({ "impure": true }),
        json!({ "beta": { "gzip": false } }),
    );

    assert!(model.settings()["deploy"].get("nodes").is_none());
    assert!(model.settings()["deploy"].get("flakes").is_none());
    assert_eq!(
        model.set_deploy_defaults(json!({ "parallel": 4.0_f64 })),
        ""
    );

    let deploy = config(dir.path()).fleet.deploy;
    assert_eq!(deploy.parallel, 4);
    assert_eq!(deploy.flakes["/flake"].impure, Some(true));
    assert_eq!(deploy.nodes["/flake"]["beta"].gzip, Some(false));
}

#[test]
fn a_bad_node_option_refuses_the_plan_and_saves_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let model = model_of(dir.path(), "/flake");

    let nodes = json!({ "alpha": { "goal": "reboot" } });
    let plan = model.deploy_plan(json!([]), json!({}), nodes.clone());

    assert_ne!(plan["error"], "");
    assert_eq!(plan["command"], "");
    assert_ne!(model.remember_deploy(json!([]), json!({}), nodes), "");
    assert!(!dir.path().join("config.toml").exists());
}

/// The reboot acts on one node, so it is remembered for that node of that flake only.
#[test]
fn a_reboot_is_remembered_per_flake_and_node() {
    let dir = tempfile::tempdir().unwrap();
    let mut first = model_of(dir.path(), "/home/user/my flake");

    let saved = first.remember_deploy(
        json!([]),
        json!({ "goal": "switch" }),
        json!({ "alpha": { "goal": "boot", "reboot": true } }),
    );

    assert_eq!(saved, "");

    let stored = &config(dir.path()).fleet.deploy.nodes["/home/user/my flake"]["alpha"];
    assert_eq!(stored.reboot, Some(true));

    let plan = first.deploy_plan(json!([]), json!({ "goal": "switch" }), json!({}));
    assert_eq!(
        plan["command"],
        "colmena --color never apply --verbose --reboot --on alpha boot\n\
         colmena --color never apply --verbose --on beta switch"
    );

    first.handle(FleetMsg::Ready(FleetNodes {
        nodes: vec![node("alpha", Some("192.0.2.11"), &[])],
        local_host: None,
        version: "0.6.0".to_owned(),
        flake: "/srv/other".to_owned(),
    }));
    let elsewhere = first.deploy_plan(json!([]), json!({ "goal": "switch" }), json!({}));
    assert_eq!(options_of(&elsewhere, "alpha")["options"]["reboot"], false);
    assert_eq!(elsewhere["runs"], 1_i32);
}
