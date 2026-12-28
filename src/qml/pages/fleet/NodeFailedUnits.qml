pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

// Unit names come from the node, so they stay plain text.
ColumnLayout {
    id: failed

    property var units: []
    property bool reading: false

    signal logRequested(string unit)

    spacing: Kirigami.Units.smallSpacing

    Controls.Label {
        Layout.fillWidth: true
        text: qsTr("Failed Units")
        font.bold: true
    }

    Repeater {
        model: failed.units

        delegate: RowLayout {
            id: unit

            required property string modelData

            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            Controls.Label {
                objectName: "nodeFailedUnit_" + unit.modelData
                Layout.maximumWidth: Math.ceil(implicitWidth)
                Layout.fillWidth: true
                textFormat: Text.PlainText
                text: unit.modelData
                color: Kirigami.Theme.negativeTextColor
                elide: Text.ElideMiddle
            }

            Controls.ToolButton {
                objectName: "nodeShowLog_" + unit.modelData
                text: qsTr("Show Log")
                icon.name: "text-x-log"
                enabled: !failed.reading
                Accessible.name: qsTr("Show Log of %1").arg(unit.modelData)

                onClicked: failed.logRequested(unit.modelData)
            }

            Item {
                Layout.fillWidth: true
            }
        }
    }
}
