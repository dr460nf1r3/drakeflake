use super::*;

fn input(name: &str, rev: &str) -> LockedInput {
    LockedInput {
        name: name.to_owned(),
        rev: Some(rev.to_owned()),
        ..LockedInput::default()
    }
}

#[test]
fn only_inputs_with_another_revision_have_moved() {
    let before = [input("nixpkgs", "aaaa"), input("home-manager", "bbbb")];
    let after = [input("home-manager", "bbbb"), input("nixpkgs", "cccc")];

    assert_eq!(
        moved_inputs(&before, &after),
        [Moved {
            input: "nixpkgs".to_owned(),
            from: Some("aaaa".to_owned()),
            to: Some("cccc".to_owned()),
        }]
    );
}
