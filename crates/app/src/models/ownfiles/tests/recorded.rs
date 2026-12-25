use core::time::Duration;

use super::*;
use crate::hub::changeset::{Check, Expected};
use crate::hub::ownfiles::{Holder, ListPlace, ListPlaces};
use crate::hub::test_support::{hub_with, local_target};
use crate::models::recorded;

const OPTION: &str = "networking.hostName";
const ENTRIES: &str = "users.users";
const ENTRY: &str = "users.users.alice";
const OWN: &str = "{\n  users.users.alice.description = \"Alice\";\n}\n";

/// The files of an entry can only be made by looking into a flake.
fn look_at_entry(model: &mut OwnFilesModel, file: &str) {
    model.look_at_entries(
        ENTRIES.to_owned(),
        json!([{
            "entry": ENTRY,
            "files": [file],
            "fields": [{ "name": format!("{ENTRY}.description"), "type": "string" }],
        }]),
    );

    let found = model
        .hub
        .mail()
        .own_files
        .wait_take(Duration::from_secs(10));

    assert_eq!(found.len(), 1);

    for message in found {
        model.handle(message);
    }
}

fn lists() -> ListPlaces {
    ListPlaces {
        places: vec![ListPlace {
            file: "own.nix".to_owned(),
            option: "environment.systemPackages".into(),
            fresh: false,
            refusal: String::new(),
        }],
        elsewhere: vec![Holder {
            option: "programs.git.package".into(),
            file: "more.nix".to_owned(),
            own: true,
        }],
    }
}

fn places() -> Vec<Place> {
    vec![
        Place {
            file: "/flake/own.nix".into(),
            input: Ok("alpha".to_owned()),
            expression: Some("\"alpha\"".to_owned()),
            removal: Ok(()),
        },
        Place {
            file: "/flake/more.nix".into(),
            input: Err(OwnFileError::File(FileError::SameValue)),
            expression: None,
            removal: Err("no".to_owned()),
        },
    ]
}

#[test]
fn the_model_is_recorded() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().canonicalize().unwrap();
    let file = folder.join("own.nix");
    std::fs::write(&file, OWN).unwrap();

    let mut model = OwnFilesModel::new(hub_with(Some(local_target(&folder))));
    let empty = model.view();

    look_at_entry(&mut model, &file.to_string_lossy());
    let plan = planned(&mut model);
    model.handle(plan);
    model.asked = OPTION.into();

    model.handle(OwnFilesMsg::Looked {
        option: OPTION.into(),
        places: places(),
    });
    model.handle(OwnFilesMsg::Adoptable {
        option: OPTION.into(),
        adoption: Some(Adoption {
            option: OwnOption {
                name: OPTION.into(),
                type_name: "string".to_owned(),
            },
            file: "/flake/own.nix".into(),
            refusal: String::new(),
        }),
    });
    let targets = vec![MoveTarget {
        file: "own.nix".to_owned(),
        refusal: String::new(),
    }];

    let reply = model.listing.pretend((), Ok(targets));
    model.handle(OwnFilesMsg::Targets(reply));
    model.lists = lists::tests::answered(lists());
    model.written = Some(
        ChangeSet::new(vec![change("own.nix")], Affects::Anything).checked(vec![Check {
            option: OPTION.into(),
            expected: Expected::AnyValue,
        }]),
    );

    let view = recorded::moved(&model.view(), &folder);
    recorded::check("ownfiles", &[("view", view), ("view", empty)]);
}
