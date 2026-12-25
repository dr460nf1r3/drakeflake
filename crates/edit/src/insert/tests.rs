use drakeflake_render::OptionName;

use super::insert;
use crate::EditError;

fn inserted(text: &str, option: &str, value: &str) -> Result<String, EditError> {
    insert(text, &OptionName::from(option.to_owned()), value)
}

#[test]
fn a_setting_joins_its_relatives() {
    let cases = [
        (
            "{\n  a.x = 1; # why\n  z = 2;\n}",
            "{\n  a.x = 1; # why\n  a.b = 5;\n  z = 2;\n}",
        ),
        (
            "{\n  a = {\n    x = 1;\n  };\n}",
            "{\n  a = {\n    x = 1;\n    b = 5;\n  };\n}",
        ),
        ("{ }", "{\n  a.b = 5;\n}"),
        ("{ ... }:\n{\n}\n", "{ ... }:\n{\n  a.b = 5;\n}\n"),
        (
            "{ ... }:\n{\n  # none yet\n}\n",
            "{ ... }:\n{\n  # none yet\n  a.b = 5;\n}\n",
        ),
        ("{\n  a = { };\n}", "{\n  a = {\n    b = 5;\n  };\n}"),
        ("{ z = 1; }", "{ z = 1; a.b = 5; }"),
        (
            "{\n  options.x = y;\n  config = {\n    z = 1;\n  };\n}",
            "{\n  options.x = y;\n  config = {\n    z = 1;\n    a.b = 5;\n  };\n}",
        ),
        (
            "{\n  options.x = y;\n}",
            "{\n  options.x = y;\n  config.a.b = 5;\n}",
        ),
        (
            "{ ... }: let q = 1; in {\n  z = 1;\n}",
            "{ ... }: let q = 1; in {\n  z = 1;\n  a.b = 5;\n}",
        ),
    ];

    for (text, wanted) in cases {
        assert_eq!(inserted(text, "a.b", "5").as_deref(), Ok(wanted));
    }
}

#[test]
fn a_file_of_another_shape_is_refused() {
    let cases = [
        ("[ 1 ]", EditError::Shape),
        ("x: { }", EditError::Shape),
        ("{ lib, ... }: lib.mkIf true { }", EditError::Shape),
        ("{ config = lib.mkIf x { }; }", EditError::ComputedSettings),
        ("{ inherit config; }", EditError::ComputedSettings),
        ("{ a.b = 1; }", EditError::AlreadySet("a.b".to_owned())),
        ("{ a = f x; }", EditError::AlreadySet("a".to_owned())),
        ("{ a.b.c = 1; }", EditError::AlreadySet("a.b".to_owned())),
    ];

    for (text, wanted) in cases {
        assert_eq!(inserted(text, "a.b", "5"), Err(wanted), "{text}");
    }
}

#[test]
fn needed_arguments_are_taken_by_the_function() {
    assert_eq!(
        inserted("{ pkgs, ... }: { }", "a", "lib.mkForce [ pkgs.git ]").as_deref(),
        Ok("{ pkgs, lib, ... }: {\n  a = lib.mkForce [ pkgs.git ];\n}")
    );
    assert_eq!(
        inserted("{ pkgs }: { }", "a", "lib.mkForce 1"),
        Err(EditError::NotInScope("lib"))
    );
}

#[test]
fn only_the_function_around_the_setting_takes_an_argument() {
    assert_eq!(
        inserted("{ imports = [ ({ ... }: { }) ]; }", "a", "lib.mkForce 1"),
        Err(EditError::NotInScope("lib"))
    );
    assert_eq!(
        inserted("inputs: { ... }: { }", "a", "lib.mkForce 1"),
        Err(EditError::Shape)
    );
}

#[test]
fn a_module_in_the_imports_can_set_the_option_already() {
    for text in [
        "{ imports = [ { a.b = 1; } ]; }",
        "{ imports = [ ./x.nix ({ ... }: { config.a.b = 1; }) ]; }",
    ] {
        assert_eq!(
            inserted(text, "a.b", "5"),
            Err(EditError::AlreadySet("a.b".to_owned())),
            "{text}"
        );
    }

    assert_eq!(
        inserted("{ imports = [ { a.c = 1; } ]; }", "a.b", "5").as_deref(),
        Ok("{ imports = [ { a.c = 1; } ]; a.b = 5; }")
    );
}

#[test]
fn another_package_set_of_the_file_is_not_used() {
    assert_eq!(
        inserted(
            "{ inputs, pkgs, ... }: let pkgs = import inputs.unstable { }; in { a.c = 1; }",
            "a.b",
            "pkgs.hello"
        ),
        Err(EditError::Hidden("pkgs".to_owned()))
    );
}

#[test]
fn a_new_name_in_a_recursive_set_does_not_change_its_neighbours() {
    assert_eq!(
        inserted(
            "{ group, ... }: { a = rec { home = group; }; }",
            "a.group",
            "2"
        ),
        Err(EditError::Read("group".to_owned()))
    );
    assert_eq!(
        inserted("{ a = rec { home = 1; }; }", "a.group", "2").as_deref(),
        Ok("{ a = rec { home = 1; group = 2; }; }")
    );
}
