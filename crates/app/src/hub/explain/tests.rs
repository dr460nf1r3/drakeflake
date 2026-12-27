mod explained;
mod places;
mod unbuilt;

use std::ffi::OsStr;
use std::fs;
use std::path::Path;

use drakeflake_exec::testing::{ScriptedRunner, failure};

use super::*;
use crate::hub::argv::arg;
use crate::hub::test_support::{hub_with, local_target, script_cases, wait_until_idle};
use crate::hub::{Hub, Mode, Operation, Outcome, Request};

const UNDEFINED: &str =
    "error: undefined variable 'pkgs'\n       at /nix/store/a-source/own.nix:3:34:\n";

fn taken(hub: &Hub) -> Vec<ExplainMsg> {
    let messages = hub.mail().console.take().into_iter();

    messages
        .filter_map(|message| match message {
            ConsoleMsg::Explain(message) => Some(message),
            ConsoleMsg::Lines(_)
            | ConsoleMsg::Error(_)
            | ConsoleMsg::Screen {
                session: _,
                changes: _,
            }
            | ConsoleMsg::Prompt(_)
            | ConsoleMsg::HomeConflict(_) => None,
        })
        .collect()
}

fn explained_run(hub: &Hub) -> Option<Box<Explained>> {
    taken(hub).into_iter().find_map(|message| match message {
        ExplainMsg::Run(found) => found,
        ExplainMsg::Load(_) | ExplainMsg::Trace(_) => None,
    })
}

fn failing_program(run: &Exclusive, output: &str) -> Outcome {
    run.stream_pty(
        OsStr::new("sh"),
        &[
            arg("-c"),
            arg("printf '%s' \"$1\"; exit 1"),
            arg("sh"),
            arg(output),
        ],
        Path::new("/"),
    )
}

/// The text of a card is in QML, and the keys come from here.
#[test]
fn every_key_has_a_text() {
    let script = include_str!("../../../../../src/qml/main/explanations.js");
    assert_eq!(script_cases(script), Cause::KEYS.into_iter().collect());
}

#[test]
fn a_failed_program_is_explained_with_the_file_and_the_mode() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("own.nix"), "{ }").unwrap();

    let hub = hub_with(Some(local_target(dir.path())));
    let run = Exclusive::detached_as(&hub, Operation::Rebuild);
    run.note_mode(Mode::Build);

    assert_eq!(failing_program(&run, UNDEFINED), Outcome::Failed);
    run.explain_failure();

    let found = explained_run(&hub).unwrap();
    assert_eq!((found.key, &*found.name), ("undefined-variable", "pkgs"));
    assert_eq!(found.retry, "build");
    assert_eq!(found.places.len(), 1);
    assert_eq!(
        (&*found.places[0].display, found.places[0].line),
        ("own.nix", 3)
    );
    assert!(found.places[0].local);
}

#[test]
fn a_cancelled_run_and_a_run_without_nix_are_not_explained() {
    let hub = hub_with(None);

    let cancelled = Exclusive::detached_as(&hub, Operation::Rebuild);
    failing_program(&cancelled, UNDEFINED);
    cancelled.request_cancel();
    cancelled.explain_failure();

    let deploy = Exclusive::detached_as(&hub, Operation::FleetDeploy);
    failing_program(&deploy, UNDEFINED);
    deploy.explain_failure();

    assert!(explained_run(&hub).is_none());
}

#[test]
fn a_program_that_worked_leaves_no_cause() {
    let hub = hub_with(None);
    let run = Exclusive::detached_as(&hub, Operation::Rebuild);

    let outcome = run.stream_pty(
        OsStr::new("sh"),
        &[arg("-c"), arg("echo 'error: undefined variable'")],
        Path::new("/"),
    );

    assert_eq!(outcome, Outcome::Succeeded);
    run.explain_failure();
    assert!(explained_run(&hub).is_none());
}

#[test]
fn the_error_after_a_long_build_log_is_kept() {
    let hub = hub_with(None);
    let run = Exclusive::detached_as(&hub, Operation::Rebuild);

    let outcome = run.stream_pty(
        OsStr::new("sh"),
        &[
            arg("-c"),
            arg("seq 1 5000; printf '\\033[31;1merror:\\033[0m boom\\n'; exit 1"),
        ],
        Path::new("/"),
    );

    assert_eq!(outcome, Outcome::Failed);
    run.explain_failure();
    assert_eq!(explained_run(&hub).unwrap().lines, ["boom"]);
}

#[test]
fn an_operation_starts_without_the_card_of_the_last_one() {
    let hub = hub_with(None);
    hub.spawn_exclusive(Operation::Rebuild, |_| Outcome::Succeeded)
        .unwrap();
    wait_until_idle(&hub);

    assert!(matches!(taken(&hub).as_slice(), [ExplainMsg::Run(None)]));
}

#[test]
fn a_trace_names_each_own_file_once_from_the_inside() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("own.nix"), "{ }").unwrap();
    fs::write(dir.path().join("other.nix"), "{ }").unwrap();

    let output = "error:\n         at /nix/store/a-source/other.nix:1:1:\n         at /nix/store/a-source/own.nix:3:5:\n         at /nix/store/a-source/own.nix:3:9:\n         at /nix/store/b-nixpkgs/lib/modules.nix:8:1:\n       error: infinite recursion encountered\n";
    let (_, exec) = ScriptedRunner::answering(vec![Ok(failure(output))]);

    let hub = Arc::new(Hub::with_context(exec));
    crate::hub::test_support::set_target(&hub, Some(local_target(dir.path())));
    let mut request = Request::default();
    request.ask((), trace(&hub));
    wait_until_idle(&hub);

    let Some(ExplainMsg::Trace(reply)) = taken(&hub).pop() else {
        panic!("no answer");
    };

    let places = request.answer(reply).unwrap().unwrap();
    let shown: Vec<_> = places
        .iter()
        .map(|place| (place.display.as_str(), place.line))
        .collect();

    assert_eq!(shown, [("own.nix", 3), ("other.nix", 1)]);
}

/// The self-test cannot say which part is wrong when its stand-in for nh is not explained.
#[test]
fn the_failures_of_the_self_test_are_explained() {
    let nh = include_str!("../../../../../tests/fixtures/store/nh");

    for (mistake, key, expected) in [
        (
            "explain-undefined",
            "undefined-variable",
            &[("values.nix", 6, true)][..],
        ),
        ("explain-unknown", "unknown", &[]),
    ] {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("values.nix"), "{ }").unwrap();
        fs::write(dir.path().join("drakeflake.nix"), mistake).unwrap();

        let hub = hub_with(Some(local_target(dir.path())));
        let run = Exclusive::detached_as(&hub, Operation::Apply);
        let args = ["-c", nh, "nh", "os", "build"].map(arg);

        assert_eq!(
            run.stream_pty(OsStr::new("sh"), &args, dir.path()),
            Outcome::Failed
        );
        run.explain_failure();

        let found = explained_run(&hub).unwrap();
        assert_eq!(found.key, key);

        let places: Vec<_> = found
            .places
            .iter()
            .map(|place| (&*place.display, place.line, place.local))
            .collect();

        assert_eq!(places, expected);
    }
}
