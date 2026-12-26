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
    property var shown: []
    readonly property real cellWidth: Kirigami.Units.gridUnit * 16
    readonly property bool any: Columns.columns().some(column => values.isListed(column.id))

    signal tagChosen(string tag)

    // The cell shows a revision that differs only by its colour, so the details name it in words.
    function isListed(column: string): bool {
        return !values.shown.includes(column) || values.modelData.reach === "online" && values.modelData[column] === "differs";
    }

    columns: Math.max(1, Math.floor((values.width + values.columnSpacing) / (values.cellWidth + values.columnSpacing)))
    columnSpacing: Kirigami.Units.largeSpacing
    rowSpacing: Kirigami.Units.smallSpacing

    Repeater {
        model: Columns.columns().filter(column => column.id !== "tags")

        delegate: RowLayout {
            id: entry

            required property var modelData
            readonly property string value: Columns.valueText(entry.modelData.id, values.modelData)
            // The tests and the self-test read a value as one text.
            readonly property string text: qsTr("%1: %2").arg(entry.modelData.title).arg(entry.value)

            objectName: "nodeValue_" + entry.modelData.id
            visible: values.isListed(entry.modelData.id)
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
        visible: values.isListed("tags")
        Layout.preferredWidth: values.cellWidth
        Layout.fillWidth: true
        Layout.alignment: Qt.AlignTop
        spacing: Kirigami.Units.smallSpacing

        Controls.Label {
            text: qsTr("Tags:")
            opacity: 0.75
        }

        Controls.Label {
            visible: (values.modelData.tags || []).length === 0
            text: Columns.unknown().text
            Accessible.name: qsTr("none")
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
