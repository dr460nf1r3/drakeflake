use std::sync::Mutex;

use drakeflake_exec::testing::{Call, ScriptedRunner, failure, success};

use super::*;
use crate::hub::operations::Exclusive;
use crate::hub::ownfiles::{Direction, Verdict};
use crate::hub::test_support::{local_target, set_target};

const OWN: &str = "{ pkgs, ... }:\n{\n  environment.systemPackages = with pkgs; [\n    git # vcs\n    vim\n  ];\n}\n";
const SYSTEM: &str = "environment.systemPackages";

struct Fixture {
    dir: tempfile::TempDir,
    hub: Arc<Hub>,
    answer: Arc<Mutex<String>>,
}

impl Fixture {
    /// Every question for the lists gets `answer`.
    fn new(answer: &Value) -> Self {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("own.nix"), OWN).unwrap();
        std::fs::write(dir.path().join("other.nix"), "{ ... }:\n{\n  a.b = 1;\n}\n").unwrap();
        std::fs::write(dir.path().join("flake.nix"), "{ }\n").unwrap();
        let answer = Arc::new(Mutex::new(answer.to_string()));
        let shared = Arc::clone(&answer);

        let (_runner, exec) =
            ScriptedRunner::start(move |call| Ok(reply(call, &shared.lock().unwrap())));

        let hub = Arc::new(Hub::with_context(exec));
        set_target(&hub, Some(local_target(dir.path())));
        Self { dir, hub, answer }
    }

    fn read(&self) -> String {
        std::fs::read_to_string(self.dir.path().join("own.nix")).unwrap()
    }

    fn plan(&self, edit: ListEdit, attr: &str) -> Result<OwnPlan, OwnFileError> {
        let change = ListChange {
            query: query(edit, attr),
            option: SYSTEM.into(),
            file: "own.nix".to_owned(),
        };

        plan(&self.hub, &self.hub.nix(), &change)
    }

    fn apply(&self, plan: &OwnPlan) -> Verdict {
        let verdict = Mutex::new(Verdict::Unknown("none".to_owned()));

        Exclusive::detached(&self.hub).write_own(
            self.dir.path(),
            plan,
            |message| {
                if let OwnFilesMsg::Verified(found) = message {
                    *verdict.lock().unwrap() = found;
                }
            },
            |outcome| OwnFilesMsg::Written(Direction::Forward, outcome),
        );

        verdict.into_inner().unwrap()
    }
}

fn reply(call: &Call, lists: &str) -> drakeflake_exec::Captured {
    let apply = call.arg_after("--apply").unwrap_or_default();

    match call.program.to_str().unwrap() {
        "nix-instantiate" => success(""),
        "nix" if apply.contains("system ? graph") => success(
            r#"{"box":["/nix/store/x-source/flake.nix","/nix/store/x-source/other.nix","/nix/store/x-source/own.nix"]}"#,
        ),
        "nix" if apply.contains("definitionsWithLocations") => success(lists),
        "nix" => success("[]"),
        _ => failure("no"),
    }
}

fn query(edit: ListEdit, attr: &str) -> ListQuery {
    ListQuery {
        attr: attr.into(),
        edit,
        places: vec![String::new()],
    }
}

/// The lists of the system and of the fonts, with the files that hold the package.
fn lists(holders: &[&str]) -> Value {
    let definitions: Vec<Value> = ["own.nix", "nixos/modules/git.nix"]
        .iter()
        .map(|file| json!({ "file": format!("/nix/store/x-source/{file}"), "holds": holders.contains(file) }))
        .collect();

    json!({
        "known": true,
        "accepted": true,
        "lists": [
            { "holds": !holders.is_empty(), "definitions": definitions },
            { "holds": false, "definitions": [] },
        ],
    })
}

#[test]
fn a_package_is_found_and_removed_where_it_is_written() {
    let fixture = Fixture::new(&lists(&["own.nix"]));
    let nix = fixture.hub.nix();
    let found = holders(&fixture.hub, &nix, &query(ListEdit::Remove, "git")).unwrap();

    assert_eq!(
        found.places,
        [ListPlace {
            file: "own.nix".to_owned(),
            option: SYSTEM.into(),
            fresh: false,
            refusal: String::new(),
        }]
    );
    assert_eq!(found.elsewhere, []);

    let plan = fixture.plan(ListEdit::Remove, "git").unwrap();
    assert_eq!(plan.notes, Vec::<String>::new());

    *fixture.answer.lock().unwrap() = lists(&[]).to_string();
    assert_eq!(fixture.apply(&plan), Verdict::AsWanted);
    assert_eq!(fixture.read(), OWN.replace("    git # vcs\n", ""));
}

#[test]
fn a_package_that_a_module_adds_too_stays_and_is_told() {
    let fixture = Fixture::new(&lists(&["own.nix", "nixos/modules/git.nix"]));
    let plan = fixture.plan(ListEdit::Remove, "git").unwrap();

    assert_eq!(plan.notes.len(), 1);
    assert!(plan.notes[0].contains("nixos/modules/git.nix"));
    assert_eq!(fixture.apply(&plan), Verdict::AsWanted);
}

#[test]
fn a_package_that_did_not_arrive_is_told() {
    let fixture = Fixture::new(&lists(&[]));
    let plan = fixture.plan(ListEdit::Add, "zsh").unwrap();

    assert_eq!(
        fixture.apply(&plan),
        Verdict::Different {
            option: SYSTEM.into(),
            value: "the list does not hold zsh".to_owned(),
        }
    );
    assert!(fixture.read().contains("    vim\n    zsh\n"));

    *fixture.answer.lock().unwrap() =
        json!({ "known": true, "accepted": true, "lists": [{ "holds": null, "definitions": [] }] })
            .to_string();
    assert!(matches!(
        fixture.apply(&plan.reversed()),
        Verdict::Unknown(_)
    ));
}

#[test]
fn files_with_a_list_come_before_those_that_would_get_one() {
    let fixture = Fixture::new(&lists(&[]));
    let nix = fixture.hub.nix();
    let found = takers(&fixture.hub, &nix, &query(ListEdit::Add, "zsh")).unwrap();

    let places: Vec<_> = found
        .places
        .iter()
        .map(|place| (place.file.as_str(), place.fresh, place.refusal.as_str()))
        .collect();

    assert_eq!(places, [("own.nix", false, ""), ("other.nix", true, "")]);

    let listed = takers(&fixture.hub, &nix, &query(ListEdit::Add, "git")).unwrap();
    assert_eq!(listed.places[0].file, "other.nix");
    assert!(listed.places[1].refusal.contains("already"));
}

#[test]
fn a_package_that_nixpkgs_does_not_offer_is_refused() {
    let answer = |known: bool| json!({ "known": known, "accepted": false, "lists": [] });

    assert!(matches!(
        Fixture::new(&answer(false)).plan(ListEdit::Add, "nope"),
        Err(OwnFileError::UnknownPackage(_))
    ));
    assert!(matches!(
        Fixture::new(&answer(true)).plan(ListEdit::Add, "steam"),
        Err(OwnFileError::RefusedPackage(_))
    ));
}

#[test]
fn a_place_names_its_lists() {
    let names = |kind, place: &str| -> Vec<String> {
        options_of(kind, place)
            .unwrap()
            .into_iter()
            .map(String::from)
            .collect()
    };

    assert_eq!(names(SystemKind::NixOs, ""), [SYSTEM, FONTS]);
    assert_eq!(names(SystemKind::Home, ""), ["home.packages"]);
    assert_eq!(
        names(SystemKind::Darwin, "user:bob"),
        ["users.users.bob.packages"]
    );
    assert_eq!(
        names(SystemKind::NixOs, "home:a.b"),
        [
            "home-manager.users.\"a.b\".home.packages",
            "users.users.\"a.b\".packages"
        ]
    );
    options_of(SystemKind::NixOs, "gaming").unwrap_err();
}

#[test]
fn a_new_list_goes_into_no_module_of_home_manager() {
    let mut answer = lists(&[]);
    answer["lists"][0]["definitions"] =
        json!([{ "file": "/nix/store/x-source/home.nix", "holds": false }]);

    let fixture = Fixture::new(&answer);
    std::fs::write(fixture.dir.path().join("home.nix"), "{ a.b = 1; }\n").unwrap();

    let found = takers(
        &fixture.hub,
        &fixture.hub.nix(),
        &query(ListEdit::Add, "zsh"),
    )
    .unwrap();

    let files: Vec<&str> = found
        .places
        .iter()
        .map(|place| place.file.as_str())
        .collect();

    assert_eq!(files, ["own.nix", "other.nix"]);
}
