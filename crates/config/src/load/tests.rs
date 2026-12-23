use std::os::unix::fs::PermissionsExt as _;

use super::*;

#[test]
fn a_missing_file_means_defaults_without_a_warning() {
    let dir = tempfile::tempdir().unwrap();

    let loaded = load_at(&dir.path().join("config.toml"));

    assert_eq!(loaded.config, Config::default());
    assert_eq!(loaded.warning, None);
}

#[test]
fn an_unreadable_file_is_not_mistaken_for_a_missing_one() {
    let dir = tempfile::tempdir().unwrap();
    let locked = dir.path().join("locked");
    std::fs::create_dir_all(&locked).unwrap();
    std::fs::write(locked.join("config.toml"), "").unwrap();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();

    let loaded = load_at(&locked.join("config.toml"));

    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o700)).unwrap();
    assert!(
        loaded.warning.is_some(),
        "a permission error must reach the user"
    );
}

#[test]
fn an_old_file_is_marked_and_a_missing_target_is_named() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");

    std::fs::write(&path, "[nix]\nflake_path = \"/srv/infra\"\n").unwrap();
    let old = load_at(&path);
    assert!(old.outdated);
    assert_eq!(old.warning, None);

    std::fs::write(&path, "active = \"Gone\"\n[[targets]]\nname = \"Lab\"\n").unwrap();
    let new = load_at(&path);
    assert!(!new.outdated);
    assert_eq!(
        new.warning.as_deref(),
        Some("There is no target named \"Gone\". Loading \"Lab\" instead.")
    );
}
