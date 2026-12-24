use super::*;

const FLAKE: &str = r#"{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable"; # the channel
    home = {
      url = "github:nix-community/home-manager";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    disko.url = "github:nix-community/disko";

    # Only for the server
    hive = {
      url = "github:example/hive";
      inputs = {
        stable.follows = "nixpkgs";
      };
    };
    one = { url = "github:example/one"; };
  };
  inputs.late.url = "github:example/late";

  outputs = { self, nixpkgs, disko, home, ... }@inputs: { };
}
"#;

fn added(parent: &str, child: &str) -> Option<String> {
    let after = follow(FLAKE, parent, child, "nixpkgs")?;
    assert!(rnix::Root::parse(&after).errors().is_empty(), "{after}");

    after
        .lines()
        .find(|line| !FLAKE.lines().any(|old| old == *line))
        .map(str::to_owned)
}

#[test]
fn a_follow_is_written_where_the_input_is_declared() {
    let expected = [
        ("disko", "    disko.inputs.nixpkgs.follows = \"nixpkgs\";"),
        ("home", "      inputs.utils.follows = \"nixpkgs\";"),
        ("hive", "        nixpkgs.follows = \"nixpkgs\";"),
        (
            "one",
            "    one = { url = \"github:example/one\"; inputs.nixpkgs.follows = \"nixpkgs\"; };",
        ),
        (
            "late",
            "  inputs.late.inputs.nixpkgs.follows = \"nixpkgs\";",
        ),
    ];

    for (parent, line) in expected {
        let child = if parent == "home" { "utils" } else { "nixpkgs" };
        assert_eq!(added(parent, child).as_deref(), Some(line), "{parent}");
    }
}

#[test]
fn an_input_that_is_declared_already_is_not_followed() {
    assert_eq!(added("home", "nixpkgs"), None);
    assert_eq!(added("hive", "stable"), None);
    assert_eq!(added("missing", "nixpkgs"), None);
    assert!(!can_follow("{ inputs = import ./inputs.nix; }", "a", "b"));
}

#[test]
fn the_comment_stays_behind_its_input() {
    let after = follow(FLAKE, "nixpkgs", "lib", "disko").unwrap();

    assert!(
        after.contains(
            "nixos-unstable\"; # the channel\n    nixpkgs.inputs.lib.follows = \"disko\";\n"
        ),
        "{after}"
    );
}

#[test]
fn a_removed_input_leaves_with_its_argument() {
    let after = remove_input(FLAKE, "disko").unwrap();

    assert_eq!(
        after,
        FLAKE
            .replace("    disko.url = \"github:nix-community/disko\";\n", "")
            .replace("nixpkgs, disko, home", "nixpkgs, home")
    );
    assert_eq!(
        remove_input(FLAKE, "late").unwrap(),
        FLAKE.replace("  inputs.late.url = \"github:example/late\";\n", "")
    );
    assert_eq!(remove_input(FLAKE, "missing"), None);
}

#[test]
fn every_declaration_of_a_removed_input_goes() {
    let text =
        "{\n  inputs.a.url = \"x\";\n  inputs.a.flake = false;\n  outputs = { self, a }: { };\n}\n";

    assert_eq!(
        remove_input(text, "a").unwrap(),
        "{\n  outputs = { self }: { };\n}\n"
    );
}

#[test]
fn arguments_with_leading_commas_stay_valid() {
    let text = "{ inputs.a.url = \"x\"; outputs =\n  { self\n  , a\n  , ...\n  }: { }; }";
    let after = remove_input(text, "a").unwrap();

    assert!(rnix::Root::parse(&after).errors().is_empty(), "{after}");
    assert!(after.contains("{ self\n  , ...\n  }"), "{after}");
}
