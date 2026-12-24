use drakeflake_fleet::{NodeStatus, Verdict};

use super::super::tests::{ready, status};
use super::*;
use crate::hub::fleet::{FleetMsg, FleetProblem, Reload, Systems};

const RUNNING: &str = "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-nixos-system-alpha";
const FLAKE: &str = "/nix/store/1d4icczsczk1b0rszwn0sgin5qkl3hjm-nixos-system-alpha";

fn running(path: &str) -> Reach {
    let sections = format!("@@drakeflake current\n{path}\n@@drakeflake state\nrunning");

    Reach::Online(Box::new(NodeStatus::from_lines(sections.lines()).unwrap()))
}

fn systems(origin: Origin, alpha: Expected) -> FleetMsg {
    FleetMsg::Systems(FleetSystems {
        compared: Compared::Done(Systems::from([
            ("alpha".to_owned(), alpha),
            (
                "gamma".to_owned(),
                Expected::Broken(Some("gamma has no system yet".to_owned())),
            ),
        ])),
        verdicts: std::collections::BTreeMap::new(),
        origin,
    })
}

fn model() -> FleetModel {
    let mut model = FleetModel::default();
    ready(&mut model);
    model
}

#[test]
fn rows_have_no_sync_column_before_a_comparison() {
    let model = model();

    let nodes = model.nodes();
    assert_eq!(nodes[0]["in_sync"], "");
    assert_eq!(nodes[0]["expected"], "");
    assert!(!model.comparing());
}

#[test]
fn a_node_that_runs_the_flake_system_is_in_sync() {
    let mut model = model();

    model.handle(status(vec![("alpha", running(FLAKE))], None));
    model.handle(systems(Origin::User, Expected::from_path(FLAKE)));

    let nodes = model.nodes();
    assert_eq!(nodes[0]["in_sync"], "yes");
    assert_eq!(nodes[0]["expected"], FLAKE);
    assert_eq!(model.attention_count(), 0_i32);
}

#[test]
fn another_running_system_is_out_of_sync_and_counts_for_the_badge() {
    let mut model = model();

    model.handle(status(vec![("alpha", running(RUNNING))], None));
    model.handle(systems(Origin::User, Expected::from_path(FLAKE)));

    assert_eq!(model.nodes()[0]["in_sync"], "no");
    assert_eq!(model.attention_count(), 1_i32);
}

#[test]
fn a_node_that_does_not_evaluate_keeps_its_own_state() {
    let mut model = model();

    model.handle(status(vec![("alpha", running(FLAKE))], None));
    model.handle(systems(Origin::User, Expected::from_path(FLAKE)));

    let nodes = model.nodes();
    assert_eq!(nodes[0]["in_sync"], "yes");
    assert_eq!(nodes[1]["in_sync"], "not_evaluated");
    assert_eq!(nodes[1]["expected_error"], "gamma has no system yet");
    assert_eq!(model.attention_count(), 0_i32);
}

#[test]
fn an_unchecked_or_offline_node_is_unknown() {
    let mut model = model();

    model.handle(systems(Origin::Cache, Expected::from_path(FLAKE)));
    assert_eq!(model.nodes()[0]["in_sync"], "unknown");

    model.handle(status(vec![("alpha", Reach::Offline(None))], None));
    assert_eq!(model.nodes()[0]["in_sync"], "unknown");
}

#[test]
fn a_failed_comparison_keeps_the_last_systems_and_names_the_problem() {
    let mut model = model();
    model.handle(systems(Origin::User, Expected::from_path(FLAKE)));

    model.handle(FleetMsg::Systems(FleetSystems {
        compared: Compared::Failed(FleetProblem::Missing),
        verdicts: std::collections::BTreeMap::new(),
        origin: Origin::User,
    }));

    assert!(model.compare_message().contains("colmena is not installed"));
    assert_eq!(model.nodes()[0]["expected"], FLAKE);
}

#[test]
fn a_new_node_list_or_load_drops_the_systems() {
    let mut model = model();
    model.handle(systems(Origin::User, Expected::from_path(FLAKE)));

    ready(&mut model);
    assert_eq!(model.nodes()[0]["in_sync"], "");

    model.handle(systems(Origin::User, Expected::from_path(FLAKE)));
    model.handle(FleetMsg::Reset(Reload::OtherFlake));
    assert!(model.expected.is_empty());
}

/// The answer was about the commits of the old list.
#[test]
fn a_new_node_list_drops_the_answers_about_the_commits() {
    let mut model = model();
    model.verdicts.insert(
        "alpha".to_owned(),
        Verdict {
            commit: "4f2c1d0".to_owned(),
            effect: Effect::Same,
        },
    );

    ready(&mut model);

    assert!(model.verdicts.is_empty());
}

#[test]
fn a_comparison_needs_a_ready_node_list() {
    let mut model = FleetModel::default();

    assert_eq!(model.compare(), "");
    assert!(!model.comparing());
    assert_eq!(model.asked, Asked::No);
}

#[test]
fn a_deploy_compares_again_only_after_the_user_asked() {
    let mut model = model();
    model.handle(systems(Origin::Cache, Expected::from_path(FLAKE)));

    assert_eq!(model.compare_after_deploy(), "");

    // The test hub has no loaded flake, so a started comparison names that instead of running.
    let asked = model.compare();
    assert_ne!(asked, "");

    model.asked = Asked::Yes;
    assert_eq!(model.compare_after_deploy(), asked);
}

#[test]
fn cancel_without_a_comparison_does_nothing() {
    let model = model();

    model.cancel_compare();

    assert!(!model.comparing());
}

/// The comparison evaluates the hive as it was before, so its result does not fit the new list.
#[test]
fn reading_the_hive_again_cancels_the_comparison_and_drops_its_result() {
    let mut model = model();
    let token = drakeflake_exec::CancelToken::new();
    model.comparing = Some(token.clone());

    model.reload();
    assert!(token.is_cancelled());
    assert!(model.comparing(), "it runs until its result arrives");

    ready(&mut model);
    model.handle(systems(Origin::User, Expected::from_path(FLAKE)));

    assert!(!model.comparing());
    assert_eq!(model.nodes()[0]["in_sync"], "");
}

/// With a recorded commit every commit changes the system, so the paths alone always differ.
#[test]
fn a_node_whose_newer_commits_change_nothing_needs_no_deploy() {
    let mut model = model();
    let sections = format!(
        "@@drakeflake current\n{RUNNING}\n@@drakeflake state\nrunning\n@@drakeflake version\n{{\"configurationRevision\":\"4f2c1d0\"}}"
    );

    let reach = Reach::Online(Box::new(NodeStatus::from_lines(sections.lines()).unwrap()));

    let compared = |commit: &str| {
        FleetMsg::Systems(FleetSystems {
            compared: Compared::Done(Systems::from([(
                "alpha".to_owned(),
                Expected::from_path(FLAKE),
            )])),
            verdicts: std::collections::BTreeMap::from([(
                "alpha".to_owned(),
                Verdict {
                    commit: commit.to_owned(),
                    effect: Effect::Same,
                },
            )]),
            origin: Origin::User,
        })
    };

    model.handle(status(vec![("alpha", reach)], None));
    model.handle(compared("4f2c1d0"));
    assert_eq!(model.nodes()[0]["in_sync"], "same");
    assert_eq!(model.attention_count(), 0_i32);

    model.handle(compared("aaaaaaa"));
    assert_eq!(model.nodes()[0]["in_sync"], "no");
}
