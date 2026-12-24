use drakeflake_exec::testing::{ScriptedRunner, success};

use super::*;

const PROFILE: &str = r#"{
  "version": 3,
  "elements": {
    "black": {
      "active": true,
      "attrPath": "legacyPackages.x86_64-linux.python3Packages.black",
      "originalUrl": "flake:nixpkgs",
      "storePaths": ["/nix/store/a-python3.13-black-25.1.0"]
    },
    "home-manager-path": {
      "active": true,
      "storePaths": ["/nix/store/b-home-manager-path"]
    },
    "old": {
      "active": true,
      "attrPath": null,
      "storePaths": ["/nix/store/c-ripgrep-15.0.0"]
    },
    "tool": {
      "active": true,
      "attrPath": "packages.x86_64-linux.default",
      "originalUrl": "github:someone/tool",
      "storePaths": ["/nix/store/d-tool-1.0"]
    },
    "unbuilt": { "active": false }
  }
}"#;

fn read() -> Vec<ByHand> {
    let (_runner, exec) = ScriptedRunner::answering(vec![Ok(success(PROFILE))]);
    by_hand(&exec).unwrap()
}

#[test]
fn the_attribute_is_known_or_guessed_from_the_name() {
    let found: Vec<(String, String)> = read()
        .into_iter()
        .map(|package| (package.element, package.attr))
        .collect();

    assert_eq!(
        found,
        [
            ("black", "python3Packages.black"),
            ("old", "ripgrep"),
            ("tool", "tool"),
        ]
        .map(|(element, attr)| (element.to_owned(), attr.to_owned()))
    );
}

#[test]
fn an_old_profile_is_left_to_nix_env() {
    let profile = tempfile::tempdir().unwrap();
    let package = read().into_iter().nth(1).unwrap();

    let words = |command: Vec<OsString>| {
        command
            .into_iter()
            .map(|word| word.into_string().unwrap())
            .collect::<Vec<_>>()
            .join(" ")
    };

    assert!(words(removal(profile.path(), &package)).ends_with("profile remove -- old"));

    std::fs::write(profile.path().join("manifest.nix"), "[ ]").unwrap();
    assert_eq!(
        words(removal(profile.path(), &package)),
        "nix-env --uninstall /nix/store/c-ripgrep-15.0.0"
    );
}
