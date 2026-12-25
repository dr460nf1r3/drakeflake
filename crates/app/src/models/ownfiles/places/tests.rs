use drakeflake_state::Priority;

use super::*;
use crate::hub::ownfiles::{Adoption, OwnFilesMsg, OwnOption};

#[test]
fn a_typed_value_keeps_its_settings() {
    let mut setting = json!({
        "name": "a.b",
        "type": "signed integer",
        "input": "5",
        "mode": "typed",
        "priority": "force",
        "host": "alpha",
        "files": ["/flake/a.nix"],
        "merged": "5\n6",
    });

    let placement = placement_of(&setting).unwrap();
    assert_eq!(placement.name.as_str(), "a.b");
    assert_eq!(placement.option.input, "5");
    assert_eq!(placement.option.priority, Some(Priority::Force));
    assert_eq!(placement.option.host, Some("alpha".into()));
    assert_eq!(placement.files, [std::path::PathBuf::from("/flake/a.nix")]);

    assert_eq!(placement.merged.as_deref(), Some("5\n6"));

    setting["priority"] = json!("before");
    let mut model = OwnFilesModel::default();
    model.list_places(setting);
    let view = model.view();
    assert_eq!(view["listing"], false);
    assert!(view["targetsError"].as_str().unwrap().contains("before"));
}

#[test]
fn an_adoption_carries_its_reason() {
    let mut model = OwnFilesModel::default();
    assert_eq!(model.view()["adoption"], Value::Null);

    let answer = |option: &str| OwnFilesMsg::Adoptable {
        option: option.into(),
        adoption: Some(Adoption {
            option: OwnOption {
                name: option.into(),
                type_name: "boolean".to_owned(),
            },
            file: "/flake/a.nix".into(),
            refusal: "no".to_owned(),
        }),
    };

    model.look_at("a.b".to_owned(), "boolean".to_owned(), Vec::new());
    model.handle(answer("a.b"));
    model.handle(answer("a.old"));

    assert_eq!(
        model.view()["adoption"],
        json!({ "option": "a.b", "refusal": "no" })
    );
}
