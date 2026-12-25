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
    cache_use: CacheUse,
    names: &[&str],
    runs: &Cell<u32>,
) -> Vec<Node> {
    fleet_nodes(cache, fingerprint, cache_use, || {
        runs.set(runs.get() + 1);
        Ok::<_, ()>(names.iter().copied().map(node).collect())
    })
    .unwrap()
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
        let found = fleet_nodes(&cache, Some("abc"), CacheUse::Reuse, || {
            Ok::<_, ()>(vec![unnamed("alpha"), unnamed("beta")])
        })
        .unwrap();

        assert_eq!(found, [node("alpha"), node("beta")]);
    }
}

#[test]
fn without_a_fingerprint_nothing_is_stored() {
    let (_dir, cache) = cache();
    let runs = Cell::new(0);

    list(&cache, None, CacheUse::Reuse, &["alpha"], &runs);
    list(&cache, None, CacheUse::Reuse, &["alpha"], &runs);

    assert_eq!(runs.get(), 2);
    assert!(!is_hive(&cache));
}

#[test]
fn a_failed_evaluation_stores_nothing() {
    let (_dir, cache) = cache();

    let failed = fleet_nodes(&cache, Some("abc"), CacheUse::Reuse, || Err("boom"));

    assert_eq!(failed, Err("boom"));
    assert!(!is_hive(&cache));
}

#[test]
fn a_flake_is_a_hive_until_its_nodes_are_forgotten() {
    let (_dir, cache) = cache();
    let runs = Cell::new(0);

    assert!(!is_hive(&cache));
    list(&cache, Some("abc"), CacheUse::Reuse, &["alpha"], &runs);
    assert!(is_hive(&cache));

    forget_nodes(&cache);
    assert!(!is_hive(&cache));
}

/// The files of 1.1 named the value after its content.
#[test]
fn the_files_of_an_older_version_are_read() {
    let (_dir, cache) = cache();
    let runs = Cell::new(0);
    let path = format!(r#"{{"system":"{ALPHA}"}}"#);

    for (file, text) in [
        (FLEET_FILE, r#""nodes":[]"#.to_owned()),
        (SYSTEMS_FILE, format!(r#""systems":{{"alpha":{path}}}"#)),
        (VERDICTS_FILE, r#""verdicts":{}"#.to_owned()),
    ] {
        let text = format!(r#"{{"fingerprint":"abc",{text}}}"#);
        cache.write(file, &text).unwrap();
    }

    let nodes = list(&cache, Some("abc"), CacheUse::Reuse, &["beta"], &runs);
    assert_eq!((nodes, runs.get()), (Vec::new(), 0));
    assert_eq!(
        cached_systems(&cache, "abc").unwrap()["alpha"],
        Expected::from_path(ALPHA)
    );
    assert_eq!(cached_verdicts(&cache, "abc"), BTreeMap::new());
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
fn systems_belong_to_one_fingerprint_and_leave_the_node_list_alone() {
    let (_dir, cache) = cache();
    let runs = Cell::new(0);

    store_systems(&cache, "abc", &systems());
    list(&cache, Some("abc"), CacheUse::Reuse, &["alpha"], &runs);
    let nodes = list(&cache, Some("abc"), CacheUse::Reuse, &["beta"], &runs);

    assert_eq!(nodes, [node("alpha")]);
    assert_eq!(cached_systems(&cache, "abc"), Some(systems()));
    assert_eq!(cached_systems(&cache, "def"), None, "an edit drops them");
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
