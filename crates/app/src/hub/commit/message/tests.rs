use std::collections::BTreeMap;

use drakeflake_flake::lock::LockedInput;

use super::*;
use crate::hub::test_support::{bool_option, bool_state};

fn locked(name: &str, rev: &str) -> LockedInput {
    LockedInput {
        name: name.to_owned(),
        rev: Some(rev.to_owned()),
        ..LockedInput::default()
    }
}

/// The messages of a NixOS system, which most tests are about.
fn commit_body(
    previous: Option<&ManagedState>,
    plan: &ManagedState,
    old_lock: Option<&[LockedInput]>,
    new_lock: Option<&[LockedInput]>,
) -> String {
    super::commit_body(previous, plan, old_lock, new_lock, ModuleKind::System)
}

#[test]
fn added_removed_and_changed_options_become_bullets() {
    let before = bool_state(&[("a.kept", "true"), ("a.gone", "true"), ("a.flip", "true")]);
    let after = bool_state(&[("a.kept", "true"), ("a.flip", "false"), ("a.new", "true")]);

    let body = commit_body(Some(&before), &after, Some(&[]), Some(&[]));

    assert_eq!(COMMIT_SUBJECT, "drakeflake: update config");
    assert_eq!(body, "- a.flip changed\n- a.gone removed\n- a.new added");
}

#[test]
fn bullets_name_their_specialisation() {
    let with = |inner: ManagedState| ManagedState {
        specialisations: [("gaming".parse().unwrap(), inner)].into(),
        ..bool_state(&[("a.kept", "true")])
    };

    let mut after = bool_state(&[("a.kept", "false"), ("z.last", "true")]);
    after.packages.insert("hello".into());
    after.options.insert("a.new".into(), bool_option("true"));

    let body = commit_body(
        Some(&with(bool_state(&[("a.kept", "true")]))),
        &ManagedState {
            options: bool_state(&[("z.last", "true")]).options,
            ..with(after)
        },
        None,
        None,
    );

    assert_eq!(
        body,
        "- a.kept removed\n\
         - z.last added\n\
         - specialisation gaming: a.kept changed\n\
         - specialisation gaming: a.new added\n\
         - specialisation gaming: environment.systemPackages added\n\
         - specialisation gaming: z.last added"
    );
}

#[test]
fn unknown_previous_settings_claim_nothing() {
    let body = commit_body(
        None,
        &bool_state(&[("a.new", "true")]),
        Some(&[]),
        Some(&[]),
    );

    assert!(body.is_empty(), "{body}");
}

#[test]
fn package_changes_name_the_package_list() {
    let mut before = bool_state(&[("a.kept", "true")]);
    let mut after = before.clone();
    after.packages.insert("hello".into());

    let body = commit_body(Some(&before), &after, Some(&[]), Some(&[]));

    assert_eq!(body, "- environment.systemPackages added");
    before.packages.insert("hello".into());
    after.packages.clear();

    let removed = commit_body(Some(&before), &after, Some(&[]), Some(&[]));

    assert_eq!(removed, "- environment.systemPackages removed");
}

#[test]
fn packages_of_users_and_exceptions_become_bullets() {
    let after: ManagedState = serde_json::from_value(serde_json::json!({
        "home_packages": {"alice": ["jq"]},
        "allowed_unfree": ["allowUnfreePackages", "steam"],
        "permitted_insecure": ["olm-3.2.16"],
    }))
    .unwrap();

    assert_eq!(
        commit_body(Some(&bool_state(&[])), &after, None, None),
        "- exception for the insecure package olm-3.2.16 added\n\
         - exception for the unfree package steam added\n\
         - package jq for alice added"
    );
}

#[test]
fn re_pinned_inputs_show_old_and_new_revisions() {
    let old = vec![locked("nixpkgs", "aaaaaaaabbbb"), locked("home", "cccc")];
    let new = vec![locked("nixpkgs", "ddddddddeeee"), locked("home", "cccc")];

    let body = commit_body(
        Some(&bool_state(&[])),
        &bool_state(&[]),
        Some(&old),
        Some(&new),
    );

    assert_eq!(body, "- nixpkgs: aaaaaaa -> ddddddd");
}

#[test]
fn added_and_removed_inputs_become_bullets() {
    let old = vec![locked("gone", "aaaa")];
    let new = vec![locked("gone", "aaaa"), locked("fresh", "bbbb")];

    let body = commit_body(
        Some(&bool_state(&[])),
        &bool_state(&[]),
        Some(&old),
        Some(&new),
    );

    assert_eq!(body, "- fresh added");
}

#[test]
fn unknown_committed_lock_claims_nothing() {
    let body = commit_body(
        Some(&bool_state(&[])),
        &bool_state(&[]),
        None,
        Some(&[locked("nixpkgs", "aaaa")]),
    );

    assert!(body.is_empty(), "{body}");
}

#[test]
fn unreadable_worktree_lock_claims_no_removed_inputs() {
    let old = vec![locked("nixpkgs", "aaaa"), locked("home", "bbbb")];

    let body = commit_body(Some(&bool_state(&[])), &bool_state(&[]), Some(&old), None);

    assert!(body.is_empty(), "{body}");
}

#[test]
fn long_lists_are_cut_off_with_a_count() {
    let before = ManagedState::default();
    let after = ManagedState {
        options: (0_i32..25_i32)
            .map(|n| {
                (
                    OptionName::from(format!("a.opt{n:02}")),
                    bool_option("true"),
                )
            })
            .collect::<BTreeMap<_, _>>(),
        ..ManagedState::default()
    };

    let body = commit_body(Some(&before), &after, Some(&[]), Some(&[]));

    assert_eq!(body.lines().count(), 21);
    assert!(body.ends_with("- … and 5 more changes"), "{body}");
}

#[test]
fn a_package_from_another_source_is_named_with_it() {
    let state = |rev: &str| -> ManagedState {
        let hash = "sha256-xjuiIqhOLyxfK163UxnnctDbedzKKRkDQzD9FY74Fig=";

        serde_json::from_value(serde_json::json!({
            "pinned": {"jq": {"from": "pull:7"}},
            "sources": {"pull:7": {"rev": rev.repeat(40), "hash": hash, "date": 1_i32}},
        }))
        .unwrap()
    };

    let body = |before: &ManagedState, after: &ManagedState| {
        commit_body(Some(before), after, Some(&[]), Some(&[]))
    };

    assert_eq!(
        body(&ManagedState::default(), &state("1")),
        "- package jq from nixpkgs #7 added"
    );
    assert_eq!(
        body(&state("1"), &state("2")),
        "- nixpkgs #7: 1111111 -> 2222222"
    );
}

#[test]
fn the_packages_of_a_home_are_named_after_its_option() {
    let mut after = ManagedState::default();
    after.packages.insert("hello".into());

    let body = super::commit_body(
        Some(&ManagedState::default()),
        &after,
        None,
        None,
        ModuleKind::Home,
    );

    assert_eq!(body, "- home.packages added");
}
