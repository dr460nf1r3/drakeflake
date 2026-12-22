use std::fs;

use drakeflake_evaluate::cache::Wait;

use super::*;

#[test]
fn a_superseded_loader_posts_nothing_from_the_cache() {
    let dir = tempfile::tempdir().unwrap();
    let cache = Cache::at(dir.path().to_path_buf());
    fs::write(dir.path().join(INSTALLED_FILE), r#"["hello"]"#).unwrap();
    fs::write(dir.path().join(OPTIONS_FILE), "{}").unwrap();
    fs::write(dir.path().join(PACKAGES_FILE), "{}").unwrap();

    let hub = Hub::default();
    let nix = hub.nix();
    let target = Target::default();
    let stale = hub.session().generation();
    hub.session().begin_load(None, |_| false);

    Loader::new(hub.services(), &nix, stale, &target).load_cached(&cache);
    assert_eq!(
        hub.mail.options.take().len() + hub.mail.packages.take().len(),
        0
    );
}

#[test]
fn only_the_current_loader_saves_the_fingerprint() {
    let dir = tempfile::tempdir().unwrap();
    let cache = Cache::at(dir.path().to_path_buf());
    for name in [INSTALLED_FILE, OPTIONS_FILE, PACKAGES_FILE, VALUES_FILE] {
        fs::write(dir.path().join(name), "{}").unwrap();
    }

    let hub = Hub::default();
    let nix = hub.nix();
    let target = Target::default();
    let stale = hub.session().generation();
    let current = hub.session().begin_load(None, |_| false).generation;

    let superseded = Loader::new(hub.services(), &nix, stale, &target);
    assert!(!superseded.commit(cache.begin_refresh(Wait::No).ok(), Some("fp")));
    assert!(!cache.is_current(Some("fp")));
    let hidden = fs::read_dir(dir.path())
        .unwrap()
        .filter(|entry| {
            let name = entry.as_ref().unwrap().file_name();
            name.to_string_lossy().starts_with(".fingerprint")
        })
        .count();

    assert_eq!(hidden, 0, "the staged fingerprint is removed");

    let loader = Loader::new(hub.services(), &nix, current, &target);
    assert!(loader.commit(cache.begin_refresh(Wait::No).ok(), Some("fp")));
    assert!(cache.is_current(Some("fp")));
    assert_eq!(hub.session().snapshot().fresh.as_deref(), Some("fp"));
}

#[test]
fn a_write_outside_a_refresh_waits_for_none_and_one_inside_takes_no_lock() {
    let dir = tempfile::tempdir().unwrap();
    let cache = Cache::at(dir.path().to_path_buf());
    let other = Cache::at(dir.path().to_path_buf());

    let hub = Hub::default();
    let nix = hub.nix();
    let target = Target::default();
    let loader = Loader::new(hub.services(), &nix, hub.session().generation(), &target);

    let refresh = other.begin_refresh(Wait::No).unwrap();
    let write = || cache.write("a.json", "{}").is_ok();
    assert!(
        !loader.save_to_cache(&cache, write),
        "a running refresh may clear the cache"
    );
    assert_eq!(cache.read("a.json"), None);

    let held = loader.holding(Some(&refresh));
    assert!(held.save_to_cache(&cache, write));
    drop(refresh);

    assert!(loader.save_to_cache(&cache, || cache.write("b.json", "{}").is_ok()));
    assert!(
        other.begin_refresh(Wait::No).is_ok(),
        "the lock is released"
    );
}
