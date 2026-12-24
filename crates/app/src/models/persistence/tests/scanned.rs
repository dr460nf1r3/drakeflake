use std::collections::BTreeSet;

use drakeflake_scan::{EntryKind, Kept, ScanNode};
use serde_json::json;

use super::super::{PersistenceModel, tree};
use crate::hub::persistence::Scan;

fn dir(name: &str, children: Vec<ScanNode>) -> ScanNode {
    ScanNode {
        name: name.to_owned(),
        kind: EntryKind::Dir,
        size: children.iter().map(|child| child.size).sum(),
        files: children.iter().map(|child| child.files).sum(),
        children,
        hidden: 0,
        denied: false,
    }
}

fn file(name: &str, size: u64) -> ScanNode {
    ScanNode {
        name: name.to_owned(),
        kind: EntryKind::File,
        size,
        files: 1,
        children: Vec::new(),
        hidden: 0,
        denied: false,
    }
}

fn scanned() -> ScanNode {
    dir(
        "/",
        vec![
            dir("etc", vec![file("machine-id", 33), file("hosts", 10)]),
            dir(
                "var",
                vec![dir(
                    "lib",
                    vec![dir("foo", vec![file("db", 100)]), file("x", 1)],
                )],
            ),
        ],
    )
}

#[test]
fn kept_paths_leave_the_tree_and_its_sizes() {
    let kept = Kept::from_iter([
        ("/etc/machine-id", EntryKind::File),
        ("/var/lib/foo", EntryKind::Dir),
        ("/var/lib/f", EntryKind::Dir),
    ]);

    let root = drakeflake_scan::without_kept(&scanned(), "/", &kept).unwrap();

    assert_eq!((root.size, root.files), (11, 2));

    let closed = tree::rows(&root, "/", &BTreeSet::new());
    let top: Vec<&str> = closed.iter().map(|row| row.path.as_str()).collect();
    assert_eq!(top, ["/etc", "/var"]);

    let open = BTreeSet::from(["/var".to_owned(), "/var/lib".to_owned()]);
    let rows = tree::rows(&root, "/", &open);
    let shown: Vec<(&str, usize, bool)> = rows
        .iter()
        .map(|row| (row.path.as_str(), row.depth, row.expandable))
        .collect();

    assert_eq!(
        shown,
        [
            ("/etc", 0, true),
            ("/var", 0, true),
            ("/var/lib", 1, true),
            ("/var/lib/x", 2, false)
        ]
    );
    assert_eq!(json!(rows)[3]["kind"], "file");
}

#[test]
fn entries_the_scan_left_out_are_counted_at_the_top_too() {
    let mut model = PersistenceModel {
        scan: Some(Scan {
            tree: ScanNode {
                hidden: 7,
                ..scanned()
            },
            file_system: None,
            snapshot: false,
        }),
        ..PersistenceModel::default()
    };

    model.rebuild();

    assert_eq!(model.ephemeral_total()["hidden"], 7_i32);
}

#[test]
fn home_folders_are_found_in_the_scan() {
    let root = dir(
        "/",
        vec![dir("home", vec![dir("alice", vec![file(".cache", 5)])])],
    );

    assert_eq!(tree::find(&root, "/home/alice").unwrap().files, 1);
    assert!(tree::find(&root, "/home/bob").is_none());
    assert_eq!(tree::find(&root, "/").unwrap().name, "/");
}
