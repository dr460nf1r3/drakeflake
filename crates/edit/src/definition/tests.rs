use super::*;

fn of(text: &str) -> Result<Definition, EditError> {
    definition(text, &"a.b".into())
}

#[test]
fn a_priority_and_the_value_are_told_apart() {
    let cases = [
        ("5", Wrapper::None, "5"),
        ("(5)", Wrapper::None, "5"),
        ("lib.mkDefault 5", Wrapper::Default, "5"),
        ("mkForce (5)", Wrapper::Force, "5"),
        ("lib.mkOverride 90 5", Wrapper::Override(90), "5"),
        ("lib.mkBefore [ 5 ]", Wrapper::Before, "[ 5 ]"),
        ("lib.mkAfter [ 5 ]", Wrapper::After, "[ 5 ]"),
        ("toString 5", Wrapper::None, "toString 5"),
    ];

    for (value, wrapper, expression) in cases {
        let found = of(&format!("{{ lib, ... }}: {{ a.b = {value}; }}")).unwrap();
        assert_eq!(found.wrapper, wrapper, "{value}");
        assert_eq!(found.expression, expression, "{value}");
        assert_eq!(found.value.is_none(), expression.starts_with("to"));
    }
}

#[test]
fn what_would_not_be_the_same_setting_is_refused() {
    let cases = [
        ("a.b = lib.mkIf x 1;", EditError::Condition),
        ("a.b = if x then 1 else 2;", EditError::Condition),
        ("a = lib.mkIf x { b = 1; };", EditError::Condition),
        ("a.b = 1; a.b = 2;", EditError::Several),
        ("a.b = lib.mkMerge [ 1 2 ];", EditError::Several),
        ("a.b = lib.mkOrder 5 [ ];", EditError::Priority),
        ("a.b = lib.mkForce (lib.mkBefore [ ]);", EditError::Priority),
        ("a = lib.mkDefault { b = 1; };", EditError::Priority),
        ("a.b = /* why */ 1;", EditError::Comments),
        ("a.b = [ 1 # why\n ];", EditError::Comments),
        ("a = { inherit b; };", EditError::Inherited),
        ("a = f { b = 1; };", EditError::Computed),
    ];

    for (text, wanted) in cases {
        let text = format!("{{ lib, x, f, ... }}: {{ {text} }}");
        assert_eq!(of(&text), Err(wanted), "{text}");
    }
}
