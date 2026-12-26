use crate::finding::Finding;
use crate::rule::Rule;
use crate::source::{Lang, Source};

const WRAPPED: &[(&str, &str)] = &[
    ("ComboBox", "Use `FilterPicker`."),
    (
        "Controls.CheckBox",
        "Use `CheckBox` of the components, whose frame is visible in a dark theme.",
    ),
    (
        "Controls.RadioButton",
        "Use `RadioButton` of the components, whose frame is visible in a dark theme.",
    ),
    (
        "Controls.Switch",
        "Use `Switch` of the components, whose frame is visible in a dark theme.",
    ),
    ("Kirigami.AbstractCard", "Use `Card`."),
    (
        "Kirigami.FormLayout",
        "Use a `GridLayout` with `FieldLabel`.",
    ),
    (
        "Kirigami.InlineMessage",
        "Use `InlineMessage` of the components, which keeps its buttons off the text.",
    ),
    ("Kirigami.SearchField", "Use `SearchField`."),
    ("QQC2.ComboBox", "Use `FilterPicker`."),
    ("Qt.openUrlExternally", "Use `app.openExternal`."),
];

pub fn check(source: &Source<'_>) -> Vec<Finding> {
    if source.lang == Lang::Rust {
        return Vec::new();
    }

    let components = source
        .nodes_of_kind("ui_object_definition")
        .into_iter()
        .filter_map(|object| object.child_by_field_name("type_name"));

    let calls = source
        .nodes_of_kind("call_expression")
        .into_iter()
        .filter_map(|call| call.child_by_field_name("function"));

    components
        .chain(calls)
        .filter_map(|used| {
            let name = source.node_text(used);
            let (_, fix) = WRAPPED.iter().find(|(wrapped, _)| *wrapped == name)?;

            Some(Finding::new(
                used.start_position(),
                Rule::BareComponent,
                format!("`{name}` is used without its wrapper."),
                fix,
            ))
        })
        .collect()
}
