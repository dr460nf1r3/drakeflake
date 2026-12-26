use super::count;
use crate::source::Lang;

const RULE: &str = "ui-text";

fn hits(control: &str, property: &str, text: &str) -> usize {
    count(
        Lang::Qml,
        RULE,
        &format!("{control} {{\n    {property}: qsTr(\"{text}\")\n}}\n"),
    )
}

#[test]
fn three_dots_and_open_plurals_are_reported_everywhere() {
    assert_eq!(hits("Label", "text", "Reading..."), 1);
    assert_eq!(hits("Label", "text", "Saved %1 file(s)"), 1);
    assert_eq!(hits("Label", "text", "Reading…"), 0);

    let script = "function name(count) {\n    return qsTranslate(\"Page\", \"%1 node(s)\");\n}\n";
    assert_eq!(count(Lang::Js, RULE, script), 1);
}

#[test]
fn a_placeholder_ends_without_an_ellipsis() {
    assert_eq!(hits("SearchField", "placeholderText", "Search options…"), 1);
    assert_eq!(hits("SearchField", "placeholderText", "Search options"), 0);
}

#[test]
fn known_actions_have_one_name() {
    for name in ["Reload", "Read Again", "Check Again", "Scan Now"] {
        assert_eq!(hits("Kirigami.Action", "text", name), 1, "{name}");
    }

    assert_eq!(hits("Kirigami.Action", "text", "Refresh"), 0);
}

#[test]
fn buttons_and_actions_are_in_title_case() {
    assert_eq!(hits("Kirigami.Action", "text", "Open settings"), 1);
    assert_eq!(hits("Controls.Button", "text", "clean Up"), 1);

    for text in [
        "Clean Up…",
        "Nodes with Another User",
        "Install nh",
        "Update All (%1)",
        "Edit flake.nix",
        "Run in VM",
        "Console (running)",
        "Why is it here?",
        "%1, line %2",
        "1 input of its own",
    ] {
        assert_eq!(hits("LabelButton", "text", text), 0, "{text}");
    }

    assert_eq!(hits("IconButton", "text", "Move up"), 0);
    assert_eq!(hits("Kirigami.Action", "tooltip", "Read it again"), 0);
}

#[test]
fn check_boxes_and_switches_are_in_sentence_case() {
    assert_eq!(hits("Controls.CheckBox", "text", "Keep Dev Shells"), 1);
    assert_eq!(hits("Controls.Switch", "text", "Start at Login"), 1);

    for text in [
        "Keep dev shells of direnv",
        "Update Home Manager",
        "Show in KRunner",
        "Off",
    ] {
        assert_eq!(hits("Controls.CheckBox", "text", text), 0, "{text}");
    }
}

#[test]
fn both_texts_of_a_choice_are_read_and_arguments_are_not() {
    let choice = "Kirigami.Action {\n    text: busy ? qsTr(\"stop it\") : qsTr(\"start it\")\n}\n";
    assert_eq!(count(Lang::Qml, RULE, choice), 2);

    let argument = "Kirigami.Action {\n    text: qsTr(\"Deploy %1\").arg(qsTr(\"this node\"))\n}\n";
    assert_eq!(count(Lang::Qml, RULE, argument), 0);
}
