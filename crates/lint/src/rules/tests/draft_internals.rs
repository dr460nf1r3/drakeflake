use super::count;
use crate::source::Lang;

const RULE: &str = "no-draft-internals";

#[test]
fn reaching_into_the_drafts_is_reported() {
    for text in ["app.drafts.byKey", "root.app.drafts.byTarget[key]"] {
        let script = format!("function f(app) {{ return {text}; }}\n");
        let page = format!("Item {{\n    property var value: {text}\n}}\n");

        assert_eq!(count(Lang::Js, RULE, &script), 1, "{text}");
        assert_eq!(count(Lang::Qml, RULE, &page), 1, "{text}");
    }
}

#[test]
fn asking_the_drafts_passes() {
    for text in ["app.drafts.of(name, \"\")", "drafts.byKey", "index.byKey"] {
        let script = format!("function f(app) {{ return {text}; }}\n");
        assert_eq!(count(Lang::Js, RULE, &script), 0, "{text}");
    }
}
