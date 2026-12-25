use std::collections::BTreeSet;

use super::*;
use crate::hub::test_support::script_cases;

#[test]
fn every_shown_operation_has_its_texts() {
    let shown: BTreeSet<&str> = Operation::ALL
        .iter()
        .filter(|operation| operation.reporting() == Reporting::Shown)
        .map(|operation| operation.name())
        .collect();

    assert_eq!(
        script_cases(include_str!("../../../../../../src/qml/main/operations.js")),
        shown
    );
}

#[test]
fn the_pages_compare_with_real_names() {
    let pages = [
        include_str!("../../../../../../src/qml/pages/history/GitCard.qml"),
        include_str!("../../../../../../src/qml/pages/inputs/InputPlanPage.qml"),
    ];

    let compared: Vec<&str> = pages
        .iter()
        .flat_map(|page| page.lines())
        .filter(|line| line.contains(".operation"))
        .flat_map(|line| line.split('"').skip(1).step_by(2))
        .collect();

    assert_eq!(
        compared,
        [Operation::GitFetch, Operation::GitPull, Operation::FixFlake].map(Operation::name)
    );
}
