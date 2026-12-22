use std::path::PathBuf;

use drakeflake_exec::testing::{Call, ScriptedRunner, failure as failed, success};
use drakeflake_exec::{Captured, Context, ExecError, LineSink};

use super::*;
use crate::expected::InSync;

const ALPHA: &str = "/nix/store/1d4icczsczk1b0rszwn0sgin5qkl3hjm-nixos-system-alpha";
const BETA: &str = "/nix/store/4c7lggagsgzn3d3rsyzq3sgin5qkl3hj-nixos-system-beta";
const DELTA_ERROR: &str = "error:
       … while evaluating the attribute 'text'

       error: delta has no system yet
ERROR -----
ERROR Operation failed with error: Child process exited with error code: 1";
const IFD_FAILED: &str =
    "error: Cannot build '/nix/store/5d8mhhbhthzp4d4rsyzr4sgin5qkl3hj-theme.drv'.
ERROR -----
ERROR Operation failed with error: Child process exited with error code: 1";

fn colmena() -> Colmena {
    Colmena::new(PathBuf::from("/stub/colmena"))
}

fn expression(call: &Call) -> &str {
    call.arg_after("-E").unwrap_or_default()
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|name| (*name).to_owned()).collect()
}

fn system(path: &str) -> Expected {
    Expected::System(path.parse().unwrap())
}

#[test]
fn every_node_gets_its_out_path_in_one_run() {
    let json = format!(r#"{{"alpha":"{ALPHA}","beta":"{BETA}"}}"#);
    let (runner, context) = ScriptedRunner::answering(vec![Ok(success(&json))]);

    let found = colmena()
        .expected_systems(
            &context,
            Path::new("/flake"),
            &names(&["alpha", "beta"]),
            None,
        )
        .unwrap();

    assert_eq!(found["alpha"], system(ALPHA));
    assert_eq!(found["beta"], system(BETA));

    let calls = runner.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].cwd.as_deref(), Some(Path::new("/flake")));
    assert!(expression(&calls[0]).contains("system.build.toplevel.outPath"));
    assert!(expression(&calls[0]).contains("builtins.tryEval"));
}

#[test]
fn a_node_that_throws_keeps_the_others_and_names_its_error() {
    let json = format!(r#"{{"alpha":"{ALPHA}","delta":null}}"#);
    let (runner, context) =
        ScriptedRunner::answering(vec![Ok(success(&json)), Ok(failed(DELTA_ERROR))]);

    let found = colmena()
        .expected_systems(
            &context,
            Path::new("/flake"),
            &names(&["alpha", "delta"]),
            None,
        )
        .unwrap();

    assert_eq!(found["alpha"], system(ALPHA));
    assert_eq!(
        found["delta"],
        Expected::Broken(Some("delta has no system yet".to_owned()))
    );

    let calls = runner.calls();
    assert!(expression(&calls[1]).ends_with("\"delta\""));
    assert!(!expression(&calls[1]).contains("tryEval"));
}

#[test]
fn errors_are_read_for_a_few_broken_nodes_only() {
    let broken: Vec<String> = (0..ERRORS_READ + 3)
        .map(|index| format!("\"n{index}\":null"))
        .collect();

    let json = format!("{{{}}}", broken.join(","));

    let (runner, context) = ScriptedRunner::start(move |call: &Call| {
        if expression(call).contains("tryEval") {
            Ok(success(&json))
        } else {
            Ok(failed(DELTA_ERROR))
        }
    });

    let found = colmena()
        .expected_systems(&context, Path::new("/flake"), &[], None)
        .unwrap();

    assert_eq!(found.len(), ERRORS_READ + 3);
    assert!(
        found
            .values()
            .all(|expected| expected.compare(None) == InSync::Broken)
    );
    assert_eq!(runner.calls().len(), ERRORS_READ + 1);
}

#[test]
fn a_hive_that_fails_as_a_whole_is_evaluated_node_by_node() {
    let (runner, context) = ScriptedRunner::start(|call: &Call| {
        let expression = expression(call);

        Ok(if expression.contains("tryEval") {
            failed(IFD_FAILED)
        } else if expression.ends_with("\"alpha\"") {
            success(&format!("\"{ALPHA}\""))
        } else {
            failed(IFD_FAILED)
        })
    });

    let found = colmena()
        .expected_systems(
            &context,
            Path::new("/flake"),
            &names(&["alpha", "beta"]),
            None,
        )
        .unwrap();

    assert_eq!(found["alpha"], system(ALPHA));
    assert_eq!(
        found["beta"],
        Expected::Broken(Some(
            "Cannot build '/nix/store/5d8mhhbhthzp4d4rsyzr4sgin5qkl3hj-theme.drv'.".to_owned()
        ))
    );
    assert_eq!(runner.calls().len(), 3);
}

#[test]
fn a_hive_that_does_not_load_fails_the_comparison() {
    let stderr = "ERROR Failed to load the hive: Child process exited with error code: 102";
    let (runner, context) = ScriptedRunner::answering(vec![Ok(Captured::new(
        Some(2_i32),
        Vec::new(),
        stderr.to_owned(),
    ))]);

    let error = colmena()
        .expected_systems(&context, Path::new("/flake"), &names(&["alpha"]), None)
        .unwrap_err();

    assert!(matches!(error, FleetError::LoadFailed(_)), "{error:?}");
    assert_eq!(runner.calls().len(), 1);
}

fn timed_out() -> ExecError {
    ExecError::TimedOut {
        program: "colmena".to_owned(),
        after: LONG_TIMEOUT,
    }
}

#[test]
fn a_node_that_times_out_alone_keeps_the_others() {
    let (_, context) = ScriptedRunner::start(|call: &Call| {
        let expression = expression(call);

        if expression.contains("tryEval") {
            Ok(failed(IFD_FAILED))
        } else if expression.ends_with("\"alpha\"") {
            Err(timed_out())
        } else {
            Ok(success(&format!("\"{BETA}\"")))
        }
    });

    let found = colmena()
        .expected_systems(
            &context,
            Path::new("/flake"),
            &names(&["alpha", "beta"]),
            None,
        )
        .unwrap();

    assert_eq!(
        found["alpha"],
        Expected::Broken(Some("colmena timed out after 900s".to_owned()))
    );
    assert_eq!(found["beta"], system(BETA));
}

/// Each timeout costs a quarter of an hour, so a hive that only times out must not run every node.
#[test]
fn a_hive_that_keeps_timing_out_stops() {
    let (runner, context) = ScriptedRunner::start(|call: &Call| {
        if expression(call).contains("tryEval") {
            Ok(failed(IFD_FAILED))
        } else {
            Err(timed_out())
        }
    });

    let all: Vec<String> = (0_u8..20).map(|index| format!("n{index}")).collect();

    colmena()
        .expected_systems(&context, Path::new("/flake"), &all, None)
        .unwrap_err();

    assert_eq!(runner.calls().len(), TIMEOUTS_KEPT + 2);
}

#[test]
fn a_timeout_while_reading_one_error_keeps_the_systems() {
    let json = format!(r#"{{"alpha":"{ALPHA}","delta":null,"gamma":null}}"#);
    let (runner, context) = ScriptedRunner::answering(vec![Ok(success(&json)), Err(timed_out())]);

    let found = colmena()
        .expected_systems(&context, Path::new("/flake"), &[], None)
        .unwrap();

    assert_eq!(found["alpha"], system(ALPHA));
    assert!(matches!(&found["delta"], Expected::Broken(Some(_))));
    assert_eq!(found["gamma"], Expected::Broken(None));
    assert_eq!(runner.calls().len(), 2);
}

#[test]
fn a_cancelled_run_stops_every_node() {
    let (runner, context) = ScriptedRunner::start(|call: &Call| {
        if expression(call).contains("tryEval") {
            Ok(failed(IFD_FAILED))
        } else {
            Err(ExecError::Cancelled(None))
        }
    });

    let error = colmena()
        .expected_systems(
            &context,
            Path::new("/flake"),
            &names(&["alpha", "beta"]),
            None,
        )
        .unwrap_err();

    assert!(error.is_cancelled());
    assert_eq!(runner.calls().len(), 2);
}

#[test]
fn hostile_node_names_stay_one_nix_string() {
    let expression = node_system_expression("a\" + builtins.abort \"x");

    assert!(expression.ends_with(r#""a\" + builtins.abort \"x""#));
}

/// The self-test reads the hive fixture's colmena stub, so its recorded output must parse here.
#[test]
fn the_selftest_stub_has_one_node_that_does_not_evaluate_and_streams_its_output() {
    let stub = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/hiveflake/stub/colmena"
    );

    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let shared = std::sync::Arc::clone(&seen);
    let output = LineSink::new(move |line| shared.lock().unwrap().push(line.to_owned()));

    let found = Colmena::new(PathBuf::from(stub))
        .expected_systems(
            &Context::system(),
            Path::new(env!("CARGO_MANIFEST_DIR")),
            &names(&["alpha", "beta", "delta", "gamma"]),
            Some(&output),
        )
        .unwrap();

    let seen = seen.lock().unwrap().clone();
    assert!(
        seen.iter()
            .any(|line| line.starts_with(" INFO Using flake: path:"))
    );
    assert!(
        seen.iter()
            .any(|line| line.trim() == "error: delta has no system yet")
    );

    assert_eq!(found["alpha"], system(ALPHA));
    assert_eq!(
        found["delta"],
        Expected::Broken(Some("delta has no system yet".to_owned()))
    );
    assert_eq!(found.len(), 4);
}
