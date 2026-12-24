//! Deploys with a real colmena inside `nix/vm-fleet-test.nix`, which runs the steps in order.
//!
//! `lifecycle` in a test name keeps it out of the other VM tests, which skip that word.

#![cfg(test)]

mod deployer;

use core::time::Duration;
use std::collections::BTreeMap;

use drakeflake_fleet::{
    Cut, Expected, Goal, GuardAnswer, GuardRequest, GuardStep, InSync, Journal, JournalRequest,
    NodeProgress, NodeStatus, Reach, Reboot, RemoteDiff, Review, RollbackEnd, RollbackGoal,
    RollbackRecord, StorePath, TestLive,
};

use self::deployer::{Deployer, TIMEOUT, name};

const DOWN_ADDRESS: &str = "192.168.1.9";
const RECORDED_AT: i64 = 1_797_000_000;

fn online(deployer: &Deployer, node: &str) -> NodeStatus {
    match deployer.status(&[node]).remove(node) {
        Some(Reach::Online(status)) => *status,
        other => panic!("{node} is not online: {other:?}"),
    }
}

fn guard(deployer: &Deployer, step: GuardStep<'_>) -> GuardAnswer {
    deployer
        .colmena
        .guard(
            &deployer.context,
            &GuardRequest {
                flake_dir: &deployer.hive,
                nodes: &[name("alpha")],
                ssh_config: Some(&deployer.ssh_config),
            },
            step,
        )
        .remove("alpha")
        .expect("an answer of alpha")
}

/// Copies alpha's system with a dry activation and starts it with a safety timer.
fn activate_guarded(deployer: &Deployer, wait: Duration) -> StorePath {
    let applied = deployer.apply(&["alpha"], Goal::DryActivate);
    assert!(applied.succeeded, "{}", applied.output);

    let built = applied.progress.built().get("alpha").expect("a built path");
    let started = guard(
        deployer,
        GuardStep::Start {
            system: built,
            wait,
        },
    );

    assert!(matches!(started, GuardAnswer::Done(_)), "{started:?}");

    let activated = guard(deployer, GuardStep::Await(TIMEOUT));
    assert!(matches!(activated, GuardAnswer::Done(_)), "{activated:?}");
    built.clone()
}

fn journal_of(deployer: &Deployer, node: &str) -> Journal {
    deployer
        .colmena
        .journal(
            &deployer.context,
            &JournalRequest {
                flake_dir: &deployer.hive,
                node: &name(node),
                unit: &"fleet-probe.service".parse().unwrap(),
                lines: 50,
                timeout: TIMEOUT,
                ssh_config: Some(&deployer.ssh_config),
            },
        )
        .unwrap()
}

#[test]
#[ignore = "needs the deployer of nix/vm-fleet-test.nix"]
fn fleet_lifecycle_step1_node_list() {
    let deployer = Deployer::new();
    let version = deployer.colmena.version(&deployer.context).unwrap();
    assert!(version.is_supported(), "{version}");

    let nodes = deployer
        .colmena
        .nodes(&deployer.context, &deployer.hive)
        .unwrap();

    let [alpha, beta, delta, gamma] = nodes.as_slice() else {
        panic!("the hive has four nodes: {nodes:?}");
    };

    assert_eq!(alpha.name, "alpha");
    assert_eq!(alpha.target().as_deref(), Some("root@192.168.1.1"));
    assert_eq!(alpha.host_name.as_deref(), Some("alpha"));
    assert_eq!(alpha.tags, ["web"]);
    assert_eq!(alpha.keys, ["web.env"]);
    assert!(!alpha.build_on_target);
    assert_eq!(alpha.broken, None);

    assert_eq!(beta.name, "beta");
    assert!(beta.build_on_target);

    assert_eq!(gamma.name, "gamma");
    assert_eq!(gamma.target_host.as_deref(), Some(DOWN_ADDRESS));

    assert_eq!(delta.name, "delta");
    let broken = delta.broken.as_ref().expect("delta throws");
    assert_eq!(
        broken.first_line.as_deref(),
        Some("delta has no address yet")
    );

    let names: Vec<String> = nodes.iter().map(|node| node.name.clone()).collect();
    let expected = deployer
        .colmena
        .expected_systems(&deployer.context, &deployer.hive, &names, None)
        .unwrap();

    assert_eq!(
        expected.get("delta"),
        Some(&Expected::Broken(Some(
            "delta has no system yet".to_owned()
        )))
    );

    for node in ["alpha", "beta", "gamma"] {
        let Some(Expected::System(system)) = expected.get(node) else {
            panic!("{node} has no system: {expected:?}");
        };

        // A path nobody built means the guest evaluates the hive to other systems than the test
        // did, and the deploy would then fail far later in an offline build.
        assert!(
            std::path::Path::new(system.as_str()).exists(),
            "{system} was not built for this test"
        );
    }

    deployer.save("expected.json", &serde_json::to_string(&expected).unwrap());
}

#[test]
#[ignore = "needs the deployer of nix/vm-fleet-test.nix"]
fn fleet_lifecycle_step2_status() {
    let deployer = Deployer::new();
    let mut reach = deployer.status(&["alpha", "gamma"]);

    let Some(Reach::Online(alpha)) = reach.remove("alpha") else {
        panic!("alpha is not online: {reach:?}");
    };

    assert!(alpha.current.is_some(), "{alpha:?}");
    assert_eq!(alpha.test_live(), TestLive::NotLive);
    assert_eq!(alpha.reboot, Reboot::NotNeeded);
    assert!(alpha.kernel.is_some(), "{alpha:?}");
    assert!(alpha.uptime_seconds.is_some(), "{alpha:?}");
    assert!(alpha.state.is_some(), "{alpha:?}");
    assert!(alpha.nixos_version.is_some(), "{alpha:?}");
    assert!(alpha.deployed.is_some(), "{alpha:?}");
    assert!(alpha.root_free.is_some(), "{alpha:?}");
    assert!(alpha.nix_free.is_some(), "{alpha:?}");

    let Some(Reach::Offline(Some(why))) = reach.remove("gamma") else {
        panic!("gamma is not offline: {reach:?}");
    };

    assert!(why.contains(DOWN_ADDRESS), "{why}");
}

#[test]
#[ignore = "needs the deployer of nix/vm-fleet-test.nix"]
fn fleet_lifecycle_step3_deploy() {
    let deployer = Deployer::new();
    let before = online(&deployer, "alpha");
    let record =
        RollbackRecord::from_status(&before, RollbackGoal::Switch, RECORDED_AT).expect("a record");

    deployer.save_record("alpha", record);

    let applied = deployer.apply(&["alpha"], Goal::Switch);

    assert!(applied.succeeded, "{}", applied.output);

    // The progress ends every node of a run that succeeded in done, so this reads it before that.
    assert_eq!(
        applied.steps_of("alpha"),
        [
            "evaluating",
            "building",
            "pushing",
            "keys",
            "activating",
            "done"
        ],
        "{}",
        applied.output
    );

    let built = applied.progress.built().get("alpha").expect("a built path");
    let after = online(&deployer, "alpha");

    assert_eq!(after.current.as_ref(), Some(built));
    assert_eq!(after.profile.as_ref(), Some(built));
    assert_ne!(after.current, before.current);

    let expected: BTreeMap<String, Expected> =
        serde_json::from_str(&deployer.load("expected.json")).unwrap();

    assert_eq!(
        expected["alpha"].compare(after.current.as_ref()),
        InSync::Yes
    );
}

#[test]
#[ignore = "needs the deployer of nix/vm-fleet-test.nix"]
fn fleet_lifecycle_step4_deploy_to_a_node_that_is_down() {
    let deployer = Deployer::new();
    let applied = deployer.apply(&["alpha", "gamma"], Goal::Switch);

    assert!(!applied.succeeded, "{}", applied.output);

    let nodes = applied.progress.nodes();
    assert_eq!(nodes["alpha"], NodeProgress::Done, "{}", applied.output);
    assert!(
        matches!(&nodes["gamma"], NodeProgress::Failed(Some(_))),
        "{:?}\n{}",
        nodes["gamma"],
        applied.output
    );
    assert_eq!(
        applied.steps_of("gamma"),
        ["evaluating", "building", "pushing", "failed"],
        "{}",
        applied.output
    );
}

#[test]
#[ignore = "needs the deployer of nix/vm-fleet-test.nix"]
fn fleet_lifecycle_step5_journal() {
    let deployer = Deployer::new();

    let Journal::Lines { text, cut } = journal_of(&deployer, "alpha") else {
        panic!("alpha has no journal of the probe");
    };

    assert!(text.contains("the fleet probe ran"), "{text}");
    assert!(!text.contains("Succeeded"), "{text}");
    assert_eq!(cut, Cut::Whole);

    assert_eq!(journal_of(&deployer, "gamma"), Journal::Unreachable);
}

#[test]
#[ignore = "needs the deployer of nix/vm-fleet-test.nix"]
fn fleet_lifecycle_step6_rollback() {
    let deployer = Deployer::new();
    let record = deployer.load_record("alpha");
    let gone = RollbackRecord {
        running: "/nix/store/00000000000000000000000000000000-nixos-system-alpha"
            .parse()
            .unwrap(),
        ..record.clone()
    };

    assert_eq!(deployer.roll_back("alpha", &gone), RollbackEnd::SystemGone);
    assert_eq!(
        deployer.roll_back("gamma", &record),
        RollbackEnd::Unreachable
    );
    assert_ne!(
        online(&deployer, "alpha").current.as_ref(),
        Some(&record.running)
    );

    assert_eq!(deployer.roll_back("alpha", &record), RollbackEnd::Succeeded);

    let after = online(&deployer, "alpha");
    assert_eq!(after.current.as_ref(), Some(&record.running));
    assert_eq!(after.profile.as_ref(), Some(&record.boot_default));
}

#[test]
#[ignore = "needs the deployer of nix/vm-fleet-test.nix"]
fn fleet_lifecycle_step7_review_on_the_node() {
    let deployer = Deployer::new();
    let applied = deployer.apply(&["beta"], Goal::Build);

    assert!(applied.succeeded, "{}", applied.output);
    let built = applied.progress.built().get("beta").expect("a built path");
    let running = online(&deployer, "beta").current.expect("a system");

    let found = deployer.colmena.review_on_node(
        &deployer.context,
        &RemoteDiff {
            flake_dir: &deployer.hive,
            node: &name("beta"),
            running: &running,
            built,
            timeout: TIMEOUT,
            ssh_config: Some(&deployer.ssh_config),
        },
    );

    let Review::Changes { lines, cut: _ } = found else {
        panic!("beta is not compared: {found:?}");
    };

    assert!(
        lines.iter().any(|line| line.starts_with("hello: ")),
        "{lines:?}"
    );
}

#[test]
#[ignore = "needs the deployer of nix/vm-fleet-test.nix"]
fn fleet_lifecycle_step8_a_node_without_an_answer_goes_back() {
    let deployer = Deployer::new();
    let before = online(&deployer, "alpha");

    let built = activate_guarded(&deployer, Duration::from_secs(1));
    let returned = guard(&deployer, GuardStep::Back(TIMEOUT));
    let after = online(&deployer, "alpha");

    assert!(matches!(returned, GuardAnswer::Done(_)), "{returned:?}");
    assert_ne!(before.current.as_ref(), Some(&built));
    assert_eq!(after.current, before.current);
    assert_eq!(after.profile, before.profile);
}

#[test]
#[ignore = "needs the deployer of nix/vm-fleet-test.nix"]
fn fleet_lifecycle_step9_a_healthy_node_keeps_the_new_system() {
    let deployer = Deployer::new();
    let built = activate_guarded(&deployer, Duration::from_mins(20));

    let live = online(&deployer, "alpha");
    assert_eq!(live.current.as_ref(), Some(&built));
    assert_eq!(live.test_live(), TestLive::Live);

    let kept = guard(&deployer, GuardStep::Keep);
    assert!(matches!(kept, GuardAnswer::Done(_)), "{kept:?}");
    assert_eq!(online(&deployer, "alpha").profile.as_ref(), Some(&built));
}
