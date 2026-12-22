use super::*;

#[test]
fn expressions_have_no_placeholders_left() {
    let trees = [
        OptionSource::System,
        OptionSource::HomeManager("alice".into()),
    ];

    for tree in &trees {
        for template in [SNAPSHOT, SELECTED, OPTIONS_DOC] {
            let text = tree.specialise(template, &[("__NAMES__", "[ ]")]).unwrap();
            assert!(next_placeholder(&text).is_none(), "{tree:?}: {text}");
        }
    }

    let home = OptionSource::HomeManager("alice".into())
        .specialise(SNAPSHOT, &[])
        .unwrap();

    assert!(home.contains("cfgRoot = (sys.config.home-manager.users.${\"alice\"})"));
    assert!(resolve(VALUES).unwrap().contains("valueAt w.l"));
}

#[test]
fn placeholder_text_inside_a_value_stays_text() {
    let filled = fill(
        "f __A__ __B__ x__a__ __",
        &[("__A__", "\"__B__ __SHARD__\""), ("__B__", "__A__")],
    )
    .unwrap();

    assert_eq!(filled, "f \"__B__ __SHARD__\" __A__ x__a__ __");

    let user = OptionSource::HomeManager("__CONFIG__".into())
        .specialise(SNAPSHOT, &[])
        .unwrap();

    assert!(user.contains("${\"__CONFIG__\"}"), "{user}");
}

#[test]
fn fragments_are_filled_with_the_same_values() {
    let filled = fill("__SIMPLIFY__", &[("__CONFIG__", "cfg")]).unwrap();

    assert!(filled.contains("cfg"));
    assert!(next_placeholder(&filled).is_none());
}

#[test]
#[cfg_attr(debug_assertions, should_panic(expected = "__HOST__ has no value"))]
fn a_placeholder_without_a_value_is_an_error() {
    assert!(matches!(
        fill("x __HOST__", &[]),
        Err(FlakeError::UnfilledPlaceholder(name)) if name == "__HOST__"
    ));
}

#[test]
fn undocumented_marker_matches_the_walker() {
    assert!(OPTIONS_DOC.contains(UNDOCUMENTED));
}
