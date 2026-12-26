use drakeflake_state::{ManagedOption, ManagedState};

use super::*;
use crate::hub::package_policy::{ByHand, Cause};
use crate::models::recorded;

#[test]
fn the_model_is_recorded() {
    let mut model = model();
    model.handle(RecipesMsg::Users(vec![drakeflake_flake::PackageUser {
        name: "alice".into(),
        home: false,
        packages: Vec::new(),
    }]));

    let by_hand = Problem {
        by_hand: Some(ByHand {
            cause: Cause::Pkgs,
            files: vec!["flake.nix".to_owned()],
            line: "config.allowUnfree = true;".to_owned(),
        }),
        ..unfree()
    };

    let seen = Seen {
        values: [("programs.steam.enable".into(), json!(false))].into(),
        files: [("programs.steam.enable".into(), vec!["games.nix".to_owned()])].into(),
        problems: vec![unfree(), by_hand],
        ..Seen::default()
    };

    open(&mut model, "steam", seen);
    let list = model.list();
    let steam = model.current();
    let unread = {
        model.open("battery".to_owned());
        model.current()
    };

    let mut plan = ManagedState::default();
    plan.options
        .insert(PROFILES.into(), ManagedOption::typed("boolean", "true"));
    model.hub.set_staged_plan(plan);

    open(&mut model, "battery", Seen::default());
    model.answer("tool".to_owned(), "tlp".to_owned());

    // No recipe of the app has a group or a named user yet.
    let mut battery = model.current();
    battery["groups"] = json!([{ "name": "docker", "root": true }]);
    battery["user"] = json!("alice");
    battery["home"] = json!("alice");
    battery["effect"] = json!("login");

    recorded::check(
        "recipes",
        &[
            ("list", list),
            ("list", Value::Null),
            ("current", steam),
            ("current", unread),
            ("current", battery),
            ("current", Value::Null),
        ],
    );
}
