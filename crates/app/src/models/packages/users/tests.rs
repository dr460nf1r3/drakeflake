use drakeflake_state::ManagedState;

use super::*;
use crate::hub::PackagesMsg;
use crate::hub::package_policy::Kind;

fn user(name: &str, home: bool, packages: &[&str]) -> PackageUser {
    PackageUser {
        name: name.into(),
        home,
        packages: packages.iter().map(ToString::to_string).collect(),
    }
}

fn with_users() -> PackageModel {
    let mut model = PackageModel::default();
    model.handle(PackagesMsg::Installed([PackageAttr::from("git")].into()));
    model.handle(PackagesMsg::Users(vec![
        user("alice", true, &["git", "jq"]),
        user("bob", false, &[]),
    ]));
    model
}

fn problem(attr: &str, kind: Kind) -> Problem {
    Problem {
        also: Vec::new(),
        attr: attr.into(),
        kind,
        name: attr.to_owned(),
        vulnerabilities: Vec::new(),
        mergeable: true,
        every: true,
        by_hand: None,
    }
}

#[test]
fn a_package_of_a_user_counts_as_installed_there() {
    let model = with_users();

    assert_eq!(model.details("git".to_owned())["installed"], true);
    assert_eq!(
        model.details("git".to_owned())["installedIn"],
        json!(["", "home:alice"])
    );
    assert_eq!(
        model.details("jq".to_owned())["installedIn"],
        json!(["home:alice"])
    );
    assert_eq!(model.details("vim".to_owned())["installed"], false);
    assert_eq!(
        model.users(),
        json!([
            {"name": "alice", "place": "home:alice"},
            {"name": "bob", "place": "user:bob"},
        ])
    );
}

#[test]
fn a_problem_is_shown_while_its_package_is_staged_and_not_allowed() {
    let mut model = with_users();
    model.handle(PackagesMsg::Problems(
        vec!["steam".into(), "olm".into()],
        vec![
            problem("steam", Kind::Unfree),
            problem("olm", Kind::Insecure),
        ],
    ));
    assert_eq!(
        model.problems(String::new()),
        json!([]),
        "nothing is staged"
    );

    let mut plan = ManagedState::default();
    plan.packages.insert("steam".into());
    plan.home_packages
        .insert("alice".into(), ["olm".into()].into());
    model.hub.set_staged_plan(plan.clone());
    assert_eq!(model.problems(String::new()).as_array().unwrap().len(), 2);
    assert_eq!(model.problems("olm".to_owned())[0]["kind"], "insecure");

    plan.allowed_unfree.insert("steam".to_owned());
    model.hub.set_staged_plan(plan);
    assert_eq!(model.problems("steam".to_owned()), json!([]));

    model.handle(PackagesMsg::Problems(vec!["olm".into()], Vec::new()));
    assert_eq!(model.problems(String::new()), json!([]), "checked again");
}
