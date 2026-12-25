use drakeflake_flake::Definition;
use serde_json::json;

use super::*;

const OWN: &str = "/nix/store/x-source/";

fn file(name: &str, text: &str) -> SourceFile {
    SourceFile {
        name: name.to_owned(),
        text: text.to_owned(),
    }
}

/// `definitions` are files with what the option is without them.
fn option(
    user: Option<&str>,
    name: &str,
    value: Value,
    definitions: &[(&str, Option<Value>)],
) -> SetOption {
    SetOption {
        user: user.map(UserName::from),
        loc: split_option_name(name),
        value,
        definitions: definitions
            .iter()
            .map(|(file, without)| Definition {
                file: if file.starts_with('/') {
                    (*file).to_owned()
                } else {
                    format!("{OWN}{file}")
                },
                without: without.clone(),
            })
            .collect(),
    }
}

fn found(files: &[SourceFile], options: &[SetOption]) -> Vec<(String, String, Reason)> {
    let candidates = candidates(files);

    useless_findings(files, &candidates, options, |file| {
        file.strip_prefix(OWN).map(str::to_owned)
    })
    .into_iter()
    .map(|finding| {
        let Kind::Useless(useless) = finding.kind else {
            panic!("{:?}", finding.kind)
        };

        (finding.file, finding.text, useless.reason)
    })
    .collect()
}

#[test]
fn the_three_reasons_are_told_apart() {
    let files = [
        file(
            "a.nix",
            "{ x.same = 1; x.twice = 2; x.lost = 3; x.used = 4; }",
        ),
        file("b.nix", "{ x.twice = 2; x.lost = 5; }"),
    ];

    let options = [
        option(None, "x.same", json!("1"), &[("a.nix", Some(json!("1")))]),
        option(
            None,
            "x.twice",
            json!("2"),
            &[("a.nix", Some(json!("2"))), ("b.nix", Some(json!("2")))],
        ),
        option(None, "x.lost", json!("5"), &[("b.nix", Some(json!("3")))]),
        option(None, "x.used", json!("4"), &[("a.nix", Some(json!("0")))]),
    ];

    let row = |file: &str, option: &str, reason| (file.to_owned(), option.to_owned(), reason);

    // Only one of the two equal settings can go.
    assert_eq!(
        found(&files, &options),
        [
            row("a.nix", "x.same", Reason::Default),
            row(
                "a.nix",
                "x.lost",
                Reason::Overridden(vec!["b.nix".to_owned()])
            ),
            row(
                "b.nix",
                "x.twice",
                Reason::SetTwice(vec!["a.nix".to_owned()])
            ),
        ]
    );
}

#[test]
fn a_file_that_the_host_does_not_import_is_not_overridden() {
    let files = [file("a.nix", "{ x.lost = 3; }")];
    let options = [option(None, "x.lost", json!("5"), &[("b.nix", None)])];
    assert_eq!(found(&files, &options), []);
}

#[test]
fn a_value_that_was_not_read_proves_nothing() {
    let files = [file("a.nix", "{ x.deep = { }; x.none = 1; }")];
    let deep = json!([{ "_drakeflakeOpaque": "list" }]);

    let options = [
        option(None, "x.deep", deep.clone(), &[("a.nix", Some(deep))]),
        option(None, "x.none", json!(null), &[("a.nix", None)]),
    ];

    assert_eq!(found(&files, &options), []);
}

#[test]
fn a_home_module_is_useless_only_for_every_user() {
    let files = [file("home.nix", "{ x.a = 1; x.b = 1; }")];

    let user = |user, first, second| {
        [
            option(Some(user), "x.a", json!("1"), &[("home.nix", Some(first))]),
            option(Some(user), "x.b", json!("1"), &[("home.nix", Some(second))]),
        ]
    };

    let options = [
        user("alice", json!("1"), json!("1")),
        user("bob", json!("1"), json!("2")),
    ]
    .concat();

    assert_eq!(
        found(&files, &options),
        [(
            "home.nix".to_owned(),
            "home-manager.users.alice.x.a".to_owned(),
            Reason::Default
        )]
    );
}

#[test]
fn what_describes_the_machine_is_left_alone() {
    let text = "{
  system.stateVersion = \"26.11\";
  networking.hostName = \"nixos\";
  warnings = [ ];
  home-manager.users.alice.home.stateVersion = \"26.11\";
  networking.domain = null;
}";

    let left: Vec<String> = candidates(&[file("a.nix", text), file("flake.nix", "{ a = 1; }")])
        .into_iter()
        .map(|candidate| candidate.name.to_string())
        .collect();

    assert_eq!(left, ["networking.domain"]);
}

#[test]
fn a_file_of_the_system_means_the_option_of_the_system() {
    let files = [file("a.nix", "{ programs.fish.enable = false; }")];
    let own = [("a.nix", Some(json!(false)))];

    let options = [
        option(
            Some("bob"),
            "programs.fish.enable",
            json!(true),
            &[("home.nix", None)],
        ),
        option(Some("bob"), "programs.git.enable", json!(true), &own),
        option(None, "programs.fish.enable", json!(false), &own),
    ];

    assert_eq!(
        found(&files, &options),
        [(
            "a.nix".to_owned(),
            "programs.fish.enable".to_owned(),
            Reason::Default
        )]
    );
}

#[test]
fn a_file_that_configures_home_manager_means_the_option_of_the_system() {
    let files = [file(
        "a.nix",
        "{ home-manager.users.bob.x.a = 1; programs.git.enable = false; }",
    )];

    let options = [
        option(
            Some("bob"),
            "x.a",
            json!("1"),
            &[("a.nix", Some(json!("2")))],
        ),
        option(
            Some("bob"),
            "programs.git.enable",
            json!(true),
            &[("home.nix", None)],
        ),
    ];

    assert_eq!(found(&files, &options), []);
}
