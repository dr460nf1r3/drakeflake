use std::path::Path;

use super::WritePlan;
use crate::header::{HEADER, STATE_PREFIX};
use crate::refusal::Refusal;

#[test]
fn the_named_entry_goes_last_whatever_the_parts_contain() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().canonicalize().unwrap();
    let state = format!("{HEADER}{STATE_PREFIX}{{}}\n");
    let plan = WritePlan {
        entry: dir.join("a.nix"),
        write: [
            (dir.join("a.nix"), HEADER.to_owned()),
            (dir.join("z.nix"), state),
        ]
        .into(),
        remove: Vec::new(),
    };

    let validated = plan.validate_local().unwrap();
    let order: Vec<&Path> = validated
        .ordered_writes()
        .into_iter()
        .map(|(path, _)| path)
        .collect();

    assert_eq!(order, [dir.join("z.nix"), dir.join("a.nix")]);
}

#[test]
fn a_plan_must_write_its_entry() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().canonicalize().unwrap();
    let plan = WritePlan {
        entry: dir.join("missing.nix"),
        write: [(dir.join("a.nix"), HEADER.to_owned())].into(),
        remove: Vec::new(),
    };

    let refused = plan.validate_local().unwrap_err();

    assert!(
        matches!(&refused, Refusal::InFile { path: _, cause } if matches!(**cause, Refusal::EntryNotWritten)),
        "{refused}"
    );
}

#[test]
fn local_validation_refuses_two_spellings_of_one_file() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().canonicalize().unwrap();
    std::os::unix::fs::symlink(&dir, dir.join("alias")).unwrap();
    let plan = WritePlan {
        entry: dir.join("a.nix"),
        write: [
            (dir.join("a.nix"), HEADER.to_owned()),
            (dir.join("alias/a.nix"), format!("{HEADER}# other\n")),
        ]
        .into(),
        remove: Vec::new(),
    };

    let refused = plan.validate_local().unwrap_err();

    assert!(
        matches!(&refused, Refusal::InFile { path, cause } if path == &dir.join("a.nix") && matches!(**cause, Refusal::DuplicateTarget)),
        "{refused}"
    );
}
