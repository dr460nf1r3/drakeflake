use drakeflake_render::OptionName;

use super::{rewrite, stands_alone, written};
use crate::EditError;

fn option() -> OptionName {
    OptionName::from("a.b".to_owned())
}

#[test]
fn the_whole_value_is_read_as_it_is_written() {
    let value = "lib.mkIf x (\n    # why\n    [ 1 ]\n  )";
    let text = format!("{{\n  a.b = {value}; # note\n}}\n");

    assert_eq!(written(&text, &option()).as_deref(), Ok(value));
    assert_eq!(
        written("{ config = lib.mkIf x { a.b = 1; }; }", &option()).as_deref(),
        Ok("1")
    );
}

#[test]
fn the_new_text_goes_in_verbatim() {
    let cases = [
        (
            "{\n  a.b = lib.mkIf x 1; # why\n  c = 2;\n}\n",
            "  lib.mkIf y (\n  # odd\n 3 )\n",
            "{\n  a.b = lib.mkIf y (\n  # odd\n 3 ); # why\n  c = 2;\n}\n",
        ),
        (
            "{\n  a.b = x;\n}",
            "y # last",
            "{\n  a.b = y # last\n  ;\n}",
        ),
        ("{ a.b = x; }", "\"a#b\"", "{ a.b = \"a#b\"; }"),
        ("{ a.b = x; }", "y /* c */", "{ a.b = y /* c */; }"),
    ];

    for (text, new, wanted) in cases {
        assert_eq!(rewrite(text, &option(), new).as_deref(), Ok(wanted));
    }
}

#[test]
fn more_than_one_value_is_refused() {
    for new in ["", "1; c = 2", "1 }", "[ 1", "# only a comment"] {
        assert_eq!(
            rewrite("{ a.b = x; }", &option(), new),
            Err(EditError::Broken),
            "{new}"
        );
    }
}

#[test]
fn unclear_places_are_refused() {
    let cases = [
        (
            "{ a.b = x; imports = [ { a.b = y; } ]; }",
            EditError::Several,
        ),
        ("{ a = { inherit b; }; }", EditError::Inherited),
        ("{ a.b.c = x; }", EditError::Partly),
        ("f { a.b = x; }", EditError::Computed),
    ];

    for (text, wanted) in cases {
        assert_eq!(written(text, &option()), Err(wanted.clone()), "{text}");
        assert_eq!(rewrite(text, &option(), "1"), Err(wanted), "{text}");
    }
}

#[test]
fn only_a_value_without_names_of_the_file_stands_alone() {
    const MODULE: &str = "{ lib, pkgs, ... }: { a.b = 1; }";

    let cases = [
        (MODULE, "[ pkgs.git ]", true),
        (MODULE, "with pkgs; [ git ]", true),
        (MODULE, "let x = 1; in x + 1", true),
        (MODULE, "lib.mkIf true 1", false),
        (MODULE, "with lib; mkForce 1", false),
        (MODULE, "./x", false),
        ("{ x, ... }: { a.b = 1; }", "x", false),
        ("let x = 1; in { a.b = 1; }", "x", false),
        (
            "{ pkgs, ... }: let lib = pkgs.lib; in { a.b = 1; }",
            "lib.id 1",
            false,
        ),
        ("{ lib, ... }: with lib; { a.b = 1; }", "id 1", false),
        ("{ lib, ... }: with lib; { a.b = 1; }", "[ true ]", true),
        (
            "{ lib, ... }: { config = lib.mkIf x { a.b = 1; }; }",
            "2",
            false,
        ),
    ];

    for (text, new, wanted) in cases {
        assert_eq!(stands_alone(text, &option(), new), wanted, "{text}: {new}");
    }
}
