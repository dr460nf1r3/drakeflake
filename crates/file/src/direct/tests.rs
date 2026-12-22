use super::*;
use crate::tests::files_in;

#[test]
fn a_failed_swap_restores_the_files_already_replaced() {
    let dir = tempfile::tempdir().unwrap();
    let first = dir.path().join("a.nix");
    let created = dir.path().join("b.nix");
    let lost = dir.path().join("c.nix");
    fs::write(&first, "old").unwrap();

    let mut staged = Vec::new();

    for (path, text) in [(&first, "new"), (&created, "new"), (&lost, "new")] {
        stage_next(path, text, &mut staged).unwrap();
    }

    fs::remove_file(&staged.last().unwrap().temp).unwrap();

    swap_all(&staged).unwrap_err();

    assert_eq!(fs::read_to_string(&first).unwrap(), "old");
    assert_eq!(files_in(dir.path()), ["a.nix"]);
}

#[test]
fn a_failed_stage_leaves_no_temporary_file() {
    let dir = tempfile::tempdir().unwrap();
    let ok = dir.path().join("a.nix");
    let mut staged = Vec::new();

    stage_next(&ok, "text", &mut staged).unwrap();

    let blocker = dir.path().join("blocker");
    fs::write(&blocker, "").unwrap();
    let nested = blocker.join("b.nix");
    stage_next(&nested, "text", &mut staged).unwrap_err();
    discard(&staged);

    assert_eq!(files_in(dir.path()), ["blocker"]);
}

#[test]
fn a_swap_keeps_no_backup_behind() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("a.nix");
    fs::write(&target, "old").unwrap();
    let mut staged = Vec::new();

    stage_next(&target, "new", &mut staged).unwrap();
    swap_all(&staged).unwrap();

    assert_eq!(fs::read_to_string(&target).unwrap(), "new");
    assert_eq!(files_in(dir.path()), ["a.nix"]);
}

#[test]
fn a_failed_swap_puts_the_removed_files_back() {
    let dir = tempfile::tempdir().unwrap();
    let removed = dir.path().join("old.nix");
    fs::write(&removed, "kept").unwrap();
    let paths = [dir.path().join("a.nix"), dir.path().join("b.nix")];
    let mut staged = Vec::new();

    for path in &paths {
        stage_next(path, "new", &mut staged).unwrap();
    }

    fs::remove_file(&staged.last().unwrap().temp).unwrap();

    commit(&staged, core::slice::from_ref(&removed)).unwrap_err();

    assert_eq!(fs::read_to_string(&removed).unwrap(), "kept");
    assert_eq!(files_in(dir.path()), ["old.nix"]);
}

#[test]
fn a_failed_removal_changes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("a.nix");
    fs::write(&target, "old").unwrap();
    let removed = dir.path().join("old.nix");
    fs::write(&removed, "kept").unwrap();
    let blocker = dir.path().join("blocker");
    fs::write(&blocker, "").unwrap();
    let mut staged = Vec::new();

    stage_next(&target, "new", &mut staged).unwrap();
    let error = commit(&staged, &[removed.clone(), blocker.join("x.nix")]).unwrap_err();

    assert_eq!(error.kind(), ErrorKind::NotADirectory, "{error}");
    assert_eq!(fs::read_to_string(&target).unwrap(), "old");
    assert_eq!(fs::read_to_string(&removed).unwrap(), "kept");
    assert_eq!(files_in(dir.path()), ["a.nix", "blocker", "old.nix"]);
}

#[test]
fn only_a_removal_that_happened_takes_its_folder() {
    let dir = tempfile::tempdir().unwrap();
    let kept = dir.path().join("kept");
    let emptied = dir.path().join("emptied");
    fs::create_dir_all(&kept).unwrap();
    fs::create_dir_all(&emptied).unwrap();
    fs::write(emptied.join("old.nix"), "old").unwrap();

    commit(&[], &[kept.join("absent.nix"), emptied.join("old.nix")]).unwrap();

    assert_eq!(files_in(dir.path()), ["kept"]);
}
