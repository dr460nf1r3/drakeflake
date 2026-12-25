use drakeflake_render::OptionName;

use super::replace;
use crate::EditError;

fn change(text: &str, value: &str) -> Result<String, EditError> {
    replace(text, &OptionName::from("a.b".to_owned()), value)
}

#[test]
fn only_the_value_changes() {
    let cases = [
        ("{ a.b = true; # why\n}", "false", "{ a.b = false; # why\n}"),
        ("{ a = {\n  b=1  ;\n}; }", "2", "{ a = {\n  b=2  ;\n}; }"),
        (
            "{ config.a.b = \"x\"; }",
            "\"y\"",
            "{ config.a.b = \"y\"; }",
        ),
        (
            "{ config = { a.b = ./x; }; }",
            "./y",
            "{ config = { a.b = ./y; }; }",
        ),
        ("{ a.b = null; }", "-3", "{ a.b = -3; }"),
        (
            "{ a.b = lib.mkDefault 1; }",
            "-3",
            "{ a.b = lib.mkDefault (-3); }",
        ),
        (
            "{ a.b = lib.mkOverride 40 (true); }",
            "false",
            "{ a.b = lib.mkOverride 40 (false); }",
        ),
        ("{ a.b = [ 1 2 ]; }", "[ 3 ]", "{ a.b = [ 3 ]; }"),
        (
            "{\n  a.b = [\n    1\n  ];\n}",
            "[ 3 4 ]",
            "{\n  a.b = [\n    3\n    4\n  ];\n}",
        ),
        (
            "lib.mkMerge [ { a.b = 1; } { c = 2; } ]",
            "5",
            "lib.mkMerge [ { a.b = 5; } { c = 2; } ]",
        ),
    ];

    for (text, value, wanted) in cases {
        assert_eq!(change(text, value).as_deref(), Ok(wanted));
    }
}

#[test]
fn a_module_in_the_imports_is_a_place_of_its_own() {
    assert_eq!(
        change("{ imports = [ ({ ... }: { a.b = 1; }) ]; }", "lib.x").as_deref(),
        Ok("{ imports = [ ({ lib, ... }: { a.b = lib.x; }) ]; }")
    );
}

#[test]
fn anything_unsure_is_refused() {
    let cases = [
        (
            "{ a.b = 1; imports = [ { a.b = 2; } ]; }",
            EditError::Several,
        ),
        ("{ a.b = lib.mkIf x 1; }", EditError::Condition),
        ("{ a.b = if x then 1 else 2; }", EditError::Condition),
        (
            "{ config = lib.mkIf x { a.b = 1; }; }",
            EditError::Condition,
        ),
        ("{ a.b = 1 + 1; }", EditError::Expression),
        ("{ a.b = \"x${y}\"; }", EditError::Expression),
        ("{ a.b = [ x ]; }", EditError::Expression),
        ("{ a.b = lib.mkBefore [ 1 ]; }", EditError::Expression),
        ("let v = 1; in { a.b = v; }", EditError::Expression),
        (
            "let b = 1; in { a = { inherit b; }; }",
            EditError::Inherited,
        ),
        ("{ inherit (x) a; }", EditError::Inherited),
        ("{ a.b = 1; a = { b = 2; }; }", EditError::Several),
        ("{ a.b.c = 1; }", EditError::Partly),
        ("{ a.b = [\n 1 # one\n]; }", EditError::Comments),
        ("{ c = 1; }", EditError::NotFound),
        ("{ a.b = ", EditError::Syntax),
        ("{ } // { a.b = 1; }", EditError::Computed),
        ("{ config = f { a.b = 1; }; }", EditError::Computed),
    ];

    for (text, wanted) in cases {
        assert_eq!(change(text, "3"), Err(wanted), "{text}");
    }
}

#[test]
fn needed_arguments_are_taken_by_the_function() {
    assert_eq!(
        change("{ ... }: { a.b = [ ]; }", "[ pkgs.git ]").as_deref(),
        Ok("{ pkgs, ... }: { a.b = [ pkgs.git ]; }")
    );
    assert_eq!(
        change("{\n  lib,\n  ...\n}:\n{ a.b = [ ]; }", "[ pkgs.git ]").as_deref(),
        Ok("{\n  lib,\n  pkgs,\n  ...\n}:\n{ a.b = [ pkgs.git ]; }")
    );
    assert_eq!(
        change("{ a.b = [ ]; }", "[ pkgs.git ]"),
        Err(EditError::NotInScope("pkgs"))
    );
}

#[test]
fn text_with_lines_is_indented() {
    assert_eq!(
        change("{\n  a.b = \"x\";\n}", r#""one\n  two ''\${x}\n""#).as_deref(),
        Ok("{\n  a.b = ''\n    one\n      two '''''${x}\n  '';\n}")
    );
}

#[test]
fn a_new_argument_does_not_run_into_its_function() {
    for (value, wanted) in [
        ("null", "lib.mkDefault null"),
        ("-1", "lib.mkDefault (-1)"),
        ("[ 1 ] ++ x", "lib.mkDefault ([ 1 ] ++ x)"),
    ] {
        assert_eq!(
            change("{ a.b = lib.mkDefault\"x\"; }", value).unwrap(),
            format!("{{ a.b = {wanted}; }}")
        );
    }
}

#[test]
fn a_text_over_two_windows_lines_is_no_plain_value() {
    assert_eq!(
        change("{ a.b = \"x\r\ny\"; }", "1"),
        Err(EditError::Expression)
    );
}
