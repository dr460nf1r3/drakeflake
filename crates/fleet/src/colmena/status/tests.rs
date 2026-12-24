use std::path::PathBuf;

use drakeflake_exec::Captured;
use drakeflake_exec::testing::{ScriptedRunner, success};

use super::*;
use crate::ssh::SSH_CONFIG_ENV;

const RUN: &str = " INFO Using flake: path:/flake
alpha |
alpha | @@drakeflake kernel
alpha | 6.12.8
alpha | Succeeded
 beta | Failed: Child process exited with error code: 255
ERROR Operation failed with error: Exec failed on 1 hosts";

fn colmena() -> Colmena {
    Colmena::new(PathBuf::from("/stub/colmena"))
}

fn names(names: &[&str]) -> Vec<NodeName> {
    names.iter().map(|name| name.parse().unwrap()).collect()
}

fn exit(code: i32, stderr: &str) -> Captured {
    Captured::new(Some(code), Vec::new(), stderr.to_owned())
}

fn request<'a>(nodes: &'a [NodeName], ssh_config: Option<&'a Path>) -> StatusRequest<'a> {
    StatusRequest {
        flake_dir: Path::new("/flake"),
        nodes,
        timeout: Duration::from_secs(10),
        ssh_config,
    }
}

#[test]
fn status_runs_one_exec_with_the_quoted_script() {
    let (runner, context) = ScriptedRunner::answering(vec![Ok(exit(1, RUN))]);
    let nodes = names(&["alpha", "beta"]);
    let config = Path::new("/run/user/1000/drakeflake/fleet-ssh.conf");

    let reach = colmena()
        .status(&context, &request(&nodes, Some(config)))
        .unwrap();

    assert!(matches!(reach["alpha"], Reach::Online(_)));
    assert_eq!(reach["beta"], Reach::Offline(None));

    let calls = runner.calls();
    assert_eq!(calls.len(), 1);

    let args: Vec<&str> = calls[0]
        .args
        .iter()
        .map(|arg| arg.to_str().unwrap())
        .collect();

    assert_eq!(
        args[..8],
        [
            "--color",
            "never",
            "exec",
            "--verbose",
            "--on",
            "alpha,beta",
            "--",
            remote_command(["sh", "-c", STATUS_SCRIPT]).as_str()
        ]
    );
    assert_eq!(args.len(), 8);
    assert_eq!(calls[0].cwd.as_deref(), Some(Path::new("/flake")));
    assert_eq!(
        calls[0].env,
        [(SSH_CONFIG_ENV.into(), config.as_os_str().to_owned())]
    );
    assert_eq!(calls[0].timeout, Duration::from_secs(130));
}

#[test]
fn a_node_that_never_answered_is_offline() {
    let (_, context) = ScriptedRunner::answering(vec![Ok(exit(1, RUN))]);
    let nodes = names(&["alpha", "gamma"]);

    let reach = colmena().status(&context, &request(&nodes, None)).unwrap();

    assert_eq!(reach["gamma"], Reach::Offline(None));
}

#[test]
fn exit_without_node_lines_is_a_hive_error() {
    let (_, context) = ScriptedRunner::answering(vec![Ok(exit(
        2,
        "ERROR Failed to load the hive: Child process exited with error code: 102",
    ))]);

    let nodes = names(&["alpha"]);

    let error = colmena()
        .status(&context, &request(&nodes, None))
        .unwrap_err();

    assert!(matches!(error, FleetError::LoadFailed(_)), "{error:?}");
}

fn timing_out_after(stderr: &'static str) -> Context {
    ScriptedRunner::start(move |call| {
        call.print_stderr(stderr);
        Err(ExecError::TimedOut {
            program: "colmena".to_owned(),
            after: call.timeout,
        })
    })
    .1
}

/// One node that hangs must not take the answers of the others with it.
#[test]
fn a_run_that_times_out_keeps_the_nodes_that_answered() {
    let context = timing_out_after(
        "alpha | @@drakeflake kernel
alpha | 6.12.8
alpha | @@drakeflake end
alpha | Succeeded
 beta | @@drakeflake kernel
 beta | 6.12.8
",
    );

    let nodes = names(&["alpha", "beta", "gamma"]);
    let reach = colmena().status(&context, &request(&nodes, None)).unwrap();

    assert!(matches!(reach["alpha"], Reach::Online(_)));
    assert!(matches!(reach["beta"], Reach::Failed(_, _)));
    assert_eq!(reach["gamma"], Reach::Offline(None));
}

#[test]
fn a_run_that_times_out_before_any_node_is_an_error() {
    let context = timing_out_after(" INFO Using flake: path:/flake\n");
    let nodes = names(&["alpha"]);

    let error = colmena()
        .status(&context, &request(&nodes, None))
        .unwrap_err();

    assert!(error.is_timeout());
}

#[test]
fn collected_output_is_bounded() {
    let collected = Collected::default();
    let sink = collected.sink();
    let mut lines = drakeflake_exec::Lines::new(sink);
    let line = format!("alpha | {}\n", "x".repeat(32 * 1024));

    for _ in 0_i32..600_i32 {
        lines.feed(line.as_bytes());
    }

    assert!(collected.text().len() <= 16 * 1024 * 1024);
    assert_ne!(collected.text(), "");
}

#[test]
fn no_nodes_runs_nothing() {
    let (runner, context) = ScriptedRunner::answering(vec![]);

    let reach = colmena().status(&context, &request(&[], None)).unwrap();

    assert!(reach.is_empty());
    assert!(runner.calls().is_empty());
}

#[test]
fn without_a_config_file_no_environment_is_set() {
    let (runner, context) = ScriptedRunner::answering(vec![Ok(success(""))]);
    let nodes = names(&["alpha"]);

    let reach = colmena().status(&context, &request(&nodes, None)).unwrap();

    assert_eq!(reach["alpha"], Reach::Offline(None));
    assert_eq!(runner.calls()[0].env, []);
}

#[test]
fn this_machine_runs_the_script_without_colmena() {
    let (runner, context) =
        ScriptedRunner::answering(vec![Ok(success("@@drakeflake kernel\n6.12.8\n"))]);

    let reach = local_status(&context, Duration::from_secs(10)).unwrap();

    let Reach::Online(status) = reach else {
        panic!("{reach:?}");
    };

    assert_eq!(status.kernel.as_deref(), Some("6.12.8"));

    let calls = runner.calls();
    assert_eq!(calls[0].program, "sh");
    assert_eq!(calls[0].args, ["-c", STATUS_SCRIPT]);
}

#[test]
fn this_machine_without_sections_failed() {
    let (_, context) = ScriptedRunner::answering(vec![Ok(success(""))]);

    assert_eq!(
        local_status(&context, Duration::from_secs(10)).unwrap(),
        Reach::Failed(Escalation::NotInvolved, None)
    );
}
