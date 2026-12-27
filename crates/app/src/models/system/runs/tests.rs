use super::*;
use crate::hub::test_support::occupied_hub;

#[test]
fn modes_per_run() {
    use drakeflake_flake::SystemKind;

    let nixos = Capabilities::of(SystemKind::NixOs, SystemKind::NixOs);
    assert_eq!(parse_mode("save", nixos.apply), Some(Mode::Save));
    assert_eq!(parse_mode("switch", nixos.review), Some(Mode::Switch));
    assert_eq!(parse_mode("build", nixos.review), None);
    assert_eq!(parse_mode("save", nixos.review), None);
    assert_eq!(parse_mode("save", nixos.rebuild), None);
    assert_eq!(parse_mode("boot", nixos.rebuild), Some(Mode::Boot));
    assert_eq!(parse_mode("nope", nixos.apply), None);

    let darwin = Capabilities::of(SystemKind::Darwin, SystemKind::Darwin);
    assert_eq!(parse_mode("test", darwin.apply), None);
    assert_eq!(parse_mode("boot", darwin.review), None);
    let elsewhere = Capabilities::of(SystemKind::Darwin, SystemKind::NixOs);
    assert_eq!(parse_mode("switch", elsewhere.apply), None);
    assert_eq!(parse_mode("save", elsewhere.apply), Some(Mode::Save));
}

#[test]
fn restore_is_offered_only_after_a_failed_run_with_a_backup() {
    let backup = PathBuf::from("/tmp/backup.nix");
    let mut run = RunState::default();
    assert!(!run.can_restore());

    run.finished(Outcome::Failed, Some(backup.clone()), None);
    assert!(run.can_restore());

    run.finished(Outcome::Cancelled, None, None);
    assert_eq!(run.last_result(), LastResult::Cancelled);
    assert_eq!(run.last_backup(), Some(backup.as_path()));
    assert!(run.can_restore());

    run.mark_running(Operation::Apply);
    assert!(!run.can_restore(), "not while another run is going");

    run.finished(Outcome::Succeeded, None, None);
    assert_eq!(run.last_result(), LastResult::Ok);
    assert!(!run.can_restore());

    run.finished(Outcome::Failed, None, None);
    assert!(!run.can_restore(), "the apply worked at the second try");

    run.finished(Outcome::Succeeded, Some(backup), None);
    run.finished(Outcome::Failed, None, None);
    assert!(
        !run.can_restore(),
        "the apply worked, something else failed"
    );
}

#[test]
fn a_finished_lock_update_offers_a_rebuild_until_the_next_run() {
    let mut run = RunState::default();
    run.start(None);
    run.mark_running(Operation::UpdateLock);
    run.lock_was_updated();
    assert!(!run.lock_updated(), "not while the update runs");

    run.finished(Outcome::Succeeded, None, None);
    assert!(run.lock_updated());

    run.mark_running(Operation::GuidedApply);
    run.finished(Outcome::Succeeded, None, None);
    assert!(!run.lock_updated(), "a run of another page used the update");

    run.start(None);
    run.mark_running(Operation::UpdateLock);
    run.finished(Outcome::Succeeded, None, None);
    assert!(!run.lock_updated(), "there was nothing to update");
}

#[test]
fn another_run_does_not_change_why_applying_stopped() {
    let mut run = RunState::default();
    run.mark_running(Operation::Apply);
    run.stopped(Stop::NoRights);

    run.mark_running(Operation::Generation);
    run.stopped(Stop::Declined);
    assert_eq!((run.stop(), run.apply_stop()), ("declined", "no-rights"));

    run.mark_running(Operation::Rebuild);
    assert_eq!(run.apply_stop(), "");
}

#[test]
fn a_refused_start_does_not_keep_the_result_of_the_run_before() {
    let mut run = RunState::default();
    run.finished(Outcome::Succeeded, None, None);
    run.refused();
    assert_eq!(run.last_result(), LastResult::Failed);

    run.start(None);
    run.refused();
    assert_eq!(run.last_result(), LastResult::Unknown);
}

#[test]
fn a_refused_restore_can_be_tried_again() {
    let (hub, release) = occupied_hub();
    let mut model = SystemModel {
        hub,
        ..SystemModel::default()
    };

    model
        .run
        .finished(Outcome::Failed, Some(PathBuf::from("/tmp/b.nix")), None);
    model.start_restore_backup();
    assert!(model.can_restore());

    drop(release);
}
