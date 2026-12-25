use core::time::Duration;

use drakeflake_exec::testing::{ScriptedRunner, failure};
use drakeflake_flake::Target;

use super::super::test_support::{console_lines, hub_with};
use super::*;
use crate::hub::LoadGeneration;
use crate::hub::load::Loader;

fn temp_cache() -> (tempfile::TempDir, Cache) {
    let dir = tempfile::tempdir().unwrap();
    let cache = Cache::at(dir.path().to_path_buf());

    (dir, cache)
}

fn load_sets(hub: &Hub, generation: LoadGeneration, cache: &Cache, fingerprint: Option<&str>) {
    Loader::new(hub.services(), &hub.nix(), generation, &Target::default())
        .load_package_sets(cache, fingerprint);
}

fn posted_sets(hub: &Hub) -> Vec<Vec<String>> {
    hub.mail
        .packages
        .take()
        .into_iter()
        .filter_map(|message| match message {
            PackagesMsg::Sets(sets) => Some(sets),
            PackagesMsg::Details { attr: _, result: _ }
            | PackagesMsg::Reset
            | PackagesMsg::Index(_)
            | PackagesMsg::IndexError(_)
            | PackagesMsg::Installed(_)
            | PackagesMsg::Commands {
                command: _,
                result: _,
            }
            | PackagesMsg::CommandIndex(_)
            | PackagesMsg::Users(_)
            | PackagesMsg::Problems(_, _)
            | PackagesMsg::SetIndex { set: _, result: _ } => None,
        })
        .collect()
}

#[test]
fn cached_sets_of_this_flake_version_are_posted() {
    let (_dir, cache) = temp_cache();
    let sets = ["haskellPackages", "python313Packages"].map(str::to_owned);
    cache.store_package_sets("fingerprint", &sets);
    let hub = Hub::default();

    load_sets(&hub, LoadGeneration::default(), &cache, Some("fingerprint"));

    assert_eq!(posted_sets(&hub), vec![sets.to_vec()]);
    assert_eq!(
        hub.session().package_fingerprint().as_deref(),
        Some("fingerprint")
    );
}

#[test]
fn sets_of_a_superseded_load_are_dropped() {
    let (_dir, cache) = temp_cache();
    cache.store_package_sets("fingerprint", &[]);
    let hub = Hub::default();
    hub.session()
        .update(|state| state.generation = LoadGeneration::from(2));

    load_sets(&hub, LoadGeneration::from(1), &cache, Some("fingerprint"));

    assert_eq!(posted_sets(&hub), Vec::<Vec<String>>::new());
}

#[test]
fn without_a_fingerprint_nothing_is_read() {
    let (_dir, cache) = temp_cache();
    cache.store_package_sets("", &["fromTheEmptyHash".to_owned()]);
    let hub = Hub::default();

    load_sets(&hub, LoadGeneration::default(), &cache, None);

    assert_eq!(hub.session().package_fingerprint(), None);
    assert_eq!(posted_sets(&hub), Vec::<Vec<String>>::new());
}

#[test]
fn a_superseded_load_does_not_warn_about_failed_sets() {
    let (_dir, cache) = temp_cache();
    let (_runner, exec) = ScriptedRunner::start(|_| Ok(failure("error: boom")));
    let hub = Hub::with_context(exec);
    let stale = hub.session().generation();
    hub.session().begin_load(None, |_| false);

    load_sets(&hub, stale, &cache, None);

    assert_eq!(console_lines(&hub), Vec::<String>::new());
    assert_eq!(posted_sets(&hub), Vec::<Vec<String>>::new());
}

#[test]
fn a_set_without_a_target_gets_an_answer() {
    let hub = hub_with(None);
    request_package_set(&hub, "python3Packages".to_owned());

    let messages = hub.mail.packages.wait_take(Duration::from_secs(10));

    assert!(matches!(
        messages.as_slice(),
        [PackagesMsg::SetIndex {
            set: _,
            result: Err(Unanswered::NoTarget)
        }]
    ));
}
