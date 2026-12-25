use std::fs;
use std::path::{Path, PathBuf};

use drakeflake_plan::{FILE_NAME, HEADER};
use drakeflake_state::{ManagedState, StateError};

use super::sample;
use crate::paths::{FOLDER_ENTRY, Superseded, is_inside, superseded};
use crate::{ManagedStateExt as _, load_current_state};

#[test]
fn missing_folders_count_by_their_parents() {
    let flake = tempfile::tempdir().unwrap();
    let missing = flake.path().join("modules").join("default.nix");

    assert!(is_inside(flake.path(), &missing));
    assert!(!is_inside(&flake.path().join("elsewhere"), &missing));
    assert!(!is_inside(Path::new("/nonexistent-dir-xyz"), &missing));
}

#[cfg(unix)]
#[test]
fn symlinked_parents_resolve_before_comparing() {
    let flake = tempfile::tempdir().unwrap();
    let link = flake.path().join("link");
    std::os::unix::fs::symlink(flake.path(), &link).unwrap();

    // Without resolving the existing parents first, the raw link path
    // never matches the canonical flake dir (macOS /tmp does exactly this).
    assert!(is_inside(
        flake.path(),
        &link.join("modules").join("default.nix")
    ));
    assert!(is_inside(&link, &link.join("modules").join("default.nix")));
    assert!(!is_inside(
        &link.join("elsewhere"),
        &link.join("modules").join("default.nix")
    ));
}

#[test]
fn a_superseded_entry_without_a_file_list_takes_only_its_own_folder() {
    let flake = tempfile::tempdir().unwrap();
    let dir = flake.path();
    let parts = dir.join("drakeflake");
    fs::create_dir_all(parts.join("area")).unwrap();
    fs::write(dir.join(FILE_NAME), HEADER).unwrap();
    fs::write(parts.join("area/a.nix"), HEADER).unwrap();
    fs::write(parts.join("mine.nix"), "{ }").unwrap();
    fs::write(dir.join("beside.nix"), HEADER).unwrap();

    assert_eq!(
        superseded(&dir.join(FOLDER_ENTRY), &[]).unwrap(),
        Some(Superseded {
            entry: dir.join(FILE_NAME),
            parts: vec![parts.join("area/a.nix")],
        })
    );

    fs::remove_file(dir.join(FILE_NAME)).unwrap();
    fs::write(dir.join(FOLDER_ENTRY), HEADER).unwrap();

    assert_eq!(
        superseded(&dir.join(FILE_NAME), &[]).unwrap(),
        Some(Superseded {
            entry: dir.join(FOLDER_ENTRY),
            parts: Vec::new(),
        })
    );
}

#[test]
fn an_entry_of_another_target_is_never_superseded() {
    let flake = tempfile::tempdir().unwrap();
    let dir = flake.path();
    let beta = dir.join(FILE_NAME);
    fs::write(&beta, sample().render().unwrap()).unwrap();

    for entry in ["alpha.nix", FILE_NAME] {
        assert_eq!(superseded(&dir.join(entry), &[]).unwrap(), None, "{entry}");
    }

    let folder = dir.join(FOLDER_ENTRY);
    let link = dir.join("link");
    std::os::unix::fs::symlink(dir, &link).unwrap();

    for saved in [beta, link.join(FILE_NAME)] {
        assert_eq!(
            superseded(&folder, core::slice::from_ref(&saved)).unwrap(),
            None
        );
        assert_eq!(
            load_current_state(&folder, &[saved]).unwrap(),
            ManagedState::default(),
            "the settings of beta are not taken over"
        );
    }
}

#[test]
fn a_new_entry_starts_with_the_settings_of_the_one_it_replaces() {
    for (old, new) in [(FILE_NAME, FOLDER_ENTRY), (FOLDER_ENTRY, FILE_NAME)] {
        let dir = tempfile::tempdir().unwrap();
        let entry = dir.path().join(new);
        fs::write(dir.path().join(old), sample().render().unwrap()).unwrap();

        assert_eq!(load_current_state(&entry, &[]).unwrap(), sample(), "{new}");

        fs::write(&entry, "\n").unwrap();
        assert_eq!(
            load_current_state(&entry, &[]).unwrap(),
            sample(),
            "a blank {new} holds nothing either"
        );

        let written = ManagedState::default().render().unwrap();
        fs::write(&entry, written).unwrap();
        assert_eq!(
            load_current_state(&entry, &[]).unwrap(),
            ManagedState::default(),
            "a written {new} wins, even an empty one"
        );
    }
}

#[test]
fn an_old_entry_that_cannot_be_carried_over_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let old: PathBuf = dir.path().join(FILE_NAME);
    let entry = dir.path().join(FOLDER_ENTRY);

    fs::write(
        &old,
        format!("{HEADER}# drakeflake-state: {{broken\n{{ }}\n"),
    )
    .unwrap();
    assert!(matches!(
        load_current_state(&entry, &[]),
        Err(StateError::Corrupt(_))
    ));

    fs::write(&old, "{ }").unwrap();
    assert_eq!(
        load_current_state(&entry, &[]).unwrap(),
        ManagedState::default(),
        "a hand-written file holds no settings of the app"
    );

    fs::remove_file(&old).unwrap();
    fs::create_dir_all(&old).unwrap();
    assert!(matches!(
        load_current_state(&entry, &[]),
        Err(StateError::Read { path, source: _ }) if path == old
    ));
}
