use core::cell::Cell;

use super::*;

const ALPHA: &str = "/nix/store/1d4icczsczk1b0rszwn0sgin5qkl3hjm-nixos-system-alpha";

fn node(name: &str) -> Node {
    Node {
        name: name.to_owned(),
        target_host: Some("192.0.2.11".to_owned()),
        ..Node::default()
    }
}

fn cache() -> (tempfile::TempDir, Cache) {
    let dir = tempfile::tempdir().unwrap();
    let cache = Cache::at(dir.path().join("host"));

    (dir, cache)
}

fn list(
    cache: &Cache,
    fingerprint: Option<&str>,
    use_cache: NodeCache,
    names: &[&str],
    runs: &Cell<u32>,
) -> Vec<Node> {
    fleet_nodes(cache, fingerprint, use_cache, || {
        runs.set(runs.get() + 1);
        Ok::<_, ()>(names.iter().copied().map(node).collect())
    })
    .unwrap()
}

#[test]
fn the_same_fingerprint_reuses_the_stored_list() {
    let (_dir, cache) = cache();
    let runs = Cell::new(0);

    let first = list(&cache, Some("abc"), NodeCache::Reuse, &["alpha"], &runs);
    let second = list(&cache, Some("abc"), NodeCache::Reuse, &["beta"], &runs);

    assert_eq!(first, [node("alpha")]);
    assert_eq!(second, first);
    assert_eq!(runs.get(), 1);
}

/// NixOS names a machine without `networking.hostName` `nixos`.
#[test]
fn a_shared_host_name_is_dropped_also_from_the_cache() {
    let (_dir, cache) = cache();
    let unnamed = |name: &str| Node {
        host_name: Some("nixos".to_owned()),
        ..node(name)
    };

    for _ in 0_u8..2 {
        let found = fleet_nodes(&cache, Some("abc"), NodeCache::Reuse, || {
            Ok::<_, ()>(vec![unnamed("alpha"), unnamed("beta")])
        })
        .unwrap();

        assert_eq!(found, [node("alpha"), node("beta")]);
    }
}

#[test]
fn a_new_fingerprint_evaluates_again() {
    let (_dir, cache) = cache();
    let runs = Cell::new(0);

    list(&cache, Some("abc"), NodeCache::Reuse, &["alpha"], &runs);
    let changed = list(&cache, Some("def"), NodeCache::Reuse, &["beta"], &runs);

    assert_eq!(changed, [node("beta")]);
    assert_eq!(runs.get(), 2);
}

#[test]
fn refresh_evaluates_and_replaces_the_stored_list() {
    let (_dir, cache) = cache();
    let runs = Cell::new(0);

    list(&cache, Some("abc"), NodeCache::Reuse, &["alpha"], &runs);
    list(&cache, Some("abc"), NodeCache::Refresh, &["beta"], &runs);
    let reused = list(&cache, Some("abc"), NodeCache::Reuse, &["gamma"], &runs);

    assert_eq!(reused, [node("beta")]);
    assert_eq!(runs.get(), 2);
}

#[test]
fn without_a_fingerprint_nothing_is_stored() {
    let (_dir, cache) = cache();
    let runs = Cell::new(0);

    list(&cache, None, NodeCache::Reuse, &["alpha"], &runs);
    list(&cache, None, NodeCache::Reuse, &["alpha"], &runs);

    assert_eq!(runs.get(), 2);
    assert!(!cache.contains(FLEET_FILE));
}

#[test]
fn a_failed_evaluation_stores_nothing() {
    let (_dir, cache) = cache();

    let failed = fleet_nodes(&cache, Some("abc"), NodeCache::Reuse, || Err("boom"));

    assert_eq!(failed, Err("boom"));
    assert!(!cache.contains(FLEET_FILE));
}

#[test]
fn a_corrupt_file_is_evaluated_again() {
    let (_dir, cache) = cache();
    let runs = Cell::new(0);
    cache.write(FLEET_FILE, "{not json").unwrap();

    list(&cache, Some("abc"), NodeCache::Reuse, &["alpha"], &runs);

    assert_eq!(runs.get(), 1);
}

fn systems() -> BTreeMap<String, Expected> {
    BTreeMap::from([
        ("alpha".to_owned(), Expected::from_path(ALPHA)),
        (
            "delta".to_owned(),
            Expected::Broken(Some("delta has no system yet".to_owned())),
        ),
    ])
}

#[test]
fn stored_systems_come_back_for_the_same_fingerprint() {
    let (_dir, cache) = cache();

    store_systems(&cache, "abc", &systems());

    assert_eq!(cached_systems(&cache, "abc"), Some(systems()));
}

#[test]
fn an_edit_drops_the_stored_systems() {
    let (_dir, cache) = cache();

    store_systems(&cache, "abc", &systems());

    assert_eq!(cached_systems(&cache, "def"), None);
}

#[test]
fn systems_and_the_node_list_keep_their_own_files() {
    let (_dir, cache) = cache();
    let runs = Cell::new(0);

    store_systems(&cache, "abc", &systems());
    list(&cache, Some("abc"), NodeCache::Reuse, &["alpha"], &runs);

    assert_eq!(cached_systems(&cache, "abc"), Some(systems()));
    assert!(cache.contains(SYSTEMS_FILE) && cache.contains(FLEET_FILE));
}

#[test]
fn a_stored_path_that_fails_the_check_reads_as_nothing() {
    let (_dir, cache) = cache();
    cache
        .write(
            SYSTEMS_FILE,
            r#"{"fingerprint":"abc","systems":{"alpha":{"system":"/tmp/evil"}}}"#,
        )
        .unwrap();

    assert_eq!(cached_systems(&cache, "abc"), None);
}

fn target(flake: &str, host: &str) -> Target {
    Target {
        flake: flake.to_owned(),
        host: host.into(),
        kind: SystemKind::NixOs,
    }
}

#[test]
fn the_fleet_target_is_kept_per_flake_folder() {
    let root = tempfile::tempdir().unwrap();
    let root = Some(root.path());

    assert_eq!(fleet_target(root, "/home/user/my flake"), None);

    remember_fleet_target(
        root,
        "/home/user/my flake",
        &target("/home/user/my flake", "alpha"),
    );
    remember_fleet_target(root, "/srv/infra", &target("path:/srv/infra", "beta"));

    assert_eq!(
        fleet_target(root, "/home/user/my flake"),
        Some(target("/home/user/my flake", "alpha"))
    );
    assert_eq!(
        fleet_target(root, "/srv/infra"),
        Some(target("path:/srv/infra", "beta"))
    );

    remember_fleet_target(root, "/srv/infra", &target("/srv/infra", "gamma"));

    assert_eq!(
        fleet_target(root, "/srv/infra"),
        Some(target("/srv/infra", "gamma")),
        "the last read wins"
    );
}

#[test]
fn without_a_cache_folder_no_fleet_target_is_known() {
    remember_fleet_target(None, "/srv/infra", &target("/srv/infra", "alpha"));

    assert_eq!(fleet_target(None, "/srv/infra"), None);
}
