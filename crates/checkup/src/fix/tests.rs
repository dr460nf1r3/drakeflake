use drakeflake_exec::testing::{ScriptedRunner, success};

use super::*;

const TEXT: &str = "{\n  a = a;\n  b = (1);\n}\n";

fn replace(old: &str, new: &str) -> Fix {
    let start = TEXT.find(old).unwrap();

    Fix::Replace(Replacement {
        range: start..start + old.len(),
        old: old.to_owned(),
        new: new.to_owned(),
    })
}

fn apply(text: &str, fixes: &[Fix]) -> Result<String, CheckupError> {
    let (_runner, exec) = ScriptedRunner::start(|call| {
        let copy = call.args.last().unwrap();
        let copied = std::fs::read_to_string(copy).unwrap();
        std::fs::write(copy, copied.replace("  a = a;\n", "")).unwrap();
        Ok(success(""))
    });

    fixed(&exec, "a.nix", text, fixes)
}

#[test]
fn several_replacements_keep_their_places() {
    let done = apply(
        TEXT,
        &[
            replace("a = a;", "inherit a;"),
            replace("(1)", "1"),
            replace("b = (1);", "c = 2;"),
        ],
    )
    .unwrap();

    assert_eq!(done, "{\n  inherit a;\n  b = 1;\n}\n");
}

#[test]
fn a_file_that_changed_since_is_left_alone() {
    let error = apply("{\n  other = 1;\n}\n", &[replace("a = a;", "inherit a;")]).unwrap_err();

    assert!(matches!(error, CheckupError::NothingToFix(_)), "{error}");
}

#[test]
fn a_fix_that_breaks_the_file_is_refused() {
    let error = apply(TEXT, &[replace("(1)", "(")]).unwrap_err();

    assert!(matches!(error, CheckupError::Broken(_)), "{error}");
}

#[test]
fn dead_code_is_removed_from_a_copy() {
    assert_eq!(apply(TEXT, &[Fix::DeadCode]).unwrap(), "{\n  b = (1);\n}\n");
}

#[test]
fn the_diff_names_no_temporary_file() {
    let shown = diff(&Context::system(), TEXT, &TEXT.replace("(1)", "1")).unwrap();

    assert_eq!(
        shown,
        "@@ -1,4 +1,4 @@\n {\n   a = a;\n-  b = (1);\n+  b = 1;\n }\n"
    );
}

#[test]
fn nothing_follows_an_input_that_is_removed() {
    let text =
        "{\n  inputs.a.url = \"a\";\n  inputs.b.url = \"b\";\n  outputs = { ... }: { };\n}\n";

    let remove = Fix::RemoveInput("b".to_owned());

    let follow = Fix::Follow {
        parent: "a".to_owned(),
        child: "c".to_owned(),
        target: "b".to_owned(),
    };

    for fixes in [[remove.clone(), follow.clone()], [follow, remove]] {
        assert_eq!(
            apply(text, &fixes).unwrap(),
            "{\n  inputs.a.url = \"a\";\n  outputs = { ... }: { };\n}\n"
        );
    }
}
