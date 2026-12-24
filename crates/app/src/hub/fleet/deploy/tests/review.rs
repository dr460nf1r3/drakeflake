//! Review changes: a build of the deploy's nodes, then a comparison with what they run.

use std::collections::BTreeSet;

use drakeflake_fleet::{BuildOnTarget, Cut, NotComparable, Review};

use super::super::checks::{Asked, Built};
use super::super::review::{as_review, build_only};
use super::*;

struct Reviewing {
    hub: Arc<Hub>,
    messages: Vec<FleetMsg>,
    found: Reviewed,
}

fn placed_with(nodes: &[(&str, Goal)]) -> Vec<(NodeName, NodeOptions)> {
    nodes
        .iter()
        .map(|(name, goal)| {
            let options = NodeOptions {
                goal: *goal,
                reboot: *goal == Goal::Switch,
                ..NodeOptions::from(&DeployOptions::default())
            };

            (name.parse().unwrap(), options)
        })
        .collect()
}

/// Runs a review of `asked` with the fixture's stub, which never reaches a host.
fn reviewed(asked: &[(&str, Goal)], hive_on_node: &[&str]) -> Reviewing {
    reviewed_with(asked, hive_on_node, UnitList::Skip)
}

fn reviewed_with(asked: &[(&str, Goal)], hive_on_node: &[&str], units: UnitList) -> Reviewing {
    let hub = Arc::new(Hub::default());
    let runs =
        drakeflake_fleet::apply_runs(&build_only(&placed_with(asked)), &DeployOptions::default())
            .unwrap();

    let nodes: Vec<NodeName> = runs.iter().flat_map(|each| each.nodes.clone()).collect();
    let dir = fixture();
    let on_node: BTreeSet<String> = hive_on_node.iter().map(|name| (*name).to_owned()).collect();
    let deploy = Deploy {
        dir: &dir,
        nodes: &nodes,
        runs: &runs,
        records: None,
        hive_on_node: &on_node,
    };

    let told = Told::default();
    let report = told.report();
    let exclusive = Exclusive::detached(&hub);

    let applied = exclusive.apply(&stub(), &deploy, &as_review(&report));
    let found = exclusive.compare_built(&stub(), &deploy, &applied, &report);
    let checks = exclusive.check_built(
        &stub(),
        &Built {
            deploy: &deploy,
            applied: &applied,
        },
        &Asked {
            nodes: &placed_with(asked),
            options: &DeployOptions::default(),
            units,
        },
        &report,
    );

    let messages = told.take();

    Reviewing {
        hub,
        messages,
        found: Reviewed {
            outcome: applied.outcome,
            nodes: found,
            checks,
        },
    }
}

#[test]
fn every_goal_builds_only_and_keys_only_is_left_out() {
    let nodes = build_only(&placed_with(&[
        ("alpha", Goal::Switch),
        ("beta", Goal::Boot),
        ("gamma", Goal::UploadKeys),
    ]));

    let goals: Vec<(&str, Goal, bool)> = nodes
        .iter()
        .map(|(name, options)| (name.as_str(), options.goal, options.reboot))
        .collect();

    assert_eq!(
        goals,
        [("alpha", Goal::Build, false), ("beta", Goal::Build, false)]
    );
}

/// The stub's systems are not in this store, so the review cannot compare them. It never deploys.
#[test]
fn a_review_builds_and_says_what_it_cannot_compare() {
    let Reviewing {
        hub,
        messages,
        found,
    } = reviewed(&[("alpha", Goal::Switch), ("beta", Goal::Switch)], &[]);

    let moved_tags = messages
        .iter()
        .any(|message| matches!(message, FleetMsg::Progress(_)));

    assert_eq!(found.outcome, Outcome::Failed);
    assert_eq!(
        found.nodes["alpha"],
        Review::NotComparable(NotComparable::BuiltMissing)
    );
    assert_eq!(found.nodes["beta"], Review::BuildFailed);
    assert!(!moved_tags, "the review moved the deploy tags");

    let lines = console_lines(&hub);

    assert!(
        lines
            .iter()
            .any(|line| line.ends_with("--on alpha,beta build")),
        "{lines:?}"
    );
    assert!(
        !lines.iter().any(|line| line.ends_with(" switch")),
        "{lines:?}"
    );
}

#[test]
fn a_node_the_hive_builds_on_itself_compares_there() {
    let Reviewing {
        found,
        hub: _,
        messages: _,
    } = reviewed(&[("alpha", Goal::Switch)], &["alpha"]);

    assert_eq!(
        found.nodes["alpha"],
        Review::Changes {
            lines: vec![
                "linux: 6.12.7 → 6.12.8, +12.4 KiB".to_owned(),
                "nginx: 1.26.2 → 1.27.3, +120.4 KiB".to_owned()
            ],
            cut: Cut::Whole,
        }
    );
}

#[test]
fn unsaved_changes_refuse_the_review() {
    let hub = hub_with(Some(local_target(&fixture())));
    hub.set_unsaved_changes(1);
    let review = ReviewRequest {
        deploy: request(&["alpha"]),
        hive_on_node: BTreeSet::new(),
        units: UnitList::Skip,
    };

    assert!(review_deploy(&hub, review).is_err());
    assert!(!hub.operations().is_running());
}

#[test]
fn a_cancel_while_colmena_is_located_is_no_failure() {
    let hub = cancelling_hub();
    let nodes = names(&["alpha"]);
    let deploy = Deploy {
        dir: &fixture(),
        nodes: &nodes,
        runs: &[],
        records: None,
        hive_on_node: &BTreeSet::new(),
    };

    let run = Exclusive::detached(&hub);
    run.request_cancel();
    let report: Report = Arc::new(|_| {});

    let asked = Asked {
        nodes: &[],
        options: &DeployOptions::default(),
        units: UnitList::Ask,
    };

    assert_eq!(run.review(&deploy, &asked, &report), Outcome::Cancelled);
}

#[test]
fn the_units_come_from_a_dry_activation_that_uploads_no_keys() {
    let Reviewing {
        hub,
        found,
        messages: _,
    } = reviewed_with(
        &[("alpha", Goal::Switch), ("beta", Goal::Switch)],
        &[],
        UnitList::Ask,
    );

    let UnitCheck::Changes(units) = &found.checks["alpha"].units else {
        panic!("{:?}", found.checks["alpha"]);
    };

    let lines = console_lines(&hub);

    assert_eq!(units.connection().count(), 1);
    assert_eq!(units.containers().collect::<Vec<_>>(), ["web"]);
    assert_eq!(found.checks["beta"].units, UnitCheck::NotAsked);
    assert!(
        lines
            .iter()
            .any(|line| line.ends_with("--no-keys --on alpha dry-activate")),
        "{lines:?}"
    );
}

/// The row of a failed build reads its error from the progress.
#[test]
fn the_dry_activation_keeps_the_progress_of_the_other_nodes() {
    let Reviewing {
        messages,
        hub: _,
        found: _,
    } = reviewed_with(
        &[("alpha", Goal::Switch), ("beta", Goal::Switch)],
        &[],
        UnitList::Ask,
    );

    let last = messages
        .iter()
        .rev()
        .find_map(|message| {
            if let FleetMsg::ReviewProgress(states) = message {
                Some(states)
            } else {
                None
            }
        })
        .unwrap();

    assert_eq!(last["alpha"], NodeProgress::Done);
    assert!(matches!(last["beta"], NodeProgress::Failed(Some(_))));
}

/// beta builds here, so its dry activation runs first. The stub's beta is offline.
#[test]
fn a_node_whose_dry_activation_never_ran_says_so() {
    let hub = Arc::new(Hub::default());
    let options = DeployOptions::default();
    let own = |place| NodeOptions {
        build_on_target: place,
        ..NodeOptions::from(&options)
    };

    let asked = placed(
        &["alpha", "beta"],
        &[own(BuildOnTarget::Always), own(BuildOnTarget::Never)],
        &options,
    );

    let nodes = names(&["alpha", "beta"]);
    let mut applied = Applied::waiting(&nodes);
    for state in applied.states.values_mut() {
        *state = NodeProgress::Done;
    }

    let checks = Exclusive::detached(&hub).check_built(
        &stub(),
        &Built {
            deploy: &Deploy {
                dir: &fixture(),
                nodes: &nodes,
                runs: &[],
                records: None,
                hive_on_node: &BTreeSet::new(),
            },
            applied: &applied,
        },
        &Asked {
            nodes: &asked,
            options: &options,
            units: UnitList::Ask,
        },
        &Told::default().report(),
    );

    assert!(matches!(checks["beta"].units, UnitCheck::Failed(_)));
    assert_eq!(checks["alpha"].units, UnitCheck::OtherFailed);
}

#[test]
fn a_goal_that_activates_nothing_asks_for_no_units() {
    let Reviewing {
        hub,
        found,
        messages: _,
    } = reviewed_with(&[("alpha", Goal::Boot)], &[], UnitList::Ask);

    assert_eq!(found.checks["alpha"].units, UnitCheck::NotAsked);
    assert!(
        !console_lines(&hub)
            .iter()
            .any(|line| line.contains("dry-activate"))
    );
}
