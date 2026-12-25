use std::path::{Path, PathBuf};

use drakeflake_file::{PackageChange, StagedChanges};
use drakeflake_state::ManagedState;

use super::model_with_managed;
use crate::hub::test_support::{hub_with, local_target};
use crate::hub::{ChangesMsg, HubError, ManagedError, Staged};
use crate::models::changes::{ChangeModel, ManagedRead};

fn kept(file: &Path) -> Option<StagedChanges> {
    StagedChanges::load(file).unwrap()
}

/// One value and one reset, saved in the draft file of the target.
fn model_with_draft() -> (tempfile::TempDir, PathBuf, ChangeModel) {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("alpha.json");
    let mut model = model_with_managed();
    model.draft = Some(file.clone());

    model.stage_option(
        "b.port".to_owned(),
        "signed integer".to_owned(),
        "80".to_owned(),
    );
    model.stage_reset("a.enable".to_owned());
    assert_eq!(kept(&file).as_ref(), Some(&model.changes));

    (dir, file, model)
}

fn receive(model: &mut ChangeModel, message: ChangesMsg) {
    model.hub.mail().changes.post(message);
    model.drain();
}

fn unreadable() -> ChangesMsg {
    ChangesMsg::Managed(Err(ManagedError::File(HubError::invalid("unreadable"))))
}

#[test]
fn an_unreadable_file_of_the_next_target_leaves_every_draft_alone() {
    let (_dir, file, mut model) = model_with_draft();
    let draft = kept(&file);

    receive(&mut model, ChangesMsg::Reset(Staged::Drop));
    receive(&mut model, unreadable());

    assert_eq!(model.row_count(), 0_i32);
    assert_eq!(kept(&file), draft);
}

#[test]
fn an_unreadable_managed_file_shortens_no_draft() {
    let (_dir, file, mut model) = model_with_draft();
    let draft = kept(&file);

    receive(&mut model, ChangesMsg::Reset(Staged::Keep));
    receive(&mut model, unreadable());

    assert_eq!(model.row_count(), 2_i32);
    assert_eq!(kept(&file), draft);
}

#[test]
fn a_change_discarded_during_a_reload_is_gone_from_the_draft() {
    let (_dir, file, mut model) = model_with_draft();
    receive(&mut model, ChangesMsg::Reset(Staged::Keep));

    model.unstage("option:b.port".to_owned());
    assert_eq!(kept(&file).as_ref(), Some(&model.changes));
    assert_eq!(model.row_count(), 1_i32);

    model.clear();
    assert_eq!(kept(&file), None);
}

/// Only `handle` runs here, since a drain would write to the state folder of the user.
#[test]
fn a_reload_reads_the_draft_of_the_same_target_only_once() {
    let target = local_target(Path::new("/nonexistent-flake"));
    let mut model = model_with_managed();
    model.draft = drakeflake_file::staged_file(&target.flake, target.host.as_str());
    assert!(model.draft.is_some());
    model.hub = hub_with(Some(target));

    let read = || ChangesMsg::Managed(Ok(ManagedState::default()));
    model
        .saved
        .stage_package("vim", PackageChange::Add, &ManagedState::default())
        .unwrap();
    let on_disk = model.saved.clone();

    model.handle(ChangesMsg::Reset(Staged::Keep));
    model.handle(read());
    assert_eq!(
        model.saved, on_disk,
        "the draft was read over the newer edits"
    );

    model.handle(ChangesMsg::Reset(Staged::Drop));
    model.handle(read());
    assert!(model.draft.is_some());
    assert!(
        model.saved.is_empty(),
        "the draft of the next target was not read"
    );
}

#[test]
fn a_draft_restored_over_an_unreadable_file_keeps_its_removals() {
    let mut saved = model_with_managed();
    saved.stage_reset("a.enable".to_owned());
    saved.stage_package("git".to_owned(), false);

    let mut model = ChangeModel {
        managed_read: ManagedRead::Failed("unreadable".to_owned()),
        ..ChangeModel::default()
    };

    model.merge_staged(saved.changes.clone());

    assert_eq!(model.changes, saved.changes);
}
