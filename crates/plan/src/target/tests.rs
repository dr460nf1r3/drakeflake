use std::fs;

use super::*;
use crate::header::HEADER;

#[test]
fn a_fifo_at_the_target_is_refused_without_blocking() {
    let dir = tempfile::tempdir().unwrap();
    let pipe = dir.path().join("pipe.nix");

    if !std::process::Command::new("mkfifo")
        .arg(&pipe)
        .status()
        .is_ok_and(|status| status.success())
    {
        return;
    }

    assert!(matches!(
        check_local_write_target(&pipe),
        Err(Refusal::NotRegularFile)
    ));
}

#[test]
fn only_the_start_of_a_large_file_is_read() {
    let dir = tempfile::tempdir().unwrap();
    let big = dir.path().join("big.nix");
    let padding = " ".repeat(usize::try_from(READ_LIMIT).unwrap());

    fs::write(&big, format!("{HEADER}{padding}{{ }}")).unwrap();
    check_local_write_target(&big).unwrap();

    fs::write(&big, format!("{padding}{{ }}")).unwrap();
    assert!(matches!(
        check_local_write_target(&big),
        Err(Refusal::NotGenerated(_))
    ));

    fs::write(&big, "\n\n").unwrap();
    check_local_write_target(&big).unwrap();
}

#[test]
fn a_symlink_to_a_device_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let link = dir.path().join("zero.nix");
    std::os::unix::fs::symlink("/dev/zero", &link).unwrap();

    assert!(matches!(
        check_local_write_target(&link),
        Err(Refusal::NotRegularFile)
    ));
}
