use drakeflake_customise::{Package, PatchError};
use drakeflake_state::{Argument, Extra};
use serde_json::json;

use super::*;
use crate::hub::CustomiseNumber;
use crate::hub::customise::{Answer, CustomiseMsg};

const SOURCE: &str = "{\n  lib,\n  openssl,\n  withTls ? true,\n  mode ? \"a\",\n}:\n{\n  buildInputs = lib.optional withTls openssl;\n}\n";

fn loaded(attr: &str) -> Answer {
    let at = |line: u8| json!(["/p.nix", line, 3_u8]);
    let facts = serde_json::from_value(json!({
        "arguments": {
            "lib": {"optional": false, "given": {"kind": "set"}, "at": at(2)},
            "openssl": {"optional": false, "given": {"kind": "package", "name": "openssl", "version": "3.6"}, "at": at(3)},
            "withTls": {"optional": true, "given": {}, "at": at(4)},
            "mode": {"optional": true, "given": {}, "at": at(5)},
        },
        "source": {"given": false, "readOnly": false, "special": false},
        "top": true, "version": "1.0", "wraps": false, "unwrapped": null,
        "sources": {"/p.nix": SOURCE},
        "attributes": true, "tools": ["cmake"], "configures": true, "tests": true,
    }))
    .unwrap();

    Answer::Loaded(Ok(Some(Box::new(Loaded {
        package: Package::new(attr.into(), facts),
        suggestions: [].into(),
    }))))
}

/// As if a job was started, without asking Nix.
fn begin(model: &mut CustomiseModel, job: Job) -> CustomiseNumber {
    model.number = model.number.next();
    model.job = job;
    model.number
}

fn finish(model: &mut CustomiseModel, job: Job, answer: Answer) {
    let number = begin(model, job);
    model.handle(CustomiseMsg::Done(number, answer));
}

/// As after `open`, without asking Nix.
fn model() -> CustomiseModel {
    let mut model = CustomiseModel {
        attr: "tool".into(),
        ..CustomiseModel::default()
    };

    finish(&mut model, Job::Load, loaded("tool"));
    model.refresh();
    model
}

fn patch(name: &str) -> Patch {
    Patch {
        name: name.parse().unwrap(),
        text: "+++ b/x\n".to_owned(),
    }
}

fn set(model: &mut CustomiseModel, name: &str, kind: &str, value: Value) -> String {
    model.set_argument(name.to_owned(), kind.to_owned(), value)
}

#[test]
fn arguments_of_nixpkgs_itself_wait_behind_show_all() {
    let mut model = model();
    assert_eq!(model.names(), ["withTls", "openssl", "mode"]);
    assert_eq!(model.info()["others"], 1_i32);

    model.set_show_all(true);
    assert_eq!(model.names(), ["withTls", "openssl", "mode", "lib"]);

    model.search("SSL".to_owned());
    assert_eq!(model.names(), ["openssl"]);
}

#[test]
fn the_answer_of_a_job_that_was_stopped_is_dropped() {
    let mut model = model();
    let stopped = begin(&mut model, Job::Load);
    model.close();
    model.handle(CustomiseMsg::Done(stopped, loaded("tool")));
    assert_eq!(model.info(), Value::Null);

    begin(&mut model, Job::Load);
    model.handle(CustomiseMsg::Done(stopped, loaded("tool")));
    assert_eq!(model.info(), Value::Null, "a newer job took the old answer");
    assert_eq!(model.job(), "load");
}

#[test]
fn an_argument_is_set_and_put_back() {
    let mut model = model();
    assert_eq!(set(&mut model, "withTls", "switch", json!(false)), "");
    assert_eq!(model.rows[0].value, "false");
    assert!(model.changed());
    assert_eq!(
        model.argument("withTls".to_owned())["draft"],
        json!({"switch": false})
    );

    model.reset_argument("withTls".to_owned());
    assert!(!model.changed());

    assert_eq!(set(&mut model, "openssl", "nothing", Value::Null), "");
    assert_eq!(set(&mut model, "jobs", "number", json!(4.0_f64)), "");
    assert_eq!(
        model.draft.arguments.values().collect::<Vec<_>>(),
        [&Argument::Number(4), &Argument::Nothing]
    );
    assert_eq!(model.rows[0].kind, "gone", "the package has no jobs");
}

#[test]
fn what_is_no_nix_code_is_refused() {
    let mut model = model();

    for (name, kind, value) in [
        ("a b", "switch", json!(true)),
        ("openssl", "package", json!("$(id)")),
        ("openssl", "packages", json!(["ok", "a;b"])),
        ("openssl", "expression", json!("a ) b")),
        ("openssl", "unknown", json!(true)),
        ("mode", "switch", json!("yes")),
        ("jobs", "number", json!(1.5_f64)),
        ("jobs", "number", Value::Null),
    ] {
        let error = set(&mut model, name, kind, value);
        assert!(!error.is_empty(), "{name} {kind}");
    }

    assert_ne!(
        model.set_extra("buildInputs".to_owned(), "zlib\n!".to_owned()),
        ""
    );
    assert_ne!(model.set_extra("src".to_owned(), "x".to_owned()), "");
    assert!(!model.changed());
}

#[test]
fn only_checked_changes_are_staged() {
    let mut model = model();
    model.set_extra("cmakeFlags".to_owned(), " -DA=1 \n\n-DB=2".to_owned());
    assert_eq!(model.draft.extras[&Extra::CmakeFlags], ["-DA=1", "-DB=2"]);

    finish(&mut model, Job::Stage, Answer::Verified(Ok(None)));

    let staged = model.hub.mail().changes.take();
    let [ChangesMsg::Customised(attr, custom)] = staged.as_slice() else {
        panic!("one package is staged: {staged:?}");
    };

    assert_eq!((attr.as_str(), custom), ("tool", &model.draft));
    assert!(!model.changed());

    let old = begin(&mut model, Job::Stage);
    model.set_skip_tests(true);
    assert!(!model.checked(), "the check saw other changes");

    begin(&mut model, Job::Stage);
    model.handle(CustomiseMsg::Done(old, Answer::Verified(Ok(None))));
    assert!(model.changed(), "an old answer stages nothing");
}

#[test]
fn unstaged_changes_come_back_with_the_package() {
    let mut model = model();
    assert_eq!(model.unstaged(), "");
    model.set_skip_tests(true);
    finish(
        &mut model,
        Job::Patch,
        Answer::Patch(Ok(patch("fix.patch"))),
    );

    let kept = model.unstaged();
    let draft = model.draft.clone();
    model.open("other".to_owned(), false, String::new());
    assert!(!model.changed());

    model.open("tool".to_owned(), false, kept);
    assert_eq!(model.draft, draft);
    assert!(model.changed());
}

#[test]
fn removing_the_customisation_stages_an_empty_one() {
    let mut model = model();
    model.set_skip_tests(true);
    model.remove();

    let staged = model.hub.mail().changes.take();
    assert!(matches!(
        staged.as_slice(),
        [ChangesMsg::Customised(_, custom)] if custom.is_empty()
    ));
}

#[test]
fn a_patch_is_shown_first_and_never_replaces_another() {
    let mut model = model();

    for _ in 0_u8..2 {
        finish(
            &mut model,
            Job::Patch,
            Answer::Patch(Ok(patch("fix.patch"))),
        );
        assert_eq!(model.patch()["name"], "fix.patch");
        model.take_patch();
    }

    let names: Vec<_> = model
        .draft
        .patches
        .iter()
        .map(|patch| patch.name.as_str())
        .collect();

    assert_eq!(names, ["fix.patch", "fix-2.patch"]);

    finish(
        &mut model,
        Job::Patch,
        Answer::Patch(Err(PatchError::NotAPatch)),
    );
    assert!(model.error().contains("not a patch"));

    model.remove_patch("fix.patch".to_owned());
    assert_eq!(model.draft()["patches"][0]["name"], "fix-2.patch");
}
