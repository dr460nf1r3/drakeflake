//! Refusals, expressions and lists of numbers.

use super::*;

const KEYS: &str = "users.users.alice.openssh.authorizedKeys.keys";
const KEY: &str =
    "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl a";

#[test]
fn nobody_is_locked_out_of_ssh() {
    let ssh = shipped("ssh-login");
    let refusals = |setup: &Setup, answers: &[(&str, &str)]| {
        setup.outcome(ssh, &choices(answers)).refusals.len()
    };

    let mut setup = Setup::default();
    assert_eq!(refusals(&setup, &[]), 1);
    assert_eq!(refusals(&setup, &[("passwords", "yes")]), 0);
    assert_eq!(refusals(&setup, &[("key", KEY)]), 0);

    setup.values.insert(KEYS.into(), json!([]));
    assert_eq!(refusals(&setup, &[]), 1);

    setup.values.insert(KEYS.into(), json!([KEY]));
    assert_eq!(refusals(&setup, &[]), 0);

    // The key of the recipe goes away with the answer.
    setup.values.clear();
    setup.stage(ssh, &choices(&[("key", KEY)]));
    setup.saved = setup.plan.clone();
    setup.values.insert(KEYS.into(), json!([KEY]));
    assert_eq!(refusals(&setup, &[]), 1);
}

#[test]
fn a_key_from_another_file_is_not_repeated() {
    let setup = Setup::with(KEYS, json!(["another", KEY]));
    let outcome = setup.outcome(shipped("ssh-login"), &choices(&[("key", KEY)]));
    let row = outcome.rows.iter().find(|row| row.name == KEYS).unwrap();

    assert_eq!(row.state, RowState::Fits);
}

#[test]
fn an_expression_is_put_in_and_taken_out() {
    let ranges = |to| {
        made(&format!(
            "[[set]]\noptions = [\"programs.steam.extraCompatPackages\"]\nnix = \"[ pkgs.{to} ]\""
        ))
    };

    let mut setup = Setup::default();
    setup.stage(&ranges("one"), &choices(&[]));

    let option = &setup.plan.options["programs.steam.extraCompatPackages"];
    assert_eq!(option.mode, InputMode::Expression);
    assert_eq!(option.input, "[ pkgs.one ]");
    assert!(
        setup
            .outcome(&ranges("one"), &choices(&[]))
            .bundle
            .is_empty()
    );

    setup.stage(&ranges("two"), &choices(&[]));
    assert_eq!(
        setup.input("programs.steam.extraCompatPackages"),
        "[ pkgs.two ]"
    );

    // Two expressions for one list have no sum.
    let other = Recipe {
        id: "other".to_owned(),
        ..ranges("three")
    };

    let outcome = setup.outcome(&other, &choices(&[]));
    assert_eq!(outcome.rows[0].state, RowState::Expression);

    setup.remove("made");
    assert!(setup.plan.is_empty());
}

#[test]
fn numbers_are_joined_like_words() {
    let mut setup = Setup::with("made.ports", json!([22_i32, 80_i32]));
    let recipe = made("[[set]]\noptions = [\"made.ports\"]\ninput = \"80 443\"");

    let outcome = setup.outcome(&recipe, &choices(&[]));
    assert_eq!(outcome.rows[0].now, "22, 80");
    assert!(!outcome.rows[0].keepable);

    setup.stage(&recipe, &choices(&[]));
    assert_eq!(setup.input("made.ports"), "443");
}
