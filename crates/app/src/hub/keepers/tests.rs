use std::os::unix::fs::symlink;

use drakeflake_exec::testing::{ScriptedRunner, failure, success};

use super::*;
use crate::hub::test_support::texts;

#[test]
fn kept_paths_get_links_that_nh_leaves_alone() {
    let dir = tempfile::tempdir().unwrap();
    let pins = dir.path().join("state/pins");
    let (runner, exec) = ScriptedRunner::answering(vec![Ok(success(""))]);

    pin(
        &exec,
        &pins,
        &[
            "/nix/store/abc123-result-1".to_owned(),
            "/nix/store/def456-shell".to_owned(),
        ],
    )
    .unwrap();

    let link = pins.join("abc123").display().to_string();
    let calls = runner.calls();
    let args = texts(&calls[0].args).join(" ");
    assert!(pins.is_dir());
    assert_eq!(
        args,
        format!("--realise --add-root {link} /nix/store/abc123-result-1 /nix/store/def456-shell")
    );
}

#[test]
fn a_path_that_cannot_be_kept_says_why() {
    let dir = tempfile::tempdir().unwrap();
    let (_runner, exec) =
        ScriptedRunner::answering(vec![Ok(failure("error: path is not valid\n"))]);

    let error = pin(&exec, dir.path(), &["/nix/store/abc-gone".to_owned()]).unwrap_err();
    assert_eq!(error.to_string(), "error: path is not valid");
}

#[test]
fn only_a_link_into_the_store_is_removed() {
    let dir = tempfile::tempdir().unwrap();
    let result = dir.path().join("result");
    let replaced = dir.path().join("result-2");
    let file = dir.path().join("result-3");
    symlink("/nix/store/abc-hello", &result).unwrap();
    symlink("/home/user/files", &replaced).unwrap();
    std::fs::write(&file, "mine").unwrap();

    remove(&result).unwrap();
    remove(&replaced).unwrap_err();
    remove(&file).unwrap_err();

    result.symlink_metadata().unwrap_err();
    assert!(replaced.is_symlink());
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "mine");
}
