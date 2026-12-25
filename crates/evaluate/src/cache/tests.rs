use super::refresh::LOCK_FILE;
use super::*;

fn temp_cache() -> (tempfile::TempDir, Cache) {
    let dir = tempfile::tempdir().unwrap();
    let cache = Cache::at(dir.path().join("host"));

    (dir, cache)
}

fn target(flake: &str, host: &str) -> Target {
    Target {
        flake: flake.to_owned(),
        host: host.into(),
        ..Target::default()
    }
}

#[test]
fn cache_folders_follow_the_trimmed_flake_and_the_host() {
    let root = Some(Path::new("/cache"));
    let laptop = Cache::for_target_in(root, &target("/etc/nixos", "laptop")).dir;

    assert_eq!(
        Cache::for_target_in(root, &target("  /etc/nixos\n", "laptop")).dir,
        laptop
    );
    assert_ne!(
        Cache::for_target_in(root, &target("/etc/nixos", "desktop")).dir,
        laptop
    );
    assert_ne!(
        Cache::for_target_in(root, &target("/srv/nixos", "laptop")).dir,
        laptop
    );
    assert_ne!(Cache::for_flake_in(root, "/etc/nixos").dir, laptop);
    assert_eq!(
        Cache::for_flake_in(root, " /etc/nixos ").dir,
        Cache::for_flake_in(root, "/etc/nixos").dir
    );
}

#[test]
fn cache_folder_names_stay_the_same_across_versions() {
    let root = Path::new("/cache");

    assert_eq!(
        Cache::for_flake_in(Some(root), "/etc/nixos").dir,
        Some(root.join("a4323d015bcc5b57"))
    );
}

#[test]
fn cache_is_current_only_when_complete_for_the_same_fingerprint() {
    let (_dir, cache) = temp_cache();
    assert!(!cache.is_current(Some("abc")), "nothing is cached");

    for name in [OPTIONS_FILE, VALUES_FILE, PACKAGES_FILE] {
        cache.write(name, "{}").unwrap();
    }

    cache
        .begin_refresh(Wait::No)
        .unwrap()
        .commit("abc")
        .unwrap();
    assert!(!cache.is_current(Some("abc")), "installed packages missing");

    cache.write(INSTALLED_FILE, "[]").unwrap();
    assert!(cache.is_current(Some("abc")));
    assert!(!cache.is_current(Some("def")), "the flake changed");
    assert!(!cache.is_current(None), "an unknown flake is never current");

    drop(cache.begin_refresh(Wait::No).unwrap());
    assert_eq!(cache.read(FINGERPRINT_FILE), None);
    assert!(!cache.is_current(Some("abc")), "a refresh that never ended");
    assert!(!cache.is_current(None), "no fingerprint on either side");
}

#[test]
fn corrupt_or_missing_lists_read_as_empty() {
    let (_dir, cache) = temp_cache();
    let items = vec!["a".to_owned(), "b".to_owned()];

    cache.write_list("list.json", &items).unwrap();
    assert_eq!(cache.read_list("list.json"), items);

    cache.write("list.json", "{ not json").unwrap();
    assert_eq!(cache.read_list("list.json"), Vec::<String>::new());
    assert_eq!(cache.read_list("missing.json"), Vec::<String>::new());
    assert_eq!(
        cache.read_parsed("list.json", str::parse::<u32>),
        None,
        "a parse error is not a value"
    );
}

#[test]
fn removed_and_cleared_files_are_gone_and_missing_ones_are_fine() {
    let (_dir, cache) = temp_cache();
    cache.write("a", "1").unwrap();
    cache.write("b", "2").unwrap();

    cache.remove("a").unwrap();
    cache.remove("a").unwrap();
    assert_eq!(cache.read("a"), None);
    assert!(!cache.contains("a"));
    assert_eq!(cache.read("b").as_deref(), Some("2"));

    let refresh = cache.begin_refresh(Wait::No).unwrap();
    refresh.clear().unwrap();
    refresh.clear().unwrap();
    assert_eq!(cache.read("b"), None);
    assert!(
        cache.dir.as_ref().unwrap().join(LOCK_FILE).is_file(),
        "the lock stays"
    );
}

#[test]
fn unusable_cache_folders_read_nothing() {
    let (dir, _) = temp_cache();
    let blocked = dir.path().join("file");
    fs::write(&blocked, "not a folder").unwrap();
    let blocked_cache = Cache::at(blocked);

    blocked_cache.write("a", "1").unwrap_err();
    assert_eq!(blocked_cache.read("a"), None);

    let (_other, cache) = temp_cache();
    fs::create_dir_all(cache.dir.as_ref().unwrap().join("folder")).unwrap();
    assert_eq!(cache.read("folder"), None, "a folder is not a cached file");
}

#[test]
fn a_cache_without_a_folder_stores_and_finds_nothing() {
    let cache = Cache { dir: None };

    cache.write("a", "1").unwrap();
    let refresh = cache.begin_refresh(Wait::No).unwrap();
    refresh.clear().unwrap();
    refresh.commit("fp").unwrap();
    cache.remove("a").unwrap();

    assert_eq!(cache.read("a"), None);
    assert!(!cache.contains("a"));
    assert!(!cache.is_current(Some("fp")));
    assert!(!cache.delete().unwrap());
}

#[test]
fn only_a_present_file_is_contained() {
    let (_dir, cache) = temp_cache();
    cache.write("a.json", "{}").unwrap();
    fs::create_dir_all(cache.dir.as_ref().unwrap().join("sub")).unwrap();

    assert!(cache.contains("a.json"));
    assert!(!cache.contains("missing.json"));
    assert!(!cache.contains("sub"));
}
