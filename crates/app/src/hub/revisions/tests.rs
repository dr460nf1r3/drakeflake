use drakeflake_exec::testing::{ScriptedRunner, commit, failure, run_git, success};

use super::*;

#[test]
fn a_flake_in_a_folder_is_named_with_its_commit() {
    let dir = tempfile::tempdir().unwrap();
    let flake = dir.path().join("my flake");
    std::fs::create_dir_all(&flake).unwrap();
    run_git(dir.path(), &["init", "-q"]);
    commit(&flake, "flake.nix", "first");

    let (_runner, exec) =
        ScriptedRunner::answering(vec![Ok(success("4f2c1d0abc\n")), Ok(failure(""))]);

    let reference = flake_at(&exec, &flake, "4f2c1d0").unwrap();
    assert!(
        reference.ends_with("?dir=my%20flake&rev=4f2c1d0abc"),
        "{reference}"
    );
    assert_eq!(flake_at(&exec, &flake, "0123456789abcdef"), None);
}
