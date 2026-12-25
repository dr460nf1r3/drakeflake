use std::fs;
use std::os::unix::fs::PermissionsExt as _;

use drakeflake_plan::{HEADER, STATE_PREFIX};

use super::*;

const UNREADABLE: [&str; 3] = [
    r#"{"packages":1}"#,
    r#"{"packages":["vim"],"later":[]}"#,
    "{",
];

fn plan(target: &Path, state: &str) -> WritePlan {
    WritePlan {
        entry: target.to_path_buf(),
        write: [(
            target.to_path_buf(),
            format!("{HEADER}{STATE_PREFIX}{state}\n{{ }}\n"),
        )]
        .into(),
        remove: Vec::new(),
    }
}

fn check_refused(target: &Path, state: &str) {
    let error = write_files(&Context::system(), &plan(target, state), None).unwrap_err();
    let start = format!(
        "cannot write the settings: {}: corrupt state line in drakeflake.nix, or one of a newer version: ",
        target.display()
    );

    assert!(matches!(error, FileError::State(_)), "{error}");
    assert!(error.to_string().starts_with(&start), "{error}");
}

#[test]
fn the_direct_writer_gets_no_state_that_cannot_be_read() {
    let temp = tempfile::tempdir().unwrap();
    let target = temp.path().canonicalize().unwrap().join("drakeflake.nix");

    for state in UNREADABLE {
        check_refused(&target, state);
    }

    assert!(!target.exists());
}

#[test]
fn the_helper_gets_no_state_that_cannot_be_read() {
    let temp = tempfile::tempdir().unwrap();
    let folder = temp.path().canonicalize().unwrap().join("locked");
    let target = folder.join("drakeflake.nix");
    fs::create_dir_all(&folder).unwrap();
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o555)).unwrap();

    if fs::write(folder.join("probe"), "").is_err() {
        let readable = write_files(&Context::system(), &plan(&target, "{}"), None).unwrap_err();
        assert!(matches!(readable, FileError::NoHelper), "{readable}");

        for state in UNREADABLE {
            check_refused(&target, state);
        }
    }

    fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();
}
