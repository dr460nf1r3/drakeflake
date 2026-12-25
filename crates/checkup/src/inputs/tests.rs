use drakeflake_flake::lock::parse_lock;

use super::*;

const LOCK: &str = r#"{
  "nodes": {
    "root": { "inputs": { "nixpkgs": "nixpkgs", "home": "home", "hyprland": "hyprland", "spare": "spare" } },
    "nixpkgs": {
      "locked": { "type": "github", "owner": "NixOS", "repo": "nixpkgs", "rev": "aaaa", "narHash": "sha256-x" },
      "original": { "type": "github", "owner": "NixOS", "repo": "nixpkgs" }
    },
    "nixpkgs_2": {
      "locked": { "type": "github", "owner": "NixOS", "repo": "nixpkgs", "rev": "bbbb", "narHash": "sha256-y" },
      "original": { "type": "github", "owner": "NixOS", "repo": "nixpkgs" }
    },
    "home": {
      "inputs": { "nixpkgs": "nixpkgs_2" },
      "locked": { "type": "github", "owner": "o", "repo": "home", "rev": "cccc", "narHash": "sha256-z" },
      "original": { "type": "github", "owner": "o", "repo": "home" }
    },
    "hyprland": {
      "locked": { "type": "github", "owner": "o", "repo": "hyprland", "rev": "dddd", "narHash": "sha256-z" },
      "original": { "type": "github", "owner": "o", "repo": "hyprland" }
    },
    "spare": {
      "locked": { "type": "github", "owner": "o", "repo": "spare", "rev": "eeee", "narHash": "sha256-z" },
      "original": { "type": "github", "owner": "o", "repo": "spare" }
    }
  },
  "root": "root",
  "version": 7
}"#;

const FLAKE: &str = r#"{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs";
    home.url = "github:o/home";
    hyprland.url = "github:o/hyprland";
    spare.url = "github:o/spare";
  };
  outputs = { self, nixpkgs, spare, ... }@inputs: {
    x = nixpkgs.lib.nixosSystem { specialArgs = { inherit inputs; }; };
  };
}
"#;

fn found(module: &str) -> Vec<(Kind, String)> {
    let files =
        [("flake.nix", FLAKE), ("home/module.nix", module)].map(|(name, text)| SourceFile {
            name: name.to_owned(),
            text: text.to_owned(),
        });

    input_findings(&files, &parse_lock(LOCK).unwrap())
        .into_iter()
        .map(|finding| (finding.kind, finding.text))
        .collect()
}

#[test]
fn an_option_named_like_an_input_does_not_use_it() {
    let module = "{ inputs, ... }: { imports = [ inputs.home.x ]; programs.hyprland.enable = config.programs.hyprland.x; }";

    assert_eq!(
        found(module),
        [
            (Kind::UnusedInput, "hyprland".to_owned()),
            (Kind::UnusedInput, "spare".to_owned()),
            (Kind::SecondCopy, "home/nixpkgs".to_owned()),
        ]
    );
}

#[test]
fn every_way_to_reach_an_input_counts() {
    for used in [
        "self.inputs.spare.packages",
        "inputs'.spare.packages",
        "inputs.\"spare\".x",
        "inputs ? spare",
        "{ inherit (inputs) spare; }",
        "with inputs; spare.x",
        "builtins.getAttr \"spare\" inputs",
    ] {
        let module = format!("{{ self, inputs, ... }}: [ inputs.home inputs.hyprland ({used}) ]");
        let unused: Vec<_> = found(&module)
            .into_iter()
            .filter(|(kind, _)| *kind == Kind::UnusedInput)
            .collect();

        assert_eq!(unused, [], "{used}");
    }
}

#[test]
fn the_place_is_the_line_of_the_input() {
    let files = [SourceFile {
        name: FLAKE_FILE.to_owned(),
        text: FLAKE.to_owned(),
    }];

    let findings = input_findings(&files, &parse_lock(LOCK).unwrap());
    let spare = findings.iter().find(|found| found.text == "spare").unwrap();

    assert_eq!((spare.site.line, spare.site.column), (6, 5));
    assert_eq!(spare.fix, Some(Fix::RemoveInput("spare".to_owned())));
}

#[test]
fn an_input_a_second_copy_could_follow_is_not_unused() {
    let files = [SourceFile {
        name: FLAKE_FILE.to_owned(),
        text: FLAKE
            .replace("self, nixpkgs, spare", "self, spare")
            .replace("nixpkgs.lib.nixosSystem", "spare.lib.nixosSystem"),
    }];

    let texts: Vec<(Kind, String)> = input_findings(&files, &parse_lock(LOCK).unwrap())
        .into_iter()
        .map(|finding| (finding.kind, finding.text))
        .collect();

    assert!(
        !texts.contains(&(Kind::UnusedInput, "nixpkgs".to_owned())),
        "{texts:?}"
    );
    assert!(texts.contains(&(Kind::SecondCopy, "home/nixpkgs".to_owned())));
}

#[test]
fn the_declaration_of_an_input_is_no_use_of_it() {
    let file = |name: &str, text: &str| SourceFile {
        name: name.to_owned(),
        text: text.to_owned(),
    };

    let files = [
        file(
            FLAKE_FILE,
            "{ inputs.disko.url = \"github:nix-community/disko\"; outputs = { disko, ... }: { }; }",
        ),
        file("a.nix", "{ inputs, ... }: inputs.disko.nixosModules.disko"),
        file("b.nix", "{ disko.enable = true; }"),
    ];

    assert_eq!(users_of(&files, "disko"), ["a.nix"]);
}
