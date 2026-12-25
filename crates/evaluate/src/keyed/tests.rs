use core::cell::Cell;

use drakeflake_flake::FlakeError;

use super::*;

const FILE: &str = "answer.json";

fn answer(cache: &Cache, fingerprint: &str, value: Option<u32>) -> (Option<u32>, bool) {
    answer_with(cache, Some(fingerprint), CacheUse::Reuse, value)
}

fn answer_with(
    cache: &Cache,
    fingerprint: Option<&str>,
    cache_use: CacheUse,
    value: Option<u32>,
) -> (Option<u32>, bool) {
    let evaluated = Cell::new(false);

    let answer = cached_or(cache, FILE, fingerprint, cache_use, || {
        evaluated.set(true);
        Ok::<_, FlakeError>(value)
    })
    .unwrap();

    (answer, evaluated.get())
}

#[test]
fn an_answer_is_reused_only_for_the_same_flake() {
    let dir = tempfile::tempdir().unwrap();
    let cache = Cache::at(dir.path().join("host"));

    assert_eq!(answer(&cache, "abc", Some(1)), (Some(1), true));
    assert_eq!(answer(&cache, "abc", Some(2)), (Some(1), false));
    assert_eq!(answer(&cache, "other", None), (None, true));
    assert_eq!(answer(&cache, "other", Some(3)), (None, false));
}

#[test]
fn an_error_is_not_kept() {
    let dir = tempfile::tempdir().unwrap();
    let cache = Cache::at(dir.path().join("host"));

    cached_or::<u32, _>(&cache, FILE, Some("abc"), CacheUse::Reuse, || {
        Err(FlakeError::Nix("boom".to_owned()))
    })
    .unwrap_err();

    assert_eq!(answer(&cache, "abc", Some(1)), (Some(1), true));
}

#[test]
fn a_corrupt_or_unwritable_file_is_evaluated_again() {
    let dir = tempfile::tempdir().unwrap();
    let cache = Cache::at(dir.path().join("host"));
    cache.write(FILE, "{not json").unwrap();
    assert_eq!(answer(&cache, "abc", Some(1)), (Some(1), true));

    let blocked = dir.path().join("file");
    std::fs::write(&blocked, "not a folder").unwrap();
    assert_eq!(answer(&Cache::at(blocked), "abc", Some(1)), (Some(1), true));
}

#[test]
fn a_rebuild_replaces_the_answer_and_no_fingerprint_keeps_none() {
    let dir = tempfile::tempdir().unwrap();
    let cache = Cache::at(dir.path().join("host"));

    let unknown = |value| answer_with(&cache, None, CacheUse::Reuse, value);
    assert_eq!(unknown(Some(1)), (Some(1), true));
    assert_eq!(unknown(Some(2)), (Some(2), true));
    assert_eq!(read_last::<u32>(&cache, FILE), None);

    answer(&cache, "abc", Some(1));
    let rebuilt = answer_with(&cache, Some("abc"), CacheUse::Rebuild, Some(2));
    assert_eq!(rebuilt, (Some(2), true));
    assert_eq!(answer(&cache, "abc", Some(3)), (Some(2), false));
    assert_eq!(
        read_last::<u32>(&cache, FILE),
        Some(2),
        "without a fingerprint to compare"
    );
}
