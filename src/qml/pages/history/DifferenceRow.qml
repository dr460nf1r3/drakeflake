pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

Controls.ItemDelegate {
    id: row

    required property var modelData

    signal optionRequested

    width: ListView.view ? ListView.view.width : implicitWidth
    padding: Kirigami.Units.largeSpacing
    text: row.modelData.name

    contentItem: ColumnLayout {
        spacing: Kirigami.Units.smallSpacing

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing

            Controls.Label {
                objectName: "differenceName"
                Layout.fillWidth: true
                textFormat: Text.PlainText
                text: row.modelData.name
                wrapMode: Text.WrapAnywhere
                font.family: Kirigami.Theme.fixedWidthFont.family
                font.bold: true
            }

            Tag {
                objectName: "differenceKind"
                tone: {
                    switch (row.modelData.kind) {
                    case "set":
                        return "positive";
                    case "unset":
                        return "negative";
                    default:
                        return "info";
                    }
                }
                text: {
                    switch (row.modelData.kind) {
                    case "set":
                        return qsTr("newly set");
                    case "unset":
                        return qsTr("no longer set");
                    default:
                        return qsTr("changed");
                    }
                }
            }
        }

        Repeater {
            model: row.modelData.lines

            delegate: Controls.Label {
                id: line

                required property string modelData

                objectName: "differenceLine"
                Layout.fillWidth: true
                textFormat: Text.PlainText
                text: line.modelData
                wrapMode: Text.WrapAnywhere
                font.family: Kirigami.Theme.fixedWidthFont.family
                font.pointSize: Kirigami.Theme.smallFont.pointSize
            }
        }

        Controls.Label {
            objectName: "differenceMore"
            visible: row.modelData.more > 0
            opacity: 0.75
            font: Kirigami.Theme.smallFont
            text: qsTr("… and %1 more").arg(row.modelData.more)
        }
    }

    onClicked: row.optionRequested()
}
