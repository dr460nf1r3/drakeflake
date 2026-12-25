use drakeflake_state::{Origin, Pin, PinnedPackage};

use super::model_with_managed;
use crate::hub::ChangesMsg;
use crate::hub::pins::Pinned;

pub fn pin(digit: char) -> Pin {
    Pin {
        rev: digit.to_string().repeat(40).parse().unwrap(),
        hash: "sha256-xjuiIqhOLyxfK163UxnnctDbedzKKRkDQzD9FY74Fig="
            .parse()
            .unwrap(),
        date: 1_797_958_500,
    }
}

pub fn from_pull(note: &str) -> PinnedPackage {
    PinnedPackage::new(Origin::Pull(7), note)
}

#[test]
fn a_package_from_a_pull_request_shows_its_source() {
    let mut model = model_with_managed();
    let change = Pinned::Package("git".into(), from_pull("fixes a crash"), pin('1'));

    model.handle(ChangesMsg::Pinned(change));
    model.refresh();

    let row = &model.rows[0];
    assert_eq!(
        (
            row.change_type.as_str(),
            row.after.as_str(),
            row.note.as_str()
        ),
        ("take", "nixpkgs #7", "fixes a crash")
    );

    let sources = model.source_list();
    assert_eq!(sources[0]["key"], "pull:7");
    assert_eq!(sources[0]["packages"][0]["name"], "git");
    assert_eq!(model.package_state("git".to_owned()), "add");
}

#[test]
fn going_back_to_the_normal_package_drops_the_source() {
    let mut model = model_with_managed();
    model.managed.packages.clear();
    model.managed.pinned.insert("git".into(), from_pull(""));
    model.managed.sources.insert(Origin::Pull(7), pin('1'));

    assert_eq!(model.managed_list()[1]["value"], "nixpkgs #7");
    assert_eq!(model.stage_package("git".to_owned(), true), "");

    let row = &model.rows[0];
    assert_eq!(
        (row.change_type.as_str(), row.before.as_str()),
        ("add", "nixpkgs #7")
    );
    assert_eq!(model.source_list(), serde_json::json!([]));
}

#[test]
fn a_newer_revision_is_one_row() {
    let mut model = model_with_managed();
    model.managed.pinned.insert("git".into(), from_pull(""));
    model.managed.sources.insert(Origin::Pull(7), pin('1'));

    model.handle(ChangesMsg::Pinned(Pinned::Update(
        Origin::Pull(7),
        pin('2'),
    )));
    model.refresh();

    let row = &model.rows[0];
    assert_eq!(
        (row.before.as_str(), row.after.as_str()),
        ("1111111", "2222222")
    );

    model.unstage(row.key.clone());
    assert_eq!(model.row_count(), 0_i32);
}

#[test]
fn a_module_is_staged_and_removed_by_its_path() {
    let mut model = model_with_managed();
    let path = "lenovo/thinkpad/t480";
    model.managed.modules.insert(path.parse().unwrap());
    model.managed.sources.insert(Origin::Hardware, pin('1'));

    model.stage_module_removal(path.to_owned());

    assert_eq!(model.rows[0].key, "module:lenovo/thinkpad/t480");
    assert!(model.plan().sources.is_empty());
}
