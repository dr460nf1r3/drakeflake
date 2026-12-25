use super::super::OwnFilesModel;
use super::*;
use crate::hub::ownfiles::{ListPlace, OwnFilesMsg};

fn answer(attr: &str, result: Result<ListPlaces, OwnFileError>) -> OwnFilesMsg {
    OwnFilesMsg::Lists {
        query: ListQuery {
            attr: attr.into(),
            edit: ListEdit::Remove,
            places: vec![String::new()],
        },
        result,
    }
}

fn cancelled() -> OwnFileError {
    OwnFileError::Flake(drakeflake_exec::ExecError::Cancelled(None).into())
}

fn found() -> ListPlaces {
    ListPlaces {
        places: vec![ListPlace {
            file: "own.nix".to_owned(),
            option: "environment.systemPackages".into(),
            fresh: false,
            refusal: String::new(),
        }],
        elsewhere: Vec::new(),
    }
}

#[test]
fn only_the_answer_for_the_last_package_counts() {
    let mut model = OwnFilesModel::default();
    model.look_for_lists("git".to_owned(), vec![String::new()], false);
    model.handle(answer("vim", Ok(found())));
    assert_eq!(model.view()["lists"]["looking"], true);

    model.handle(answer("git", Ok(found())));
    let view = model.view();
    assert_eq!(view["lists"]["looking"], false);
    assert_eq!(view["lists"]["places"][0]["file"], "own.nix");
    assert_eq!(
        view["lists"]["places"][0]["option"],
        "environment.systemPackages"
    );
}

#[test]
fn a_new_search_forgets_the_error_of_the_last_one() {
    let mut model = OwnFilesModel::default();
    model.look_for_lists("git".to_owned(), vec![String::new()], false);
    model.handle(answer(
        "git",
        Err(OwnFileError::UnknownPackage("git".into())),
    ));
    assert_eq!(
        model.view()["lists"]["error"],
        "The nixpkgs of the flake has no git."
    );

    model.look_for_lists("vim".to_owned(), vec![String::new()], true);
    assert_eq!(model.view()["lists"]["error"], "");
}

#[test]
fn the_answer_of_a_stopped_search_does_not_end_the_next_one() {
    let mut model = OwnFilesModel::default();
    model.look_for_lists("git".to_owned(), vec![String::new()], false);
    model.look_for_lists("git".to_owned(), vec![String::new()], false);
    model.handle(answer("git", Err(cancelled())));

    let view = model.view();
    assert_eq!(view["lists"]["looking"], true);
    assert_eq!(view["lists"]["error"], "");
}
