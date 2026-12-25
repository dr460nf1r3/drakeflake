use super::*;
use crate::hub::ownfiles::values::{remove, rewrite};

const CONDITION: &str = "{ lib, x, ... }:\n{\n  services.a.enable = lib.mkIf x (\n    # why\n    false\n  );\n  b = 1;\n}\n";

fn removed(fixture: &Fixture, file: &str) -> Result<OwnPlan, OwnFileError> {
    remove(
        &fixture.hub,
        &fixture.hub.nix(),
        &enable().name,
        Path::new(file),
    )
}

fn rewritten(fixture: &Fixture, text: &str) -> Result<OwnPlan, OwnFileError> {
    rewrite(
        &fixture.hub,
        &fixture.hub.nix(),
        &enable().name,
        Path::new("own.nix"),
        text,
    )
}

#[test]
fn a_place_tells_what_can_be_done_there() {
    let fixture = Fixture::new();
    let look = |file: &str| {
        place(
            &Files::look(fixture.dir.path().to_path_buf()),
            &enable(),
            PathBuf::from(file),
        )
    };

    let plain = look("own.nix");
    assert_eq!(plain.expression, None);
    assert_eq!(plain.removal, Ok(()));

    fixture.write("own.nix", CONDITION);
    let condition = look("own.nix");
    condition.input.unwrap_err();
    assert_eq!(
        condition.expression.as_deref(),
        Some("lib.mkIf x (\n    # why\n    false\n  )")
    );
    assert_eq!(condition.removal, Ok(()));

    fixture.write("own.nix", "{ services.a = { inherit enable; }; }");
    let inherited = look("own.nix");
    assert_eq!(inherited.expression, None);
    assert_eq!(
        inherited.removal,
        Err(inherited.input.unwrap_err().to_string())
    );

    fixture.write("flake.nix", OWN);
    assert_eq!(
        look("flake.nix").removal,
        Err(OwnFileError::FlakeFile.to_string())
    );
    assert!(matches!(
        removed(&fixture, "flake.nix"),
        Err(OwnFileError::FlakeFile)
    ));
}

#[test]
fn a_removal_says_what_is_left() {
    let fixture = Fixture::new();
    std::fs::create_dir_all(fixture.dir.path().join("hosts")).unwrap();

    let note = |definitions: &'static str| {
        *fixture.definitions.lock().unwrap() = definitions;
        removed(&fixture, "own.nix").unwrap().notes.concat()
    };

    let only = r#"{"default":true,"files":["/nix/store/x-source/own.nix"]}"#;
    assert!(note(only).contains("goes back to its default"));

    let without_default = r#"{"default":false,"files":["/nix/store/x-source/own.nix"]}"#;
    assert!(note(without_default).contains("has no default"));
    assert!(note("no JSON").contains("was not checked"));

    fixture.write(
        "hosts/alpha.nix",
        "{ lib, ... }: { services.a.enable = lib.mkDefault true; }",
    );
    fixture.write("drakeflake.nix", &format!("{HEADER}{OWN}"));

    assert_eq!(
        note(
            r#"{"default":true,"files":["/nix/store/x-source/own.nix","/nix/store/x-source/drakeflake.nix, via option imports","/nix/store/y-source/nixos/a.nix"]}"#
        ),
        "This option is also set in: drakeflake.nix (written by DrakeFlake), hosts/alpha.nix, 1 other module."
    );
}

#[test]
fn a_system_option_of_the_same_name_does_not_set_the_one_of_a_user() {
    let fixture = Fixture::new();
    fixture.write("home.nix", OWN);

    let plan = remove(
        &fixture.hub,
        &fixture.hub.nix(),
        &"home-manager.users.alice.services.a.enable".into(),
        Path::new("home.nix"),
    )
    .unwrap();

    assert_eq!(plan.changes.own()[0].after, "{ ... }:\n{\n}\n");
    assert_eq!(
        plan.notes,
        ["No other file was found that sets this option."]
    );
}

#[test]
fn a_removed_setting_can_come_back() {
    let fixture = Fixture::new();
    fixture.write("own.nix", CONDITION);
    let plan = removed(&fixture, "own.nix").unwrap();
    *fixture.value.lock().unwrap() = r#"{"_drakeflakeError":true}"#;

    let (outcome, verdicts) = fixture.apply(&plan.changes);
    assert!(outcome.is_success());
    assert!(matches!(
        verdicts.as_slice(),
        [Verdict::Broken {
            option: _,
            error: _
        }]
    ));
    assert_eq!(
        fixture.read("own.nix"),
        "{ lib, x, ... }:\n{\n  b = 1;\n}\n"
    );

    assert!(fixture.apply(&plan.changes.reversed()).0.is_success());
    assert_eq!(fixture.read("own.nix"), CONDITION);
}

#[test]
fn the_same_value_from_another_file_is_fine_after_a_removal() {
    let fixture = Fixture::new();
    let plan = removed(&fixture, "own.nix").unwrap();
    *fixture.value.lock().unwrap() = "false";

    assert_eq!(fixture.apply(&plan.changes).1, [Verdict::AsWanted]);
}

#[test]
fn an_expression_is_checked_first_only_when_it_needs_nothing_of_the_file() {
    let fixture = Fixture::new();
    fixture.write("own.nix", CONDITION);

    let plan = rewritten(&fixture, "lib.mkIf (!x) (\n    true\n  )").unwrap();
    assert_eq!(
        plan.changes.own()[0].after,
        CONDITION.replace(
            "lib.mkIf x (\n    # why\n    false",
            "lib.mkIf (!x) (\n    true"
        )
    );
    assert_eq!(plan.notes.len(), 1);
    assert_eq!(fixture.apply(&plan.changes).1, [Verdict::AsWanted]);

    assert_eq!(
        rewritten(&fixture, "1 == 1").unwrap().notes,
        Vec::<String>::new()
    );
    assert!(matches!(
        rewritten(&fixture, "true; c = 2"),
        Err(OwnFileError::Edit(_))
    ));
}
