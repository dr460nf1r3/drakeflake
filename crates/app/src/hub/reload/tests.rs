mod sources;

use drakeflake_evaluate::cache::Wait;
use drakeflake_exec::CancelToken;
use drakeflake_exec::testing::{ScriptedRunner, success};
use drakeflake_file::{ModuleKind, PACKAGES_PATH};
use drakeflake_flake::Target;
use drakeflake_store::ValueSnapshot;

use super::super::test_support::local_target;
use super::names::HOME_USERS;
use super::*;
use crate::hub::LoadGeneration;
use crate::hub::test_support::{complete_cache, fresh};

fn state(options: &[(&str, &str)], packages: &[&str]) -> ManagedState {
    let options: serde_json::Map<_, _> = options
        .iter()
        .map(|(name, input)| {
            (
                (*name).to_owned(),
                serde_json::json!({ "type": "boolean", "input": input }),
            )
        })
        .collect();

    serde_json::from_value(serde_json::json!({ "options": options, "packages": packages })).unwrap()
}

fn names(list: &[&str]) -> BTreeSet<OptionName> {
    list.iter().map(|name| OptionName::from(*name)).collect()
}

fn changed_options(
    previous: &ManagedState,
    applied: &ManagedState,
    layout: Layout,
) -> BTreeSet<OptionName> {
    super::changed_options(previous, applied, layout, ModuleKind::System)
}

#[test]
fn only_changed_options_are_re_evaluated() {
    let before = state(
        &[("a.keep", "true"), ("a.change", "true"), ("a.drop", "1")],
        &["git"],
    );

    let after = state(
        &[("a.keep", "true"), ("a.change", "false"), ("a.new", "2")],
        &["git"],
    );

    assert_eq!(
        changed_options(&before, &after, Layout::Same),
        names(&["a.change", "a.drop", "a.new"])
    );
    assert_eq!(
        changed_options(&after, &after, Layout::Same),
        BTreeSet::default()
    );
}

#[test]
fn package_and_layout_changes() {
    let before = state(&[("a.keep", "true")], &["git"]);
    let after = state(&[("a.keep", "true")], &["git", "vim"]);

    assert_eq!(
        changed_options(&before, &after, Layout::Same),
        names(&[PACKAGES_PATH])
    );

    assert_eq!(
        changed_options(&before, &before, Layout::Moved),
        names(&["a.keep", PACKAGES_PATH])
    );
    assert_eq!(
        changed_options(&state(&[], &[]), &state(&[], &[]), Layout::Moved),
        BTreeSet::default()
    );
}

#[test]
fn home_manager_names_are_grouped_by_user() {
    let (system, homes) = split_names(names(&[
        "home-manager.users.alice.programs.git.enable",
        "home-manager.users.\"b.o\".home.stateVersion",
        "services.openssh.enable",
    ]));

    assert_eq!(
        system,
        vec![
            OptionName::from("services.openssh.enable"),
            OptionName::from(HOME_USERS)
        ]
    );
    assert_eq!(
        homes.get("alice").cloned(),
        Some(vec![OptionName::from(
            "home-manager.users.alice.programs.git.enable"
        )])
    );
    assert!(homes.contains_key("b.o"));

    let (only_system, no_homes) = split_names(names(&["networking.hostName"]));
    assert_eq!(only_system, vec![OptionName::from("networking.hostName")]);
    assert_eq!(no_homes, BTreeMap::default());
}

fn temp_cache() -> (tempfile::TempDir, Cache) {
    let dir = tempfile::tempdir().unwrap();
    let cache = Cache::at(dir.path().to_path_buf());

    (dir, cache)
}

#[test]
fn home_manager_users_is_listed_once() {
    let (system, homes) = split_names(names(&[
        HOME_USERS,
        "home-manager.users.alice.home.stateVersion",
    ]));

    assert_eq!(system, vec![OptionName::from(HOME_USERS)]);
    assert_eq!(homes.len(), 1);
}

#[test]
fn unselected_users_cached_home_values_are_dropped() {
    let (_dir, cache) = temp_cache();
    let trees = ["alice", "bob"].map(|name| OptionSource::HomeManager(name.into()));

    for tree in &trees {
        assert!(cache.store_values::<ValueSnapshot>(tree, &fresh("{}")));
    }

    let hub = Hub::default();

    let homes: BTreeMap<UserName, Vec<OptionName>> = [
        (
            UserName::from("alice"),
            vec![OptionName::from("home-manager.users.alice.a")],
        ),
        (
            UserName::from("bob"),
            vec![OptionName::from("home-manager.users.bob.b")],
        ),
    ]
    .into();

    assert!(
        Loader::new(
            hub.services(),
            &hub.nix(),
            LoadGeneration::default(),
            &Target::default()
        )
        .refresh_home_selected(&cache, &homes)
    );
    assert!(trees.iter().all(|tree| cache.values(tree).is_none()));
}

#[test]
fn values_of_a_user_who_was_left_during_the_evaluation_are_not_shown() {
    let (dir, cache) = temp_cache();
    let alice = UserName::from("alice");
    let tree = OptionSource::HomeManager(alice.clone());
    assert!(cache.store_values::<ValueSnapshot>(&tree, &fresh("{}")));

    let chosen: Arc<std::sync::OnceLock<Arc<Hub>>> = Arc::default();
    let switching = Arc::clone(&chosen);
    let (_runner, exec) = ScriptedRunner::start(move |_| {
        if let Some(hub) = switching.get() {
            hub.session().choose_home_user("bob".into());
        }

        Ok(success("{}"))
    });

    let hub = Arc::new(Hub::with_context(exec));
    hub.session().choose_home_user(alice.clone());
    assert!(chosen.set(Arc::clone(&hub)).is_ok());

    let homes = [(alice, vec![OptionName::from("home-manager.users.alice.a")])].into();
    let target = local_target(dir.path());

    assert!(
        Loader::new(
            hub.services(),
            &hub.nix(),
            LoadGeneration::default(),
            &target
        )
        .refresh_home_selected(&cache, &homes)
    );
    assert_eq!(hub.session().home_user(), Some("bob".into()));
    assert_eq!(hub.mail.home.take().len(), 0);
}

#[test]
fn only_a_home_manager_change_drops_the_cached_user_list() {
    let (dir, cache) = temp_cache();
    let (_runner, exec) = ScriptedRunner::start(|_| Ok(success("[]")));
    let hub = Hub::with_context(exec);
    let nix = hub.nix();
    let target = local_target(dir.path());
    let loader = Loader::new(hub.services(), &nix, LoadGeneration::default(), &target);
    assert!(cache.store_home_users(&[]));

    loader.reload_changed(&cache, names(&["services.openssh.enable"]));
    assert!(cache.home_users().is_some());

    loader.reload_changed(&cache, names(&["home-manager.users.alice.a"]));
    assert!(cache.home_users().is_none());
}

#[test]
fn a_write_without_a_changed_option_evaluates_nothing() {
    let (dir, cache) = temp_cache();
    let (runner, exec) = ScriptedRunner::start(|_| Ok(success("[]")));
    let hub = Hub::with_context(exec);
    let nix = hub.nix();
    let target = local_target(dir.path());
    let loader = Loader::new(hub.services(), &nix, LoadGeneration::default(), &target);

    assert!(loader.reload_changed(&cache, names(&[])));
    assert!(runner.calls().is_empty());
}

#[test]
fn an_older_reload_posts_nothing_once_a_newer_one_began() {
    let hub = Hub::default();
    let nix = hub.nix();
    let target = Target::default();
    let older = hub.evaluation().begin_reload(CancelToken::new());
    let loader = Loader::new(hub.services(), &nix, hub.session().generation(), &target)
        .for_reload(hub.evaluation(), older);

    assert!(loader.post(|mail| mail.post_options(OptionsMsg::Reset)));
    hub.evaluation().begin_reload(CancelToken::new());

    assert!(!loader.is_current());
    assert!(!loader.post(|mail| mail.post_options(OptionsMsg::Reset)));
    assert_eq!(hub.mail.options.take().len(), 1);
}

#[test]
fn a_reload_merges_only_into_the_values_checked_before_the_write() {
    let (_dir, cache) = temp_cache();
    complete_cache(&cache);
    cache.begin_refresh(Wait::No).unwrap().commit("x").unwrap();

    let checked = BeforeWrite {
        fingerprint: "x".to_owned(),
        state: state(&[("a.b", "1")], &[]),
    };

    let replaced = BeforeWrite {
        fingerprint: "y".to_owned(),
        ..checked.clone()
    };

    let refresh = cache.begin_refresh(Wait::No).unwrap();

    assert_eq!(
        merge_base(Some(checked.clone()), Some(&refresh)),
        Some(checked.state.clone())
    );
    assert_eq!(
        merge_base(Some(replaced), Some(&refresh)),
        None,
        "another evaluation replaced the values after the check"
    );
    assert_eq!(
        merge_base(Some(checked), None),
        None,
        "the cache is not locked"
    );
    assert_eq!(merge_base(None, Some(&refresh)), None);
}

#[test]
fn packages_of_users_and_exceptions_change_their_options() {
    let before = state(&[], &[]);
    let after: ManagedState = serde_json::from_value(serde_json::json!({
        "home_packages": {"alice": ["jq"]},
        "user_packages": {"bob.b": ["jq"]},
        "allowed_unfree": ["steam"],
    }))
    .unwrap();

    let expected = names(&[
        "home-manager.users.alice.home.packages",
        "nixpkgs.config",
        "users.users.\"bob.b\".packages",
    ]);

    assert_eq!(changed_options(&before, &after, Layout::Same), expected);
    assert_eq!(changed_options(&after, &after, Layout::Moved), expected);
    assert_eq!(changed_options(&after, &after, Layout::Same), names(&[]));
}

#[test]
fn a_module_of_an_input_can_change_any_option() {
    let state = ManagedState {
        flake_modules: ["sops-nix:nixosModules:sops".parse().unwrap()].into(),
        ..ManagedState::default()
    };

    assert!(!same_modules(&ManagedState::default(), &state));
    assert!(same_modules(&state, &state));
}
