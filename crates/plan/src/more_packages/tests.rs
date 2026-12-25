use drakeflake_render::PackageAttr;

use crate::{EVERY_UNFREE, ManagedState, UNFREE_LIST};

fn parsed(state: &str) -> ManagedState {
    serde_json::from_str(state).unwrap()
}

#[test]
fn a_state_line_of_an_older_version_stays_as_it_was() {
    let line = r#"{"options":{},"packages":["git"]}"#;
    let state = parsed(line);

    assert_eq!(state.len(), 1);
    assert_eq!(serde_json::to_string(&state).unwrap(), line);
}

#[test]
fn packages_of_users_and_exceptions_count() {
    let state = parsed(
        r#"{
            "packages": ["git"],
            "home_packages": {"alice": ["vim", "jq"]},
            "user_packages": {"bob": ["vim"]},
            "allowed_unfree": ["*", "allowUnfreePackages", "steam"],
            "permitted_insecure": ["olm-3.2.16"],
            "specialisations": {"gaming": {"home_packages": {"alice": ["mangohud"]}}}
        }"#,
    );

    assert_eq!((state.package_count(), state.allowance_count()), (5, 3));
    assert_eq!(state.len(), 8);

    let names: Vec<&str> = state.every_package().map(PackageAttr::as_str).collect();
    assert_eq!(names, ["git", "jq", "vim", "vim", "mangohud"]);
}

#[test]
fn the_entries_that_are_no_names_are_told_apart() {
    let mut state = ManagedState::default();
    state.allowed_unfree.insert(UNFREE_LIST.to_owned());
    assert!(state.is_empty());

    state.allowed_unfree.insert(EVERY_UNFREE.to_owned());
    state.allowed_unfree.insert("steam".to_owned());
    assert!(state.allows_every_unfree());
    assert_eq!(state.unfree_names().collect::<Vec<_>>(), ["steam"]);
}
