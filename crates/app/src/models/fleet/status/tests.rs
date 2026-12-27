use drakeflake_fleet::NodeStatus;

use super::super::tests::{ready, status};
use super::*;

const SECTIONS: &str = "@@drakeflake current
/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-nixos-system-alpha-26.05
@@drakeflake profile
/nix/store/1d4icczsczk1b0rszwn0sgin5qkl3hjm-nixos-system-alpha-26.05
@@drakeflake state
running
@@drakeflake version
{\"configurationRevision\":\"4f2c1d0abc\",\"nixpkgsRevision\":\"abcdef0\"}
@@drakeflake disk
Filesystem 1024-blocks Used Available Capacity Mounted on
/dev/vda1 2000 1500 500 75% /";

fn online() -> Reach {
    Reach::Online(Box::new(NodeStatus::from_lines(SECTIONS.lines()).unwrap()))
}

fn flake(commit: &str, dirty: Dirty) -> FlakeRevisions {
    FlakeRevisions {
        commit: Some(commit.to_owned()),
        dirty,
        nixpkgs: Some("abcdef0123456789".to_owned()),
    }
}

fn node(user: &str) -> Node {
    Node {
        name: "beta".to_owned(),
        target_user: Some(user.to_owned()),
        ..Node::default()
    }
}

#[test]
fn online_columns_compare_with_the_flake() {
    let columns = status_columns(
        &node("root"),
        Some(&online()),
        1_797_000_000,
        &flake("4f2c1d0abc", Dirty::No),
    );

    assert_eq!(columns["reach"], "online");
    assert_eq!(columns["state"], "running");
    assert_eq!(columns["test_live"], "yes");
    assert_eq!(columns["commit"], "matches");
    assert_eq!(columns["nixpkgs"], "matches");
    assert_eq!(columns["root_free"], 512_000_i32);
    assert_eq!(columns["nix_free"], -1_i32);
    assert_eq!(columns["uptime"], -1_i32);
    assert_eq!(columns["checked_at"], 1_797_000_000_i64);
    assert_eq!(columns["attention"], true);
}

#[test]
fn commit_states() {
    let clean = flake("4f2c1d0abcdef", Dirty::No);

    assert_eq!(commit_match(None, &clean), "not_recorded");
    assert_eq!(commit_match(Some("4f2c1d0abcdef"), &clean), "matches");
    assert_eq!(commit_match(Some("4f2c1d0abcdef-dirty"), &clean), "dirty");
    assert_eq!(
        commit_match(Some("4f2c1d0abcdef"), &flake("4f2c1d0abcdef", Dirty::Yes)),
        "dirty"
    );
    assert_eq!(commit_match(Some("99999999"), &clean), "differs");
    assert_eq!(
        commit_match(Some("4f2c1d0"), &FlakeRevisions::default()),
        "unknown"
    );
}

#[test]
fn short_revisions_do_not_match_by_accident() {
    assert!(same_revision("abcdef0", "abcdef0123"));
    assert!(!same_revision("abc", "abcdef0123"));
    assert!(!same_revision("abcdef1", "abcdef0123"));
}

#[test]
fn unchecked_and_offline_rows() {
    let unchecked = status_columns(&node("root"), None, 0, &FlakeRevisions::default());

    assert_eq!(unchecked["reach"], "unchecked");
    assert_eq!(unchecked["attention"], false);
    assert!(!unchecked.contains_key("kernel"));

    let offline = status_columns(
        &node("root"),
        Some(&Reach::Offline(Some(
            "ssh: connect to host 192.0.2.12 port 22: No route to host".into(),
        ))),
        5,
        &FlakeRevisions::default(),
    );

    assert_eq!(offline["reach"], "offline");
    assert_eq!(
        offline["detail"],
        "ssh: connect to host 192.0.2.12 port 22: No route to host"
    );
    assert_eq!(offline["attention"], true);
}

#[test]
fn escalation_hint_only_for_a_user_other_than_root() {
    let refused = Reach::Failed(
        Escalation::Refused,
        Some("sudo: a password is required".into()),
    );

    let deploy = status_columns(
        &node("deploy"),
        Some(&refused),
        5,
        &FlakeRevisions::default(),
    );

    let root = status_columns(&node("root"), Some(&refused), 5, &FlakeRevisions::default());

    assert_eq!(deploy["reach"], "failed");
    assert_eq!(deploy["escalation"], true);
    assert_eq!(root["escalation"], false);
}

#[test]
fn a_healthy_node_needs_no_attention() {
    let healthy = SECTIONS.replace(
        "/nix/store/1d4icczsczk1b0rszwn0sgin5qkl3hjm",
        "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil",
    );

    let reach = Reach::Online(Box::new(NodeStatus::from_lines(healthy.lines()).unwrap()));

    assert!(!needs_attention(&reach));
    assert!(needs_attention(&Reach::Offline(None)));
}

/// A check that started before a deploy can end after the check of that deploy.
#[test]
fn an_older_check_that_ends_later_changes_no_row() {
    let mut model = FleetModel::default();
    ready(&mut model);
    let older = status(vec![("alpha", Reach::Offline(None))], None);
    let newer = status(vec![("alpha", online())], None);

    model.handle(newer);
    model.handle(older);

    assert_eq!(model.nodes()[0]["reach"], "online");
}

#[test]
fn a_node_without_a_nixos_system_is_marked() {
    let other = "@@drakeflake current\n@@drakeflake state\nrunning\n@@drakeflake version";
    let reach = Reach::Online(Box::new(NodeStatus::from_lines(other.lines()).unwrap()));
    let columns = status_columns(&node("root"), Some(&reach), 0, &FlakeRevisions::default());

    assert_eq!(columns["state"], "not_nixos");
}
