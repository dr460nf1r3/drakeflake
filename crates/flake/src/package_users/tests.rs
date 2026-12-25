use drakeflake_exec::testing::{ScriptedRunner, success};

use super::*;

#[test]
fn users_with_and_without_home_manager_are_told_apart() {
    let answer = r#"[
        {"name": "alice", "home": true, "packages": ["jq", "vim"]},
        {"name": "bob", "home": false, "packages": []}
    ]"#;

    let (_runner, exec) = ScriptedRunner::answering(vec![Ok(success(answer))]);
    let target = Target {
        flake: "github:owner/flake".to_owned(),
        host: "alpha".into(),
        ..Target::default()
    };

    let users = package_users(&Nix::new(exec), &target).unwrap();

    assert_eq!(users[0].name, "alice");
    assert!(users[0].home && !users[1].home);
    assert_eq!(users[0].packages, ["jq", "vim"]);
}
