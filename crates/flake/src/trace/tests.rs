use drakeflake_exec::testing::{ScriptedRunner, failure, success};

use super::*;
use crate::flake_target::SystemKind;

#[test]
fn a_failed_evaluation_gives_the_positions_and_a_good_one_none() {
    let target = Target {
        flake: "/home/alice/system".to_owned(),
        host: "box".into(),
        kind: SystemKind::NixOs,
    };

    let (runner, exec) = ScriptedRunner::answering(vec![
        Ok(failure(
            "error:\n       … while evaluating x\n         at /nix/store/a-source/x.nix:3:5:\n\n       error: infinite recursion encountered\n       at /nix/store/a-source/y.nix:7:1:\n",
        )),
        Ok(success("/nix/store/a-system.drv")),
    ]);

    let nix = Nix::new(exec);
    let found = trace(&nix, &target).unwrap().unwrap();

    let lines: Vec<_> = found.iter().map(|place| place.line).collect();
    assert_eq!(lines, [3, 7]);
    assert!(runner.calls()[0].has_arg("--show-trace"));

    assert_eq!(trace(&nix, &target).unwrap(), None);
}
