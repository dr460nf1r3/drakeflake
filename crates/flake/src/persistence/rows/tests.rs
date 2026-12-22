use core::cell::RefCell;
use std::collections::BTreeMap;

use super::persisted_rows;
use crate::{PersistEntry, PersistKind, PersistScope, Persistence};

#[test]
fn each_option_is_read_once_however_many_entries_name_it() {
    let entry = |path: &str| PersistEntry {
        kind: PersistKind::Dir,
        path: path.to_owned(),
        entry: path.to_owned(),
        storage: "/persist".to_owned(),
        scope: PersistScope::System,
        user: String::new(),
    };

    let data = Persistence {
        storages: vec!["/persist".to_owned()],
        entries: vec![entry("/var/log"), entry("/var/lib"), entry("/srv")],
        ..Persistence::default()
    };

    let reads: RefCell<BTreeMap<String, usize>> = RefCell::default();
    let listed = |option: &str| {
        *reads.borrow_mut().entry(option.to_owned()).or_default() += 1;
        option
            .ends_with(".directories")
            .then(|| vec!["/var/log".to_owned()])
    };

    let rows = persisted_rows(&data, listed, listed);

    assert_eq!(rows.len(), 3);
    assert!(reads.borrow().values().all(|count| *count == 2));
}
