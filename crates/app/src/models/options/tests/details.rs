use core::time::Duration;
use std::sync::Arc;
use std::time::Instant;

use drakeflake_render::OptionName;
use drakeflake_store::ValueSnapshot;
use serde_json::json;

use super::values::{info, model};
use crate::hub::OptionsMsg;
use crate::models::options::View;

#[test]
fn details_never_start_an_evaluation() {
    let model = model(View::Search, vec![info("a.unknown", None)], "{}");

    let details = model.details_value(&OptionName::from("a.unknown"));

    assert_eq!(details["valueState"], json!("unknown"));
    assert!(model.pending.is_empty());
}

#[test]
fn locations_arrive_with_their_snapshot() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("a.nix");
    std::fs::write(&file, "{\n  a.x = 1;\n}\n").unwrap();
    let snapshot = json!({ "a.x": { "v": 1_i32, "u": [file.to_str().unwrap()] } }).to_string();

    let mut model = model(View::Search, vec![info("a.x", None)], &snapshot);
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut located = Vec::new();

    while located.is_empty() {
        let left = deadline.saturating_duration_since(Instant::now());
        assert!(!left.is_zero(), "the locations never arrived");

        located = model.view.mailbox(model.hub.mail()).wait_take(left);
    }

    let stale = OptionsMsg::Located {
        snapshot: Arc::new(ValueSnapshot::default()),
        locations: Arc::default(),
    };

    for message in located.into_iter().chain([stale]) {
        model.handle(message);
    }

    let locations = &model.details_value(&OptionName::from("a.x"))["locations"];
    assert_eq!(locations[0]["line"], json!(2_u64));
    assert_eq!(locations[0]["local"], json!(false));
}

#[test]
fn details_keep_the_keys_qml_reads() {
    let model = model(
        View::Search,
        vec![info("a.x", Some("1"))],
        r#"{ "a.x": { "v": 2, "u": ["/etc/nixos/a.nix"] } }"#,
    );

    let details = model.details_value(&OptionName::from("a.x"));
    let mut keys: Vec<&str> = details
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();

    keys.sort_unstable();

    assert_eq!(
        keys,
        [
            "choices",
            "declarations",
            "default",
            "description",
            "example",
            "kind",
            "locations",
            "max",
            "merges",
            "min",
            "name",
            "nullable",
            "readOnly",
            "secretFile",
            "templated",
            "type",
            "userFiles",
            "valueDisplay",
            "valueError",
            "valueInput",
            "valueState",
        ]
    );
    assert_eq!(
        (
            &details["valueState"],
            &details["valueDisplay"],
            &details["default"]
        ),
        (&json!("ready"), &json!("2"), &json!("1"))
    );
}

#[test]
fn a_module_is_named_for_its_package_and_user() {
    let infos = vec![
        info("programs.steam.enable", None),
        info("programs.steam.package", Some("pkgs.steam")),
        info("home-manager.users.alice.programs.git.enable", None),
    ];

    let model = model(View::Search, infos, "{}");
    let module = |attr: &str, prefix: &str| model.module_for(attr.to_owned(), prefix.to_owned());

    assert_eq!(module("steam", ""), "programs.steam.enable");
    assert_eq!(module("git", ""), "");
    assert_eq!(
        module("git", "home-manager.users.alice."),
        "home-manager.users.alice.programs.git.enable"
    );
}
