use super::*;
use crate::fresh::Fresh;

const TREE: OptionSource = OptionSource::System;

fn cached(text: &str) -> (tempfile::TempDir, Cache) {
    let dir = tempfile::tempdir().unwrap();
    let cache = Cache::at(dir.path().to_path_buf());
    let values: Fresh<ValueSnapshot> = text.parse().unwrap();
    assert!(cache.store_values(&TREE, &values));

    (dir, cache)
}

fn names(names: &[&str]) -> Vec<OptionName> {
    names.iter().map(|name| OptionName::from(*name)).collect()
}

#[test]
fn fresh_values_replace_cached_ones_and_missing_ones_are_dropped() {
    let (_dir, cache) = cached(
        r#"{"a": {"u": ["/x.nix"], "v": 1}, "b": {"u": [], "v": 2}, "gone": {"u": [], "v": 3}}"#,
    );

    let fresh = r#"{"a": {"u": []}, "c": {"u": ["/y.nix"], "v": true}}"#;
    let merged = cache
        .merge_values(&TREE, fresh, &names(&["a", "c", "gone"]))
        .unwrap();

    for snapshot in [merged, cache.values(&TREE).unwrap()] {
        let value = |name: &str| snapshot.value(&name.into()).cloned();

        assert_eq!(value("a"), None);
        assert_eq!(value("b"), Some(2_i32.into()));
        assert_eq!(value("c"), Some(true.into()));
        assert_eq!(value("gone"), None);
        assert_eq!(snapshot.user_files(&"c".into()), ["/y.nix"]);
    }
}

#[test]
fn a_failed_merge_leaves_the_cached_values_alone() {
    let (_dir, cache) = cached(r#"{"a": {"v": 1}}"#);

    for fresh in ["[1]", "null", "{"] {
        let error = cache
            .merge_values(&TREE, fresh, &names(&["a"]))
            .unwrap_err();

        assert!(
            error
                .to_string()
                .starts_with("the updated values are not a JSON object"),
            "{error}"
        );
    }

    let kept = cache.values(&TREE).unwrap();
    assert_eq!(kept.value(&"a".into()), Some(&1_i32.into()));

    let nothing = Cache::for_target_in(None, &drakeflake_flake::Target::default());
    let error = nothing.merge_values(&TREE, "{}", &[]).unwrap_err();
    assert_eq!(error.to_string(), "values.json is not cached");
}
