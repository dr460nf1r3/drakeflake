use std::fs;

use drakeflake_exec::testing::{ScriptedRunner, failure, success};
use drakeflake_flake::Target;

use super::super::test_support::{console_lines, local_target};
use super::*;
use crate::hub::LoadGeneration;
use crate::hub::load::Loader;

#[test]
fn the_shown_user_stays_while_the_host_still_has_it() {
    let users = vec![UserName::from("alice"), UserName::from("bob")];
    let some = |name: &str| Some(UserName::from(name));
    let cases = [
        (some("bob"), some("alice"), "bob"),
        (some("gone"), some("alice"), "alice"),
        (some("gone"), some("carol"), "alice"),
        (None, some("bob"), "bob"),
        (None, None, "alice"),
    ];

    for (previous, login, expected) in cases {
        assert_eq!(
            pick_home_user(&users, previous.clone(), login.clone()),
            Some(UserName::from(expected)),
            "{previous:?} {login:?}"
        );
    }

    assert_eq!(pick_home_user(&[], some("bob"), some("bob")), None);
}

#[test]
fn a_superseded_user_posts_nothing() {
    let hub = Hub::default();
    hub.session().choose_home_user(UserName::from("bob"));

    let nix = hub.nix();
    let target = Target::default();
    let loader = Loader::new(hub.services(), &nix, LoadGeneration::default(), &target);

    assert!(!loader.post_home_for(&"alice".into(), vec![OptionsMsg::Reset]));
    assert!(loader.post_home_for(&"bob".into(), vec![OptionsMsg::Reset]));
    assert_eq!(hub.mail.home.take().len(), 1);
}

#[test]
fn every_user_has_cache_files_of_their_own() {
    let alice_name = UserName::from("alice");
    let alice = HomeFiles::of(&alice_name);
    let bob_name = UserName::from("bob");
    let bob = HomeFiles::of(&bob_name);
    let odd_name = UserName::from("../../etc");
    let odd = HomeFiles::of(&odd_name);

    assert_ne!(alice.docs, bob.docs);
    assert_ne!(alice.values, bob.values);
    let names = [
        &odd.docs,
        &odd.values,
        &odd.docs_key,
        &odd.docs_skip,
        &odd.values_skip,
    ];

    assert!(
        names.iter().all(|name| !name.contains('/')),
        "a user name escapes the cache folder: {names:?}"
    );
    assert_eq!(odd.user, "../../etc");
}

#[test]
fn reused_home_data_comes_from_the_cache_alone() {
    let dir = tempfile::tempdir().unwrap();
    let cache = Cache::at(dir.path().to_path_buf());

    let files_name = UserName::from("alice");
    let files = HomeFiles::of(&files_name);
    fs::write(dir.path().join(&files.docs), "{\"docs\":1}").unwrap();
    fs::write(dir.path().join(&files.values), "{\"values\":1}").unwrap();

    let hub = Hub::default();
    let (docs, values) = Loader::new(
        hub.services(),
        &hub.nix(),
        LoadGeneration::default(),
        &local_target(dir.path()),
    )
    .home_data(&cache, &files, HomeCache::Cached);

    assert_eq!(docs.unwrap(), "{\"docs\":1}");
    assert_eq!(values.unwrap(), "{\"values\":1}");
}

#[test]
fn a_superseded_load_does_not_report_a_failed_home_manager_check() {
    let (_runner, exec) = ScriptedRunner::start(|_| Ok(failure("error: boom")));
    let hub = Hub::with_context(exec);
    let nix = hub.nix();
    let target = Target::default();
    let stale = hub.session().generation();
    hub.session().begin_load(None, |_| false);

    assert!(!Loader::new(hub.services(), &nix, stale, &target).load_home(HomeCache::Evaluate));
    assert_eq!(console_lines(&hub), Vec::<String>::new());
    assert!(hub.mail.system.take().is_empty());
}

#[test]
fn the_user_list_is_cached_but_an_error_is_not() {
    let (runner, exec) = ScriptedRunner::answering(vec![
        Ok(failure("error: boom")),
        Ok(success(r#"["alice"]"#)),
        Ok(success(r#"["alice","bob"]"#)),
    ]);

    let hub = Hub::with_context(exec);
    let nix = hub.nix();
    let dir = tempfile::tempdir().unwrap();
    let cache = Cache::at(dir.path().join("host"));
    let target = local_target(dir.path());

    let loader = Loader::new(hub.services(), &nix, LoadGeneration::default(), &target);
    let users = |data| loader.home_users(&cache, data);

    users(HomeCache::Cached).unwrap_err();
    assert!(!cache.contains(HOME_USERS_FILE));

    assert_eq!(users(HomeCache::Cached).unwrap(), ["alice"]);
    assert_eq!(users(HomeCache::Cached).unwrap(), ["alice"]);
    assert_eq!(runner.calls().len(), 2, "the second answer was cached");

    assert_eq!(users(HomeCache::Evaluate).unwrap(), ["alice", "bob"]);
    assert_eq!(users(HomeCache::Cached).unwrap(), ["alice", "bob"]);
}
