use std::sync::Arc;

use drakeflake_exec::Captured;
use drakeflake_exec::testing::{Call, ScriptedRunner, success};
use drakeflake_fleet::{Broken, SSH_CONFIG_ENV};

use super::*;

const SECTIONS: &str = "@@drakeflake kernel\n6.12.8\n@@drakeflake end\n";
const EXEC: &str = " INFO Using flake: path:/flake
alpha | @@drakeflake kernel
alpha | 6.12.8
alpha | Succeeded
 beta | Failed: Child process exited with error code: 255";

fn scripted() -> (Arc<ScriptedRunner>, Context) {
    ScriptedRunner::start(|call: &Call| {
        Ok(if call.program == "sh" {
            success(SECTIONS)
        } else {
            Captured::new(Some(1_i32), Vec::new(), EXEC.to_owned())
        })
    })
}

fn node(name: &str, place: Place) -> CheckNode {
    CheckNode {
        name: name.to_owned(),
        place,
    }
}

fn check(context: &Context, nodes: &[CheckNode], ssh_config: Option<&str>) -> Checked {
    Check {
        context,
        flake_dir: Path::new("/flake"),
        timeout: Duration::from_secs(10),
        colmena: &|| Ok(Colmena::new("/stub/colmena".into())),
        ssh_config: &|| ssh_config.map(PathBuf::from),
    }
    .run(nodes)
}

#[test]
fn remote_nodes_go_through_one_colmena_exec() {
    let (runner, context) = scripted();

    let found = check(
        &context,
        &[node("alpha", Place::Remote), node("beta", Place::Remote)],
        Some("/run/user/1000/drakeflake/fleet-ssh.conf"),
    );

    assert!(found.problem.is_none());
    assert!(matches!(found.reach["alpha"], Reach::Online(_)));
    assert_eq!(found.reach["beta"], Reach::Offline(None));

    let calls = runner.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].arg_after("--on"), Some("alpha,beta"));
    assert_eq!(calls[0].cwd.as_deref(), Some(Path::new("/flake")));
    assert_eq!(calls[0].env[0].0, SSH_CONFIG_ENV);
}

#[test]
fn this_machine_runs_without_colmena() {
    let (runner, context) = scripted();

    let found = check(&context, &[node("gamma", Place::ThisMachine)], None);

    assert!(matches!(found.reach["gamma"], Reach::Online(_)));
    assert!(runner.calls().iter().all(|call| call.program == "sh"));
}

#[test]
fn a_selector_name_is_refused_and_never_passed() {
    let (runner, context) = scripted();

    let found = check(
        &context,
        &[node("alpha", Place::Remote), node("web,db", Place::Remote)],
        None,
    );

    assert_eq!(found.refused, ["web,db"]);
    assert!(!found.reach.contains_key("web,db"));

    let calls = runner.calls();
    assert_eq!(calls[0].arg_after("--on"), Some("alpha"));
    assert_eq!(calls[0].env, []);
}

#[test]
fn missing_colmena_keeps_this_machine() {
    let (_, context) = scripted();

    let found = Check {
        context: &context,
        flake_dir: Path::new("/flake"),
        timeout: Duration::from_secs(10),
        colmena: &|| Err(FleetProblem::Missing),
        ssh_config: &|| None,
    }
    .run(&[
        node("alpha", Place::Remote),
        node("gamma", Place::ThisMachine),
    ]);

    assert!(matches!(found.problem, Some(FleetProblem::Missing)));
    assert!(matches!(found.reach["gamma"], Reach::Online(_)));
    assert!(!found.reach.contains_key("alpha"));
}

#[test]
fn only_a_node_that_evaluates_and_can_be_reached_is_checked() {
    let hive = |name: &str, host: Option<&str>| Node {
        name: name.to_owned(),
        target_host: host.map(str::to_owned),
        ..Node::default()
    };

    let place = |node: &Node| CheckNode::of(node, Some("gamma")).map(|found| found.place);

    assert_eq!(
        place(&hive("alpha", Some("192.0.2.11"))),
        Some(Place::Remote)
    );
    assert_eq!(place(&hive("gamma", None)), Some(Place::ThisMachine));
    assert_eq!(place(&hive("beta", None)), None);
    assert_eq!(
        place(&Node {
            broken: Some(Broken::default()),
            ..hive("delta", Some("192.0.2.14"))
        }),
        None
    );
}
