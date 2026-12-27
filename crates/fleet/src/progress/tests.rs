mod activation;

use super::*;

/// The plain lines of a switch of two nodes in the formats of the spike report.
const SWITCH: &str = r#" INFO Using flake: path:/flake
(...) | Evaluating alpha and beta
(...) | Evaluated alpha and beta
alpha | Building alpha
alpha | these 2 derivations will be built:
alpha | Built "/nix/store/1d4icczsczk1b0rszwn0sgin5qkl3hjm-nixos-system-alpha"
alpha | Pushing system closure
alpha | copying path '/nix/store/abc-etc' to 'ssh://root@192.0.2.11'
alpha | Pushed system closure
alpha | Uploading pre-activation keys...
alpha | Activating system profile
alpha | activating the configuration...
alpha | Activation successful
 beta | Building beta
 beta | Build failed: Child process exited with error code: 255
ERROR -----
ERROR Operation failed with error: Child process exited with error code: 1"#;

fn progress(names: &[&str]) -> Progress {
    let names: Vec<NodeName> = names.iter().map(|name| name.parse().unwrap()).collect();
    Progress::new(&names)
}

fn state<'a>(progress: &'a Progress, node: &str) -> &'a NodeProgress {
    &progress.nodes()[node]
}

fn feed(progress: &mut Progress, output: &str) {
    for line in output.lines() {
        progress.observe(line);
    }
}

#[test]
fn every_node_waits_until_the_first_line() {
    let progress = progress(&["alpha", "beta"]);

    assert_eq!(state(&progress, "alpha"), &NodeProgress::Waiting);
    assert_eq!(state(&progress, "beta"), &NodeProgress::Waiting);
}

#[test]
fn a_chunk_evaluates_every_waiting_node_until_its_own_build_line() {
    let mut progress = progress(&["alpha", "beta"]);

    assert!(progress.observe("(...) | Evaluating alpha and beta"));
    assert!(progress.observe("alpha | Building alpha"));

    assert_eq!(state(&progress, "alpha"), &NodeProgress::Building);
    assert_eq!(state(&progress, "beta"), &NodeProgress::Evaluating);
}

#[test]
fn each_state_follows_its_exact_text() {
    let mut progress = progress(&["alpha"]);

    for (line, expected) in [
        ("alpha | Evaluating alpha", NodeProgress::Evaluating),
        ("alpha | Building alpha", NodeProgress::Building),
        ("alpha | Pushing system closure", NodeProgress::Pushing),
        ("alpha | Uploading keys", NodeProgress::Keys),
        (
            "alpha | Checking remote profile...",
            NodeProgress::Activating,
        ),
        ("alpha | Waiting for reboot", NodeProgress::Rebooting),
        ("alpha | Will be activated next boot", NodeProgress::Done),
    ] {
        progress.observe(line);
        assert_eq!(state(&progress, "alpha"), &expected, "{line}");
    }
}

#[test]
fn build_logs_with_the_node_label_change_nothing() {
    let mut progress = progress(&["alpha"]);
    progress.observe("alpha | Building alpha");

    for line in [
        "alpha | building '/nix/store/abc-Activation successful.drv'...",
        "alpha | Activation successful, or so the log says",
        "alpha | Building alphabet",
        "alpha | Pushed system closure to the cache",
    ] {
        assert!(!progress.observe(line), "{line}");
    }

    assert_eq!(state(&progress, "alpha"), &NodeProgress::Building);
}

#[test]
fn lines_of_other_nodes_and_tracing_lines_are_ignored() {
    let mut progress = progress(&["alpha"]);

    assert!(!progress.observe(" INFO Using flake: path:/flake"));
    assert!(!progress.observe("gamma | Activation successful"));
    assert!(!progress.observe("ERROR Failed to complete job on alpha"));
    assert_eq!(state(&progress, "alpha"), &NodeProgress::Waiting);
}

#[test]
fn a_switch_reads_done_for_one_node_and_failed_for_the_other() {
    let mut progress = progress(&["alpha", "beta"]);
    feed(&mut progress, SWITCH);

    assert_eq!(state(&progress, "alpha"), &NodeProgress::Done);
    assert_eq!(
        state(&progress, "beta"),
        &NodeProgress::Failed(Some("Child process exited with error code: 255".to_owned()))
    );
}

#[test]
fn a_failed_node_keeps_its_first_failure() {
    let mut progress = progress(&["alpha"]);

    progress.observe("alpha | Activation failed: switch-to-configuration exited with 4");
    assert!(!progress.observe("alpha | Failed: text of a log"));
    assert!(!progress.observe("alpha | restarting nginx.service"));

    assert_eq!(
        state(&progress, "alpha"),
        &NodeProgress::Failed(Some("switch-to-configuration exited with 4".to_owned()))
    );
}

/// A unit or a build may print a line that reads like a failure of colmena, and the job goes on.
#[test]
fn a_log_line_that_reads_like_a_failure_does_not_stick() {
    let mut progress = progress(&["alpha"]);

    for (line, failed) in [
        ("alpha | Building alpha", false),
        ("alpha | Failed: 0, Passed: 12", true),
        ("alpha | Pushing system closure", false),
        ("alpha | Failed: to reach the cache, trying again", true),
        ("alpha | Activation successful", false),
    ] {
        progress.observe(line);
        assert_eq!(
            matches!(state(&progress, "alpha"), NodeProgress::Failed(_)),
            failed,
            "{line}"
        );
    }

    assert_eq!(state(&progress, "alpha"), &NodeProgress::Done);
}

/// colmena uploads the post-activation keys after the activation, so that can still fail.
#[test]
fn keys_that_fail_after_the_activation_fail_the_node() {
    let mut progress = progress(&["alpha", "beta"]);

    feed(
        &mut progress,
        "alpha | Activation successful\nalpha | Uploading post-activation keys...\nalpha | Key upload failed: Child process exited with error code: 1\n beta | Activation successful\n beta | Uploading keys",
    );
    progress.finish(RunEnd::Failed);

    assert_eq!(
        state(&progress, "alpha"),
        &NodeProgress::Failed(Some("Child process exited with error code: 1".to_owned()))
    );
    assert_eq!(state(&progress, "beta"), &NodeProgress::Done);
}

#[test]
fn an_evaluation_failure_of_a_chunk_fails_every_node_it_evaluated() {
    let mut progress = progress(&["alpha", "beta"]);

    progress.observe("(...) | Evaluating alpha and beta");
    progress.observe("(...) | Evaluation failed: error: attribute 'x' missing");

    assert_eq!(
        state(&progress, "beta"),
        &NodeProgress::Failed(Some("error: attribute 'x' missing".to_owned()))
    );
}

#[test]
fn the_exit_code_decides_and_unfinished_nodes_stop() {
    let mut succeeded = progress(&["alpha", "beta"]);
    succeeded.observe("alpha | Build failed: odd text");
    succeeded.finish(RunEnd::Succeeded);

    assert!(
        succeeded
            .nodes()
            .values()
            .all(|state| *state == NodeProgress::Done)
    );

    let mut cancelled = progress(&["alpha", "beta"]);
    cancelled.observe("alpha | Activation successful");
    cancelled.observe("beta | Building beta");
    cancelled.finish(RunEnd::Cancelled);

    assert_eq!(state(&cancelled, "alpha"), &NodeProgress::Done);
    assert_eq!(state(&cancelled, "beta"), &NodeProgress::Stopped);
}

#[test]
fn hostile_failure_text_loses_its_control_characters() {
    let mut progress = progress(&["alpha"]);

    progress.observe("alpha | Failed: \u{1b}[31mred\u{7}");

    assert_eq!(
        state(&progress, "alpha"),
        &NodeProgress::Failed(Some("red".to_owned()))
    );
}

/// The self-test reads the hive fixture's colmena stub, so its recorded apply output must parse here.
#[test]
fn the_selftest_stub_deploys_alpha_and_fails_beta() {
    let stub = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/hiveflake/stub/colmena"
    );

    let names: Vec<NodeName> = ["alpha", "beta"].map(|name| name.parse().unwrap()).into();
    let args = crate::deploy::apply_args(&names, &crate::DeployOptions::default()).unwrap();
    let output = std::process::Command::new(stub)
        .args(&args)
        .output()
        .unwrap();

    let mut progress = Progress::new(&names);
    feed(&mut progress, &String::from_utf8_lossy(&output.stderr));

    assert_eq!(output.status.code(), Some(1_i32));
    assert_eq!(state(&progress, "alpha"), &NodeProgress::Done);
    assert!(matches!(
        state(&progress, "beta"),
        NodeProgress::Failed(Some(_))
    ));
}

#[test]
fn the_built_system_of_each_node_is_kept() {
    let mut progress = progress(&["alpha", "beta"]);
    feed(&mut progress, SWITCH);
    progress.observe(r#" beta | Built "/nix/store/4c7lggagsgzn3d3rsyzq3sgin5qkl3hj-nixos-system-beta" on target node"#);

    assert_eq!(
        progress.built()["alpha"].as_str(),
        "/nix/store/1d4icczsczk1b0rszwn0sgin5qkl3hjm-nixos-system-alpha"
    );
    assert_eq!(
        progress.built()["beta"].as_str(),
        "/nix/store/4c7lggagsgzn3d3rsyzq3sgin5qkl3hj-nixos-system-beta"
    );
}

#[test]
fn a_built_line_that_is_not_a_store_path_is_left_out() {
    let mut progress = progress(&["alpha"]);
    progress.observe(r#"alpha | Built "/nix/store/../../etc/passwd""#);
    progress.observe(r#"alpha | Built "/tmp/x""#);
    progress.observe(
        r#"gamma | Built "/nix/store/1d4icczsczk1b0rszwn0sgin5qkl3hjm-nixos-system-alpha""#,
    );

    assert!(progress.built().is_empty());
}

#[test]
fn a_node_that_never_started_is_final() {
    let skipped = NodeProgress::NotStarted(Skipped::EarlierRunFailed);

    assert_eq!(skipped.word(), "not_started");
    assert!(skipped.is_final());
}

/// colmena's keys-only goal runs no evaluation, build or activation job.
#[test]
fn a_keys_only_run_goes_from_waiting_through_keys_to_done() {
    let mut progress = progress(&["alpha", "beta"]);

    feed(
        &mut progress,
        "alpha | Uploading keys\n beta | Uploading keys\nalpha | Uploaded keys\n beta | Key upload failed: Child process exited with error code: 255",
    );

    assert_eq!(state(&progress, "alpha"), &NodeProgress::Done);
    assert_eq!(
        state(&progress, "beta"),
        &NodeProgress::Failed(Some("Child process exited with error code: 255".to_owned()))
    );
}

#[test]
fn a_keys_only_node_that_stopped_while_uploading_is_stopped() {
    let mut progress = progress(&["alpha"]);
    progress.observe("alpha | Uploading keys");

    assert_eq!(state(&progress, "alpha"), &NodeProgress::Keys);

    progress.finish(RunEnd::Cancelled);

    assert_eq!(state(&progress, "alpha"), &NodeProgress::Stopped);
}

/// colmena reboots after the activation, so the activation line is not the end of the node.
#[test]
fn a_node_that_reboots_is_done_only_once_it_is_back() {
    let mut progress = progress(&["alpha"]).with_reboot();

    for (line, expected) in [
        (
            "alpha | Activating system profile",
            NodeProgress::Activating,
        ),
        (
            "alpha | Will be activated next boot",
            NodeProgress::Activating,
        ),
        ("alpha | Rebooting", NodeProgress::Rebooting),
        ("alpha | Waiting for reboot", NodeProgress::Rebooting),
        ("alpha | Rebooted", NodeProgress::Done),
    ] {
        progress.observe(line);
        assert_eq!(state(&progress, "alpha"), &expected, "{line}");
    }
}

#[test]
fn a_reboot_that_fails_fails_the_node() {
    let mut progress = progress(&["alpha"]).with_reboot();
    feed(
        &mut progress,
        "alpha | Activation successful\nalpha | Rebooting\nalpha | Reboot failed: Child process exited with error code: 255",
    );

    assert_eq!(
        state(&progress, "alpha"),
        &NodeProgress::Failed(Some("Child process exited with error code: 255".to_owned()))
    );
}

/// colmena prints no line of its own after a build or a push, so the goal decides. The other node
/// fails, since a run that succeeded ends every node anyway.
#[test]
fn a_build_or_a_push_ends_a_node_with_its_last_line() {
    const BUILT_HERE: &str =
        r#"alpha | Built "/nix/store/1d4icczsczk1b0rszwn0sgin5qkl3hjm-nixos-system-alpha""#;
    let built_there = format!("{BUILT_HERE} on target node");

    for (goal, lines, expected) in [
        (Goal::Build, BUILT_HERE.to_owned(), NodeProgress::Done),
        (Goal::Build, built_there.clone(), NodeProgress::Done),
        (Goal::Push, BUILT_HERE.to_owned(), NodeProgress::Stopped),
        (Goal::Push, built_there.clone(), NodeProgress::Done),
        (
            Goal::Push,
            format!("{BUILT_HERE}\nalpha | Pushed system closure"),
            NodeProgress::Done,
        ),
        (Goal::Switch, built_there, NodeProgress::Stopped),
    ] {
        let mut progress = progress(&["alpha", "beta"]).with_goal(goal);
        feed(&mut progress, &lines);
        progress.observe(" beta | Build failed: Child process exited with error code: 255");
        progress.finish(RunEnd::Failed);

        assert_eq!(state(&progress, "alpha"), &expected, "{goal:?}: {lines}");
        assert!(matches!(state(&progress, "beta"), NodeProgress::Failed(_)));
    }
}

#[test]
fn a_dry_activation_gives_the_units_of_the_nodes_it_finished() {
    let nodes = ["alpha", "beta"].map(|name| name.parse().unwrap());
    let mut progress = Progress::new(&nodes);

    for line in [
        "alpha | would restart the following units: nginx.service",
        " beta | would restart the following units: sshd.service",
        "alpha | Dry activation successful",
        " beta | Activation failed: Child process exited with error code: 255",
    ] {
        progress.observe(line);
    }

    let units = progress.units();

    assert_eq!(units.keys().collect::<Vec<_>>(), ["alpha"]);
    assert_eq!(units["alpha"].restart.len(), 1);
}
