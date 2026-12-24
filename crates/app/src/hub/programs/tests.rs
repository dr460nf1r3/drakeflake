use std::path::Path;

use super::{
    Build, ProgramError, build_dir_in, find_program, find_root_program, in_store, pick_helper,
    under_its_name,
};

#[test]
fn a_program_outside_the_store_never_runs_as_root() {
    let dir = tempfile::tempdir().unwrap();
    let program = dir.path().join("nix");
    std::fs::write(&program, "#!/bin/sh\n").unwrap();

    let refused = in_store(&program).unwrap_err();
    assert!(matches!(&refused, ProgramError::NotInStore(_)), "{refused}");
    let refused = refused.to_string();
    assert!(refused.contains("not in the Nix store"), "{refused}");
}

#[test]
#[ignore = "needs nix installed from the Nix store"]
fn a_link_is_judged_by_where_it_leads() {
    let nix = find_program("nix")
        .and_then(|path| path.canonicalize().ok())
        .expect("put nix on PATH");

    assert!(
        nix.starts_with("/nix/store"),
        "nix is not from the store: {}",
        nix.display()
    );

    let dir = tempfile::tempdir().unwrap();
    let link = dir.path().join("nix");
    std::os::unix::fs::symlink(&nix, &link).unwrap();

    assert_eq!(in_store(&link).unwrap(), nix);
}

#[test]
fn a_link_in_the_store_keeps_its_name() {
    let root = tempfile::tempdir().unwrap();
    let store = root.path().canonicalize().unwrap().join("store");
    let bin = store.join("nix/bin");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::write(bin.join("nix"), "").unwrap();
    std::os::unix::fs::symlink("nix", bin.join("nix-env")).unwrap();

    let profile = root.path().join("profile");
    std::os::unix::fs::symlink(&bin, &profile).unwrap();
    assert_eq!(
        under_its_name(&profile.join("nix-env"), &store),
        Some(bin.join("nix-env"))
    );

    let outside = root.path().join("nix-env");
    std::os::unix::fs::symlink(bin.join("nix-env"), &outside).unwrap();
    assert_eq!(under_its_name(&outside, &store), None);
}

#[test]
fn a_missing_program_is_reported_by_name() {
    let missing = find_root_program("drakeflake-no-such-program").unwrap_err();
    assert!(
        matches!(&missing, ProgramError::NotInstalled(name) if name == "drakeflake-no-such-program"),
        "{missing}"
    );
    assert_eq!(
        missing.to_string(),
        "drakeflake-no-such-program is not installed."
    );
}

#[test]
fn release_builds_run_only_a_helper_from_the_store_as_root() {
    let dir = tempfile::tempdir().unwrap();
    let bin = dir.path().join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let helper = bin.join("drakeflake-helper");
    std::fs::write(&helper, "#!/bin/sh\n").unwrap();

    assert_eq!(
        pick_helper(None, Some(&bin), Build::Release),
        None,
        "user-writable"
    );
    assert_eq!(
        pick_helper(Some(helper.clone()), None, Build::Release),
        None,
        "the override is for development only"
    );
    assert_eq!(
        pick_helper(None, Some(&bin), Build::Debug),
        Some(helper.canonicalize().unwrap())
    );
    assert_eq!(
        pick_helper(Some(helper.clone()), None, Build::Debug),
        Some(helper)
    );
    assert_eq!(
        pick_helper(Some("relative".into()), Some(&bin), Build::Debug),
        None
    );
    assert_eq!(
        pick_helper(None, Some(Path::new("/nonexistent")), Build::Release),
        None
    );
}

#[test]
fn a_build_folder_that_cannot_be_made_is_an_error() {
    let dir = tempfile::tempdir().unwrap();

    assert_eq!(build_dir_in(dir.path()).unwrap(), dir.path().join("build"));
    assert!(dir.path().join("build").is_dir());

    let file = dir.path().join("file");
    std::fs::write(&file, "").unwrap();
    let error = build_dir_in(&file).unwrap_err();
    assert!(
        matches!(&error, ProgramError::BuildDir { dir: _, source: _ }),
        "{error}"
    );
    let error = error.to_string();
    assert!(
        error.starts_with("Cannot create the build folder"),
        "{error}"
    );
}
