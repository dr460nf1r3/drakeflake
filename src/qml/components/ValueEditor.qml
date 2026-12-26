pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../main/kinds.js" as Kinds

ColumnLayout {
    id: editor

    property var info: ({})
    property string text: ""
    // A list of numbers or packages, whose items stand on one line.
    property bool byWords: false
    readonly property string kind: editor.info.kind || Kinds.editorRaw
    readonly property bool nullable: editor.info.nullable === true
    // A longer word can start with "null", so typing it does not lock the field before the field is left.
    property bool typing: false
    readonly property bool isNull: editor.nullable && editor.text === "null" && !editor.typing

    // SpinBox is limited to 32-bit. Wider ranges use a text field.
    readonly property bool spinnable: editor.kind === Kinds.editorInt && editor.info.min !== null && editor.info.min !== undefined && editor.info.max !== null && editor.info.max !== undefined && editor.info.min >= -2147483647 && editor.info.max <= 2147483647

    signal edited(string text)

    spacing: Kirigami.Units.smallSpacing

    Controls.CheckBox {
        id: nullCheck

        objectName: "nullCheck"
        visible: editor.nullable
        text: qsTr("Unset (null)")
        checked: editor.isNull

        onToggled: {
            editor.typing = false;
            editor.edited(nullCheck.checked ? "null" : editor.kind === Kinds.editorBool ? "false" : editor.spinnable ? String(editor.info.min) : "");
        }
    }

    Controls.CheckBox {
        id: boolCheck

        objectName: "boolCheck"
        visible: editor.kind === Kinds.editorBool
        enabled: !editor.isNull
        text: qsTr("Enabled")
        checked: editor.text === "true"

        onToggled: editor.edited(boolCheck.checked ? "true" : "false")
    }

    Controls.SpinBox {
        id: intSpin

        objectName: "intSpin"
        visible: editor.spinnable
        enabled: !editor.isNull
        editable: true
        // An unset value sits one below the minimum, so the minimum itself can be entered.
        from: editor.spinnable ? editor.info.min - (editor.text === "" ? 1 : 0) : 0
        to: editor.spinnable ? editor.info.max : 0
        value: {
            const parsed = parseInt(editor.text);
            return isNaN(parsed) ? intSpin.from : parsed;
        }
        textFromValue: (value, locale) => editor.spinnable && value < editor.info.min ? "" : Number(value).toLocaleString(locale, "f", 0)
        Layout.minimumWidth: Kirigami.Units.gridUnit * 8

        onValueModified: editor.edited(String(intSpin.value))
    }

    FilterPicker {
        id: enumCombo

        objectName: "enumCombo"
        Layout.minimumWidth: Kirigami.Units.gridUnit * 12
        visible: editor.kind === Kinds.editorEnum
        enabled: !editor.isNull
        options: (editor.info.choices || []).map(choice => ({
                    value: choice,
                    label: choice
                }))
        currentValue: editor.text
        displayText: enumCombo.currentLabel || qsTr("Choose…")

        onPicked: value => editor.edited(value)
    }

    Controls.TextField {
        id: valueField

        objectName: "valueField"
        visible: (editor.kind === Kinds.editorInt && !editor.spinnable) || [Kinds.editorFloat, Kinds.editorString, Kinds.editorPath, Kinds.editorPackage].indexOf(editor.kind) >= 0
        enabled: !editor.isNull
        Layout.fillWidth: true
        text: editor.isNull ? "" : editor.text
        font.family: editor.kind === Kinds.editorPath || editor.kind === Kinds.editorPackage ? Kirigami.Theme.fixedWidthFont.family : Kirigami.Theme.defaultFont.family
        placeholderText: {
            switch (editor.kind) {
            case Kinds.editorInt:
                return qsTr("Whole number");
            case Kinds.editorFloat:
                return qsTr("Number");
            case Kinds.editorPath:
                return "/absolute/path";
            case Kinds.editorPackage:
                return qsTr("Package attribute, e.g. firefox or kdePackages.kate");
            default:
                return qsTr("Text");
            }
        }
        inputMethodHints: editor.kind === Kinds.editorInt || editor.kind === Kinds.editorFloat ? Qt.ImhFormattedNumbersOnly : Qt.ImhNone

        onTextEdited: {
            editor.typing = true;
            editor.edited(valueField.text);
        }
        // Not activeFocus, which a context menu or another window takes away for a moment.
        onFocusChanged: if (!valueField.focus)
            editor.typing = false

        FieldMenu {
            target: valueField
        }
    }

    MultiLineField {
        id: area

        objectName: "area"
        purpose: qsTr("Value")
        visible: [Kinds.editorText, Kinds.editorList, Kinds.editorRaw].indexOf(editor.kind) >= 0
        enabled: !editor.isNull
        Layout.fillWidth: true
        font.family: editor.kind === Kinds.editorRaw || editor.kind === Kinds.editorList ? Kirigami.Theme.fixedWidthFont.family : Kirigami.Theme.defaultFont.family
        placeholderText: {
            switch (editor.kind) {
            case Kinds.editorList:
                return editor.byWords ? qsTr("Items separated by spaces") : qsTr("One item per line");
            case Kinds.editorRaw:
                return /package/.test(editor.info.type || "") ? qsTr("Nix expression, e.g. pkgs.fish") : qsTr("Nix expression, e.g. { foo = \"bar\"; }");
            default:
                return qsTr("Text");
            }
        }

        // Assigned (not bound) while not editing, so typing keeps the cursor.
        Binding on text {
            when: !area.editing
            value: editor.isNull ? "" : editor.text
            // Keep the text when editing starts (the default restores the old value).
            restoreMode: Binding.RestoreNone
        }

        onTextEdited: text => {
            if (text === editor.text)
                return;
            editor.typing = true;
            editor.edited(text);
        }
        onFocusedChanged: if (!area.focused)
            editor.typing = false
    }
}
