use std::sync::{Arc, Mutex};

use drakeflake_exec::testing::{ScriptedRunner, success};

use super::*;
use crate::hub::test_support::local_target;
use crate::hub::{Hub, SystemMsg, WarningId, lock};

/// The warnings after the last check, `None` when nothing was checked again.
fn warned(hub: &Hub) -> Option<bool> {
    hub.mail
        .system
        .take()
        .into_iter()
        .filter_map(|message| {
            if let SystemMsg::Warnings(warnings) = message {
                Some(
                    warnings
                        .iter()
                        .any(|warning| warning.id == WarningId::NotImported),
                )
            } else {
                None
            }
        })
        .next_back()
}

#[test]
fn the_warning_follows_the_answer_of_nix() {
    let flake = tempfile::tempdir().unwrap();
    let entry = flake.path().join("drakeflake.nix");
    let target = local_target(flake.path());

    let answer = Arc::new(Mutex::new("[\"/nix/store/x-source/drakeflake.nix\"]"));
    let given = Arc::clone(&answer);
    let (runner, context) = ScriptedRunner::start(move |_| Ok(success(*lock(&given))));
    let hub = Arc::new(Hub::with_context(context));
    hub.session()
        .update(|state| state.target = Some(target.clone()));
    let generation = hub.session().generation();
    let ask = || confirm(hub.services(), &hub.nix(), generation, &target);

    ask();
    assert_eq!(runner.calls().len(), 0, "a missing file is not evaluated");

    std::fs::write(&entry, "{ }").unwrap();
    target::check(hub.services(), &hub.nix(), generation, &target);
    assert_eq!(warned(&hub), Some(true));

    ask();
    assert_eq!(warned(&hub), Some(false), "flake.nix lists it as a module");

    *lock(&answer) = "[]";
    ask();
    assert_eq!(warned(&hub), Some(true), "the import was removed");

    std::fs::write(
        flake.path().join("configuration.nix"),
        "{ imports = [ ./drakeflake.nix ]; }",
    )
    .unwrap();
    let asked = runner.calls().len();
    ask();
    assert_eq!(runner.calls().len(), asked, "the scan is enough");
}

#[test]
fn nix_is_asked_for_the_path_in_the_repository() {
    let repository = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(repository.path().join(".git")).unwrap();
    let flake = repository.path().join("nixos");
    std::fs::create_dir_all(&flake).unwrap();
    let entry = flake.join("drakeflake.nix");
    std::fs::write(&entry, "{ }").unwrap();

    let (_runner, context) =
        ScriptedRunner::start(|_| Ok(success("[\"/nix/store/x-source/nixos/drakeflake.nix\"]")));

    let hub = Hub::with_context(context);
    let found = ask_nix(&hub.console, &hub.nix(), &local_target(&flake), &entry);

    assert_eq!(found, ImportCheck::Imported);
}
