use core::cell::RefCell;

use super::*;

fn update(name: &str) -> InputUpdate {
    crate::tests::update(name, None)
}

#[test]
fn notifies_once_per_new_set_of_updates() {
    let shown = RefCell::new(Vec::new());
    let notify = |summary: &str, body: &str| shown.borrow_mut().push(format!("{summary}: {body}"));
    let mut notified = Notified::default();

    notified.report(&Ok(vec![update("nixpkgs")]), notify);
    notified.report(&Ok(vec![update("nixpkgs")]), notify);
    notified.report(&Err(CheckError::NotLocal), notify);
    notified.report(&Ok(Vec::new()), notify);
    notified.report(&Ok(vec![update("nixpkgs"), update("sops-nix")]), notify);

    assert_eq!(
        *shown.borrow(),
        [
            "Flake updates available: nixpkgs can be updated. Open DrakeFlake → Inputs to update.",
            "Flake updates available: nixpkgs, sops-nix can be updated. Open DrakeFlake → Inputs to update.",
        ]
    );
}

#[test]
fn an_input_updated_in_between_is_announced_again() {
    let shown = RefCell::new(0_u32);
    let notify = |_: &str, _: &str| *shown.borrow_mut() += 1;
    let mut notified = Notified::default();

    notified.report(&Ok(vec![update("nixpkgs")]), notify);
    notified.report(&Ok(Vec::new()), notify);
    notified.report(&Ok(vec![update("nixpkgs")]), notify);

    assert_eq!(*shown.borrow(), 2);
}

#[test]
fn a_failed_check_keeps_what_was_announced() {
    let shown = RefCell::new(0_u32);
    let notify = |_: &str, _: &str| *shown.borrow_mut() += 1;
    let mut notified = Notified::default();

    notified.report(&Ok(vec![update("nixpkgs")]), notify);
    notified.report(&Err(CheckError::NotLocal), notify);
    notified.report(&Ok(vec![update("nixpkgs")]), notify);

    assert_eq!(*shown.borrow(), 1);
}

#[test]
fn input_labels_show_the_lock_age() {
    let now = 1_800_000_000;
    let locked = |seconds_ago: i64| InputUpdate {
        locked_at: Some(now - seconds_ago),
        ..update("nixpkgs")
    };

    assert_eq!(update("nixpkgs").label(now), "nixpkgs");
    assert_eq!(locked(3600).label(now), "nixpkgs — locked today");
    assert_eq!(
        locked(DAY_SECONDS + 5).label(now),
        "nixpkgs — locked 1 day ago"
    );
    assert_eq!(
        locked(9 * DAY_SECONDS).label(now),
        "nixpkgs — locked 9 days ago"
    );

    assert_eq!(locked(-60).label(now), "nixpkgs — locked today");
}

#[test]
fn updates_link_to_the_changes_or_the_repository() {
    let link = |web_url: Option<&str>, compare_url: Option<&str>| {
        let input = LockedInput {
            web_url: web_url.map(str::to_owned),
            ..input("nixpkgs")
        };

        InputUpdate::new(None, &input, compare_url.map(str::to_owned)).link
    };

    assert_eq!(
        link(Some("https://repo"), Some("https://cmp")).as_deref(),
        Some("https://cmp")
    );
    assert_eq!(
        link(Some("https://repo"), None).as_deref(),
        Some("https://repo")
    );
}

#[test]
fn an_update_names_its_flake_when_there_are_several() {
    let target = "Servers".parse().unwrap();

    let found = InputUpdate::new(Some(&target), &input("nixpkgs"), None);

    assert_eq!(found.name, "Servers: nixpkgs");
}

fn input(name: &str) -> LockedInput {
    LockedInput {
        name: name.to_owned(),
        ..LockedInput::default()
    }
}

fn available() -> UpdateCheck {
    UpdateCheck::Available {
        rev: "new".to_owned(),
        compare_url: None,
        lock_url: None,
    }
}

fn failed(error: &str) -> UpdateCheck {
    UpdateCheck::Failed {
        error: error.to_owned(),
    }
}

#[test]
fn an_input_that_cannot_be_asked_keeps_its_known_update() {
    let inputs = ["alpha", "beta", "gamma"].map(input);
    let known = [update("alpha"), update("gamma")];
    let [alpha, beta, gamma] = &inputs;

    let found = updates_of(
        None,
        vec![
            (alpha, failed("no route")),
            (beta, failed("no route")),
            (gamma, UpdateCheck::UpToDate),
        ],
        &known,
    );

    assert_eq!(found.unwrap(), [update("alpha")]);
}

#[test]
fn an_input_locked_anew_loses_its_known_update() {
    let updated = LockedInput {
        last_modified: Some(5),
        ..input("alpha")
    };

    let beta = input("beta");

    let found = updates_of(
        None,
        vec![(&updated, failed("no route")), (&beta, available())],
        &[update("alpha")],
    );

    assert_eq!(found.unwrap(), [update("beta")]);
}

#[test]
fn a_check_without_any_answer_is_an_error() {
    let (alpha, beta) = (input("alpha"), input("beta"));

    let offline = updates_of(
        None,
        vec![
            (&alpha, failed("cannot resolve github.com")),
            (
                &beta,
                UpdateCheck::NotCheckable {
                    reason: "local path",
                },
            ),
        ],
        &[],
    );

    assert_eq!(
        offline.unwrap_err().to_string(),
        "cannot resolve github.com"
    );

    let local = UpdateCheck::NotCheckable {
        reason: "local path",
    };

    assert_eq!(
        updates_of(None, vec![(&alpha, local)], &[]).unwrap(),
        [],
        "nothing had to be asked"
    );
}

#[test]
fn a_flake_that_cannot_be_checked_does_not_hide_the_others() {
    let (lab, servers) = ("Lab".parse().unwrap(), "Servers".parse().unwrap());
    let known = [update("Lab: nixpkgs"), update("Servers: nixpkgs")];

    let found = joined(
        vec![
            (Some(&lab), Err(CheckError::NotLocal)),
            (Some(&servers), Ok(vec![update("Servers: nur")])),
        ],
        &known,
    );

    assert_eq!(
        found.unwrap(),
        [update("Lab: nixpkgs"), update("Servers: nur")]
    );

    let failed = joined(vec![(None, Err(CheckError::NotLocal))], &[]);
    assert!(matches!(failed, Err(CheckError::NotLocal)));
    assert_eq!(joined(Vec::new(), &[]).unwrap(), []);
}
