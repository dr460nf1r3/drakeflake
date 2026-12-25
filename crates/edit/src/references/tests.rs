use crate::{EditError, definition};

fn refusal(file: &str) -> Option<EditError> {
    definition::definition(file, &"a.b".into()).err()
}

#[test]
fn only_the_arguments_of_every_module_are_known() {
    for value in [
        "config.x.y + lib.concat pkgs.git.name",
        "with pkgs; [ git (lib.hiPrio vim) ]",
        "let x = 1; in x + builtins.length [ ]",
        "map (n: n + 1) [ ]",
        "({ n, m ? n, ... }@all: all // { inherit n; }) { }",
        "{ x.y = 1; z = \"${pkgs.git}/bin\"; }.x.y or null",
        "rec { x = 1; y = x; }",
        "{ inherit (pkgs) git; }",
        "__length [ ]",
    ] {
        let file = format!("{{ config, lib, pkgs, ... }}: {{ a.b = {value}; }}");
        assert_eq!(refusal(&file), None, "{value}");
    }
}

#[test]
fn a_name_of_the_file_is_told() {
    let cases = [
        ("{ inputs, ... }: { a.b = inputs.x; }", "inputs"),
        ("{ ... }: let x = 1; in { a.b = x; }", "x"),
        ("{ ... }: let x = 1; in { a.b = { inherit x; }; }", "x"),
        ("{ ... }: let x = 1; in { a.b = rec { inherit x; }; }", "x"),
        ("{ lib, ... }: with lib; { a.b = concat [ ]; }", "concat"),
        ("{ ... }: rec { c = 1; a.b = c; }", "c"),
        ("{ ... }@args: { a.b = args.x; }", "args"),
        ("{ ... }: let pkgs = 1; in { a.b = pkgs; }", "pkgs"),
        (
            "{ pkgs, ... }: let x = 1; in { a.b = with pkgs; [ git x ]; }",
            "x",
        ),
        (
            "{ ... }: { a = { config, ... }: { b = config.x; }; }",
            "config",
        ),
    ];

    for (file, name) in cases {
        assert_eq!(
            refusal(file),
            Some(EditError::Needs(name.to_owned())),
            "{file}"
        );
    }
}
