use drakeflake_flake::FlakeError;

use super::*;

fn temp_cache() -> (tempfile::TempDir, Cache) {
    let dir = tempfile::tempdir().unwrap();
    let cache = Cache::at(dir.path().to_path_buf());

    (dir, cache)
}

fn index(names: &[&str]) -> Fresh<OptionIndex> {
    let options: serde_json::Map<_, _> = names
        .iter()
        .map(|name| ((*name).to_owned(), serde_json::json!({})))
        .collect();

    serde_json::Value::Object(options)
        .to_string()
        .parse()
        .unwrap()
}

fn user(name: &str) -> OptionSource {
    OptionSource::HomeManager(name.into())
}

#[test]
fn a_stored_index_is_reused_only_under_its_key() {
    let (_dir, cache) = temp_cache();

    for tree in [OptionSource::System, user("alice")] {
        assert!(
            !cache.options_current(&tree, Some("k1")),
            "nothing is cached"
        );
        assert!(cache.store_options(&tree, &index(&["a"]), Some("k1")).saved);
        assert!(cache.options_current(&tree, Some("k1")));
        assert!(!cache.options_current(&tree, Some("k2")));
        assert!(
            !cache.options_current(&tree, None),
            "an unknown key never matches"
        );

        assert!(cache.store_options(&tree, &index(&["a"]), None).saved);
        assert!(
            !cache.options_current(&tree, Some("k1")),
            "no stale key is left"
        );
        assert!(cache.options(&tree).is_some());
    }
}

#[test]
fn only_another_answer_counts_as_a_change() {
    let (dir, cache) = temp_cache();
    let tree = OptionSource::System;

    for (name, changed) in [("a", true), ("a", false), ("b", true)] {
        assert_eq!(
            cache.store_options(&tree, &index(&[name]), Some("k")),
            Stored {
                changed,
                saved: true
            },
            "{name}"
        );
    }

    let blocked = dir.path().join("file");
    fs::write(&blocked, "not a folder").unwrap();
    assert!(!Cache::at(blocked).store_packages(&index(&["a"])).saved);
}

#[test]
fn every_user_has_answers_of_their_own_inside_of_the_folder() {
    let (dir, cache) = temp_cache();
    let users = ["alice", "bob", "../../etc"];
    let values = |name: &str| -> Fresh<ValueSnapshot> {
        format!(r#"{{"{name}":{{"v":1}}}}"#).parse().unwrap()
    };

    assert!(cache.store_values(&OptionSource::System, &values("own")));

    for name in users {
        assert!(cache.store_values(&user(name), &values(name)));
        assert!(
            cache
                .store_options(&user(name), &index(&[name]), None)
                .saved
        );
    }

    for name in users {
        let known = cache.values(&user(name)).unwrap();
        assert!(known.value(&name.into()).is_some(), "{name}");
    }

    assert!(cache.forget_values(&user("alice")));
    assert!(cache.values(&user("alice")).is_none());
    assert!(cache.values(&user("bob")).is_some());
    assert!(cache.values(&OptionSource::System).is_some());
    assert!(
        fs::read_dir(dir.path())
            .unwrap()
            .all(|entry| entry.unwrap().path().is_file()),
        "a user name escapes the cache folder"
    );
}

/// The names of the files are part of the caches users already have.
#[test]
fn the_files_of_an_older_version_are_read() {
    let (_dir, cache) = temp_cache();
    let alice = format!("hm-{}", fnv1a_hex(b"alice"));

    for (name, text) in [
        ("installed.json", r#"["git","vim"]"#.to_owned()),
        ("packages.json", r#"{"git":{"v":"1","d":""}}"#.to_owned()),
        ("home-users.json", r#"["alice"]"#.to_owned()),
        ("options-before.json", r#"["a"]"#.to_owned()),
        (&format!("{alice}-options.json"), "{}".to_owned()),
        (&format!("{alice}-options-key"), "k".to_owned()),
        (&format!("{alice}-values.json"), "{}".to_owned()),
        (
            &format!("package-sets-{}.json", fnv1a_hex(b"fp")),
            r#"["haskellPackages"]"#.to_owned(),
        ),
    ] {
        cache.write(name, &text).unwrap();
    }

    let trees = cache.trees(OptionSource::System);

    assert_eq!(cache.installed(), ["git", "vim"].map(PackageAttr::from));
    assert!(cache.packages().unwrap().contains(&"git".into()));
    assert_eq!(trees, [OptionSource::System, user("alice")]);
    assert!(cache.options_current(&user("alice"), Some("k")));
    assert!(cache.values(&user("alice")).is_some());
    assert_eq!(
        cache.names_before_update(&OptionSource::System),
        Some(["a".to_owned()].into())
    );
    assert_eq!(cache.names_before_update(&user("alice")), None);
    assert_eq!(cache.package_sets("fp").unwrap(), ["haskellPackages"]);
}

#[test]
fn an_unreadable_answer_is_not_known() {
    let (_dir, cache) = temp_cache();

    for name in [
        "options.json",
        "values.json",
        "packages.json",
        "installed.json",
        "home-users.json",
        "hosts.json",
        "package-users.json",
    ] {
        cache.write(name, "{ not json").unwrap();
    }

    assert!(cache.options(&OptionSource::System).is_none());
    assert!(cache.values(&OptionSource::System).is_none());
    assert!(cache.packages().is_none());
    assert_eq!(cache.installed(), Vec::<PackageAttr>::new());
    assert_eq!(cache.home_users(), None);
    assert_eq!(cache.last_hosts(), None);
    assert_eq!(cache.package_users(), None);
}

fn packages_of(cache: &Cache, fingerprint: Option<&str>, answer: &str) -> (usize, bool) {
    let mut evaluated = false;
    let found = cache
        .packages_of_set(fingerprint, "haskellPackages", || {
            evaluated = true;
            Ok::<_, FlakeError>(answer.to_owned())
        })
        .unwrap();

    (found.iter().count(), evaluated)
}

#[test]
fn sets_belong_to_one_flake_and_storing_them_drops_those_of_others() {
    const ONE: &str = r#"{"a":{"v":"1","d":""}}"#;
    let (dir, cache) = temp_cache();
    let old = ["haskellPackages".to_owned()];
    let sets = [old[0].clone(), "python3Packages".to_owned()];

    cache.write("packages.json", "{}").unwrap();
    cache.store_package_sets("old", &old);
    assert_eq!(packages_of(&cache, Some("old"), ONE), (1, true));
    assert_eq!(packages_of(&cache, Some("old"), "{}"), (1, false));
    assert_eq!(cache.package_sets("new"), None);

    cache.store_package_sets("new", &sets);
    assert_eq!(cache.package_sets("new").unwrap(), sets);
    assert_eq!(cache.package_sets("old"), None);
    assert_eq!(packages_of(&cache, Some("old"), "{}"), (0, true));
    assert!(cache.packages().is_some());

    let files = || fs::read_dir(dir.path()).unwrap().count();
    let before = files();
    assert_eq!(packages_of(&cache, None, ONE), (1, true));
    assert_eq!(files(), before, "an unknown flake is not cached");
}

#[test]
fn a_set_that_fails_is_an_error_and_not_kept() {
    let (_dir, cache) = temp_cache();
    let answer = |text: Result<&str, FlakeError>| {
        cache.packages_of_set(Some("fp"), "set", || text.map(str::to_owned))
    };

    assert!(matches!(
        answer(Err(FlakeError::Nix("boom".to_owned()))),
        Err(EvaluateError::Flake(_))
    ));
    assert!(matches!(answer(Ok("seven")), Err(EvaluateError::Parse(_))));
    answer(Ok("{}")).unwrap();
    answer(Err(FlakeError::Nix("not asked".to_owned()))).unwrap();
}
