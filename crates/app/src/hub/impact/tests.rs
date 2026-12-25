use drakeflake_state::ManagedOption;

use super::*;
use crate::hub::test_support::{bool_state, hub_with, local_target};

fn expression(input: &str) -> ManagedState {
    let mut state = ManagedState::default();
    state.options.insert(
        "a.file".into(),
        ManagedOption {
            mode: InputMode::Expression,
            ..ManagedOption::typed("path", input)
        },
    );
    state
}

#[test]
fn a_path_next_to_the_settings_needs_the_flake() {
    assert!(saves_first(&expression("./secrets.yaml")));
    assert!(saves_first(&expression("[ ../a.conf ]")));
    assert!(!saves_first(&expression("pkgs.hello")));
    assert!(!saves_first(&bool_state(&[("a.enable", "true")])));

    let mut outer = ManagedState::default();
    outer
        .specialisations
        .insert("quiet".parse().unwrap(), expression("./secrets.yaml"));
    assert!(saves_first(&outer));

    let mut hardware = ManagedState::default();
    hardware.modules.insert("common/cpu/amd".parse().unwrap());
    assert!(saves_first(&hardware));
}

#[test]
fn only_options_that_differ_are_evaluated() {
    let saved = bool_state(&[("a", "true"), ("b", "true"), ("c", "true")]);
    let plan = bool_state(&[("b", "true"), ("c", "false"), ("d", "true")]);

    let names = changed_options(&saved, &plan);
    let names: Vec<&str> = names.iter().map(OptionName::as_str).collect();

    assert_eq!(names, ["a", "c", "d"]);
}

#[test]
fn a_folder_with_a_default_file_can_be_imported_by_its_own_name() {
    let paths = |entry| module_paths(Path::new(entry));

    assert_eq!(
        paths("hosts/drakeflake.nix"),
        [Path::new("hosts/drakeflake.nix")]
    );
    assert_eq!(
        paths("hosts/drakeflake/default.nix"),
        [
            Path::new("hosts/drakeflake/default.nix"),
            Path::new("hosts/drakeflake")
        ]
    );
}

#[test]
fn a_download_that_fills_the_store_is_stopped() {
    let answer = |unpacked: &str| {
        format!("these 2 paths will be fetched (1.0 MiB download, {unpacked} unpacked):\n")
    };

    let space = missing_space(&answer("900000.0 TiB")).unwrap();
    assert!(space.need > space.free);
    assert_eq!(missing_space(&answer("1.0 KiB")), None);
    assert_eq!(missing_space(""), None);
}

#[test]
fn a_changed_file_of_the_user_is_never_replaced() {
    let flake = tempfile::tempdir().unwrap();
    let target = local_target(flake.path());
    let hub = hub_with(Some(target.clone()));
    let entry = hub.managed_file().unwrap();
    std::fs::create_dir_all(entry.parent().unwrap()).unwrap();
    std::fs::write(&entry, "{ networking.hostName = \"alpha\"; }\n").unwrap();

    let ending = Exclusive::detached(&hub).check_impact(&target, flake.path(), &bool_state(&[]));

    assert!(matches!(ending, Ending::Stopped(Outcome::Failed)));
    assert!(hub.mail().changes.take().is_empty());
}
