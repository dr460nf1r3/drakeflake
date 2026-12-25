use super::*;
use crate::models::recorded;

#[test]
fn the_model_is_recorded() {
    let mut other = merged(3);
    other.base = "staging".to_owned();
    other.default_branch = "master".to_owned();

    let mut lost = merged(4);
    lost.input = "gone".to_owned();

    let mut model = shown("nixos-26.11", vec![merged(2), other, lost]);
    model.suggested = Some((5, vec!["hello".into()]));

    recorded::check(
        "pulls",
        &[
            ("pulls", model.pulls()),
            ("inputs", model.inputs()),
            ("settings", model.settings()),
            ("suggested", model.suggested()),
            ("suggested", Value::Null),
            ("inputs_for", model.inputs_for("5".to_owned())),
        ],
    );
}
