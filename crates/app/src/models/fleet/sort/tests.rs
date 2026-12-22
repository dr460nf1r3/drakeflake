use serde_json::{Value, json};

use super::sort_keys;

type Case = (&'static str, Value);

fn online(fields: &Value) -> Value {
    let mut row = json!({
        "name": "Alpha",
        "target": "root@192.0.2.11",
        "tags": ["web", "db"],
        "reach": "online",
        "state": "running",
        "failed_units": ["nginx.service"],
        "in_sync": "no",
        "test_live": "yes",
        "reboot": "no",
        "commit": "dirty",
        "kernel": "6.12.8",
        "deployed": 1_700_000_000_i64,
        "uptime": 90_000_i64,
        "nixpkgs": "differs",
        "root_free": 5_000_i64,
        "nix_free": 3_000_i64,
        "checked_at": 1_700_000_100_i64,
    });

    if let (Value::Object(row), Value::Object(fields)) = (&mut row, fields) {
        row.extend(fields.clone());
    }

    row
}

/// One key per column for a node that answered.
#[test]
fn every_column_has_a_key_for_an_online_node() {
    let keys = sort_keys(&online(&json!({})));
    let cases: [Case; 16] = [
        ("node", json!("alpha")),
        ("target", json!("root@192.0.2.11")),
        ("tags", json!("web,db")),
        ("online", json!(0_i32)),
        ("state", json!(0_i32)),
        ("failed", json!(1_i32)),
        ("sync", json!(1_i32)),
        ("test_live", json!(1_i32)),
        ("reboot", json!(0_i32)),
        ("commit", json!(1_i32)),
        ("kernel", json!("6.12.8")),
        ("deployed", json!(1_700_000_000_i64)),
        ("uptime", json!(90_000_i32)),
        ("nixpkgs", json!(1_i32)),
        ("disk", json!(3_000_i32)),
        ("checked", json!(1_700_000_100_i64)),
    ];

    for (column, expected) in cases {
        assert_eq!(keys[column], expected, "{column}");
    }
}

/// A node that was never checked knows only what the hive says.
#[test]
fn unknown_values_have_no_key() {
    let keys = sort_keys(&json!({
        "name": "beta",
        "target": "",
        "tags": [],
        "reach": "unchecked",
        "checked_at": 0_i32,
    }));

    for column in [
        "target",
        "tags",
        "online",
        "state",
        "failed",
        "sync",
        "test_live",
        "reboot",
        "commit",
        "kernel",
        "deployed",
        "uptime",
        "nixpkgs",
        "disk",
        "checked",
    ] {
        assert_eq!(keys[column], Value::Null, "{column}");
    }
}

/// Fields left over from an earlier check do not count while the node is offline.
#[test]
fn an_offline_node_has_no_status_keys() {
    let keys = sort_keys(&online(&json!({ "reach": "offline" })));

    assert_eq!(keys["online"], 1_i32);
    assert_eq!(keys["failed"], Value::Null);
    assert_eq!(keys["uptime"], Value::Null);
    assert_eq!(keys["checked"], 1_700_000_100_i64);
}

#[test]
fn the_state_sorts_by_severity() {
    let state = |fields: Value| sort_keys(&online(&fields))["state"].as_i64();
    let order = [
        state(json!({ "state": "running" })),
        state(json!({ "state": "starting" })),
        state(json!({ "state": "maintenance" })),
        state(json!({ "state": "degraded" })),
        state(json!({ "reach": "offline" })),
        state(json!({ "health": "unhealthy" })),
        state(json!({ "broken": true })),
    ];

    assert!(order.iter().all(Option::is_some), "{order:?}");
    assert!(order.is_sorted(), "{order:?}");
    assert_eq!(
        state(json!({ "deploy": "not_started" })),
        state(json!({ "deploy": "failed" }))
    );
}

#[test]
fn a_missing_number_or_word_has_no_key() {
    let keys = sort_keys(&online(&json!({
        "uptime": -1_i32,
        "deployed": -1_i32,
        "root_free": -1_i32,
        "nix_free": -1_i32,
        "test_live": "unknown",
        "reboot": "unknown",
        "commit": "unknown",
        "nixpkgs": "unknown",
        "kernel": "",
    })));

    for column in [
        "uptime",
        "deployed",
        "disk",
        "test_live",
        "reboot",
        "commit",
        "nixpkgs",
        "kernel",
    ] {
        assert_eq!(keys[column], Value::Null, "{column}");
    }
}
