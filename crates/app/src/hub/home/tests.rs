use drakeflake_exec::testing::{Call, ScriptedRunner, failure, success};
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

fn asks_for_docs(call: &Call) -> bool {
    call.args
        .iter()
        .any(|arg| arg.to_string_lossy().contains("o.visible"))
}

/// What the model of the options of alice gets, and whether the answers came from the cache.
fn shown_home(cache_of: impl Fn(&Cache), key: Option<&str>) -> (usize, Vec<Call>) {
    let (runner, exec) = ScriptedRunner::start(|_| Ok(success("{}")));
    let hub = Hub::with_context(exec);
    let nix = hub.nix();
    let target = Target {
        flake: "github:owner/flake".to_owned(),
        host: "box".into(),
        ..Target::default()
    };

    let alice = UserName::from("alice");
    cache_of(&hub.caches().for_target(&target));
    hub.session().choose_home_user(alice.clone());
    hub.session()
        .update(|state| state.index_key = key.map(str::to_owned));

    let loader = Loader::new(hub.services(), &nix, hub.session().generation(), &target);
    loader.refresh_home(&alice, HomeCache::Cached);

    let options = hub.mail.home.take().into_iter().find_map(|message| {
        if let OptionsMsg::Index(index) = message {
            Some(index.iter().count())
        } else {
            None
        }
    });

    (options.unwrap(), runner.calls())
}

fn store_home(cache: &Cache, key: Option<&str>) {
    let tree = OptionSource::HomeManager("alice".into());
    let options: Fresh<OptionIndex> = r#"{"a":{}}"#.parse().unwrap();
    let values: Fresh<ValueSnapshot> = "{}".parse().unwrap();

    assert!(cache.store_options(&tree, &options, key).saved);
    assert!(cache.store_values(&tree, &values));
}

#[test]
fn reused_home_data_comes_from_the_cache_alone() {
    for key in [None, Some("declarations")] {
        let (options, calls) = shown_home(|cache| store_home(cache, key), key);

        assert_eq!((options, calls.len()), (1, 0), "{key:?}");
    }
}

/// Only the options of the shown user are read again after an update of the inputs.
#[test]
fn options_of_older_declarations_are_not_reused_for_another_user() {
    let (options, calls) = shown_home(|cache| store_home(cache, Some("older")), Some("newer"));

    assert_eq!(options, 0);
    assert!(calls.iter().any(asks_for_docs));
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
    assert_eq!(cache.home_users(), None);

    assert_eq!(users(HomeCache::Cached).unwrap(), ["alice"]);
    assert_eq!(users(HomeCache::Cached).unwrap(), ["alice"]);
    assert_eq!(runner.calls().len(), 2, "the second answer was cached");

    assert_eq!(users(HomeCache::Evaluate).unwrap(), ["alice", "bob"]);
    assert_eq!(users(HomeCache::Cached).unwrap(), ["alice", "bob"]);
}
