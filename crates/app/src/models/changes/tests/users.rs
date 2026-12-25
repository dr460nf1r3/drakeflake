use serde_json::json;

use super::model_with_managed;
use crate::models::changes::ChangeModel;

fn stage(model: &mut ChangeModel, add: bool, place: &str) {
    assert_eq!(
        model.stage_package_in("git".to_owned(), add, place.to_owned()),
        ""
    );
}

#[test]
fn a_package_moves_from_the_system_to_a_user() {
    let mut model = model_with_managed();
    stage(&mut model, false, "");
    stage(&mut model, true, "home:alice");

    let rows: Vec<[&str; 4]> = model
        .rows
        .iter()
        .map(|row| [&row.key, &row.kind, &row.change_type, &row.user].map(String::as_str))
        .collect();

    assert_eq!(
        rows,
        [
            ["package:git", "package", "remove", ""],
            ["home-package:alice:git", "package", "add", "alice"],
        ]
    );
    assert_eq!(
        model.package_states("git".to_owned()),
        json!([{ "name": "home:alice", "state": "add" }])
    );
    assert!(model.plan().packages.is_empty());

    let refused = model.stage_package_in("git".to_owned(), true, "root:alice".to_owned());
    assert_ne!(refused, "");
}

#[test]
fn saved_packages_of_users_are_listed_and_removed_by_their_place() {
    let mut model = model_with_managed();
    stage(&mut model, true, "user:bob");
    stage(&mut model, true, "gaming/home:alice");
    model.managed = model.plan();
    model.changes.clear();

    let places: Vec<String> = model
        .managed_list()
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["name"] == "git")
        .map(|row| row["place"].as_str().unwrap().to_owned())
        .collect();

    assert_eq!(places, ["", "user:bob", "gaming/home:alice"]);

    for place in places {
        stage(&mut model, false, &place);
    }

    assert_eq!(model.plan().package_count(), 0);
}

#[test]
fn an_exception_is_a_row_until_it_is_removed() {
    let mut model = model_with_managed();
    model.stage_unfree("steam".to_owned(), true);
    model.stage_unfree("*".to_owned(), true);
    model.stage_insecure("olm-3.2.16".to_owned());

    let kinds: Vec<&str> = model.rows.iter().map(|row| row.kind.as_str()).collect();
    assert_eq!(kinds, ["every-unfree", "unfree", "insecure"]);

    model.unstage("allow:*".to_owned());
    model.managed = model.plan();
    model.normalize();
    model.refresh();
    assert_eq!(model.row_count(), 0_i32);

    let saved = model.managed_list();
    assert_eq!(saved[2]["kind"], "unfree");
    assert_eq!(saved[3]["name"], "olm-3.2.16");

    model.stage_allowance_removal("steam".to_owned());
    model.stage_allowance_removal("olm-3.2.16".to_owned());
    assert_eq!(model.plan().allowance_count(), 0);
    assert_eq!(model.row_count(), 2_i32);
}
