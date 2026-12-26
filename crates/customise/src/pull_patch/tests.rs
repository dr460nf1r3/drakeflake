use drakeflake_exec::testing::{ScriptedRunner, success};

use super::*;

const DIFF: &str = "--- a/x\n+++ b/x\n\n200";
const PULL: &str = r#"{"title":"Fix it","state":"open","merged":false,"merge_commit_sha":null,"base":{"ref":"main","repo":{"default_branch":"main"}}}
200 50 4102444800"#;

#[test]
fn a_pull_request_becomes_a_patch_with_its_number() {
    for typed in [
        "https://github.com/Alexays/Waybar/pull/123",
        "https://github.com/Alexays/Waybar/pull/123/files",
        "Alexays/Waybar#123",
    ] {
        let (runner, exec) = ScriptedRunner::answering(vec![Ok(success(PULL)), Ok(success(DIFF))]);

        let found = find_patch(&exec, &Login::anonymous(), typed).unwrap();
        let pull = found.pull.unwrap();

        assert_eq!(found.patch.name.as_str(), "Waybar-123.patch");
        assert_eq!((pull.number, pull.title.as_str()), (123, "Fix it"));
        assert!(runner.calls()[1].has_arg("https://github.com/Alexays/Waybar/pull/123.diff"));
    }
}

#[test]
fn the_address_of_a_file_is_taken_as_it_is() {
    let address = "https://github.com/a/b/pull/7/commits/abc.patch?full=1";
    let (runner, exec) = ScriptedRunner::answering(vec![Ok(success(DIFF))]);
    let found = find_patch(&exec, &Login::anonymous(), address).unwrap();

    assert_eq!(found.pull, None);
    assert!(runner.calls()[0].has_arg(address));
}

#[test]
fn a_pull_request_of_nixpkgs_is_no_patch() {
    for typed in ["https://github.com/nixos/nixpkgs/pull/605218", "#605218"] {
        let (runner, exec) = ScriptedRunner::answering(vec![]);
        let error = find_patch(&exec, &Login::anonymous(), typed).unwrap_err();

        assert!(matches!(error, PatchError::Recipe(605_218)), "{typed}");
        assert_eq!(runner.calls().len(), 0);
    }
}
