use super::*;

const ENDS_OPEN: &str = r#"{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable"; # the channel
  };

  outputs = { nixpkgs, ... }: { };
}
"#;

fn sops(follows: &[&str]) -> NewInput {
    NewInput {
        name: "sops-nix".to_owned(),
        url: "github:Mic92/sops-nix".to_owned(),
        follows: follows.iter().map(|&name| name.to_owned()).collect(),
    }
}

#[test]
fn an_input_joins_the_others() {
    let after = sops(&["nixpkgs"]).add_to(ENDS_OPEN).unwrap();

    assert_eq!(
        after,
        ENDS_OPEN.replace(
            "# the channel\n",
            "# the channel\n    sops-nix.url = \"github:Mic92/sops-nix\";\n    sops-nix.inputs.nixpkgs.follows = \"nixpkgs\";\n"
        )
    );
}

#[test]
fn inputs_written_one_by_one_stay_so() {
    let text = "{\n  inputs.a.url = \"github:a/a\";\n  outputs = inputs: { };\n}\n";
    let after = sops(&["a", "b"]).add_to(text).unwrap();

    assert_eq!(
        after,
        "{\n  inputs.a.url = \"github:a/a\";\n  inputs.sops-nix.url = \"github:Mic92/sops-nix\";\n  inputs.sops-nix.inputs.a.follows = \"a\";\n  inputs.sops-nix.inputs.b.follows = \"b\";\n  outputs = inputs: { };\n}\n"
    );
}

#[test]
fn a_closed_pattern_gets_the_name_of_the_input() {
    for (pattern, expected) in [
        ("{ self, nixpkgs }", "{ self, nixpkgs, sops-nix }"),
        (
            "{ self, nixpkgs }@inputs",
            "{ self, nixpkgs, sops-nix }@inputs",
        ),
        (
            "{\n    self,\n    nixpkgs,\n  }",
            "{\n    self,\n    nixpkgs,\n    sops-nix,\n  }",
        ),
    ] {
        let text = ENDS_OPEN.replace("{ nixpkgs, ... }", pattern);
        let after = sops(&[]).add_to(&text).unwrap();

        assert!(
            after.contains(&format!("outputs = {expected}: ")),
            "{after}"
        );
    }
}

#[test]
fn other_shapes_are_left_alone() {
    for text in [
        "{ inputs.a.url = \"x\"; outputs = import ./outputs.nix; }",
        "{ inputs = import ./inputs.nix; outputs = { ... }: { }; }",
        "{ inputs.a.url = \"x\"; }",
        "{ inputs.a.url = \"x\"; outputs = { }: { }; }",
        "{ inputs.sops-nix.url = \"x\"; outputs = { ... }: { }; }",
        "x: { }",
    ] {
        assert_eq!(sops(&[]).add_to(text), None, "{text}");
    }
}

#[test]
fn text_of_the_reference_cannot_leave_its_string() {
    let mut input = sops(&["nixpkgs"]);
    input.url = "github:a/b\"; evil = \"${x}".to_owned();

    assert_eq!(
        input.lines(),
        "inputs.sops-nix.url = \"github:a/b\\\"; evil = \\\"\\${x}\";\ninputs.sops-nix.inputs.nixpkgs.follows = \"nixpkgs\";"
    );
    assert!(!input.add_to(ENDS_OPEN).unwrap().contains("evil = \"$"));
}
