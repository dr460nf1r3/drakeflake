use drakeflake_exec::testing::{Call, ScriptedRunner, failure, success};

use super::*;
use crate::shard::{Broken, Output};

fn job() -> EvalJob<'static> {
    EvalJob {
        what: "option values",
        installable: "path:/flake#x",
        cwd: None,
        template: "",
        broken: Broken::Skip,
        output: Output::Walker,
        split: 1,
        lock: None,
    }
}

fn wants(call: &Call, name: &str) -> bool {
    call.arg_after("--apply")
        .unwrap_or_default()
        .contains(&format!("wanted = \"{name}\""))
}

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn repaired_names_leave_the_list_and_bring_their_values() {
    let (runner, exec) = ScriptedRunner::start(|call| {
        Ok(if wants(call, "a.repaired") {
            success(r#"{"a.repaired":{"_drakeflakeOption":"a.repaired","v":1}}"#)
        } else if wants(call, "a.gone") {
            success("{}")
        } else {
            failure("error: x\n… while evaluating attribute 'a.broken'")
        })
    });

    let known = names(&["a.repaired", "a.broken", "a.gone"]);
    let mut skips = Skips::quiet(names(&["a.repaired", "a.broken", "a.gone", "a.new"]));

    let values = recheck(
        &Nix::new(exec),
        job(),
        &OptionSource::System,
        &known,
        &mut skips,
    )
    .unwrap();

    assert_eq!(
        Value::Object(values).to_string(),
        r#"{"a.repaired":{"v":1}}"#
    );
    assert_eq!(skips.list, ["a.broken", "a.new"]);
    assert_eq!(
        runner.calls().len(),
        3,
        "a name that still fails is not retried"
    );
}

#[test]
fn a_repaired_group_can_still_hold_a_broken_option() {
    let (_runner, exec) = ScriptedRunner::answering(vec![
        Ok(failure(
            "error: x\n… while evaluating attribute 'a'\n… while evaluating attribute 'a.b'",
        )),
        Ok(success(
            r#"{"a":{"a.c":{"_drakeflakeOption":"a.c","v":2}}}"#,
        )),
    ]);

    let known = names(&["a"]);
    let mut skips = Skips::quiet(known.clone());

    let values = recheck(
        &Nix::new(exec),
        job(),
        &OptionSource::System,
        &known,
        &mut skips,
    )
    .unwrap();

    assert!(values.contains_key("a.c"));
    assert_eq!(skips.list, ["a.b"]);
}

#[test]
fn a_cancelled_check_is_an_error() {
    let nix = Nix::system();
    nix.cancel();
    let known = names(&["a"]);
    let mut skips = Skips::quiet(known.clone());

    let error = recheck(&nix, job(), &OptionSource::System, &known, &mut skips).unwrap_err();

    assert!(error.is_cancelled());
    assert_eq!(skips.list, ["a"]);
}
