use drakeflake_file::PACKAGES_PATH;
use drakeflake_state::Customisation;

use super::*;

#[test]
fn a_new_revision_changes_the_packages_and_a_module_changes_everything() {
    let with = |rev: &str, module: bool| -> ManagedState {
        let hash = "sha256-xjuiIqhOLyxfK163UxnnctDbedzKKRkDQzD9FY74Fig=";
        let pin = serde_json::json!({"rev": rev.repeat(40), "hash": hash, "date": 1_i32});

        serde_json::from_value(if module {
            serde_json::json!({"modules": ["a/b"], "sources": {"hardware": pin}})
        } else {
            serde_json::json!({"pinned": {"jq": {"from": "pull:7"}}, "sources": {"pull:7": pin}})
        })
        .unwrap()
    };

    assert_eq!(
        changed_options(&with("1", false), &with("2", false), Layout::Same),
        names(&[PACKAGES_PATH])
    );
    assert!(same_modules(&with("1", false), &with("2", false)));
    assert!(!same_modules(&with("1", true), &with("2", true)));
}

#[test]
fn a_home_reads_its_own_packages_again() {
    assert_eq!(
        crate::hub::reload::changed_options(
            &state(&[], &[]),
            &state(&[], &["git"]),
            Layout::Same,
            ModuleKind::Home
        ),
        names(&["home.packages"])
    );
}

#[test]
fn a_customised_package_changes_the_list_and_an_overlay_changes_everything() {
    let with = |scope: &str| -> ManagedState {
        let custom = serde_json::json!({"scope": scope, "skip_tests": true});
        serde_json::from_value(serde_json::json!({"customised": {"jq": custom}})).unwrap()
    };

    let plain = ManagedState::default();

    assert_eq!(
        changed_options(&plain, &with("package"), Layout::Same),
        names(&[PACKAGES_PATH])
    );
    assert!(same_overlays(&plain, &with("package")));
    assert!(!same_overlays(&plain, &with("overlay")));
}

#[test]
fn customising_a_package_changes_the_list_of_a_user_that_has_it() {
    let plain = ManagedState {
        home_packages: [
            ("alice".into(), ["git".into()].into()),
            ("bob".into(), ["vim".into()].into()),
        ]
        .into(),
        ..ManagedState::default()
    };

    let mut customised = plain.clone();

    customised.customised.insert(
        "git".into(),
        Customisation {
            skip_tests: true,
            ..Customisation::default()
        },
    );

    assert_eq!(
        changed_options(&plain, &customised, Layout::Same),
        names(&[PACKAGES_PATH, "home-manager.users.alice.home.packages"])
    );
}
