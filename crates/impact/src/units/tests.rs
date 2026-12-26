use drakeflake_exec::testing::{ScriptedRunner, failure, success};

use super::*;
use crate::tests::write;

fn system(units: &[(&str, &str)]) -> tempfile::TempDir {
    let system = tempfile::tempdir().unwrap();
    let files: Vec<(String, &str)> = units
        .iter()
        .map(|(name, text)| (format!("{UNITS}/{name}"), *text))
        .collect();

    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(name, text)| (name.as_str(), *text))
        .collect();

    write(system.path(), &files);
    system
}

fn changed(before: &[(&str, &str)], after: &[(&str, &str)]) -> UnitChanges {
    changes(system(before).path(), system(after).path(), None)
}

fn names(units: &[UnitName]) -> Vec<&str> {
    units.iter().map(UnitName::as_str).collect()
}

#[test]
fn a_changed_unit_follows_its_own_marks() {
    let marks = [
        ("nginx.service", ""),
        ("firewall.service", "X-ReloadIfChanged=true"),
        ("display-manager.service", "X-RestartIfChanged=false"),
        ("dbus.service", "RefuseManualStop=yes"),
        ("rescue.service", "X-OnlyManualStart=true"),
        ("nix-gc.service", "Type=oneshot"),
        ("setup.service", "Type=oneshot\nRemainAfterExit=yes"),
    ];

    let text = |version: &str| {
        marks.map(|(name, mark)| (name, format!("[Service]\n{mark}\nExecStart={version}\n")))
    };

    let (old, new) = (text("1"), text("2"));

    let found = changed(
        &old.each_ref().map(|(name, unit)| (*name, unit.as_str())),
        &new.each_ref().map(|(name, unit)| (*name, unit.as_str())),
    );

    assert_eq!(names(&found.restart), ["nginx.service", "setup.service"]);
    assert_eq!(names(&found.reload), ["firewall.service"]);
    assert_eq!(
        names(&found.kept),
        ["dbus.service", "display-manager.service", "rescue.service"]
    );
    assert!(found.stop.is_empty() && found.start.is_empty());
}

#[test]
fn a_unit_that_does_not_run_is_left_alone() {
    let unit = |text| [("web.service", text), ("rescue.service", text)];
    let gone = [("old.service", "[Service]\n"), ("off.timer", "[Timer]\n")];
    let before = system(&[unit("[Service]\n").as_slice(), &gone].concat());
    let after = system(&unit("[Service]\nNice=1\n"));

    let (runner, exec) = ScriptedRunner::answering(vec![
        Ok(success(
            r#"[{"unit":"web.service","active":"active","sub":"running","description":"Web"},
                {"unit":"old.service","active":"activating","sub":"start","description":"Old"}]"#,
        )),
        Ok(failure("System has not been booted with systemd")),
    ]);

    let found = changes(before.path(), after.path(), active(&exec).as_ref());
    assert_eq!(names(&found.restart), ["web.service"]);
    assert_eq!(names(&found.stop), ["old.service"]);
    assert_eq!(runner.calls()[0].program, "systemctl");

    let estimate = changes(before.path(), after.path(), active(&exec).as_ref());
    assert_eq!(names(&estimate.restart), ["rescue.service", "web.service"]);
}

#[test]
fn a_new_unit_starts_when_something_wants_it_and_a_missing_or_masked_one_stops() {
    let found = changed(
        &[
            ("old.service", "[Service]\n"),
            ("masked.timer", "[Timer]\n"),
            ("getty@.service", "[Service]\n"),
        ],
        &[
            ("masked.timer", ""),
            ("cups.socket", "[Socket]\n"),
            ("by-hand.service", "[Service]\n"),
            ("sockets.target.wants/cups.socket", "[Socket]\n"),
        ],
    );

    assert_eq!(names(&found.start), ["cups.socket"]);
    assert_eq!(names(&found.stop), ["masked.timer", "old.service"]);
}

#[test]
fn a_drop_in_changes_its_unit() {
    let unit = ("web.service", "[Service]\n");
    let found = changed(
        &[
            unit,
            ("web.service.d/overrides.conf", "[Service]\nNice=1\n"),
        ],
        &[
            unit,
            ("web.service.d/overrides.conf", "[Service]\nNice=2\n"),
        ],
    );

    assert_eq!(names(&found.restart), ["web.service"]);
}
