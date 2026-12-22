use super::super::{Reboot, TestLive};
use super::*;

const RUN: &str = " INFO Using flake: path:/flake
alpha |
 beta |
alpha | @@drakeflake kernel
 beta | ssh: connect to host 192.0.2.12 port 2222: Connection timed out
alpha | 6.12.8
alpha | @@drakeflake end
alpha | Succeeded
 beta | Failed: Child process exited with error code: 255
ERROR -----
ERROR Operation failed with error: Exec failed on 1 hosts
gamma | not selected";

fn names(names: &[&str]) -> Vec<NodeName> {
    names.iter().map(|name| name.parse().unwrap()).collect()
}

#[test]
fn lines_are_split_by_node_prefix() {
    let nodes = nodes_in(RUN, &names(&["alpha", "beta"]));

    assert_eq!(
        nodes["alpha"],
        [
            "",
            "@@drakeflake kernel",
            "6.12.8",
            "@@drakeflake end",
            "Succeeded"
        ]
    );
    assert_eq!(nodes["beta"].len(), 3);
    assert!(!nodes.contains_key("gamma"));
    assert!(!nodes.contains_key("ERROR"));
}

#[test]
fn an_online_node_carries_its_status() {
    let nodes = nodes_in(RUN, &names(&["alpha", "beta"]));

    let Reach::Online(status) = reach_of(&nodes["alpha"]) else {
        panic!("alpha is not online");
    };

    assert_eq!(status.kernel.as_deref(), Some("6.12.8"));
}

#[test]
fn exit_255_is_offline_with_ssh_reason() {
    let nodes = nodes_in(RUN, &names(&["alpha", "beta"]));

    assert_eq!(
        reach_of(&nodes["beta"]),
        Reach::Offline(Some(
            "ssh: connect to host 192.0.2.12 port 2222: Connection timed out".into()
        ))
    );
}

#[test]
fn a_node_without_lines_did_not_answer() {
    assert_eq!(reach_of(&[]), Reach::Offline(None));
}

/// ssh that dies while the script prints leaves sections behind, but no `end`.
#[test]
fn a_connection_lost_during_the_script_is_not_online() {
    let lost = [
        "@@drakeflake current",
        "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-nixos-system-alpha",
        "Connection to 192.0.2.11 closed by remote host.",
        "Failed: Child process exited with error code: 255",
    ];

    assert_eq!(
        reach_of(&lost),
        Reach::Offline(Some(
            "Connection to 192.0.2.11 closed by remote host.".into()
        ))
    );

    let killed = [
        "@@drakeflake current",
        "Failed: Child process exited with error code: 137",
    ];

    assert_eq!(
        reach_of(&killed),
        Reach::Failed(Escalation::NotInvolved, None)
    );
}

#[test]
fn a_script_that_reached_its_end_is_online_whatever_follows() {
    let lines = [
        "@@drakeflake kernel",
        "6.12.8",
        "@@drakeflake end",
        "Failed: Child process exited with error code: 255",
    ];

    assert!(matches!(reach_of(&lines), Reach::Online(_)));
}

#[test]
fn other_codes_mean_reached_but_failed() {
    let lines = [
        "",
        "sh: 1: syntax error",
        "Failed: Child process exited with error code: 2",
    ];

    assert_eq!(
        reach_of(&lines),
        Reach::Failed(Escalation::NotInvolved, Some("sh: 1: syntax error".into()))
    );
}

#[test]
fn a_sudo_refusal_is_named() {
    let lines = [
        "sudo: a terminal is required to read the password",
        "Failed: Child process exited with error code: 1",
    ];

    assert!(matches!(
        reach_of(&lines),
        Reach::Failed(Escalation::Refused, _)
    ));
}

#[test]
fn output_per_node_is_capped() {
    let line = format!("alpha | {}\n", "x".repeat(1000));
    let flood = line.repeat(200);

    let nodes = nodes_in(&flood, &names(&["alpha"]));

    assert!(nodes["alpha"].len() < 70);
}

#[test]
fn a_hostile_label_is_not_a_node() {
    let nodes = nodes_in("alpha,beta | @@drakeflake kernel\n", &names(&["alpha"]));

    assert!(nodes.is_empty());
}

/// The self-test reads the hive fixture's colmena stub, so its recorded output must parse here.
#[test]
fn the_selftest_stub_has_one_node_online_and_one_offline() {
    let stub = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/hiveflake/stub/colmena"
    );

    let output = std::process::Command::new("sh")
        .args([
            stub,
            "--color",
            "never",
            "exec",
            "--verbose",
            "--on",
            "alpha,beta",
            "--",
            "'sh'",
        ])
        .output()
        .unwrap();

    let stderr = String::from_utf8(output.stderr).unwrap();

    let nodes = nodes_in(&stderr, &names(&["alpha", "beta"]));

    let Reach::Online(alpha) = reach_of(&nodes["alpha"]) else {
        panic!("alpha is not online: {stderr}");
    };

    assert_eq!(alpha.state.as_deref(), Some("degraded"));
    assert_eq!(alpha.failed_units.len(), 1);
    assert_eq!(alpha.test_live(), TestLive::Live);
    assert_eq!(alpha.reboot, Reboot::Needed);
    assert_eq!(alpha.kernel.as_deref(), Some("6.12.8"));
    assert_eq!(alpha.revision, None);
    assert_eq!(alpha.root_free, Some(20_576_368));
    assert!(matches!(reach_of(&nodes["beta"]), Reach::Offline(Some(_))));
}
