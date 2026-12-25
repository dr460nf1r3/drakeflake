use super::super::entry::{EntryField, place_of, plan as plan_entry};
use super::*;

const ALICE_AND_BOB: &str = "{\n  users.users = {\n    alice.createHome = false;\n    bob = {\n      # who\n      createHome = false;\n    };\n  };\n}\n";
const MORE_OF_BOB: &str =
    "{\n  users.users.bob = {\n    isNormalUser = false;\n    uid = config.x;\n  };\n}\n";

impl Fixture {
    fn entry(&self, request: &EntryRequest) -> Result<OwnPlan, OwnFileError> {
        plan_entry(&self.hub, &self.hub.nix(), request)
    }

    fn removal(&self, files: &[&str]) -> Result<OwnPlan, OwnFileError> {
        self.entry(&EntryRequest::Remove(bob(files, &[])))
    }
}

fn bob(files: &[&str], fields: &[(&str, &str)]) -> OwnEntry {
    OwnEntry {
        entry: "users.users.bob".into(),
        files: files.iter().map(PathBuf::from).collect(),
        fields: fields
            .iter()
            .map(|(path, input)| EntryField {
                name: format!("users.users.bob.{path}").into(),
                type_name: "boolean".to_owned(),
                input: (*input).to_owned(),
            })
            .collect(),
    }
}

fn two_files() -> Fixture {
    let fixture = Fixture::new();
    fixture.write("own.nix", ALICE_AND_BOB);
    fixture.write("more.nix", MORE_OF_BOB);
    fixture
}

#[test]
fn each_value_goes_to_its_file_and_a_new_one_to_the_first() {
    let fixture = two_files();
    let plan = fixture
        .entry(&EntryRequest::Set(bob(
            &["own.nix", "more.nix"],
            &[
                ("isNormalUser", "true"),
                ("createHome", "true"),
                ("linger", "true"),
            ],
        )))
        .unwrap();

    let after: Vec<(&str, &str)> = plan
        .changes
        .own()
        .iter()
        .map(|change| (change.file.as_str(), change.after.as_str()))
        .collect();

    let more = MORE_OF_BOB.replace("isNormalUser = false", "isNormalUser = true");
    let own = "{\n  users.users = {\n    alice.createHome = false;\n    bob = {\n      # who\n      createHome = true;\n      linger = true;\n    };\n  };\n}\n";
    assert_eq!(after, [("more.nix", more.as_str()), ("own.nix", own)]);
    assert_eq!(plan.hosts.len(), 2);
    assert_eq!(plan.changes.checks().len(), 3);

    let (outcome, verdicts) = fixture.apply(&plan.changes);
    assert!(outcome.is_success());
    assert_eq!(verdicts, [Verdict::AsWanted]);
    assert_eq!(fixture.read("own.nix"), own);
    assert_eq!(fixture.read("more.nix"), more);
}

#[test]
fn a_value_that_cannot_be_written_names_its_option() {
    let fixture = two_files();
    let refusal = |files: &[&str], field| {
        fixture
            .entry(&EntryRequest::Set(bob(files, &[field])))
            .unwrap_err()
            .to_string()
    };

    let expression = refusal(&["more.nix"], ("uid", "true"));
    assert!(
        expression.starts_with("more.nix: users.users.bob.uid: The value is an expression"),
        "{expression}"
    );
    assert!(
        refusal(&["own.nix"], ("createHome", "maybe")).starts_with("users.users.bob.createHome: ")
    );
    assert_eq!(
        refusal(&["own.nix"], ("createHome", "false")),
        OwnFileError::File(FileError::SameValue).to_string()
    );

    fixture.write("more.nix", ALICE_AND_BOB);
    assert!(
        refusal(&["own.nix", "more.nix"], ("createHome", "true"))
            .ends_with(&OwnFileError::AlsoSetIn("own.nix, more.nix".to_owned()).to_string())
    );
}

#[test]
fn a_home_module_names_the_entry_without_the_user() {
    let fixture = Fixture::new();
    fixture.write("home.nix", "{\n  programs.a.x.on = false;\n}\n");

    let own = OwnEntry {
        entry: "home-manager.users.alice.programs.a.x".into(),
        files: vec!["home.nix".into()],
        fields: vec![EntryField {
            name: "home-manager.users.alice.programs.a.x.off".into(),
            type_name: "boolean".to_owned(),
            input: "true".to_owned(),
        }],
    };

    let plan = fixture.entry(&EntryRequest::Set(own.clone())).unwrap();
    assert_eq!(
        plan.changes.own()[0].after,
        "{\n  programs.a.x.on = false;\n  programs.a.x.off = true;\n}\n"
    );

    let removal = fixture.entry(&EntryRequest::Remove(own)).unwrap();
    assert_eq!(removal.changes.own()[0].after, "{\n}\n");
}

#[test]
fn a_removal_changes_all_files_and_asks_what_still_sets_the_entry() {
    let fixture = two_files();
    let plan = fixture.removal(&["own.nix", "more.nix"]).unwrap();
    assert_eq!(plan.changes.own().len(), 2);
    assert!(plan.notes[0].contains("comments"));

    *fixture.value.lock().unwrap() = r#"{"names":["alice"],"definitions":[],"required":[]}"#;
    let (outcome, verdicts) = fixture.apply(&plan.changes);
    assert!(outcome.is_success());
    assert_eq!(verdicts, [Verdict::AsWanted]);
    assert_eq!(
        fixture.read("own.nix"),
        "{\n  users.users = {\n    alice.createHome = false;\n  };\n}\n"
    );

    assert!(
        fixture
            .apply(&plan.changes.clone().reversed())
            .0
            .is_success()
    );
    assert_eq!(fixture.read("own.nix"), ALICE_AND_BOB);
    assert_eq!(fixture.read("more.nix"), MORE_OF_BOB);

    for (answer, files) in [
        (
            r#"{"names":["bob"],"definitions":[{"name":"bob","file":"/nix/store/x-lib/bob.nix","paths":[]}],"required":[]}"#,
            "/nix/store/x-lib/bob.nix",
        ),
        (r#"{"names":["bob"],"definitions":[],"required":[]}"#, ""),
    ] {
        *fixture.value.lock().unwrap() = answer;
        assert_eq!(
            fixture.apply(&plan.changes).1,
            [Verdict::Remains {
                option: "users.users.bob".into(),
                files: files.to_owned(),
            }]
        );
        assert!(
            fixture
                .apply(&plan.changes.clone().reversed())
                .0
                .is_success()
        );
    }

    *fixture.value.lock().unwrap() = "error: broken";
    assert!(matches!(
        fixture.apply(&plan.changes).1.as_slice(),
        [Verdict::Broken {
            option: _,
            error: _
        }]
    ));
}

#[test]
fn one_file_that_has_to_stay_keeps_the_entry() {
    let fixture = two_files();
    fixture.write(
        "more.nix",
        "{ config = lib.mkIf x { users.users.bob.uid = 1; }; }\n",
    );

    assert_eq!(
        fixture
            .removal(&["own.nix", "more.nix"])
            .unwrap_err()
            .to_string(),
        "more.nix: The value depends on a condition."
    );
    fixture.removal(&["../far.nix"]).unwrap_err();
    fixture.removal(&[]).unwrap_err();
}

#[test]
fn a_page_learns_where_each_option_is() {
    let fixture = two_files();
    let dir = fixture.dir.path();
    let look = |own: &OwnEntry| place_of(&Files::look(dir.to_path_buf()), own);

    let fields = [
        ("createHome", ""),
        ("isNormalUser", ""),
        ("uid", ""),
        ("linger", ""),
    ];

    let place = look(&bob(&["own.nix", "more.nix", "own.nix"], &fields));
    let names: Vec<&str> = place.files.iter().map(|file| file.name.as_str()).collect();
    assert_eq!(names, ["more.nix", "own.nix"]);
    assert!(place.files.iter().all(|file| file.refusal.is_none()));
    place.removal.unwrap();

    let found: Vec<(&str, &str, bool)> = place
        .fields
        .iter()
        .map(|(name, field)| (name.as_str(), field.file.as_str(), field.input.is_ok()))
        .collect();

    assert_eq!(
        found,
        [
            ("users.users.bob.createHome", "own.nix", true),
            ("users.users.bob.isNormalUser", "more.nix", true),
            ("users.users.bob.uid", "more.nix", false),
        ]
    );

    let locked = dir.join("more.nix");
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o444)).unwrap();
    let blocked = look(&bob(&["own.nix", "more.nix"], &fields));
    let refusal = blocked.files[0].refusal.as_deref().unwrap();
    assert!(refusal.contains("not allowed to write"), "{refusal}");
    blocked.fields[1].1.input.as_ref().unwrap_err();
    blocked.removal.unwrap_err();
}

#[test]
fn a_setting_of_drakeflake_stays_out_of_the_own_file() {
    let fixture = two_files();
    fixture.manage(&bool_state(&[("users.users.bob.createHome", "true")]));

    let error = fixture
        .entry(&EntryRequest::Set(bob(
            &["own.nix"],
            &[("createHome", "true")],
        )))
        .unwrap_err();

    assert!(
        error
            .to_string()
            .ends_with(&OwnFileError::Managed.to_string())
    );
}
