use super::{Kept, without_kept};
use crate::{EntryKind, ScanNode};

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

#[test]
fn a_kept_folder_keeps_what_is_below_and_a_file_only_itself() {
    let kept = Kept::from_iter([("/a", EntryKind::File), ("/b", EntryKind::Dir)]);

    assert!(kept.contains("/a"));
    assert!(!kept.contains("/a/x"));
    assert!(kept.contains("/b"));
    assert!(kept.contains("/b/x/y"));
    assert!(!kept.contains("/bc"));
    assert!(!kept.contains("/"));
}

#[test]
fn folders_left_empty_by_kept_entries_disappear() {
    let root = dir(
        "/",
        vec![
            dir(
                "var",
                vec![dir("lib", vec![dir("foo", vec![file("db", 1)])])],
            ),
            dir("empty", Vec::new()),
        ],
    );

    let kept = Kept::from_iter([("/var/lib/foo", EntryKind::Dir)]);
    let left = without_kept(&root, "/", &kept).unwrap();

    let names: Vec<&str> = left
        .children
        .iter()
        .map(|child| child.name.as_str())
        .collect();

    assert_eq!(names, ["empty"]);
}
