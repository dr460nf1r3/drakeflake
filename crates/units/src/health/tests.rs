use drakeflake_exec::testing::{ScriptedRunner, success};

use super::*;

fn health(units: &[(&str, &str, &str, u32)]) -> Health {
    let text: Vec<String> = units
        .iter()
        .map(|(name, active, sub, restarts)| {
            let result = if *active == "active" { "success" } else { "exit-code" };
            format!("Id={name}\nActiveState={active}\nSubState={sub}\nResult={result}\nNRestarts={restarts}")
        })
        .collect();

    let (_, exec) = ScriptedRunner::answering(vec![Ok(success(&text.join("\n\n")))]);
    Health::read(&exec, Manager::System).unwrap()
}

fn names(units: &[UnitName]) -> Vec<&str> {
    units.iter().map(UnitName::as_str).collect()
}

#[test]
fn a_unit_that_failed_before_the_switch_is_not_blamed_on_it() {
    let before = health(&[("old.service", "failed", "failed", 0)]);
    let after = health(&[
        ("old.service", "failed", "failed", 0),
        ("new.service", "failed", "failed", 5),
        ("fine.service", "active", "running", 0),
    ]);

    assert_eq!(names(&after.new_failures(&before, &after)), ["new.service"]);
}

#[test]
fn a_unit_that_crashes_in_a_loop_is_found_while_it_waits_and_while_it_runs() {
    let end = health(&[("loop.service", "active", "running", 1)]);
    let late = health(&[
        ("loop.service", "active", "running", 3),
        ("wait.service", "activating", "auto-restart", 1),
        ("once.service", "active", "running", 0),
    ]);

    assert_eq!(
        names(&late.new_failures(&Health::default(), &end)),
        ["loop.service", "wait.service"]
    );
    assert_eq!(names(&late.new_failures(&end, &end)), ["wait.service"]);
}
