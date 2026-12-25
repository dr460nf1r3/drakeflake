use drakeflake_store::{OptionIndex, PackageIndex, ValueSnapshot};

use super::*;
use crate::cache::Wait;
use crate::fresh::Fresh;

#[test]
fn every_answer_that_is_searched_changes_the_stamp() {
    let dir = tempfile::tempdir().unwrap();
    let cache = Cache::at(dir.path().join("host"));
    let options: Fresh<OptionIndex> = "{}".parse().unwrap();
    let values: Fresh<ValueSnapshot> = "{}".parse().unwrap();
    let packages: Fresh<PackageIndex> = "{}".parse().unwrap();
    let mut last = cache.stamp();

    let mut changes = |what: &str| {
        let now = cache.stamp();
        assert_ne!(now, last, "{what}");
        last = now;
    };

    for tree in [
        OptionSource::System,
        OptionSource::HomeManager("alice".into()),
    ] {
        assert!(cache.store_options(&tree, &options, None).saved);
        assert!(cache.store_home_users(&["alice".into()]));
        changes("options");
        assert!(cache.store_values(&tree, &values));
        changes("values");
    }

    assert!(cache.store_packages(&packages).saved);
    changes("packages");

    cache.store_search_index("text");
    assert_eq!(cache.search_index().as_deref(), Some("text"));
    assert_eq!(cache.stamp(), last, "the index is made from the others");
}

#[test]
fn nothing_counts_as_changed_while_an_evaluation_runs() {
    let dir = tempfile::tempdir().unwrap();
    let cache = Cache::at(dir.path().join("host"));

    let refresh = cache.begin_refresh(Wait::No).unwrap();
    assert!(!cache.changed_since("older"));
    refresh.commit("fp").unwrap();

    assert!(cache.changed_since("older"));
    assert!(!cache.changed_since(&cache.stamp()));
}
