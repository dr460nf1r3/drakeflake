mod recorded;

use super::*;

#[test]
fn hits_of_the_flake_that_was_left_go() {
    let mut model = SearchModel {
        query: "a".to_owned(),
        ..SearchModel::default()
    };

    let found = model.request.pretend((), Ok((3, Vec::new())));
    assert!(model.searching());
    model.handle(SearchMsg::Flake(found));
    assert_eq!(model.flake_hits()["total"], 3_i32);

    let late = model.request.pretend((), Ok((3, Vec::new())));
    model.handle(SearchMsg::Reset);
    model.handle(SearchMsg::Flake(late));
    assert_eq!(model.flake_hits()["total"], 0_i32);
}
