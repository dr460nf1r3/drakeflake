use super::*;

fn by_hand(model: &InputsModel) -> Value {
    Value::Array(
        model
            .inputs
            .iter()
            .map(|input| {
                let mut row = json!(input);
                if let (Some(object), Some(check)) =
                    (row.as_object_mut(), model.checks.get(&input.name))
                {
                    object.insert("check".to_owned(), json!(check));
                }

                row
            })
            .collect(),
    )
}

#[test]
fn rows_keep_their_json_shape() {
    let mut model = InputsModel {
        inputs: vec![
            LockedInput {
                name: "nixpkgs".to_owned(),
                ..LockedInput::default()
            },
            LockedInput {
                name: "home-manager".to_owned(),
                ..LockedInput::default()
            },
        ],
        ..InputsModel::default()
    };

    model.checks.insert(
        "nixpkgs".to_owned(),
        UpdateCheck::Failed {
            error: "offline".to_owned(),
        },
    );

    let rows = model.inputs();
    assert_eq!(rows, by_hand(&model));
    assert!(rows[0].get("check").is_some() && rows[1].get("check").is_none());
}

#[test]
fn a_new_lock_drops_the_old_checks() {
    let mut model = InputsModel::default();
    let input = LockedInput {
        name: "nixpkgs".to_owned(),
        ..LockedInput::default()
    };

    let checked = || checked_for("");

    model.checking = true;
    model.handle(InputsMsg::Lock(Ok(vec![input.clone()])));
    model.handle(checked());
    assert!(!model.checking);
    assert!(model.inputs()[0].get("check").is_some());

    model.handle(InputsMsg::Updated(Outcome::Failed));
    assert!(model.inputs()[0].get("check").is_some());

    model.handle(InputsMsg::Lock(Ok(vec![input])));
    assert!(model.inputs()[0].get("check").is_none());

    model.handle(checked());
    model.checking = true;
    model.handle(InputsMsg::Lock(Err(LockReadError::NotLocal)));
    assert_eq!(
        (model.inputs(), model.error(), model.checking()),
        (json!([]), LockReadError::NotLocal.to_string(), false)
    );
    assert_eq!(model.checks, HashMap::new());
}

#[test]
fn checks_of_another_flake_are_dropped() {
    let mut model = InputsModel::default();

    model.handle(InputsMsg::Flake("/new".to_owned()));
    model.checking = true;
    model.handle(checked_for("/old"));
    assert_eq!((model.checks.len(), model.checking), (0, true));

    model.handle(checked_for("/new"));
    assert_eq!((model.checks.len(), model.checking), (1, false));

    model.checking = true;
    model.handle(InputsMsg::Flake("/other".to_owned()));
    assert!(!model.checking);
}

fn checked_for(flake: &str) -> InputsMsg {
    InputsMsg::Checks {
        flake: flake.to_owned(),
        checks: vec![("nixpkgs".to_owned(), UpdateCheck::UpToDate)],
    }
}
