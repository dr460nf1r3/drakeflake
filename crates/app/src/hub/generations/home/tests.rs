use std::os::unix::fs::symlink;

use super::*;

#[test]
fn the_generations_of_the_home_are_listed_newest_first() {
    let dir = tempfile::tempdir().unwrap();
    let profile = dir.path().join("home-manager");

    for (id, version) in [(3_u32, "26.05"), (12, "26.11")] {
        let home = dir.path().join(format!("store-{id}"));
        std::fs::create_dir_all(&home).unwrap();
        std::fs::write(home.join("hm-version"), version).unwrap();
        symlink(&home, dir.path().join(format!("home-manager-{id}-link"))).unwrap();
    }

    symlink("home-manager-3-link", &profile).unwrap();
    symlink("/nowhere", dir.path().join("home-manager-4-link")).unwrap();
    symlink("/", dir.path().join("system-9-link")).unwrap();

    let found = list(&profile);
    let shown: Vec<_> = found
        .iter()
        .map(|it| (it.id, it.version.as_deref(), it.current))
        .collect();

    assert_eq!(
        shown,
        [(12, Some("26.11"), false), (3, Some("26.05"), true)]
    );
    assert!(found.iter().all(|it| it.kernel.is_none() && !it.booted));
}

#[test]
fn a_home_that_was_never_set_up_has_none() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(list(&dir.path().join("home-manager")), []);
}
