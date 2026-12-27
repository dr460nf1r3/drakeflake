pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/kinds.js" as Kinds
import "../optiondetails"

ColumnLayout {
    id: details

    required property var app
    required property var info
    required property var changes
    required property string text
    required property string mode
    required property string priority
    required property string specialisation
    required property bool settable
    readonly property var priorities: details.changes.priority_choices(details.info.type, details.text, details.mode, details.specialisation)

    signal edited(var change)
    signal priorityPicked(string priority)

    objectName: "fieldDetails"
    spacing: Kirigami.Units.smallSpacing

    GridLayout {
        Layout.fillWidth: true
        visible: details.settable
        columns: 2
        columnSpacing: Kirigami.Units.largeSpacing
        rowSpacing: Kirigami.Units.smallSpacing

        FieldLabel {
            id: modeLabel

            Layout.topMargin: Math.round((modeBox.implicitHeight - modeLabel.implicitHeight) / 2)
            text: qsTr("Enter as:")
        }

        FilterPicker {
            id: modeBox

            objectName: "fieldMode"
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
            currentValue: details.mode
            purpose: qsTr("Enter as")

            onPicked: value => details.edited({
                    mode: value
                })
        }

        FieldLabel {
            Layout.topMargin: modeLabel.Layout.topMargin
            visible: priorityPicker.visible
            text: qsTr("Priority:")
        }

        PriorityPicker {
            id: priorityPicker

            Layout.fillWidth: true
            visible: details.priorities.choices.length > 0
            choices: details.priorities.choices
            implicitChoice: details.priorities.implicit
            shownPriority: details.priority || details.priorities.implicit
            reading: details.info.valueState === Kinds.valueLoading

            onPicked: priority => details.priorityPicked(priority)
        }
    }

    Controls.Label {
        objectName: "fieldDescription"
        Layout.fillWidth: true
        text: details.app.docText(details.info.description || "")
        textFormat: Text.MarkdownText
        wrapMode: Text.Wrap

        onLinkActivated: link => details.app.openExternal(link)
    }

    ReferenceSection {
        Layout.fillWidth: true
        app: details.app
        info: details.info
    }
}
