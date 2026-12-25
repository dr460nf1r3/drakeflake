use std::collections::BTreeSet;

use super::*;

#[test]
fn the_window_declares_every_model() {
    let declared: BTreeSet<_> = include_str!("../../../../src/qml/Main.qml")
        .lines()
        .filter_map(|line| line.split_once("property var "))
        .filter_map(|(_, rest)| rest.split(':').next())
        .filter(|name| name.ends_with("Model"))
        .collect();

    assert_eq!(declared, Models::QML_NAMES.iter().copied().collect());
}
