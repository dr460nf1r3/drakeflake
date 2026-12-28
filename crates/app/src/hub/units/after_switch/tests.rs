use std::sync::{Arc, Mutex};

use drakeflake_exec::testing::{ScriptedRunner, success};

use super::*;
use crate::hub::Hub;

fn state(unit: &str, active: &str) -> String {
    format!("Id={unit}\nActiveState={active}\nSubState={active}\nResult=\nNRestarts=0\n")
}

/// The failures that the page is told of, when the activation makes `after` of `before`.
fn told(system: SystemKind, mode: Mode, before: &str, after: &'static str) -> Vec<Vec<String>> {
    told_after(Outcome::Failed, (system, mode), before, after)
}

fn told_after(
    ended: Outcome,
    (system, mode): (SystemKind, Mode),
    before: &str,
    after: &'static str,
) -> Vec<Vec<String>> {
    let answer = Arc::new(Mutex::new(before.to_owned()));
    let given = Arc::clone(&answer);

    let (_runner, context) = ScriptedRunner::start(move |call| {
        let is_user = call.args.iter().any(|arg| arg == "--user");
        let text = given.lock().unwrap().clone();
        Ok(success(if is_user { "" } else { text.as_str() }))
    });

    let hub = Arc::new(Hub::with_context(context));
    let run = Exclusive::detached(&hub);

    let outcome = run.watching_units_of(system, mode, || {
        state("b.service", after).clone_into(&mut answer.lock().unwrap());
        ended
    });

    assert_eq!(outcome, ended);

    hub.mail()
        .units
        .take()
        .into_iter()
        .map(|message| {
            let UnitsMsg::NewFailures(failed) = message else {
                panic!("unexpected {message:?}");
            };

            failed.into_iter().map(|key| key.name.to_string()).collect()
        })
        .collect()
}

#[test]
fn a_unit_that_fails_since_the_switch_is_told() {
    let before = state("b.service", "active");

    assert_eq!(
        told(SystemKind::NixOs, Mode::Switch, &before, "failed"),
        [vec![], vec!["b.service".to_owned()]]
    );
}

#[test]
fn a_unit_that_failed_before_is_not_blamed_on_the_switch() {
    let before = state("b.service", "failed");

    assert_eq!(
        told(SystemKind::NixOs, Mode::Test, &before, "failed"),
        [Vec::<String>::new(), vec![]]
    );
}

#[test]
fn a_refused_password_switches_nothing() {
    let before = state("b.service", "active");
    let refused = |mode| {
        told_after(
            Outcome::Cancelled,
            (SystemKind::NixOs, mode),
            &before,
            "failed",
        )
    };

    assert_eq!(refused(Mode::Test), [Vec::<String>::new()]);
    assert_eq!(refused(Mode::Guard), [vec![], vec!["b.service".to_owned()]]);
}

#[test]
fn a_build_changes_no_units() {
    let before = state("b.service", "active");

    assert_eq!(
        told(SystemKind::NixOs, Mode::Boot, &before, "failed"),
        Vec::<Vec<String>>::new()
    );
}

#[test]
fn macos_has_no_units() {
    let before = state("b.service", "active");

    assert_eq!(
        told(SystemKind::Darwin, Mode::Switch, &before, "failed"),
        Vec::<Vec<String>>::new()
    );
}
