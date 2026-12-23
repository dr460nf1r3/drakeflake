use std::collections::BTreeSet;

use super::*;

#[test]
fn suffixes_never_repeat_within_a_process() {
    let suffixes: BTreeSet<String> = core::iter::repeat_with(unique_suffix).take(1000).collect();
    assert_eq!(suffixes.len(), 1000);
}

#[test]
fn writes_replace_the_file_and_leave_no_temporary_one() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.toml");
    fs::write(&path, "old").unwrap();

    atomic_write(&path, "new").unwrap();

    assert_eq!(fs::read_to_string(&path).unwrap(), "new");
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn a_failed_write_leaves_no_temporary_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("missing").join("a.toml");

    atomic_write(&path, "text").unwrap_err();

    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn a_prepared_write_changes_nothing_until_published() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.toml");
    fs::write(&path, "old").unwrap();

    let pending = prepare_write(&path, "new").unwrap();

    assert_eq!(fs::read_to_string(&path).unwrap(), "old");
    pending.publish().unwrap().sync().unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "new");
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn a_prepared_write_dropped_unpublished_leaves_no_temporary_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.toml");

    drop(prepare_write(&path, "new").unwrap());

    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn a_sibling_is_hidden_and_named_after_its_target() {
    let name = sibling(Path::new("/x/a.nix"), "old");
    let text = name.to_string_lossy();

    assert!(text.starts_with("/x/.a.nix.old-"), "{text}");
}

fn mode_of(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

#[test]
fn a_new_file_is_private_and_an_existing_one_keeps_its_mode() {
    let dir = tempfile::tempdir().unwrap();
    let fresh = dir.path().join("fresh.json");
    let shared = dir.path().join("shared.toml");
    fs::write(&shared, "old").unwrap();
    fs::set_permissions(&shared, Permissions::from_mode(0o640)).unwrap();

    atomic_write(&fresh, "new").unwrap();
    atomic_write(&shared, "new").unwrap();

    assert_eq!(mode_of(&fresh), 0o600);
    assert_eq!(mode_of(&shared), 0o640);
}

#[test]
fn a_symlinked_target_stays_a_link() {
    let dir = tempfile::tempdir().unwrap();
    let real = dir.path().join("real.toml");
    let link = dir.path().join("config.toml");
    fs::write(&real, "old").unwrap();
    std::os::unix::fs::symlink(&real, &link).unwrap();

    atomic_write(&link, "new").unwrap();

    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read_to_string(&real).unwrap(), "new");
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
}

#[test]
fn a_link_to_a_read_only_place_is_a_clear_error() {
    let dir = tempfile::tempdir().unwrap();
    let store = dir.path().join("store");
    let real = store.join("real.toml");
    let link = dir.path().join("config.toml");
    fs::create_dir_all(&store).unwrap();
    fs::write(&real, "old").unwrap();
    std::os::unix::fs::symlink(&real, &link).unwrap();
    fs::set_permissions(&store, Permissions::from_mode(0o555)).unwrap();

    let err = atomic_write(&link, "new").unwrap_err();
    fs::set_permissions(&store, Permissions::from_mode(0o755)).unwrap();

    assert!(err.to_string().contains("cannot be written"), "{err}");
    assert_eq!(fs::read_to_string(&real).unwrap(), "old");
}

#[test]
#[cfg_attr(target_os = "macos", ignore = "APFS refuses such a name")]
fn a_name_that_is_not_utf8_is_kept() {
    use std::os::unix::ffi::{OsStrExt as _, OsStringExt as _};

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(OsString::from_vec(vec![b'a', 0xff, b'z']));
    let temp = sibling(&path, "tmp");

    assert!(
        temp.file_name()
            .unwrap()
            .as_bytes()
            .starts_with(&[b'.', b'a', 0xff, b'z', b'.'])
    );

    atomic_write(&path, "text").unwrap();

    assert_eq!(fs::read_to_string(&path).unwrap(), "text");
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn a_readable_new_file_is_0644_and_an_existing_one_keeps_its_mode() {
    let dir = tempfile::tempdir().unwrap();
    let fresh = dir.path().join("fresh.nix");
    let private = dir.path().join("private.nix");
    fs::write(&private, "old").unwrap();
    fs::set_permissions(&private, Permissions::from_mode(0o600)).unwrap();

    for path in [&fresh, &private] {
        let temp = stage(path, "new", NewFile::Readable).unwrap();
        fs::rename(temp, path).unwrap();
    }

    assert_eq!(mode_of(&fresh), 0o644);
    assert_eq!(mode_of(&private), 0o600);
}
