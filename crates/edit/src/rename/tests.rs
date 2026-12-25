use drakeflake_render::OptionName;

use super::rename;
use crate::EditError;

fn name(text: &str) -> OptionName {
    OptionName::from(text.to_owned())
}

fn renamed(text: &str, from: &str, to: &str) -> Result<String, EditError> {
    rename(text, &name(from), &name(to))
}

#[test]
fn the_name_changes_and_the_value_stays() {
    let cases = [
        (
            "{ a.b = f x; # why\n}",
            "a.b",
            "a.c",
            "{ a.c = f x; # why\n}",
        ),
        ("{ a.b = 1; }", "a.b", "c.d.e", "{ c.d.e = 1; }"),
        ("{ config.a.b = 1; }", "a.b", "c.d", "{ config.c.d = 1; }"),
        (
            "{\n  a = {\n    b = {\n      c = 1; # why\n      d = 2;\n    };\n  };\n}",
            "a.b.c",
            "a.x",
            "{\n  a = {\n    b = {\n      d = 2;\n    };\n    x = 1; # why\n  };\n}",
        ),
        (
            "{\n  a = {\n    b = 1;\n  };\n  z = 1;\n}",
            "a.b",
            "c.d",
            "{\n  c.d = 1;\n  z = 1;\n}",
        ),
        (
            "{\n  a = {\n    b = 1; # why\n  }; # set\n}",
            "a.b",
            "c",
            "{\n  c = 1; # why # set\n}",
        ),
        (
            "{ config = lib.mkIf x { a.b = 1; }; }",
            "a.b",
            "c",
            "{ config = lib.mkIf x { c = 1; }; }",
        ),
    ];

    for (text, from, to, wanted) in cases {
        assert_eq!(renamed(text, from, to).as_deref(), Ok(wanted));
    }
}

#[test]
fn a_clash_is_refused() {
    let cases = [
        (
            "{ a.b = 1; a.c = 2; }",
            EditError::AlreadySet("a.c".to_owned()),
        ),
        (
            "{ a.b = 1; a.c.d = 2; }",
            EditError::AlreadySet("a.c".to_owned()),
        ),
        ("{ a.b = 1; a.b = 2; }", EditError::Several),
        ("{ a = { inherit b; }; }", EditError::Inherited),
    ];

    for (text, wanted) in cases {
        assert_eq!(renamed(text, "a.b", "a.c"), Err(wanted), "{text}");
    }

    assert_eq!(
        renamed("{ a.b = 1; x = y; }", "a.b", "x.z"),
        Err(EditError::AlreadySet("x".to_owned()))
    );
    assert_eq!(
        renamed("{ a.b = 1; x = { inherit z; }; }", "a.b", "x.z"),
        Err(EditError::AlreadySet("x.z".to_owned()))
    );
}

#[test]
fn a_new_name_outside_of_the_expression_is_refused() {
    assert_eq!(
        renamed("{ a = rec { b = 1; }; }", "a.b", "c.b"),
        Err(EditError::NoSharedSet)
    );
    assert_eq!(
        renamed("{\n  a = {\n    b = 1; # why\n  }; z = 2;\n}", "a.b", "c"),
        Err(EditError::NoSharedSet)
    );
}
