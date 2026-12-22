use std::fs;
use std::path::Path;

use drakeflake_plan::{FILE_NAME, HEADER};

use crate::paths::{FOLDER_ENTRY, is_inside, superseded_files};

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
        superseded_files(&dir.join(FOLDER_ENTRY)).unwrap(),
        [parts.join("area/a.nix"), dir.join(FILE_NAME)]
    );

    fs::remove_file(dir.join(FILE_NAME)).unwrap();
    fs::write(dir.join(FOLDER_ENTRY), HEADER).unwrap();

    assert_eq!(
        superseded_files(&dir.join(FILE_NAME)).unwrap(),
        [dir.join(FOLDER_ENTRY)]
    );
}
