pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

Controls.Control {
    id: row

    required property var modelData

    function change(step: var): string {
        if (step.oldest)
            return qsTr("%1 (oldest generation)").arg(step.after);

        if (step.before.length === 0)
            return qsTr("added, %1").arg(step.after);

        if (step.after.length === 0)
            return qsTr("removed, was %1").arg(step.before);

        return step.before + " → " + step.after;
    }

    width: ListView.view ? ListView.view.width : implicitWidth
    padding: Kirigami.Units.largeSpacing

    background: Item {
        Kirigami.Separator {
            anchors {
                left: parent.left
                right: parent.right
                bottom: parent.bottom
            }
        }
    }
    contentItem: ColumnLayout {
        spacing: Kirigami.Units.smallSpacing

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing

            Controls.Label {
                objectName: "historyName"
                Layout.fillWidth: true
                textFormat: Text.PlainText
                text: row.modelData.name
                elide: Text.ElideRight
                font.bold: true
            }

            Tag {
                objectName: "historyNow"
                tone: row.modelData.now.length > 0 ? "info" : "negative"
                text: row.modelData.now.length > 0 ? row.modelData.now : qsTr("not in the newest generation")
            }
        }

        Repeater {
            model: row.modelData.steps

            delegate: RowLayout {
                id: step

                required property var modelData

                Layout.fillWidth: true
                spacing: Kirigami.Units.largeSpacing

                Controls.Label {
                    Layout.preferredWidth: Kirigami.Units.gridUnit * 16
                    opacity: 0.75
                    textFormat: Text.PlainText
                    elide: Text.ElideRight
                    text: qsTr("Generation %1 · %2").arg(step.modelData.id).arg(Helpers.formatDate(step.modelData.date))
                }

                Controls.Label {
                    objectName: "historyStep"
                    Layout.fillWidth: true
                    textFormat: Text.PlainText
                    wrapMode: Text.WrapAnywhere
                    text: row.change(step.modelData)
                }
            }
        }
    }
}
