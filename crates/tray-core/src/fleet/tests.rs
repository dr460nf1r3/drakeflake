use std::collections::BTreeMap;
use std::sync::Mutex;

use drakeflake_fleet::{Escalation, Observed, Reach, parse_nodes};

use super::*;

const NODES: &str = r#"{"alpha":{"targetHost":"192.0.2.10"},"beta":{"targetHost":"192.0.2.11"}}"#;
const INFRA: &str = "/srv/infra";
const HOME: &str = "/home/user/my flake";

fn checked(reach: &[(&str, Reach)]) -> Checked {
    let nodes = parse_nodes(NODES).unwrap();
    let reach: BTreeMap<String, Reach> = reach
        .iter()
        .map(|(name, reach)| ((*name).to_owned(), reach.clone()))
        .collect();

    Checked {
        nodes: nodes.len(),
        alerts: Alerts::of(Observed {
            nodes: &nodes,
            reach: &reach,
            expected: None,
        }),
    }
}

fn offline(node: &str) -> Checked {
    checked(&[(node, Reach::Offline(None))])
}

fn round(flakes: Vec<(&str, Result<Checked, FleetProblem>)>) -> Round {
    flakes
        .into_iter()
        .map(|(folder, result)| (folder.to_owned(), result))
        .collect()
}

/// Every notification as `summary | body`.
fn notified(before: &FleetState, now: &FleetState) -> Vec<String> {
    let sent = Mutex::new(Vec::new());

    report_fleet(before, now, |summary, body| {
        sent.lock().unwrap().push(format!("{summary} | {body}"));
    });

    sent.into_inner().unwrap()
}

#[test]
fn two_flakes_are_kept_apart_by_folder() {
    let state = FleetState::default().after(round(vec![
        (INFRA, Ok(offline("alpha"))),
        (
            HOME,
            Ok(checked(&[(
                "alpha",
                Reach::Failed(Escalation::Refused, None),
            )])),
        ),
    ]));

    assert_eq!(
        notified(&FleetState::default(), &state),
        [
            "Fleet my flake: 1 node needs attention | alpha: status check failed",
            "Fleet infra: 1 node needs attention | alpha: offline",
        ]
    );
    assert_eq!(
        state.notes(),
        [
            "Fleet my flake: alpha: status check failed",
            "Fleet infra: alpha: offline",
        ]
    );

    let later = state.after(round(vec![
        (INFRA, Ok(offline("alpha"))),
        (HOME, Ok(checked(&[]))),
    ]));

    assert!(
        notified(&state, &later).is_empty(),
        "a fixed node in one flake is not news, and the other flake did not change"
    );
}

#[test]
fn an_unchanged_state_notifies_once() {
    let first = FleetState::default().after(round(vec![(INFRA, Ok(offline("beta")))]));
    let second = first.after(round(vec![(INFRA, Ok(offline("beta")))]));

    assert_eq!(notified(&FleetState::default(), &first).len(), 1);
    assert_eq!(notified(&first, &second), Vec::<String>::new());
    assert_eq!(first, second);
    assert!(second.needs_attention());
}

#[test]
fn a_new_finding_on_a_known_flake_is_news() {
    let first = FleetState::default().after(round(vec![(INFRA, Ok(offline("beta")))]));
    let second = first.after(round(vec![(
        INFRA,
        Ok(checked(&[
            ("alpha", Reach::Offline(None)),
            ("beta", Reach::Offline(None)),
        ])),
    )]));

    assert_eq!(
        notified(&first, &second),
        ["Fleet infra: 1 node needs attention | alpha: offline"]
    );
}

#[test]
fn a_failed_check_notifies_once_and_keeps_the_known_findings() {
    let known = FleetState::default().after(round(vec![(INFRA, Ok(offline("beta")))]));
    let failed = known.after(round(vec![(
        INFRA,
        Err(FleetProblem::Colmena(drakeflake_fleet::FleetError::Failed(
            "alpha has no system yet".to_owned(),
        ))),
    )]));

    let failed_again = failed.after(round(vec![(INFRA, Err(FleetProblem::Missing))]));
    let still_failed = failed_again.after(round(vec![(INFRA, Err(FleetProblem::Missing))]));
    let works = still_failed.after(round(vec![(INFRA, Ok(offline("beta")))]));

    assert_eq!(
        notified(&known, &failed),
        ["Fleet infra not checked | colmena failed:\nalpha has no system yet"]
    );
    assert_eq!(notified(&failed, &failed_again).len(), 1, "another reason");
    assert_eq!(notified(&failed_again, &still_failed), Vec::<String>::new());
    assert!(
        notified(&still_failed, &works).is_empty(),
        "beta was offline before the failures"
    );
    assert_eq!(failed.notes()[1], "Fleet infra: beta: offline");
}

#[test]
fn a_flake_whose_switch_went_off_is_dropped() {
    let both = FleetState::default().after(round(vec![
        (INFRA, Ok(offline("beta"))),
        (HOME, Ok(offline("beta"))),
    ]));

    let one = both.after(round(vec![(HOME, Ok(offline("beta")))]));

    assert_eq!(one.notes(), ["Fleet my flake: beta: offline"]);
    assert!(FleetState::default().after(Round::new()).is_empty());
}

#[test]
fn a_long_list_names_the_rest_as_a_count() {
    let lines = shown((1_u8..=9).map(|n| format!("node{n}: offline")), 9).collect::<Vec<_>>();

    assert_eq!(lines.len(), SHOWN_NODES + 1);
    assert_eq!(lines.last().map(String::as_str), Some("and 3 more"));
}

#[test]
fn check_once_lines_name_each_flake_and_fail_on_an_error() {
    let state = FleetState::default().after(round(vec![
        (INFRA, Ok(checked(&[]))),
        (HOME, Err(FleetProblem::NotRead)),
    ]));

    let (lines, failed) = state.once_lines();

    assert!(failed);
    assert_eq!(lines[1], "fleet infra: 2 nodes, no problems");
    assert!(lines[0].starts_with("fleet my flake: error: The tray checks this hive"));

    let (only_findings, any_failed) = FleetState::default()
        .after(round(vec![(INFRA, Ok(offline("alpha")))]))
        .once_lines();

    assert!(!any_failed);
    assert_eq!(only_findings, ["fleet infra: alpha: offline"]);
}
