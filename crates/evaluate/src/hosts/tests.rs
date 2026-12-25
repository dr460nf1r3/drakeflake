use drakeflake_flake::SystemKind;

use super::*;

fn temp_cache() -> (tempfile::TempDir, Cache) {
    let dir = tempfile::tempdir().unwrap();
    let cache = Cache::at(dir.path().to_path_buf());

    (dir, cache)
}

fn list(complete: bool) -> HostList {
    HostList {
        hosts: vec![Host {
            name: "mac".into(),
            kind: SystemKind::Darwin,
        }],
        complete,
    }
}

fn unasked<T>() -> Result<T, FlakeError> {
    Err(FlakeError::Nix("asked again".to_owned()))
}

#[test]
fn a_complete_list_is_kept_for_its_key() {
    let (_dir, cache) = temp_cache();
    let hosts = |key, cache_use, answer| flake_hosts(&cache, Some(key), cache_use, || answer);

    assert_eq!(
        hosts("a", CacheUse::Reuse, Ok(list(false))).unwrap(),
        list(true).hosts
    );
    assert_eq!(cache.last_hosts(), None, "a home is missing");

    hosts("a", CacheUse::Reuse, Ok(list(true))).unwrap();
    assert_eq!(
        hosts("a", CacheUse::Reuse, unasked()).unwrap(),
        list(true).hosts
    );
    hosts("a", CacheUse::Rebuild, unasked()).unwrap_err();
    hosts("b", CacheUse::Reuse, unasked()).unwrap_err();
    assert_eq!(cache.last_hosts(), Some(list(true).hosts));
}

/// The files of 1.1 named the fields after their content.
#[test]
fn the_files_of_an_older_version_are_read() {
    let (_dir, cache) = temp_cache();

    cache
        .write(
            "hosts.json",
            r#"{"key":"k","hosts":[{"name":"mac","kind":"darwin"}]}"#,
        )
        .unwrap();
    cache
        .write(
            "home-owner.json",
            r#"{"key":"k","owner":{"user":"alice","folder":"/x","platform":"p"}}"#,
        )
        .unwrap();

    let hosts = flake_hosts(&cache, Some("k"), CacheUse::Reuse, unasked).unwrap();
    let owner = owner_of_home(&cache, Some("k"), CacheUse::Reuse, unasked).unwrap();

    assert_eq!(hosts, list(true).hosts);
    assert_eq!(owner.user, "alice");
}
