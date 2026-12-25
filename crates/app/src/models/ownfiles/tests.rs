mod recorded;

use super::*;
use crate::hub::Unanswered;
use crate::hub::changeset::{Affects, FileChange, FileError, Handover};
use crate::hub::ownfiles::{Hosts, OwnFileError};

fn change(file: &str) -> FileChange {
    FileChange {
        file: file.to_owned(),
        before: "1".to_owned(),
        after: "2".to_owned(),
        diff: "@@".to_owned(),
    }
}

fn planned(model: &mut OwnFilesModel) -> OwnFilesMsg {
    let plan = OwnPlan {
        changes: ChangeSet::new(vec![change("own.nix")], Affects::Anything)
            .moving(Handover::of(vec![change("drakeflake.nix")])),
        hosts: vec![Hosts {
            names: vec!["alpha".to_owned(), "beta".to_owned()],
            incomplete: true,
        }],
        notes: vec!["note".to_owned()],
    };

    OwnFilesMsg::Planned(model.planning.pretend((), Ok(Box::new(plan))))
}

#[test]
fn a_plan_lists_own_files_with_their_hosts_first() {
    let mut model = OwnFilesModel::default();
    let plan = planned(&mut model);
    model.handle(plan);

    let view = model.view();
    assert_eq!(view["plan"][0]["file"], "own.nix");
    assert_eq!(view["plan"][0]["hosts"], "alpha, beta");
    assert_eq!(view["plan"][0]["incomplete"], true);
    assert_eq!(view["plan"][1]["file"], "drakeflake.nix");
    assert_eq!(view["plan"][1]["hosts"], "");
    assert_eq!(view["moves"], true);
    assert_eq!(view["notes"], json!(["note"]));
}

#[test]
fn a_dropped_plan_does_not_come_back() {
    let mut model = OwnFilesModel::default();
    let late = planned(&mut model);
    model.drop_plan();
    model.handle(late);

    assert_eq!(model.view()["plan"], json!([]));
}

#[test]
fn a_plan_stays_when_it_cannot_be_written_now() {
    let mut model = OwnFilesModel::default();
    let plan = planned(&mut model);
    model.handle(plan);
    model.apply_plan();

    let view = model.view();
    assert_eq!(view["plan"][0]["file"], "own.nix");
    assert_eq!(view["error"], "The flake is not a local folder");
    assert_eq!(view["outcome"]["state"], "");
}

#[test]
fn an_outcome_can_be_dismissed_once_it_is_known() {
    let mut model = OwnFilesModel::default();
    model.handle(OwnFilesMsg::Written(Direction::Forward, Outcome::Succeeded));
    model.dismiss();
    assert_eq!(model.view()["outcome"]["state"], "checking");

    model.handle(OwnFilesMsg::Verified(Verdict::Broken {
        option: "a.b".into(),
        error: "no".to_owned(),
    }));
    assert_eq!(
        model.view()["outcome"],
        json!({ "state": "broken", "option": "a.b", "detail": "no" })
    );

    model.dismiss();
    assert_eq!(model.view()["outcome"]["state"], "");
}

#[test]
fn places_and_targets_carry_the_reason() {
    let mut model = OwnFilesModel::default();
    model.look_at("a.b".to_owned(), "signed integer".to_owned(), Vec::new());

    model.handle(OwnFilesMsg::Looked {
        option: "a.b".into(),
        places: vec![
            Place {
                file: "/flake/a.nix".into(),
                input: Ok("5".to_owned()),
                expression: None,
                removal: Err("no".to_owned()),
            },
            Place {
                file: "/flake/b.nix".into(),
                input: Err(OwnFileError::File(FileError::SameValue)),
                expression: Some("x".to_owned()),
                removal: Ok(()),
            },
        ],
    });

    let view = model.view();
    assert_eq!(view["option"], "a.b");
    assert_eq!(view["places"]["/flake/a.nix"]["input"], "5");
    assert_eq!(
        view["places"]["/flake/b.nix"]["refusal"],
        OwnFileError::File(FileError::SameValue).to_string()
    );
    assert_eq!(view["places"]["/flake/a.nix"]["expression"], Value::Null);
    assert_eq!(view["places"]["/flake/a.nix"]["removalRefusal"], "no");
    assert_eq!(view["places"]["/flake/b.nix"]["expression"], "x");
    assert_eq!(
        view["places"]["/flake/b.nix"]["removalRefusal"],
        Value::Null
    );

    model.handle(OwnFilesMsg::Looked {
        option: "a.old".into(),
        places: Vec::new(),
    });
    assert_eq!(model.view()["option"], "a.b");

    let refused = || Err(Unanswered::Failed(OwnFileError::NotManaged));
    let late = model.listing.pretend((), refused());
    let targets = model.listing.pretend((), refused());
    model.handle(OwnFilesMsg::Targets(late));
    assert_eq!(model.view()["targetsError"], "");

    model.handle(OwnFilesMsg::Targets(targets));
    assert_eq!(
        model.view()["targetsError"],
        OwnFileError::NotManaged.to_string()
    );
}
