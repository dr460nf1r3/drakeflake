use std::path::PathBuf;
use std::sync::Arc;

use drakeflake_exec::testing::{Call, ScriptedRunner, failure as failed, success};
use drakeflake_exec::{Captured, ExecError};

use super::*;

const NULL_ERROR: &str = "error:
       … while evaluating the attribute 'targetHost'

       error: expected a set but found null
ERROR -----
ERROR Operation failed with error: Child process exited with error code: 1";

fn expression(call: &Call) -> &str {
    call.arg_after("-E").unwrap_or_default()
}

fn names(count: usize) -> Vec<String> {
    (0..count).map(|index| format!("n{index:03}")).collect()
}

/// A hive of `all` whose `bad` nodes fail every evaluation that holds one of them.
fn hive(all: Vec<String>, bad: Vec<String>) -> (Arc<ScriptedRunner>, Context) {
    ScriptedRunner::start(move |call| {
        let expression = expression(call);

        if expression == NODE_NAMES {
            return Ok(success(&serde_json::to_string(&all).unwrap()));
        }

        let asked: Vec<&String> = all
            .iter()
            .filter(|name| expression.contains(&format!("\"{name}\"")))
            .collect();

        if asked.is_empty() || asked.iter().any(|name| bad.contains(name)) {
            return Ok(failed(NULL_ERROR));
        }

        let records: Vec<String> = asked
            .iter()
            .map(|name| format!(r#""{name}":{{"targetHost":"192.0.2.11"}}"#))
            .collect();

        Ok(success(&format!("{{{}}}", records.join(","))))
    })
}

/// alpha and beta, where every evaluation of a group gives `reply`.
fn groups_answer(
    reply: impl Fn(&str) -> Result<Captured, ExecError> + Send + Sync + 'static,
) -> Context {
    ScriptedRunner::start(move |call| match expression(call) {
        NODE_NAMES => Ok(success(r#"["alpha","beta"]"#)),
        text if text.contains("getAttrs") => reply(text),
        _ => Ok(failed(NULL_ERROR)),
    })
    .1
}

fn nodes(context: &Context) -> Result<Vec<Node>, FleetError> {
    Colmena::new(PathBuf::from("/stub/colmena")).nodes(context, Path::new("/flake"))
}

fn broken_names(nodes: &[Node]) -> Vec<&str> {
    nodes
        .iter()
        .filter(|node| node.broken.is_some())
        .map(|node| node.name.as_str())
        .collect()
}

#[test]
fn an_error_that_try_eval_cannot_catch_breaks_only_its_node() {
    let all = ["alpha", "beta", "gamma"].map(str::to_owned).to_vec();
    let (runner, context) = hive(all, vec!["beta".to_owned()]);

    let nodes = nodes(&context).unwrap();

    assert_eq!(nodes.len(), 3);
    assert_eq!(broken_names(&nodes), ["beta"]);
    assert_eq!(
        nodes[1].broken.as_ref().unwrap().first_line.as_deref(),
        Some("expected a set but found null")
    );
    assert_eq!(runner.calls().len(), 6);
}

#[test]
fn one_bad_node_of_a_large_hive_costs_few_evaluations() {
    let (runner, context) = hive(names(50), vec!["n017".to_owned()]);

    let nodes = nodes(&context).unwrap();

    assert_eq!(nodes.len(), 50);
    assert_eq!(broken_names(&nodes), ["n017"]);
    assert!(runner.calls().len() <= 14, "{}", runner.calls().len());
}

#[test]
fn a_hive_full_of_bad_nodes_stops_asking() {
    let (runner, context) = hive(names(200), names(200));

    let nodes = nodes(&context).unwrap();

    assert_eq!(nodes.len(), 200);
    assert_eq!(broken_names(&nodes).len(), 200);
    assert_eq!(runner.calls().len(), MAX_GROUPS + 2);
}

#[test]
fn names_that_do_not_evaluate_leave_the_first_error() {
    let (runner, context) = ScriptedRunner::start(|call| {
        Ok(if expression(call) == NODE_NAMES {
            failed("error: something else")
        } else {
            failed(NULL_ERROR)
        })
    });

    let error = nodes(&context).unwrap_err();

    assert!(
        matches!(&error, FleetError::Failed(text) if text == "expected a set but found null"),
        "{error:?}"
    );
    assert_eq!(runner.calls().len(), 2);
}

#[test]
fn a_cancel_or_a_load_error_in_a_group_fails_the_list() {
    let cancelled = groups_answer(|_| Err(ExecError::Cancelled(None)));
    assert!(nodes(&cancelled).unwrap_err().is_cancelled());

    let unloadable = groups_answer(|_| Ok(failed("ERROR Failed to load the hive: broken lock")));
    assert!(matches!(nodes(&unloadable), Err(FleetError::LoadFailed(_))));
}

#[test]
fn a_group_that_times_out_breaks_only_its_node() {
    let context = groups_answer(|text| {
        if text.contains(r#"[ "alpha" ]"#) {
            Ok(success(r#"{"alpha":{}}"#))
        } else {
            Err(ExecError::TimedOut {
                program: "colmena".to_owned(),
                after: SHORT_TIMEOUT,
            })
        }
    });

    assert_eq!(broken_names(&nodes(&context).unwrap()), ["beta"]);
}

#[test]
fn hostile_node_names_stay_nix_strings() {
    let expression = group_expression(&["a\" ]; x = \"${y}".to_owned()]);

    assert!(expression.contains(r#"[ "a\" ]; x = \"\${y}" ]"#));
}
