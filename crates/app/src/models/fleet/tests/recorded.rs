use std::collections::BTreeMap;

use drakeflake_fleet::{
    Cut, Effect, Expected, Health, Journal, NodeProgress, NodeStatus, NotComparable, Review,
    RollbackGoal, RollbackRecord, Unhealthy, Verdict, WrittenBy,
};
use drakeflake_git::Revision;
use serde_json::{Value, json};

use super::super::remote::ShownLog;
use super::*;
use crate::hub::Outcome;
use crate::hub::fleet::{
    Dirty, FleetSystems, HealthReport, NodeChecks, NodeLog, NodeRecords, Pending, Reviewed,
    Systems, UnitCheck,
};
use crate::models::recorded;

const RUNNING: &str = "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-nixos-system-alpha";
const FLAKE: &str = "/nix/store/1d4icczsczk1b0rszwn0sgin5qkl3hjm-nixos-system-alpha";
const COMMIT: &str = "4f2c1d0abc";

const SECTIONS: &str = "@@drakeflake current
/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-nixos-system-alpha
@@drakeflake kernel
6.12.8
@@drakeflake state
degraded
@@drakeflake failed
backup.service loaded failed failed Nightly backup
@@drakeflake version
{\"configurationRevision\":\"0000000abc\",\"nixpkgsRevision\":\"abcdef0\"}";

/// The nodes alpha, which is checked and has a record, gamma, which is this machine, and delta,
/// which does not evaluate.
fn nodes() -> Vec<Node> {
    let alpha = Node {
        target_port: Some(2222),
        disks: vec!["/dev/vda".to_owned()],
        keys: vec!["wifi".to_owned()],
        ..node("alpha", Some("192.0.2.11"), &["web"])
    };

    let delta = Node {
        name: "delta".to_owned(),
        broken: Some(Broken {
            first_line: Some("delta has no address yet".to_owned()),
        }),
        ..Node::default()
    };

    vec![alpha, node("gamma", None, &[]), delta]
}

fn checked() -> FleetStatus {
    let alpha = NodeStatus::from_lines(SECTIONS.lines()).unwrap();

    FleetStatus {
        reach: [("alpha".to_owned(), Reach::Online(Box::new(alpha)))].into(),
        started: std::time::Instant::now(),
        checked_at: 1_797_000_000,
        problem: None,
        flake: FlakeRevisions {
            commit: Some(COMMIT.to_owned()),
            dirty: Dirty::No,
            nixpkgs: Some("abcdef0123".to_owned()),
        },
        pending: [(
            "alpha".to_owned(),
            Pending {
                behind: 1,
                ahead: 0,
                commits: vec![Revision {
                    hash: COMMIT.to_owned(),
                    short: "4f2c1d0".to_owned(),
                    date: 1_797_000_000,
                    subject: "feat: a host".to_owned(),
                }],
            },
        )]
        .into(),
    }
}

fn systems() -> FleetSystems {
    FleetSystems {
        systems: Systems::from([
            ("alpha".to_owned(), Expected::from_path(FLAKE)),
            ("gamma".to_owned(), Expected::Broken(None)),
        ]),
        verdicts: [(
            "alpha".to_owned(),
            Verdict {
                commit: "0000000abc".to_owned(),
                effect: Effect::Differs,
            },
        )]
        .into(),
    }
}

fn records() -> NodeRecords {
    let alpha = RollbackRecord {
        running: RUNNING.parse().unwrap(),
        boot_default: RUNNING.parse().unwrap(),
        goal: RollbackGoal::Switch,
        recorded_at: 1_766_300_000,
        written_by: WrittenBy::LastDeploy,
    };

    BTreeMap::from([("alpha".to_owned(), alpha)])
}

fn reviewed() -> Reviewed {
    let checks = |units| NodeChecks {
        findings: recorded::impact(None).findings,
        units,
    };

    Reviewed {
        outcome: Outcome::Succeeded,
        nodes: BTreeMap::from([
            (
                "alpha".to_owned(),
                Review::Changes {
                    lines: vec!["nginx: 1.26.2 → 1.27.3".to_owned()],
                    cut: Cut::AtLimit,
                },
            ),
            (
                "delta".to_owned(),
                Review::NotComparable(NotComparable::Nix("error: not valid".to_owned())),
            ),
        ]),
        checks: BTreeMap::from([
            (
                "alpha".to_owned(),
                checks(UnitCheck::Changes(recorded::impact(None).units)),
            ),
            (
                "delta".to_owned(),
                checks(UnitCheck::Failed(Some("no".to_owned()))),
            ),
        ]),
    }
}

fn filled(dir: &std::path::Path) -> FleetModel {
    let mut model = saved_model(dir);

    for message in [
        FleetMsg::Detected,
        FleetMsg::Ready(FleetNodes {
            nodes: nodes(),
            local_host: Some("gamma".to_owned()),
            version: "0.6.0".to_owned(),
            flake: "/flake".to_owned(),
        }),
        FleetMsg::Records(records()),
        FleetMsg::Status(checked()),
        FleetMsg::Systems(systems()),
        FleetMsg::Health(HealthReport {
            nodes: [(
                "alpha".to_owned(),
                Health::Unhealthy(vec![Unhealthy::OtherSystem(None)]),
            )]
            .into(),
            unrecorded: Vec::new(),
        }),
    ] {
        model.handle(message);
    }

    model
}

/// Before and after the log of a unit is read.
fn logs(model: &mut FleetModel) -> [Value; 2] {
    let none = model.log();

    let log = NodeLog {
        node: "alpha".to_owned(),
        unit: "nginx.service".to_owned(),
        found: Ok(Journal::Lines {
            text: "started".to_owned(),
            cut: Cut::Whole,
        }),
    };

    model.log = ShownLog::Reading {
        node: log.node.clone(),
        unit: log.unit.clone(),
    };
    model.handle(FleetMsg::Log(Box::new(log)));
    [none, model.log()]
}

/// Each option of one node in the other state than usual.
fn unusual() -> Value {
    json!({
        "goal": "boot",
        "build_on_target": "always",
        "force_replace_unknown_profiles": true,
        "gzip": false,
        "reboot": true,
        "substitute": false,
        "upload_keys": false,
    })
}

#[test]
fn the_model_is_recorded() {
    let dir = tempfile::tempdir().unwrap();
    let mut model = filled(dir.path());
    let quiet = model.review();

    model.handle(FleetMsg::ReviewProgress(BTreeMap::from([(
        "alpha".to_owned(),
        NodeProgress::Building,
    )])));
    let building = model.review();
    model.handle(FleetMsg::Reviewed(reviewed()));

    let options = json!({
        "canary": ["alpha"],
        "nix_options": [{ "name": "max-jobs", "value": "4" }],
    });

    let sheet = json!({
        "node": "alpha",
        "target": { "host": "192.0.2.11", "user": "root", "port": 22_i32 },
        "options": {},
        "run": {},
    });

    let [no_log, log] = logs(&mut model);

    recorded::check(
        "fleet",
        &[
            ("nodes", model.nodes()),
            ("tags", model.tags()),
            ("settings", model.settings()),
            ("rollback", model.rollback()),
            ("log", log),
            ("log", no_log),
            ("terminal", model.terminal()),
            ("review", model.review()),
            ("review", building),
            ("review", quiet),
            ("bootstrap", model.bootstrap()),
            ("upkeep", model.upkeep()),
            ("deploy_defaults", model.deploy_defaults()),
            (
                "deploy_rules",
                model.deploy_rules(json!({ "goal": "test" }), json!({ "reboot": true })),
            ),
            (
                "deploy_rules",
                model.deploy_rules(json!({ "reboot": true }), json!({ "goal": "test" })),
            ),
            (
                "deploy_plan",
                model.deploy_plan(json!([]), options.clone(), json!({ "alpha": unusual() })),
            ),
            (
                "deploy_plan",
                model.deploy_plan(json!([]), options, json!({})),
            ),
            ("bootstrap_sheet", model.bootstrap_sheet("alpha".to_owned())),
            ("bootstrap_sheet", model.bootstrap_sheet("omega".to_owned())),
            ("bootstrap_plan", model.bootstrap_plan(sheet)),
        ],
    );
}
