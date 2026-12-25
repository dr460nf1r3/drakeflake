use drakeflake_render::NixValue;
use serde_json::json;

use super::*;

const PORT: &str = "16 bit unsigned integer; between 0 and 65535 (both inclusive)";

#[test]
fn kinds() {
    assert_eq!(OptionType::from("boolean").kind(), "bool");
    assert_eq!(OptionType::from("signed integer").kind(), "int");
    assert_eq!(
        OptionType::from(PORT).bounds(),
        (Some(0), Some(i64::from(u16::MAX)))
    );
    assert_eq!(
        OptionType::from("positive integer, meaning >0").bounds(),
        (Some(1), None)
    );
    assert_eq!(
        OptionType::from("unsigned integer, meaning >=0").bounds(),
        (Some(0), None)
    );
    assert_eq!(OptionType::from("list of string").kind(), "list");
    assert_eq!(
        OptionType::from("attribute set of (submodule)").kind(),
        "raw"
    );
    assert_eq!(OptionType::from("package").kind(), "package");
    assert_eq!(OptionType::from("absolute path").kind(), "path");
    assert_eq!(
        OptionType::from("strings concatenated with \"\\n\"").kind(),
        "text"
    );
    assert_eq!(
        OptionType::from("string matching the pattern [a-z]+").kind(),
        "string"
    );
    assert_eq!(OptionType::from("string or signed integer").kind(), "raw");
    assert_eq!(OptionType::from("something exotic").kind(), "raw");
    assert_eq!(OptionType::from("list of (submodule)").kind(), "raw");
    assert_eq!(OptionType::from("floating point number").kind(), "float");
}

#[test]
fn a_container_of_numbers_has_no_number_editor() {
    for type_name in [
        "attribute set of signed integer",
        "null or (lazy attribute set of floating point number)",
        "non-empty list of signed integer",
        "function that evaluates to a(n) signed integer",
    ] {
        assert_eq!(OptionType::from(type_name).kind(), "raw", "{type_name}");
    }
}

#[test]
fn a_non_empty_type_keeps_the_case_of_its_choices() {
    let ty = OptionType::from(r#"non-empty (list of (one of "Alpha", "Beta"))"#);
    assert_eq!(
        parse_input(&ty, "Alpha"),
        Ok(NixValue::List(vec![NixValue::Str("Alpha".into())]))
    );
    parse_input(&ty, "alpha").unwrap_err();
}

#[test]
fn nullable_types() {
    let ty = OptionType::from("null or boolean");
    assert!(ty.nullable);
    assert_eq!(ty.kind(), "bool");
    assert_eq!(parse_input(&ty, "null"), Ok(NixValue::Null));

    let list = OptionType::from("null or (list of string)");
    assert!(list.nullable);
    assert_eq!(list.kind(), "list");

    parse_input(&OptionType::from("boolean"), "null").unwrap_err();
}

#[test]
fn enums() {
    let ty = OptionType::from(r#"one of "auto", "manual", 3"#);
    assert_eq!(ty.choices(), vec!["auto", "manual", "3"]);
    assert_eq!(
        parse_input(&ty, "manual"),
        Ok(NixValue::Str("manual".into()))
    );
    assert_eq!(parse_input(&ty, "3"), Ok(NixValue::Int(3)));
    parse_input(&ty, "other").unwrap_err();

    let tricky = OptionType::from(r#"one of "a or b", "c"d", "e\f""#);
    assert_eq!(tricky.choices(), vec!["a or b", "c\"d", "e\\f"]);
    assert_eq!(OptionType::from("one of \"unterminated").kind(), "raw");
}

#[test]
fn bool_words() {
    let ty = OptionType::from("boolean");
    for word in ["true", "yes", "on", "1", " TRUE "] {
        assert_eq!(parse_input(&ty, word), Ok(NixValue::Bool(true)), "{word}");
    }

    for word in ["false", "no", "off", "0"] {
        assert_eq!(parse_input(&ty, word), Ok(NixValue::Bool(false)), "{word}");
    }

    parse_input(&ty, "maybe").unwrap_err();
}

#[test]
fn int_and_port_range() {
    let ty = OptionType::from("signed integer");
    assert_eq!(parse_input(&ty, "8080"), Ok(NixValue::Int(8080)));
    assert_eq!(parse_input(&ty, "-5"), Ok(NixValue::Int(-5)));
    parse_input(&ty, "abc").unwrap_err();
    parse_input(&ty, "99999999999999999999999").unwrap_err();

    let port = OptionType::from(PORT);
    assert_eq!(parse_input(&port, "443"), Ok(NixValue::Int(443)));
    parse_input(&port, "99999").unwrap_err();
    parse_input(&port, "-1").unwrap_err();
}

#[test]
fn lists() {
    assert_eq!(
        parse_input(&OptionType::from("list of string"), "a b\n\nc, d\n"),
        Ok(NixValue::List(vec![
            NixValue::Str("a b".into()),
            NixValue::Str("c, d".into()),
        ]))
    );
    assert_eq!(
        parse_input(
            &OptionType::from(format!("list of {PORT}").as_str()),
            "22, 80 443"
        ),
        Ok(NixValue::List(vec![
            NixValue::Int(22),
            NixValue::Int(80),
            NixValue::Int(443)
        ]))
    );
    let err = parse_input(
        &OptionType::from(format!("list of {PORT}").as_str()),
        "22 nope",
    );

    assert_eq!(
        err,
        Err(InputError::Item {
            number: 2,
            cause: Box::new(InputError::NotWholeNumber("nope".to_owned()))
        })
    );
    assert_eq!(
        parse_input(
            &OptionType::from("list of package"),
            "git, kdePackages.kate"
        ),
        Ok(NixValue::List(vec![
            NixValue::Raw("pkgs.git".into()),
            NixValue::Raw("pkgs.kdePackages.kate".into()),
        ]))
    );
}

#[test]
fn packages_paths_raw() {
    let pkg = OptionType::from("package");
    assert_eq!(
        parse_input(&pkg, "pkgs.firefox"),
        Ok(NixValue::Raw("pkgs.firefox".into()))
    );
    parse_input(&pkg, "rm -rf /").unwrap_err();
    parse_input(&pkg, "").unwrap_err();

    let path = OptionType::from("absolute path");
    assert_eq!(
        parse_input(&path, " relative ").unwrap_err().to_string(),
        "\"relative\" is not absolute (start with /)"
    );
    assert_eq!(
        parse_input(&path, " /etc/x "),
        Ok(NixValue::Str("/etc/x".into()))
    );

    let raw = OptionType::from("attribute set of string");
    parse_input(&raw, "{ a = \"}\"; }").unwrap();
    parse_input(&raw, "{ a = 1;").unwrap_err();
    parse_input(&raw, "[ ) ").unwrap_err();
    parse_input(&raw, "\"open").unwrap_err();
    parse_input(&raw, "   ").unwrap_err();
}

#[test]
fn raw_input_cannot_hide_a_binding_in_a_string_or_comment() {
    let raw = OptionType::from("attribute set of string");

    for escape in ["'' \" '' ) ; evil = ( '' \" ''", "{ } # )\n; evil = ("] {
        assert!(
            matches!(parse_input(&raw, escape), Err(InputError::Expression(_))),
            "{escape}"
        );
    }

    assert_eq!(
        parse_input(&raw, "''a)''"),
        Ok(NixValue::Raw("''a)''".into()))
    );
    parse_input(&raw, "{ a = \"(\"; } # ]").unwrap();
}

#[test]
fn values_to_editor_text() {
    assert_eq!(
        value_to_input(&OptionType::from("boolean"), &json!(true)),
        Some("true".into())
    );
    assert_eq!(
        value_to_input(&OptionType::from("list of string"), &json!(["a", "b"])),
        Some("a\nb".into())
    );
    assert_eq!(
        value_to_input(
            &OptionType::from(format!("list of {PORT}").as_str()),
            &json!([22_u16, 80_u16])
        ),
        Some("22 80".into())
    );
    assert_eq!(
        value_to_input(&OptionType::from("boolean"), &json!(null)),
        None
    );
    assert_eq!(
        value_to_input(&OptionType::from("null or string"), &json!(null)),
        Some("null".into())
    );
    assert_eq!(
        value_to_input(
            &OptionType::from("attribute set of string"),
            &json!({"a": "b"})
        ),
        Some("{\n  a = \"b\";\n}".into())
    );
    assert_eq!(
        value_to_input(
            &OptionType::from("attribute set of package"),
            &json!({"a": {"_drakeflakeDrv": "x"}})
        ),
        None
    );
}

#[test]
fn display() {
    assert_eq!(display_value(&json!(true)), "true");
    assert_eq!(display_value(&json!([])), "[ ]");
    assert_eq!(display_value(&json!([1_u8, "a"])), "[\n  1\n  \"a\"\n]");
    assert_eq!(
        display_value(&json!({"_drakeflakeDrv": "firefox-1.0"})),
        "«derivation firefox-1.0»"
    );
    assert_eq!(
        display_value(&json!({"_drakeflakeOpaque": "lambda"})),
        "«lambda»"
    );
}

#[test]
fn shapes() {
    assert_eq!(value_shape("boolean"), ValueShape::Scalar);
    assert_eq!(value_shape(PORT), ValueShape::Scalar);
    assert_eq!(value_shape("list of (submodule)"), ValueShape::List);
    assert_eq!(value_shape("null or (list of string)"), ValueShape::List);
    assert_eq!(value_shape("non-empty (list of string)"), ValueShape::List);
    assert_eq!(value_shape("lines"), ValueShape::List);
    assert_eq!(
        value_shape("null or strings concatenated with \"\\n\""),
        ValueShape::List
    );
    assert_eq!(
        value_shape("attribute set of (submodule)"),
        ValueShape::Attrs
    );
    assert_eq!(
        value_shape("lazy attribute set of string"),
        ValueShape::Attrs
    );
    assert_eq!(value_shape("submodule"), ValueShape::Attrs);
    assert_eq!(value_shape("nixpkgs config"), ValueShape::PackageConfig);
    assert_eq!(value_shape("string or signed integer"), ValueShape::Scalar);
    assert_eq!(value_shape(""), ValueShape::Scalar);
}

#[test]
fn never_panics_on_garbage() {
    for ty in [
        "",
        "(",
        ")",
        "null or ",
        "one of ",
        "list of ",
        "list of list of list of list of list of list of string",
        "between",
        "integer between and",
        "non-empty (",
        "((((",
        "null or null or null or boolean",
    ] {
        let parsed = OptionType::from(ty);
        drop(parse_input(&parsed, ""));
        drop(parse_input(&parsed, "\u{0}\"[{("));
    }
}

#[test]
fn input_errors_keep_their_wording() {
    let item = InputError::Item {
        number: 3,
        cause: Box::new(InputError::BelowMinimum {
            value: -1,
            minimum: 0,
        }),
    };

    assert_eq!(item.to_string(), "Item 3: -1 is below the minimum of 0");
    assert!(
        core::error::Error::source(&item).is_none(),
        "the message already holds the cause"
    );
    assert_eq!(
        InputError::NotOneOf(vec!["a".to_owned(), "b".to_owned()]).to_string(),
        "Must be one of: a, b"
    );
    assert_eq!(
        InputError::Expression(ExpressionError::Empty).to_string(),
        "Enter a Nix expression"
    );
}

/// Every string of up to three characters from an alphabet that holds each escape Nix knows.
fn short_strings() -> Vec<String> {
    const ALPHABET: [char; 10] = ['a', '"', '\\', '$', '{', '}', '\n', '\r', '\t', 'é'];

    let mut strings = vec![String::new()];
    let mut longest = vec![String::new()];

    for _ in 0..3_u8 {
        longest = longest
            .iter()
            .flat_map(|prefix| ALPHABET.iter().map(move |ch| format!("{prefix}{ch}")))
            .collect();
        strings.extend(longest.iter().cloned());
    }

    strings
}

#[test]
fn rnix_reads_back_every_rendered_string() {
    use rnix::ast;

    for text in short_strings() {
        let rendered = drakeflake_render::render_string(&text);
        let parsed = rnix::Root::parse(&rendered);
        let Some(ast::Expr::Str(string)) = parsed.tree().expr() else {
            panic!("{rendered} is not a string");
        };

        let read: String = string
            .normalized_parts()
            .into_iter()
            .map(|part| match part {
                ast::InterpolPart::Literal(literal) => literal,
                ast::InterpolPart::Interpolation(_) => panic!("{rendered} interpolates"),
            })
            .collect();

        assert!(parsed.errors().is_empty(), "{rendered}");
        assert_eq!(read, text, "{rendered}");
    }
}
