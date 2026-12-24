use std::io::ErrorKind;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use rustix::fs::{Gid, Mode, Uid};

use crate::secure::owner::{Owner, check_folder, hand_over_new_folder};
use crate::secure::{self, Trusted};

fn checked(dir: &Path, trusted: Trusted) -> std::io::Result<()> {
    let fd = rustix::fs::open(dir, rustix::fs::OFlags::DIRECTORY, Mode::empty()).unwrap();
    let stat = rustix::fs::fstat(&fd).unwrap();

    check_folder(
        dir,
        Owner::from(&stat),
        Mode::from_raw_mode(stat.st_mode),
        trusted,
    )
}

#[test]
fn only_folders_of_root_or_the_caller_are_trusted() {
    let dir = tempfile::tempdir().unwrap();
    let me = rustix::process::getuid();
    let someone = Uid::from_raw(me.as_raw().wrapping_add(1).max(1));

    checked(dir.path(), Trusted::RootAnd(me)).unwrap();
    checked(dir.path(), Trusted::Anyone).unwrap();
    assert_eq!(
        checked(dir.path(), Trusted::RootAnd(someone))
            .unwrap_err()
            .kind(),
        ErrorKind::PermissionDenied
    );

    let root = Owner {
        uid: Uid::ROOT,
        gid: Gid::ROOT,
    };

    check_folder(dir.path(), root, Mode::RWXU, Trusted::RootAnd(someone)).unwrap();
}

#[test]
fn a_world_writable_folder_needs_the_sticky_bit() {
    let dir = tempfile::tempdir().unwrap();
    let me = Trusted::RootAnd(rustix::process::getuid());

    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o777)).unwrap();
    assert_eq!(
        checked(dir.path(), me).unwrap_err().kind(),
        ErrorKind::PermissionDenied
    );

    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o1777)).unwrap();
    checked(dir.path(), me).unwrap();
}

#[test]
fn only_a_folder_of_root_refuses_a_group_that_may_write() {
    let caller = Uid::from_raw(1000);
    let check = |uid, mode| {
        let owner = Owner {
            uid,
            gid: Gid::from_raw(100),
        };

        check_folder(
            Path::new("/etc/nixos"),
            owner,
            Mode::from_raw_mode(mode),
            Trusted::RootAnd(caller),
        )
    };

    let refused = check(Uid::ROOT, 0o775).unwrap_err();
    assert_eq!(refused.kind(), ErrorKind::PermissionDenied);
    assert!(refused.to_string().contains("chmod g-w"), "{refused}");

    check(Uid::ROOT, 0o755).unwrap();
    check(Uid::ROOT, 0o1775).unwrap();
    check(caller, 0o775).unwrap();
}

#[test]
fn a_write_into_a_foreign_folder_creates_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let root = secure::canonical(dir.path()).unwrap();
    let someone = Uid::from_raw(rustix::process::getuid().as_raw().wrapping_add(1).max(1));
    let target = root.join("new/x.nix");

    let error = secure::write_file(&target, b"x", Trusted::RootAnd(someone)).unwrap_err();

    assert_eq!(error.kind(), ErrorKind::PermissionDenied, "{error}");
    assert!(!root.join("new").exists());
}

#[test]
fn a_folder_swapped_in_for_the_new_one_is_not_handed_over() {
    let dir = tempfile::tempdir().unwrap();
    let me = Trusted::RootAnd(rustix::process::getuid());
    let open = || rustix::fs::open(dir.path(), rustix::fs::OFlags::DIRECTORY, Mode::empty());
    let owner = Owner::from(&rustix::fs::stat(dir.path()).unwrap());

    hand_over_new_folder(open().unwrap(), dir.path(), owner, me).unwrap();

    std::fs::write(dir.path().join("private"), "root's").unwrap();
    let refused = hand_over_new_folder(open().unwrap(), dir.path(), owner, me).unwrap_err();
    assert_eq!(refused.kind(), ErrorKind::PermissionDenied, "{refused}");
}
