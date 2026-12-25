use std::collections::BTreeMap;

use drakeflake_closure::{Build, Builds, ByHand, StoreName};
use drakeflake_exec::testing::{ScriptedRunner, success};
use drakeflake_flake::BuildCause;

use super::*;
use crate::models::recorded;

const ANSWER: &str = r#"{
  "/nix/store/a-nixos-system-alpha": {"narSize": 1, "references": ["/nix/store/b-system-path"]},
  "/nix/store/b-system-path": {"narSize": 2, "references": ["/nix/store/d-app-1.0"]},
  "/nix/store/d-app-1.0": {"narSize": 8, "references": []}
}"#;
const APP: &str = "/nix/store/d-app-1.0";

fn closure() -> Closure {
    let (_, exec) = ScriptedRunner::answering(vec![Ok(success(ANSWER))]);

    drakeflake_closure::read(&exec, &["/nix/store/a-nixos-system-alpha".into()], None).unwrap()
}

#[test]
fn the_model_is_recorded() {
    let mut model = InstalledModel::default();
    assert_eq!(model.builds(), serde_json::Value::Null);

    let closure = closure();
    let build = |took, limit| Build {
        path: APP.to_owned(),
        deriver: format!("{APP}.drv"),
        name: StoreName::of("d-app-1.0"),
        took,
        has_log: true,
        reasons: closure.reasons(APP, limit),
    };

    model.handle(InstalledMsg::Builds(Builds {
        long: vec![
            build(Some(core::time::Duration::from_secs(90)), 1),
            build(None, 0),
        ],
        ..Builds::default()
    }));
    model.handle(InstalledMsg::Causes(BTreeMap::from([(
        format!("{APP}.drv"),
        BuildCause::Unfree,
    )])));
    model.handle(InstalledMsg::ByHand(vec![ByHand {
        element: "app".to_owned(),
        path: APP.to_owned(),
        name: StoreName::of("d-app-1.0"),
        attr: "app".to_owned(),
    }]));
    model.closure = Arc::new(closure);

    recorded::check(
        "installed",
        &[
            ("by_hand", model.by_hand()),
            ("builds", model.builds()),
            ("builds", serde_json::Value::Null),
            ("total_size", model.total_size()),
            (
                "search",
                model.search("app".to_owned(), "size".to_owned(), false),
            ),
            ("reasons", model.reasons(APP.to_owned())),
        ],
    );
}
