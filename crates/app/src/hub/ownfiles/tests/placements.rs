use drakeflake_edit::EditError;
use drakeflake_state::{InputMode, ManagedOption, Priority};
use drakeflake_validate::has_relative_path;

use super::*;
use crate::hub::ownfiles::placing;

const NAMES: &str = "list of string";

impl Fixture {
    fn with_hosts() -> Self {
        let fixture = Self::new();
        std::fs::create_dir_all(fixture.dir.path().join("hosts")).unwrap();
        fixture.write("hosts/alpha.nix", "{ }\n");
        fixture
    }

    fn offered(&self, placement: &Placement) -> Vec<(String, String)> {
        placing::targets(&self.hub, &self.hub.nix(), placement)
            .unwrap()
            .into_iter()
            .map(|each| (each.file, each.refusal))
            .collect()
    }

    fn placed(&self, placement: &Placement, file: &str) -> String {
        let plan = placing::plan(&self.hub, &self.hub.nix(), placement, file).unwrap();
        assert_eq!(plan.changes.generated(), []);
        plan.changes.own()[0].after.clone()
    }
}

fn placement(name: &str, option: ManagedOption) -> Placement {
    Placement {
        name: name.into(),
        option,
        files: Vec::new(),
    }
}

#[test]
fn a_single_value_only_goes_where_it_is_set() {
    let fixture = Fixture::with_hosts();
    let wanted = placement("services.a.enable", ManagedOption::typed("boolean", "true"));
    let taken = OwnFileError::TakesOneValue("own.nix".to_owned());

    assert_eq!(
        fixture.offered(&wanted),
        [
            ("own.nix".to_owned(), String::new()),
            ("hosts/alpha.nix".to_owned(), taken.to_string()),
        ]
    );

    let plan = placing::plan(&fixture.hub, &fixture.hub.nix(), &wanted, "own.nix").unwrap();
    let (outcome, verdicts) = fixture.apply(&plan.changes);
    assert!(outcome.is_success());
    assert_eq!(verdicts, [Verdict::AsWanted]);
    assert_eq!(fixture.read("own.nix"), OWN.replace("false", "true"));

    assert!(matches!(
        placing::plan(&fixture.hub, &fixture.hub.nix(), &wanted, "hosts/alpha.nix"),
        Err(OwnFileError::TakesOneValue(_))
    ));
}

#[test]
fn a_file_without_the_option_takes_it_as_well() {
    let fixture = Fixture::with_hosts();
    fixture.write("own.nix", "{\n  a.names = [ \"x\" ];\n}\n");
    let wanted = placement("a.names", ManagedOption::typed(NAMES, "y"));

    assert_eq!(
        fixture.placed(&wanted, "own.nix"),
        "{\n  a.names = [ \"x\" \"y\" ];\n}\n"
    );
    assert_eq!(
        fixture.placed(&wanted, "hosts/alpha.nix"),
        "{\n  a.names = [ \"y\" ];\n}\n"
    );
}

#[test]
fn the_priority_and_the_host_are_kept() {
    let fixture = Fixture::with_hosts();
    let forced = "{ lib, ... }: { a.b = lib.mkForce 1; }";
    fixture.write("own.nix", forced);

    let placed = |priority: Option<Priority>, host: Option<&str>| {
        let option = ManagedOption {
            priority,
            host: host.map(Into::into),
            ..ManagedOption::typed("signed integer", "2")
        };

        fixture.placed(&placement("a.b", option), "own.nix")
    };

    assert_eq!(placed(None, None), forced.replace('1', "2"));
    assert_eq!(
        placed(Some(Priority::Normal), None),
        forced.replace("lib.mkForce 1", "2")
    );
    assert_eq!(
        placed(Some(Priority::Default), None),
        forced.replace("mkForce 1", "mkDefault 2")
    );
    assert!(
        placed(None, Some("alpha"))
            .contains(r#"lib.mkIf (config.networking.hostName == "alpha") 2"#)
    );
}

#[test]
fn a_path_leads_to_the_same_file() {
    let fixture = Fixture::with_hosts();
    let option = ManagedOption {
        mode: InputMode::Expression,
        ..ManagedOption::typed("absolute path", "./secrets.yaml")
    };

    let placed = fixture.placed(&placement("a.file", option), "hosts/alpha.nix");
    assert!(has_relative_path(&placed));
    assert!(placed.contains("a.file = (../secrets.yaml);"), "{placed}");
}

#[test]
fn a_module_of_home_manager_takes_what_it_sets_itself() {
    let fixture = Fixture::with_hosts();
    fixture.write("home.nix", "{ programs.a.level = 1; }\n");

    let mut wanted = placement(
        "home-manager.users.alice.programs.a.level",
        ManagedOption::typed("signed integer", "2"),
    );

    wanted.files = vec![fixture.dir.path().join("home.nix")];
    assert_eq!(
        fixture.offered(&wanted)[0],
        ("home.nix".to_owned(), String::new())
    );
    assert_eq!(
        fixture.placed(&wanted, "home.nix"),
        "{ programs.a.level = 2; }\n"
    );

    wanted.option.host = Some("alpha".into());
    assert_eq!(
        fixture.offered(&wanted)[0].1,
        EditError::OtherConfig.to_string()
    );

    wanted.name = "home-manager.users.alice.programs.b".into();
    assert_eq!(
        fixture.offered(&wanted)[0].1,
        EditError::NotFound.to_string()
    );
}

#[test]
fn a_locked_file_that_sets_the_option_keeps_the_others_out() {
    let fixture = Fixture::with_hosts();
    let own = fixture.dir.path().join("own.nix");
    std::fs::set_permissions(&own, std::fs::Permissions::from_mode(0o444)).unwrap();

    let mut wanted = placement("services.a.enable", ManagedOption::typed("boolean", "true"));
    wanted.files = vec![own];
    let offered = fixture.offered(&wanted);
    assert!(offered[0].1.contains("not allowed to write"), "{offered:?}");
    assert!(offered[1].1.contains("already sets"), "{offered:?}");
}

#[test]
fn a_setting_of_drakeflake_is_not_written_twice() {
    let fixture = Fixture::with_hosts();
    let wanted = placement("services.b.enable", ManagedOption::typed("boolean", "true"));
    let refusal = || placing::targets(&fixture.hub, &fixture.hub.nix(), &wanted).unwrap_err();

    let state = bool_state(&[("services.b.enable", "true")]);
    fixture.manage(&state);
    assert!(matches!(refusal(), OwnFileError::Managed));

    fixture.manage(&ManagedState::default());
    fixture.hub.session().set_staged_plan(state);
    assert!(matches!(refusal(), OwnFileError::Unsaved));
}

#[test]
fn a_value_that_does_not_fit_is_refused() {
    let fixture = Fixture::with_hosts();
    let wanted = placement(
        "services.b.enable",
        ManagedOption::typed("boolean", "maybe"),
    );

    let offered = fixture.offered(&wanted);
    assert!(offered.iter().all(|(_, refusal)| !refusal.is_empty()));
}

#[test]
fn a_system_option_of_the_same_name_is_not_the_one_of_the_user() {
    let fixture = Fixture::with_hosts();
    fixture.write("own.nix", "{ programs.a.enable = false; }\n");

    let wanted = placement(
        "home-manager.users.alice.programs.a.enable",
        ManagedOption::typed("boolean", "true"),
    );

    let placed = fixture.placed(&wanted, "own.nix");
    assert!(placed.contains("programs.a.enable = false;"), "{placed}");
    assert!(
        placed.contains("home-manager.users.alice.programs.a.enable = true;"),
        "{placed}"
    );
}

#[test]
fn a_file_of_the_system_keeps_its_option_when_it_sets_the_one_of_the_user_too() {
    let fixture = Fixture::with_hosts();
    fixture.write("own.nix", "{ programs.a.enable = false; }\n");

    let mut wanted = placement(
        "home-manager.users.alice.programs.a.enable",
        ManagedOption::typed("boolean", "true"),
    );

    wanted.files = vec![fixture.dir.path().join("own.nix")];

    assert_eq!(
        fixture.offered(&wanted)[0],
        ("own.nix".to_owned(), EditError::NotFound.to_string())
    );
}

#[test]
fn a_list_keeps_the_items_of_the_file_unless_it_is_replaced() {
    let fixture = Fixture::with_hosts();
    let own = "{ lib, ... }:\n{\n  a.names = [ \"x\" ];\n}\n";
    fixture.write("own.nix", own);
    let mut wanted = placement("a.names", ManagedOption::typed(NAMES, "y"));

    wanted.option.priority = Some(Priority::After);
    let after = fixture.placed(&wanted, "own.nix");
    assert!(after.contains("lib.mkAfter ["), "{after}");
    assert!(
        after.contains("\"x\"") && after.contains("\"y\""),
        "{after}"
    );

    wanted.option.priority = Some(Priority::Replace);
    let replaced = fixture.placed(&wanted, "own.nix");
    assert!(!replaced.contains("\"x\""), "{replaced}");
}

#[test]
fn a_value_that_cannot_be_read_is_not_lost() {
    let fixture = Fixture::with_hosts();
    fixture.write("hosts/alpha.nix", "{ pkgs, ... }: { }\n");
    let unreadable = || OwnFileError::from(EditError::Expression);

    for (own, option, refusal) in [
        (
            "{ pkgs, ... }: { a.b = [ pkgs.git ]; }",
            ManagedOption::typed("list of package", "vim"),
            unreadable(),
        ),
        (
            "{ a.b = { x = 1; }; }",
            ManagedOption::typed("attribute set of signed integer", "{ y = 2; }"),
            unreadable(),
        ),
        (
            "{ a.b = [ \"x\" ]; }",
            ManagedOption {
                mode: InputMode::Expression,
                ..ManagedOption::typed(NAMES, "[ \"y\" ]")
            },
            OwnFileError::NotJoined,
        ),
    ] {
        fixture.write("own.nix", own);
        let offered = fixture.offered(&placement("a.b", option));
        assert_eq!(
            offered[0],
            ("own.nix".to_owned(), refusal.to_string()),
            "{own}"
        );
        assert_eq!(offered[1].1, "", "{own}");
    }
}
