use drakeflake_exec::testing::{ScriptedRunner, failure as failed, success};

use super::*;
use crate::flake_target::SystemKind;
use crate::lock::{Inputs, LockedInput, UpdateCheck};

fn target() -> Target {
    Target {
        flake: "github:example/system".to_owned(),
        host: "alpha".into(),
        kind: SystemKind::NixOs,
    }
}

#[test]
fn the_new_lock_goes_to_the_given_file_only() {
    let (runner, exec) = ScriptedRunner::answering(vec![Ok(success(""))]);
    let input = LockedInput {
        name: "nixpkgs".to_owned(),
        ..LockedInput::default()
    };

    let plan = UpdatePlan::new(
        &[(
            &input,
            UpdateCheck::Failed {
                error: "offline".to_owned(),
            },
        )],
        Inputs::All,
    );

    lock_into(
        &Nix::new(exec),
        &target(),
        &plan,
        Path::new("/tmp/new.lock"),
    )
    .unwrap();

    assert!(
        runner.calls()[0].args.ends_with(
            &[
                "flake",
                "update",
                "nixpkgs",
                "--output-lock-file",
                "/tmp/new.lock"
            ]
            .map(Into::into)
        )
    );
}

#[test]
fn a_dry_run_reads_the_other_lock_and_writes_none() {
    let (runner, exec) =
        ScriptedRunner::answering(vec![Ok(success("")), Ok(failed("error: no such option"))]);

    let nix = Nix::new(exec);

    dry_run(&nix, &target(), Some(Path::new("/tmp/new.lock"))).unwrap();
    let error = dry_run(&nix, &target(), None).unwrap_err();
    let calls = runner.calls();

    assert!(calls[0].has_arg("/tmp/new.lock") && calls[0].has_arg("--no-write-lock-file"));
    assert!(!calls[1].has_arg("--reference-lock-file"));
    assert!(error.to_string().contains("no such option"));
}

#[test]
fn a_home_is_built_through_its_activation_package() {
    let (runner, exec) = ScriptedRunner::answering(vec![Ok(success(""))]);
    let home = Target {
        host: "alice@alpha".into(),
        kind: SystemKind::Home,
        ..target()
    };

    dry_run(&Nix::new(exec), &home, None).unwrap();

    assert!(
        runner.calls()[0]
            .has_arg("github:example/system#homeConfigurations.\"alice@alpha\".activationPackage")
    );
}
