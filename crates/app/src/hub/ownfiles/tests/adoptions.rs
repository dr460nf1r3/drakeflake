use drakeflake_edit::EditError;
use drakeflake_state::{InputMode, ManagedOption, Priority};

use super::*;
use crate::hub::ownfiles::adopting;

impl Fixture {
    /// With a generated file that the host imports.
    fn adopting(own: &str) -> Self {
        let fixture = Self::new();
        fixture.manage(&bool_state(&[("services.c.enable", "true")]));
        fixture.write("own.nix", own);
        fixture
    }

    fn adopt(&self, option: &OwnOption) -> Result<OwnPlan, OwnFileError> {
        adopting::plan(
            &self.hub,
            &self.hub.nix(),
            option,
            &self.dir.path().join("own.nix"),
        )
    }

    fn adopted(&self, option: &OwnOption) -> ManagedOption {
        let plan = self.adopt(option).unwrap();
        plan.changes.state_after().unwrap().options[&option.name].clone()
    }
}

fn option(name: &str, type_name: &str) -> OwnOption {
    OwnOption {
        name: name.into(),
        type_name: type_name.to_owned(),
    }
}

#[test]
fn a_setting_goes_to_drakeflake_and_back() {
    if !has_own_state(concat!(
        module_path!(),
        "::a_setting_goes_to_drakeflake_and_back"
    )) {
        return;
    }

    let own = "{ ... }:\n{\n  services.a.enable = true;\n  services.d.enable = true;\n}\n";
    let fixture = Fixture::adopting(own);
    let generated = fixture.read("drakeflake.nix");

    let plan = fixture.adopt(&enable()).unwrap();
    assert_eq!(fixture.read("own.nix"), own);
    let (outcome, verdicts) = fixture.apply(&plan.changes);
    assert!(outcome.is_success(), "{:?}", console_lines(&fixture.hub));
    assert_eq!(verdicts, [Verdict::AsWanted]);
    assert!(!fixture.read("own.nix").contains("services.a"));
    assert!(fixture.read("drakeflake.nix").contains("services.a.enable"));

    let after = plan.changes.state_after().unwrap().clone();
    fixture.hub.session().set_staged_plan(after);
    let name = enable().name;
    let back = moving::plan(&fixture.hub, &fixture.hub.nix(), &name, "own.nix").unwrap();
    assert!(fixture.apply(&back.changes).0.is_success());

    let mut lines: Vec<String> = fixture.read("own.nix").lines().map(str::to_owned).collect();
    let mut wanted: Vec<&str> = own.lines().collect();
    lines.sort();
    wanted.sort_unstable();
    assert_eq!(lines, wanted);
    assert_eq!(fixture.read("drakeflake.nix"), generated);
}

#[test]
fn the_undo_puts_both_files_back() {
    if !has_own_state(concat!(module_path!(), "::the_undo_puts_both_files_back")) {
        return;
    }

    let fixture = Fixture::adopting(OWN);
    let generated = fixture.read("drakeflake.nix");
    let plan = fixture.adopt(&enable()).unwrap();
    assert!(fixture.apply(&plan.changes).0.is_success());
    assert!(fixture.apply(&plan.changes.reversed()).0.is_success());
    assert_eq!(fixture.read("own.nix"), OWN);
    assert_eq!(fixture.read("drakeflake.nix"), generated);
}

#[test]
fn values_and_priorities_are_kept() {
    let typed = |input: &str| (InputMode::Typed, input.to_owned());
    let code = |input: &str| (InputMode::Expression, input.to_owned());

    let cases = [
        ("signed integer", "5", typed("5"), None),
        (
            "signed integer",
            "lib.mkDefault (-5)",
            typed("-5"),
            Some(Priority::Default),
        ),
        (
            "signed integer",
            "lib.mkForce 5",
            typed("5"),
            Some(Priority::Force),
        ),
        ("signed integer", "lib.mkOverride 90 5", typed("5"), None),
        ("list of string", "[ \"x\" \"y\" ]", typed("x\ny"), None),
        (
            "list of string",
            "lib.mkForce [ ]",
            typed(""),
            Some(Priority::Replace),
        ),
        (
            "list of string",
            "lib.mkBefore [ \"x\" ]",
            typed("x"),
            Some(Priority::Before),
        ),
        (
            "list of package",
            "with pkgs; [ git ]",
            code("with pkgs; [ git ]"),
            None,
        ),
        (
            "strings concatenated with \"\\n\"",
            "''\n  x\n  y\n''",
            typed("x\ny\n"),
            None,
        ),
        (
            "attribute set of string",
            "{ x = \"1\"; }",
            code("{ x = \"1\"; }"),
            None,
        ),
        ("absolute path", "./x.yaml", code("./x.yaml"), None),
    ];

    for (type_name, value, wanted, priority) in cases {
        let fixture = Fixture::adopting(&format!(
            "{{ lib, pkgs, ... }}: {{ a.b = {value}; c = 1; }}"
        ));

        let found = fixture.adopted(&option("a.b", type_name));
        assert_eq!((found.mode, found.input), wanted, "{value}");
        assert_eq!(found.priority, priority, "{value}");
    }
}

#[test]
fn a_path_leads_to_the_same_file() {
    let fixture = Fixture::adopting(OWN);
    std::fs::create_dir_all(fixture.dir.path().join("hosts")).unwrap();
    fixture.write("hosts/alpha.nix", "{ a.file = ./x.yaml; }");

    let file = option("a.file", "absolute path");
    let plan = adopting::plan(
        &fixture.hub,
        &fixture.hub.nix(),
        &file,
        Path::new("hosts/alpha.nix"),
    )
    .unwrap();

    assert_eq!(
        plan.changes.state_after().unwrap().options[&file.name].input,
        "./hosts/x.yaml"
    );
}

#[test]
fn what_stays_with_the_user_has_a_reason() {
    let refused = |own: &str, type_name: &str| {
        let fixture = Fixture::adopting(own);
        fixture.adopt(&option("a.b", type_name)).unwrap_err()
    };

    let edits = [
        (
            "{ inputs, ... }: { a.b = inputs.x; }",
            EditError::Needs("inputs".to_owned()),
        ),
        (
            "{ lib, ... }: { a.b = lib.mkOverride 80 1; }",
            EditError::Priority,
        ),
        (
            "{ lib, x, ... }: { a.b = lib.mkIf x 1; }",
            EditError::Condition,
        ),
        (
            "{ a.b = 1; imports = [ { a.b = 1; } ]; }",
            EditError::Several,
        ),
        ("{ b = 1; }", EditError::NotFound),
    ];

    for (own, wanted) in edits {
        let error = refused(own, "signed integer");
        assert!(
            matches!(&error, OwnFileError::Edit(found) if *found == wanted),
            "{own}: {error}"
        );
    }

    let default = "{ lib, ... }: { a.b = lib.mkDefault [ ]; }";
    refused(default, "list of string");
}

#[test]
fn a_module_of_home_manager_has_its_own_config() {
    let fixture = Fixture::adopting("{ }");
    fixture.write("home.nix", "{ config, ... }: { a.b = config.x; a.c = 1; }");

    let adopt = |last: &str| {
        let option = option(
            &format!("home-manager.users.alice.a.{last}"),
            "signed integer",
        );

        let home = Path::new("home.nix");
        let plan = adopting::plan(&fixture.hub, &fixture.hub.nix(), &option, home)?;
        Ok(plan.changes.state_after().unwrap().options[&option.name].clone())
    };

    assert!(matches!(
        adopt("b"),
        Err(OwnFileError::Edit(EditError::OtherConfig))
    ));
    assert_eq!(adopt("c").unwrap().input, "1");
}

#[test]
fn more_than_one_file_or_owner_is_refused() {
    let fixture = Fixture::adopting(OWN);
    std::fs::create_dir_all(fixture.dir.path().join("hosts")).unwrap();
    fixture.write("hosts/alpha.nix", OWN);
    assert!(matches!(
        fixture.adopt(&enable()),
        Err(OwnFileError::AlsoSetIn(files)) if files == "own.nix, hosts/alpha.nix"
    ));

    fixture.write("hosts/alpha.nix", "{ }");
    fixture.manage(&bool_state(&[("services.a.enable", "true")]));
    assert!(matches!(
        fixture.adopt(&enable()),
        Err(OwnFileError::Managed)
    ));
}

#[test]
fn lost_comments_and_hosts_are_told() {
    let fixture = Fixture::adopting("{\n  services.a.enable = true; # mine\n  b = 1;\n}\n");
    let notes = fixture.adopt(&enable()).unwrap().notes.join("\n");
    assert!(notes.contains("comment"), "{notes}");
    assert!(notes.contains("lose the setting: alpha"), "{notes}");
    assert!(!notes.contains("get the setting"), "{notes}");
}

#[test]
fn a_look_finds_the_one_file_that_can_give_the_setting() {
    let fixture = Fixture::adopting(OWN);
    let dir = fixture.dir.path();
    fixture.write("other.nix", OWN);
    let look = |files: &[&str]| {
        let files = files.iter().map(|file| dir.join(file)).collect();
        adopting::adoption(&Files::look(dir.to_path_buf()), enable(), files)
    };

    let found = look(&["drakeflake.nix", "own.nix", "own.nix"]).unwrap();
    assert_eq!(found.file, dir.join("own.nix"));
    assert_eq!(found.refusal, "");

    let refusal = look(&["own.nix", "other.nix"]).unwrap().refusal;
    assert!(refusal.ends_with("other.nix, own.nix"), "{refusal}");
    assert_eq!(look(&["drakeflake.nix"]), None);
}

#[test]
fn others_that_import_the_file_are_told() {
    let fixture = Fixture::adopting("{ programs.a.enable = true; }");
    fixture.write("home.nix", "{ programs.a.enable = true; }");
    let option = option("home-manager.users.alice.programs.a.enable", "boolean");
    let home = fixture.dir.path().join("home.nix");

    let plan = adopting::plan(&fixture.hub, &fixture.hub.nix(), &option, &home).unwrap();
    let notes = plan.notes.join("\n");
    assert!(
        notes.contains("Other hosts or users can import home.nix too."),
        "{notes}"
    );
}
