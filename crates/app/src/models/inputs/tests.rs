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

#[test]
fn a_preview_of_the_flake_before_is_dropped() {
    let failed = || InputsMsg::Preview(Err(crate::hub::PreviewError::NotLocal));
    let mut model = InputsModel {
        previewing: true,
        ..InputsModel::default()
    };

    model.handle(InputsMsg::Flake("/other".to_owned()));
    model.handle(failed());
    assert_eq!(model.preview, Value::Null);

    model.previewing = true;
    model.handle(failed());
    assert_ne!(model.preview["error"], "");
    assert!(!model.previewing);
}

#[test]
fn a_preview_lists_packages_and_counts_the_generated_files() {
    let answer = "these 4 derivations will be built:\n  /nix/store/a-etc.drv\n  /nix/store/c-dbus-1.drv\n  /nix/store/d-nixos-system-alpha-27.05.drv\n  /nix/store/b-zfs-2.5.0.drv\n";
    let preview = preview::json_of(&Ok(crate::hub::UpdatePreview {
        moved: Vec::new(),
        upcoming: drakeflake_closure::Upcoming::parse(answer),
        changes: None,
        last_builds: drakeflake_closure::LastBuilds::default(),
    }));

    assert_eq!(
        preview["built"],
        json!([{ "name": "zfs 2.5.0", "seconds": null }])
    );
    assert_eq!(preview["generated"], json!(3_i32));
    assert_eq!(preview["changes"], Value::Null);
}
