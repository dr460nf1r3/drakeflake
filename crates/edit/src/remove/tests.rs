use drakeflake_render::OptionName;

use super::remove;
use crate::EditError;

fn without(text: &str) -> Result<String, EditError> {
    remove(text, &OptionName::from("a.b".to_owned()))
}

#[test]
fn only_the_setting_goes() {
    let cases = [
        ("{\n  a.b = 1; # why\n  c = 2;\n}\n", "{\n  c = 2;\n}\n"),
        (
            "{\n  a = {\n    b = 1;\n    c = 2;\n  };\n}",
            "{\n  a = {\n    c = 2;\n  };\n}",
        ),
        (
            "{\n  a = {\n    b = 1;\n  };\n  c = 2;\n}",
            "{\n  c = 2;\n}",
        ),
        ("{ a.b = 1; c = 2; }", "{ c = 2; }"),
        (
            "{\n  a.b = lib.mkIf x {\n    y = 1;\n  };\n  c = 2;\n}",
            "{\n  c = 2;\n}",
        ),
        (
            "{ config = { a.b = f 1; }; options = { }; }",
            "{ options = { }; }",
        ),
    ];

    for (text, wanted) in cases {
        assert_eq!(without(text).as_deref(), Ok(wanted), "{text}");
    }
}

#[test]
fn comments_of_others_keep_the_set() {
    let text = "{\n  a = {\n    # later: c\n    b = 1;\n  };\n}";
    assert_eq!(
        without(text).as_deref(),
        Ok("{\n  a = {\n    # later: c\n  };\n}")
    );
}

#[test]
fn unclear_places_are_refused() {
    let cases = [
        ("{ c = 1; }", EditError::NotFound),
        (
            "{ a.b = 1; imports = [ { a.b = 2; } ]; }",
            EditError::Several,
        ),
        ("{ a.b.c = 1; }", EditError::Partly),
        ("{ a = { inherit b; }; }", EditError::Inherited),
        ("f { a.b = 1; }", EditError::Computed),
    ];

    for (text, wanted) in cases {
        assert_eq!(without(text), Err(wanted), "{text}");
    }
}

#[test]
fn a_name_that_a_recursive_set_reads_stays() {
    let read = Err(EditError::Read("b".to_owned()));

    assert_eq!(without("{ a = rec { b = 1; c = b; }; }"), read);
    assert_eq!(without("{ a = rec { b = 1; c = { inherit b; }; }; }"), read);
    assert_eq!(
        without("{ a = rec { b = 1; c = b: b; }; }").as_deref(),
        Ok("{ a = rec { c = b: b; }; }")
    );
}
