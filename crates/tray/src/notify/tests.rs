use drakeflake_exec::testing::{ScriptedRunner, success};

use super::*;

#[test]
fn the_body_of_a_notification_holds_no_markup() {
    let (runner, exec) = ScriptedRunner::answering(vec![Ok(success(""))]);

    notify(&exec, "R&D <alpha>", "In `<unknown-file>' & more");

    let call = &runner.calls()[0];
    assert!(call.has_arg("R&D <alpha>"));
    assert!(call.has_arg("In `&lt;unknown-file&gt;' &amp; more"));
}
