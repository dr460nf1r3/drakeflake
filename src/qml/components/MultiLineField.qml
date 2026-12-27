pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami

// Used instead of Controls.TextArea, whose Breeze implementation logs a warning on creation.
Rectangle {
    id: field

    property alias text: edit.text
    property alias font: edit.font
    property string placeholderText: ""
    property string purpose: ""
    readonly property bool editing: edit.activeFocus
    readonly property bool focused: edit.focus

    signal textEdited(string text)

    baselineOffset: edit.y + edit.baselineOffset
    implicitHeight: Math.max(Kirigami.Units.gridUnit * 5, edit.implicitHeight + Kirigami.Units.smallSpacing * 4)
    radius: Kirigami.Units.cornerRadius
    color: enabled ? Kirigami.Theme.backgroundColor : Qt.darker(Kirigami.Theme.backgroundColor, 1.3)
    border.width: 1
    border.color: edit.activeFocus ? Kirigami.Theme.highlightColor : Qt.alpha(Kirigami.Theme.textColor, 0.25)
    opacity: enabled ? 1 : 0.6
    Kirigami.Theme.colorSet: Kirigami.Theme.View
    Kirigami.Theme.inherit: false

    TextEdit {
        id: edit

        function moveFocus(forward: bool): void {
            const next = edit.nextItemInFocusChain(forward);
            if (next)
                next.forceActiveFocus(forward ? Qt.TabFocusReason : Qt.BacktabFocusReason);
        }

        objectName: "input"
        anchors.fill: parent
        anchors.margins: Kirigami.Units.smallSpacing * 2
        wrapMode: TextEdit.Wrap
        selectByMouse: true
        textFormat: TextEdit.PlainText
        color: Kirigami.Theme.textColor
        selectionColor: Kirigami.Theme.highlightColor
        selectedTextColor: Kirigami.Theme.highlightedTextColor
        font.family: Kirigami.Theme.defaultFont.family
        activeFocusOnTab: true
        Accessible.role: Accessible.EditableText
        Accessible.name: field.purpose.replace(/:$/, "")
        Accessible.multiLine: true

        // TextEdit has no textEdited signal. activeFocus filters out programmatic changes.
        onTextChanged: if (edit.activeFocus)
            field.textEdited(edit.text)
        // Nix is indented with spaces, so Tab always leaves the field instead of inserting a tab.
        Keys.onTabPressed: edit.moveFocus(true)
        Keys.onBacktabPressed: edit.moveFocus(false)
    }

    FieldMenu {
        objectName: "fieldMenu"
        target: edit

        onEdited: if (!edit.activeFocus)
            field.textEdited(edit.text)
    }

    Controls.Label {
        objectName: "placeholder"
        anchors.fill: edit
        visible: edit.text.length === 0 && !edit.activeFocus
        text: field.placeholderText
        opacity: 0.75
        font: edit.font
        wrapMode: Text.Wrap
    }

    TapHandler {
        onTapped: edit.forceActiveFocus()
    }
}
