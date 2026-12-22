use std::fs;
use std::os::unix::fs::PermissionsExt as _;

use super::{find_in_path, is_executable_file};

#[test]
fn the_first_executable_file_on_the_path_wins() {
    let first = tempfile::tempdir().unwrap();
    let second = tempfile::tempdir().unwrap();

    fs::write(first.path().join("tool"), "").unwrap();
    fs::create_dir_all(first.path().join("folder")).unwrap();

    let script = second.path().join("tool");
    fs::write(&script, "").unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    fs::create_dir_all(second.path().join("folder")).unwrap();

    let paths = std::env::join_paths([first.path(), second.path()]).unwrap();

    assert!(!is_executable_file(&first.path().join("tool")));
    assert_eq!(find_in_path(&paths, "tool"), Some(script));
    assert_eq!(find_in_path(&paths, "folder"), None);
    assert_eq!(find_in_path(&paths, "missing"), None);
}

#[test]
fn a_relative_path_entry_is_never_searched() {
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("tool");
    fs::write(&script, "").unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();

    let cwd = std::env::current_dir().unwrap();
    let up = "../".repeat(cwd.components().count());
    let relative = std::path::PathBuf::from(up).join(dir.path().strip_prefix("/").unwrap());

    assert!(relative.join("tool").is_file());
    assert_eq!(find_in_path(relative.as_os_str(), "tool"), None);
}
