use drakeflake_render::OptionName;

use super::*;
use crate::hub::test_support::bool_state;

#[test]
fn the_settings_since_the_last_build_are_named() {
    let unbuilt = Unbuilt::default();
    let target = local_target(Path::new("/flake"));
    let other = local_target(Path::new("/other"));

    let first = bool_state(&[("a", "true")]);
    let second = bool_state(&[("a", "true"), ("b", "true")]);
    let third = bool_state(&[("a", "false"), ("b", "true")]);

    unbuilt.note_saved(&target, first);
    unbuilt.note_saved(&target, second);
    assert_eq!(
        unbuilt.options(&target, &third),
        ["a", "b"].map(OptionName::from)
    );

    assert_eq!(unbuilt.options(&other, &third).len(), 0);

    unbuilt.note_built();
    assert_eq!(unbuilt.options(&target, &third).len(), 0);
}
