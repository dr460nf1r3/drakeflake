use drakeflake_exec::testing::{commit, run_git};

use super::*;
use crate::hub::commit::{CommitResult, commit_lock};
use crate::hub::test_support::{hub_with, local_target};

fn save(commit: &str, system: Option<&str>, undoes: Option<&str>) -> Save {
    Save {
        flake: "/flake".into(),
        host: "box".to_owned(),
        commit: commit.to_owned(),
        system: system.map(PathBuf::from),
        undoes: undoes.map(str::to_owned),
    }
}

fn effective(saves: &[Save], systems: &[&str]) -> Vec<String> {
    let systems: Vec<PathBuf> = systems.iter().map(PathBuf::from).collect();
    in_effect(saves, &systems)
        .into_iter()
        .map(|save| save.commit.clone())
        .collect()
}

#[test]
fn a_new_default_holds_the_saves_that_waited_for_one() {
    let dir = tempfile::tempdir().unwrap();
    let file = SaveFile(dir.path().join(FILE));
    let other = Save {
        host: "other".to_owned(),
        ..save("c", None, None)
    };

    file.add([save("a", Some("/one"), None), save("b", None, None), other]);

    file.activated(Path::new("/flake"), "box", Path::new("/two"));

    let systems = |host| -> Vec<_> {
        let saves = file.of(Path::new("/flake"), host).into_iter();
        saves.map(|save| save.system).collect()
    };

    assert_eq!(systems("box"), [Some("/one".into()), Some("/two".into())]);
    assert_eq!(systems("other"), [None]);

    assert_eq!(file.of(Path::new("/elsewhere"), "box"), []);
}

#[test]
fn only_the_newest_saves_are_kept() {
    let dir = tempfile::tempdir().unwrap();
    let file = SaveFile(dir.path().join(FILE));
    file.add((0..KEPT + 2).map(|number| save(&number.to_string(), None, None)));

    let kept = file.read();
    assert_eq!(kept.len(), KEPT);
    assert_eq!(kept[0].commit, "2");
}

#[test]
fn a_file_of_a_newer_version_is_read() {
    let dir = tempfile::tempdir().unwrap();
    let file = SaveFile(dir.path().join(FILE));
    std::fs::write(
        &file.0,
        r#"[{"flake":"/flake","host":"box","commit":"a","new":1}]"#,
    )
    .unwrap();
    assert_eq!(file.read(), [save("a", None, None)]);

    std::fs::write(&file.0, "no json").unwrap();
    assert_eq!(file.read(), []);
}

#[test]
fn the_saves_of_the_newer_systems_come_newest_first() {
    let saves = [
        save("a", Some("/one"), None),
        save("b", Some("/two"), None),
        save("c", Some("/three"), None),
        save("d", None, None),
    ];

    assert_eq!(effective(&saves, &["/two", "/three"]), ["c", "b"]);
    assert_eq!(effective(&saves, &[]), [""; 0]);
}

#[test]
fn an_undone_save_is_not_offered_again() {
    let mut saves = vec![
        save("a", Some("/one"), None),
        save("b", Some("/two"), None),
        save("undo-b", None, Some("b")),
    ];

    assert_eq!(effective(&saves, &["/one", "/two"]), ["a"]);

    // Both are in the next system, and cancel each other out there.
    saves[2].system = Some("/three".into());

    assert_eq!(effective(&saves, &["/two", "/three"]), [""; 0]);
    assert_eq!(effective(&saves, &["/three"]), ["undo-b"]);

    saves.push(save("again-b", None, Some("undo-b")));
    assert_eq!(effective(&saves, &["/two", "/three"]), ["b"]);
}

#[test]
fn a_committed_lock_is_recorded_for_the_loaded_target() {
    let dir = tempfile::tempdir().unwrap();
    run_git(dir.path(), &["init", "-q"]);
    run_git(dir.path(), &["config", "commit.gpgsign", "false"]);
    commit(dir.path(), "flake.lock", "{}");
    let hub = hub_with(Some(local_target(dir.path())));
    let run = Exclusive::detached(&hub);
    run.session().set_auto_commit(true);
    let recorded = || {
        SaveFile::for_hub(hub.caches())
            .unwrap()
            .of(dir.path(), "box")
    };

    assert_eq!(commit_lock(&run, dir.path()), CommitResult::Unchanged);
    assert_eq!(recorded(), []);

    std::fs::write(dir.path().join("flake.lock"), "{ }").unwrap();
    assert_eq!(commit_lock(&run, dir.path()), CommitResult::Committed);

    let head = Repository::at(run.nix().context(), dir.path()).commit("HEAD");
    let saves = recorded();
    assert_eq!(saves.len(), 1);
    assert_eq!(Some(&saves[0].commit), head.as_ref());
    assert_eq!(saves[0].system, None, "nothing was activated");
}
