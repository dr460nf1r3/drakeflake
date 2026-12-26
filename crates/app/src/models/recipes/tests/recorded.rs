use drakeflake_state::{ManagedOption, ManagedState};

use super::*;
use crate::hub::package_policy::{ByHand, Cause};
use crate::models::recorded;

fn alice() -> drakeflake_flake::PackageUser {
    drakeflake_flake::PackageUser {
        name: "alice".into(),
        home: false,
        packages: Vec::new(),
    }
}

#[test]
fn the_model_is_recorded() {
    let mut model = model();
    model.handle(RecipesMsg::Users(vec![alice()]));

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

    // Only these two, so that a new recipe does not change the record.
    let list: Value = ["battery", "steam"]
        .map(|id| listed(&model, id))
        .into_iter()
        .collect();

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

    let battery = model.current();

    recorded::check(
        "recipes",
        &[
            ("list", list),
            ("list", Value::Null),
            ("current", steam),
            ("current", unread),
            ("current", battery),
            ("current", ssh()),
            ("current", nvidia()),
            ("current", Value::Null),
        ],
    );
}

/// A user, a typed answer that is wrong and a refusal.
fn ssh() -> Value {
    let mut model = model_of(&[
        "services.openssh.enable",
        "services.openssh.settings.PasswordAuthentication",
        "services.openssh.settings.KbdInteractiveAuthentication",
        "users.users.<name>.openssh.authorizedKeys.keys",
    ]);

    model.handle(RecipesMsg::Users(vec![alice()]));
    open(&mut model, "ssh-login", Seen::default());
    model.answer("key".to_owned(), "ssh-ed25519 short".to_owned());

    let mut current = model.current();

    // No recipe of the app has these yet.
    current["groups"] = json!([{ "name": "docker", "root": true }]);
    current["home"] = json!("alice");
    current["inputs"] =
        json!([{ "id": "musnix", "flake": "github:musnix/musnix", "module": "musnix" }]);
    current
}

/// A step that has to be ticked, with a line for a file.
fn nvidia() -> Value {
    let mut model = model_of(&[
        "hardware.graphics.enable",
        "services.xserver.videoDrivers",
        "hardware.nvidia.open",
        "hardware.nvidia.branch",
    ]);

    open(&mut model, "nvidia", Seen::default());
    model.answer("card".to_owned(), "kepler".to_owned());
    model.current()
}
