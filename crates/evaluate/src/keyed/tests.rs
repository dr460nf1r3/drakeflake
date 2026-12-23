use core::cell::Cell;

use super::*;

const FILE: &str = "answer.json";

fn answer(cache: &Cache, fingerprint: &str, value: Option<u32>) -> (Option<u32>, bool) {
    let evaluated = Cell::new(false);

    let answer = cached_or(cache, FILE, fingerprint, || {
        evaluated.set(true);
        Ok(value)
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

    cached_or::<u32>(&cache, FILE, "abc", || {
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
