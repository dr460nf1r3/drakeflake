mod flow;
mod goals;
mod health;
mod review;
mod runs;
mod waves;

use drakeflake_fleet::Goal;

use super::*;
use crate::hub::test_support::{
    Told, cancelling_hub, console_lines, fixture, hub_with, local_target, stub,
};

/// Which part of the deploy a test runs, always with the stub.
#[derive(Clone, Copy)]
enum Part {
    ApplyOnly,
    Whole,
}

struct Run<'a> {
    nodes: &'a [&'a str],
    /// The own options of each of `nodes`. Missing ones take the run-wide options.
    own: &'a [NodeOptions],
    goal: Goal,
    records: Option<&'a RecordFile>,
    part: Part,
}

fn names(names: &[&str]) -> Vec<NodeName> {
    names.iter().map(|name| name.parse().unwrap()).collect()
}

fn placed(
    nodes: &[&str],
    own: &[NodeOptions],
    options: &DeployOptions,
) -> Vec<(NodeName, NodeOptions)> {
    names(nodes)
        .into_iter()
        .enumerate()
        .map(|(at, name)| {
            let options = own.get(at).copied().unwrap_or_else(|| options.into());
            (name, options)
        })
        .collect()
}

fn request(nodes: &[&str]) -> DeployRequest {
    DeployRequest {
        nodes: placed(nodes, &[], &DeployOptions::default()),
        options: DeployOptions::default(),
    }
}

fn run(run: &Run<'_>) -> (Arc<Hub>, Outcome, Vec<FleetMsg>) {
    let hub = Arc::new(Hub::default());
    let (outcome, messages) = run_on(&hub, run);

    (hub, outcome, messages)
}

fn run_on(hub: &Arc<Hub>, run: &Run<'_>) -> (Outcome, Vec<FleetMsg>) {
    let options = DeployOptions {
        goal: run.goal,
        ..DeployOptions::default()
    };

    let runs =
        drakeflake_fleet::apply_runs(&placed(run.nodes, run.own, &options), &options).unwrap();

    let nodes: Vec<NodeName> = runs.iter().flat_map(|each| each.nodes.clone()).collect();

    let dir = fixture();
    let deploy = Deploy {
        dir: &dir,
        nodes: &nodes,
        runs: &runs,
        records: run.records,
        hive_on_node: &BTreeSet::new(),
    };

    let told = Told::default();
    let report = told.report();
    let exclusive = Exclusive::detached(hub);

    let outcome = match run.part {
        Part::ApplyOnly => exclusive.apply(&stub(), &deploy, &report).outcome,
        Part::Whole => exclusive.deploy_with(&stub(), &deploy, &report),
    };

    let messages = told.take();

    (outcome, messages)
}

fn applied(nodes: &[&str]) -> (Arc<Hub>, Outcome, Vec<FleetMsg>) {
    run(&Run {
        nodes,
        own: &[],
        goal: Goal::Switch,
        records: None,
        part: Part::ApplyOnly,
    })
}

/// Each progress message, in order.
fn progress_of(messages: Vec<FleetMsg>) -> Vec<NodeStates> {
    messages
        .into_iter()
        .filter_map(|message| match message {
            FleetMsg::Progress(states) => Some(states),
            FleetMsg::Reset(_)
            | FleetMsg::Absent
            | FleetMsg::Detected
            | FleetMsg::Ready(_)
            | FleetMsg::Failed(_)
            | FleetMsg::Checking(_)
            | FleetMsg::Status(_)
            | FleetMsg::Systems(_)
            | FleetMsg::Compared(_)
            | FleetMsg::Deployed(_)
            | FleetMsg::ReviewProgress(_)
            | FleetMsg::Reviewed(_)
            | FleetMsg::Records(_)
            | FleetMsg::Health(_)
            | FleetMsg::Log(_)
            | FleetMsg::Bootstrapped(_)
            | FleetMsg::Upkeep(_)
            | FleetMsg::UpkeepEnded(_)
            | FleetMsg::RolledBack { node: _, result: _ } => None,
        })
        .collect()
}

#[test]
fn unsaved_changes_refuse_the_deploy_before_anything_runs() {
    let hub = hub_with(Some(local_target(&fixture())));
    hub.set_unsaved_changes(2);

    let refused = deploy(&hub, &request(&["alpha"])).unwrap_err();

    assert_eq!(
        refused.to_string(),
        "There are 2 unsaved changes. colmena deploys the flake as it is on disk, so save or discard them first."
    );
    assert!(!hub.operations().is_running());
}

#[test]
fn a_deploy_without_nodes_or_without_a_flake_is_refused() {
    let hub = hub_with(Some(local_target(&fixture())));
    let refused = deploy(&hub, &request(&[])).unwrap_err();

    assert_eq!(refused.to_string(), "no node is selected for the deploy");
    assert!(matches!(
        deploy(&hub_with(None), &request(&["alpha"])),
        Err(HubError::NoTarget)
    ));
}

#[test]
fn a_deploy_of_one_node_moves_through_each_state_and_succeeds() {
    let (hub, outcome, messages) = applied(&["alpha"]);

    let words: Vec<&str> = progress_of(messages)
        .iter()
        .map(|states| states["alpha"].word())
        .collect();

    assert_eq!(outcome, Outcome::Succeeded);
    assert_eq!(
        words,
        [
            "evaluating",
            "building",
            "pushing",
            "keys",
            "activating",
            "done",
            "done"
        ]
    );

    let lines = console_lines(&hub);
    assert!(
        lines
            .iter()
            .any(|line| line.ends_with("colmena --color never apply --verbose --on alpha switch")),
        "{lines:?}"
    );
}

#[test]
fn an_offline_node_fails_while_the_other_is_done() {
    let (_hub, outcome, messages) = applied(&["alpha", "beta"]);
    let states = progress_of(messages).pop().unwrap();

    assert_eq!(outcome, Outcome::Failed);
    assert_eq!(states["alpha"], NodeProgress::Done);
    assert_eq!(
        states["beta"],
        NodeProgress::Failed(Some("Child process exited with error code: 255".to_owned()))
    );
}
