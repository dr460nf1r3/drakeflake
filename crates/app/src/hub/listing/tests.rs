use super::*;

#[test]
fn a_missing_folder_lists_nothing() {
    let dir = tempfile::tempdir().unwrap();

    assert!(list(&dir.path().join("missing")).is_none());
}

#[test]
fn readable_entries_are_all_returned() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("a"), "").unwrap();
    std::fs::write(dir.path().join("b"), "").unwrap();

    let entries = list(dir.path()).unwrap();

    assert_eq!(readable(entries, dir.path()).count(), 2);
}
