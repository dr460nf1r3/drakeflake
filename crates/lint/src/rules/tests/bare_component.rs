use super::count;
use crate::source::Lang;

const RULE: &str = "no-bare-component";

#[test]
fn a_control_with_a_wrapper_is_reported() {
    for control in [
        "ComboBox",
        "Controls.CheckBox",
        "Kirigami.SearchField",
        "Kirigami.FormLayout",
    ] {
        let page = format!("Item {{\n    {control} {{}}\n}}\n");
        assert_eq!(count(Lang::Qml, RULE, &page), 1, "{control}");
    }

    let script = "function open(url) { Qt.openUrlExternally(url); }\n";
    assert_eq!(count(Lang::Js, RULE, script), 1);
}

#[test]
fn the_wrappers_and_an_explained_use_pass() {
    let page = "Item {\n    SearchField {}\n    FilterPicker {}\n}\n";
    assert_eq!(count(Lang::Qml, RULE, page), 0);

    let owner = "// drakeflake-lint: allow(no-bare-component) this is the wrapper\nComboBox {}\n";
    assert_eq!(count(Lang::Qml, RULE, owner), 0);
}
