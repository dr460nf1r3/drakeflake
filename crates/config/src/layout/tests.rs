use super::*;

#[test]
fn rules_are_listed_back_as_text() {
    let rules = LayoutConfig::parse_rules(
        "# remote access\nservices.openssh = remote-access\nservices = services.nix\n",
    )
    .unwrap();

    let config = LayoutConfig {
        mode: LayoutMode::Single,
        rules,
    };

    assert_eq!(
        config.rules_text(),
        "services.openssh = remote-access.nix\nservices = services.nix"
    );
}

#[test]
fn bad_rules_are_rejected() {
    for bad in [
        "services.openssh",
        "= x.nix",
        "a..b = x.nix",
        "a = /etc/x.nix",
        "a = ../x.nix",
        "a = sub/../x.nix",
        "a = we ird.nix",
        "a = ",
    ] {
        assert!(LayoutConfig::parse_rules(bad).is_err(), "{bad}");
    }

    assert_eq!(
        LayoutConfig::parse_rules("  \n# only comments\n"),
        Ok(Vec::new())
    );
}

#[test]
fn a_rule_in_a_config_file_goes_through_the_same_checks() {
    let parse = |file: &str| {
        toml::from_str::<LayoutConfig>(&format!(
            "[[rules]]\nprefix = \"services\"\nfile = \"{file}\"\n"
        ))
        .unwrap()
    };

    for bad in ["/abs/x.nix", "../x.nix", "a/../x.nix", "we ird.nix", ""] {
        assert_eq!(parse(bad).rules, Vec::new(), "{bad}");
    }

    let empty_prefix = "[[rules]]\nprefix = \"a..b\"\nfile = \"x.nix\"\n";
    assert_eq!(
        toml::from_str::<LayoutConfig>(empty_prefix).unwrap().rules,
        Vec::new()
    );

    let good = parse("./net/x");
    assert_eq!(good.rules.first().map(LayoutRule::file), Some("net/x.nix"));
}

#[test]
fn rules_that_are_not_even_a_table_with_both_keys_are_dropped_too() {
    let text = "[[layout.rules]]\nprefix = \"a\"\n\n[[layout.rules]]\nfile = \"x.nix\"\n";
    let config = toml::from_str::<crate::Config>(text).unwrap();

    assert_eq!(config.layout.rules, Vec::new());
    assert_eq!(dropped_rules(text).len(), 2);
}

#[test]
fn the_messages_name_the_rule_and_the_reason() {
    let text = "[[layout.rules]]\nprefix = \"services\"\nfile = \"/etc/x.nix\"\n";

    assert_eq!(
        dropped_rules(text),
        [
            "Ignored layout rule 1 (\"services\") in config.toml: \"/etc/x.nix\" must be a relative file name"
        ]
    );
}

#[test]
fn a_rule_built_in_code_stays_strict() {
    LayoutRule::new("services", "/abs.nix").unwrap_err();
    LayoutRule::new("services", "../x.nix").unwrap_err();
}

#[test]
fn a_bad_rule_line_names_its_line_and_problem() {
    assert_eq!(
        LayoutConfig::parse_rules("\nservices"),
        Err(RulesTextError::MissingEquals { line: 2 })
    );

    let error = LayoutConfig::parse_rules("a = ok.nix\nb = /etc/x.nix").unwrap_err();

    assert_eq!(
        error,
        RulesTextError::Rule {
            line: 2,
            error: LayoutRuleError::NotRelative("/etc/x.nix".to_owned()),
        }
    );
    assert_eq!(
        error.to_string(),
        "line 2: \"/etc/x.nix\" must be a relative file name"
    );
}

#[test]
fn generated_rules_survive_a_round_trip_through_text() {
    let prefixes = ["services", "services.openssh", "networking.firewall.enable"];
    let files = ["x.nix", "remote-access", "./dir/y.nix", "a_b-c"];
    let pads = ["", " ", "\t"];

    for prefix in prefixes {
        for file in files {
            for pad in pads {
                let text =
                    format!("# note\n{pad}{prefix}{pad}={pad}{file}{pad}# why\n\nservices = s");

                let rules = LayoutConfig::parse_rules(&text).unwrap();
                let config = LayoutConfig {
                    mode: LayoutMode::Single,
                    rules,
                };

                let listed = config.rules_text();
                let again = LayoutConfig::parse_rules(&listed).unwrap();

                assert_eq!(again, config.rules, "{text:?}");
                assert_eq!(
                    LayoutConfig {
                        mode: LayoutMode::Single,
                        rules: again,
                    }
                    .rules_text(),
                    listed,
                    "{text:?}"
                );
            }
        }
    }
}
