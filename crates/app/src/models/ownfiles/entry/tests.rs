use serde_json::json;

use super::super::OwnFilesModel;
use crate::hub::Outcome;
use crate::hub::changeset::Verdict;
use crate::hub::ownfiles::{Direction, EntryPlace, OwnEntry, OwnFileError, OwnFilesMsg};

fn place(entry: &str) -> EntryPlace {
    EntryPlace {
        entry: entry.into(),
        files: Vec::new(),
        fields: Vec::new(),
        removal: Err(OwnFileError::AlsoSetIn("a.nix, b.nix".to_owned())),
    }
}

#[test]
fn the_list_and_the_form_keep_their_own_answers_until_a_write() {
    let mut model = OwnFilesModel::default();

    for (key, entry) in [
        ("fileSystems", "fileSystems.\"/boot\""),
        ("fileSystems.\"/a.b\"", "fileSystems.\"/a.b\""),
    ] {
        model.handle(OwnFilesMsg::Entries {
            key: key.to_owned(),
            places: vec![place(entry)],
        });
    }

    let entries = model.view()["entries"].clone();
    let boot = &entries["fileSystems"]["fileSystems.\"/boot\""];
    assert_eq!(boot["risk"], "mount");
    assert_eq!(
        boot["removal"],
        OwnFileError::AlsoSetIn("a.nix, b.nix".to_owned()).to_string()
    );
    assert_eq!(
        entries["fileSystems.\"/a.b\""]["fileSystems.\"/a.b\""]["risk"],
        "none"
    );

    model.handle(OwnFilesMsg::Written(Direction::Forward, Outcome::Succeeded));
    assert_eq!(model.view()["entries"], json!({}));
}

#[test]
fn what_still_sets_an_entry_is_told() {
    let mut model = OwnFilesModel::default();
    model.handle(OwnFilesMsg::Verified(Verdict::Remains {
        option: "users.users.bob".into(),
        files: "a.nix".to_owned(),
    }));

    assert_eq!(
        model.view()["outcome"],
        json!({ "state": "remains", "option": "users.users.bob", "detail": "a.nix" })
    );
}

#[test]
fn a_request_from_a_page_is_read() {
    let entry: OwnEntry = super::read(json!({
        "entry": "users.users.bob",
        "files": ["/flake/a.nix"],
        "fields": [{ "name": "users.users.bob.uid", "type": "signed integer", "input": "7" }],
    }))
    .unwrap();

    assert_eq!(entry.fields[0].input, "7");
    assert!(super::read::<OwnEntry>(json!({ "files": [] })).is_none());
}
