use super::*;
use crate::status::Escalation;
use crate::testing::{path, status};

const BUILT: &str = "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-nixos-system-alpha";
const OLD: &str = "/nix/store/1d4icczsczk1b0rszwn0sgin5qkl3hjm-nixos-system-alpha";

fn online(status: NodeStatus) -> Reach {
    Reach::Online(Box::new(status))
}

#[test]
fn a_node_that_runs_the_built_system_as_before_is_healthy() {
    let before = status(OLD, "running", &[]);
    let after = online(status(BUILT, "running", &[]));

    assert_eq!(
        health(Some(&before), &after, Some(&path(BUILT))),
        Health::Healthy
    );
}

#[test]
fn a_node_that_runs_another_system_is_unhealthy() {
    let before = status(OLD, "running", &[]);
    let after = online(status(OLD, "running", &[]));

    assert_eq!(
        health(Some(&before), &after, Some(&path(BUILT))),
        Health::Unhealthy(vec![Unhealthy::OtherSystem(Some(path(OLD)))])
    );
}

#[test]
fn an_unknown_built_system_skips_that_rule() {
    let before = status(OLD, "running", &[]);
    let after = online(status(OLD, "running", &[]));

    assert_eq!(health(Some(&before), &after, None), Health::Healthy);
}

#[test]
fn only_units_that_were_not_failed_before_count() {
    let before = status(OLD, "degraded", &["backup.service"]);
    let after = online(status(
        BUILT,
        "degraded",
        &["backup.service", "nginx.service"],
    ));

    assert_eq!(
        health(Some(&before), &after, Some(&path(BUILT))),
        Health::Unhealthy(vec![Unhealthy::NewFailedUnits(vec![
            "nginx.service".parse().unwrap()
        ])])
    );
}

#[test]
fn a_state_that_was_already_degraded_does_not_count_again() {
    let before = status(OLD, "degraded", &["backup.service"]);
    let after = online(status(BUILT, "degraded", &["backup.service"]));

    assert_eq!(
        health(Some(&before), &after, Some(&path(BUILT))),
        Health::Healthy
    );
}

#[test]
fn running_to_degraded_or_maintenance_is_unhealthy() {
    let before = status(OLD, "running", &[]);

    for state in ["degraded", "maintenance"] {
        let after = online(status(BUILT, state, &[]));

        assert_eq!(
            health(Some(&before), &after, Some(&path(BUILT))),
            Health::Unhealthy(vec![Unhealthy::StateWorse(state.to_owned())]),
            "{state}"
        );
    }
}

#[test]
fn without_a_status_from_before_every_failed_unit_and_a_degraded_state_count() {
    let after = online(status(BUILT, "degraded", &["backup.service"]));

    assert_eq!(
        health(None, &after, Some(&path(BUILT))),
        Health::Unhealthy(vec![
            Unhealthy::StateWorse("degraded".to_owned()),
            Unhealthy::NewFailedUnits(vec!["backup.service".parse().unwrap()]),
        ])
    );
}

#[test]
fn offline_failed_and_starting_nodes_are_pending_until_they_settle() {
    let before = status(OLD, "running", &[]);

    for (after, reason) in [
        (Reach::Offline(None), Unhealthy::Offline),
        (
            Reach::Failed(Escalation::NotInvolved, None),
            Unhealthy::CheckFailed,
        ),
        (
            online(status(BUILT, "starting", &[])),
            Unhealthy::StateWorse("starting".to_owned()),
        ),
    ] {
        let found = health(Some(&before), &after, Some(&path(BUILT)));

        assert!(found.is_pending(), "{found:?}");
        assert_eq!(found.settle(), Health::Unhealthy(vec![reason]));
    }

    assert_eq!(Health::Healthy.settle(), Health::Healthy);
}
