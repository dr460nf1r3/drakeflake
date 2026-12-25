pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

Controls.Control {
    id: row

    required property var modelData
    required property bool generated
    required property bool inMyFiles
    required property bool known
    readonly property bool movable: row.modelData.kind === "renamed"

    signal optionRequested
    signal stageRequested
    signal renameRequested
    signal placeRequested(string file, int line)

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
                objectName: "upgradeKind"
                tone: row.modelData.blocks ? "negative" : "warning"
                text: {
                    switch (row.modelData.kind) {
                    case "renamed":
                        return qsTr("renamed");
                    case "rewrite":
                        return qsTr("replaced");
                    case "removed":
                        return qsTr("removed");
                    case "unknown":
                        return qsTr("unknown option");
                    default:
                        return row.modelData.blocks ? qsTr("failed check") : qsTr("warning");
                    }
                }
            }

            Controls.Label {
                objectName: "upgradeOption"
                Layout.fillWidth: true
                visible: text.length > 0
                textFormat: Text.PlainText
                text: row.modelData.option
                wrapMode: Text.WrapAnywhere
                font.family: Kirigami.Theme.fixedWidthFont.family
                font.bold: true
            }
        }

        Controls.Label {
            objectName: "upgradeTo"
            Layout.fillWidth: true
            visible: row.modelData.to.length > 0
            textFormat: Text.PlainText
            text: qsTr("New name: %1").arg(row.modelData.to)
            wrapMode: Text.WrapAnywhere
        }

        Controls.Label {
            objectName: "upgradeText"
            Layout.fillWidth: true
            visible: text.length > 0
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: {
                if (row.modelData.kind === "rewrite")
                    return qsTr("The new option takes another type. Write the value again.");

                if (row.modelData.kind === "unknown")
                    return qsTr("No module declares this option. It was removed, or the name is misspelled.");

                return row.modelData.text;
            }
        }

        Flow {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            LabelButton {
                objectName: "upgradeStage"
                visible: row.movable && row.generated
                text: qsTr("Stage the New Name")
                icon.name: "edit-rename"

                onClicked: row.stageRequested()
            }

            LabelButton {
                objectName: "upgradeRename"
                visible: row.inMyFiles
                text: qsTr("Rename in My Files…")
                icon.name: "document-edit"

                onClicked: row.renameRequested()
            }

            LabelButton {
                objectName: "upgradeShow"
                visible: row.known && row.modelData.to.length > 0
                text: qsTr("Show the New Option")
                icon.name: "view-list-details"

                onClicked: row.optionRequested()
            }

            LabelButton {
                objectName: "upgradeCopy"
                visible: row.modelData.to.length > 0
                text: qsTr("Copy the New Name")
                icon.name: "edit-copy"

                onClicked: clipboard.copyText(row.modelData.to)
            }

            Repeater {
                model: row.modelData.places

                delegate: Row {
                    id: place

                    required property var modelData

                    LabelButton {
                        objectName: "upgradePlace"
                        enabled: place.modelData.local
                        // Line 1 stands for a definition that was not found in the file.
                        text: place.modelData.local && place.modelData.line > 1 ? qsTr("%1, line %2").arg(place.modelData.display).arg(place.modelData.line) : place.modelData.display
                        icon.name: "document-edit"

                        onClicked: row.placeRequested(place.modelData.file, place.modelData.line)
                    }
                }
            }
        }

        Clipboard {
            id: clipboard
        }
    }
}
