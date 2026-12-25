use super::*;

fn over(text: &str, value: &str, around: Around) -> Result<String, EditError> {
    overwrite(text, &"a.b".into(), value, around)
}

#[test]
fn the_wrapper_stays_or_goes() {
    let text = "{ lib, ... }:\n{\n  a.b = lib.mkForce (x + 1); # why\n}\n";

    assert_eq!(
        over(text, "-2", Around::Kept).unwrap(),
        text.replace("x + 1", "-2")
    );
    assert_eq!(
        over(text, "lib.mkDefault 2", Around::Replaced).unwrap(),
        text.replace("lib.mkForce (x + 1)", "lib.mkDefault 2")
    );
}

#[test]
fn a_function_gets_the_arguments_of_the_new_value() {
    assert_eq!(
        over("{ ... }: { a.b = 1; }", "(config.x)", Around::Kept).unwrap(),
        "{ config, ... }: { a.b = (config.x); }"
    );
}

#[test]
fn a_module_inside_of_another_one_has_another_config() {
    let nested = |outer: &str, inner: &str| format!("{outer}: {{ a = {inner}: {{ b = 1; }}; }}");
    let reached = nested("{ config, ... }", "{ ... }");
    over(&reached, "config.x", Around::Kept).unwrap();

    for (outer, inner) in [
        ("{ ... }", "{ ... }"),
        ("{ config, ... }", "{ config, ... }"),
    ] {
        let text = nested(outer, inner);
        assert_eq!(
            over(&text, "config.x", Around::Kept),
            Err(EditError::OtherConfig)
        );
        over(&text, "2", Around::Kept).unwrap();
    }
}
