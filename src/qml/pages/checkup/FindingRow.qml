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
    required property bool canFix

    signal fixRequested
    signal placeRequested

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

            Tag {
                objectName: "findingKind"
                Layout.alignment: Qt.AlignTop
                tone: row.modelData.kind === "dead" || row.modelData.kind === "lint" ? "info" : "warning"
                text: {
                    switch (row.modelData.kind) {
                    case "unused":
                        return qsTr("unused input");
                    case "copy":
                        return qsTr("second copy");
                    case "package":
                        return qsTr("repeated package");
                    case "dead":
                        return qsTr("dead code");
                    default:
                        return qsTr("improvement");
                    }
                }
            }

            Controls.Label {
                objectName: "findingText"
                Layout.fillWidth: true
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                text: {
                    switch (row.modelData.kind) {
                    case "unused":
                        return qsTr("Nothing uses the input %1.").arg(row.modelData.text);
                    case "copy":
                        return qsTr("%1 is another copy of an input you have.").arg(row.modelData.text);
                    case "package":
                        return Helpers.fill(qsTr("%1 is already listed in %2, line %3."), row.modelData.text, row.modelData.other.file, row.modelData.other.line);
                    default:
                        return row.modelData.text;
                    }
                }
            }
        }

        Flow {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            LabelButton {
                objectName: "findingFix"
                visible: row.modelData.fixable
                enabled: row.canFix
                text: row.modelData.kind === "dead" ? qsTr("Fix This File…") : qsTr("Fix…")
                icon.name: "tools-wizard"

                onClicked: row.fixRequested()
            }

            LabelButton {
                objectName: "findingPlace"
                text: Helpers.fill(qsTr("%1, line %2"), row.modelData.file, row.modelData.line)
                icon.name: "document-edit"

                onClicked: row.placeRequested()
            }
        }
    }
}
