use super::source::{catch_up, fetch_source, from_github, from_pull, refused};
use super::*;
use crate::models::recorded;

fn set_every_extra(model: &mut CustomiseModel) {
    for extra in [
        Extra::ConfigureFlags,
        Extra::CmakeFlags,
        Extra::MesonFlags,
        Extra::CompilerFlags,
        Extra::BuildInputs,
        Extra::NativeBuildInputs,
    ] {
        model.draft.extras.insert(extra, vec!["zlib".to_owned()]);
    }
}

#[test]
fn the_model_is_recorded() {
    let mut model = model();
    let argument = set(&mut model, "withTls", "switch", json!(false));
    assert_eq!(argument, "");

    let without_extras = model.draft();

    set_every_extra(&mut model);

    fetched(&mut model, Ok(patch("fix.patch").into()));
    model.take_patch();
    fetched(&mut model, Ok(patch("more.patch").into()));

    let plain_patch = model.patch();
    let without_time = model.info();
    fetched(&mut model, Ok(from_pull("other/tool", 7)));
    model.took = Some(Duration::from_secs(90));

    fetch_source(&mut model, None);
    let without_size = model.draft();
    fetch_source(&mut model, Some(4096));
    model.keep_patch("paths.patch".to_owned(), false);
    model.versions = vec![TaggedVersion {
        tag: "v1.1".parse().unwrap(),
        version: "1.1".parse().unwrap(),
    }];

    catch_up(&mut model);

    model.rebuilds = Some(Rebuilds {
        packages: 4,
        rebuilt: 2,
    });
    model.standings.vanished = [
        (
            "python3Packages.tool".into(),
            Some(vec!["withGone".to_owned()]),
        ),
        ("gone".into(), None),
    ]
    .into();

    recorded::check(
        "customise",
        &[
            ("rebuilds", model.rebuilds()),
            ("rebuilds", Value::Null),
            ("info", model.info()),
            ("info", without_time),
            ("info", refused("python3Packages.tool").info()),
            ("info", from_github().info()),
            ("info", Value::Null),
            ("draft", model.draft()),
            ("draft", without_extras),
            ("draft", without_size),
            ("patch", model.patch()),
            ("patch", plain_patch),
            ("patch", Value::Null),
            ("versions", model.versions()),
            ("caught_up", model.caught_up()),
            ("vanished", model.vanished()),
            ("argument", model.argument("withTls".to_owned())),
            ("argument", Value::Null),
        ],
    );
}
