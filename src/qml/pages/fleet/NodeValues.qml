pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "columns.js" as Columns

// Every value comes from the hive or the node, so each label is plain text.
GridLayout {
    id: values

    required property var modelData
    // What the hive says about the node besides the columns, as `id`, `title` and `value`.
    property var facts: []
    readonly property real cellWidth: Kirigami.Units.gridUnit * 16

    signal tagChosen(string tag)

    columns: Math.max(1, Math.floor((values.width + values.columnSpacing) / (values.cellWidth + values.columnSpacing)))
    columnSpacing: Kirigami.Units.largeSpacing
    rowSpacing: Kirigami.Units.smallSpacing

    Repeater {
        model: values.facts.concat(Columns.columns().filter(column => column.id !== "tags" && !Columns.alwaysShown(column.id)))

        delegate: RowLayout {
            id: entry

            required property var modelData
            readonly property string value: entry.modelData.value ?? Columns.valueText(entry.modelData.id, values.modelData)
            // The tests and the self-test read a value as one text.
            readonly property string text: qsTr("%1: %2").arg(entry.modelData.title, entry.value)

            objectName: "nodeValue_" + entry.modelData.id
            visible: entry.value.length > 0 && entry.value !== Columns.unknown().text
            Layout.preferredWidth: values.cellWidth
            Layout.fillWidth: true
            Layout.alignment: Qt.AlignTop
            spacing: Kirigami.Units.smallSpacing

            Controls.Label {
                Layout.alignment: Qt.AlignTop
                text: qsTr("%1:").arg(entry.modelData.title)
                opacity: 0.75
            }

            Controls.Label {
                Layout.fillWidth: true
                Layout.alignment: Qt.AlignTop
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                text: entry.value
            }
        }
    }

    Flow {
        objectName: "nodeValue_tags"
        visible: (values.modelData.tags || []).length > 0
        Layout.preferredWidth: values.cellWidth
        Layout.fillWidth: true
        Layout.alignment: Qt.AlignTop
        spacing: Kirigami.Units.smallSpacing

        Controls.Label {
            text: qsTr("Tags:")
            opacity: 0.75
        }

        Repeater {
            model: values.modelData.tags || []

            delegate: TagButton {
                id: tagButton

                required property string modelData

                objectName: "nodeValueTag_" + tagButton.modelData
                text: tagButton.modelData

                onClicked: values.tagChosen(tagButton.modelData)
            }
        }
    }
}
