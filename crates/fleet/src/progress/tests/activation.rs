use super::*;

#[test]
fn only_a_node_that_failed_before_its_activation_never_activated() {
    let mut progress = progress(&["alpha", "beta", "gamma", "delta"]);
    feed(&mut progress, SWITCH);
    progress.observe("gamma | Activating system profile");
    progress.observe("delta | Activation failed: Child process exited with error code: 4");
    progress.finish(RunEnd::Cancelled);

    assert_eq!(progress.never_activated().collect::<Vec<_>>(), ["beta"]);
}
