use drakeflake_fleet::{Cut, Journal};
use serde_json::json;

use super::super::FleetModel;
use super::super::tests::ready;
use super::ShownLog;
use crate::hub::fleet::{FleetMsg, FleetProblem, NodeLog};

fn read(node: &str, unit: &str, found: Result<Journal, FleetProblem>) -> FleetMsg {
    FleetMsg::Log(Box::new(NodeLog {
        node: node.to_owned(),
        unit: unit.to_owned(),
        found,
    }))
}

fn reading(model: &mut FleetModel, node: &str, unit: &str) {
    model.log = ShownLog::Reading {
        node: node.to_owned(),
        unit: unit.to_owned(),
    };
}

#[test]
fn no_log_is_shown_before_one_is_asked() {
    assert_eq!(FleetModel::default().log(), json!({}));
}

#[test]
fn a_unit_name_outside_the_systemd_set_is_refused_before_anything_runs() {
    let mut model = FleetModel::default();
    ready(&mut model);

    let refusal = model.show_log("alpha".to_owned(), "nginx.service; reboot".to_owned());

    assert_eq!(refusal, "This is not a systemd unit name.");
    assert_eq!(model.log(), json!({}));
}

#[test]
fn a_read_log_is_plain_text_with_its_cut() {
    let mut model = FleetModel::default();
    ready(&mut model);
    reading(&mut model, "alpha", "nginx.service");

    assert_eq!(model.log()["running"], true);

    model.handle(read(
        "alpha",
        "nginx.service",
        Ok(Journal::Lines {
            text: "<b>started</b>\n".to_owned(),
            cut: Cut::AtLimit,
        }),
    ));

    assert_eq!(
        model.log(),
        json!({
            "node": "alpha",
            "unit": "nginx.service",
            "running": false,
            "text": "<b>started</b>\n",
            "cut": true,
            "error": "",
            "message": "",
        })
    );
}

#[test]
fn a_journal_the_login_user_may_not_read_says_so() {
    let mut model = FleetModel::default();
    ready(&mut model);
    reading(&mut model, "alpha", "nginx.service");

    model.handle(read("alpha", "nginx.service", Ok(Journal::NoAccess)));

    assert_eq!(model.log()["error"], "no_access");
    assert_eq!(model.log()["text"], "");
}

#[test]
fn a_failed_read_keeps_the_line_colmena_printed() {
    let mut model = FleetModel::default();
    ready(&mut model);
    reading(&mut model, "alpha", "nginx.service");

    model.handle(read(
        "alpha",
        "nginx.service",
        Ok(Journal::Failed(Some("No such unit".to_owned()))),
    ));

    assert_eq!(model.log()["error"], "failed");
    assert_eq!(model.log()["message"], "No such unit");
}

#[test]
fn a_log_of_a_unit_no_longer_asked_for_is_dropped() {
    let mut model = FleetModel::default();
    ready(&mut model);
    reading(&mut model, "alpha", "sshd.service");

    model.handle(read("alpha", "nginx.service", Ok(Journal::Unreachable)));

    assert_eq!(model.log()["unit"], "sshd.service");
    assert_eq!(model.log()["running"], true);
}

#[test]
fn this_machine_gets_no_terminal_and_the_page_learns_why() {
    let mut model = FleetModel::default();
    ready(&mut model);

    let refusal = model.open_terminal("gamma".to_owned());

    assert!(refusal.contains("this machine"), "{refusal}");
    assert_eq!(
        model.terminal(),
        json!({"node": "gamma", "command": "", "error": refusal})
    );
}

#[test]
fn an_unknown_node_gets_no_terminal() {
    let mut model = FleetModel::default();
    ready(&mut model);

    assert_eq!(
        model.open_terminal("delta".to_owned()),
        "No node \"delta\" in the hive"
    );
    assert_eq!(model.terminal()["command"], "");
}
