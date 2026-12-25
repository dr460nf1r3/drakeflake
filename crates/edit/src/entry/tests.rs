use drakeflake_render::OptionName;

use super::{count_in_entry, remove_entry, set_in_entry};
use crate::EditError;

fn bob() -> OptionName {
    "users.users.bob".into()
}

fn without_bob(text: &str) -> Result<String, EditError> {
    remove_entry(text, &bob())
}

fn with(text: &str, values: &[(&str, &str)]) -> Result<String, (OptionName, EditError)> {
    let values: Vec<(OptionName, String)> = values
        .iter()
        .map(|(path, value)| (format!("{}.{path}", bob()).into(), (*value).to_owned()))
        .collect();

    set_in_entry(text, &bob(), &values)
}

#[test]
fn an_entry_goes_in_every_shape() {
    let cases = [
        (
            "{\n  # Accounts\n  users.users.bob = {\n    uid = 1;\n  };\n  a = 1;\n}\n",
            "{\n  # Accounts\n  a = 1;\n}\n",
        ),
        (
            "{\n  users.users.bob.uid = 1; # first\n  a = 1;\n  users.users.bob.home = \"/b\";\n}\n",
            "{\n  a = 1;\n}\n",
        ),
        (
            "{\n  users.users = {\n    bob = { uid = 1; };\n    carol = { uid = 2; };\n  };\n}\n",
            "{\n  users.users = {\n    carol = { uid = 2; };\n  };\n}\n",
        ),
        (
            "{\n  users = {\n    users.\"bob\".uid = 1;\n    users.bob.home = \"/b\";\n    groups.b = { };\n  };\n}\n",
            "{\n  users = {\n    groups.b = { };\n  };\n}\n",
        ),
        (
            "{\n  users.users = {\n    bob.uid = 1;\n    bob.home = \"/b\";\n  };\n  a = 1;\n}\n",
            "{\n  a = 1;\n}\n",
        ),
        (
            "{\n  users.users.bob = lib.mkIf x { uid = 1; };\n  users.users.bobby.uid = 2;\n}\n",
            "{\n  users.users.bobby.uid = 2;\n}\n",
        ),
    ];

    for (text, wanted) in cases {
        assert_eq!(without_bob(text).as_deref(), Ok(wanted), "{text}");
    }
}

#[test]
fn an_entry_with_one_unclear_part_stays_whole() {
    let cases = [
        ("{ users.users.carol = { }; }", EditError::NotFound),
        ("{ users.users = import ./users.nix; }", EditError::NotFound),
        (
            "{ imports = [ { users.users.bob.uid = 1; } ]; config = lib.mkIf x { users.users.bob.home = \"/b\"; }; }",
            EditError::Condition,
        ),
        (
            "{ users.users = { bob = { }; } // others; }",
            EditError::Computed,
        ),
        ("{ users.users = { inherit bob; }; }", EditError::Inherited),
        ("{ users = { inherit users; }; }", EditError::Inherited),
        ("{ users.users.bob = ", EditError::Syntax),
    ];

    for (text, wanted) in cases {
        assert_eq!(without_bob(text), Err(wanted), "{text}");
    }
}

#[test]
fn several_options_change_in_one_go() {
    let text = "{ lib, ... }:\n{\n  users.users.bob = {\n    # who\n    description = \"Bob\"; # name\n    uid = lib.mkDefault 1;\n  };\n}\n";

    let values = [
        ("uid", "7"),
        ("shell", "pkgs.fish"),
        ("description", "\"B\""),
        ("home", "\"/b\""),
    ];

    assert_eq!(
        with(text, &values).as_deref(),
        Ok(
            "{ lib, pkgs, ... }:\n{\n  users.users.bob = {\n    # who\n    description = \"B\"; # name\n    uid = lib.mkDefault 7;\n    shell = pkgs.fish;\n    home = \"/b\";\n  };\n}\n"
        )
    );
}

#[test]
fn a_new_option_stands_next_to_the_others_of_the_entry() {
    assert_eq!(
        with(
            "{\n  users.users.bob.uid = 1;\n  users.users.carol.uid = 2;\n}\n",
            &[("home", "\"/b\"")],
        )
        .as_deref(),
        Ok(
            "{\n  users.users.bob.uid = 1;\n  users.users.bob.home = \"/b\";\n  users.users.carol.uid = 2;\n}\n"
        )
    );
}

#[test]
fn an_unclear_place_names_the_option() {
    let cases = [
        ("{ a = 1; }", EditError::NotFound),
        (
            "{ config = lib.mkIf x { users.users.bob.uid = 1; }; }",
            EditError::Condition,
        ),
        (
            "{ users.users.bob = import ./bob.nix; }",
            EditError::Computed,
        ),
        (
            "{ users.users.bob = lib.mkForce { uid = 1; }; }",
            EditError::Computed,
        ),
        (
            "{ users.users.bob.home = config.x; }",
            EditError::Expression,
        ),
    ];

    for (text, wanted) in cases {
        assert_eq!(
            with(text, &[("home", "\"/b\"")]),
            Err(("users.users.bob.home".into(), wanted)),
            "{text}"
        );
    }
}

#[test]
fn the_options_of_an_entry_are_counted() {
    let cases = [
        ("{ users.users.bob = { uid = 1; home = \"/b\"; }; }", 2),
        ("{ users.users.bob.uid = 1; }", 1),
        ("{ users.users.bob = import ./bob.nix; }", 1),
        ("{ a = 1; }", 0),
    ];

    for (text, wanted) in cases {
        assert_eq!(count_in_entry(text, &bob()), wanted, "{text}");
    }
}

#[test]
fn a_home_module_can_turn_on_home_manager_itself() {
    let option = "home-manager.users.bob.home.stateVersion".into();
    let name = |text: &str| crate::name_in(text, &option);

    for text in [
        "{ programs.home-manager.enable = true; home.stateVersion = 1; }",
        "{ programs = { home-manager.enable = true; }; home.stateVersion = 1; }",
    ] {
        assert_eq!(name(text), Some("home.stateVersion".into()), "{text}");
    }

    for text in [
        "{ home-manager.useGlobalPkgs = true; home.stateVersion = 1; }",
        "{ config.home-manager.users.eve = { }; home.stateVersion = 1; }",
        "{ inputs, ... }: { imports = [ inputs.home-manager.nixosModules.default ]; home.stateVersion = 1; }",
    ] {
        assert_eq!(name(text), None, "{text}");
    }
}
