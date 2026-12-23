use super::*;

#[test]
fn the_lock_never_lies_below_a_symlink() {
    let root = tempfile::tempdir().unwrap();
    let real = root.path().canonicalize().unwrap().join("real");
    let link = root.path().join("link");
    std::fs::create_dir_all(&real).unwrap();
    std::os::unix::fs::symlink(&real, &link).unwrap();

    let folder = lock_folder(&link).unwrap();

    assert!(folder.path().starts_with(&real), "{folder:?}");
}
