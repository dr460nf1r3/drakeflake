use std::os::unix::fs::symlink;

use super::*;

#[test]
fn the_specialisations_of_the_running_system_are_listed() {
    let dir = tempfile::tempdir().unwrap();
    let at = |name: &str| dir.path().join(name);

    for folder in [
        "plain",
        "travel",
        "gaming",
        "system/specialisation",
        "profiles",
    ] {
        std::fs::create_dir_all(at(folder)).unwrap();
    }

    symlink(at("travel"), at("system/specialisation/travel")).unwrap();
    symlink(at("gaming"), at("system/specialisation/gaming")).unwrap();
    symlink(at("plain"), at("profiles/system-1-link")).unwrap();
    symlink(at("system"), at("profiles/system-2-link")).unwrap();

    let read = |running: &str| Specialisations::read(&at(running), &at("profiles/system"));
    let found = |running: &str| Specialisations {
        names: vec!["gaming".to_owned(), "travel".to_owned()],
        running: running.to_owned(),
    };

    assert_eq!(read("system"), found(""));
    assert_eq!(read("travel"), found("travel"));
    assert_eq!(read("plain"), Specialisations::default());
    assert_eq!(read("missing"), Specialisations::default());
}
