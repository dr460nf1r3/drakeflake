use super::*;
use crate::repo::Repo;
use crate::tracked::PullState;

fn pull(number: u32, checked_at: i64) -> Tracked {
    Tracked {
        input: "nixpkgs".to_owned(),
        repo: Repo::nixpkgs(),
        number,
        title: format!("checked at {checked_at}"),
        base: "master".to_owned(),
        default_branch: "master".to_owned(),
        state: PullState::Merged("eb563106a6308e107a5880bbaea2d52af6327e20".parse().unwrap()),
        answers: BTreeMap::new(),
        checked_at,
        announced: false,
    }
}

fn store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("pulls/pull-requests.json"));

    (dir, store)
}

#[test]
fn each_flake_keeps_its_own_entries() {
    let (_dir, store) = store();
    store.update("/a", |pulls| pulls.push(pull(1, 1))).unwrap();
    store.update("/b", |pulls| pulls.push(pull(2, 1))).unwrap();

    assert_eq!(store.load("/a").unwrap().pulls, [pull(1, 1)]);
    assert_eq!(store.load("/b").unwrap().pulls, [pull(2, 1)]);
    assert_eq!(store.load("/c").unwrap(), Loaded::default());
}

#[test]
fn a_check_neither_brings_back_nor_overwrites_newer_entries() {
    let (_dir, store) = store();
    store
        .update("/a", |pulls| pulls.extend([pull(1, 5), pull(2, 9)]))
        .unwrap();

    let merged = store
        .merge("/a", vec![pull(1, 7), pull(2, 7), pull(3, 7)])
        .unwrap();

    assert_eq!(merged, [pull(1, 7), pull(2, 9)]);
}

#[test]
fn an_edit_without_a_change_writes_nothing() {
    let (_dir, store) = store();
    store.update("/a", |pulls| pulls.push(pull(1, 1))).unwrap();
    let spaced = format!("{}\n\n", std::fs::read_to_string(&store.path).unwrap());
    std::fs::write(&store.path, &spaced).unwrap();

    assert_eq!(store.update("/a", |_| {}).unwrap(), [pull(1, 1)]);

    assert_eq!(std::fs::read_to_string(&store.path).unwrap(), spaced);
}

#[test]
fn an_unreadable_file_is_set_aside() {
    let (_dir, store) = store();
    store.update("/a", |pulls| pulls.push(pull(1, 1))).unwrap();
    std::fs::write(&store.path, "{ broken").unwrap();

    let loaded = store.load("/a").unwrap();
    let aside = loaded.set_aside.unwrap();

    assert_eq!(loaded.pulls, []);
    assert_eq!(std::fs::read_to_string(aside).unwrap(), "{ broken");
    assert_eq!(store.load("/a").unwrap(), Loaded::default());
}
