//! `programs.a.enable` is one option in a file of the system and another in one of a user.

use drakeflake_edit::EditError;

use super::*;
use crate::hub::ownfiles::values::{remove, rewrite};

const SHORT: &str = "{ programs.a.enable = false; }\n";
const OF_ALICE: &str = "home-manager.users.alice.programs.a.enable";

/// Every way to edit a setting that a file has already.
fn edits(fixture: &Fixture, file: &str) -> Vec<Result<OwnPlan, OwnFileError>> {
    let (hub, nix) = (&fixture.hub, &fixture.hub.nix());
    let file = Path::new(file);

    let option = OwnOption {
        name: OF_ALICE.into(),
        type_name: "boolean".to_owned(),
    };

    let entry = OwnEntry {
        entry: "home-manager.users.alice.programs.a".into(),
        files: vec![file.to_path_buf()],
        fields: Vec::new(),
    };

    let renaming = Renaming {
        from: option.name.clone(),
        to: "home-manager.users.alice.programs.a.on".into(),
        file: file.to_path_buf(),
    };

    vec![
        plan::change(hub, nix, &option, file, "true"),
        plan::rename(hub, nix, &[renaming]),
        remove(hub, nix, &option.name, file),
        rewrite(hub, nix, &option.name, file, "true"),
        adopting::plan(hub, nix, &option, file),
        entry::plan(hub, nix, &EntryRequest::Remove(entry)),
    ]
}

#[test]
fn a_file_of_the_system_is_never_edited_for_the_option_of_a_user() {
    let fixture = Fixture::new();
    fixture.manage(&ManagedState::default());
    fixture.write("own.nix", SHORT);

    for edit in edits(&fixture, "own.nix") {
        let error = edit.unwrap_err().to_string();
        assert!(error.contains(&EditError::NotFound.to_string()), "{error}");
    }
}

#[test]
fn a_file_that_only_the_user_imports_is_edited() {
    let fixture = Fixture::new();
    fixture.manage(&ManagedState::default());
    fixture.write("home.nix", SHORT);

    for edit in edits(&fixture, "home.nix") {
        edit.unwrap();
    }
}

#[test]
fn an_edit_is_refused_when_nothing_tells_who_imports_the_file() {
    let fixture = Fixture::new();
    fixture.manage(&ManagedState::default());
    *fixture.graph.lock().unwrap() = r#"{"box":null}"#;
    fixture.hub.session().set_evaluated_import(
        fixture.hub.session().generation(),
        Some(fixture.dir.path().join("drakeflake.nix")),
    );

    for file in ["own.nix", "home.nix"] {
        fixture.write(file, SHORT);

        for edit in edits(&fixture, file) {
            let error = edit.unwrap_err().to_string();
            assert!(error.contains(&EditError::Owner.to_string()), "{error}");
        }
    }

    let marked = "{ home.username = \"alice\"; programs.a.enable = false; }\n";
    fixture.write("home.nix", marked);

    for edit in edits(&fixture, "home.nix") {
        edit.unwrap();
    }
}

#[test]
fn a_plan_asks_once_who_imports_the_files() {
    let (runner, exec) = ScriptedRunner::start(|call| {
        let apply = call.arg_after("--apply").unwrap_or_default();

        Ok(if apply.contains("system ? graph") {
            success(GRAPH)
        } else {
            reply(call, "true")
        })
    });

    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("own.nix"), OWN).unwrap();
    let hub = Hub::with_context(exec);
    set_target(&hub, Some(local_target(dir.path())));
    plan::change(&hub, &hub.nix(), &enable(), Path::new("own.nix"), "true").unwrap();

    let asked = runner
        .calls()
        .iter()
        .filter(|call| {
            call.arg_after("--apply")
                .is_some_and(|apply| apply.contains("system ? graph"))
        })
        .count();

    assert_eq!(asked, 1);
}
