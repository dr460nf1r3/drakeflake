use std::path::Path;

use drakeflake_exec::testing::{ScriptedRunner, failure, success};

use super::super::Hub;
use super::super::test_support::{console_lines, local_target};
use super::*;
use crate::hub::LoadGeneration;

#[test]
fn skipped_docs_are_told_apart_from_skipped_options() {
    let skip = |names: &[&str]| {
        names
            .iter()
            .map(|name| Skipped::from(*name))
            .collect::<Vec<_>>()
    };

    assert_eq!(split_skipped(&[]), (String::new(), String::new()));
    assert_eq!(
        split_skipped(&skip(&["~a.b", "x.y", "~c", "z"])),
        ("a.b, c".to_owned(), "x.y, z".to_owned())
    );
}

#[test]
fn a_reusable_option_index_is_kept_as_it_is() {
    let dir = tempfile::tempdir().unwrap();
    let cache = Cache::at(dir.path().join("cache"));

    let hub = Hub::default();
    let index = IndexKey::Reusable;

    assert!(
        Loader::new(
            hub.services(),
            &hub.nix(),
            LoadGeneration::from(1),
            &local_target(dir.path())
        )
        .refresh_options_index(&cache, index)
    );
    assert_eq!(
        hub.mail.options.take().len(),
        0,
        "the shown index was replaced"
    );
    assert!(
        !cache.dir().is_some_and(Path::exists),
        "the cache was rewritten"
    );
}

#[test]
fn a_superseded_load_tells_the_console_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let hub = Hub::default();
    let target = local_target(dir.path());
    let current = hub.session().generation();
    let stale = LoadGeneration::from(7);

    assert_ne!(stale, current);
    assert!(!Loader::new(hub.services(), &hub.nix(), stale, &target).warn("old".to_owned()));
    assert!(Loader::new(hub.services(), &hub.nix(), current, &target).warn("new".to_owned()));
    assert_eq!(console_lines(&hub), vec!["new"]);
}

#[test]
fn a_user_whose_packages_fail_does_not_make_the_load_incomplete() {
    let dir = tempfile::tempdir().unwrap();
    let cache = Cache::at(dir.path().join("cache"));
    let (_runner, exec) = ScriptedRunner::answering(vec![
        Ok(success(r#"["git"]"#)),
        Ok(failure("error: a broken user")),
    ]);

    let hub = Hub::with_context(exec);
    let (nix, target) = (hub.nix(), local_target(dir.path()));
    let loader = Loader::new(hub.services(), &nix, hub.session().generation(), &target);

    assert!(loader.refresh_installed(&cache));
    assert!(
        console_lines(&hub)
            .iter()
            .any(|line| line.contains("a broken user"))
    );
}
