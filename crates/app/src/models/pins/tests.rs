mod recorded;

use drakeflake_pins::PinsError;

use super::*;
use crate::hub::Unanswered;

const REV: &str = "1111111111111111111111111111111111111111";

fn found() -> Found {
    Found {
        attr: "hello".into(),
        from: Origin::Pull(605_218),
        pin: Pin {
            rev: REV.parse().unwrap(),
            hash: "sha256-xjuiIqhOLyxfK163UxnnctDbedzKKRkDQzD9FY74Fig="
                .parse()
                .unwrap(),
            date: 1_797_958_500,
        },
        version: "2.12.3".to_owned(),
    }
}

fn check(model: &mut PinsModel, checked: Checked) {
    let reply = model.request.pretend(Job::Check, Ok(checked));
    model.handle(PinsMsg::Checked(reply));
}

#[test]
fn a_found_package_is_staged_once() {
    let mut model = PinsModel::default();
    let reply = model.request.pretend(Job::LookUp, Ok(found()));
    model.handle(PinsMsg::Found(reply));
    assert_eq!(model.found()["version"], "2.12.3");

    model.take(" needs the fix\n".to_owned());
    model.take(String::new());

    let staged = model.hub.mail().changes.take();
    let [ChangesMsg::Pinned(Pinned::Package(attr, package, pin))] = staged.as_slice() else {
        panic!("one package is staged: {staged:?}");
    };

    assert_eq!(attr, "hello");
    assert_eq!(package.note, "needs the fix");
    assert_eq!(*pin, found().pin);
    assert_eq!(model.found(), Value::Null);
}

#[test]
fn a_bad_package_or_source_starts_nothing() {
    let mut model = PinsModel::default();

    for (attr, source) in [
        ("$(id)", "channel:nixos-unstable"),
        ("hello", "channel:--upload-pack"),
        ("hello", "revision:main"),
    ] {
        model.look_up(attr.to_owned(), source.to_owned());

        assert!(!model.error().is_empty(), "{attr} {source}");
        assert_eq!(model.job(), "");
    }
}

#[test]
fn a_check_names_each_source_that_failed() {
    let mut model = PinsModel::default();
    let unstable = Origin::Channel("nixos-unstable".parse().unwrap());

    check(
        &mut model,
        vec![
            (unstable, Ok(REV.parse().unwrap())),
            (Origin::Pull(7), Err(PinsError::NoModules)),
        ],
    );

    assert_eq!(model.newest()["channel:nixos-unstable"], REV);
    assert_eq!(
        model.error(),
        "nixpkgs #7: The list of nixos-hardware modules cannot be read."
    );
}

#[test]
fn an_updated_source_has_nothing_newer() {
    let mut model = PinsModel::default();
    let newer = || vec![(Origin::Pull(7), Ok(REV.parse().unwrap()))];

    let update = |updated: &mut PinsModel, result| {
        let reply = updated.request.pretend(Job::Update, result);
        updated.handle(PinsMsg::Updated(reply));
    };

    check(&mut model, newer());
    update(&mut model, Err(Unanswered::Failed(PinsError::NoModules)));
    assert_eq!(model.newest()["pull:7"], REV);

    for end in [Update::Staged, Update::Current] {
        check(&mut model, newer());
        update(&mut model, Ok((Origin::Pull(7), end)));
        assert_eq!(model.newest(), json!({}));
    }
}

#[test]
fn the_dialog_only_drops_its_own_error() {
    let mut model = PinsModel::default();
    check(
        &mut model,
        vec![(Origin::Pull(7), Err(PinsError::NoModules))],
    );

    model.forget();
    assert_ne!(model.error(), "");

    model.look_up("$(id)".to_owned(), "pull:7".to_owned());
    assert_eq!(model.failed(), "look-up");
    model.forget();
    assert_eq!(model.error(), "");
}

/// A package of the old nixpkgs would be staged for another flake.
#[test]
fn another_target_drops_what_was_found_and_the_job() {
    let mut model = PinsModel::default();
    let reply = model.request.pretend(Job::LookUp, Ok(found()));
    model.handle(PinsMsg::Found(reply));
    let late = model.request.pretend(Job::LookUp, Ok(found()));

    model.handle(PinsMsg::Reset);
    model.handle(PinsMsg::Found(late));

    assert_eq!(model.found(), Value::Null);
    assert_eq!(model.job(), "");
}
