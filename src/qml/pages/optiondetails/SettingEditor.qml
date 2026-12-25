pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

GridLayout {
    id: editor

    required property string optionName
    required property bool editable
    required property var info
    required property string editText
    required property string inputMode
    required property string priority
    required property var priorityInfo
    required property string shownPriority
    required property var changes
    required property string specialisation
    required property bool specialisationsAllowed
    required property var elsewhere
    // A single value of a specialisation always wins, so there is nothing to choose.
    readonly property bool priorityShown: editor.specialisation.length === 0 || editor.priorityInfo.choices.includes("merge")
    required property bool hostScopeAllowed
    required property string scopeHost
    required property string currentHost
    required property string hostState
    readonly property bool expressionMode: editor.inputMode === "expression"

    signal edited(string text)
    signal settingsEdited(string mode, string priority)
    signal scopePicked(string specialisation, string host)

    columns: 2
    columnSpacing: Kirigami.Units.largeSpacing
    rowSpacing: Kirigami.Units.smallSpacing

    FieldLabel {
        text: qsTr("Enter as:")
    }

    FilterPicker {
        objectName: "inputModeBox"
        Layout.minimumWidth: Kirigami.Units.gridUnit * 12
        options: [
            {
                value: "typed",
                label: qsTr("Value")
            },
            {
                value: "expression",
                label: qsTr("Nix expression")
            }
        ]
        currentValue: editor.expressionMode ? "expression" : "typed"
        purpose: qsTr("Enter as")

        onPicked: value => editor.settingsEdited(value, editor.priority)
    }

    FieldLabel {
        text: qsTr("Value:")
    }

    ColumnLayout {
        Layout.fillWidth: true
        spacing: 0

        // One editor per option, so switching options drops the typed text and validation state.
        Repeater {
            model: editor.editable && !editor.expressionMode ? [editor.optionName] : []

            delegate: ValueEditor {
                required property string modelData

                Layout.fillWidth: true
                info: editor.info
                text: editor.editText

                onEdited: text => editor.edited(text)
            }
        }

        MultiLineField {
            id: expressionField

            objectName: "expressionField"
            purpose: qsTr("Nix expression")
            visible: editor.expressionMode
            Layout.fillWidth: true
            font.family: Kirigami.Theme.fixedWidthFont.family
            placeholderText: qsTr("Nix expression with config, lib and pkgs, e.g. config.networking.hostName + \"-vm\"")

            // Assigned (not bound) while not editing, so typing keeps the cursor.
            Binding on text {
                when: !expressionField.editing
                value: editor.editText
                restoreMode: Binding.RestoreNone
            }

            onTextEdited: text => {
                if (text !== editor.editText)
                    editor.edited(text);
            }
        }
    }

    SecretWarning {
        Layout.fillWidth: true
        Layout.columnSpan: 2
        file: editor.info.secretFile ?? null
    }

    FieldLabel {
        visible: editor.priorityShown
        text: qsTr("Priority:")
    }

    PriorityPicker {
        Layout.fillWidth: true
        visible: editor.priorityShown
        choices: editor.priorityInfo.choices
        implicitChoice: editor.priorityInfo.implicit
        shownPriority: editor.shownPriority

        onPicked: priority => editor.settingsEdited(editor.inputMode, priority)
    }

    FieldLabel {
        visible: editor.hostScopeAllowed
        text: qsTr("Applies to:")
    }

    HostScopePicker {
        Layout.fillWidth: true
        visible: editor.hostScopeAllowed
        changes: editor.changes
        specialisation: editor.specialisation
        specialisationsAllowed: editor.specialisationsAllowed
        elsewhere: editor.elsewhere
        scopeHost: editor.scopeHost
        currentHost: editor.currentHost
        hostState: editor.hostState

        onPicked: (specialisation, host) => editor.scopePicked(specialisation, host)
    }
}
