mod imported;
mod layout_change;

use drakeflake_config::{LayoutConfig, LayoutMode};
use drakeflake_plan::HEADER;

use super::super::test_support::{console_lines, hub_with, local_target};
use super::*;

fn single_file_hub(flake: &Path) -> Arc<Hub> {
    let hub = hub_with(Some(local_target(flake)));
    hub.set_layout(LayoutConfig {
        mode: LayoutMode::Single,
        ..LayoutConfig::default()
    });
    hub
}

fn hello_state() -> ManagedState {
    let mut state = ManagedState::default();
    state.packages.insert("hello".into());
    state
}

#[test]
fn nothing_renders_without_a_system() {
    assert!(matches!(
        hub_with(None).render_plan(&ManagedState::default()),
        Err(RenderError::File(HubError::NoTarget))
    ));
}

#[test]
fn unchanged_files_are_neither_backed_up_nor_written() {
    let flake = tempfile::tempdir().unwrap();
    let hub = single_file_hub(flake.path());
    let state = hello_state();

    let (path, rendered) = hub.render_plan(&state).unwrap();
    for (file, text) in drakeflake_file::write_plan(&path, rendered.clone(), None, None)
        .unwrap()
        .write
    {
        fs::write(file, text).unwrap();
    }

    let run = Exclusive::detached(&hub);
    run.save_plan(&path, rendered).unwrap();
    assert!(
        run.backup_for_test().is_none(),
        "an unchanged file was backed up"
    );
    assert_eq!(
        console_lines(&hub),
        vec![format!("{} is already up to date.", path.display())]
    );
}

#[test]
fn unusable_backups_are_not_restored() {
    let dir = tempfile::tempdir().unwrap();
    let write = |name: &str, text: &str| {
        let path = dir.path().join(name);
        fs::write(&path, text).unwrap();
        path
    };

    let cases = [
        (dir.path().join("absent.bak"), "Cannot read"),
        (write("plain.bak", "{ }\n"), "holds no settings"),
        (
            write(
                "corrupt.bak",
                &format!("{HEADER}# drakeflake-state: {{oops\n{{ }}\n"),
            ),
            "corrupt state line",
        ),
        (
            write("valid.bak", &ManagedState::default().render().unwrap()),
            "No system is selected yet",
        ),
    ];

    for (backup, error) in cases {
        let hub = hub_with(None);
        assert_eq!(
            Exclusive::detached(&hub).run_restore(&backup),
            Outcome::Failed,
            "{}",
            backup.display()
        );
        let lines = console_lines(&hub);
        assert!(
            lines.iter().any(|line| line.contains(error)),
            "{}: {lines:?}",
            backup.display()
        );
        assert_eq!(hub.mail.changes.take().len(), 0, "a failed restore reloads");
    }
}

#[test]
fn a_restore_is_saved_like_any_other_save() {
    let flake = tempfile::tempdir().unwrap();
    let hub = single_file_hub(flake.path());
    let state = hello_state();
    let backup = flake.path().join("old.bak");
    fs::write(&backup, state.render().unwrap()).unwrap();

    assert_eq!(
        Exclusive::detached(&hub).run_restore(&backup),
        Outcome::Succeeded
    );

    let (path, _) = hub.render_plan(&state).unwrap();
    assert_eq!(drakeflake_file::load_state(&path).unwrap(), state);
    assert!(
        hub.mail
            .changes
            .take()
            .iter()
            .any(|message| matches!(message, ChangesMsg::Saved(saved) if *saved == state)),
        "the Changes page learns the restored settings"
    );
}
