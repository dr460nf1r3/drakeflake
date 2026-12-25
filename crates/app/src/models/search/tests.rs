use super::*;

#[test]
fn hits_of_the_flake_that_was_left_go() {
    let mut model = SearchModel {
        query: "a".to_owned(),
        ..SearchModel::default()
    };

    let found = || SearchMsg::Flake {
        query: "a".to_owned(),
        total: 3,
        hits: Vec::new(),
    };

    model.handle(found());
    assert_eq!(model.flake_hits()["total"], 3_i32);

    model.handle(SearchMsg::Reset);
    model.handle(found());
    assert_eq!(model.flake_hits()["total"], 0_i32);
}
