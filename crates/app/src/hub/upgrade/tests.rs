use drakeflake_exec::testing::{ScriptedRunner, success};
use drakeflake_flake::SystemKind;
use tempfile::TempDir;

use super::*;

const LOCK: &str = r#"{
  "nodes": {
    "nixpkgs": {
      "locked": { "type": "github", "owner": "NixOS", "repo": "nixpkgs", "rev": "aaaa", "narHash": "sha256-x" },
      "original": { "type": "github", "owner": "NixOS", "repo": "nixpkgs", "ref": "nixos-25.11" }
    },
    "root": { "inputs": { "nixpkgs": "nixpkgs" } }
  },
  "root": "root",
  "version": 7
}"#;

fn flake() -> (TempDir, Target) {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("flake.lock"), LOCK).unwrap();
    std::fs::write(
        dir.path().join("configuration.nix"),
        "{\n  sound.enable = true;\n}\n",
    )
    .unwrap();

    let target = Target {
        flake: dir.path().to_string_lossy().into_owned(),
        host: "alpha".into(),
        kind: SystemKind::NixOs,
    };

    (dir, target)
}

#[test]
fn a_check_for_the_next_release_moves_the_branch_in_another_lock() {
    let (dir, target) = flake();
    let (runner, exec) = ScriptedRunner::answering(vec![
        Ok(success("")),
        Ok(success(r#"{ "warnings": [], "failed": [] }"#)),
    ]);

    let report = report(
        &Nix::new(exec),
        &target,
        &Cache::for_target_in(None, &target),
        Basis::NextRelease,
    )
    .unwrap();

    let calls = runner.calls();

    assert_eq!(report.notices.len(), 0);
    assert!(calls[0].has_arg("github:NixOS/nixpkgs/nixos-26.05"));
    assert!(calls[0].has_arg("--output-lock-file"));
    assert!(calls[1].has_arg("--reference-lock-file"));
    assert_eq!(
        std::fs::read_to_string(dir.path().join("flake.lock")).unwrap(),
        LOCK
    );
}

#[test]
fn a_notice_points_to_the_line_in_the_flake() {
    let (dir, target) = flake();
    let answer = r#"{ "warnings": [], "failed": ["The option definition `sound.enable' in `/nix/store/aaaa-source/configuration.nix' no longer has any effect; please remove it."] }"#;
    let (runner, exec) = ScriptedRunner::answering(vec![Ok(success(answer))]);

    let report = report(
        &Nix::new(exec),
        &target,
        &Cache::for_target_in(None, &target),
        Basis::Current,
    )
    .unwrap();

    let place = &report.notices[0].1[0];

    assert_eq!(place.file, dir.path().join("configuration.nix"));
    assert_eq!((place.line, place.local), (2, true));
    assert!(!runner.calls()[0].has_arg("--reference-lock-file"));
}
