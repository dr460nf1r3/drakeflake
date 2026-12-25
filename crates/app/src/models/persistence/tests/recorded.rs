use drakeflake_scan::{EntryKind, ScanNode};

use super::*;
use crate::hub::persistence::Scan;
use crate::models::persistence::PersistenceModel;
use crate::models::recorded;

fn node(name: &str, kind: EntryKind, children: Vec<ScanNode>) -> ScanNode {
    ScanNode {
        name: name.to_owned(),
        kind,
        size: 10,
        files: 1,
        children,
        hidden: 0,
        denied: false,
    }
}

#[test]
fn the_model_is_recorded() {
    let hosts = node("hosts", EntryKind::File, Vec::new());
    let etc = node("etc", EntryKind::Dir, vec![hosts]);

    let mut model = PersistenceModel {
        data: Some(data()),
        storage: "/persist".to_owned(),
        plan: state(&[(SYSTEM_DIRS, &["/var/lib/foo"])]),
        scan: Some(Scan {
            tree: node("/", EntryKind::Dir, vec![etc]),
            file_system: Some("tmpfs".to_owned()),
            snapshot: false,
        }),
        ..PersistenceModel::default()
    };

    model.rebuild();

    recorded::check(
        "persistence",
        &[
            ("storages", model.storages()),
            ("persisted", model.persisted()),
            ("ephemeral", model.ephemeral()),
            ("ephemeral_total", model.ephemeral_total()),
            (
                "persist",
                model.persist("/srv".to_owned(), "dir".to_owned()),
            ),
            ("persist", model.persist("/srv".to_owned(), "?".to_owned())),
            (
                "keep",
                model.keep(SYSTEM_DIRS.to_owned(), "/srv".to_owned()),
            ),
            (
                "unpersist",
                model.unpersist(SYSTEM_DIRS.to_owned(), "/var/lib/foo".to_owned()),
            ),
        ],
    );
}
