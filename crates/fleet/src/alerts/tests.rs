use super::*;
use crate::node::parse_nodes;
use crate::status::Escalation;
use crate::testing::{path, status};

const RUNS: &str = "/nix/store/1d4icczsczk1b0rszwn0sgin5qkl3hjm-nixos-system-alpha";
const FLAKE: &str = "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-nixos-system-alpha";
const HIVE: &str = r#"{
  "alpha": { "targetHost": "192.0.2.10" },
  "beta": { "targetHost": "192.0.2.11" },
  "gamma": { "targetHost": "192.0.2.12" },
  "delta": { "broken": {} }
}"#;

fn online(state: &str, units: &[&str]) -> Reach {
    Reach::Online(Box::new(status(RUNS, state, units)))
}

fn alerts(reach: &[(&str, Reach)], expected: Option<&BTreeMap<String, Expected>>) -> Alerts {
    let nodes = parse_nodes(HIVE).unwrap();
    let reach: BTreeMap<String, Reach> = reach
        .iter()
        .map(|(name, reach)| ((*name).to_owned(), reach.clone()))
        .collect();

    Alerts::of(Observed {
        nodes: &nodes,
        reach: &reach,
        expected,
    })
}

fn lines(alerts: &Alerts) -> Vec<String> {
    alerts.lines().collect()
}

#[test]
fn a_running_node_in_sync_has_no_findings() {
    let expected = BTreeMap::from([("alpha".to_owned(), Expected::System(path(RUNS)))]);
    let found = alerts(&[("alpha", online("running", &[]))], Some(&expected));

    assert_eq!(lines(&found), ["delta: does not evaluate"]);
}

#[test]
fn every_kind_of_finding_is_named_per_node() {
    let expected = BTreeMap::from([
        ("alpha".to_owned(), Expected::System(path(FLAKE))),
        ("gamma".to_owned(), Expected::Broken(None)),
    ]);

    let found = alerts(
        &[
            (
                "alpha",
                online("degraded", &["nginx.service", "acme.service"]),
            ),
            ("beta", Reach::Offline(Some("timed out".to_owned()))),
            ("gamma", Reach::Failed(Escalation::Refused, None)),
        ],
        Some(&expected),
    );

    assert_eq!(found.node_count(), 4);
    assert_eq!(
        lines(&found),
        [
            "alpha: degraded, out of sync with the flake, failed units acme.service, nginx.service",
            "beta: offline",
            "delta: does not evaluate",
            "gamma: does not evaluate, status check failed",
        ]
    );
}

#[test]
fn without_a_stored_comparison_no_node_is_out_of_sync() {
    let found = alerts(&[("alpha", online("running", &[]))], None);

    assert_eq!(found.node_count(), 1, "only delta");
}

#[test]
fn an_unchecked_node_has_no_findings_beyond_its_evaluation() {
    assert_eq!(lines(&alerts(&[], None)), ["delta: does not evaluate"]);
}

#[test]
fn one_failed_unit_reads_as_one() {
    let found = alerts(&[("alpha", online("running", &["nginx.service"]))], None);

    assert_eq!(
        lines(&found),
        ["alpha: nginx.service failed", "delta: does not evaluate"]
    );
}

#[test]
fn only_findings_the_last_check_did_not_have_are_new() {
    let before = alerts(
        &[
            ("alpha", online("running", &["nginx.service"])),
            ("beta", Reach::Offline(None)),
        ],
        None,
    );

    let now = alerts(
        &[
            (
                "alpha",
                online("running", &["nginx.service", "acme.service"]),
            ),
            ("beta", Reach::Offline(None)),
        ],
        None,
    );

    assert_eq!(
        lines(&now.new_since(&before)),
        ["alpha: acme.service failed"]
    );
    assert!(
        now.new_since(&now).is_empty(),
        "an unchanged state is not new"
    );
    assert!(
        before.new_since(&now).is_empty(),
        "a fixed unit is not news"
    );
    assert_eq!(now.new_since(&Alerts::default()), now);
}
