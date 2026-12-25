use drakeflake_exec::testing::{ScriptedRunner, success};

use super::*;

#[test]
fn each_user_of_home_manager_is_evaluated_apart() {
    let (runner, exec) = ScriptedRunner::start(|call| {
        let apply = call.arg_after("--apply").unwrap_or_default();

        Ok(success(if apply.contains("alice") {
            r#"{"known":true,"accepted":true,"lists":[{"holds":true,"definitions":[{"file":"/a/home.nix","holds":true}]}]}"#
        } else {
            r#"{"known":true,"accepted":false,"lists":[{"holds":null,"definitions":[]},{"holds":false,"definitions":[]}]}"#
        }))
    });

    let target = Target {
        flake: "github:owner/flake".to_owned(),
        host: "alpha".into(),
        ..Target::default()
    };

    let options = [
        "environment.systemPackages",
        "home-manager.users.alice.home.packages",
        "fonts.packages",
    ]
    .map(OptionName::from);

    let found = package_lists(&Nix::new(exec), &target, &"git".into(), &options).unwrap();
    let names: Vec<_> = found
        .lists
        .iter()
        .map(|list| (list.option.as_str(), list.holds))
        .collect();

    assert_eq!(runner.calls().len(), 2);
    assert!(found.accepted);
    assert_eq!(
        names,
        [
            ("environment.systemPackages", None),
            ("fonts.packages", Some(false)),
            ("home-manager.users.alice.home.packages", Some(true)),
        ]
    );
}
