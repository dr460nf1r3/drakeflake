use super::*;

fn input(name: &str, rev: &str) -> LockedInput {
    LockedInput {
        name: name.to_owned(),
        rev: Some(rev.to_owned()),
        ..LockedInput::default()
    }
}

#[test]
fn only_inputs_with_another_revision_have_moved() {
    let before = [input("nixpkgs", "aaaa"), input("home-manager", "bbbb")];
    let after = [input("home-manager", "bbbb"), input("nixpkgs", "cccc")];

    assert_eq!(
        moved_inputs(&before, &after),
        [Moved {
            input: "nixpkgs".to_owned(),
            from: Some("aaaa".to_owned()),
            to: Some("cccc".to_owned()),
        }]
    );
}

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
