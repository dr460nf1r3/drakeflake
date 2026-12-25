use drakeflake_state::{ManagedState, UNFREE_LIST};
use serde_json::json;

use super::managed;
use crate::staged::{
    Allowance, ChangeKey, EntryChange, Exception, PackageState, Place, StagedChanges,
};

fn place(text: &str) -> Place {
    text.parse().unwrap()
}

fn stage(changes: &mut StagedChanges, at: &str, attr: &str, change: EntryChange) {
    changes
        .stage_package_at(&place(at), attr, change, &with_users())
        .unwrap();
}

/// `git` of the system, `jq` of alice.
fn with_users() -> ManagedState {
    let mut state = managed();
    state
        .home_packages
        .insert("alice".into(), ["jq".into()].into());
    state
}

#[test]
fn a_place_is_read_back_from_its_text() {
    let read = |text: &str| {
        let place = place(text);
        (
            place.specialisation.map(String::from).unwrap_or_default(),
            place.owner.to_string(),
        )
    };

    let expected = |outer: &str, owner: &str| (outer.to_owned(), owner.to_owned());
    assert_eq!(read(""), expected("", ""));
    assert_eq!(read("gaming"), expected("gaming", ""));
    assert_eq!(read("home:alice"), expected("", "home:alice"));
    assert_eq!(read("home"), expected("home", ""), "a specialisation");
    assert_eq!(read("gaming/user:bob"), expected("gaming", "user:bob"));

    for text in ["root:alice", "home:", "2nd", "2nd/home:alice", "a/b"] {
        assert!(text.parse::<Place>().is_err(), "{text}");
    }
}

#[test]
fn each_place_has_its_own_state() {
    let managed = with_users();
    let mut changes = StagedChanges::default();
    stage(&mut changes, "home:alice", "pkgs.vim", EntryChange::Add);
    stage(&mut changes, "home:alice", "jq", EntryChange::Remove);
    stage(&mut changes, "user:bob", "vim", EntryChange::Add);

    let state = |at: &str, attr: &str| changes.package_state_at(&place(at), &attr.into(), &managed);

    assert_eq!(state("home:alice", "vim"), PackageState::Add);
    assert_eq!(state("home:alice", "jq"), PackageState::Remove);
    assert_eq!(state("user:bob", "vim"), PackageState::Add);
    assert_eq!(state("user:alice", "vim"), PackageState::Untouched);
    assert_eq!(state("", "git"), PackageState::Managed);

    let plan = changes.plan(&managed);
    assert_eq!(plan.home_packages["alice"], ["vim".into()].into());
    assert_eq!(plan.user_packages["bob"], ["vim".into()].into());
    assert_eq!(changes.len(), 3);
}

#[test]
fn a_user_without_a_package_leaves_the_file() {
    let managed = with_users();
    let mut changes = StagedChanges::default();
    stage(&mut changes, "home:alice", "jq", EntryChange::Remove);
    assert!(changes.plan(&managed).home_packages.is_empty());

    stage(&mut changes, "home:alice", "jq", EntryChange::Add);
    assert!(changes.is_empty(), "the file has it already");
}

#[test]
fn a_name_that_is_no_package_is_refused() {
    let mut changes = StagedChanges::default();
    let refused = changes.stage_package_at(
        &place("home:alice"),
        "not a package",
        EntryChange::Add,
        &with_users(),
    );

    assert!(refused.is_err());
    assert!(changes.is_empty());
}

#[test]
fn rows_are_unstaged_by_their_key() {
    let managed = with_users();
    let mut changes = StagedChanges::default();
    stage(&mut changes, "home:alice", "vim", EntryChange::Add);
    stage(&mut changes, "gaming/user:bob", "vim", EntryChange::Add);
    changes.stage_allowance(Allowance::Insecure("olm-3.2.16".to_owned()), &managed);

    for key in [
        "home-package:alice:vim",
        "specialisation:gaming:user-package:bob:vim",
        "allow:olm-3.2.16",
    ] {
        let parsed: ChangeKey = key.parse().unwrap();
        assert_eq!(parsed.to_string(), key);
        changes.unstage(&parsed);
    }

    changes.normalize(&managed);
    assert!(changes.is_empty(), "{changes:?}");
    "home-package:alice".parse::<ChangeKey>().unwrap_err();
}

#[test]
fn the_form_of_the_unfree_names_follows_nixpkgs() {
    let steam = |mergeable| Allowance::Unfree {
        pname: "steam".to_owned(),
        mergeable,
    };

    let mut changes = StagedChanges::default();
    changes.stage_allowance(steam(true), &managed());
    let written = changes.plan(&managed());
    assert!(written.allowed_unfree.contains(UNFREE_LIST));
    assert_eq!(changes.len(), 1, "the form is no row of its own");

    changes.stage_allowance(steam(false), &managed());
    assert!(
        !changes
            .plan(&managed())
            .allowed_unfree
            .contains(UNFREE_LIST)
    );

    let mut removal = StagedChanges::default();
    removal.stage_allowance_removal("steam", &written);
    assert!(removal.plan(&written).allowed_unfree.is_empty());
    assert_eq!(removal.len(), 1);
}

#[test]
fn a_new_form_of_the_unfree_names_alone_is_a_change_to_see() {
    let mut old = managed();
    old.allowed_unfree.insert("steam".to_owned());

    let mut changes = StagedChanges::default();
    changes.stage_allowance(
        Allowance::Unfree {
            pname: "steam".to_owned(),
            mergeable: true,
        },
        &old,
    );

    let rows: Vec<_> = changes.exceptions().collect();
    assert_eq!(
        rows,
        [(Exception::UnfreeList, UNFREE_LIST, EntryChange::Add)]
    );
    assert_eq!(changes.len(), 1);

    changes.unstage(&ChangeKey::Allow(UNFREE_LIST.to_owned()));
    assert!(changes.is_empty());
}

#[test]
fn staged_entries_survive_a_restart() {
    let mut changes = StagedChanges::default();
    stage(&mut changes, "home:alice", "vim", EntryChange::Add);
    changes.stage_allowance(Allowance::EveryUnfree, &with_users());

    let saved = serde_json::from_str(&changes.to_json()).unwrap();
    assert_eq!(StagedChanges::from(&saved), changes);

    let mut current = StagedChanges::default();
    stage(&mut current, "home:alice", "jq", EntryChange::Remove);
    current.merge(changes);
    current.normalize(&with_users());
    assert_eq!(current.len(), 3);

    let broken = json!({ "home_packages": { "alice": { "vim": "Take" } } });
    assert!(StagedChanges::from(&broken).is_empty());
}
