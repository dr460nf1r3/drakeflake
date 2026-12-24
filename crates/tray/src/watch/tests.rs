use std::fs::Permissions;
use std::os::fd::AsFd as _;
use std::os::unix::fs::PermissionsExt as _;

use drakeflake_tray_core::watch::{Event, WatchError};
use rustix::fs::inotify::{self, CreateFlags, ReadFlags};

use super::{Tree, needs_new_tree, open};

#[test]
fn the_watch_covers_the_flake_folders_but_not_hidden_or_build_ones() {
    let root = tempfile::tempdir().unwrap();
    for folder in ["modules/sub", ".git/objects", "target", "result", ".direnv"] {
        std::fs::create_dir_all(root.path().join(folder)).unwrap();
    }

    let fd = inotify::init(CreateFlags::CLOEXEC | CreateFlags::NONBLOCK).unwrap();
    let mut tree = Tree::default();
    tree.add(fd.as_fd(), root.path()).unwrap();

    let mut watched: Vec<String> = tree
        .folders
        .values()
        .map(|path| {
            path.strip_prefix(root.path())
                .unwrap()
                .display()
                .to_string()
        })
        .collect();

    watched.sort();

    assert_eq!(watched, ["", "modules", "modules/sub"]);
}

#[test]
fn a_folder_that_vanished_is_skipped() {
    let root = tempfile::tempdir().unwrap();
    let fd = inotify::init(CreateFlags::CLOEXEC | CreateFlags::NONBLOCK).unwrap();
    let mut tree = Tree::default();

    tree.add(fd.as_fd(), &root.path().join("gone")).unwrap();

    assert!(tree.folders.is_empty());
}

#[test]
fn an_overflow_or_a_lost_root_builds_the_tree_anew() {
    assert!(needs_new_tree(ReadFlags::QUEUE_OVERFLOW, false));
    assert!(needs_new_tree(ReadFlags::DELETE_SELF, true));
    assert!(needs_new_tree(ReadFlags::MOVE_SELF, true));
    assert!(!needs_new_tree(ReadFlags::DELETE_SELF, false));
    assert!(!needs_new_tree(ReadFlags::MODIFY, true));
}

#[test]
fn changes_to_skipped_names_are_no_change() {
    let root = tempfile::tempdir().unwrap();
    let mut watch = open(root.path()).unwrap();
    let mut drained = || watch.drain().unwrap();

    std::fs::write(root.path().join(".flake.nix.swp"), "x").unwrap();
    std::os::unix::fs::symlink("/nix/store", root.path().join("result")).unwrap();
    assert!(matches!(drained(), Event::Quiet));

    std::fs::write(root.path().join("flake.nix"), "{ }").unwrap();
    assert!(matches!(drained(), Event::Changed));
}

#[test]
fn a_folder_without_permission_does_not_end_the_watch() {
    let root = tempfile::tempdir().unwrap();
    let keys = root.path().join("keys");
    std::fs::create_dir_all(&keys).unwrap();
    std::fs::create_dir_all(root.path().join("modules")).unwrap();
    let lock = |mode| std::fs::set_permissions(&keys, Permissions::from_mode(mode)).unwrap();
    lock(0o000);

    let watched = open(root.path()).map(|watch| watch.tree.folders.len());
    let refused = open(&keys).map(|_| ());
    lock(0o700);

    assert_eq!(watched, Ok(2));
    assert_eq!(refused, Err(WatchError::Missing(keys)));
}
