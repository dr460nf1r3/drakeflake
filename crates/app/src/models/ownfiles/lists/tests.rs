use super::*;
use crate::hub::Unanswered;
use crate::hub::ownfiles::ListPlace;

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

pub fn answered(places: ListPlaces) -> Lists {
    let mut lists = Lists::default();
    let reply = lists.looking.pretend((), Ok(places));
    lists.found(reply);
    lists
}

#[test]
fn a_new_search_forgets_the_error_and_the_answer_of_the_last_one() {
    let mut lists = Lists::default();
    let unknown = OwnFileError::UnknownPackage("git".into());
    let refused = lists.looking.pretend((), Err(Unanswered::Failed(unknown)));
    lists.found(refused);
    assert_eq!(
        lists.view()["error"],
        "The nixpkgs of the flake has no git."
    );

    let late = lists.looking.pretend((), Ok(found()));
    lists.look(&Arc::default(), "vim".to_owned(), vec![String::new()], true);
    lists.found(late);
    assert_eq!(lists.view()["error"], "");
    assert_eq!(lists.view()["looking"], true);
    assert_eq!(lists.view()["places"], json!([]));

    let answer = lists.looking.pretend((), Ok(found()));
    lists.found(answer);
    let view = lists.view();
    assert_eq!(view["looking"], false);
    assert_eq!(view["places"][0]["file"], "own.nix");
    assert_eq!(view["places"][0]["option"], "environment.systemPackages");
}
