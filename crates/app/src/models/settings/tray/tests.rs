use std::path::PathBuf;

use drakeflake_config::{Enabled, Interval, OutOfRange, Report, Tray};

use super::{Autostart, TrayEdit, TrayError, autostart_file_in, edit_tray, set_autostart};

#[test]
#[cfg(target_os = "linux")]
fn the_autostart_entry_goes_to_the_xdg_config_folder() {
    let home = Some(PathBuf::from("/home/me"));

    assert_eq!(
        autostart_file_in(home.clone(), Some(PathBuf::from("/cfg"))),
        Some(PathBuf::from("/cfg/autostart/drakeflake-tray.desktop"))
    );
    assert_eq!(autostart_file_in(home, None), None);
}

#[test]
#[cfg(target_os = "macos")]
fn the_launch_agent_goes_to_the_library_folder() {
    let home = Some(PathBuf::from("/Users/me"));

    assert_eq!(
        autostart_file_in(home, Some(PathBuf::from("/cfg"))),
        Some(PathBuf::from(
            "/Users/me/Library/LaunchAgents/org.dr460nf1r3.drakeflake.tray.plist"
        ))
    );
    assert_eq!(autostart_file_in(None, Some(PathBuf::from("/cfg"))), None);
}

#[test]
fn autostart_is_written_and_removed() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("autostart/drakeflake-tray.desktop");

    set_autostart(&file, Autostart::On).unwrap();
    let entry = std::fs::read_to_string(&file).unwrap();
    assert!(entry.contains("drakeflake-tray"), "{entry}");

    set_autostart(&file, Autostart::Off).unwrap();
    assert!(!file.exists());

    set_autostart(&file, Autostart::Off).unwrap();
}

#[test]
fn autostart_failures_name_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let blocker = dir.path().join("autostart");
    std::fs::write(&blocker, "a file, not a folder").unwrap();
    let file = blocker.join("drakeflake-tray.desktop");

    let error = set_autostart(&file, Autostart::On).unwrap_err();

    assert!(
        matches!(&error, TrayError::Autostart { file: named, error: _ } if *named == file),
        "{error}"
    );
}

#[test]
fn only_a_real_change_is_saved() {
    let current = Tray::default();
    let on = current.updates;

    assert_eq!(
        edit_tray(current, |tray| {
            tray.set_report(Report::Updates, Enabled::from(on));
            Ok(())
        }),
        TrayEdit::Unchanged
    );
    assert_eq!(
        edit_tray(current, |tray| tray.set_interval(Interval::CheckHours, 0)),
        TrayEdit::Refused(OutOfRange {
            interval: Interval::CheckHours,
            value: 0,
        })
    );

    let flipped = edit_tray(current, |tray| {
        tray.set_report(Report::Updates, Enabled::from(!on));
        Ok(())
    });

    assert!(matches!(flipped, TrayEdit::Changed(tray) if tray.updates != on));
}
