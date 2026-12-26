use super::*;
use crate::hub::test_support::script_cases;

#[test]
fn every_check_has_its_texts() {
    let keys: BTreeSet<&str> = CHECKS.iter().map(|check| check.key).collect();

    assert_eq!(
        script_cases(include_str!(
            "../../../../../../../src/qml/pages/actions/hardware.js"
        )),
        keys
    );
}
