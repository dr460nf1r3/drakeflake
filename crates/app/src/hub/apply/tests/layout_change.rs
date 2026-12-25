use drakeflake_config::Nix;
use drakeflake_exec::Context;
use drakeflake_plan::FILE_NAME;

use super::*;
use crate::hub::history::list_history;
use crate::hub::test_support::{bool_state, has_own_state};

const SINGLE: LayoutMode = LayoutMode::Single;
const SPLIT: LayoutMode = LayoutMode::AreaModule;

/// A hub whose output is the folder `modules` of `flake`.
fn folder_hub(flake: &Path, mode: LayoutMode) -> Arc<Hub> {
    let hub = hub_with(Some(local_target(flake)));
    fs::create_dir_all(flake.join("modules")).unwrap();
    hub.session()
        .set_managed_setting(Some(format!("{}/", flake.join("modules").display())));
    set_mode(&hub, mode);
    hub
}

fn set_mode(hub: &Hub, mode: LayoutMode) {
    hub.set_layout(LayoutConfig {
        mode,
        ..LayoutConfig::default()
    });
}

fn settings() -> ManagedState {
    let mut state = bool_state(&[("services.alpha.enable", "true"), ("boot.beta", "true")]);
    state.packages.insert("hello".into());
    state
}

fn save(hub: &Arc<Hub>, state: &ManagedState) -> Outcome {
    Exclusive::detached(hub).save_and_rebuild(state, Mode::Save, |_, _| Outcome::Succeeded)
}

/// What the Changes page starts from.
fn loaded(hub: &Hub) -> ManagedState {
    let entry = hub.managed_file().unwrap();
    hub.session().load_managed(&entry).unwrap()
}

fn nix_files(flake: &Path) -> Vec<PathBuf> {
    let mut files = drakeflake_file::nix_files(&Context::system(), &flake.join("modules"));
    files.sort();
    files
}

#[test]
fn a_layout_change_carries_every_setting_over_and_keeps_a_backup() {
    if !has_own_state(concat!(
        module_path!(),
        "::a_layout_change_carries_every_setting_over_and_keeps_a_backup"
    )) {
        return;
    }

    for (before, after, old, new) in [
        (SINGLE, SPLIT, FILE_NAME, drakeflake_file::FOLDER_ENTRY),
        (SPLIT, SINGLE, drakeflake_file::FOLDER_ENTRY, FILE_NAME),
    ] {
        let flake = tempfile::tempdir().unwrap();
        let hub = folder_hub(flake.path(), before);
        assert_eq!(save(&hub, &settings()), Outcome::Succeeded);
        let old_entry = flake.path().join("modules").join(old);
        assert!(old_entry.is_file());

        set_mode(&hub, after);
        let entry = hub.managed_file().unwrap();
        assert_eq!(entry, flake.path().join("modules").join(new));
        assert_eq!(loaded(&hub), settings(), "nothing is shown as unmanaged");

        let mut plan = loaded(&hub);
        plan.packages.insert("vim".into());
        console_lines(&hub);
        assert_eq!(save(&hub, &plan), Outcome::Succeeded);

        assert_eq!(loaded(&hub), plan);
        assert!(
            !old_entry.exists(),
            "both entries would define everything twice"
        );

        let history = list_history(&entry, &plan);
        let [earlier] = history.as_slice() else {
            panic!("one earlier state: {history:?}");
        };

        assert_eq!(earlier.options, 2);
        assert_eq!(earlier.changes, ["\u{2212} package vim"]);

        let lines = console_lines(&hub);
        let saved = lines.iter().position(|line| line.starts_with("Saved "));
        let told = lines
            .iter()
            .position(|line| line.contains("Change your import to"));

        assert!(saved.is_some() && saved < told, "{lines:?}");
    }
}

#[test]
fn nothing_is_said_or_removed_when_the_write_fails() {
    if !has_own_state(concat!(
        module_path!(),
        "::nothing_is_said_or_removed_when_the_write_fails"
    )) {
        return;
    }

    let flake = tempfile::tempdir().unwrap();
    let hub = folder_hub(flake.path(), SINGLE);
    save(&hub, &settings());
    set_mode(&hub, SPLIT);
    console_lines(&hub);

    // A folder where a part belongs makes the write fail without asking for administrator rights.
    fs::create_dir_all(flake.path().join("modules/packages.nix")).unwrap();

    assert_eq!(save(&hub, &settings()), Outcome::Failed);
    assert!(flake.path().join("modules").join(FILE_NAME).is_file());
    let lines = console_lines(&hub);
    assert!(
        !lines.iter().any(|line| line.contains("Change your import")),
        "{lines:?}"
    );
}

#[test]
fn a_save_leaves_the_files_of_another_target_alone() {
    if !has_own_state(concat!(
        module_path!(),
        "::a_save_leaves_the_files_of_another_target_alone"
    )) {
        return;
    }

    let flake = tempfile::tempdir().unwrap();
    let beta = flake.path().join("modules").join(FILE_NAME);
    let alpha = folder_hub(flake.path(), SINGLE);
    save(&alpha, &settings());
    let before = nix_files(flake.path());

    set_mode(&alpha, SPLIT);
    alpha.session().set_saved_targets(vec![Nix {
        flake_path: flake.path().to_string_lossy().into_owned(),
        host: None,
        kind: None,
        managed_path: Some(beta.to_string_lossy().into_owned()),
    }]);

    assert_eq!(loaded(&alpha), ManagedState::default());
    assert_eq!(save(&alpha, &hello_state()), Outcome::Succeeded);
    assert_eq!(loaded(&alpha), hello_state());
    assert!(before.iter().all(|file| file.is_file()));
    assert_eq!(drakeflake_file::load_state(&beta).unwrap(), settings());
}

/// The part `packages.nix` lies beside the entry of alpha, where beta keeps its settings.
#[test]
fn a_part_never_replaces_the_entry_of_another_target() {
    let flake = tempfile::tempdir().unwrap();
    let hub = folder_hub(flake.path(), SPLIT);
    let beta = flake.path().join("modules/packages.nix");
    let text = settings().render().unwrap();
    fs::write(&beta, &text).unwrap();

    hub.session().set_saved_targets(vec![Nix {
        flake_path: flake.path().to_string_lossy().into_owned(),
        host: None,
        kind: None,
        managed_path: Some(beta.to_string_lossy().into_owned()),
    }]);

    assert_eq!(save(&hub, &hello_state()), Outcome::Failed);
    assert_eq!(fs::read_to_string(&beta).unwrap(), text);
}

/// A layout rule may call a part `drakeflake.nix`, which is no old entry.
#[test]
fn a_part_named_like_the_other_entry_is_kept_without_a_warning() {
    if !has_own_state(concat!(
        module_path!(),
        "::a_part_named_like_the_other_entry_is_kept_without_a_warning"
    )) {
        return;
    }

    let flake = tempfile::tempdir().unwrap();
    let hub = folder_hub(flake.path(), SPLIT);
    hub.set_layout(LayoutConfig {
        mode: SPLIT,
        rules: LayoutConfig::parse_rules("services = drakeflake.nix").unwrap(),
    });

    for state in [bool_state(&[("services.alpha.enable", "true")]), settings()] {
        assert_eq!(save(&hub, &state), Outcome::Succeeded);
        assert!(flake.path().join("modules").join(FILE_NAME).is_file());
    }

    let lines = console_lines(&hub);
    assert!(
        !lines.iter().any(|line| line.contains("old entry file")),
        "{lines:?}"
    );
}
