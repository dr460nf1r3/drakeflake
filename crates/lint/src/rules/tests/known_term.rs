use super::count;
use crate::source::Lang;

const RULE: &str = "known-term";

#[test]
fn a_term_the_glossary_lacks_is_reported_in_pages_and_scripts() {
    for (term, findings) in [("flake", 0), ("flak", 1), ("", 1), ("Flake", 1)] {
        let page = format!("FieldLabel {{\n    term: \"{term}\"\n}}\n");
        let script = format!("function f() {{ return {{ term: \"{term}\" }}; }}\n");

        assert_eq!(count(Lang::Qml, RULE, &page), findings, "{term:?}");
        assert_eq!(count(Lang::Js, RULE, &script), findings, "{term:?}");
    }
}

#[test]
fn a_term_from_elsewhere_passes() {
    let page = "LabelTerm {\n    property string term: \"\"\n    term: field.term\n    text: \"flak\"\n}\n";
    assert_eq!(count(Lang::Qml, RULE, page), 0);
}
