use super::*;

#[test]
fn a_stored_index_is_reused_only_under_its_key() {
    let dir = tempfile::tempdir().unwrap();
    let cache = Cache::at(dir.path().to_path_buf());

    assert!(!options_reusable(&cache, Some("k1")), "nothing is cached");
    assert!(store_option_index(&cache, "{}", Some("k1")));
    assert!(options_reusable(&cache, Some("k1")));
    assert!(!options_reusable(&cache, Some("k2")));
    assert!(
        !options_reusable(&cache, None),
        "an unknown key never matches"
    );

    assert!(store_option_index(&cache, "{}", None));
    assert_eq!(cache.read(OPTIONS_KEY_FILE), None, "no stale key is left");
}

#[test]
fn installed_names_are_stored_as_a_list() {
    let dir = tempfile::tempdir().unwrap();
    let cache = Cache::at(dir.path().to_path_buf());

    assert!(store_installed(
        &cache,
        &[PackageAttr::from("git"), PackageAttr::from("vim")]
    ));
    assert_eq!(cache.read_list(INSTALLED_FILE), ["git", "vim"]);
}
