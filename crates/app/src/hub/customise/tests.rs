use core::time::Duration;
use std::path::Path;

use drakeflake_exec::testing::{ScriptedRunner, failure, success};
use drakeflake_state::Argument;
use serde_json::json;

use super::*;
use crate::hub::Unanswered;
use crate::hub::test_support::{console_lines, hub_with, local_target};

const WAIT: Duration = Duration::from_secs(10);

fn hub(dir: &Path, replies: Vec<&'static str>) -> (Arc<ScriptedRunner>, Arc<Hub>) {
    let (runner, context) = ScriptedRunner::answering(
        replies
            .into_iter()
            .map(|reply| {
                Ok(if reply.starts_with("error") {
                    failure(reply)
                } else {
                    success(reply)
                })
            })
            .collect(),
    );

    let hub = Arc::new(Hub::with_context(context));
    hub.session()
        .update(|state| state.target = Some(local_target(dir)));
    (runner, hub)
}

fn reply(hub: &Hub) -> CustomiseMsg {
    hub.mail.customise.wait_take(WAIT).remove(0)
}

fn loaded_reply(hub: &Hub) -> Result<Option<Box<Loaded>>, Unanswered<FlakeError>> {
    let CustomiseMsg::Loaded(reply) = reply(hub) else {
        panic!("a package is read");
    };

    reply.into_result()
}

fn state(changes: &serde_json::Value) -> ManagedState {
    serde_json::from_value(json!({"customised": {"mpv": changes}})).unwrap()
}

#[test]
fn a_package_without_arguments_still_loads() {
    let dir = tempfile::tempdir().unwrap();
    let facts = r#"{"arguments": {}, "source": {"given": false, "readOnly": false, "special": false},
        "top": true, "version": "9.1", "sources": {}, "unwrapped": null, "wraps": false,
        "attributes": true, "tools": [], "configures": true, "tests": null}"#;

    let (_runner, hub) = hub(dir.path(), vec![facts, "null"]);

    _ = load(&hub, "vim".into());
    let loaded = loaded_reply(&hub).unwrap().unwrap();
    assert_eq!(loaded.package.version, "9.1");

    _ = load(&hub, "lib".into());
    assert!(loaded_reply(&hub).unwrap().is_none());
}

#[test]
fn a_package_that_fails_is_not_counted() {
    let dir = tempfile::tempdir().unwrap();
    let (runner, hub) = hub(dir.path(), vec!["error: no", "error: no"]);
    let custom = Customisation {
        scope: drakeflake_state::CustomScope::Overlay,
        arguments: [("withX".parse().unwrap(), Argument::Switch(true))].into(),
        ..Customisation::default()
    };

    _ = check(&hub, "mpv".into(), custom);

    let CustomiseMsg::Verified(reply) = reply(&hub) else {
        panic!("the check answers");
    };

    let Err(Unanswered::Failed(error)) = reply.into_result() else {
        panic!("the check fails");
    };

    assert_eq!(error.argument().unwrap().as_str(), "withX");
    assert_eq!(runner.calls().len(), 2);
}

#[test]
fn a_lost_argument_reaches_the_page_and_the_console() {
    let dir = tempfile::tempdir().unwrap();
    let (runner, hub) = hub(
        dir.path(),
        vec![
            r#"{
        "mpv": {"missing": ["withOld"], "reached": "0.41"},
        "btop": {"missing": [], "reached": null},
        "gone": null
    }"#,
        ],
    );

    look_for_vanished(&hub, &ManagedState::default());
    assert!(matches!(reply(&hub), CustomiseMsg::Standings(none) if none.vanished.is_empty()));
    assert_eq!(runner.calls().len(), 0);

    look_for_vanished(
        &hub,
        &state(&json!({"arguments": {"withOld": {"switch": true}}})),
    );
    let CustomiseMsg::Standings(found) = reply(&hub) else {
        panic!("the arguments are checked");
    };

    assert_eq!(
        found.vanished,
        [
            ("gone".into(), None),
            ("mpv".into(), Some(vec!["withOld".to_owned()]))
        ]
        .into()
    );
    assert_eq!(found.caught_up, [("mpv".into(), "0.41".to_owned())].into());
    assert!(
        console_lines(&hub)
            .iter()
            .any(|line| line.contains("mpv no longer has the arguments withOld"))
    );
}

#[test]
fn a_package_opened_without_a_system_gets_an_answer() {
    let hub = hub_with(None);
    _ = load(&hub, "vim".into());

    assert!(matches!(loaded_reply(&hub), Err(Unanswered::NoTarget)));
}

#[test]
fn a_test_build_reads_its_file_and_keeps_the_result() {
    let args = build_args("/cache/test.nix".into(), "/cache/result".into());
    let after = |flag: &str| {
        let position = args.iter().position(|arg| arg == flag).unwrap();
        args[position + 1].clone()
    };

    assert_eq!(after("--file"), "/cache/test.nix");
    assert_eq!(after("--out-link"), "/cache/result");
}

#[test]
fn a_change_of_the_scope_is_named_as_another_package() {
    let package = state(&json!({"skip_tests": true}));
    let other = state(&json!({"arguments": {"a": {"switch": true}}}));
    let overlay = state(&json!({"scope": "overlay", "skip_tests": true}));

    assert_eq!(recustomised(&package, &other), ["customised package mpv"]);
    assert_eq!(recustomised(&package, &overlay), Vec::<String>::new());
    assert_eq!(
        customised(&overlay),
        ["customised package mpv everywhere".to_owned()].into()
    );
}
