use super::count;
use crate::source::Lang;

const RULE: &str = "no-missing-function";

#[test]
fn functions_the_engine_lacks_are_reported_in_pages_and_scripts() {
    for call in [
        "Object.fromEntries(rows)",
        "rows.flatMap(row => row.names)",
        "text.replaceAll(\"a\", \"b\")",
        "structuredClone(row)",
    ] {
        let script = format!("function f() {{ return {call}; }}\n");
        let page = format!("Item {{\n    property var value: {call}\n}}\n");

        assert_eq!(count(Lang::Js, RULE, &script), 1, "{call}");
        assert_eq!(count(Lang::Qml, RULE, &page), 1, "{call}");
    }
}

#[test]
fn functions_the_engine_has_pass() {
    let script = "function f() { return Object.entries(rows).map(row => row.at); }\n";
    assert_eq!(count(Lang::Js, RULE, script), 0);
}
