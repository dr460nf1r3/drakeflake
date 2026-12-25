use super::*;
use crate::models::recorded;

#[test]
fn the_model_is_recorded() {
    let mut model = model();
    let argument = set(&mut model, "withTls", "switch", json!(false));
    assert_eq!(argument, "");

    let without_extras = model.draft();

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

    fetched(&mut model, Ok(patch("fix.patch")));
    model.take_patch();
    fetched(&mut model, Ok(patch("more.patch")));
    model.rebuilds = Some(Rebuilds {
        packages: 4,
        rebuilt: 2,
    });
    model.vanished = [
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
            ("info", Value::Null),
            ("draft", model.draft()),
            ("draft", without_extras),
            ("patch", model.patch()),
            ("patch", Value::Null),
            ("vanished", model.vanished()),
            ("argument", model.argument("withTls".to_owned())),
            ("argument", Value::Null),
        ],
    );
}
