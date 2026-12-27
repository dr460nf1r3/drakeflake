use std::path::{Path, PathBuf};

use drakeflake_fleet::Node;
use serde_json::json;

use super::super::tests::{node, saved_model};
use super::*;
use crate::hub::Outcome;
use crate::hub::fleet::{BootstrapEnd, FleetMsg, FleetNodes, Reload};

const FLAKE: &str = "/home/user/my flake";

fn installable(name: &str, host: &str) -> Node {
    Node {
        target_port: Some(2222),
        disks: vec!["/dev/vda".to_owned()],
        ..node(name, Some(host), &[])
    }
}

fn ready_in(model: &mut FleetModel, flake: &str) {
    model.handle(FleetMsg::Detected);
    model.handle(FleetMsg::Ready(FleetNodes {
        nodes: vec![
            installable("alpha", "192.0.2.11"),
            installable("delta", "192.0.2.14"),
        ],
        local_host: Some("delta".to_owned()),
        version: "0.6.0".to_owned(),
        flake: flake.to_owned(),
    }));
}

fn model_in(dir: &Path, flake: &str) -> FleetModel {
    let mut model = saved_model(dir);
    ready_in(&mut model, flake);
    model
}

fn config(dir: &Path) -> drakeflake_config::Config {
    drakeflake_config::load_from(&dir.join("config.toml")).unwrap()
}

/// The sheet as QML sends it. QML numbers arrive as floats.
fn sheet(node: &str, options: Value, run: Value) -> Value {
    json!({
        "node": node,
        "target": { "host": "192.0.2.11", "user": "root", "port": 2222.0 },
        "options": options,
        "run": run,
    })
}

#[test]
fn the_sheet_opens_with_the_hive_target_and_the_disks() {
    let dir = tempfile::tempdir().unwrap();
    let model = model_in(dir.path(), FLAKE);

    let opened = model.bootstrap_sheet("alpha".to_owned());

    assert_eq!(opened["host"], "192.0.2.11");
    assert_eq!(opened["user"], "root");
    assert_eq!(opened["port"], 2222_i32);
    assert_eq!(opened["disks"], json!(["/dev/vda"]));
    assert_eq!(opened["this_machine"], false);
    assert_eq!(opened["flake"], FLAKE);
    assert_eq!(opened["options"]["copy_host_keys"], true);
    assert_eq!(opened["hardware_path"], "");
    assert_eq!(model.bootstrap_sheet("omega".to_owned()), json!({}));
}

#[test]
fn the_plan_shows_the_argv_of_the_options_and_a_float_port() {
    let dir = tempfile::tempdir().unwrap();
    let model = model_in(dir.path(), FLAKE);
    let options = json!({ "debug": true, "build_on": "remote", "phases": ["install", "kexec"] });
    let run = json!({ "hardware_path": format!("{FLAKE}/hosts/alpha/facter.json") });

    let plain = model.bootstrap_plan(sheet("alpha", json!({}), json!({})));
    let changed = model.bootstrap_plan(sheet("alpha", options, run));

    assert_eq!(plain["error"], "");
    assert_eq!(plain["wipes"], true);
    assert_eq!(
        plain["command"],
        "nixos-anywhere --copy-host-keys --flake '.#alpha' --target-host root@192.0.2.11 --ssh-port 2222"
    );
    assert_eq!(changed["wipes"], false);
    assert_eq!(
        changed["command"],
        "nixos-anywhere --phases kexec,install --build-on remote --copy-host-keys --debug --flake '.#alpha' --target-host root@192.0.2.11 --ssh-port 2222"
    );
}

#[test]
fn the_install_waits_for_the_typed_node_name() {
    let dir = tempfile::tempdir().unwrap();
    let mut model = model_in(dir.path(), FLAKE);

    for typed in ["", "alph", "Alpha", "alpha "] {
        let refused = model.bootstrap_node(sheet("alpha", json!({}), json!({})), typed.to_owned());

        assert_eq!(refused, "Type alpha to confirm.", "{typed:?}");
    }

    assert_eq!(model.bootstrap()["running"], false);
    assert!(!dir.path().join("config.toml").exists());
}

#[test]
fn this_machine_is_never_installed() {
    let dir = tempfile::tempdir().unwrap();
    let mut model = model_in(dir.path(), FLAKE);

    let plan = model.bootstrap_plan(sheet("delta", json!({}), json!({})));
    let refused = model.bootstrap_node(sheet("delta", json!({}), json!({})), "delta".to_owned());

    assert_eq!(
        model.bootstrap_sheet("delta".to_owned())["this_machine"],
        true
    );
    assert!(plan["error"].as_str().unwrap().contains("is this machine"));
    assert_eq!(plan["command"], "");
    assert!(refused.contains("is this machine"), "{refused}");
    assert_eq!(model.bootstrap()["running"], false);
}

#[test]
fn a_hardware_config_outside_the_flake_has_no_command() {
    let dir = tempfile::tempdir().unwrap();
    let model = model_in(dir.path(), FLAKE);
    let options = json!({ "hardware_config": "nixos_facter" });

    for path in ["/srv/other/facter.json", "hosts/facter.json", ""] {
        let plan = model.bootstrap_plan(sheet(
            "alpha",
            options.clone(),
            json!({ "hardware_path": path }),
        ));

        assert_ne!(plan["error"], "", "{path}");
        assert_eq!(plan["command"], "", "{path}");
    }
}

#[test]
fn a_bad_target_or_option_is_refused_and_saves_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let model = model_in(dir.path(), FLAKE);
    let mut bad_host = sheet("alpha", json!({}), json!({}));
    bad_host["target"]["host"] = json!("-oProxyCommand=x");

    assert_ne!(model.bootstrap_plan(bad_host)["error"], "");

    for refused in [
        sheet("alpha", json!({ "wipe": true }), json!({})),
        sheet(
            "alpha",
            json!({ "hardware_config": "nixos_facter" }),
            json!({ "hardware_path": "/srv/other/facter.json" }),
        ),
        sheet("missing", json!({ "debug": true }), json!({})),
    ] {
        assert_ne!(model.bootstrap_plan(refused.clone())["error"], "");
        assert_ne!(model.remember_bootstrap(refused), "");
    }

    assert!(!dir.path().join("config.toml").exists());
}

/// The sheet is closed long before the target is complete.
#[test]
fn options_are_remembered_with_an_unfinished_target_or_key_path() {
    let dir = tempfile::tempdir().unwrap();
    let model = model_in(dir.path(), FLAKE);
    let mut unfinished = sheet(
        "alpha",
        json!({ "debug": true }),
        json!({ "extra_files": "relative" }),
    );

    unfinished["target"]["host"] = json!("");

    assert_ne!(model.bootstrap_plan(unfinished.clone())["error"], "");
    assert_eq!(model.remember_bootstrap(unfinished), "");

    let stored = &config(dir.path()).fleet.bootstrap.nodes[FLAKE]["alpha"];
    assert_eq!(stored.debug, Some(true));
}

/// The owner keeps more than one flake, so options are saved per flake folder and node.
#[test]
fn options_are_remembered_per_flake_and_node() {
    let dir = tempfile::tempdir().unwrap();
    let mut model = model_in(dir.path(), FLAKE);
    let hardware = format!("{FLAKE}/hosts/alpha/facter.json");
    let options = json!({ "debug": true, "hardware_config": "nixos_facter" });

    let saved = model.remember_bootstrap(sheet(
        "alpha",
        options,
        json!({ "hardware_path": hardware, "extra_files": "/srv/keys" }),
    ));

    assert_eq!(saved, "");
    let stored = &config(dir.path()).fleet.bootstrap.nodes[FLAKE]["alpha"];
    assert_eq!(stored.debug, Some(true));
    assert_eq!(stored.copy_host_keys, None);
    assert_eq!(stored.hardware_path.as_deref(), Some(hardware.as_str()));

    let again = model.bootstrap_sheet("alpha".to_owned());
    assert_eq!(again["options"]["debug"], true);
    assert_eq!(again["options"]["hardware_config"], "nixos_facter");
    assert_eq!(again["hardware_path"], hardware.as_str());
    assert!(again["options"].get("hardware_path").is_none());

    ready_in(&mut model, "/srv/other");
    let elsewhere = model.bootstrap_sheet("alpha".to_owned());
    assert_eq!(elsewhere["options"]["debug"], false);
    assert_eq!(elsewhere["hardware_path"], "");

    ready_in(&mut model, FLAKE);
    assert_eq!(
        model.bootstrap_sheet("alpha".to_owned())["options"]["debug"],
        true
    );
}

#[test]
fn options_back_at_the_defaults_lose_their_entry() {
    let dir = tempfile::tempdir().unwrap();
    let model = model_in(dir.path(), FLAKE);
    model.remember_bootstrap(sheet("alpha", json!({ "show_trace": true }), json!({})));

    let saved = model.remember_bootstrap(sheet("alpha", json!({ "show_trace": false }), json!({})));

    assert_eq!(saved, "");
    assert!(config(dir.path()).fleet.bootstrap.nodes.is_empty());
}

#[test]
fn defaults_are_saved_and_the_remembered_nodes_survive() {
    let dir = tempfile::tempdir().unwrap();
    let mut model = model_in(dir.path(), FLAKE);
    model.remember_bootstrap(sheet("alpha", json!({ "debug": true }), json!({})));

    assert_eq!(
        model.set_bootstrap_defaults(json!({ "print_build_logs": true })),
        ""
    );
    assert_ne!(model.set_bootstrap_defaults(json!({ "wipe": true })), "");

    let settings = model.settings();
    assert_eq!(settings["bootstrap"]["print_build_logs"], true);
    assert!(settings["bootstrap"].get("nodes").is_none());

    let bootstrap = config(dir.path()).fleet.bootstrap;
    assert!(bootstrap.print_build_logs);
    assert_eq!(bootstrap.nodes[FLAKE]["alpha"].debug, Some(true));
}

#[test]
fn the_nixos_anywhere_source_takes_known_words_only() {
    let dir = tempfile::tempdir().unwrap();
    let mut model = model_in(dir.path(), FLAKE);

    assert_eq!(model.settings()["nixos_anywhere_source"], "path");
    assert_eq!(
        model.set_nixos_anywhere_source("flake_input".to_owned()),
        ""
    );
    assert_ne!(model.set_nixos_anywhere_source("download".to_owned()), "");
    assert_eq!(model.settings()["nixos_anywhere_source"], "flake_input");
}

#[test]
fn a_written_hardware_config_reloads_the_flake_and_stays_shown() {
    let mut model = FleetModel::default();
    ready_in(&mut model, FLAKE);
    let hardware = PathBuf::from(format!("{FLAKE}/hosts/alpha/facter.json"));

    model.handle(FleetMsg::Bootstrapped(Bootstrapped {
        flake: FLAKE.to_owned(),
        node: "alpha".to_owned(),
        end: BootstrapEnd::Ran {
            outcome: Outcome::Succeeded,
            wiped: true,
            replaced: true,
            hardware: Some(hardware),
        },
    }));
    model.handle(FleetMsg::Reset(Reload::SameFlake));

    let shown = model.bootstrap();
    assert_eq!(shown["node"], "alpha");
    assert_eq!(shown["result"], "succeeded");
    assert_eq!(
        shown["hardware"],
        format!("{FLAKE}/hosts/alpha/facter.json")
    );
    assert_eq!(model.relay.system.take(), [SystemNote::Reload]);
}

#[test]
fn a_refused_run_reads_as_not_started_and_reloads_nothing() {
    let mut model = FleetModel::default();
    ready_in(&mut model, FLAKE);

    model.handle(FleetMsg::Bootstrapped(Bootstrapped {
        flake: FLAKE.to_owned(),
        node: "alpha".to_owned(),
        end: BootstrapEnd::NotStarted("nixos-anywhere is not installed.".to_owned()),
    }));

    assert_eq!(model.bootstrap()["result"], "not_started");
    assert_eq!(
        model.bootstrap()["detail"],
        "nixos-anywhere is not installed."
    );
    assert_eq!(model.relay.system.take(), []);
}

#[test]
fn no_install_while_the_hive_is_read_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut model = model_in(dir.path(), FLAKE);
    model.handle(FleetMsg::Reset(Reload::SameFlake));

    let refused = model.bootstrap_node(sheet("alpha", json!({}), json!({})), "alpha".to_owned());

    assert!(refused.starts_with("The hive is being read"), "{refused}");
    assert_eq!(model.bootstrap()["running"], false);
}

fn written(flake: &str) -> FleetMsg {
    FleetMsg::Bootstrapped(Bootstrapped {
        flake: flake.to_owned(),
        node: "alpha".to_owned(),
        end: BootstrapEnd::Ran {
            outcome: Outcome::Succeeded,
            wiped: true,
            replaced: true,
            hardware: Some(PathBuf::from(format!("{flake}/facter.json"))),
        },
    })
}

#[test]
fn an_install_that_ends_during_a_reload_still_reloads_the_flake() {
    let mut model = FleetModel::default();
    ready_in(&mut model, FLAKE);
    model.handle(FleetMsg::Reset(Reload::SameFlake));

    model.handle(written(FLAKE));

    assert_eq!(model.bootstrap()["result"], "succeeded");
    assert_eq!(model.relay.system.take(), [SystemNote::Reload]);
}

#[test]
fn an_install_of_another_flake_changes_nothing_here() {
    let mut model = FleetModel::default();
    ready_in(&mut model, "/srv/other");

    model.handle(written(FLAKE));

    assert_eq!(model.bootstrap()["result"], "");
    assert_eq!(model.relay.system.take(), []);
}

#[test]
fn another_flake_or_none_drops_the_last_install() {
    for reset in [FleetMsg::Reset(Reload::OtherFlake), FleetMsg::Absent] {
        let mut model = FleetModel::default();
        ready_in(&mut model, FLAKE);
        model.handle(written(FLAKE));

        model.handle(reset);

        assert_eq!(model.bootstrap()["node"], "");
        assert_eq!(model.bootstrap()["result"], "");
    }
}
