use super::*;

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

#[test]
fn a_found_package_is_staged_once() {
    let mut model = PinsModel::default();
    model.handle(PinsMsg::Found(Ok(found())));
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
fn a_cancelled_job_leaves_no_error() {
    let mut model = PinsModel {
        job: Job::LookUp,
        ..PinsModel::default()
    };

    let cancelled = drakeflake_exec::ExecError::Cancelled(None);

    model.handle(PinsMsg::Found(Err(PinsError::Github(cancelled.into()))));

    assert_eq!(model.job(), "");
    assert_eq!(model.error(), "");
}

#[test]
fn a_check_names_each_source_that_failed() {
    let mut model = PinsModel::default();
    let unstable = Origin::Channel("nixos-unstable".parse().unwrap());

    model.handle(PinsMsg::Checked(vec![
        (unstable, Ok(REV.parse().unwrap())),
        (Origin::Pull(7), Err(PinsError::NoSystem)),
    ]));

    assert_eq!(model.newest()["channel:nixos-unstable"], REV);
    assert_eq!(model.error(), "nixpkgs #7: No system is loaded.");
}
