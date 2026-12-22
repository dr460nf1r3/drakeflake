//! A deploy whose nodes have different options runs one `colmena apply` per set of options.

use drakeflake_fleet::{BuildOnTarget, RollbackGoal};

use super::super::super::records::flake_key;
use super::*;

fn own(goal: Goal, place: BuildOnTarget) -> NodeOptions {
    NodeOptions {
        goal,
        build_on_target: place,
        ..NodeOptions::from(&DeployOptions::default())
    }
}

fn split(
    nodes: &[&str],
    own: &[NodeOptions],
    part: Part,
    records: Option<&RecordFile>,
) -> (Arc<Hub>, Outcome, Vec<FleetMsg>) {
    run(&Run {
        nodes,
        own,
        goal: Goal::Switch,
        records,
        part,
    })
}

fn commands(hub: &Hub) -> Vec<String> {
    console_lines(hub)
        .into_iter()
        .filter(|line| line.contains("colmena --color never apply"))
        .collect()
}

#[test]
fn the_run_built_here_goes_first_and_each_shows_its_command_line() {
    let (hub, outcome, messages) = split(
        &["alpha", "beta"],
        &[
            own(Goal::Switch, BuildOnTarget::Never),
            own(Goal::Switch, BuildOnTarget::Always),
        ],
        Part::ApplyOnly,
        None,
    );

    let states = progress_of(messages).pop().unwrap();
    let commands = commands(&hub);

    assert_eq!(outcome, Outcome::Failed);
    assert_eq!(states["alpha"], NodeProgress::Done);
    assert!(matches!(states["beta"], NodeProgress::Failed(_)));
    assert_eq!(commands.len(), 2, "{commands:?}");
    assert!(commands[0].ends_with("apply --verbose --no-build-on-target --on alpha switch"));
    assert!(commands[1].ends_with("apply --verbose --build-on-target --on beta switch"));
}

#[test]
fn a_failed_first_run_leaves_the_nodes_of_later_runs_not_started() {
    let (hub, outcome, messages) = split(
        &["alpha", "beta"],
        &[
            own(Goal::Switch, BuildOnTarget::Always),
            own(Goal::Switch, BuildOnTarget::Never),
        ],
        Part::ApplyOnly,
        None,
    );

    let states = progress_of(messages).pop().unwrap();

    assert_eq!(outcome, Outcome::Failed);
    assert!(matches!(states["beta"], NodeProgress::Failed(_)));
    assert_eq!(
        states["alpha"],
        NodeProgress::NotStarted(Skipped::EarlierRunFailed)
    );
    assert_eq!(commands(&hub).len(), 1, "{:?}", commands(&hub));
}

/// Every progress message of the second run still carries the final state of the first.
#[test]
fn the_progress_of_a_later_run_keeps_the_nodes_of_the_earlier_one() {
    let (_hub, _outcome, messages) = split(
        &["alpha", "beta"],
        &[
            own(Goal::Switch, BuildOnTarget::Never),
            own(Goal::Switch, BuildOnTarget::Hive),
        ],
        Part::ApplyOnly,
        None,
    );

    let later: Vec<NodeStates> = progress_of(messages)
        .into_iter()
        .skip_while(|states| states["beta"] == NodeProgress::Waiting)
        .collect();

    assert_ne!(later.len(), 0);
    assert!(
        later
            .iter()
            .all(|states| states["alpha"] == NodeProgress::Done)
    );
}

/// Only a goal that changes what a node runs records it first and checks its health after.
#[test]
fn each_node_is_recorded_and_checked_for_its_own_goal() {
    let dir = tempfile::tempdir().unwrap();
    let file = RecordFile::at(dir.path().join("fleet/rollback.json"));
    let (_hub, _outcome, messages) = split(
        &["alpha", "beta"],
        &[
            own(Goal::Test, BuildOnTarget::Hive),
            own(Goal::Build, BuildOnTarget::Hive),
        ],
        Part::Whole,
        Some(&file),
    );

    let records = file.read().unwrap().of_flake(&flake_key(&fixture()));
    let health = messages
        .iter()
        .find_map(|message| {
            if let FleetMsg::Health(report) = message {
                Some(report.clone())
            } else {
                None
            }
        })
        .unwrap();

    assert_eq!(records.keys().collect::<Vec<_>>(), ["alpha"]);
    assert_eq!(records["alpha"].goal, RollbackGoal::Test);
    assert_eq!(health.nodes.keys().collect::<Vec<_>>(), ["alpha"]);
    assert_eq!(health.unrecorded, Vec::<String>::new());
}
