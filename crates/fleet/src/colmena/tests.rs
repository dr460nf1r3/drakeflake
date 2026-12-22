use drakeflake_exec::ExecError;
use drakeflake_exec::testing::{ScriptedRunner, failure as failed, success};

use super::*;

const STUB: &str = "/stub/colmena";
const RECORDED: &str =
    r#"{"alpha":{"targetHost":"192.0.2.11","tags":["web"]},"beta":{"targetHost":null}}"#;
const WITH_BROKEN: &str = r#"{"alpha":{"targetHost":"192.0.2.11"},"delta":{"broken":{}}}"#;
const DELTA_ERROR: &str = " INFO Using flake: path:/flake
error:
       … while evaluating the attribute 'targetHost'

       error: delta has no address yet
ERROR -----
ERROR Operation failed with error: Child process exited with error code: 1";

fn colmena() -> Colmena {
    Colmena::new(PathBuf::from(STUB))
}

fn exit(code: i32, stderr: &str) -> Captured {
    Captured::new(Some(code), Vec::new(), stderr.to_owned())
}

#[test]
fn node_list_runs_eval_in_the_flake_folder() {
    let (runner, context) = ScriptedRunner::answering(vec![Ok(success(RECORDED))]);

    let nodes = colmena().nodes(&context, Path::new("/flake")).unwrap();

    let names: Vec<&str> = nodes.iter().map(|node| node.name.as_str()).collect();
    assert_eq!(names, ["alpha", "beta"]);

    let calls = runner.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].program, STUB);
    assert_eq!(calls[0].cwd.as_deref(), Some(Path::new("/flake")));
    assert_eq!(
        calls[0].args[..4],
        ["--color", "never", "eval", "-E"].map(std::ffi::OsString::from)
    );
    assert_eq!(calls[0].args[4], node_list_expression().as_str());
}

#[test]
fn node_list_expression_reads_names_of_keys_only() {
    assert!(NODE_RECORD.contains("keys = builtins.attrNames d.keys;"));
    assert!(NODE_RECORD.contains("node.pkgs.stdenv.hostPlatform.system"));
    assert!(!NODE_RECORD.contains("nixpkgs.hostPlatform"));
}

#[test]
fn version_runs_the_version_flag() {
    let (runner, context) = ScriptedRunner::answering(vec![Ok(success("Colmena 0.7.0-pre\n"))]);

    let version = colmena().version(&context).unwrap();

    assert_eq!(version.to_string(), "0.7.0-pre");
    assert_eq!(runner.calls()[0].args, ["--version"]);
}

#[test]
fn schema_mismatch_keeps_nix_line() {
    let stderr = " INFO Using flake: path:/tmp/hive
error:
       … in the condition of the assert statement
       error: The colmenaHive output (schema v0.4) isn't compatible with this version of Colmena.

       Hint: Use the same version of Colmena as in the Flake input.
ERROR -----
ERROR Operation failed with error: Child process exited with error code: 1";

    let (_, context) = ScriptedRunner::answering(vec![Ok(exit(1, stderr))]);

    let error = colmena().nodes(&context, Path::new("/flake")).unwrap_err();

    let FleetError::SchemaMismatch(line) = error else {
        panic!("{error:?}");
    };

    assert_eq!(
        line,
        "The colmenaHive output (schema v0.4) isn't compatible with this version of Colmena."
    );
}

#[test]
fn load_failure_keeps_colmena_reason() {
    let stderr = "ERROR Failed to load the hive: Child process exited with error code: 102";
    let (_, context) = ScriptedRunner::answering(vec![Ok(exit(2, stderr))]);

    let error = colmena().nodes(&context, Path::new("/flake")).unwrap_err();

    let FleetError::LoadFailed(reason) = error else {
        panic!("{error:?}");
    };

    assert_eq!(reason, "Child process exited with error code: 102");
}

#[test]
fn other_failures_keep_the_last_lines() {
    let stderr = (1_u8..=12)
        .map(|line| format!("line {line}"))
        .collect::<Vec<_>>()
        .join("\n\n");

    let (_, context) = ScriptedRunner::answering(vec![Ok(failed(&stderr))]);

    let error = colmena().nodes(&context, Path::new("/flake")).unwrap_err();

    let FleetError::Failed(tail) = error else {
        panic!("{error:?}");
    };

    assert_eq!(tail.lines().count(), 8);
    assert!(tail.starts_with("line 5"));
    assert!(tail.ends_with("line 12"));
}

#[test]
fn failed_version_call_is_an_error() {
    let (_, context) = ScriptedRunner::answering(vec![Ok(failed("boom"))]);

    assert!(matches!(
        colmena().version(&context),
        Err(FleetError::Failed(tail)) if tail == "boom"
    ));
}

#[test]
fn cancel_is_reported_as_cancel() {
    let (_, context) = ScriptedRunner::answering(vec![Err(ExecError::Cancelled(None))]);

    let error = colmena().nodes(&context, Path::new("/flake")).unwrap_err();

    assert!(error.is_cancelled());
}

#[test]
fn every_node_is_forced_on_its_own() {
    let expression = node_list_expression();

    assert!(expression.contains("builtins.tryEval (builtins.deepSeq value value)"));
    assert!(expression.contains("broken = { };"));
}

#[test]
fn broken_node_keeps_the_others_and_reads_its_error() {
    let (runner, context) = ScriptedRunner::start(|call| {
        let expression = call.args.last().and_then(|arg| arg.to_str()).unwrap_or("");

        Ok(if expression.ends_with("\"delta\"") {
            exit(1, DELTA_ERROR)
        } else {
            success(WITH_BROKEN)
        })
    });

    let nodes = colmena().nodes(&context, Path::new("/flake")).unwrap();

    assert_eq!(nodes[0].broken, None);
    assert_eq!(
        nodes[1].broken,
        Some(Broken {
            first_line: Some("delta has no address yet".into())
        })
    );
    assert_eq!(runner.calls().len(), 2);
}

#[test]
fn broken_node_without_a_readable_error_stays_broken() {
    let (_, context) = ScriptedRunner::start(|call| {
        Ok(
            if call.args.len() == 5
                && call.args[4]
                    .to_str()
                    .is_some_and(|arg| arg.ends_with("\"delta\""))
            {
                success("null")
            } else {
                success(WITH_BROKEN)
            },
        )
    });

    let nodes = colmena().nodes(&context, Path::new("/flake")).unwrap();

    assert_eq!(nodes[1].broken, Some(Broken::default()));
}

#[test]
fn a_timeout_while_reading_one_error_keeps_the_list_and_stops_asking() {
    let (runner, context) = ScriptedRunner::answering(vec![
        Ok(success(
            r#"{"alpha":{},"beta":{"broken":{}},"delta":{"broken":{}}}"#,
        )),
        Err(ExecError::TimedOut {
            program: "colmena".to_owned(),
            after: SHORT_TIMEOUT,
        }),
    ]);

    let nodes = colmena().nodes(&context, Path::new("/flake")).unwrap();

    assert_eq!(nodes[0].broken, None);
    assert_eq!(
        nodes[1].broken,
        Some(Broken {
            first_line: Some("colmena timed out after 180s".to_owned())
        })
    );
    assert_eq!(nodes[2].broken, Some(Broken::default()));
    assert_eq!(runner.calls().len(), 2);
}

#[test]
fn a_cancel_while_reading_one_error_is_a_cancel() {
    let (_, context) = ScriptedRunner::answering(vec![
        Ok(success(WITH_BROKEN)),
        Err(ExecError::Cancelled(None)),
    ]);

    let error = colmena().nodes(&context, Path::new("/flake")).unwrap_err();

    assert!(error.is_cancelled());
}

#[test]
fn node_name_reaches_nix_as_a_string() {
    let expression = node_error_expression("x\" + builtins.throw \"${y}");

    assert!(expression.ends_with(r#" "x\" + builtins.throw \"\${y}""#));
}

/// colmena's footer and the source context after the cause never reach the row.
#[test]
fn a_failed_node_list_names_the_error_line() {
    let stderr = format!(
        "{DELTA_ERROR}\n\n       at /srv/hive/hosts/delta.nix:501:7:\n          501|       message = ''\nERROR -----\nERROR Operation failed with error: Child process exited with error code: 1\n"
    );

    let (_, context) = ScriptedRunner::answering(vec![Ok(failed(&stderr))]);

    let error = colmena().nodes(&context, Path::new("/flake")).unwrap_err();

    let FleetError::Failed(summary) = error else {
        panic!("{error:?}");
    };

    assert_eq!(summary, "delta has no address yet");
}
