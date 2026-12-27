pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/kinds.js" as Kinds

GridLayout {
    id: editor

    required property string optionName
    required property bool editable
    required property var info
    required property string editText
    required property string inputMode
    required property string validation
    required property string priority
    required property var priorityInfo
    required property string shownPriority
    // What `field_start` answers for the shown priority.
    required property var start
    required property var changes
    required property string specialisation
    required property bool specialisationsAllowed
    required property var elsewhere
    required property bool hostScopeAllowed
    required property string scopeHost
    required property string currentHost
    required property string hostState
    readonly property alias valueField: valueField
    readonly property bool expressionMode: editor.inputMode === "expression"
    // Puts a label on the middle of the first line next to it.
    readonly property real labelMargin: Math.round((modeBox.implicitHeight - modeLabel.implicitHeight) / 2)

    signal edited(string text)
    signal settingsEdited(string mode, string priority)
    signal scopePicked(string specialisation, string host)

    columns: 2
    columnSpacing: Kirigami.Units.largeSpacing
    rowSpacing: Kirigami.Units.smallSpacing

    FieldLabel {
        id: modeLabel

        Layout.topMargin: editor.labelMargin
        text: qsTr("Enter as:")
    }

    FilterPicker {
        id: modeBox

        objectName: "inputModeBox"
        Layout.minimumWidth: Kirigami.Units.gridUnit * 14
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
        Layout.topMargin: editor.labelMargin
        text: qsTr("Value:")
    }

    ColumnLayout {
        id: valueField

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
                byWords: editor.start.byWords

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

        ItemsNote {
            Layout.fillWidth: true
            Layout.topMargin: Kirigami.Units.smallSpacing
            info: editor.info
            start: editor.start
            text: editor.editText
            typed: !editor.expressionMode
        }

        // One line is kept free, so the buttons below stay where they are while a value is typed.
        Controls.Label {
            id: validationLabel

            Layout.fillWidth: true
            Layout.minimumHeight: Math.ceil(lineMetrics.height)
            wrapMode: Text.Wrap
            textFormat: Text.PlainText
            color: Kirigami.Theme.negativeTextColor
            text: editor.validation

            FontMetrics {
                id: lineMetrics

                font: validationLabel.font
            }
        }
    }

    SecretWarning {
        Layout.fillWidth: true
        Layout.columnSpan: 2
        file: editor.info.secretFile ?? null
    }

    FieldLabel {
        visible: editor.priorityInfo.choices.length > 0
        Layout.topMargin: editor.labelMargin
        text: qsTr("Priority:")
        term: "priority"
    }

    PriorityPicker {
        Layout.fillWidth: true
        visible: editor.priorityInfo.choices.length > 0
        choices: editor.priorityInfo.choices
        implicitChoice: editor.priorityInfo.implicit
        shownPriority: editor.shownPriority
        // The text of the field follows the priority, and needs the current items for that.
        reading: editor.info.valueState === Kinds.valueLoading

        onPicked: priority => editor.settingsEdited(editor.inputMode, priority)
    }

    FieldLabel {
        visible: editor.hostScopeAllowed
        Layout.topMargin: editor.labelMargin
        text: qsTr("Applies to:")
        term: "host"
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
