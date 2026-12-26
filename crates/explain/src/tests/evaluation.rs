use super::*;

#[test]
fn an_undefined_variable_has_its_position() {
    for name in ["undefined.cppnix", "undefined.lix", "undefined.determinate"] {
        let Cause::UndefinedVariable { name, at: place } = cause_of(name) else {
            panic!("{name}");
        };

        assert_eq!(name, "pkgs");
        assert_eq!(at(place.as_ref()), ("undefined.nix", 3));
    }

    assert_unknown("error: undefined variables are bad");
}

#[test]
fn a_terminal_with_colours_and_progress_gives_the_same() {
    for name in [
        "undefined.nix-terminal",
        "undefined.lix-terminal",
        "undefined.nh",
    ] {
        let Cause::UndefinedVariable { name, at: place } = cause_of(name) else {
            panic!("{name}");
        };

        assert_eq!(name, "nopkgs");
        assert_eq!(at(place.as_ref()), ("flake.nix", 14));
    }
}

#[test]
fn a_syntax_error_keeps_what_the_parser_expected() {
    for (name, expected) in [
        ("syntax.cppnix", "unexpected '=', expecting ';'"),
        ("syntax.lix", "expecting ';' to end binding"),
    ] {
        let Cause::Syntax { message, at: place } = cause_of(name) else {
            panic!("{name}");
        };

        assert_eq!(message, expected);
        assert_eq!(at(place.as_ref()), ("syntax.nix", 4));
    }

    assert_unknown("error: syntax errors, no less");
}

#[test]
fn a_missing_attribute_of_pkgs_is_a_package() {
    for (name, attribute, package) in [
        ("missing.cppnix", "hostNam", false),
        ("missing.lix", "hostNam", false),
        ("pkgsmissing.cppnix", "no-such-package", true),
        ("pkgsmissing.lix", "no-such-package", true),
    ] {
        let Cause::MissingAttribute {
            name,
            in_packages,
            at: place,
        } = cause_of(name)
        else {
            panic!("{name}");
        };

        assert_eq!((name.as_str(), in_packages), (attribute, package));
        assert!(place.is_some());
    }

    assert_unknown("error: attribute 'x' in selection path 'a.x' not found");
}

#[test]
fn an_option_that_does_not_exist_names_its_files() {
    for name in ["unknown.cppnix", "unknown.lix"] {
        let Cause::UnknownOption { name, files } = cause_of(name) else {
            panic!("{name}");
        };

        assert_eq!(name, "services.opensh");
        assert_eq!(names(&files), ["unknown.nix"]);
    }

    assert_unknown("error: The option `a' is a bad idea.");
}

#[test]
fn a_value_of_the_wrong_type_names_the_type() {
    for name in ["wrongtype.cppnix", "wrongtype.lix"] {
        let Cause::WrongType {
            name,
            expected,
            files,
        } = cause_of(name)
        else {
            panic!("{name}");
        };

        assert_eq!(name, "services.openssh.enable");
        assert_eq!(expected, "boolean");
        assert_eq!(names(&files), ["wrongtype.nix"]);
    }

    assert_unknown("error: A definition for option `a' is odd.");
}

#[test]
fn a_type_error_inside_the_check_still_names_the_type() {
    let output = "error: A definition for option `a.b' is not of type `list of string'. TypeError: expected a list\n       Definition values:\n       - In `/nix/store/x-source/a.nix': 1\n";

    assert_eq!(
        explain(output),
        Some(Cause::WrongType {
            name: "a.b".into(),
            expected: "list of string".to_owned(),
            files: vec!["/nix/store/x-source/a.nix".to_owned()],
        })
    );
}

#[test]
fn conflicting_values_name_both_files() {
    for name in ["conflict.cppnix", "conflict.lix"] {
        let Cause::Conflict { name, files } = cause_of(name) else {
            panic!("{name}");
        };

        assert_eq!(name, "networking.hostName");
        assert_eq!(names(&files), ["conflict2.nix", "conflict.nix"]);
    }
}

#[test]
fn an_option_without_a_value_is_named() {
    for name in ["novalue.cppnix", "novalue.lix"] {
        assert_eq!(
            cause_of(name),
            Cause::NoValue {
                name: "demo.name".into()
            }
        );
    }
}

#[test]
fn infinite_recursion_is_recognised() {
    for name in ["recursion.cppnix", "recursion.lix"] {
        assert_eq!(cause_of(name).key(), "recursion");
    }

    assert_unknown("error: infinite recursion encountered, or not");
}

#[test]
fn each_failed_assertion_is_kept_with_all_its_lines() {
    for name in ["assertion.cppnix", "assertion.lix"] {
        assert_eq!(
            cause_of(name),
            Cause::Assertion {
                failed: vec![
                    "The option `services.foo.bar' must be set.".to_owned(),
                    "Second problem\nwith two lines.".to_owned(),
                ]
            }
        );
    }

    assert_unknown("error: Failed assertions, all of them");
}

#[test]
fn a_file_that_git_does_not_track_is_named() {
    assert_eq!(
        cause_of("untracked.cppnix"),
        Cause::Untracked {
            file: "/home/alice/system/flake.nix".to_owned()
        }
    );

    assert_eq!(cause_of("untracked.lix").key(), "unknown");
}
