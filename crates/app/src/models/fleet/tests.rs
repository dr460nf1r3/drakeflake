mod recorded;

use std::rc::Rc;
use std::sync::Arc;

use drakeflake_config::{ProgramSource, StatusRefresh};
use drakeflake_fleet::{Broken, Node, Reach};
use serde_json::json;

use super::FleetModel;
use crate::hub::fleet::{FlakeRevisions, FleetMsg, FleetNodes, FleetProblem, FleetStatus, Reload};
use crate::models::config::{SaveTo, SavedConfig};
use crate::startup::Overrides;

pub(super) fn node(name: &str, host: Option<&str>, tags: &[&str]) -> Node {
    Node {
        name: name.to_owned(),
        target_host: host.map(str::to_owned),
        target_user: Some("root".to_owned()),
        tags: tags.iter().map(|tag| (*tag).to_owned()).collect(),
        system: "x86_64-linux".to_owned(),
        ..Node::default()
    }
}

pub(super) fn ready(model: &mut FleetModel) {
    model.handle(FleetMsg::Detected);
    model.handle(FleetMsg::Ready(FleetNodes {
        nodes: vec![
            node("alpha", Some("192.0.2.11"), &["web", "edge"]),
            node("gamma", None, &["web"]),
        ],
        local_host: Some("gamma".to_owned()),
        version: "0.6.0".to_owned(),
        flake: "/flake".to_owned(),
    }));
}

#[test]
fn nothing_is_available_before_a_hive_is_found() {
    let mut model = FleetModel::default();
    assert!(!model.available() && model.loading());

    model.handle(FleetMsg::Absent);
    assert!(!model.available() && !model.loading());
    assert_eq!(model.nodes(), json!([]));
}

#[test]
fn a_detected_hive_loads_until_the_nodes_arrive() {
    let mut model = FleetModel::default();

    model.handle(FleetMsg::Detected);
    assert!(model.available() && model.loading());

    ready(&mut model);
    assert!(model.available() && !model.loading());
    assert_eq!(model.version(), "0.6.0");
    assert_eq!(model.problem(), "");
}

#[test]
fn rows_carry_target_tags_and_this_machine() {
    let mut model = FleetModel::default();
    ready(&mut model);

    let nodes = model.nodes();

    assert_eq!(nodes[0]["name"], "alpha");
    assert_eq!(nodes[0]["target"], "root@192.0.2.11");
    assert_eq!(nodes[0]["tags"], json!(["web", "edge"]));
    assert_eq!(nodes[0]["this_machine"], false);
    assert_eq!(nodes[1]["target"], "");
    assert_eq!(nodes[1]["this_machine"], true);
    assert_eq!(model.tags(), json!(["edge", "web"]));
}

#[test]
fn a_problem_keeps_the_page_and_drops_the_nodes() {
    let mut model = FleetModel::default();
    ready(&mut model);

    model.handle(FleetMsg::Failed(FleetProblem::Outdated(
        "0.5.0-pre".to_owned(),
    )));

    assert!(model.available() && !model.loading());
    assert_eq!(model.problem(), "outdated");
    assert_eq!(
        model.message(),
        "DrakeFlake needs colmena 0.6.0 or newer, found 0.5.0-pre."
    );
    assert_eq!(model.nodes(), json!([]));
}

#[test]
fn a_new_load_forgets_the_previous_fleet() {
    let mut model = FleetModel::default();
    ready(&mut model);

    model.handle(FleetMsg::Reset(Reload::OtherFlake));

    assert!(!model.available() && model.loading());
    assert_eq!(model.version(), "");
    assert_eq!(model.tags(), json!([]));
}

#[test]
fn reload_needs_a_hive_that_is_not_loading() {
    let mut model = FleetModel::default();

    model.reload();
    assert!(!model.available());

    model.handle(FleetMsg::Absent);
    model.reload();
    assert!(!model.loading());

    model.handle(FleetMsg::Detected);
    model.handle(FleetMsg::Failed(FleetProblem::Missing));
    assert!(!model.loading());

    model.reload();
    assert!(model.loading());
}

#[test]
fn a_broken_node_keeps_its_row_with_the_error() {
    let mut model = FleetModel::default();
    model.handle(FleetMsg::Detected);
    model.handle(FleetMsg::Ready(FleetNodes {
        nodes: vec![
            node("alpha", Some("192.0.2.11"), &[]),
            Node {
                name: "delta".to_owned(),
                broken: Some(Broken {
                    first_line: Some("delta has no address yet".to_owned()),
                }),
                ..Node::default()
            },
        ],
        local_host: None,
        version: "0.6.0".to_owned(),
        flake: "/flake".to_owned(),
    }));

    let nodes = model.nodes();

    assert_eq!(nodes[0]["broken"], false);
    assert_eq!(nodes[0]["error"], "");
    assert_eq!(nodes[1]["broken"], true);
    assert_eq!(nodes[1]["error"], "delta has no address yet");
}

pub(super) fn status(reach: Vec<(&str, Reach)>, problem: Option<FleetProblem>) -> FleetMsg {
    FleetMsg::Status(FleetStatus {
        reach: reach
            .into_iter()
            .map(|(name, reach)| (name.to_owned(), reach))
            .collect(),
        started: std::time::Instant::now(),
        checked_at: 1_797_000_000,
        problem,
        flake: FlakeRevisions::default(),
        pending: std::collections::BTreeMap::new(),
    })
}

pub(super) fn saved_model(dir: &std::path::Path) -> FleetModel {
    let config = SavedConfig::new(
        Arc::default(),
        drakeflake_config::Config::default(),
        Overrides::default(),
        SaveTo::File(dir.join("config.toml")),
    );

    FleetModel::new(Arc::default(), Arc::default(), Rc::new(config))
}

#[test]
fn a_status_fills_the_rows_and_the_badge() {
    let mut model = FleetModel::default();
    ready(&mut model);

    model.handle(status(vec![("alpha", Reach::Offline(None))], None));

    let nodes = model.nodes();
    assert_eq!(nodes[0]["reach"], "offline");
    assert_eq!(nodes[0]["checked_at"], 1_797_000_000_i64);
    assert_eq!(nodes[1]["reach"], "unchecked");
    assert_eq!(model.attention_count(), 1_i32);
    assert!(!model.checking());
}

#[test]
fn a_failed_check_keeps_the_last_status_and_names_the_problem() {
    let mut model = FleetModel::default();
    ready(&mut model);
    model.handle(status(vec![("alpha", Reach::Offline(None))], None));

    model.handle(status(vec![], Some(FleetProblem::Missing)));

    assert_eq!(model.nodes()[0]["reach"], "offline");
    assert!(
        model
            .status_message()
            .starts_with("colmena is not installed.")
    );
}

/// A save, an install or a refresh of the same flake keeps the page and the sidebar entry.
#[test]
fn a_reload_of_the_same_flake_keeps_the_rows_until_the_hive_is_read() {
    let mut model = FleetModel::default();
    ready(&mut model);
    model.handle(status(vec![("alpha", Reach::Offline(None))], None));

    model.handle(FleetMsg::Reset(Reload::SameFlake));

    assert!(model.available() && model.loading());
    assert_eq!(model.version(), "0.6.0");
    assert_eq!(model.nodes()[0]["reach"], "offline");
    assert_eq!(model.check_all(), "");

    model.handle(FleetMsg::Detected);
    assert!(model.available() && model.loading());

    ready(&mut model);
    assert!(model.available() && !model.loading());
    assert_eq!(model.nodes()[0]["reach"], "offline");
}

#[test]
fn a_reload_that_finds_no_hive_hides_the_fleet() {
    let mut model = FleetModel::default();
    ready(&mut model);

    model.handle(FleetMsg::Reset(Reload::SameFlake));
    model.handle(FleetMsg::Absent);

    assert!(!model.available());
    assert_eq!(model.nodes(), json!([]));
}

#[test]
fn a_first_load_has_no_rows_to_keep() {
    let mut model = FleetModel::default();

    model.handle(FleetMsg::Reset(Reload::SameFlake));

    assert!(!model.available());
}

#[test]
fn a_new_load_drops_the_status() {
    let mut model = FleetModel::default();
    ready(&mut model);
    model.handle(status(vec![("alpha", Reach::Offline(None))], None));

    model.handle(FleetMsg::Reset(Reload::OtherFlake));
    ready(&mut model);

    assert_eq!(model.nodes()[0]["reach"], "unchecked");
    assert_eq!(model.attention_count(), 0_i32);
    assert!(model.check_due());
}

#[test]
fn only_nodes_with_a_host_or_this_machine_are_checkable() {
    let mut model = FleetModel::default();
    model.handle(FleetMsg::Detected);
    model.handle(FleetMsg::Ready(FleetNodes {
        nodes: vec![
            node("alpha", Some("192.0.2.11"), &[]),
            node("beta", None, &[]),
            node("gamma", None, &[]),
            Node {
                name: "delta".to_owned(),
                target_host: Some("192.0.2.14".to_owned()),
                broken: Some(Broken::default()),
                ..Node::default()
            },
        ],
        local_host: Some("gamma".to_owned()),
        version: "0.6.0".to_owned(),
        flake: "/flake".to_owned(),
    }));

    let checkable: Vec<bool> = model
        .nodes()
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["checkable"].as_bool().unwrap())
        .collect();

    assert_eq!(checkable, [true, false, true, false]);
}

#[test]
fn checks_need_a_ready_node_list() {
    let mut model = FleetModel::default();

    assert_eq!(model.check_all(), "");
    assert!(!model.checking());

    model.handle(FleetMsg::Detected);
    assert_eq!(model.check_all(), "");
    assert!(!model.checking());
}

#[test]
fn settings_are_saved_and_checked() {
    let dir = tempfile::tempdir().unwrap();
    let mut model = saved_model(dir.path());

    assert_eq!(model.settings()["status_refresh"], "app");
    assert_eq!(model.set_status_refresh("page".to_owned()), "");
    assert_eq!(model.set_colmena_source("flake_input".to_owned()), "");
    assert_eq!(model.set_fleet_number("status_minutes".to_owned(), 15), "");
    assert_eq!(model.set_fleet_number("health_timeout".to_owned(), 300), "");
    assert_eq!(
        model.set_fleet_number("status_timeout".to_owned(), 0),
        "status_timeout must be between 2 and 120, not 0"
    );
    assert_eq!(
        model.set_fleet_number("status_timeout".to_owned(), -3),
        "status_timeout cannot be negative"
    );
    assert_eq!(
        model.set_status_refresh("hourly".to_owned()),
        "Unknown refresh \"hourly\""
    );

    let written = drakeflake_config::load_from(&dir.path().join("config.toml")).unwrap();
    assert_eq!(written.fleet.status_refresh, StatusRefresh::Page);
    assert_eq!(written.fleet.colmena_source, ProgramSource::FlakeInput);
    assert_eq!(written.fleet.status_minutes, 15);
    assert_eq!(written.fleet.status_timeout, 10);
    assert_eq!(written.fleet.health_timeout, 300);
    assert_eq!(model.settings()["health_timeout"], 300_i32);
    assert_eq!(model.settings()["status_minutes"], 15_i32);
}

#[test]
fn only_the_rows_of_the_running_check_show_it() {
    let mut model = FleetModel::default();
    ready(&mut model);

    assert_eq!(
        model.check_node("alpha".to_owned()),
        "No system is selected yet"
    );
    assert_eq!(model.nodes()[0]["checking"], false);

    model.handle(FleetMsg::Checking(vec!["alpha".to_owned()]));
    let rows = model.nodes();
    assert_eq!(rows[0]["name"], "alpha");
    assert_eq!(rows[0]["checking"], true);
    assert_eq!(rows[1]["checking"], false);

    model.handle(status(vec![("alpha", Reach::Offline(None))], None));
    assert_eq!(model.nodes()[0]["checking"], false);
    assert_eq!(model.nodes()[0]["reach"], "offline");
}
