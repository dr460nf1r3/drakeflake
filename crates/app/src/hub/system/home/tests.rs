use drakeflake_flake::SystemKind;

use super::*;
use crate::hub::test_support::hub_with;

const REFUSES_WITHOUT_BACKUPS: &str = "#!/bin/sh
[ -n \"$HOME_MANAGER_BACKUP_EXT\" ] && exec touch \"${0%/*}/moved\"
echo \"Existing file '/home/alice/.bashrc' would be clobbered\"
exit 1
";

fn target() -> Target {
    Target {
        flake: "/flake".to_owned(),
        host: "alice@alpha.example".into(),
        kind: SystemKind::Home,
    }
}

#[test]
fn a_home_is_built_by_its_quoted_name() {
    assert_eq!(
        System::installable(&target()),
        "/flake#homeConfigurations.\"alice@alpha.example\".activationPackage"
    );

    let system = Target {
        host: "alpha".into(),
        kind: SystemKind::NixOs,
        ..target()
    };

    assert_eq!(System::installable(&system), "/flake#alpha");
}

#[test]
fn nh_always_gets_the_name() {
    let args = review_args(Path::new("/flake"), "alice@alpha");
    let expected = [
        "home",
        "switch",
        "/flake",
        "-c",
        "alice@alpha",
        "-S",
        "--ask",
    ];

    assert_eq!(args, expected.map(OsString::from));
}

#[test]
fn backups_are_only_made_when_asked_for() {
    let home = Path::new("/nix/store/x-home-manager-generation");

    assert_eq!(
        activation(home, Backups::Refuse),
        (arg(home.join("activate")), Vec::new())
    );
    assert_eq!(
        activation(home, Backups::Make),
        (
            arg("env"),
            vec![
                arg("HOME_MANAGER_BACKUP_EXT=backup"),
                arg(home.join("activate"))
            ]
        )
    );
}

#[test]
fn both_refusals_of_home_manager_are_read() {
    let read = |line: &str| HomeConflict::read(line);

    assert_eq!(
        read("\u{1b}[1;31mExisting file '/home/alice/.bash rc' would be clobbered\u{1b}[0m"),
        Some(HomeConflict::InTheWay("/home/alice/.bash rc".to_owned()))
    );
    assert_eq!(
        read(
            "Existing file '/home/alice/.bashrc.backup' would be clobbered by backing up '/home/alice/.bashrc'"
        ),
        Some(HomeConflict::BackupExists(
            "/home/alice/.bashrc.backup".to_owned()
        ))
    );
    assert_eq!(
        read("Existing file '/a' is in the way of '/b', will be moved to '/a.backup'"),
        None
    );
}

#[test]
fn a_link_in_the_way_is_told_from_a_file() {
    let home = tempfile::tempdir().unwrap();
    let link = home.path().join(".bashrc");
    std::os::unix::fs::symlink("dotfiles/bashrc", &link).unwrap();
    let refusal = format!("Existing file '{}' would be clobbered", link.display());

    assert_eq!(
        HomeConflict::read(&refusal),
        Some(HomeConflict::LinkInTheWay(link.display().to_string()))
    );
}

#[test]
fn only_a_home_of_this_user_is_tried_again() {
    let system = hub_with(Some(Target {
        kind: SystemKind::NixOs,
        ..target()
    }));

    retry_with_backups(&system).unwrap_err();
    let other = hub_with(Some(target()));
    other
        .session()
        .update(|state| state.home.place = crate::hub::HomePlace::Elsewhere);
    retry_with_backups(&other).unwrap_err();
}

fn script(dir: &Path, text: &str) {
    use std::os::unix::fs::PermissionsExt as _;

    let script = dir.join("activate");
    std::fs::write(&script, text).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
}

fn finished(hub: &Arc<Hub>) -> Vec<ConsoleMsg> {
    let deadline = std::time::Instant::now() + core::time::Duration::from_secs(20);
    while hub.is_busy() && std::time::Instant::now() < deadline {
        std::thread::sleep(core::time::Duration::from_millis(20));
    }

    hub.mail().console.take().into_iter().collect()
}

#[test]
fn an_older_generation_is_tried_again_and_not_the_flake() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().to_path_buf();
    script(&folder, REFUSES_WITHOUT_BACKUPS);
    let hub = hub_with(Some(target()));

    hub.spawn_exclusive(Operation::Generation, move |run| {
        activate_generation(run, &folder)
    })
    .unwrap();

    let found: Vec<_> = finished(&hub)
        .into_iter()
        .filter_map(|message| match message {
            ConsoleMsg::HomeConflict(conflict) => conflict,
            ConsoleMsg::Lines(_)
            | ConsoleMsg::Error(_)
            | ConsoleMsg::Screen {
                session: _,
                changes: _,
            }
            | ConsoleMsg::Prompt(_)
            | ConsoleMsg::Explain(_) => None,
        })
        .collect();

    assert_eq!(
        found,
        [HomeConflict::InTheWay("/home/alice/.bashrc".to_owned())]
    );
    assert!(!dir.path().join("moved").exists());

    retry_with_backups(&hub).unwrap();
    finished(&hub);
    assert!(dir.path().join("moved").exists());
}

#[test]
fn another_target_is_not_tried_again() {
    let hub = hub_with(Some(target()));
    retry_with_backups(&hub).unwrap_err();

    hub.session().set_home_attempt(Some(HomeAttempt {
        target: Target {
            host: "alice@beta.example".into(),
            ..target()
        },
        generation: None,
    }));
    retry_with_backups(&hub).unwrap_err();
}
