mod recorded;

use drakeflake_flake::FlakeError;

use super::*;
use crate::hub::guided::{LockChange, Step};
use crate::hub::{PreviewError, Unanswered};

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
    model.handle(lock_of("", vec![input.clone()]));
    model.handle(checked());
    assert!(!model.checking);
    assert!(model.inputs()[0].get("check").is_some());

    model.handle(lock_of("", vec![input]));
    assert!(model.inputs()[0].get("check").is_none());

    model.handle(checked());
    model.checking = true;
    model.handle(InputsMsg::Lock {
        flake: String::new(),
        result: Err(LockReadError::NotLocal),
    });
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
    model.handle(lock_of("/new", vec![nixpkgs()]));
    model.checking = true;
    model.handle(checked_for("/old"));
    assert_eq!((model.checks.len(), model.checking), (0, true));

    model.handle(checked_for("/new"));
    assert_eq!((model.checks.len(), model.checking), (1, false));

    model.handle(InputsMsg::Flake("/other".to_owned()));
    assert_eq!((model.inputs(), model.checks.len()), (json!([]), 0));
    assert!(
        model.checking,
        "the inputs of the new flake are checked too"
    );

    model.handle(lock_of("/new", vec![nixpkgs()]));
    assert_eq!(model.inputs(), json!([]), "a late lock of the flake before");
}

#[test]
fn an_older_check_keeps_the_answers_of_a_newer_one() {
    let updated = LockedInput {
        rev: Some("new".to_owned()),
        ..nixpkgs()
    };

    let mut model = InputsModel::default();
    model.handle(lock_of("", vec![updated.clone()]));
    model.handle(InputsMsg::Checks {
        flake: String::new(),
        checks: vec![(updated, UpdateCheck::UpToDate)],
    });

    model.handle(InputsMsg::Checks {
        flake: String::new(),
        checks: vec![(
            nixpkgs(),
            UpdateCheck::Available {
                rev: "new".to_owned(),
                compare_url: None,
                lock_url: None,
            },
        )],
    });

    assert_eq!(model.checks["nixpkgs"], UpdateCheck::UpToDate);
}

#[test]
fn another_host_starts_over_but_can_still_undo() {
    let mut model = InputsModel {
        preview: json!({ "error": "" }),
        ..InputsModel::default()
    };

    for message in [
        GuidedMsg::At(Step::Update),
        GuidedMsg::Locked(LockChange::of("old".to_owned(), "new".to_owned())),
        GuidedMsg::At(Step::Build),
        GuidedMsg::Ready(hub::guided::Compared::OtherHost),
    ] {
        model.handle(InputsMsg::Guided(message));
    }

    assert_eq!(model.guided()["state"], "ready");
    model.handle(InputsMsg::Host);
    assert_eq!(model.guided()["state"], "idle");
    assert_eq!(model.guided()["can_put_back"], true);
    assert_eq!(model.preview, Value::Null);

    model.handle(InputsMsg::Flake("/other".to_owned()));
    assert_eq!(model.guided()["can_put_back"], false);
}

fn nixpkgs() -> LockedInput {
    LockedInput {
        name: "nixpkgs".to_owned(),
        ..LockedInput::default()
    }
}

fn lock_of(flake: &str, inputs: Vec<LockedInput>) -> InputsMsg {
    InputsMsg::Lock {
        flake: flake.to_owned(),
        result: Ok(inputs),
    }
}

fn checked_for(flake: &str) -> InputsMsg {
    InputsMsg::Checks {
        flake: flake.to_owned(),
        checks: vec![(nixpkgs(), UpdateCheck::UpToDate)],
    }
}

#[test]
fn a_preview_of_the_target_before_is_dropped() {
    let failed = || Err(Unanswered::Failed(PreviewError::NotLocal));
    let mut model = InputsModel::default();
    let late = model.previewing.pretend((), failed());

    model.handle(InputsMsg::Flake("/other".to_owned()));
    assert!(!model.previewing());

    model.preview_update();
    model.handle(InputsMsg::Preview(late));
    assert_eq!(model.preview, Value::Null);
    assert!(model.previewing(), "the new preview still runs");

    let reply = model.previewing.pretend((), failed());
    model.handle(InputsMsg::Preview(reply));
    assert_ne!(model.preview["error"], "");
    assert!(!model.previewing());
}

#[test]
fn a_preview_lists_packages_and_counts_the_generated_files() {
    let answer = "these 4 derivations will be built:\n  /nix/store/a-etc.drv\n  /nix/store/c-dbus-1.drv\n  /nix/store/d-nixos-system-alpha-27.05.drv\n  /nix/store/b-zfs-2.5.0.drv\n";
    let preview = preview::json_of(&hub::UpdatePreview {
        moved: Vec::new(),
        upcoming: drakeflake_closure::Upcoming::parse(answer),
        changes: None,
        last_builds: drakeflake_closure::LastBuilds::default(),
    });

    assert_eq!(
        preview["built"],
        json!([{ "name": "zfs 2.5.0", "seconds": null }])
    );
    assert_eq!(preview["generated"], json!(3_i32));
    assert_eq!(preview["changes"], Value::Null);
}

#[test]
fn only_a_configuration_that_fails_needs_the_assistant() {
    let fails = |error| preview::failed(&Unanswered::Failed(error))["config_fails"] == json!(true);
    let broken = || FlakeError::Nix("attribute missing".to_owned());

    assert!(fails(PreviewError::Flake(broken())));
    assert!(!fails(PreviewError::Relock(broken())));
    assert!(!fails(PreviewError::Cancelled));
}
