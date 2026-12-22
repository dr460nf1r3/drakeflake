use std::sync::Arc;

use drakeflake_exec::Captured;
use drakeflake_exec::testing::{Call, ScriptedRunner, failure, success};
use drakeflake_fleet::Colmena;

use super::*;

const SECTIONS: &str = "@@drakeflake kernel\n6.12.8\n@@drakeflake end\n";
const EXEC: &str = " INFO Using flake: path:/flake
alpha | @@drakeflake kernel
alpha | 6.12.8
alpha | Succeeded
 beta | Failed: Child process exited with error code: 255";

fn scripted() -> (Arc<ScriptedRunner>, Nix) {
    let (runner, context) = ScriptedRunner::start(|call: &Call| {
        let program = call.program.to_str().unwrap_or_default();

        Ok(match program {
            "sh" => success(SECTIONS),
            "git" if call.has_arg("rev-parse") => success("4f2c1d0abc\n"),
            "git" => success(""),
            _ if call.has_arg("--version") => success("Colmena 0.6.0\n"),
            _ => Captured::new(Some(1_i32), Vec::new(), EXEC.to_owned()),
        })
    });

    (runner, Nix::new(context))
}

fn node(name: &str, place: Place) -> CheckNode {
    CheckNode {
        name: name.to_owned(),
        place,
    }
}

fn status(nix: &Nix, nodes: &[CheckNode], colmena: Option<&str>, ssh: Option<&str>) -> FleetStatus {
    let locate = |_: &Path| Ok(colmena.map(|program| Colmena::new(PathBuf::from(program))));
    let ssh_config = || ssh.map(PathBuf::from);
    let check = Check {
        nix,
        dir: Path::new("/flake"),
        timeout: Duration::from_secs(10),
        locate: &locate,
        ssh_config: &ssh_config,
    };

    read_status(&check, nodes)
}

fn colmena_calls(runner: &ScriptedRunner) -> Vec<Call> {
    runner
        .calls()
        .into_iter()
        .filter(|call| {
            call.program
                .to_str()
                .is_some_and(|program| program.ends_with("colmena"))
        })
        .collect()
}

#[test]
fn remote_nodes_go_through_one_colmena_exec() {
    let (runner, nix) = scripted();

    let found = status(
        &nix,
        &[node("alpha", Place::Remote), node("beta", Place::Remote)],
        Some("/stub/exec/colmena"),
        Some("/run/user/1000/drakeflake/fleet-ssh.conf"),
    );

    assert!(found.problem.is_none());
    assert!(matches!(found.reach["alpha"], Reach::Online(_)));
    assert_eq!(found.reach["beta"], Reach::Offline(None));

    let exec: Vec<Call> = colmena_calls(&runner)
        .into_iter()
        .filter(|call| call.has_arg("exec"))
        .collect();

    assert_eq!(exec.len(), 1);
    assert_eq!(exec[0].arg_after("--on"), Some("alpha,beta"));
    assert_eq!(exec[0].env[0].0, drakeflake_fleet::SSH_CONFIG_ENV);
}

#[test]
fn this_machine_runs_without_colmena() {
    let (runner, nix) = scripted();

    let found = status(
        &nix,
        &[node("gamma", Place::ThisMachine)],
        Some("/stub/local/colmena"),
        None,
    );

    assert!(matches!(found.reach["gamma"], Reach::Online(_)));
    assert!(colmena_calls(&runner).is_empty());
}

#[test]
fn a_selector_name_is_refused_and_never_passed() {
    let (runner, nix) = scripted();

    let found = status(
        &nix,
        &[node("alpha", Place::Remote), node("web,db", Place::Remote)],
        Some("/stub/refused/colmena"),
        None,
    );

    assert_eq!(
        found.reach["web,db"],
        Reach::Failed(Escalation::NotInvolved, Some(REFUSED_NAME.to_owned()))
    );

    let calls = colmena_calls(&runner);
    let exec = calls.iter().find(|call| call.has_arg("exec")).unwrap();
    assert_eq!(exec.arg_after("--on"), Some("alpha"));
    assert_eq!(exec.env, []);
}

#[test]
fn missing_colmena_keeps_this_machine() {
    let (_, nix) = scripted();

    let found = status(
        &nix,
        &[
            node("alpha", Place::Remote),
            node("gamma", Place::ThisMachine),
        ],
        None,
        None,
    );

    assert!(matches!(found.problem, Some(FleetProblem::Missing)));
    assert!(matches!(found.reach["gamma"], Reach::Online(_)));
    assert!(!found.reach.contains_key("alpha"));
}

#[test]
fn flake_commit_and_dirty_mark_come_from_git() {
    let (_, nix) = scripted();

    let found = status(&nix, &[], None, None);

    assert!(found.problem.is_none());
    assert_eq!(
        found.flake,
        FlakeRevisions {
            commit: Some("4f2c1d0abc".to_owned()),
            dirty: Dirty::No,
            nixpkgs: None,
        }
    );
    assert!(found.checked_at > 0);
}

#[test]
fn flake_without_git_has_unknown_revisions() {
    let (_, context) = ScriptedRunner::start(|_| Ok(failure("fatal: not a git repository")));

    let revisions = flake_revisions(&context, Path::new("/flake"));

    assert_eq!(revisions, FlakeRevisions::default());
}

#[test]
fn the_status_bar_names_one_node_or_counts_them() {
    let alpha = remote(["alpha".to_owned()]);
    let both = remote(["alpha".to_owned(), "beta".to_owned()]);

    assert_eq!(checking_text(&alpha), "Checking the fleet node alpha…");
    assert_eq!(checking_text(&both), "Checking 2 fleet nodes…");
}
