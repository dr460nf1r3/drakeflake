use core::cell::Cell;
use core::str::FromStr as _;
use std::path::Path;
use std::sync::Arc;

use drakeflake_store::ValueSnapshot;

use super::{Located, Locations};

fn snapshot() -> Arc<ValueSnapshot> {
    Arc::new(ValueSnapshot::from_str("{}").unwrap())
}

#[test]
fn every_view_of_one_snapshot_shares_one_lookup() {
    let located = Located::default();
    let calls = Cell::new(0_u32);
    let locate = || {
        calls.set(calls.get() + 1);
        Locations::new()
    };

    let first = snapshot();
    let dir = Some(Path::new("/f"));
    let shared = located.get_or_locate(&first, dir, locate);

    for _ in 0_u8..4 {
        let again = located.get_or_locate(&first, dir, locate);
        assert!(Arc::ptr_eq(&shared, &again));
    }

    assert_eq!(calls.get(), 1);

    let _other_dir = located.get_or_locate(&first, None, locate);
    let second = snapshot();
    let _other = located.get_or_locate(&second, dir, locate);
    assert_eq!(calls.get(), 3);

    drop(first);
    let _third = located.get_or_locate(&snapshot(), dir, locate);
    assert_eq!(
        super::lock(&located.entries).len(),
        2,
        "dropped snapshots are forgotten"
    );
}
