use super::*;
use crate::hub::test_support::{console_lines, hub_with, local_target};

fn guided(hub: &Hub) -> Vec<GuidedMsg> {
    hub.mail()
        .inputs
        .take()
        .into_iter()
        .filter_map(|message| match message {
            InputsMsg::Guided(message) => Some(message),
            InputsMsg::Flake(_)
            | InputsMsg::Host
            | InputsMsg::Lock {
                flake: _,
                result: _,
            }
            | InputsMsg::Checks {
                flake: _,
                checks: _,
            }
            | InputsMsg::Updated
            | InputsMsg::Preview(_, _)
            | InputsMsg::Adding(_)
            | InputsMsg::Caches(_) => None,
        })
        .collect()
}

#[test]
fn an_update_that_fails_builds_nothing() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("flake.lock"), "no lock").unwrap();
    let target = local_target(dir.path());
    let hub = hub_with(Some(target.clone()));

    let outcome = Exclusive::detached(&hub).update_and_build(&target, dir.path());

    assert_eq!(outcome, Outcome::Failed);
    assert!(matches!(
        guided(&hub).as_slice(),
        [GuidedMsg::At(Step::Update)]
    ));
}

#[test]
fn a_system_that_does_not_apply_is_not_committed() {
    let dir = tempfile::tempdir().unwrap();
    let target = local_target(dir.path());
    let hub = hub_with(Some(target.clone()));
    let run = Exclusive::detached(&hub);
    run.request_cancel();

    assert!(
        !run.apply_and_commit(&target, dir.path(), Mode::Build)
            .is_success()
    );
    assert!(matches!(
        guided(&hub).as_slice(),
        [GuidedMsg::At(Step::Apply)]
    ));
}

#[test]
fn the_lock_only_goes_back_from_what_the_update_wrote() {
    let dir = tempfile::tempdir().unwrap();
    let lock = dir.path().join("flake.lock");
    let hub = hub_with(None);
    let run = Exclusive::detached(&hub);
    let change = LockChange::of("old".to_owned(), "new".to_owned());

    std::fs::write(&lock, "edited").unwrap();
    assert_eq!(run.put_lock_back(dir.path(), &change), Outcome::Failed);
    assert_eq!(std::fs::read_to_string(&lock).unwrap(), "edited");
    assert!(
        console_lines(&hub)
            .iter()
            .any(|line| line.contains("changed again"))
    );

    std::fs::write(&lock, "new").unwrap();
    assert_eq!(run.put_lock_back(dir.path(), &change), Outcome::Succeeded);
    assert_eq!(std::fs::read_to_string(&lock).unwrap(), "old");
}
